//! A file's bytes: reading one, writing one with the preconditions a conditional write names, and archiving a directory.
//!
//! These are content capabilities, so a body travels beside the metadata that names the file and is never held in an operation record or limited by the size of a request's input. They name the folder in the `folder` input, which is the resource the authoriser checks against `data:read` or `data:write`.
//!
//! A backend downloads and uploads a whole file at once, so a file is held in memory once while it is served or written; what is streamed is the body on the wire, in bounded chunks, and an archive, which is built and sent one file at a time and so never holds the whole archive.

use crate::{
    Declaration, Flags,
    files::write_failure,
    folders::{PathRef, etag, list, mounted, resolve},
    grants::{input, refused},
    node::Node,
    schema::Failure,
};
use cascade_engine::{
    backend::{Backend, BackendError},
    commit::{Commit, CommitError, CommitOutcome, ContentVersion, Precondition as WritesIf},
    manage::DeviceId,
    types::{FileEntry, FileId},
};
use herald::{
    Cancellation, Contract, PortFuture, Request,
    content::{
        Chunks, ContentFailure, ContentHandler, ContentMeta, ContentSpec, ContentVerb, Download,
        Precondition, Upload,
    },
};
use serde_json::Value;
use std::{
    io::Write as _,
    path::{Path, PathBuf},
    sync::Arc,
};

/// The type of a file whose backend records none.
const DEFAULT_MEDIA_TYPE: &str = "application/octet-stream";

/// The type of an archive.
const ARCHIVE_MEDIA_TYPE: &str = "application/gzip";

/// The bytes sent in one chunk, and how many chunks wait in the channel before the producer is slowed.
const CHUNK_BYTES: usize = 64 * 1024;
const CHUNKS_IN_FLIGHT: usize = 4;

/// The most one upload may hold in memory, which is the daemon's default request body limit.
const MAX_UPLOAD_BYTES: usize = 1 << 30;

fn failure(failure: Failure) -> ContentFailure {
    if failure.code == "not_found" {
        return ContentFailure::NotFound;
    }
    ContentFailure::Source(serde_json::to_value(&failure).unwrap_or_default())
}

fn source(code: &str, message: String) -> ContentFailure {
    failure(refused(code, message))
}

/// The failure a write's commit returned: a version the caller did not name, or one of the write refusals the operations report by name.
fn commit_failure(error: &anyhow::Error, what: &str) -> ContentFailure {
    if matches!(
        error.downcast_ref::<CommitError>(),
        Some(CommitError::PreconditionFailed { .. })
    ) {
        return ContentFailure::PreconditionFailed;
    }
    failure(write_failure(error, what))
}

/// The tags of an `If-Match` or `If-None-Match` value: a comma separated list, each with its quotes and any weak marker removed.
fn tags(list: &str) -> Vec<&str> {
    list.split(',')
        .map(|tag| tag.trim().trim_start_matches("W/").trim_matches('"'))
        .collect()
}

/// Whether `list` names `current`: `*` names any version that exists.
fn names(list: &str, current: Option<&str>) -> bool {
    let Some(current) = current else {
        return false;
    };
    tags(list)
        .iter()
        .any(|tag| *tag == "*" || *tag == current.trim_matches('"'))
}

fn quoted(tag: String) -> String {
    format!("\"{}\"", tag.trim_matches('"'))
}

fn caller(request: &Request) -> DeviceId {
    DeviceId::new(request.identity.clone())
}

/// A body as bounded chunks, fed by a task that stops when the reader goes away.
fn chunked(bytes: Vec<u8>) -> Chunks {
    let (sender, body) = tokio::sync::mpsc::channel(CHUNKS_IN_FLIGHT);
    tokio::spawn(async move {
        for chunk in bytes.chunks(CHUNK_BYTES) {
            if sender.send(Ok(chunk.to_vec())).await.is_err() {
                return;
            }
        }
    });
    body
}

/// The file at `path` of `folder`: its backend, backend-relative path and entry.
async fn file_at(
    node: &Node,
    folder: &str,
    path: &str,
) -> Result<(Arc<dyn Backend>, PathBuf, FileEntry), ContentFailure> {
    let (engine, base) = mounted(node, folder).map_err(failure)?;
    let (backend, relative) = resolve(&engine, &base.join(path.trim_start_matches('/')));
    let entry = backend
        .metadata(&relative)
        .await
        .map_err(|_| ContentFailure::NotFound)?;
    if entry.is_dir {
        return Err(source(
            "invalid_input",
            "the path is a directory, not a file".to_owned(),
        ));
    }
    Ok((backend, relative, entry))
}

struct Read(Arc<Node>);

impl ContentHandler for Read {
    fn read<'a>(
        &'a self,
        request: &'a Request,
        precondition: Precondition,
        _: Cancellation,
    ) -> PortFuture<'a, Result<Download, ContentFailure>> {
        Box::pin(async move {
            let PathRef { folder, path } = input(request.input.clone()).map_err(failure)?;
            let (backend, relative, entry) = file_at(&self.0, &folder, &path).await?;
            let tag = etag(backend.as_ref(), &relative, &entry)
                .await
                .map_err(failure)?
                .map(quoted);
            let mut meta = ContentMeta {
                etag: tag.clone(),
                media_type: entry
                    .mime_type
                    .clone()
                    .unwrap_or_else(|| DEFAULT_MEDIA_TYPE.to_owned()),
                length: entry.size,
                location: None,
            };
            if let Some(list) = &precondition.if_match
                && !names(list, tag.as_deref())
            {
                return Err(ContentFailure::PreconditionFailed);
            }
            if let Some(list) = &precondition.if_none_match
                && names(list, tag.as_deref())
            {
                return Ok(Download::NotModified(meta));
            }
            // The version read before the content is the base of this caller's next plain write, so it is never newer than what the caller received.
            self.0
                .served()
                .of(&caller(request))
                .record_before_serving(backend.as_ref(), &relative)
                .await
                .map_err(|error| {
                    source("store", format!("could not read the file version: {error}"))
                })?;
            let bytes = backend.download(&entry).await.map_err(|error| {
                source("store", format!("could not download the file: {error}"))
            })?;
            meta.length = Some(bytes.len() as u64);
            Ok(Download::Body {
                meta,
                body: chunked(bytes),
            })
        })
    }
}

struct Write(Arc<Node>);

/// The whole body an upload sends, or why it cannot be taken.
async fn collected(mut upload: Upload) -> Result<(Vec<u8>, String), ContentFailure> {
    let mut bytes = Vec::new();
    while let Some(chunk) = upload.body.recv().await {
        bytes.extend(chunk.map_err(ContentFailure::Source)?);
        if bytes.len() > MAX_UPLOAD_BYTES {
            return Err(source(
                "too_large",
                format!("the upload is larger than the {MAX_UPLOAD_BYTES} bytes a write holds"),
            ));
        }
    }
    Ok((bytes, upload.media_type))
}

impl ContentHandler for Write {
    fn write<'a>(
        &'a self,
        request: &'a Request,
        precondition: Precondition,
        upload: Upload,
        _: Cancellation,
    ) -> PortFuture<'a, Result<ContentMeta, ContentFailure>> {
        Box::pin(async move {
            let PathRef { folder, path } = input(request.input.clone()).map_err(failure)?;
            let (bytes, media_type) = collected(upload).await?;
            let (engine, base) = mounted(&self.0, &folder).map_err(failure)?;
            let (backend, relative) = resolve(&engine, &base.join(path.trim_start_matches('/')));
            let served = self.0.served().of(&caller(request));

            // A write that names the version it replaces, or says nothing may be there, is checked by the backend's commit in the same step as the write, so of two writers that expect the same thing one lands. Checking first and writing afterwards would tell both they had.
            let replaces = precondition
                .if_match
                .as_deref()
                .map(tags)
                .and_then(|list| list.first().copied().filter(|tag| *tag != "*"));
            let creates = precondition.if_match.is_none()
                && precondition
                    .if_none_match
                    .as_deref()
                    .is_some_and(|list| tags(list).contains(&"*"));
            let expects = match replaces {
                Some(version) => Some(WritesIf::ReplaceIfVersion(ContentVersion::new(
                    version.to_owned(),
                ))),
                None => creates.then_some(WritesIf::CreateIfAbsent),
            };
            if let Some(expected) = expects {
                let committed = backend
                    .commit(&Commit {
                        path: &relative,
                        content: cascade_engine::content::Content::Bytes(&bytes),
                        precondition: expected,
                        fence: None,
                        block_size: None,
                    })
                    .await
                    .map_err(|error| commit_failure(&error, "write the file"))?;
                served.record(backend.id(), &relative, committed.version.clone());
                return Ok(ContentMeta {
                    etag: Some(quoted(committed.version.as_str().to_owned())),
                    media_type,
                    length: Some(bytes.len() as u64),
                    location: None,
                });
            }

            let existing = match backend.metadata(&relative).await {
                Ok(existing) if existing.is_dir => {
                    return Err(source(
                        "invalid_input",
                        "the path is a directory, not a file".to_owned(),
                    ));
                }
                Ok(existing) => Some(existing),
                Err(error)
                    if matches!(
                        error.downcast_ref::<BackendError>(),
                        Some(BackendError::NotFound(_))
                    ) =>
                {
                    None
                }
                Err(error) => {
                    return Err(source(
                        "store",
                        format!("could not read what is at the path: {error}"),
                    ));
                }
            };
            let current = match &existing {
                Some(entry) => etag(backend.as_ref(), &relative, entry)
                    .await
                    .map_err(failure)?,
                None => None,
            };
            if let Some(list) = &precondition.if_match
                && !names(list, current.as_deref())
            {
                return Err(ContentFailure::PreconditionFailed);
            }
            if let Some(list) = &precondition.if_none_match
                && names(list, current.as_deref())
            {
                return Err(ContentFailure::PreconditionFailed);
            }

            // A plain write is an edit of the version this caller last read or wrote here: a version another node wrote since is kept by the scope's `conflicts` policy, and the result names the copy the write landed as.
            let edit = served
                .write(
                    backend.as_ref(),
                    &relative,
                    cascade_engine::content::Content::Bytes(&bytes),
                    existing.is_some(),
                )
                .await
                .map_err(|error| commit_failure(&error, "write the file"))?;
            let (landed_path, landed_relative) = match &edit {
                Some(CommitOutcome::Forked { copy_path, .. }) => (
                    Path::new(&path)
                        .with_file_name(copy_path.file_name().unwrap_or_default())
                        .to_string_lossy()
                        .into_owned(),
                    copy_path.clone(),
                ),
                _ => (path.clone(), relative.clone()),
            };
            let location = (landed_path != path).then(|| landed_path.clone());
            let written = match (edit, existing) {
                (Some(CommitOutcome::Landed(committed)), _) => committed.entry,
                (Some(CommitOutcome::Forked { copy, .. }), _) => copy.entry,
                (None, Some(existing)) => backend
                    .update(&FileId(existing.id.0.clone()), &bytes)
                    .await
                    .map_err(|error| commit_failure(&error, "write the file"))?,
                (None, None) => {
                    let parent_path = landed_relative
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_default();
                    let parent = backend.metadata(&parent_path).await.map_err(|error| {
                        source(
                            "not_found",
                            format!("the parent directory does not exist: {error}"),
                        )
                    })?;
                    backend
                        .upload(&landed_relative, &bytes, &FileId(parent.id.0.clone()))
                        .await
                        .map_err(|error| commit_failure(&error, "write the file"))?
                }
            };
            let tag = etag(backend.as_ref(), &landed_relative, &written)
                .await
                .map_err(failure)?;
            Ok(ContentMeta {
                etag: tag.map(quoted),
                media_type,
                length: Some(bytes.len() as u64),
                location,
            })
        })
    }
}

struct Archive(Arc<Node>);

/// A gzipped tar that is drained after each file, so what waits to be sent is one file and not the archive.
struct Archiver {
    builder: tar::Builder<flate2::write::GzEncoder<Vec<u8>>>,
}

impl Archiver {
    fn new() -> Self {
        Self {
            builder: tar::Builder::new(flate2::write::GzEncoder::new(
                Vec::new(),
                flate2::Compression::default(),
            )),
        }
    }

    /// Adds a file, and returns the compressed bytes produced so far.
    fn add(&mut self, path: &str, bytes: &[u8]) -> std::io::Result<Vec<u8>> {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        self.builder.append_data(&mut header, path, bytes)?;
        Ok(std::mem::take(self.builder.get_mut().get_mut()))
    }

    /// Ends the archive, and returns the bytes that complete it.
    fn finish(self) -> std::io::Result<Vec<u8>> {
        let mut buffer = self.builder.into_inner()?.finish()?;
        buffer.flush()?;
        Ok(buffer)
    }
}

/// Sends the archive of `folder` under `start` through `sender`, one file at a time.
async fn archive_into(
    node: Arc<Node>,
    folder: String,
    start: String,
    sender: tokio::sync::mpsc::Sender<Result<Vec<u8>, Value>>,
) -> Result<(), ContentFailure> {
    let (engine, base) = mounted(&node, &folder).map_err(failure)?;
    let mut archiver = Archiver::new();
    let mut pending = vec![start.trim_matches('/').to_owned()];
    while let Some(directory) = pending.pop() {
        for (name, is_dir, _) in list(&engine, &base, &directory).await.map_err(failure)? {
            let path = if directory.is_empty() {
                name
            } else {
                format!("{directory}/{name}")
            };
            if is_dir {
                pending.push(path);
                continue;
            }
            let (backend, _, entry) = file_at(&node, &folder, &path).await?;
            let bytes = backend
                .download(&entry)
                .await
                .map_err(|error| source("store", format!("could not download {path}: {error}")))?;
            let produced = archiver
                .add(&path, &bytes)
                .map_err(|error| source("store", format!("could not archive {path}: {error}")))?;
            if !produced.is_empty() && sender.send(Ok(produced)).await.is_err() {
                return Ok(());
            }
        }
    }
    let rest = archiver
        .finish()
        .map_err(|error| source("store", format!("could not end the archive: {error}")))?;
    let _ = sender.send(Ok(rest)).await;
    Ok(())
}

impl ContentHandler for Archive {
    fn read<'a>(
        &'a self,
        request: &'a Request,
        precondition: Precondition,
        _: Cancellation,
    ) -> PortFuture<'a, Result<Download, ContentFailure>> {
        Box::pin(async move {
            let PathRef { folder, path } = input(request.input.clone()).map_err(failure)?;
            // An archive has no version to name, so a precondition on one can never hold.
            if precondition.if_match.is_some() {
                return Err(ContentFailure::PreconditionFailed);
            }
            let (engine, base) = mounted(&self.0, &folder).map_err(failure)?;
            // Listing the start fails now, with the reason, and not partway through a body.
            list(&engine, &base, &path).await.map_err(failure)?;
            let (sender, body) = tokio::sync::mpsc::channel(CHUNKS_IN_FLIGHT);
            let node = Arc::clone(&self.0);
            tokio::spawn(async move {
                let failing = sender.clone();
                if let Err(error) = archive_into(node, folder, path, sender).await {
                    let reason = match error {
                        ContentFailure::Source(value) => value,
                        other => {
                            serde_json::json!({"code": "store", "message": format!("{other:?}")})
                        }
                    };
                    let _ = failing.send(Err(reason)).await;
                }
            });
            Ok(Download::Body {
                meta: ContentMeta {
                    etag: None,
                    media_type: ARCHIVE_MEDIA_TYPE.to_owned(),
                    length: None,
                    location: None,
                },
                body,
            })
        })
    }
}

fn content_contract(
    declaration: &Declaration,
    verb: ContentVerb,
    media_types: Vec<String>,
    flags: Flags,
) -> Contract {
    let mut contract =
        crate::contract::<PathRef, ContentMetaSchema>(herald::Kind::Content, declaration, flags);
    contract.content = Some(ContentSpec { verb, media_types });
    contract.resource = Some("/folder".to_owned());
    contract
}

/// What a content capability answers with besides the bytes.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct ContentMetaSchema {
    /// The version a conditional write names.
    etag: Option<String>,
    /// The type of the bytes.
    media_type: String,
    /// The length in bytes, when known.
    length: Option<u64>,
    /// Where a write landed when that is not the path it named, because it was kept as a conflict copy.
    location: Option<String>,
}

/// The file content capabilities with their handlers.
#[must_use]
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn ContentHandler>)> {
    vec![
        (
            content_contract(
                &Declaration {
                    name: "file.read",
                    title: "Read a file",
                    description: "A file's bytes with its type and version. A request that names the version it holds is answered without the bytes when it is current.",
                    needed: "data:read",
                },
                ContentVerb::Read,
                Vec::new(),
                Flags::READ,
            ),
            Arc::new(Read(Arc::clone(node))),
        ),
        (
            content_contract(
                &Declaration {
                    name: "file.write",
                    title: "Write a file",
                    description: "Replace a file's bytes or create the file. A write that names the version it replaces lands only over that version. One that names none is an edit of the version the caller last read, and a version another device wrote since is kept as a conflict copy, which the result names.",
                    needed: "data:write",
                },
                ContentVerb::Write,
                Vec::new(),
                Flags {
                    destructive: false,
                    idempotent: false,
                    confirm: false,
                },
            ),
            Arc::new(Write(Arc::clone(node))),
        ),
        (
            content_contract(
                &Declaration {
                    name: "file.archive",
                    title: "Archive a directory",
                    description: "Every file under a directory of a folder, as a gzipped tar built and sent one file at a time.",
                    needed: "data:read",
                },
                ContentVerb::Read,
                Vec::new(),
                Flags::READ,
            ),
            Arc::new(Archive(Arc::clone(node))),
        ),
    ]
}
