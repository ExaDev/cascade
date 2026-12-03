//! The per-session index sender: one task per peer session that reads this
//! index from the database in sequence order and sends it to the peer, as
//! Syncthing does. Split out of `sync.rs` to keep that file under the
//! source-length cap; declared from there via `mod index_sender;`, so it is a
//! child module with full private access to `SyncEngine`.
//!
//! Every write to the [`FolderIndex`](crate::index::FolderIndex) draws its
//! sequence and commits its row in one step, and the sender reads rows after
//! its cursor in sequence order, so a peer receives this index's rows in
//! increasing sequence order whoever wrote them. The highest sequence the
//! peer records of this index therefore never passes a row it lacks.

use std::collections::HashMap;
use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use cascade_p2p::framed::MAX_FRAME_BODY;
use cascade_p2p::protocol::{encode_message, encoded_file_info_len};
use tokio::sync::Notify;

use super::{
    Arc, BepMessage, CallerAuthentication, Context, FileInfo, IndexEntry, IndexState, Result,
    SyncEngine, debug, entry_to_file_info, mpsc, warn,
};

/// Rows read from the index at a time while sending.
const ROWS_PER_READ: usize = 1024;

/// Index frames a session queues ahead of its writer. Each is at most
/// [`MAX_FRAME_BODY`] bytes, so this bounds the memory one session's index
/// sending holds; the sender waits while the queue is full.
const INDEX_FRAMES_QUEUED: usize = 2;

/// How often a sender whose peer may not read this folder asks again. Access
/// can return without any write to the index (a grant added, a token
/// re-presented on a new `ClusterConfig` wakes it at once), and the rows
/// written meanwhile are then sent from where the sender left off.
pub(super) const ACCESS_RECHECK_INTERVAL: Duration = Duration::from_secs(30);

/// How often a sender whose peer may read reads the index again with no
/// write signalled. The write signal is published by this process's own
/// index handle only, so a row another process commits to the same database
/// file (a second `cascade` command opening the backend) is otherwise not
/// sent until this process next writes; this bounds that delay.
pub(super) const EXTERNAL_WRITE_INTERVAL: Duration = Duration::from_secs(1);

/// Bytes an `Index` or `IndexUpdate` frame's length prefix adds to its body.
const FRAME_LENGTH_PREFIX: usize = 4;

/// Most rows a session remembers as sent by its peer and stored unchanged.
/// The sender settles each as it passes the row, so this is reached only
/// while the sender cannot send (the peer may not read); a row not recorded
/// beyond it is merely sent back to its sender, which ignores an equal row.
const ECHOES_HELD: usize = 4096;

/// One peer session's side of index sending: the bounded queue of index
/// frames the session's writer drains, whether the sender has started, a
/// wake-up for it, and the rows this peer sent that it need not be sent back.
#[derive(Debug)]
pub struct IndexSession {
    frames: mpsc::Sender<BepMessage>,
    started: AtomicBool,
    wake: Notify,
    /// Path to version vector of each row this peer sent that was stored
    /// unchanged and has not yet passed the sender, at most [`ECHOES_HELD`].
    /// A row read back from the index at that path with that exact vector
    /// came from this peer, so the peer already holds it. A row merged or
    /// resolved here carries another vector and is sent, the sender
    /// included.
    echoes: StdMutex<HashMap<String, Vec<(u64, u64)>>>,
    /// Largest frame body the sender produces.
    frame_budget: usize,
    /// The sequence of the peer's index this session reported holding in
    /// its `ClusterConfig`; the peer sends its rows above it.
    announced: AtomicU64,
    /// Whether rows from the peer were set aside during this session.
    set_aside: AtomicBool,
    /// The highest sequence of the peer's index among the rows taken from it
    /// in this session.
    taken_through: AtomicU64,
}

impl IndexSession {
    /// A session whose index frames fit [`MAX_FRAME_BODY`], with the receiver
    /// the session's writer drains them from.
    pub fn new() -> (Arc<Self>, mpsc::Receiver<BepMessage>) {
        Self::with_frame_budget(MAX_FRAME_BODY)
    }

    /// A session whose index frame bodies are at most `frame_budget` bytes.
    pub fn with_frame_budget(frame_budget: usize) -> (Arc<Self>, mpsc::Receiver<BepMessage>) {
        let (frames, rx) = mpsc::channel(INDEX_FRAMES_QUEUED);
        let session = Arc::new(Self {
            frames,
            started: AtomicBool::new(false),
            wake: Notify::new(),
            echoes: StdMutex::new(HashMap::new()),
            frame_budget,
            announced: AtomicU64::new(0),
            set_aside: AtomicBool::new(false),
            taken_through: AtomicU64::new(0),
        });
        (session, rx)
    }

    /// Record that `entry`, a row this peer sent, is about to be stored
    /// unchanged, so the sender does not send it back. Called before the row
    /// is written, so the sender cannot read it first.
    pub fn expect_echo(&self, entry: &IndexEntry) {
        if let Ok(mut echoes) = self.echoes.lock()
            && (echoes.len() < ECHOES_HELD || echoes.contains_key(&entry.path))
        {
            echoes.insert(entry.path.clone(), entry.version.clone());
        }
    }

    /// How many rows the session remembers as its peer's, unsettled.
    #[cfg(test)]
    pub fn echoes_held(&self) -> usize {
        self.echoes.lock().map_or(0, |echoes| echoes.len())
    }

    /// Record the sequence of the peer's index this session reported holding.
    pub fn note_announced(&self, sequence: u64) {
        self.announced.store(sequence, Ordering::Release);
    }

    /// Note that rows from the peer were set aside during this session.
    pub fn note_set_aside(&self) {
        self.set_aside.store(true, Ordering::Release);
    }

    /// Note that rows up to `sequence` of the peer's index were taken from
    /// it in this session.
    pub fn note_taken(&self, sequence: u64) {
        self.taken_through.fetch_max(sequence, Ordering::AcqRel);
    }

    /// Whether the rows set aside from `held_from` on have since been sent
    /// again and taken: this session reported holding less than `held_from`,
    /// set no row aside itself, and has taken rows reaching `held_from`. The
    /// peer sends its rows in sequence order, so every row it holds from the
    /// reported sequence up to that point has been taken. An empty `Index`
    /// (the peer will not let this node read) or a session that drops before
    /// reaching `held_from` leaves the hold in place.
    pub fn has_resent(&self, held_from: u64) -> bool {
        held_from != 0
            && self.announced.load(Ordering::Acquire) < held_from
            && !self.set_aside.load(Ordering::Acquire)
            && self.taken_through.load(Ordering::Acquire) >= held_from
    }

    /// Whether `entry` is a row this peer sent, stored unchanged. Any row at
    /// a recorded path settles that path's record.
    fn is_echo(&self, entry: &IndexEntry) -> bool {
        self.echoes
            .lock()
            .ok()
            .and_then(|mut echoes| echoes.remove(&entry.path))
            .is_some_and(|version| version == entry.version)
    }
}

impl SyncEngine {
    /// Answer a peer's `ClusterConfig`: on the session's first, start its
    /// index sender from the sequence the peer holds of this index (see
    /// [`Self::opening_since`]); on any later one, only wake the sender, since
    /// the peer's access may have changed with the token it presented.
    pub(crate) fn start_index_sender(
        &self,
        peer_device_id: &str,
        caller_auth: CallerAuthentication,
        index_states: &[IndexState],
        session: &Arc<IndexSession>,
    ) -> Result<()> {
        if session.started.swap(true, Ordering::AcqRel) {
            session.wake.notify_one();
            return Ok(());
        }
        let since = self.opening_since(peer_device_id, index_states)?;
        let engine = self.clone();
        let peer = peer_device_id.to_string();
        let session = session.clone();
        self.spawn_tracked(async move {
            if let Err(e) = engine
                .run_index_sender(&peer, caller_auth, since, &session)
                .await
            {
                warn!(
                    target: "cascade::backend::p2p",
                    peer = %peer,
                    error = %e,
                    "index sender stopped",
                );
            }
        });
        Ok(())
    }

    /// The sequence of this index above which a peer is sent rows, from the
    /// index states in its `ClusterConfig`, following the BEP v1 delta index
    /// exchange.
    ///
    /// The peer's entry for its own index records that index's id here
    /// (restarting the held sequence when the id changed, as after a reset).
    /// Its entry for this node's index says how much of it the peer holds,
    /// which counts only when the peer's id for this index matches this
    /// index's id and the sequence is one this index has reached; otherwise
    /// (this index was reset, or restored from a backup older than what the
    /// peer holds and not written past it since), or when the peer announced
    /// nothing (a peer that predates index states), it is sent the whole
    /// index.
    ///
    /// A restored index that has been written past the peer's sequence again
    /// before the two reconnect is not detected: the restore keeps the index
    /// id, and the sequences the peer holds now name different rows, so the
    /// rows written here between the backup and the peer's sequence are not
    /// sent. Detecting that needs the peer to say which row it holds at that
    /// sequence, a change to the wire format.
    pub(crate) fn opening_since(
        &self,
        peer_device_id: &str,
        index_states: &[IndexState],
    ) -> Result<u64> {
        let ours = self.device_id().to_string();
        let highest =
            u64::try_from(self.index.max_version()?).context("negative row sequence in index")?;
        let mut since = 0;
        for state in index_states.iter().filter(|s| s.folder == self.folder_id) {
            if state.device_id == peer_device_id && state.index_id != 0 {
                self.index
                    .set_peer_index_id(peer_device_id, state.index_id)?;
            } else if state.device_id == ours
                && state.index_id == self.index.index_id()?
                && state.max_sequence <= highest
            {
                since = state.max_sequence;
            }
        }
        Ok(since)
    }

    /// Send this index to the peer from sequence `since` onward until the
    /// session closes: the rows there are now, then each row as it is
    /// written. The first frame is an `Index`, the rest `IndexUpdate`s.
    ///
    /// Rows go only to a peer that may read this folder, checked before every
    /// frame. One that may not is sent an empty `Index`, the honest no-share
    /// answer, and nothing more while that lasts; the cursor stays after the
    /// last row sent, so once access returns the rows written meanwhile
    /// follow in order.
    ///
    /// Fails, ending index sending for the session, on a row too large for
    /// any frame: the cursor never passes a row the peer was not sent. Local
    /// writes refuse such rows (see [`Self::check_row_fits_frame`]).
    async fn run_index_sender(
        &self,
        peer_device_id: &str,
        caller_auth: CallerAuthentication,
        since: u64,
        session: &IndexSession,
    ) -> Result<()> {
        let mut written = self.index.subscribe();
        let mut cursor = since;
        let mut opened = false;
        loop {
            // Mark the current write seen before reading, so a write that
            // lands during the read wakes the next pass.
            written.borrow_and_update();
            let pass = self
                .send_rows_after(
                    peer_device_id,
                    caller_auth,
                    &mut cursor,
                    &mut opened,
                    session,
                )
                .await?;
            let readable = match pass {
                Pass::Closed => return Ok(()),
                Pass::Sent => true,
                Pass::Denied => {
                    debug!(
                        target: "cascade::backend::p2p",
                        peer = %peer_device_id,
                        folder = %self.folder_id,
                        "data:read denied, sending the peer no index rows",
                    );
                    if !opened
                        && !self
                            .send_index_frame(Vec::new(), &mut opened, session)
                            .await
                    {
                        return Ok(());
                    }
                    false
                }
            };
            tokio::select! {
                () = session.frames.closed() => return Ok(()),
                changed = written.changed() => {
                    if changed.is_err() {
                        return Ok(());
                    }
                }
                () = session.wake.notified() => {}
                () = tokio::time::sleep(if readable {
                    EXTERNAL_WRITE_INTERVAL
                } else {
                    ACCESS_RECHECK_INTERVAL
                }) => {}
            }
        }
    }

    /// Send every row after `cursor`, in sequence order and cut into frames
    /// within the session's frame budget, moving `cursor` to the last row
    /// each sent frame covers. Directory rows, which BEP carries implicitly,
    /// and rows the peer sent unchanged are passed over. Read access is
    /// checked before each frame, and sending stops at the first denial.
    async fn send_rows_after(
        &self,
        peer_device_id: &str,
        caller_auth: CallerAuthentication,
        cursor: &mut u64,
        opened: &mut bool,
        session: &IndexSession,
    ) -> Result<Pass> {
        let overhead = self.index_frame_overhead()?;
        let mut batch = Vec::new();
        let mut batch_len = overhead;
        // The last row read, and the last row the batch accounts for (sent
        // in it, or passed over before its last row).
        let mut read_through = *cursor;
        let mut batch_through = *cursor;
        loop {
            let after = i64::try_from(read_through)
                .with_context(|| format!("index cursor {read_through} exceeds i64::MAX"))?;
            let rows = self.index.entries_after(after, ROWS_PER_READ)?;
            if rows.is_empty() {
                break;
            }
            for entry in &rows {
                let sequence =
                    u64::try_from(entry.row_version).context("negative row sequence in index")?;
                read_through = sequence;
                if entry.is_dir || session.is_echo(entry) {
                    batch_through = sequence;
                    continue;
                }
                let file = entry_to_file_info(entry)?;
                let len = encoded_file_info_len(&file)?;
                let oversized = overhead.saturating_add(len) > session.frame_budget;
                if (oversized || batch_len.saturating_add(len) > session.frame_budget)
                    && (!batch.is_empty() || !*opened)
                {
                    let pass = self
                        .flush_rows(peer_device_id, caller_auth, &mut batch, opened, session)
                        .await;
                    if pass != Pass::Sent {
                        return Ok(pass);
                    }
                    *cursor = batch_through;
                    batch_len = overhead;
                }
                if oversized {
                    anyhow::bail!(
                        "index row {} encodes to {len} bytes, more than one frame carries; \
                         no further rows are sent to this peer",
                        entry.path,
                    );
                }
                batch_len = batch_len.saturating_add(len);
                batch.push(file);
                batch_through = sequence;
            }
        }
        if !batch.is_empty() || !*opened {
            let pass = self
                .flush_rows(peer_device_id, caller_auth, &mut batch, opened, session)
                .await;
            if pass != Pass::Sent {
                return Ok(pass);
            }
        }
        *cursor = batch_through;
        Ok(Pass::Sent)
    }

    /// Send `batch` as one frame if the peer may read this folder, emptying
    /// it.
    async fn flush_rows(
        &self,
        peer_device_id: &str,
        caller_auth: CallerAuthentication,
        batch: &mut Vec<FileInfo>,
        opened: &mut bool,
        session: &IndexSession,
    ) -> Pass {
        if !self.data_access_for(peer_device_id, caller_auth).await.read {
            return Pass::Denied;
        }
        if self
            .send_index_frame(std::mem::take(batch), opened, session)
            .await
        {
            Pass::Sent
        } else {
            Pass::Closed
        }
    }

    /// Bytes of an index frame body carrying no rows.
    fn index_frame_overhead(&self) -> Result<usize> {
        let empty = BepMessage::IndexUpdate {
            folder: self.folder_id.clone(),
            files: Vec::new(),
        };
        Ok(encode_message(&empty)?
            .len()
            .saturating_sub(FRAME_LENGTH_PREFIX))
    }

    /// Fail when `entry` is too large for any index frame, so it could never
    /// reach a peer. Local writes check this before writing a row.
    pub(crate) fn check_row_fits_frame(&self, entry: &IndexEntry) -> Result<()> {
        let len = encoded_file_info_len(&entry_to_file_info(entry)?)?;
        let body = self.index_frame_overhead()?.saturating_add(len);
        if body > MAX_FRAME_BODY {
            anyhow::bail!(
                "{} has too many blocks to sync: its index row would encode to {body} bytes, \
                 over the {MAX_FRAME_BODY}-byte frame limit",
                entry.path,
            );
        }
        Ok(())
    }

    /// Queue one index frame, an `Index` if it is the session's first and an
    /// `IndexUpdate` otherwise, waiting while the queue is full. Returns
    /// `false` once the session has closed.
    async fn send_index_frame(
        &self,
        files: Vec<FileInfo>,
        opened: &mut bool,
        session: &IndexSession,
    ) -> bool {
        let folder = self.folder_id.clone();
        let frame = if *opened {
            BepMessage::IndexUpdate { folder, files }
        } else {
            BepMessage::Index { folder, files }
        };
        *opened = true;
        session.frames.send(frame).await.is_ok()
    }
}

/// How a pass of sending rows ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// Every row there was has been sent.
    Sent,
    /// The peer may not read this folder; rows from the cursor on are unsent.
    Denied,
    /// The session has closed.
    Closed,
}
