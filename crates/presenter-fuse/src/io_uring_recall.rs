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
//! - Freeze-first `P_*` safe-parked exemptions, `SETLKW` `-EINTR`, per-op vs unfrozen
//!   pin-proxy routing, and `INC_EPOCH` + POSIX `SETLK` re-assertion on unfreeze

use std::collections::VecDeque;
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
}

impl fmt::Display for IoUringRecallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IoUringDisabled => write!(f, "CONFIG_FUSE_IO_URING is required but disabled"),
            Self::QueueCapacityExceeded => write!(f, "FUSE io_uring ring queue capacity exceeded"),
            Self::InterruptedEintr(pid) => {
                write!(f, "SETLKW caller pid={pid} interrupted with -EINTR")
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
    Exiting,
    SafeParkedExempt,
    BlockedSetlkw { file_inode: u64 },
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
        })
    }

    /// Return the current monotonic recall / `INC_EPOCH` counter.
    #[must_use]
    pub const fn recall_epoch(&self) -> u64 {
        self.recall_epoch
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
    pub fn quiesce_and_recall(
        &mut self,
        tasks: &[ProcessDescriptor],
        open_fds: &[OpenFdDescriptor],
    ) -> RecallQuiesceReport {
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
                | TaskFreezeState::Exiting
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
            let route = if is_frozen {
                FdPinRoute::PerOpPin
            } else {
                FdPinRoute::UnfrozenPinProxy
            };
            fd_routes.push((fd_desc.fd, route));
            if let Some((start, len)) = fd_desc.posix_lock {
                self.pending_setlk_reassert.push((
                    fd_desc.owner_pid,
                    fd_desc.inode,
                    start,
                    len,
                ));
            }
        }

        // INC_EPOCH on quiesce boundary before re-mounting / resuming.
        self.recall_epoch = self.recall_epoch.saturating_add(1);

        RecallQuiesceReport {
            recall_epoch: self.recall_epoch,
            drained_ops_order,
            safe_parked_pids,
            eintr_interrupted_pids,
            fd_routes,
        }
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

        let report = ctrl.quiesce_and_recall(&tasks, &open_fds);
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
}
