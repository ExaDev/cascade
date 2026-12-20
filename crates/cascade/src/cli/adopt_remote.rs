//! A shared tree reached over `WebDAV`, the [`Remote`] an adoption writes into.
//!
//! Files are stored with `PUT` and `If-None-Match: *`, which the Cascade `WebDAV` server answers `412` when the path is taken, so adopting can never replace another host's file. Parent collections are made with `MKCOL`, where `405` means the collection exists. Content is streamed from disk both ways and never held whole in memory.

use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use reqwest::header::{CONTENT_LENGTH, IF_NONE_MATCH};
use reqwest::{Body, Client, StatusCode, Url};
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use tokio::sync::Mutex;
use tokio_util::io::ReaderStream;

use super::adopt_run::{Probe, Put, Remote};

/// How long a connection or a stalled transfer may wait before the request fails.
const IO_TIMEOUT: Duration = Duration::from_mins(2);

/// The `WebDAV` endpoint of a shared tree.
#[derive(Debug)]
pub struct WebDavRemote {
    client: Client,
    base: Url,
    made: Mutex<HashSet<String>>,
}

impl WebDavRemote {
    /// A remote for the tree served at `base`, an `http` or `https` URL.
    ///
    /// # Errors
    ///
    /// Returns an error when `base` is not a hierarchical `http` or `https` URL.
    pub fn new(base: &str) -> Result<Self> {
        let base = Url::parse(base).context("the endpoint is not a valid URL")?;
        if !matches!(base.scheme(), "http" | "https") || base.cannot_be_a_base() {
            bail!("{} must be an http or https URL", shown(&base));
        }
        let client = Client::builder()
            .no_proxy()
            .connect_timeout(IO_TIMEOUT)
            .read_timeout(IO_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            client,
            base,
            made: Mutex::new(HashSet::new()),
        })
    }

    /// The URL of a path relative to the tree, each segment percent-encoded.
    fn url(&self, rel: &str) -> Result<Url> {
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|()| anyhow::anyhow!("{} cannot hold a path", shown(&self.base)))?
            .pop_if_empty()
            .extend(rel.split('/'));
        Ok(url)
    }

    /// Make every collection above `rel`, from the top down, once each.
    async fn ensure_parents(&self, rel: &str) -> Result<()> {
        let mut path = String::new();
        let Some((parents, _)) = rel.rsplit_once('/') else {
            return Ok(());
        };
        for segment in parents.split('/') {
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(segment);
            if self.made.lock().await.contains(&path) {
                continue;
            }
            let method = reqwest::Method::from_bytes(b"MKCOL")?;
            let response = self.client.request(method, self.url(&path)?).send().await?;
            // 405 is how a server says the collection already exists.
            if !response.status().is_success()
                && response.status() != StatusCode::METHOD_NOT_ALLOWED
            {
                bail!("MKCOL {path} answered {}", response.status());
            }
            self.made.lock().await.insert(path.clone());
        }
        Ok(())
    }
}

/// A URL as it may be shown: without any user name or password it carries.
fn shown(url: &Url) -> String {
    let mut plain = url.clone();
    // Clearing credentials only fails for a URL that cannot hold them, which holds none to show.
    let _ = plain.set_username("");
    let _ = plain.set_password(None);
    plain.to_string()
}

/// The SHA-256 of a local file, read in chunks.
async fn sha256_file(path: &Path) -> Result<[u8; 32]> {
    let mut file = tokio::fs::File::open(path)
        .await
        .with_context(|| format!("cannot open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut chunk = vec![0_u8; 1 << 20];
    loop {
        let read = file.read(&mut chunk).await?;
        if read == 0 {
            return Ok(hasher.finalize().into());
        }
        hasher.update(chunk.get(..read).unwrap_or_default());
    }
}

#[async_trait]
impl Remote for WebDavRemote {
    async fn ready(&self) -> Result<()> {
        let method = reqwest::Method::OPTIONS;
        let response = self
            .client
            .request(method, self.base.clone())
            .send()
            .await
            .map_err(|error| {
                anyhow::anyhow!(
                    "cannot reach {}: {}",
                    shown(&self.base),
                    error.without_url()
                )
            })?;
        if response.status().is_success() {
            Ok(())
        } else {
            bail!(
                "{} is not usable: it answered {}",
                shown(&self.base),
                response.status()
            )
        }
    }

    async fn probe(&self, rel: &str, source: &Path, size: u64) -> Result<Probe> {
        let url = self.url(rel)?;
        let head = self.client.head(url.clone()).send().await?;
        if head.status() == StatusCode::NOT_FOUND {
            return Ok(Probe::Absent);
        }
        if !head.status().is_success() {
            bail!("HEAD {rel} answered {}", head.status());
        }
        let remote_size = head
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok());
        if remote_size != Some(size) {
            return Ok(Probe::Different);
        }
        let mut response = self.client.get(url).send().await?;
        if !response.status().is_success() {
            bail!("GET {rel} answered {}", response.status());
        }
        let mut hasher = Sha256::new();
        while let Some(chunk) = response.chunk().await? {
            hasher.update(&chunk);
        }
        let remote_digest: [u8; 32] = hasher.finalize().into();
        Ok(if remote_digest == sha256_file(source).await? {
            Probe::Same
        } else {
            Probe::Different
        })
    }

    async fn put_new(&self, rel: &str, source: &Path, size: u64) -> Result<Put> {
        self.ensure_parents(rel).await?;
        let file = tokio::fs::File::open(source)
            .await
            .with_context(|| format!("cannot open {}", source.display()))?;
        // The size came from the walk. A file that has grown since would be sent cut to that length and stored as if it were whole, so the handle's size is checked again once the upload is done.
        let handle = file.try_clone().await?;
        let response = self
            .client
            .put(self.url(rel)?)
            .header(IF_NONE_MATCH, "*")
            .header(CONTENT_LENGTH, size)
            .body(Body::wrap_stream(ReaderStream::new(file.take(size))))
            .send()
            .await?;
        let put = match response.status() {
            StatusCode::PRECONDITION_FAILED => return Ok(Put::Exists),
            status if status.is_success() => Put::Created,
            status => bail!("PUT {rel} answered {status}"),
        };
        if handle.metadata().await?.len() != size {
            bail!(
                "{rel} changed size while it was being stored, so the stored copy may be cut short: adopt it again"
            );
        }
        Ok(put)
    }
}

#[cfg(test)]
#[path = "adopt_remote_tests.rs"]
mod tests;
