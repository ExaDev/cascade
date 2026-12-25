//! `cascade store keep` and the other commands with which this machine stores content with its peers and reads what they have.
//!
//! What this machine stores for others (`store offer`, `store status`, `store publish` and so on) are capabilities, derived in [`super::capabilities`]. These are the other side: they reach peers over the peer-to-peer backend as `cascade remote` does, and keep the keys in this machine's own record.

use std::num::NonZeroU32;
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
    Fault, Hash, Holder, HolderError, Kept, Owner, OwnerError, Peers, Placed, Reachable, Reference,
};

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
        #[arg(long, default_value = COPIES)]
        copies: NonZeroU32,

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
        #[arg(long)]
        copies: Option<NonZeroU32>,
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

    async fn reach(&self) -> Result<(), HolderError> {
        self.holder().await.map(drop)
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

/// The peers of this machine's peer-to-peer backend.
struct Mesh {
    membership: Membership,
    backend: Arc<P2pBackend>,
    relayed: bool,
}

#[async_trait]
impl Peers for Mesh {
    /// Leaves out those their group does not admit. The others are all dialled at once, so several that are gone are waited for as long as one.
    async fn with_ids(&self, ids: &[String]) -> Result<Reachable> {
        let mut reachable = Reachable::default();
        for id in ids {
            if !self.membership.admits(&DeviceId::new(id)).await? {
                reachable.left_out.push(Fault {
                    holder: id.clone(),
                    reason: "the group it is linked to does not admit it".to_owned(),
                });
                continue;
            }
            let peer = Arc::new(Peer {
                id: id.clone(),
                backend: Arc::clone(&self.backend),
                relayed: self.relayed,
                connected: tokio::sync::Mutex::new(None),
            });
            let dialled = Arc::clone(&peer);
            // Whoever calls the peer is told how this went.
            tokio::spawn(async move { dialled.holder().await.map(drop) });
            reachable.holders.push(peer);
        }
        Ok(reachable)
    }
}

fn record_of(ctx: &CliContext) -> Kept {
    Kept::new(&ctx.config_dir.join("store").join("kept.db"))
}

fn owner_of(ctx: &CliContext) -> Result<Owner> {
    let config = super::remote::p2p_config(ctx)?;
    let mesh = Mesh {
        membership: Membership::new(&ctx.config_dir),
        relayed: config
            .get("relay_endpoints")
            .and_then(toml::Value::as_array)
            .is_some_and(|relays| !relays.is_empty()),
        backend: Arc::new(
            cascade_backend_p2p::open_from_config(&config)
                .context("opening the peer-to-peer backend")?,
        ),
    };
    Ok(Owner::new(record_of(ctx), Arc::new(mesh)))
}

fn content_name(text: &str) -> Result<Hash> {
    Hash::parse(text).with_context(|| format!("`{text}` is not the name of a content"))
}

fn warn(faults: &[Fault]) {
    for fault in faults {
        eprintln!("{fault}");
    }
}

/// Prints where a content is, and fails when that is fewer peers than it is to be on.
fn placed(placed: &Placed) -> Result<()> {
    warn(&placed.placement.faults);
    println!("{}", placed.content);
    for holder in &placed.placement.on {
        println!("  on {holder}");
    }
    anyhow::ensure!(
        placed.is_enough(),
        "{} of {} copies made: run `cascade store repair {}` with more peers",
        placed.placement.on.len(),
        placed.wanted,
        placed.content
    );
    Ok(())
}

fn list(ctx: &CliContext) -> Result<()> {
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
    Ok(())
}

async fn share(owner: &Owner, content: &str, with: &str, out: &Path) -> Result<()> {
    anyhow::ensure!(!out.try_exists()?, "{} exists", out.display());
    let (reference, faults) = owner.share(content_name(content)?, with).await?;
    warn(&faults);
    cascade_private_fs::write_private_file(out, reference.to_text()?.as_bytes())
        .with_context(|| format!("writing {}", out.display()))?;
    println!("wrote {}: it holds the key", out.display());
    Ok(())
}

async fn unshare(owner: &Owner, content: &str, with: &str) -> Result<()> {
    let mut failed = 0_usize;
    for (holder, answer) in owner.unshare(content_name(content)?, with).await? {
        match answer {
            Ok(true) => println!("{holder}: it no longer reads it"),
            Ok(false) => println!("{holder}: it did not read it"),
            Err(error) => {
                failed += 1;
                eprintln!("{holder}: {error}");
            }
        }
    }
    anyhow::ensure!(
        failed == 0,
        "{failed} peer(s) may still let {with} read it: run this again when they are reachable"
    );
    Ok(())
}

async fn fetch(owner: &Owner, content: &str, from: Vec<String>, out: &Path) -> Result<()> {
    let faults = if let Some(name) = Hash::parse(content) {
        owner.fetch(name, from, out).await?
    } else {
        let reference = std::fs::read_to_string(content).with_context(|| {
            format!("{content} is neither the name of a content nor a reference that can be read")
        })?;
        let reference = Reference::parse(&reference).with_context(|| content.to_owned())?;
        owner.fetch_shared(reference, from, out).await?
    };
    warn(&faults);
    println!("wrote {}", out.display());
    Ok(())
}

async fn forget(owner: &Owner, content: &str, anyway: bool) -> Result<()> {
    match owner.forget(content_name(content)?, anyway).await {
        Ok(faults) => warn(&faults),
        Err(error @ OwnerError::StillHeld { .. }) => {
            return Err(anyhow::Error::new(error)
                .context("run this again when they are reachable, or with --anyway"));
        }
        Err(error) => return Err(error.into()),
    }
    println!("forgotten: any copy that is left cannot be read");
    Ok(())
}

async fn keep(
    owner: &Owner,
    file: PathBuf,
    on: Vec<String>,
    copies: NonZeroU32,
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
    match owner.keep(file, name, on, copies).await {
        Ok(made) => placed(&made),
        Err(OwnerError::PartlyTaken {
            content,
            left,
            faults,
        }) => {
            warn(&faults);
            anyhow::bail!(
                "no peer took all of the content, and {} may have part of it: run `cascade store forget {content}` when they are reachable",
                left.len()
            )
        }
        Err(error) => Err(error.into()),
    }
}

/// Runs one of the commands.
///
/// # Errors
///
/// No peer-to-peer backend is configured, no peer did what was asked, or fewer copies were made than are wanted.
pub async fn run(ctx: &CliContext, command: StoreCommands) -> Result<()> {
    if matches!(command, StoreCommands::Kept) {
        return list(ctx);
    }
    let owner = owner_of(ctx)?;
    match command {
        StoreCommands::Kept => Ok(()),
        StoreCommands::Keep {
            file,
            on,
            copies,
            name,
        } => keep(&owner, file, on, copies, name).await,
        StoreCommands::Repair {
            content,
            on,
            copies,
        } => placed(&owner.repair(content_name(&content)?, &on, copies).await?),
        StoreCommands::Share { content, with, out } => share(&owner, &content, &with, &out).await,
        StoreCommands::Unshare { content, with } => unshare(&owner, &content, &with).await,
        StoreCommands::Fetch { content, from, out } => fetch(&owner, &content, from, &out).await,
        StoreCommands::Forget { content, anyway } => forget(&owner, &content, anyway).await,
    }
}
