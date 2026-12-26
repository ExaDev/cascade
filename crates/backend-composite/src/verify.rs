//! What this node has verified of other machines' copies, and which targets
//! have stopped confirming theirs.
//!
//! A machine target counts as a copy of a file only once it has said, through
//! the holdings exchange, that it holds every block of the version this node
//! holds, and as a copy of some of its blocks once it has said which it holds.
//! A named target that never gets there (a full disk, a fetch that
//! keeps failing, a pass that never reaches the file, a peer too old to
//! answer) would leave the file short for ever, so each pass also watches
//! every queried target's progress:
//!
//! - **Progress is counted in blocks.** Each answer carries the target's count
//!   of blocks stored from its peers. A target owing unverified copies whose
//!   count did not move between consecutive answers had an idle pass.
//! - **Stalled after [`IDLE_PASSES_BEFORE_PROMOTION`] idle passes in a row**,
//!   or for one file after it reported an error fetching that file on as many
//!   passes in a row, or when it cannot answer at all.
//! - **Promotion is decided by every node alike.** Placement treats a stalled
//!   target as down for the files it stalled on, so the rendezvous ranking
//!   names the next target; that node finds itself named and fetches, with no
//!   coordinator. A stalled target stays in the report and is asked again
//!   with exponential backoff (every 2, 4, ... [`MAX_BACKOFF_PASSES`] passes);
//!   once it confirms or makes progress it is live again.
//!
//! Every bound is a count of passes or blocks, never elapsed time.

use std::collections::HashMap;

use cascade_engine::holdings::{
    HolderBlocks, IndexSet, PeerHoldings, PeerQueryError, StalledTarget,
};

/// Consecutive passes in which a target owing unverified copies moved no
/// block (or failed the same file) before placement promotes the next target.
///
/// One idle pass is not enough: a target walks its files serially, and
/// between two of this node's passes it may be between files, so its counter
/// can stand still for one pass while it is healthy. Two in a row means it
/// fetched nothing for a whole pass of its own.
pub const IDLE_PASSES_BEFORE_PROMOTION: u32 = 2;

/// The longest gap, in passes, between questions to a stalled target.
pub const MAX_BACKOFF_PASSES: u64 = 64;

/// One target's progress as this node has seen it.
#[derive(Debug, Default)]
struct Watch {
    /// The target's fetched-block counter at its last answer.
    progress: Option<u64>,
    /// Consecutive idle passes.
    idle: u32,
    /// Why it is behind, reported once when it changes.
    cause: Option<String>,
    /// The first pass it is asked again in, while stalled.
    next_query: u64,
    /// Passes between questions while stalled.
    backoff: u64,
}

/// The verification state one composite keeps across passes.
#[derive(Debug, Default)]
pub struct Ledger {
    /// Passes run.
    pub pass: u64,
    /// Per target name.
    watches: HashMap<String, Watch>,
    /// Consecutive passes each (target, path) reported a fetch error.
    path_errors: HashMap<(String, String), u32>,
    /// The last answer per path and target, named after the target.
    copies: HashMap<String, Vec<HolderBlocks>>,
    /// Which blocks each target that has part of a file has, per path.
    maps: HashMap<String, Vec<(String, IndexSet)>>,
}

impl Ledger {
    /// Start a pass.
    pub const fn begin_pass(&mut self) {
        self.pass += 1;
    }

    /// Whether `target` should be asked this pass: always while it is
    /// healthy, on its backoff schedule while stalled.
    pub fn due(&self, target: &str) -> bool {
        self.watches
            .get(target)
            .is_none_or(|w| w.idle < IDLE_PASSES_BEFORE_PROMOTION || self.pass >= w.next_query)
    }

    /// Whether placement should treat `target` as down for `path`.
    pub fn stalled(&self, target: &str, path: &str) -> bool {
        self.watches
            .get(target)
            .is_some_and(|w| w.idle >= IDLE_PASSES_BEFORE_PROMOTION)
            || self
                .path_errors
                .get(&(target.to_owned(), path.to_owned()))
                .is_some_and(|n| *n >= IDLE_PASSES_BEFORE_PROMOTION)
    }

    /// Take what `target` answered about `asked`: each path's holdings.
    pub fn record(&mut self, target: &str, asked: &[String], answer: &PeerHoldings) {
        for path in asked {
            let held = answer
                .holdings
                .iter()
                .find(|(answered, _)| answered == path)
                .map(|(_, held)| held);
            let key = (target.to_owned(), path.clone());
            match held {
                Some(h) => {
                    let mut h = h.clone();
                    target.clone_into(&mut h.holder);
                    if h.error.is_some() {
                        *self.path_errors.entry(key).or_default() += 1;
                    } else {
                        self.path_errors.remove(&key);
                    }
                    self.set_copy(path, h);
                    let map = answer
                        .maps
                        .iter()
                        .find(|(answered, _)| answered == path)
                        .map(|(_, map)| map.clone());
                    self.set_map(path, target, map);
                }
                None if answer.failure.is_none() => {
                    // The peer has no row for the path yet.
                    self.path_errors.remove(&key);
                    self.drop_copy(path, target);
                }
                None => {}
            }
        }
    }

    /// Take `target`'s progress since it was last asked. `owes` is whether it
    /// lacks blocks that placement names it for, so a target that has all of
    /// its share of a split file owes nothing.
    pub fn note_progress(&mut self, target: &str, owes: bool, answer: &PeerHoldings) {
        let pass = self.pass;
        let watch = self.watches.entry(target.to_owned()).or_default();
        let (idle, cause) = match (&answer.failure, answer.progress) {
            (Some(failure), _) => (true, Some(cause_of(failure))),
            (None, Some(progress)) => {
                let moved = watch.progress != Some(progress);
                watch.progress = Some(progress);
                (owes && !moved, None)
            }
            // Every path was answered from a confirmed copy: nothing owed.
            (None, None) => (false, None),
        };
        if idle {
            watch.idle = watch.idle.saturating_add(1);
        } else {
            watch.idle = 0;
            watch.backoff = 0;
        }
        let stalled = watch.idle >= IDLE_PASSES_BEFORE_PROMOTION;
        if stalled {
            watch.backoff = (watch.backoff * 2).clamp(2, MAX_BACKOFF_PASSES);
            watch.next_query = pass + watch.backoff;
        }
        let cause = cause.or_else(|| {
            stalled.then(|| {
                format!(
                    "no block fetched in {} placement passes while copies are owed",
                    watch.idle
                )
            })
        });
        if cause != watch.cause {
            if let Some(cause) = &cause {
                tracing::warn!(
                    target: "cascade::backend::composite",
                    target_name = %target,
                    %cause,
                    stalled,
                    "a placement target is not confirming copies"
                );
            } else {
                tracing::info!(
                    target: "cascade::backend::composite",
                    target_name = %target,
                    "a placement target is confirming copies again"
                );
            }
            watch.cause = cause;
        }
    }

    /// Forget what `target` said: it is not connected, so its copies count
    /// for nothing until it is back and answers again.
    pub fn disconnected(&mut self, target: &str) {
        for held in self.copies.values_mut() {
            held.retain(|h| h.holder != target);
        }
        for maps in self.maps.values_mut() {
            maps.retain(|(name, _)| name != target);
        }
    }

    /// The last answers about `path`, one per target.
    pub fn copies(&self, path: &str) -> &[HolderBlocks] {
        self.copies.get(path).map_or(&[], Vec::as_slice)
    }

    /// Which blocks of `path` each target that has part of it has.
    pub fn maps(&self, path: &str) -> &[(String, IndexSet)] {
        self.maps.get(path).map_or(&[], Vec::as_slice)
    }

    /// Whether any target is passed over for anything.
    pub fn any_stalled(&self) -> bool {
        let over = |passes: &u32| *passes >= IDLE_PASSES_BEFORE_PROMOTION;
        self.watches.values().any(|w| over(&w.idle)) || self.path_errors.values().any(over)
    }

    /// Why `target` is behind, if it is.
    pub fn cause(&self, target: &str) -> Option<&str> {
        self.watches.get(target).and_then(|w| w.cause.as_deref())
    }

    /// Every stalled target with its cause, by name.
    pub fn stalled_targets(&self) -> Vec<StalledTarget> {
        let mut stalled: Vec<StalledTarget> = self
            .watches
            .iter()
            .filter(|(_, w)| w.idle >= IDLE_PASSES_BEFORE_PROMOTION)
            .map(|(target, w)| StalledTarget {
                target: target.clone(),
                cause: w.cause.clone().unwrap_or_default(),
            })
            .collect();
        stalled.sort_by(|a, b| a.target.cmp(&b.target));
        stalled
    }

    /// Drop every path no longer live.
    pub fn retain_paths(&mut self, live: impl Fn(&str) -> bool) {
        self.copies.retain(|path, _| live(path));
        self.maps.retain(|path, _| live(path));
        self.path_errors.retain(|(_, path), _| live(path));
    }

    fn set_copy(&mut self, path: &str, held: HolderBlocks) {
        let copies = self.copies.entry(path.to_owned()).or_default();
        copies.retain(|h| h.holder != held.holder);
        copies.push(held);
    }

    fn drop_copy(&mut self, path: &str, target: &str) {
        if let Some(copies) = self.copies.get_mut(path) {
            copies.retain(|h| h.holder != target);
        }
        self.set_map(path, target, None);
    }

    fn set_map(&mut self, path: &str, target: &str, map: Option<IndexSet>) {
        if let Some(maps) = self.maps.get_mut(path) {
            maps.retain(|(name, _)| name != target);
            if maps.is_empty() {
                self.maps.remove(path);
            }
        }
        if let Some(map) = map {
            self.maps
                .entry(path.to_owned())
                .or_default()
                .push((target.to_owned(), map));
        }
    }
}

fn cause_of(failure: &PeerQueryError) -> String {
    failure.to_string()
}
