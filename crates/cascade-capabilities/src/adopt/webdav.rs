//! A shared tree reached over `WebDAV`, the [`Remote`] an adoption writes into.
//!
//! Files are stored with `PUT` and `If-None-Match: *`, which the Cascade `WebDAV` server answers `412` when the path is taken, so adopting can never replace another host's file. Parent collections are made with `MKCOL`, where `405` means the collection exists. Content is streamed from disk both ways and never held whole in memory.
//!
//! A path that is taken is compared by the content digest the server sends on `HEAD` (see [`cascade_engine::digest`]): the local file's digest is computed in the same form and compared, so no stored content is read. Only a server that sends no digest has its content read with a `GET` and hashed.

use std::collections::HashSet;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use std::task::{Context as TaskContext, Poll, ready};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use cascade_engine::digest::{ContentDigest, DigestHasher, DigestKind, HEADER};
use cascade_engine::transfer::allowance;
use futures_core::Stream;
use reqwest::header::{CONTENT_LENGTH, IF_NONE_MATCH};
use reqwest::{Body, Client, RequestBuilder, Response, StatusCode, Url};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, Take};
use tokio::sync::Mutex;
use tokio_util::bytes::Bytes;
use tokio_util::io::ReaderStream;

use super::run::{Probe, Put, Remote, Unreachable};

/// How long a connection or a stalled transfer may wait before the request fails.
const IO_TIMEOUT: Duration = Duration::from_mins(2);

/// The `WebDAV` endpoint of a shared tree.
#[derive(Debug)]
pub struct WebDavRemote {
    client: Client,
    /// Uploads have no read timeout, which runs from the moment a request is sent and so would cover the whole upload; each carries a deadline for its size instead.
    uploads: Client,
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
        let uploads = Client::builder()
            .no_proxy()
            .connect_timeout(IO_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            client,
            uploads,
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
            let response = send(self.client.request(method, self.url(&path)?)).await?;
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

impl WebDavRemote {
    /// The SHA-256 of the content stored at `url`, read with a `GET`, for a server that sends no digest on `HEAD`.
    async fn read_digest(&self, rel: &str, url: Url) -> Result<ContentDigest> {
        let mut response = send(self.client.get(url)).await?;
        if !response.status().is_success() {
            bail!("GET {rel} answered {}", response.status());
        }
        let mut hasher = DigestHasher::new(DigestKind::Sha256);
        while let Some(chunk) = response.chunk().await.map_err(unreachable)? {
            hasher.update(&chunk);
        }
        Ok(hasher.finish())
    }
}

/// A request that got no answer, as the [`Unreachable`] that makes the run wait and repeat it.
fn unreachable(error: reqwest::Error) -> anyhow::Error {
    Unreachable(format!("{:#}", anyhow::Error::new(error.without_url()))).into()
}

/// Send `request`. No answer, and the answers a proxy gives while the server behind it is down, are [`Unreachable`].
async fn send(request: RequestBuilder) -> Result<Response> {
    let response = request.send().await.map_err(unreachable)?;
    let status = response.status();
    if matches!(
        status,
        StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT
    ) {
        return Err(Unreachable(format!("the server answered {status}")).into());
    }
    Ok(response)
}

/// The body of a `PUT`: the first `size` bytes of a local file. A file that cannot supply them, or that changed while they were read, fails the request from this side, which `fault` records so that it is not taken for a server that went away. The chunk that completes the body is withheld until the file is seen to be unchanged, so the server never receives the whole of a content the file did not have, and stores nothing.
struct LocalBody {
    inner: ReaderStream<Take<File>>,
    source: Snapshot,
    remaining: u64,
    fault: Arc<OnceLock<String>>,
}

/// A file as it was when it was opened.
struct Snapshot {
    file: std::fs::File,
    size: u64,
    modified: SystemTime,
}

impl Snapshot {
    /// Why the file is no longer the `size` bytes it was opened with, or `None` while it is.
    fn fault(&self) -> Option<String> {
        match self
            .file
            .metadata()
            .and_then(|now| Ok((now.len(), now.modified()?)))
        {
            Ok((len, modified)) if len == self.size && modified == self.modified => None,
            Ok((len, _)) if len != self.size => {
                Some(format!("changed size from {} to {len} bytes", self.size))
            }
            Ok(_) => Some("was written to while it was being read".to_owned()),
            Err(error) => Some(format!("could not be checked: {error}")),
        }
    }
}

impl LocalBody {
    fn new(file: File, source: Snapshot) -> Self {
        Self {
            remaining: source.size,
            inner: ReaderStream::new(file.take(source.size)),
            source,
            fault: Arc::default(),
        }
    }
}

impl Stream for LocalBody {
    type Item = std::io::Result<Bytes>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        let next = ready!(Pin::new(&mut self.inner).poll_next(cx));
        let fault = match &next {
            Some(Ok(chunk)) => {
                let read = u64::try_from(chunk.len()).unwrap_or(u64::MAX);
                self.remaining = self.remaining.saturating_sub(read);
                (self.remaining == 0).then(|| self.source.fault()).flatten()
            }
            Some(Err(error)) => Some(format!("could not be read: {error}")),
            None => (self.remaining > 0).then(|| {
                format!(
                    "ended {} bytes short of its size: it shrank",
                    self.remaining
                )
            }),
        };
        let Some(fault) = fault else {
            return Poll::Ready(next);
        };
        // The first fault is the cause; a later one only follows from it.
        let _ = self.fault.set(fault.clone());
        Poll::Ready(Some(Err(std::io::Error::other(fault))))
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

/// How many bytes of a local file are read at a time to compute its digest.
const DIGEST_CHUNK: usize = 1 << 20;

/// The digest of a local file in form `kind`, read once in chunks.
async fn digest_file(path: &Path, kind: DigestKind) -> Result<ContentDigest> {
    let mut file = tokio::fs::File::open(path)
        .await
        .with_context(|| format!("cannot open {}", path.display()))?;
    let mut hasher = DigestHasher::new(kind);
    let mut chunk = vec![0_u8; DIGEST_CHUNK];
    loop {
        let read = file.read(&mut chunk).await?;
        let Some(data) = chunk.get(..read).filter(|data| !data.is_empty()) else {
            return Ok(hasher.finish());
        };
        hasher.update(data);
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
        let head = send(self.client.head(url.clone())).await?;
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
        let stored = match head.headers().get(HEADER) {
            Some(value) => value
                .to_str()
                .ok()
                .and_then(|text| text.parse::<ContentDigest>().ok())
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "HEAD {rel} sent a {HEADER} that is not a content digest: {value:?}"
                    )
                })?,
            None => self.read_digest(rel, url).await?,
        };
        Ok(if digest_file(source, stored.kind()).await? == stored {
            Probe::Same
        } else {
            Probe::Different
        })
    }

    async fn put_new(&self, rel: &str, source: &Path, size: u64) -> Result<Put> {
        self.ensure_parents(rel).await?;
        let file = tokio::fs::File::open(source)
            .await
            .with_context(|| format!("cannot open {} to store {rel}", source.display()))?;
        // The size came from the walk, so the file is compared with it again before the body is complete.
        let handle = file.try_clone().await?.into_std().await;
        let modified = handle.metadata()?.modified()?;
        let source = Snapshot {
            file: handle,
            size,
            modified,
        };
        // An empty body is never polled, so it is checked here.
        if size == 0
            && let Some(fault) = source.fault()
        {
            bail!("{rel} {fault}, so it was not stored: adopt it again");
        }
        let body = LocalBody::new(file, source);
        let fault = Arc::clone(&body.fault);
        // The server may take one allowance to receive the body and another to store it.
        let deadline = allowance(size).saturating_mul(2);
        let request = self
            .uploads
            .put(self.url(rel)?)
            .timeout(deadline)
            .header(IF_NONE_MATCH, "*")
            .header(CONTENT_LENGTH, size)
            .body(Body::wrap_stream(body));
        let sent = send(request).await;
        if let Some(fault) = fault.get() {
            bail!("{rel} {fault}, so it was not stored: adopt it again");
        }
        let response = sent?;
        match response.status() {
            StatusCode::PRECONDITION_FAILED => Ok(Put::Exists),
            status if status.is_success() => Ok(Put::Created),
            status => bail!("PUT {rel} answered {status}"),
        }
    }
}

#[cfg(test)]
#[path = "webdav_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "webdav_server_tests.rs"]
mod server_tests;
