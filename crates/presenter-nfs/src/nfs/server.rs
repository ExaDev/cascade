//! The TCP listener and the dispatch of each RPC to its program and version.

use std::net::SocketAddr;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::task::{JoinHandle, JoinSet};

use super::context::NfsContext;
use super::engine_volume::EngineVolume;
use super::mount;
use super::procedures;
use super::rpc::{BadCall, Call, Refusal, read_record, record};
use super::v4::attr::MAX_IO;
use super::v4::compound::{Nfs4Server, UnstableWrites};
use super::v4::proto::{NFS_V4, NFSPROC4_COMPOUND, NFSPROC4_NULL};
use super::volume::Volume;
use super::xdr::{MOUNT_PROGRAM, MOUNT_V3, NFS_PROGRAM, NFS_V3};

/// The longest message: a WRITE of the most data, with room for the other operations and arguments of its COMPOUND.
const MAX_MESSAGE: usize = MAX_IO as usize + 64 * 1024;

/// How many calls of one connection run at once. A client's lease renewal must not wait for a slow read or write.
const CONCURRENT_CALLS: usize = 16;

/// The VFS cache mode for an NFS export.
///
/// Controls write support and how eagerly content is cached on disk. `Off`
/// exports the tree read-only; `Minimal` and `Full` are write-capable, trading
/// disk usage for caching eagerness. `Minimal` is the default — on-demand
/// reads, reliable writes, minimal disk usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NfsCacheMode {
    /// Read-only export. Writes are refused.
    Off,
    /// Write-capable with minimal on-disk caching.
    #[default]
    Minimal,
    /// Write-capable, caching everything eagerly.
    Full,
}

impl NfsCacheMode {
    /// Whether this mode permits write operations on the export.
    #[must_use]
    pub const fn writes_permitted(self) -> bool {
        match self {
            Self::Off => false,
            Self::Minimal | Self::Full => true,
        }
    }
}

/// NFS server configuration.
#[derive(Debug)]
pub struct NfsServerConfig {
    /// Address to bind (typically 127.0.0.1:0 for OS-assigned port).
    pub bind_addr: SocketAddr,
    /// Export path for the mount protocol.
    pub export_path: String,
    /// The VFS cache mode governing write support for this export.
    pub cache_mode: NfsCacheMode,
}

impl Default for NfsServerConfig {
    fn default() -> Self {
        use std::net::{IpAddr, Ipv4Addr};
        Self {
            bind_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
            export_path: "/".to_string(),
            cache_mode: NfsCacheMode::default(),
        }
    }
}

/// A running server, which stops when this is dropped.
pub struct NfsServer {
    /// The address that the server is bound to, with the port that the system chose if the configuration left it open.
    pub local_addr: SocketAddr,
    shutdown: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

impl std::fmt::Debug for NfsServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NfsServer")
            .field("local_addr", &self.local_addr)
            .finish_non_exhaustive()
    }
}

impl NfsServer {
    /// Serves the engine's tree over `NFSv3` and `NFSv4.0`.
    ///
    /// # Errors
    ///
    /// Returns an error if the TCP listener cannot bind.
    pub async fn start(config: NfsServerConfig, ctx: Arc<NfsContext>) -> anyhow::Result<Self> {
        let cache_mode = config.cache_mode;
        let volume = EngineVolume::new(Arc::clone(&ctx), cache_mode.writes_permitted());
        let service = Service {
            v3: Some((ctx, cache_mode)),
            v4: Nfs4Server::new(Arc::new(volume), UnstableWrites::HOST, instance()),
        };
        Self::serve(config.bind_addr, service).await
    }

    /// Serves `volume` over `NFSv4.0` only.
    ///
    /// # Errors
    ///
    /// Returns an error if the TCP listener cannot bind.
    pub async fn start_volume(
        bind_addr: SocketAddr,
        volume: Arc<dyn Volume>,
    ) -> anyhow::Result<Self> {
        let service = Service {
            v3: None,
            v4: Nfs4Server::new(volume, UnstableWrites::HOST, instance()),
        };
        Self::serve(bind_addr, service).await
    }

    async fn serve(bind_addr: SocketAddr, service: Service) -> anyhow::Result<Self> {
        let listener = TcpListener::bind(bind_addr).await?;
        let local_addr = listener.local_addr()?;
        let (shutdown, stopped) = oneshot::channel();
        let task = tokio::spawn(run_server(listener, stopped, Arc::new(service)));
        tracing::info!(addr = %local_addr, "NFS server started");
        Ok(Self {
            local_addr,
            shutdown,
            task,
        })
    }

    /// Stops the server, and returns when its address is free and its connections are closed. Unmount its volumes first: a client waits for a server that is gone.
    ///
    /// # Errors
    ///
    /// Fails when the server had stopped by a panic.
    pub async fn stop(self) -> anyhow::Result<()> {
        // The receiver is gone only when the server has already stopped.
        let _ = self.shutdown.send(());
        self.task.await?;
        tracing::info!("NFS server stopped");
        Ok(())
    }
}

/// A number that differs between runs of the server.
fn instance() -> u64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(std::process::id())
}

#[derive(Debug)]
struct Service {
    v3: Option<(Arc<NfsContext>, NfsCacheMode)>,
    v4: Nfs4Server,
}

async fn run_server(
    listener: TcpListener,
    mut stopped: oneshot::Receiver<()>,
    service: Arc<Service>,
) {
    // Dropping the set when the server stops ends the connections.
    let mut connections = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok((stream, peer)) => {
                    let service = Arc::clone(&service);
                    connections.spawn(async move {
                        if let Err(error) = handle_connection(stream, service).await {
                            tracing::warn!(%peer, %error, "NFS connection failed");
                        }
                    });
                }
                Err(error) => {
                    tracing::error!(%error, "NFS server cannot accept connections");
                    return;
                }
            },
            Some(_) = connections.join_next() => {}
            _ = &mut stopped => return,
        }
    }
}

/// Answers the calls of a client, each as soon as its result is known: a reply names its call, so the order does not matter.
async fn handle_connection(stream: TcpStream, service: Arc<Service>) -> anyhow::Result<()> {
    stream.set_nodelay(true)?;
    let (mut incoming, mut outgoing) = stream.into_split();
    let (replies, mut ready) = mpsc::channel::<Option<Vec<u8>>>(CONCURRENT_CALLS);
    let running = Arc::new(Semaphore::new(CONCURRENT_CALLS));

    let read = async move {
        while let Some(message) = read_record(&mut incoming, MAX_MESSAGE).await? {
            let slot = Arc::clone(&running).acquire_owned().await?;
            let (service, replies) = (Arc::clone(&service), replies.clone());
            tokio::spawn(async move {
                // The handlers block on the engine's futures, which only a thread outside the async pool may do.
                let reply = tokio::task::spawn_blocking(move || service.answer(&message)).await;
                match reply {
                    Ok(reply) => {
                        // The send fails only when the connection is gone, and its client with it.
                        let _ = replies.send(reply).await;
                    }
                    Err(error) => tracing::error!(%error, "NFS call failed"),
                }
                drop(slot);
            });
        }
        anyhow::Ok(())
    };
    let write = async move {
        while let Some(reply) = ready.recv().await {
            // The peer of a message that is no call does not speak this protocol, and would wait for ever for a reply.
            let reply = reply.ok_or_else(|| anyhow::anyhow!("malformed RPC message"))?;
            outgoing.write_all(&record(&reply)).await?;
        }
        anyhow::Ok(())
    };
    // The writer ends when the reader has, and every call that the reader started has its reply.
    tokio::try_join!(read, write)?;
    Ok(())
}

impl Service {
    /// The reply to an RPC message, or `None` for one that is no call.
    fn answer(&self, message: &[u8]) -> Option<Vec<u8>> {
        match Call::decode(message) {
            Ok(call) => Some(call.reply(self.result(&call))),
            Err(BadCall::Reply(reply)) => Some(reply),
            Err(BadCall::Malformed) => None,
        }
    }

    fn result(&self, call: &Call<'_>) -> Result<Vec<u8>, Refusal> {
        let arguments = call.arguments;
        match (call.program, call.version, &self.v3) {
            (NFS_PROGRAM, NFS_V4, _) => match call.procedure {
                NFSPROC4_NULL => Ok(Vec::new()),
                NFSPROC4_COMPOUND => self
                    .v4
                    .compound(arguments, call.user)
                    .map_err(|_| Refusal::GarbageArguments),
                _ => Err(Refusal::ProcedureUnavailable),
            },
            (NFS_PROGRAM, NFS_V3, Some((context, cache_mode))) => Ok(procedures::handle_nfs_call(
                call.procedure,
                arguments,
                context,
                *cache_mode,
            )),
            (MOUNT_PROGRAM, MOUNT_V3, Some((context, _))) => {
                Ok(mount::handle_mount_call(call.procedure, arguments, context))
            }
            (NFS_PROGRAM, _, v3) => Err(Refusal::VersionMismatch {
                low: if v3.is_some() { NFS_V3 } else { NFS_V4 },
                high: NFS_V4,
            }),
            (MOUNT_PROGRAM, _, Some(_)) => Err(Refusal::VersionMismatch {
                low: MOUNT_V3,
                high: MOUNT_V3,
            }),
            _ => Err(Refusal::ProgramUnavailable),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::context::NfsContext;
    use super::super::xdr::{
        RPC_ACCEPT_SUCCESS, RPC_AUTH_NONE, RPC_MSG_CALL, RPC_MSG_REPLY, decode_u32, encode_u32,
    };
    use super::*;
    use cascade_engine::backend::NullBackend;
    use cascade_engine::vfs::VfsTree;
    use std::sync::RwLock;

    #[tokio::test]
    async fn server_starts_and_stops() {
        let config = NfsServerConfig::default();
        let ctx = test_ctx();
        let server = NfsServer::start(config, ctx).await.unwrap();
        assert!(server.local_addr.port() > 0);
        server.stop().await.unwrap();
    }

    /// Drive a real WRITE through the spawned server connection task, over TCP,
    /// rather than via `tokio::task::block_in_place` as the handler unit tests
    /// do. This locks in that the production dispatch path (`handle_connection` →
    /// `Service::answer` → `block_on`) does not panic ("Cannot block the current
    /// thread from within a runtime") the first time a client issues a write.
    #[tokio::test(flavor = "multi_thread")]
    async fn write_over_real_server_path_succeeds() {
        use super::super::xdr::{
            NFS3_OK, NFS3_UNSTABLE, NFS3PROC_WRITE, NfsFh3, encode_fh, encode_opaque, encode_u64,
        };

        // Writable context backed by a real LocalBackend over a tempdir.
        let dir = tempfile::tempdir().unwrap();
        let config_toml = toml::Value::Table({
            let mut t = toml::map::Map::new();
            t.insert(
                "root_path".to_string(),
                toml::Value::String(dir.path().to_string_lossy().into_owned()),
            );
            t.insert("id".to_string(), toml::Value::String("local".to_string()));
            t
        });
        let backend: Arc<dyn cascade_engine::backend::Backend> =
            cascade_backend_local::create_backend(&config_toml)
                .unwrap()
                .into();
        let vfs = Arc::new(RwLock::new(VfsTree::new(backend)));
        let ctx = Arc::new(NfsContext::new(vfs));
        ctx.register_path("/");
        // Register the target path so its file handle resolves in WRITE.
        let file_key = ctx.register_path("/server-write.txt");
        let file_fh = NfsFh3::from_item_id(&file_key.to_string());

        let server = NfsServer::start(NfsServerConfig::default(), ctx)
            .await
            .unwrap();
        let addr = server.local_addr;

        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();

        // Build the RPC call: header + WRITE3args.
        let payload = b"real-path payload";
        let mut call = Vec::new();
        encode_u32(&mut call, 7); // xid
        encode_u32(&mut call, RPC_MSG_CALL);
        encode_u32(&mut call, 2); // rpc version
        encode_u32(&mut call, NFS_PROGRAM);
        encode_u32(&mut call, NFS_V3);
        encode_u32(&mut call, NFS3PROC_WRITE);
        encode_u32(&mut call, RPC_AUTH_NONE);
        encode_u32(&mut call, 0); // empty credential
        encode_u32(&mut call, RPC_AUTH_NONE);
        encode_u32(&mut call, 0); // empty verifier
        // WRITE3args: file_fh + offset + count + stable + data.
        encode_fh(&mut call, &file_fh);
        encode_u64(&mut call, 0); // offset
        encode_u32(&mut call, u32::try_from(payload.len()).unwrap()); // count
        encode_u32(&mut call, NFS3_UNSTABLE); // stable
        encode_opaque(&mut call, payload);

        stream.write_all(&record(&call)).await.unwrap();

        // A panic in the call would leave it without a reply.
        let reply = read_record(&mut stream, MAX_MESSAGE)
            .await
            .unwrap()
            .unwrap();

        // RPC reply header: xid + msg_type + reply_stat + verifier(flavor+len) +
        // accept_stat, then the NFS WRITE3res status.
        let (xid, rest) = decode_u32(&reply).unwrap();
        assert_eq!(xid, 7);
        let (msg_type, rest) = decode_u32(rest).unwrap();
        assert_eq!(msg_type, RPC_MSG_REPLY);
        let (_reply_stat, rest) = decode_u32(rest).unwrap();
        let (_vflavor, rest) = decode_u32(rest).unwrap();
        let (_vlen, rest) = decode_u32(rest).unwrap();
        let (accept, rest) = decode_u32(rest).unwrap();
        assert_eq!(accept, RPC_ACCEPT_SUCCESS);
        let (write_status, _) = decode_u32(rest).unwrap();
        assert_eq!(write_status, NFS3_OK);

        // The bytes landed on disk through the real engine path.
        let written = std::fs::read(dir.path().join("server-write.txt")).unwrap();
        assert_eq!(written, payload);

        server.stop().await.unwrap();
    }

    fn test_ctx() -> Arc<NfsContext> {
        let vfs = Arc::new(RwLock::new(VfsTree::new(Arc::new(NullBackend::new(
            "test",
        )))));
        Arc::new(NfsContext::new(vfs))
    }
}
