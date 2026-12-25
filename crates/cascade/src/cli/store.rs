//! `cascade store keep` and the other commands with which this machine stores content with its peers and reads what they have.
//!
//! What this machine stores for others (`store offer`, `store status`, `store publish` and so on) are capabilities, derived in [`super::capabilities`]. These are the other side: they reach peers over the peer-to-peer backend as `cascade remote` does, and keep the keys in this machine's own record.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result};
use async_trait::async_trait;
use cascade_backend_p2p::P2pBackend;
use cascade_backend_p2p::sync::CapabilityChannel;
use cascade_capabilities::store::{Frames, PeerHolder};
use cascade_engine::manage::{DeviceId, PeerMembership as _};
use cascade_membership::Membership;
use cascade_peer_store::{
    ContentKey, Copies, Fault, Hash, Holder, HolderError, Kept, KeptContent, Packed, Placement,
    fetch, place, withdraw,
};
use data_encoding::BASE64URL_NOPAD;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt as _;

use super::CliContext;

/// How many peers have a copy when the command does not say: one can go away and the content is still there.
const COPIES: &str = "2";

#[derive(Debug, clap::Subcommand)]
pub enum StoreCommands {
    /// Encrypt a file and store it with peers that offer this machine space. The key stays here: without this machine's record of it the copies cannot be read
    Keep {
        /// The file to store
        file: PathBuf,

        /// Device ids of the peers to use, in order of preference
        #[arg(long, value_delimiter = ',', required = true)]
        on: Vec<String>,

        /// How many peers are to have a copy
        #[arg(long, default_value = COPIES, value_parser = clap::value_parser!(u32).range(1..))]
        copies: u32,

        /// What to call it in this machine's record, the file's name when left out. Peers are not told
        #[arg(long)]
        name: Option<String>,
    },

    /// List the content this machine stores with its peers
    Kept,

    /// Make lost copies of a content again, from a copy that is left
    Repair {
        /// The content's name, as `store keep` printed it
        content: String,

        /// Device ids of more peers to use, after those that are to have a copy already
        #[arg(long, value_delimiter = ',')]
        on: Vec<String>,

        /// Change how many peers are to have a copy
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        copies: Option<u32>,
    },

    /// Let a peer read a content, and write the reference it needs. The reference holds the key: give it to that peer over something private
    Share {
        /// The content's name
        content: String,

        /// The device id of the peer that is to read it
        #[arg(long)]
        with: String,

        /// The file to write the reference to, private to you. It must not exist
        #[arg(long)]
        out: PathBuf,
    },

    /// Stop a peer reading a content. It keeps the key and whatever it read
    Unshare {
        /// The content's name
        content: String,

        /// The device id of the peer
        #[arg(long)]
        with: String,
    },

    /// Read a content from whichever peer has it, checking every byte against its name
    Fetch {
        /// The content's name, or the file of a reference that was shared with you
        content: String,

        /// Device ids of peers to ask, before those the record or the reference names
        #[arg(long, value_delimiter = ',')]
        from: Vec<String>,

        /// The file to write. It must not exist
        #[arg(long)]
        out: PathBuf,
    },

    /// Remove every copy of a content and destroy its key
    Forget {
        /// The content's name
        content: String,

        /// Destroy the key although a peer could not be asked to remove its copy, which nobody can read from then on
        #[arg(long)]
        anyway: bool,
    },
}

/// What a peer needs to read a content that was shared with it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    content: String,
    /// The key in URL-safe base64 without padding.
    key: String,
    /// The device ids of the peers that let it read the content.
    holders: Vec<String>,
}

/// A capability channel as the store's client reads it.
struct Channel(CapabilityChannel);

#[async_trait]
impl Frames for Channel {
    fn send(&self, frame: Vec<u8>) -> Result<(), String> {
        self.0.send(None, frame).map_err(|error| error.to_string())
    }

    async fn recv(&mut self) -> Option<Vec<u8>> {
        self.0.recv().await
    }
}

/// How long the backend has to meet a peer by itself before this dials it. The backend does so from when it is opened, and a second connection to the same peer would end the first.
const MEETS_WITHIN: Duration = Duration::from_secs(3);

/// How long a peer that cannot be dialled has to be met through a relay, when one is configured. The backend tries it after a direct dial that takes 10 seconds.
const RELAYED_WITHIN: Duration = Duration::from_secs(30);

const LOOK_AGAIN: Duration = Duration::from_millis(50);

/// A peer that is reached when it is first asked for something.
struct Peer {
    id: String,
    backend: Arc<P2pBackend>,
    /// Whether a relay is configured, so that a peer that cannot be dialled may still be met.
    relayed: bool,
    /// How reaching it went, once that was tried. Held while it is, so that every call waits for the one attempt, and a peer that is gone is waited for once.
    connected: tokio::sync::Mutex<Option<Result<Arc<PeerHolder>, HolderError>>>,
}

impl Peer {
    /// Whether the backend has a session with the peer before `within` has passed.
    async fn met(&self, within: Duration) -> bool {
        tokio::time::timeout(within, async {
            while !self.backend.sync().has_peer(&self.id).await {
                tokio::time::sleep(LOOK_AGAIN).await;
            }
        })
        .await
        .is_ok()
    }

    async fn channel(&self) -> Result<CapabilityChannel> {
        if !self.met(MEETS_WITHIN).await
            && let Err(error) = self.backend.capability_channel(&self.id).await
            && !(self.relayed && self.met(RELAYED_WITHIN).await)
        {
            return Err(error);
        }
        self.backend.capability_channel(&self.id).await
    }

    async fn holder(&self) -> Result<Arc<PeerHolder>, HolderError> {
        let mut connected = self.connected.lock().await;
        if let Some(reached) = connected.as_ref() {
            return reached.clone();
        }
        let reached = self
            .channel()
            .await
            .map(|channel| Arc::new(PeerHolder::new(self.id.clone(), Channel(channel))))
            .map_err(|error| HolderError::Unreachable(format!("{error:#}")));
        *connected = Some(reached.clone());
        reached
    }

    /// Drops the connection `used` was over, unless another call has already.
    async fn lost(&self, used: &Arc<PeerHolder>) {
        let mut connected = self.connected.lock().await;
        if connected.as_ref().is_some_and(|reached| {
            reached
                .as_ref()
                .is_ok_and(|holder| Arc::ptr_eq(holder, used))
        }) {
            *connected = None;
        }
    }
}

/// Calls the peer, and once more over a new connection when the one there was ended: a relayed session ends when a direct one replaces it. Every call can be made twice, since each says how things are to be and not what to change.
macro_rules! call {
    ($peer:expr, $method:ident($($argument:expr),*)) => {{
        let holder = $peer.holder().await?;
        match holder.$method($($argument),*).await {
            Err(HolderError::Unreachable(_) | HolderError::NoAnswer(_)) => {
                $peer.lost(&holder).await;
                $peer.holder().await?.$method($($argument),*).await
            }
            other => other,
        }
    }};
}

#[async_trait]
impl Holder for Peer {
    fn id(&self) -> &str {
        &self.id
    }

    async fn begin(&self, root: &[u8]) -> Result<Vec<u64>, HolderError> {
        call!(self, begin(root))
    }

    async fn put(&self, content: Hash, part: u64, bytes: &[u8]) -> Result<(), HolderError> {
        call!(self, put(content, part, bytes))
    }

    async fn read(&self, content: Hash, part: u64) -> Result<Vec<u8>, HolderError> {
        call!(self, read(content, part))
    }

    async fn share(&self, content: Hash, reader: &str) -> Result<(), HolderError> {
        call!(self, share(content, reader))
    }

    async fn unshare(&self, content: Hash, reader: &str) -> Result<bool, HolderError> {
        call!(self, unshare(content, reader))
    }

    async fn remove(&self, content: Hash) -> Result<bool, HolderError> {
        call!(self, remove(content))
    }
}

/// This machine's side of the store: its record, and how it reaches peers.
struct Owner {
    kept: Arc<Kept>,
    membership: Membership,
    backend: Arc<P2pBackend>,
    relayed: bool,
}

fn record_of(ctx: &CliContext) -> Kept {
    Kept::new(&ctx.config_dir.join("store").join("kept.db"))
}

fn content_name(text: &str) -> Result<Hash> {
    Hash::parse(text).with_context(|| format!("`{text}` is not the name of a content"))
}

/// The ids in `first` and then those in `then`, each once.
fn joined(first: Vec<String>, then: &[String]) -> Vec<String> {
    let mut all: Vec<String> = Vec::with_capacity(first.len() + then.len());
    for id in first.into_iter().chain(then.iter().cloned()) {
        if !all.contains(&id) {
            all.push(id);
        }
    }
    all
}

fn as_holders(peers: Vec<Arc<Peer>>) -> Vec<Arc<dyn Holder>> {
    peers
        .into_iter()
        .map(|peer| -> Arc<dyn Holder> { peer })
        .collect()
}

/// The same peers with the first that can be reached in front, so that reading from it does not wait for those that are gone.
async fn answering_first(peers: Vec<Arc<Peer>>) -> Vec<Arc<Peer>> {
    let mut reaching = tokio::task::JoinSet::new();
    for (place, peer) in peers.iter().cloned().enumerate() {
        reaching.spawn(async move { peer.holder().await.is_ok().then_some(place) });
    }
    let mut first = None;
    while let Some(reached) = reaching.join_next().await {
        if let Ok(Some(place)) = reached {
            first = Some(place);
            break;
        }
    }
    let (mut ordered, rest): (Vec<_>, Vec<_>) = peers
        .into_iter()
        .enumerate()
        .partition(|(place, _)| Some(*place) == first);
    ordered.extend(rest);
    ordered.into_iter().map(|(_, peer)| peer).collect()
}

fn warn(faults: &[Fault]) {
    for fault in faults {
        eprintln!("{fault}");
    }
}

impl Owner {
    fn open(ctx: &CliContext) -> Result<Self> {
        let config = super::remote::p2p_config(ctx)?;
        Ok(Self {
            kept: Arc::new(record_of(ctx)),
            membership: Membership::new(&ctx.config_dir),
            relayed: config
                .get("relay_endpoints")
                .and_then(toml::Value::as_array)
                .is_some_and(|relays| !relays.is_empty()),
            backend: Arc::new(
                cascade_backend_p2p::open_from_config(&config)
                    .context("opening the peer-to-peer backend")?,
            ),
        })
    }

    async fn recorded(&self, content: Hash) -> Result<Option<KeptContent>> {
        let kept = Arc::clone(&self.kept);
        tokio::task::spawn_blocking(move || kept.get(content)).await?
    }

    async fn of_ours(&self, content: &str) -> Result<KeptContent> {
        self.recorded(content_name(content)?)
            .await?
            .with_context(|| format!("this machine has no record of storing {content}"))
    }

    async fn record(&self, content: &KeptContent) -> Result<()> {
        let (kept, content) = (Arc::clone(&self.kept), content.clone());
        tokio::task::spawn_blocking(move || kept.record(&content)).await?
    }

    /// The peers with these ids, without those their group does not admit: their copies count as lost, and they are sent nothing. All of them are dialled at once, so several that are gone are waited for as long as one.
    async fn peers(&self, ids: &[String]) -> Result<Vec<Arc<Peer>>> {
        let mut peers = Vec::with_capacity(ids.len());
        for id in ids {
            if self.membership.admits(&DeviceId::new(id)).await? {
                let peer = Arc::new(Peer {
                    id: id.clone(),
                    backend: Arc::clone(&self.backend),
                    relayed: self.relayed,
                    connected: tokio::sync::Mutex::new(None),
                });
                let dialled = Arc::clone(&peer);
                // Whoever calls the peer is told how this went.
                tokio::spawn(async move { dialled.holder().await.map(drop) });
                peers.push(peer);
            } else {
                eprintln!("{id}: the group it is linked to does not admit it");
            }
        }
        Ok(peers)
    }

    /// Prints where a content is, and fails when that is fewer peers than it is to be on.
    fn placed(content: &KeptContent, placement: &Placement) -> Result<()> {
        warn(&placement.faults);
        println!("{}", content.content);
        for holder in &placement.on {
            println!("  on {holder}");
        }
        let wanted = usize::try_from(content.copies)?;
        anyhow::ensure!(
            placement.on.len() >= wanted,
            "{} of {wanted} copies made: run `cascade store repair {}` with more peers",
            placement.on.len(),
            content.content
        );
        Ok(())
    }

    async fn keep(
        &self,
        file: PathBuf,
        on: Vec<String>,
        copies: u32,
        name: Option<String>,
    ) -> Result<()> {
        let name = match name {
            Some(name) => name,
            None => file
                .file_name()
                .context("the path names no file")?
                .to_string_lossy()
                .into_owned(),
        };
        let key = ContentKey::generate()?;
        let sealing = key.clone();
        let packed = tokio::task::spawn_blocking(move || Packed::sealed(&file, &sealing)).await??;
        let mut content = KeptContent {
            content: packed.name(),
            name,
            key,
            copies,
            holders: joined(on, &[]),
        };
        // Before anything is sent, so that no copy is anywhere without its key here.
        self.record(&content).await?;
        let peers = as_holders(self.peers(&content.holders).await?);
        let placement = place(&packed, &peers, usize::try_from(copies)?).await?;
        content.holders = joined(placement.on.clone(), &placement.partly);
        self.record(&content).await?;
        if placement.on.is_empty() {
            warn(&placement.faults);
            // The file is still here, so storing it later starts anew, and nothing is to be left of this.
            let begun = peers
                .into_iter()
                .filter(|peer| placement.partly.iter().any(|id| id == peer.id()))
                .collect::<Vec<_>>();
            let left = withdraw(content.content, &begun).await;
            if left.is_empty() {
                self.erase(content.content).await?;
                anyhow::bail!("no peer took the content");
            }
            anyhow::bail!(
                "no peer took all of the content, and {} may have part of it: run `cascade store forget {}` when they are reachable",
                left.len(),
                content.content
            );
        }
        Self::placed(&content, &placement)
    }

    async fn repair(&self, content: &str, on: &[String], copies: Option<u32>) -> Result<()> {
        let mut content = self.of_ours(content).await?;
        content.copies = copies.unwrap_or(content.copies);
        let had = content.holders.clone();
        content.holders = joined(content.holders, on);
        let peers = self.peers(&content.holders).await?;
        let left = Copies::open(
            content.content,
            as_holders(answering_first(peers.clone()).await),
        )
        .await?;
        let peers = as_holders(peers);
        self.record(&content).await?;
        let placement = place(&left, &peers, usize::try_from(content.copies)?).await?;
        // One that had a copy and is not reached may have it still.
        content.holders = joined(joined(had, &placement.on), &placement.partly);
        self.record(&content).await?;
        Self::placed(&content, &placement)
    }

    async fn share(&self, content: &str, with: &str, out: &Path) -> Result<()> {
        let content = self.of_ours(content).await?;
        anyhow::ensure!(!out.try_exists()?, "{} exists", out.display());
        let mut holders = Vec::new();
        for peer in self.peers(&content.holders).await? {
            match peer.share(content.content, with).await {
                Ok(()) => holders.push(peer.id().to_owned()),
                Err(error) => eprintln!("{}: {error}", peer.id()),
            }
        }
        anyhow::ensure!(
            !holders.is_empty(),
            "no peer that has a copy lets {with} read it"
        );
        let reference = Reference {
            content: content.content.to_string(),
            key: BASE64URL_NOPAD.encode(content.key.reveal()),
            holders,
        };
        cascade_private_fs::write_private_file(out, serde_json::to_string(&reference)?.as_bytes())
            .with_context(|| format!("writing {}", out.display()))?;
        println!("wrote {}: it holds the key", out.display());
        Ok(())
    }

    async fn unshare(&self, content: &str, with: &str) -> Result<()> {
        let content = self.of_ours(content).await?;
        let mut failed = 0_usize;
        for peer in self.peers(&content.holders).await? {
            match peer.unshare(content.content, with).await {
                Ok(true) => println!("{}: it no longer reads it", peer.id()),
                Ok(false) => println!("{}: it did not read it", peer.id()),
                Err(error) => {
                    failed += 1;
                    eprintln!("{}: {error}", peer.id());
                }
            }
        }
        anyhow::ensure!(
            failed == 0,
            "{failed} peer(s) may still let {with} read it: run this again when they are reachable"
        );
        Ok(())
    }

    async fn fetch(&self, content: &str, from: Vec<String>, out: &Path) -> Result<()> {
        let (name, key, holders) = if let Some(name) = Hash::parse(content) {
            self.recorded(name)
                .await?
                .map_or((name, None, Vec::new()), |kept| {
                    (name, Some(kept.key), kept.holders)
                })
        } else {
            let (name, key, holders) = read_reference(Path::new(content))?;
            (name, Some(key), holders)
        };
        let ids = joined(from, &holders);
        anyhow::ensure!(!ids.is_empty(), "name the peers to ask with --from");
        let copies = Copies::open(
            name,
            as_holders(answering_first(self.peers(&ids).await?).await),
        )
        .await?;
        anyhow::ensure!(!out.try_exists()?, "{} exists", out.display());
        // The file has its name only once it is whole.
        let mut arriving = out.as_os_str().to_owned();
        arriving.push(format!(".{}.arriving", std::process::id()));
        let arriving = PathBuf::from(arriving);
        let read = async {
            let mut file = tokio::fs::File::create_new(&arriving).await?;
            fetch(&copies, key.as_ref(), &mut file).await?;
            file.shutdown().await?;
            drop(file);
            tokio::fs::rename(&arriving, out).await?;
            Ok::<_, anyhow::Error>(())
        }
        .await;
        if read.is_err() {
            // What arrived is a beginning, and it may not be there at all.
            tokio::fs::remove_file(&arriving).await.ok();
        }
        read.with_context(|| format!("reading {name} into {}", out.display()))?;
        warn(&copies.faults());
        println!("wrote {}", out.display());
        Ok(())
    }

    async fn forget(&self, content: &str, anyway: bool) -> Result<()> {
        let mut content = self.of_ours(content).await?;
        let peers = as_holders(self.peers(&content.holders).await?);
        let mut left: Vec<String> = content
            .holders
            .iter()
            .filter(|id| peers.iter().all(|peer| peer.id() != *id))
            .cloned()
            .collect();
        let faults = withdraw(content.content, &peers).await;
        warn(&faults);
        left.extend(faults.into_iter().map(|fault| fault.holder));
        if !left.is_empty() && !anyway {
            let count = left.len();
            content.holders = left;
            self.record(&content).await?;
            anyhow::bail!(
                "{count} peer(s) may still have a copy, so the key is kept: run this again when they are reachable, or with --anyway"
            );
        }
        self.erase(content.content).await?;
        println!("forgotten: any copy that is left cannot be read");
        Ok(())
    }

    /// Removes a content and its key from the record.
    async fn erase(&self, content: Hash) -> Result<()> {
        let kept = Arc::clone(&self.kept);
        tokio::task::spawn_blocking(move || kept.forget(content)).await??;
        Ok(())
    }
}

fn read_reference(path: &Path) -> Result<(Hash, ContentKey, Vec<String>)> {
    let raw = std::fs::read_to_string(path).with_context(|| {
        format!(
            "{} is neither the name of a content nor a reference that can be read",
            path.display()
        )
    })?;
    let reference: Reference = serde_json::from_str(&raw)
        .with_context(|| format!("{} is not a reference", path.display()))?;
    let key = BASE64URL_NOPAD
        .decode(reference.key.as_bytes())
        .ok()
        .and_then(|bytes| ContentKey::from_bytes(&bytes))
        .with_context(|| format!("{} holds no key", path.display()))?;
    Ok((content_name(&reference.content)?, key, reference.holders))
}

/// Runs one of the commands.
///
/// # Errors
///
/// No peer-to-peer backend is configured, no peer did what was asked, or fewer copies were made than are wanted.
pub async fn run(ctx: &CliContext, command: StoreCommands) -> Result<()> {
    if matches!(command, StoreCommands::Kept) {
        let kept = record_of(ctx).list()?;
        if kept.is_empty() {
            println!("This machine stores nothing with its peers.");
        }
        for content in kept {
            println!(
                "{} {} ({} copies wanted, with {})",
                content.content,
                content.name,
                content.copies,
                content.holders.join(", ")
            );
        }
        return Ok(());
    }
    let owner = Owner::open(ctx)?;
    match command {
        StoreCommands::Kept => Ok(()),
        StoreCommands::Keep {
            file,
            on,
            copies,
            name,
        } => owner.keep(file, on, copies, name).await,
        StoreCommands::Repair {
            content,
            on,
            copies,
        } => owner.repair(&content, &on, copies).await,
        StoreCommands::Share { content, with, out } => owner.share(&content, &with, &out).await,
        StoreCommands::Unshare { content, with } => owner.unshare(&content, &with).await,
        StoreCommands::Fetch { content, from, out } => owner.fetch(&content, from, &out).await,
        StoreCommands::Forget { content, anyway } => owner.forget(&content, anyway).await,
    }
}
