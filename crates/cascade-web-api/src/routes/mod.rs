//! Route handlers, one module per resource, plus the folder-resolution helpers
//! the F1/F3/F4 rules share.

pub mod auth;
pub mod exec;
pub mod files;
pub mod health;

use std::path::PathBuf;

use cascade_engine::backend::mount_prefix_from_str;
use cascade_engine::db::BackendRecord;

use crate::error::ApiError;
use crate::state::AppState;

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

/// The VFS prefix of the mounted backend `folder_id` names, for the file and
/// file routes; `404 not_found` when no registered backend has that id.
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
                cascade_p2p::folder_id::name_of_folder_id(&id),
                Some(name),
                "name `{name}`"
            );
        }
    }

    #[test]
    fn a_non_p2p_record_has_no_folder_id() {
        let local = record("p2p-notes", "local");
        assert_eq!(backend_folder_id(&local), None);
    }
}
