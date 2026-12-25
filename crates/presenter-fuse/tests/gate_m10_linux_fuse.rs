#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::sync::Arc;

use cascade_presenter_fuse::io_uring_recall::{
    FuseQueueLane, OpenFdDescriptor, ProcessDescriptor, QueuedFuseOp, TaskFreezeState,
};
use cascade_presenter_fuse::live_mount::{
    CasFuseState, LiveCasFuseConfig, build_split_dax_mount_plan, mount_live_cas_fuse,
    parse_kernel_at_least_6_17, probe_linux_fuse_capabilities,
};
use cascade_presenter_fuse::split_dax::DaxBacking;

#[test]
fn m10_linux_fuse_caps_split_dax_and_recall_contract() {
    assert!(parse_kernel_at_least_6_17("7.0.0-1024-nvidia"));
    assert!(parse_kernel_at_least_6_17("6.17.1-generic"));
    assert!(!parse_kernel_at_least_6_17("6.12.0"));

    let mut linux_caps = probe_linux_fuse_capabilities();
    if !linux_caps.is_linux {
        linux_caps.is_linux = true;
        linux_caps.config_fuse_io_uring = true;
        linux_caps.config_fuse_passthrough = true;
        linux_caps.config_erofs_fs = true;
    }

    let small = build_split_dax_mount_plan(512 * 1024, 32 * 1024 * 1024, &linux_caps);
    assert_eq!(small.backing, DaxBacking::VirtioPmem);
    assert!(small.require_strict_flushes);

    let large = build_split_dax_mount_plan(4 * 1024 * 1024, 32 * 1024 * 1024, &linux_caps);
    assert_eq!(
        large.backing,
        DaxBacking::VirtioFsDax {
            window_bytes: 32 * 1024 * 1024
        }
    );

    let mut disabled = linux_caps;
    disabled.config_erofs_fs = false;
    let buffered = build_split_dax_mount_plan(4 * 1024 * 1024, 0, &disabled);
    assert_eq!(buffered.backing, DaxBacking::ErofsBuffered);

    let state = CasFuseState::new(true).unwrap();
    let (ino, digest) = state.put_file("hello.txt", b"fabric-cas-payload".to_vec());
    assert_eq!(state.digest_of("hello.txt"), Some(digest));

    let _backing = state.register_dax_mapping(digest, 16_384, 4096, true, 16 * 1024 * 1024);
    // Active mapping pins extent across unlink (`false` = retained until munmap).
    assert!(!state.unlink_dax_mapping(&digest).unwrap());

    state
        .enqueue_recall_op(QueuedFuseOp {
            op_id: 200,
            inode: ino,
            lane: FuseQueueLane::Foreground,
        })
        .unwrap();
    state
        .enqueue_recall_op(QueuedFuseOp {
            op_id: 100,
            inode: ino,
            lane: FuseQueueLane::Background,
        })
        .unwrap();

    let tasks = [
        ProcessDescriptor {
            pid: 11,
            state: TaskFreezeState::RunnableUser,
        },
        ProcessDescriptor {
            pid: 12,
            state: TaskFreezeState::BlockedSetlkw { file_inode: ino },
        },
    ];
    let fds = [OpenFdDescriptor {
        fd: 3,
        owner_pid: 11,
        inode: ino,
        posix_lock: Some((0, 4096)),
    }];
    let report = state.trigger_recall(&tasks, &fds).unwrap();
    assert_eq!(report.drained_ops_order, vec![100, 200]);
    assert_eq!(report.eintr_interrupted_pids, vec![12]);
    assert_eq!(report.recall_epoch, 2);
    assert_eq!(state.recall_epoch(), 2);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires /dev/fuse, fusermount3, and FABRIC_LIVE_FUSE=1"]
fn live_linux_dev_fuse_mount_read_write_and_recall() {
    if std::env::var("FABRIC_LIVE_FUSE").as_deref() != Ok("1") {
        return;
    }

    let caps = probe_linux_fuse_capabilities();
    assert!(caps.is_linux);
    assert!(caps.dev_fuse_present, "/dev/fuse must exist");
    assert!(caps.fusermount3_present, "fusermount3 must exist");
    assert!(caps.kernel_at_least_6_17, "kernel must be >= 6.17");
    assert!(caps.config_fuse_io_uring, "CONFIG_FUSE_IO_URING=y required");
    assert!(
        caps.config_fuse_passthrough,
        "CONFIG_FUSE_PASSTHROUGH=y required"
    );

    let state = Arc::new(CasFuseState::new(caps.config_fuse_io_uring).unwrap());
    let (seed_ino, seed_digest) = state.put_file("seed.txt", b"hello-from-cascade-cas\n".to_vec());
    assert_eq!(
        seed_digest,
        *blake3::hash(b"hello-from-cascade-cas\n").as_bytes()
    );

    let mount_dir = tempfile::tempdir().unwrap();
    let cfg = LiveCasFuseConfig::new(mount_dir.path());
    let mount = mount_live_cas_fuse(&cfg, Arc::clone(&state)).unwrap();

    let read_back = std::fs::read_to_string(mount.mount_point().join("seed.txt")).unwrap();
    assert_eq!(read_back, "hello-from-cascade-cas\n");

    let created_path = mount.mount_point().join("written.txt");
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(&created_path)
            .unwrap();
        f.write_all(b"m10-live-fuse-write").unwrap();
        f.sync_all().unwrap();
    }

    assert_eq!(
        state.get_file("written.txt").as_deref(),
        Some(b"m10-live-fuse-write".as_slice())
    );
    assert_eq!(
        state.digest_of("written.txt"),
        Some(*blake3::hash(b"m10-live-fuse-write").as_bytes())
    );

    let (tasks, fds) = state.default_writer_recall(std::process::id(), seed_ino);
    let recall = state.trigger_recall(&tasks, &fds).unwrap();
    assert_eq!(recall.recall_epoch, 2);

    mount.unmount().unwrap();
}

#[cfg(not(target_os = "linux"))]
#[test]
fn non_linux_mount_returns_clear_platform_error() {
    let state = Arc::new(CasFuseState::new(true).unwrap());
    let dir = tempfile::tempdir().unwrap();
    let cfg = LiveCasFuseConfig::new(dir.path());
    let err = mount_live_cas_fuse(&cfg, state).unwrap_err().to_string();
    assert!(err.contains("Linux"));
}
