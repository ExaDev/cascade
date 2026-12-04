//! File and folder routes — directory listings, entry metadata, file content,
//! search, and the subtree archive.
//!
//! Folder-metadata routes (`children`, `entries`, `search`) require
//! `status:read` over the folder. File-content routes
//! (`/v1/files/{folder}/entries/{path}`) and the `archive` stream require
//! `data:read` (read) or `data:write` (write) and are gated by the F3
//! data-plane readiness bit — every one returns `503 data_plane_not_ready`
//! until the data plane comes up. An unknown `{folder}` is `404 not_found`.

use std::io::Write as _;
use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use cascade_engine::backend::Backend;
use cascade_engine::commit::{Commit, CommitError, CommitOutcome, ContentVersion, Precondition};
use cascade_engine::manage::{Capability, Scope};
use cascade_engine::types::{Change, DirEntry, FileEntry as EngineFileEntry, FileId};
use serde::Deserialize;

use crate::auth::Session;
use crate::error::{ApiError, ErrorCode};
use crate::routes::{decode_cursor, encode_cursor, require_data_plane_ready, require_known_folder};
use crate::schemas::common::{DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT, MIN_PAGE_LIMIT};
use crate::schemas::files::{EntryKind, FileEntry, FolderChildren, SearchResponse};
use crate::schemas::holdings::HoldingsResponse;
use crate::state::AppState;

/// The default content type for a file whose backend reports no MIME type.
const DEFAULT_CONTENT_TYPE: &str = "application/octet-stream";

/// Register the file and folder routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/folders/{folder}/children", get(children))
        .route("/v1/folders/{folder}/entries/{*path}", get(folder_entry))
        .route(
            "/v1/folders/{folder}/holdings/{*path}",
            get(folder_holdings),
        )
        .route("/v1/folders/{folder}/replication", get(folder_replication))
        .route("/v1/folders/{folder}/search", get(search))
        .route("/v1/folders/{folder}/archive", get(archive))
        .route(
            "/v1/files/{folder}/entries/{*path}",
            get(get_file)
                .head(head_file)
                .put(put_file)
                .delete(delete_file),
        )
        .route(
            "/v1/folders/{folder}/dirs/{*path}",
            post(create_dir_handler),
        )
        .route("/v1/folders/{folder}/move", post(move_entry_handler))
}

/// Query parameters for `children`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
struct ChildrenQuery {
    #[serde(default)]
    path: Option<String>,
    limit: Option<usize>,
    cursor: Option<String>,
}

/// Query parameters for `search`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SearchQuery {
    q: String,
    limit: Option<usize>,
}

/// Map a VFS [`DirEntry`] to the schema [`FileEntry`], with its path joined onto
/// the listed directory.
fn dir_entry_to_schema(parent_path: &str, entry: &DirEntry) -> FileEntry {
    let path = if parent_path.is_empty() {
        entry.name.clone()
    } else {
        format!("{}/{}", parent_path.trim_end_matches('/'), entry.name)
    };
    FileEntry {
        name: entry.name.clone(),
        path,
        kind: if entry.is_dir {
            EntryKind::Dir
        } else {
            EntryKind::File
        },
        size: None,
        mtime: None,
        etag: None,
    }
}

/// Map an engine [`FileEntry`](EngineFileEntry) to the schema view.
///
/// `etag` is the entry's [`file_etag`], the value a conditional `PUT` names.
fn engine_entry_to_schema(path: &str, entry: &EngineFileEntry, etag: Option<String>) -> FileEntry {
    FileEntry {
        name: entry.name.clone(),
        path: path.to_owned(),
        kind: if entry.is_dir {
            EntryKind::Dir
        } else {
            EntryKind::File
        },
        size: entry.size,
        mtime: entry.mod_time,
        etag,
    }
}

/// The etag of the file at `backend_rel`: the version the backend has
/// committed there when it reports one (so an `If-Match` naming it can be
/// checked by the backend's commit in the same step as the write), otherwise
/// the content hash. Surrounding quotes a backend's version carries (an S3
/// `ETag`) are left off, as `If-Match` values are read without them.
async fn file_etag(
    backend: &dyn Backend,
    backend_rel: &FsPath,
    entry: &EngineFileEntry,
) -> Result<Option<String>, ApiError> {
    match backend.committed_version(backend_rel).await {
        Ok(Some(version)) => Ok(Some(version.as_str().trim_matches('"').to_owned())),
        Ok(None) => Ok(entry.hash.clone()),
        Err(error)
            if matches!(
                error.downcast_ref::<CommitError>(),
                Some(CommitError::Unsupported { .. })
            ) =>
        {
            Ok(entry.hash.clone())
        }
        Err(error) => Err(ApiError::internal(format!(
            "could not read the file version: {error}"
        ))),
    }
}

/// The backend serving `path` in `folder`, with the path relative to it.
fn resolve(state: &AppState, base: &FsPath, path: &str) -> (Arc<dyn Backend>, PathBuf) {
    let rel = base.join(path.trim_start_matches('/'));
    let vfs = state.engine.vfs();
    let tree = vfs
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (backend, backend_rel) = tree.resolve(&rel);
    (backend.clone(), backend_rel)
}

/// The API error for a write the backend's commit, or the scope policy around
/// it, refused: `412` when the file is not at the version the request named,
/// `409` when a lease this node does not hold covers the path, `403` when the
/// scope allows no such write, `422` when the backend cannot check a
/// precondition atomically. Any other failure is internal.
fn write_error(error: &anyhow::Error, what: &str) -> ApiError {
    match error.downcast_ref::<CommitError>() {
        Some(CommitError::PreconditionFailed { .. }) => ApiError::new(
            ErrorCode::PreconditionFailed,
            "If-Match etag does not match the current entry",
        ),
        // A write without `If-Match` over a version its caller did not read,
        // in a scope that rejects conflicts.
        Some(
            refused @ (CommitError::Rejected { .. }
            | CommitError::FenceRequired { .. }
            | CommitError::StaleFence { .. }
            | CommitError::FenceOutOfScope { .. }),
        ) => ApiError::new(ErrorCode::Conflict, refused.to_string()),
        Some(refused @ CommitError::PolicyUnavailable { .. }) => {
            ApiError::new(ErrorCode::Forbidden, refused.to_string())
        }
        Some(refused @ CommitError::Unsupported { .. }) => ApiError::unprocessable(format!(
            "this folder's backend cannot check If-Match in the same step as the write: {refused}"
        )),
        None => ApiError::internal(format!("could not {what}: {error}")),
    }
}

/// `GET /v1/folders/{folder}/children` — capability: `status:read`.
async fn children(
    State(state): State<AppState>,
    session: Session,
    Path(folder): Path<String>,
    Query(query): Query<ChildrenQuery>,
) -> Result<Json<FolderChildren>, ApiError> {
    session.require(
        &state,
        Capability::StatusRead,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;

    let sub_path = query.path.clone().unwrap_or_default();
    let listing = read_dir(&state, &base, &sub_path).await?;

    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_LIMIT)
        .clamp(MIN_PAGE_LIMIT, MAX_PAGE_LIMIT);
    let offset = query
        .cursor
        .as_deref()
        .map(decode_cursor)
        .transpose()?
        .map_or(0, |id| usize::try_from(id).unwrap_or(0));

    let mut entries: Vec<FileEntry> = listing
        .iter()
        .map(|entry| dir_entry_to_schema(&sub_path, entry))
        .collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));

    let page: Vec<FileEntry> = entries.iter().skip(offset).take(limit).cloned().collect();
    let next_offset = offset.saturating_add(page.len());
    let next_cursor = (next_offset < entries.len())
        .then(|| encode_cursor(i64::try_from(next_offset).unwrap_or(i64::MAX)));

    Ok(Json(FolderChildren {
        folder,
        path: sub_path,
        entries: page,
        next_cursor,
    }))
}

/// `GET /v1/folders/{folder}/entries/{path}` — capability: `status:read`.
async fn folder_entry(
    State(state): State<AppState>,
    session: Session,
    Path((folder, path)): Path<(String, String)>,
) -> Result<Json<FileEntry>, ApiError> {
    session.require(
        &state,
        Capability::StatusRead,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;
    let entry = metadata(&state, &base, &path).await?;
    let (backend, backend_rel) = resolve(&state, &base, &path);
    let etag = if entry.is_dir {
        None
    } else {
        file_etag(backend.as_ref(), &backend_rel, &entry).await?
    };
    Ok(Json(engine_entry_to_schema(&path, &entry, etag)))
}

/// `GET /v1/folders/{folder}/holdings/{path}` — capability: `status:read`.
/// Which blocks of the file each holder has and whether it meets its
/// replication policy, answered from indexes without reading the file.
async fn folder_holdings(
    State(state): State<AppState>,
    session: Session,
    Path((folder, path)): Path<(String, String)>,
) -> Result<Json<HoldingsResponse>, ApiError> {
    session.require(
        &state,
        Capability::StatusRead,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;
    let rel = base.join(path.trim_start_matches('/'));
    let vfs = state.engine.vfs();
    let (backend, backend_rel) = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (backend, backend_rel) = tree.resolve(&rel);
        (backend.clone(), backend_rel)
    };
    let holdings = backend
        .path_holdings(&backend_rel)
        .await
        .map_err(|_| ApiError::not_found(format!("no entry at {path}")))?;
    Ok(Json(holdings.into()))
}

/// `GET /v1/folders/{folder}/replication` — capability: `status:read`.
/// The verified replication counts of the folder's last placement pass:
/// files meeting `min_copies`, each under-replicated file with its verified
/// and pending holders, and the targets placement passed over. `404` when the
/// folder's backend places no copies (it is not a composite) or has not run a
/// pass yet.
async fn folder_replication(
    State(state): State<AppState>,
    session: Session,
    Path(folder): Path<String>,
) -> Result<Json<cascade_engine::holdings::ReplicationStatus>, ApiError> {
    session.require(
        &state,
        Capability::StatusRead,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;
    let vfs = state.engine.vfs();
    let backend = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        tree.resolve(&base).0.clone()
    };
    backend.replication_status().map(Json).ok_or_else(|| {
        ApiError::not_found(format!(
            "{folder} has no replication status: its backend places no copies or has not run a placement pass"
        ))
    })
}

/// `GET /v1/folders/{folder}/search` — capability: `status:read`. Substring
/// match on entry name.
async fn search(
    State(state): State<AppState>,
    session: Session,
    Path(folder): Path<String>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchResponse>, ApiError> {
    session.require(
        &state,
        Capability::StatusRead,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;

    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_LIMIT)
        .clamp(MIN_PAGE_LIMIT, MAX_PAGE_LIMIT);
    let needle = query.q.to_lowercase();
    let listing = read_dir(&state, &base, "").await?;
    let entries: Vec<FileEntry> = listing
        .iter()
        .filter(|entry| entry.name.to_lowercase().contains(&needle))
        .take(limit)
        .map(|entry| dir_entry_to_schema("", entry))
        .collect();

    Ok(Json(SearchResponse {
        folder,
        query: query.q,
        entries,
        next_cursor: None,
    }))
}

/// `GET /v1/files/{folder}/entries/{path}` — capability: `data:read`.
async fn get_file(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path((folder, path)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    fetch_file(&state, &session, &folder, &path, true, &headers).await
}

/// `HEAD /v1/files/{folder}/entries/{path}` — capability: `data:read`.
async fn head_file(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path((folder, path)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    fetch_file(&state, &session, &folder, &path, false, &headers).await
}

/// Shared read path for `GET` and `HEAD`: gate, authorise, fetch metadata, and
/// (for `GET`) the content.
async fn fetch_file(
    state: &AppState,
    session: &Session,
    folder: &str,
    path: &str,
    include_body: bool,
    _headers: &HeaderMap,
) -> Result<Response, ApiError> {
    require_data_plane_ready(state)?;
    session.require(
        state,
        Capability::DataRead,
        &Scope::folder(folder.to_owned()),
    )?;
    let base = require_known_folder(state, folder)?;

    let entry = metadata(state, &base, path).await?;
    if entry.is_dir {
        return Err(ApiError::unprocessable("path is a directory, not a file"));
    }

    let content_type = entry
        .mime_type
        .clone()
        .unwrap_or_else(|| DEFAULT_CONTENT_TYPE.to_owned());
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type);
    let (backend, backend_rel) = resolve(state, &base, path);
    if let Some(etag) = file_etag(backend.as_ref(), &backend_rel, &entry).await? {
        builder = builder.header(header::ETAG, format!("\"{etag}\""));
    }

    let body = if include_body {
        // The version read before the download is the base of this caller's
        // next write without `If-Match`.
        state
            .served
            .of(session.caller())
            .record_before_serving(backend.as_ref(), &backend_rel)
            .await
            .map_err(|e| ApiError::internal(format!("could not read the file version: {e}")))?;
        let bytes = download(state, &base, &entry).await?;
        Body::from(bytes)
    } else {
        Body::empty()
    };
    builder
        .body(body)
        .map_err(|e| ApiError::internal(format!("could not build file response: {e}")))
}

/// `PUT /v1/files/{folder}/entries/{path}` — capability: `data:write`.
async fn put_file(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path((folder, path)): Path<(String, String)>,
    body: axum::body::Bytes,
) -> Result<Response, ApiError> {
    require_data_plane_ready(&state)?;
    session.require(
        &state,
        Capability::DataWrite,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;

    if body.len() > state.bind.max_body_bytes {
        return Err(ApiError::new(
            ErrorCode::PayloadTooLarge,
            format!(
                "request body {} bytes exceeds the maximum {}",
                body.len(),
                state.bind.max_body_bytes
            ),
        ));
    }

    let (backend, backend_rel) = resolve(&state, &base, &path);

    // A conditional write names the version it read: the backend checks it
    // and writes in one step, so of two writers that read the same version
    // exactly one lands and the other gets 412.
    if let Some(expected) = if_match(&headers)? {
        let committed = backend
            .commit(&Commit {
                path: &backend_rel,
                data: &body,
                precondition: Precondition::ReplaceIfVersion(ContentVersion::new(expected)),
                fence: None,
                block_size: None,
            })
            .await
            .map_err(|e| write_error(&e, "write file"))?;
        state.served.of(session.caller()).record(
            backend.id(),
            &backend_rel,
            committed.version.clone(),
        );
        let etag = committed.version.as_str().trim_matches('"').to_owned();
        return Ok((
            StatusCode::OK,
            Json(engine_entry_to_schema(&path, &committed.entry, Some(etag))),
        )
            .into_response());
    }

    let existing = match backend.metadata(&backend_rel).await {
        Ok(existing) if existing.is_dir => {
            return Err(ApiError::unprocessable("path is a directory, not a file"));
        }
        Ok(existing) => Some(existing),
        Err(_) => None,
    };
    // A write without `If-Match` is an edit of the version this caller last
    // read or wrote here (cascade issue 169): a version another node wrote
    // since is kept by the scope's `conflicts` policy, and the response names
    // the conflict copy the write landed as.
    let edit = state
        .served
        .of(session.caller())
        .write(backend.as_ref(), &backend_rel, &body, existing.is_some())
        .await
        .map_err(|e| write_error(&e, "write file"))?;
    let (path, backend_rel) = match &edit {
        Some(CommitOutcome::Forked { copy_path, .. }) => {
            let name = copy_path.file_name().unwrap_or_default();
            (
                FsPath::new(&path)
                    .with_file_name(name)
                    .to_string_lossy()
                    .into_owned(),
                copy_path.clone(),
            )
        }
        _ => (path, backend_rel),
    };
    let written = match (edit, existing) {
        (Some(CommitOutcome::Landed(committed)), _) => committed.entry,
        (Some(CommitOutcome::Forked { copy, .. }), _) => copy.entry,
        (None, Some(existing)) => backend
            .update(&FileId(existing.id.0.clone()), &body)
            .await
            .map_err(|e| write_error(&e, "write file"))?,
        (None, None) => {
            // New file: address it under its parent directory.
            let parent_rel = backend_rel
                .parent()
                .map(FsPath::to_path_buf)
                .unwrap_or_default();
            let parent = backend
                .metadata(&parent_rel)
                .await
                .map_err(|e| ApiError::not_found(format!("parent directory not found: {e}")))?;
            backend
                .upload(&backend_rel, &body, &FileId(parent.id.0.clone()))
                .await
                .map_err(|e| write_error(&e, "write file"))?
        }
    };
    let etag = file_etag(backend.as_ref(), &backend_rel, &written).await?;

    Ok((
        StatusCode::OK,
        Json(engine_entry_to_schema(&path, &written, etag)),
    )
        .into_response())
}

/// `DELETE /v1/files/{folder}/entries/{path}` — capability: `data:write`.
async fn delete_file(
    State(state): State<AppState>,
    session: Session,
    Path((folder, path)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    require_data_plane_ready(&state)?;
    session.require(
        &state,
        Capability::DataWrite,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;

    let entry = metadata(&state, &base, &path).await?;

    let rel = base.join(path.trim_start_matches('/'));
    let vfs = state.engine.vfs();
    let backend = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (backend, _) = tree.resolve(&rel);
        backend.clone()
    };
    backend
        .delete(&entry)
        .await
        .map_err(|e| write_error(&e, "delete file"))?;
    Ok(StatusCode::NO_CONTENT)
}

/// Request body for creating a directory.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
struct CreateDirBody {
    /// Optional override for the directory name. When omitted, the leaf segment
    /// of `{path}` is used.
    name: Option<String>,
}

/// `POST /v1/folders/{folder}/dirs/{path}` — capability: `data:write`. Creates
/// a directory at the given path.
async fn create_dir_handler(
    State(state): State<AppState>,
    session: Session,
    Path((folder, path)): Path<(String, String)>,
    body: Option<Json<CreateDirBody>>,
) -> Result<Response, ApiError> {
    require_data_plane_ready(&state)?;
    session.require(
        &state,
        Capability::DataWrite,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;

    let dir_name = body.and_then(|Json(b)| b.name).unwrap_or_else(|| {
        FsPath::new(&path)
            .file_name()
            .map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned())
    });

    let rel = base.join(path.trim_start_matches('/'));
    let vfs = state.engine.vfs();
    let (backend, backend_rel) = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (backend, backend_rel) = tree.resolve(&rel);
        (backend.clone(), backend_rel)
    };

    // If the parent exists, use `create_dir_with_parent` to avoid a full walk;
    // otherwise fall back to `create_dir`.
    let parent_rel = backend_rel
        .parent()
        .map(FsPath::to_path_buf)
        .unwrap_or_default();

    let created = if parent_rel.as_os_str().is_empty() {
        backend
            .create_dir(&backend_rel)
            .await
            .map_err(|e| write_error(&e, "create directory"))?
    } else {
        match backend.metadata(&parent_rel).await {
            Ok(parent) => backend
                .create_dir_with_parent(&dir_name, &FileId(parent.id.0.clone()))
                .await
                .map_err(|e| write_error(&e, "create directory"))?,
            Err(e) => {
                return Err(ApiError::not_found(format!(
                    "parent directory not found: {e}"
                )));
            }
        }
    };

    Ok((
        StatusCode::CREATED,
        Json(engine_entry_to_schema(&path, &created, None)),
    )
        .into_response())
}

/// Request body for moving/renaming an entry.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
struct MoveEntryBody {
    /// The source path within the folder.
    from: String,
    /// The destination path within the folder.
    to: String,
}

/// `POST /v1/folders/{folder}/move` — capability: `data:write`. Moves or
/// renames an entry from `from` to `to` within the folder.
async fn move_entry_handler(
    State(state): State<AppState>,
    session: Session,
    Path(folder): Path<String>,
    Json(body): Json<MoveEntryBody>,
) -> Result<Response, ApiError> {
    require_data_plane_ready(&state)?;
    session.require(
        &state,
        Capability::DataWrite,
        &Scope::folder(folder.clone()),
    )?;
    let base = require_known_folder(&state, &folder)?;

    let src_rel = base.join(body.from.trim_start_matches('/'));
    let dst_rel = base.join(body.to.trim_start_matches('/'));
    let vfs = state.engine.vfs();
    let (backend, backend_src, backend_dst) = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (src_backend, src_rel) = tree.resolve(&src_rel);
        let (dst_backend, dst_rel) = tree.resolve(&dst_rel);
        if !Arc::ptr_eq(src_backend, dst_backend) {
            return Err(ApiError::unprocessable(
                "cross-backend moves are not supported through this route",
            ));
        }
        (src_backend.clone(), src_rel, dst_rel)
    };

    let moved = backend
        .move_entry(&backend_src, &backend_dst)
        .await
        .map_err(|e| write_error(&e, "move entry"))?;
    let moved_etag = if moved.is_dir {
        None
    } else {
        file_etag(backend.as_ref(), &backend_dst, &moved).await?
    };

    Ok((
        StatusCode::OK,
        Json(engine_entry_to_schema(&body.to, &moved, moved_etag)),
    )
        .into_response())
}

/// `GET /v1/folders/{folder}/archive` — capability: `data:read`. Streams a
/// gzipped tar of the subtree.
async fn archive(
    State(state): State<AppState>,
    session: Session,
    Path(folder): Path<String>,
) -> Result<Response, ApiError> {
    require_data_plane_ready(&state)?;
    session.require(&state, Capability::DataRead, &Scope::folder(folder.clone()))?;
    let base = require_known_folder(&state, &folder)?;

    // Collect (path, bytes) for every file in the subtree, then build the tar.
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    collect_subtree(&state, &base, "", &mut files).await?;

    let gz = build_targz(&files)
        .map_err(|e| ApiError::internal(format!("could not build archive: {e}")))?;

    let filename = format!("{folder}.tar.gz");
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/gzip")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .body(Body::from(gz))
        .map_err(|e| ApiError::internal(format!("could not build archive response: {e}")))
}

/// List a directory within a folder via the VFS.
///
/// Mirrors `VfsTree::read_dir` but takes the `std::sync::RwLock` guard only
/// briefly — to clone the owning backend and the child mount names — then drops
/// it before awaiting the backend, so the handler future stays `Send`. (The
/// guard is `!Send`, so it can never be held across an `.await`.)
async fn read_dir(
    state: &AppState,
    base: &FsPath,
    sub_path: &str,
) -> Result<Vec<DirEntry>, ApiError> {
    let path = base.join(sub_path.trim_start_matches('/'));
    let vfs = state.engine.vfs();
    let (backend, child_dirs) = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (backend, _) = tree.resolve(&path);
        let child_dirs: Vec<String> = tree
            .children()
            .iter()
            .filter(|(prefix, _)| prefix.parent() == Some(path.as_path()))
            .filter_map(|(prefix, _)| {
                prefix
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .collect();
        (backend.clone(), child_dirs)
    };

    let (changes, _) = backend
        .changes(None)
        .await
        .map_err(|e| ApiError::internal(format!("could not list directory: {e}")))?;
    let mut entries: Vec<DirEntry> = changes
        .into_iter()
        .filter_map(|change| match change {
            Change::Created(entry) => Some(DirEntry {
                name: entry.name,
                is_dir: entry.is_dir,
                size: entry.size,
            }),
            _ => None,
        })
        .collect();
    for dir in child_dirs {
        if !entries.iter().any(|entry| entry.name == dir) {
            entries.push(DirEntry::dir(dir));
        }
    }
    Ok(entries)
}

/// Fetch a single entry's metadata within a folder via the VFS.
async fn metadata(
    state: &AppState,
    base: &FsPath,
    path: &str,
) -> Result<EngineFileEntry, ApiError> {
    let rel = base.join(path.trim_start_matches('/'));
    let vfs = state.engine.vfs();
    let (backend, backend_rel) = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (backend, backend_rel) = tree.resolve(&rel);
        (backend.clone(), backend_rel)
    };
    backend
        .metadata(&backend_rel)
        .await
        .map_err(|_| ApiError::not_found(format!("no entry at {path}")))
}

/// Download a file's content via the owning backend.
async fn download(
    state: &AppState,
    base: &FsPath,
    entry: &EngineFileEntry,
) -> Result<Vec<u8>, ApiError> {
    let rel = base.to_path_buf();
    let vfs = state.engine.vfs();
    let backend = {
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (backend, _) = tree.resolve(&rel);
        backend.clone()
    };
    let buf = backend
        .download(entry)
        .await
        .map_err(|e| ApiError::internal(format!("could not download file: {e}")))?;
    Ok(buf)
}

/// Recursively collect every file's content under a folder subtree.
async fn collect_subtree(
    state: &AppState,
    base: &FsPath,
    sub_path: &str,
    out: &mut Vec<(String, Vec<u8>)>,
) -> Result<(), ApiError> {
    let entries = read_dir(state, base, sub_path).await?;
    for entry in entries {
        let child_path = if sub_path.is_empty() {
            entry.name.clone()
        } else {
            format!("{}/{}", sub_path.trim_end_matches('/'), entry.name)
        };
        if entry.is_dir {
            Box::pin(collect_subtree(state, base, &child_path, out)).await?;
        } else {
            let meta = metadata(state, base, &child_path).await?;
            let bytes = download(state, base, &meta).await?;
            out.push((child_path, bytes));
        }
    }
    Ok(())
}

/// Build a gzipped tar from a list of (path, content) pairs.
fn build_targz(files: &[(String, Vec<u8>)]) -> std::io::Result<Vec<u8>> {
    let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::default(),
    ));
    for (path, bytes) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        header.set_mode(0o644);
        header.set_cksum();
        builder.append_data(&mut header, path, bytes.as_slice())?;
    }
    let encoder = builder.into_inner()?;
    let mut buffer = encoder.finish()?;
    buffer.flush()?;
    Ok(buffer)
}

/// The etag an `If-Match` header names, without its quotes, when present.
fn if_match(headers: &HeaderMap) -> Result<Option<String>, ApiError> {
    headers
        .get(header::IF_MATCH)
        .map(|value| {
            value
                .to_str()
                .map(|text| text.trim().trim_matches('"').to_owned())
                .map_err(|_| ApiError::unprocessable("If-Match header is not valid text"))
        })
        .transpose()
}
