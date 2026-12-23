//! The commit primitive on S3: a single `PutObject` carrying `If-None-Match:
//! *` (create-if-absent) or `If-Match: <etag>` (replace-if-version), with the
//! object's `ETag` as its [`ContentVersion`].
//!
//! The store does the check and the write in one request, so the backend
//! offers commits only when its config says the store honours those headers
//! ([`crate::S3Config::conditional_writes`]). It never offers fencing: an
//! object store has nowhere to keep a fence high-water mark that a `PutObject`
//! checks in the same request, so a fenced commit is refused as unsupported.
//! Objects larger than one `PutObject` would go through the multipart API,
//! whose conditional completion stores differ on, so those are refused too.

use std::path::Path;

use cascade_engine::commit::{Commit, CommitError, Committed, ContentVersion, Precondition};
use chrono::Utc;

use crate::{MULTIPART_THRESHOLD, S3Backend};

impl S3Backend {
    /// Refuse `operation` unless the store is configured as honouring
    /// conditional writes.
    pub fn require_conditional_writes(&self, operation: &'static str) -> anyhow::Result<()> {
        if self.config.conditional_writes {
            Ok(())
        } else {
            Err(CommitError::Unsupported {
                backend: self.backend_id.clone(),
                operation,
            }
            .into())
        }
    }

    /// The `ETag` of the object at `key`, `None` when there is none.
    pub async fn head_etag(&self, key: &str) -> anyhow::Result<Option<ContentVersion>> {
        let resp = self
            .signed_request("HEAD", &self.object_url(key), &[], &[], &[])
            .await?;
        if resp.status == 404 {
            return Ok(None);
        }
        let resp = Self::check_response(resp)?;
        resp.header("etag")
            .map(|etag| Some(ContentVersion::new(etag)))
            .ok_or_else(|| anyhow::anyhow!("S3 HEAD of {key} returned no ETag"))
    }

    pub async fn conditional_put(&self, commit: &Commit<'_>) -> anyhow::Result<Committed> {
        self.require_conditional_writes("conditional commit")?;
        if commit.fence.is_some() {
            return Err(CommitError::Unsupported {
                backend: self.backend_id.clone(),
                operation: "fencing",
            }
            .into());
        }
        if commit.content.len() > MULTIPART_THRESHOLD as u64 {
            return Err(CommitError::Unsupported {
                backend: self.backend_id.clone(),
                operation: "conditional commit of an object larger than one PutObject",
            }
            .into());
        }
        let key = self.key_for_path(commit.path);
        // This store takes one object per request, so the content is held whole.
        let data = commit.content.to_bytes().await?;
        let content_length = data.len().to_string();
        let condition = match &commit.precondition {
            Precondition::CreateIfAbsent => ("if-none-match", "*"),
            Precondition::ReplaceIfVersion(etag) => ("if-match", etag.as_str()),
        };
        let resp = self
            .signed_request(
                "PUT",
                &self.object_url(&key),
                &[],
                &data,
                &[("content-length", &content_length), condition],
            )
            .await?;
        // 412: the condition did not hold. 409: a concurrent conditional
        // write to the key is in flight (AWS). 404 under `If-Match`: the
        // object is missing (some stores answer 404 rather than 412); under
        // `If-None-Match` a 404 is a missing bucket or prefix, an error.
        let refused = match resp.status {
            409 | 412 => true,
            404 => matches!(commit.precondition, Precondition::ReplaceIfVersion(_)),
            _ => false,
        };
        if refused {
            return Err(CommitError::PreconditionFailed {
                path: commit.path.to_path_buf(),
                expected: match &commit.precondition {
                    Precondition::CreateIfAbsent => None,
                    Precondition::ReplaceIfVersion(etag) => Some(etag.clone()),
                },
                actual: self.head_etag(&key).await?,
            }
            .into());
        }
        let resp = Self::check_response(resp)?;
        let version = resp
            .header("etag")
            .map(ContentVersion::new)
            .ok_or_else(|| anyhow::anyhow!("S3 PUT of {key} returned no ETag"))?;
        let name = Path::new(&key)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&key)
            .to_owned();
        let parent_key = self.key_for_path(commit.path.parent().unwrap_or_else(|| Path::new("/")));
        let parent_id = cascade_engine::types::ItemId::new(
            &self.backend_id,
            cascade_engine::backend::native_id_of_path(&parent_key),
        );
        let size = commit.content.len();
        Ok(Committed {
            entry: self.object_entry(&key, &name, size, Some(Utc::now()), &parent_id),
            version,
        })
    }
}
