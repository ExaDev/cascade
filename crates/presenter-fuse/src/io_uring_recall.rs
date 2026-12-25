#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! Spike `S1` validation model for `CONFIG_FUSE_IO_URING` recall/quiesce semantics:
//! - Enforces `CONFIG_FUSE_IO_URING` capability presence (fail-closed if disabled)
//! - Drains `bg_queue` completely prior to FIFO `fg_queue` operations during recall
//! - `diff i_size` + `cachestat` clean-page check triggering `folio_zero_segment` tail zeroing
//! - Freeze-first `P_*` safe-parked exemptions, refused while a `PF_EXITING` task is unparked, `SETLKW` `-EINTR`, per-op vs unfrozen pin-proxy routing by the writers of the inode, and `INC_EPOCH` + POSIX `SETLK` re-assertion on unfreeze

use std::collections::{BTreeMap, VecDeque};
use std::error::Error;
use std::fmt;

/// Errors returned by [`IoUringRecallController`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoUringRecallError {
    /// Kernel configuration lacks `CONFIG_FUSE_IO_URING`.
    IoUringDisabled,
    /// `bg_queue` or `fg_queue` depth limit exceeded.
    QueueCapacityExceeded,
    /// Blocking lock call (`SETLKW`) interrupted by recall (`-EINTR`).
    InterruptedEintr(u32),
    /// The task with this PID is `PF_EXITING` and not parked, so the safe-parked closure does not hold.
    UnparkedExiting(u32),
}

impl fmt::Display for IoUringRecallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IoUringDisabled => write!(f, "CONFIG_FUSE_IO_URING is required but disabled"),
            Self::QueueCapacityExceeded => write!(f, "FUSE io_uring ring queue capacity exceeded"),
            Self::InterruptedEintr(pid) => {
                write!(f, "SETLKW caller pid={pid} interrupted with -EINTR")
            }
            Self::UnparkedExiting(pid) => {
                write!(f, "exiting task pid={pid} is not parked")
            }
        }
    }
}

impl Error for IoUringRecallError {}

/// Validated `CONFIG_FUSE_IO_URING` configuration parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuseIoUringConfig {
    pub config_fuse_io_uring: bool,
    pub max_bg_queue: usize,
    pub max_fg_queue: usize,
}

impl Default for FuseIoUringConfig {
    fn default() -> Self {
        Self {
            config_fuse_io_uring: true,
            max_bg_queue: 256,
            max_fg_queue: 256,
        }
    }
}

/// FUSE `io_uring` queue lane (`bg_queue` drained strictly before `fg_queue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FuseQueueLane {
    Background,
    Foreground,
}

/// Queued FUSE operation tracked during mount recall/quiesce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuedFuseOp {
    pub op_id: u64,
    pub inode: u64,
    pub lane: FuseQueueLane,
}

/// Kernel/task classification evaluated under freeze-first `P_*` rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskFreezeState {
    RunnableUser,
    KernelThread,
    /// `PF_EXITING`. Until it parks, its exit path can still take locks and write back pages, so nothing may be treated as quiesced around it.
    Exiting {
        parked: bool,
    },
    SafeParkedExempt,
    BlockedSetlkw {
        file_inode: u64,
    },
}

/// Tracked task descriptor inside the container/microVM during recall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessDescriptor {
    pub pid: u32,
    pub state: TaskFreezeState,
}

/// Open FD pin routing classification under recall/unfreeze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FdPinRoute {
    PerOpPin,
    UnfrozenPinProxy,
}

/// Tracked open file descriptor holding optional POSIX `SETLK` byte-range lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenFdDescriptor {
    pub fd: u64,
    pub owner_pid: u32,
    pub inode: u64,
    pub posix_lock: Option<(u64, u64)>,
}

/// What can still change the pages or the size of an inode without going through the daemon.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InodeWriters {
    /// Handles opened with `O_WRONLY`, `O_RDWR` or `O_TRUNC`, each counted until its `RELEASE`. A `FLUSH` ends none.
    pub open_wr_handles: u64,
    /// Writable shared mappings of the inode.
    pub i_mmap_writable: u64,
    /// `SETATTR(FATTR_SIZE)` requests received and not yet answered.
    pub setattr_size_in_flight: u64,
}

impl InodeWriters {
    /// Whether reads through the pin proxy are safe while tasks run.
    #[must_use]
    pub const fn allow_unfrozen_proxy(&self) -> bool {
        self.open_wr_handles == 0 && self.i_mmap_writable == 0 && self.setattr_size_in_flight == 0
    }
}

/// Outcome of freeze-first `P_*` classification + epoch/lock transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallQuiesceReport {
    pub recall_epoch: u64,
    pub drained_ops_order: Vec<u64>,
    pub safe_parked_pids: Vec<u32>,
    pub eintr_interrupted_pids: Vec<u32>,
    pub fd_routes: Vec<(u64, FdPinRoute)>,
}

/// Spike `S1` FUSE `io_uring` recall, `folio_zero_segment`, and freeze-first `P_*` state machine.
#[derive(Debug)]
pub struct IoUringRecallController {
    cfg: FuseIoUringConfig,
    recall_epoch: u64,
    bg_queue: VecDeque<QueuedFuseOp>,
    fg_queue: VecDeque<QueuedFuseOp>,
    pending_setlk_reassert: Vec<(u32, u64, u64, u64)>,
    writers: BTreeMap<u64, InodeWriters>,
}

impl IoUringRecallController {
    /// Construct a controller enforcing `CONFIG_FUSE_IO_URING`.
    ///
    /// # Errors
    /// Returns [`IoUringRecallError::IoUringDisabled`] when `cfg.config_fuse_io_uring == false`.
    pub const fn new(cfg: FuseIoUringConfig) -> Result<Self, IoUringRecallError> {
        if !cfg.config_fuse_io_uring {
            return Err(IoUringRecallError::IoUringDisabled);
        }
        Ok(Self {
            cfg,
            recall_epoch: 1,
            bg_queue: VecDeque::new(),
            fg_queue: VecDeque::new(),
            pending_setlk_reassert: Vec::new(),
            writers: BTreeMap::new(),
        })
    }

    /// Return the current monotonic recall / `INC_EPOCH` counter.
    #[must_use]
    pub const fn recall_epoch(&self) -> u64 {
        self.recall_epoch
    }

    /// The writers of `inode`, for whoever sees them come and go to keep up to date. An inode never recorded here has none.
    pub fn writers_mut(&mut self, inode: u64) -> &mut InodeWriters {
        self.writers.entry(inode).or_default()
    }

    /// Enqueue an operation onto either `bg_queue` or `fg_queue`.
    ///
    /// # Errors
    /// Returns [`IoUringRecallError::QueueCapacityExceeded`] if the lane depth limit is reached.
    pub fn enqueue(&mut self, op: QueuedFuseOp) -> Result<(), IoUringRecallError> {
        match op.lane {
            FuseQueueLane::Background => {
                if self.bg_queue.len() >= self.cfg.max_bg_queue {
                    return Err(IoUringRecallError::QueueCapacityExceeded);
                }
                self.bg_queue.push_back(op);
            }
            FuseQueueLane::Foreground => {
                if self.fg_queue.len() >= self.cfg.max_fg_queue {
                    return Err(IoUringRecallError::QueueCapacityExceeded);
                }
                self.fg_queue.push_back(op);
            }
        }
        Ok(())
    }

    /// Apply `diff i_size` + `cachestat` clean-page check and `folio_zero_segment` tail zeroing.
    ///
    /// Returns the number of page-tail bytes zeroed to prevent exposing stale tail bytes after shrink.
    #[must_use]
    pub fn apply_folio_zero_guard(
        old_i_size: u64,
        new_i_size: u64,
        cachestat_clean_tail_resident: bool,
        page_buf: &mut [u8],
    ) -> usize {
        if new_i_size >= old_i_size || !cachestat_clean_tail_resident || page_buf.is_empty() {
            return 0;
        }
        let page_len = u64::try_from(page_buf.len()).unwrap_or(u64::MAX);
        let tail_offset_u64 = new_i_size % page_len;
        let tail_offset = usize::try_from(tail_offset_u64).unwrap_or(0);
        if let Some(tail_slice) = page_buf.get_mut(tail_offset..) {
            let count = tail_slice.len();
            for b in tail_slice {
                *b = 0;
            }
            return count;
        }
        0
    }

    /// Drain `bg_queue` strictly before `fg_queue`, classify `P_*` tasks, interrupt `SETLKW`
    /// with `-EINTR`, assign `PerOpPin` vs `UnfrozenPinProxy`, and advance `INC_EPOCH`.
    ///
    /// A descriptor gets `UnfrozenPinProxy` only when its owner keeps running and its inode has no [`InodeWriters`], whichever task they belong to.
    ///
    /// # Errors
    /// Returns [`IoUringRecallError::UnparkedExiting`] while an exiting task is not parked. The recall has then not started: the queues, the recorded locks and the epoch are as they were, and the call can be repeated once the task has parked or gone.
    pub fn quiesce_and_recall(
        &mut self,
        tasks: &[ProcessDescriptor],
        open_fds: &[OpenFdDescriptor],
    ) -> Result<RecallQuiesceReport, IoUringRecallError> {
        if let Some(task) = tasks
            .iter()
            .find(|t| t.state == TaskFreezeState::Exiting { parked: false })
        {
            return Err(IoUringRecallError::UnparkedExiting(task.pid));
        }

        let mut drained_ops_order =
            Vec::with_capacity(self.bg_queue.len().saturating_add(self.fg_queue.len()));
        while let Some(op) = self.bg_queue.pop_front() {
            drained_ops_order.push(op.op_id);
        }
        while let Some(op) = self.fg_queue.pop_front() {
            drained_ops_order.push(op.op_id);
        }

        let mut safe_parked_pids = Vec::new();
        let mut eintr_interrupted_pids = Vec::new();
        let mut frozen_pids = Vec::new();

        for t in tasks {
            match t.state {
                TaskFreezeState::KernelThread
                | TaskFreezeState::Exiting { .. }
                | TaskFreezeState::SafeParkedExempt => {
                    safe_parked_pids.push(t.pid);
                }
                TaskFreezeState::BlockedSetlkw { .. } => {
                    eintr_interrupted_pids.push(t.pid);
                    safe_parked_pids.push(t.pid);
                }
                TaskFreezeState::RunnableUser => {
                    frozen_pids.push(t.pid);
                }
            }
        }

        let mut fd_routes = Vec::with_capacity(open_fds.len());
        for fd_desc in open_fds {
            let is_frozen = frozen_pids.contains(&fd_desc.owner_pid);
            let no_writers = self
                .writers
                .get(&fd_desc.inode)
                .is_none_or(InodeWriters::allow_unfrozen_proxy);
            let route = if !is_frozen && no_writers {
                FdPinRoute::UnfrozenPinProxy
            } else {
                FdPinRoute::PerOpPin
            };
            fd_routes.push((fd_desc.fd, route));
            if let Some((start, len)) = fd_desc.posix_lock {
                self.pending_setlk_reassert
                    .push((fd_desc.owner_pid, fd_desc.inode, start, len));
            }
        }

        // INC_EPOCH on quiesce boundary before re-mounting / resuming.
        self.recall_epoch = self.recall_epoch.saturating_add(1);

        Ok(RecallQuiesceReport {
            recall_epoch: self.recall_epoch,
            drained_ops_order,
            safe_parked_pids,
            eintr_interrupted_pids,
            fd_routes,
        })
    }

    /// Re-assert POSIX `SETLK` byte-range locks recorded before recall upon unfreeze.
    pub fn reassert_posix_locks_on_unfreeze(&mut self) -> Vec<(u32, u64, u64, u64)> {
        std::mem::take(&mut self.pending_setlk_reassert)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_disabled_config_fuse_io_uring() {
        let disabled = FuseIoUringConfig {
            config_fuse_io_uring: false,
            ..FuseIoUringConfig::default()
        };
        assert_eq!(
            IoUringRecallController::new(disabled).unwrap_err(),
            IoUringRecallError::IoUringDisabled
        );
    }

    #[test]
    fn drains_bg_before_fg_zeroes_tail_and_handles_freeze_first_p_states() {
        let mut ctrl = IoUringRecallController::new(FuseIoUringConfig::default()).unwrap();
        assert_eq!(ctrl.recall_epoch(), 1);

        // Interleave foreground and background ops -> bg_queue MUST drain strictly before fg_queue!
        ctrl.enqueue(QueuedFuseOp {
            op_id: 101,
            inode: 1,
            lane: FuseQueueLane::Foreground,
        })
        .unwrap();
        ctrl.enqueue(QueuedFuseOp {
            op_id: 1,
            inode: 2,
            lane: FuseQueueLane::Background,
        })
        .unwrap();
        ctrl.enqueue(QueuedFuseOp {
            op_id: 102,
            inode: 1,
            lane: FuseQueueLane::Foreground,
        })
        .unwrap();
        ctrl.enqueue(QueuedFuseOp {
            op_id: 2,
            inode: 3,
            lane: FuseQueueLane::Background,
        })
        .unwrap();

        let tasks = vec![
            ProcessDescriptor {
                pid: 10,
                state: TaskFreezeState::RunnableUser,
            },
            ProcessDescriptor {
                pid: 11,
                state: TaskFreezeState::KernelThread,
            },
            ProcessDescriptor {
                pid: 12,
                state: TaskFreezeState::SafeParkedExempt,
            },
            ProcessDescriptor {
                pid: 13,
                state: TaskFreezeState::BlockedSetlkw { file_inode: 55 },
            },
        ];
        let open_fds = vec![
            OpenFdDescriptor {
                fd: 3,
                owner_pid: 10,
                inode: 55,
                posix_lock: Some((0, 4096)),
            },
            OpenFdDescriptor {
                fd: 4,
                owner_pid: 12,
                inode: 77,
                posix_lock: None,
            },
        ];

        let report = ctrl.quiesce_and_recall(&tasks, &open_fds).unwrap();
        assert_eq!(report.recall_epoch, 2);
        assert_eq!(report.drained_ops_order, vec![1, 2, 101, 102]);
        assert_eq!(report.safe_parked_pids, vec![11, 12, 13]);
        assert_eq!(report.eintr_interrupted_pids, vec![13]);
        assert_eq!(
            report.fd_routes,
            vec![(3, FdPinRoute::PerOpPin), (4, FdPinRoute::UnfrozenPinProxy)]
        );

        let reasserted = ctrl.reassert_posix_locks_on_unfreeze();
        assert_eq!(reasserted, vec![(10, 55, 0, 4096)]);

        // folio_zero_segment tail zeroing when file shrinks & cachestat clean page is resident.
        let mut page = [0xABu8; 4096];
        let zeroed = IoUringRecallController::apply_folio_zero_guard(4096, 128, true, &mut page);
        assert_eq!(zeroed, 4096 - 128);
        assert!(page[..128].iter().all(|&b| b == 0xAB));
        assert!(page[128..].iter().all(|&b| b == 0));
    }

    const PROXIED_INODE: u64 = 77;

    const fn task(pid: u32, state: TaskFreezeState) -> ProcessDescriptor {
        ProcessDescriptor { pid, state }
    }

    const fn locked_fd(fd: u64, owner_pid: u32, inode: u64) -> OpenFdDescriptor {
        OpenFdDescriptor {
            fd,
            owner_pid,
            inode,
            posix_lock: Some((0, 1)),
        }
    }

    #[test]
    fn an_unparked_exiting_task_refuses_the_safe_parked_closure() {
        let mut ctrl = IoUringRecallController::new(FuseIoUringConfig::default()).unwrap();
        ctrl.enqueue(QueuedFuseOp {
            op_id: 1,
            inode: PROXIED_INODE,
            lane: FuseQueueLane::Background,
        })
        .unwrap();
        let fds = [locked_fd(3, 11, PROXIED_INODE)];
        let with_exiting = |parked| {
            [
                task(11, TaskFreezeState::SafeParkedExempt),
                task(12, TaskFreezeState::Exiting { parked }),
            ]
        };

        assert_eq!(
            ctrl.quiesce_and_recall(&with_exiting(false), &fds),
            Err(IoUringRecallError::UnparkedExiting(12))
        );
        assert_eq!(ctrl.recall_epoch(), 1, "a refused recall starts no epoch");
        assert_eq!(ctrl.reassert_posix_locks_on_unfreeze(), vec![]);

        let report = ctrl.quiesce_and_recall(&with_exiting(true), &fds).unwrap();
        assert_eq!(report.safe_parked_pids, vec![11, 12]);
        assert_eq!(
            report.drained_ops_order,
            vec![1],
            "a refused recall drains nothing"
        );
        assert_eq!(report.recall_epoch, 2);
    }

    #[test]
    fn a_writer_of_the_inode_refuses_the_unfrozen_pin_proxy() {
        // Descriptor 3 is on the inode under test and belongs to a task that keeps running. What writes the inode is another handle.
        let route = |writers: InodeWriters| {
            let mut ctrl = IoUringRecallController::new(FuseIoUringConfig::default()).unwrap();
            *ctrl.writers_mut(PROXIED_INODE) = writers;
            let report = ctrl
                .quiesce_and_recall(
                    &[task(11, TaskFreezeState::SafeParkedExempt)],
                    &[
                        locked_fd(3, 11, PROXIED_INODE),
                        locked_fd(4, 11, PROXIED_INODE + 1),
                    ],
                )
                .unwrap();
            assert_eq!(
                report.fd_routes[1],
                (4, FdPinRoute::UnfrozenPinProxy),
                "writers count for their own inode only"
            );
            report.fd_routes[0].1
        };
        let none = InodeWriters::default();

        assert_eq!(route(none), FdPinRoute::UnfrozenPinProxy);
        for writers in [
            InodeWriters {
                open_wr_handles: 1,
                ..none
            },
            InodeWriters {
                i_mmap_writable: 1,
                ..none
            },
            InodeWriters {
                setattr_size_in_flight: 1,
                ..none
            },
        ] {
            assert_eq!(route(writers), FdPinRoute::PerOpPin, "{writers:?}");
        }
    }
}
