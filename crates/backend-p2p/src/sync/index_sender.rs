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
use std::sync::atomic::{AtomicBool, Ordering};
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

/// Bytes an `Index` or `IndexUpdate` frame's length prefix adds to its body.
const FRAME_LENGTH_PREFIX: usize = 4;

/// One peer session's side of index sending: the bounded queue of index
/// frames the session's writer drains, whether the sender has started, a
/// wake-up for it, and the rows this peer sent that it need not be sent back.
#[derive(Debug)]
pub struct IndexSession {
    frames: mpsc::Sender<BepMessage>,
    started: AtomicBool,
    wake: Notify,
    /// Path to version vector of each row this peer sent that has not yet
    /// passed the sender. A row read back from the index at that path with
    /// that exact vector came from this peer unchanged, so the peer already
    /// holds it. A row merged or resolved here carries another vector and is
    /// sent, the sender included.
    echoes: StdMutex<HashMap<String, Vec<(u64, u64)>>>,
    /// Largest frame body the sender produces.
    frame_budget: usize,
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
        });
        (session, rx)
    }

    /// Record the rows of a frame this peer sent, before they are merged, so
    /// the sender does not send back any it stores unchanged.
    pub fn expect_echoes(&self, files: &[FileInfo]) {
        if let Ok(mut echoes) = self.echoes.lock() {
            for file in files {
                echoes.insert(file.name.clone(), file.version.counters.clone());
            }
        }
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
        tokio::spawn(async move {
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
    /// peer holds), or when the peer announced nothing (a peer that predates
    /// index states), it is sent the whole index.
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
    /// Rows go only to a peer that may read this folder. One that may not is
    /// sent an empty `Index`, the honest no-share answer, and nothing more
    /// while that lasts; the cursor stays put, so once access returns the
    /// rows written meanwhile follow in order.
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
            let readable = self.data_access_for(peer_device_id, caller_auth).await.read;
            if readable {
                if !self
                    .send_rows_after(&mut cursor, &mut opened, session)
                    .await?
                {
                    return Ok(());
                }
            } else {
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
            }
            tokio::select! {
                () = session.frames.closed() => return Ok(()),
                changed = written.changed() => {
                    if changed.is_err() {
                        return Ok(());
                    }
                }
                () = session.wake.notified() => {}
                () = tokio::time::sleep(ACCESS_RECHECK_INTERVAL), if !readable => {}
            }
        }
    }

    /// Send every row after `cursor`, in sequence order and cut into frames
    /// within the session's frame budget, and move `cursor` past them.
    /// Directory rows, which BEP carries implicitly, and rows the peer sent
    /// unchanged are passed over. Returns `false` once the session has
    /// closed.
    async fn send_rows_after(
        &self,
        cursor: &mut u64,
        opened: &mut bool,
        session: &IndexSession,
    ) -> Result<bool> {
        let empty = BepMessage::IndexUpdate {
            folder: self.folder_id.clone(),
            files: Vec::new(),
        };
        let overhead = encode_message(&empty)?
            .len()
            .saturating_sub(FRAME_LENGTH_PREFIX);
        let mut batch = Vec::new();
        let mut batch_len = overhead;
        loop {
            let after = i64::try_from(*cursor)
                .with_context(|| format!("index cursor {cursor} exceeds i64::MAX"))?;
            let rows = self.index.entries_after(after, ROWS_PER_READ)?;
            let Some(last) = rows.last() else {
                break;
            };
            let last_sequence =
                u64::try_from(last.row_version).context("negative row sequence in index")?;
            for entry in &rows {
                if entry.is_dir || session.is_echo(entry) {
                    continue;
                }
                let file = entry_to_file_info(entry)?;
                let len = encoded_file_info_len(&file)?;
                if overhead.saturating_add(len) > session.frame_budget {
                    // No frame can carry this row: a peer would reject it.
                    warn!(
                        target: "cascade::backend::p2p",
                        path = %entry.path,
                        encoded_len = len,
                        "index row too large for any frame, not sent",
                    );
                    continue;
                }
                if batch_len.saturating_add(len) > session.frame_budget {
                    if !self
                        .send_index_frame(std::mem::take(&mut batch), opened, session)
                        .await
                    {
                        return Ok(false);
                    }
                    batch_len = overhead;
                }
                batch_len = batch_len.saturating_add(len);
                batch.push(file);
            }
            *cursor = last_sequence;
        }
        if (!batch.is_empty() || !*opened) && !self.send_index_frame(batch, opened, session).await {
            return Ok(false);
        }
        Ok(true)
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
