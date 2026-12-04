//! Route handlers, one module per resource, plus the folder-resolution helpers
//! the F1/F3/F4 rules share.

pub mod audit;
pub mod auth;
pub mod backends;
pub mod cache;
pub mod config;
pub mod exec;
pub mod files;
pub mod grants;
pub mod health;
pub mod peers;
pub mod pins;
pub mod policies;
pub mod session;
pub mod shares;
pub mod tokens;

use std::path::PathBuf;

use cascade_engine::backend::mount_prefix_from_str;
use cascade_engine::db::BackendRecord;
use data_encoding::BASE64URL_NOPAD;

use crate::error::ApiError;
use crate::state::AppState;

/// Encode an opaque pagination cursor from a row id.
#[must_use]
pub fn encode_cursor(after_id: i64) -> String {
    BASE64URL_NOPAD.encode(after_id.to_string().as_bytes())
}

/// Decode an opaque pagination cursor into the row id it marks, failing with
/// `422 unprocessable` when it is not a cursor this server minted.
pub fn decode_cursor(cursor: &str) -> Result<i64, ApiError> {
    let bytes = BASE64URL_NOPAD
        .decode(cursor.as_bytes())
        .map_err(|_| ApiError::unprocessable("malformed pagination cursor"))?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| ApiError::unprocessable("malformed pagination cursor"))?;
    text.parse::<i64>()
        .map_err(|_| ApiError::unprocessable("malformed pagination cursor"))
}

/// The backend type that owns a canonical BEP folder id.
const P2P_BACKEND_TYPE: &str = "p2p";

/// The canonical BEP folder id of a backend record, or `None` for a non-P2P backend.
///
/// The engine registers every mounted backend under its [`Backend::id`], and a P2P backend's id is already its folder id (`p2p-<name>`), so the record's id is returned as it is: prefixing it again would name `p2p-p2p-<name>`.
///
/// [`Backend::id`]: cascade_engine::backend::Backend::id
#[must_use]
pub fn backend_folder_id(record: &BackendRecord) -> Option<String> {
    (record.backend_type == P2P_BACKEND_TYPE).then(|| record.id.clone())
}

/// Every registered P2P backend, as `(operator-name, canonical-folder-id)`.
fn known_p2p_folders(state: &AppState) -> Result<Vec<(String, String)>, ApiError> {
    let backends = state
        .engine
        .db()
        .list_backends()
        .map_err(|e| ApiError::internal(format!("could not list backends: {e}")))?;
    Ok(p2p_folders(backends))
}

/// The `(operator-name, canonical-folder-id)` pair of every P2P record in `backends` whose id is a folder id ([`cascade_p2p::folder_id::name_of_folder_id`]).
fn p2p_folders(backends: Vec<BackendRecord>) -> Vec<(String, String)> {
    backends
        .into_iter()
        .filter_map(|record| {
            let folder_id = backend_folder_id(&record)?;
            let name = cascade_p2p::folder_id::name_of_folder_id(&folder_id)?.to_owned();
            Some((name, folder_id))
        })
        .collect()
}

/// The VFS prefix of the mounted backend `folder_id` names, for the file and
/// holdings routes; `404 not_found` when no registered backend has that id.
///
/// A P2P backend's folder id is its canonical BEP id (`p2p-<name>`); any other
/// backend's (a composite, local, S3 or Drive mount) is its name. The prefix
/// is the backend's registered mount, or its name when it records none.
pub fn require_known_folder(state: &AppState, folder_id: &str) -> Result<PathBuf, ApiError> {
    let backends = state
        .engine
        .db()
        .list_backends()
        .map_err(|e| ApiError::internal(format!("could not list backends: {e}")))?;
    backends
        .into_iter()
        .find(|record| backend_folder_id(record).unwrap_or_else(|| record.id.clone()) == folder_id)
        .map(|record| {
            record
                .mount_path
                .as_deref()
                .map_or_else(|| PathBuf::from(&record.id), mount_prefix_from_str)
        })
        .ok_or_else(|| {
            ApiError::not_found(format!("no folder with id `{folder_id}` is registered"))
        })
}

/// Resolve an operator-facing P2P backend name to its canonical BEP folder id
/// (the F1 fix), failing with `422 unknown_folder` and `details.folders_known`
/// when the name is not a registered P2P backend.
///
/// This is the single resolution path `POST /v1/shares` and `POST /v1/grants`
/// take before storing a `Scope::folder` value, mirroring `cascade share add`
/// and `cascade grant add` so the stored scope lands in the same namespace the
/// runtime data-plane gate consults.
pub fn resolve_folder_name(state: &AppState, name: &str) -> Result<String, ApiError> {
    let known = known_p2p_folders(state)?;
    if let Some((_, id)) = known
        .iter()
        .find(|(operator_name, _)| operator_name == name)
    {
        return Ok(id.clone());
    }
    let folders_known: Vec<&str> = known
        .iter()
        .map(|(operator_name, _)| operator_name.as_str())
        .collect();
    Err(ApiError::new(
        crate::error::ErrorCode::UnknownFolder,
        format!("no P2P folder named `{name}` is registered"),
    )
    .with_details(serde_json::json!({ "folders_known": folders_known })))
}

/// The F3 gate: data-plane routes return `503 data_plane_not_ready` until the
/// readiness bit flips. Management routes are unaffected.
pub fn require_data_plane_ready(state: &AppState) -> Result<(), ApiError> {
    if state.readiness.data_plane_ready() {
        Ok(())
    } else {
        Err(ApiError::data_plane_not_ready(
            "the data plane is not yet ready to serve file content",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str, backend_type: &str) -> BackendRecord {
        BackendRecord {
            id: id.to_owned(),
            backend_type: backend_type.to_owned(),
            display_name: id.to_owned(),
            mount_path: None,
            config: None,
        }
    }

    /// The engine registers a P2P backend under its instance id, which the P2P factory derives from the name; the folder id is that id, never the id prefixed again, whatever the name (`p2p` included).
    #[test]
    fn a_p2p_record_id_is_its_folder_id_and_maps_back_to_its_name() {
        for name in ["shared", "p2p", "p2p-shared"] {
            let id = cascade_p2p::folder_id::folder_id_for(name);
            let p2p = record(&id, P2P_BACKEND_TYPE);
            assert_eq!(backend_folder_id(&p2p), Some(id.clone()), "name `{name}`");
            assert_eq!(
                p2p_folders(vec![p2p]),
                vec![(name.to_owned(), id)],
                "name `{name}`"
            );
        }
    }

    #[test]
    fn a_non_p2p_record_has_no_folder_id() {
        let local = record("p2p-notes", "local");
        assert_eq!(backend_folder_id(&local), None);
        assert!(p2p_folders(vec![local]).is_empty());
    }
}
