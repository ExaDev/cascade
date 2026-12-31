use super::*;
use crate::node_fs::{S_IFDIR, S_IFREG};

/// A `struct fuse_in_header` for `opcode` on node 7 with request number 42.
fn header(opcode: u32) -> Vec<u8> {
    let mut out = Encoder::default();
    out.u32(0);
    out.u32(opcode);
    out.u64(42);
    out.u64(7);
    out.u32(1000);
    out.u32(1001);
    out.0.resize(OP_HEADER_AT, 0);
    out.0
}

fn decoded(opcode: u32, words: &[u32], payload: &[u8], check: impl FnOnce(Request<'_>)) {
    let mut input = Encoder::default();
    for &word in words {
        input.u32(word);
    }
    input.0.resize(128, 0);
    let header = header(opcode);
    let request = decode(RawRequest {
        header: &header,
        op_header: &input.0,
        payload,
    })
    .expect("a whole request");
    assert_eq!((request.unique, request.ino), (42, 7));
    check(request);
}

/// The two halves of a 64-bit field, in the order they lie in memory.
fn halves(value: u64) -> [u32; 2] {
    let bytes = value.to_ne_bytes();
    [
        u32::from_ne_bytes(bytes[..4].try_into().unwrap()),
        u32::from_ne_bytes(bytes[4..].try_into().unwrap()),
    ]
}

fn attr(ino: u64, mode: u32) -> NodeAttr {
    NodeAttr {
        ino,
        size: 5000,
        blocks: 10,
        accessed: Timestamp::default(),
        modified: Timestamp {
            seconds: 11,
            nanoseconds: 12,
        },
        changed: Timestamp::default(),
        mode,
        nlink: 1,
        uid: 501,
        gid: 502,
        rdev: 0,
    }
}

/// Who makes the requests of [`header`].
const CALLER: Option<Owner> = Some(Owner {
    uid: 1000,
    gid: 1001,
});

#[test]
fn requests_that_make_or_reserve_something_decode_into_their_operations() {
    let name = OsStr::new("made");
    // The umask takes bits away from the mode here too, and leaves the type.
    decoded(8, &[0o010_666, 5, 0o022], b"made\0", |request| {
        let (mode, device) = (0o010_644, 5);
        let owner = CALLER;
        assert_eq!(
            request.op,
            Op::MkNod {
                name,
                mode,
                device,
                owner
            }
        );
    });
    decoded(6, &[], b"made\0target\0", |request| {
        let (target, owner) = (OsStr::new("target"), CALLER);
        assert_eq!(
            request.op,
            Op::Symlink {
                name,
                target,
                owner
            }
        );
    });
    let [low, high] = halves(1 << 40);
    decoded(13, &[low, high], b"made\0", |request| {
        let node = 1 << 40;
        assert_eq!(request.op, Op::Link { node, name });
    });
    let ([handle_a, handle_b], [length_a, length_b]) = (halves(9), halves(4096));
    let words = [handle_a, handle_b, low, high, length_a, length_b, 3, 0];
    decoded(43, &words, &[], |request| {
        assert_eq!(
            request.op,
            Op::Allocate {
                handle: 9,
                offset: 1 << 40,
                length: 4096,
                mode: 3
            }
        );
    });
}

#[test]
fn requests_decode_into_their_operations() {
    decoded(1, &[], b"notes.txt\0", |request| {
        let name = OsStr::new("notes.txt");
        assert_eq!(request.op, Op::Lookup { name });
    });
    let [handle_a, handle_b] = halves(9);
    let [offset_a, offset_b] = halves(1 << 40);
    decoded(
        15,
        &[handle_a, handle_b, offset_a, offset_b, 4096],
        &[],
        |request| {
            let (handle, offset, size) = (9, 1 << 40, 4096);
            assert_eq!(
                request.op,
                Op::Read {
                    handle,
                    offset,
                    size
                }
            );
        },
    );
    // The payload area may be longer than the data that the request carries.
    decoded(
        16,
        &[handle_a, handle_b, offset_a, offset_b, 3, 1],
        b"abcdef",
        |request| {
            assert_eq!(
                request.op,
                Op::Write {
                    handle: 9,
                    offset: 1 << 40,
                    data: b"abc",
                    from_cache: true
                }
            );
            assert!(request.op.is_background());
        },
    );
    decoded(45, &[8, 0, 2], b"old\0new\0", |request| {
        let [low, high] = [8_u32.to_ne_bytes(), 0_u32.to_ne_bytes()];
        let new_parent = u64::from_ne_bytes([low, high].concat().try_into().unwrap());
        assert_eq!(
            request.op,
            Op::Rename {
                name: OsStr::new("old"),
                new_parent,
                new_name: OsStr::new("new"),
                flags: 2
            }
        );
    });
    // The umask takes bits away from the mode of a new file and of a new directory.
    decoded(35, &[2, 0o100_666, 0o022], b"made\0", |request| {
        assert_eq!(
            request.op,
            Op::Create {
                name: OsStr::new("made"),
                mode: 0o100_644,
                flags: 2,
                owner: CALLER
            }
        );
    });
    decoded(9, &[0o777, 0o027], b"dir\0", |request| {
        assert_eq!(
            request.op,
            Op::MkDir {
                name: OsStr::new("dir"),
                mode: 0o750,
                owner: CALLER
            }
        );
    });
    decoded(22, &[], b"user.key\0", |request| {
        assert_eq!(request.op, Op::Unsupported);
    });
}

#[test]
fn only_the_marked_attributes_change() {
    let mut words = vec![0_u32; 22];
    words[0] = valid::SIZE | valid::MODIFIED | valid::ACCESSED_NOW;
    words[4..6].copy_from_slice(&halves(1234));
    words[10..12].copy_from_slice(&halves(77));
    words[15] = 88;
    words[17] = 0o600;
    decoded(4, &words, &[], |request| {
        assert_eq!(
            request.op,
            Op::SetAttr(SetAttr {
                size: Some(1234),
                accessed: Some(NewTime::Now),
                modified: Some(NewTime::At(Timestamp {
                    seconds: 77,
                    nanoseconds: 88
                })),
                ..SetAttr::default()
            })
        );
    });
}

#[test]
fn a_request_shorter_than_its_operation_is_refused() {
    let raw = |opcode, op_header, payload| {
        decode(RawRequest {
            header: &header(opcode),
            op_header,
            payload,
        })
        .is_none()
    };
    assert!(raw(1, &[0; 128], b"no terminator"));
    assert!(raw(12, &[0; 128], b"only one name\0"));
    assert!(raw(15, &[0; 16], b""));
    let mut write = [0_u8; 128];
    write[16..20].copy_from_slice(&9_u32.to_ne_bytes());
    assert!(raw(16, &write, b"8 bytes!"));
}

#[test]
fn answers_have_the_sizes_the_kernel_checks() {
    let ttl = Duration::from_millis(1500);
    let encode = |reply, mode| encode_payload((7, (0, 0)), reply, ttl, mode);
    let file = attr(3, S_IFREG | 0o644);

    let entry = encode(Reply::Entry(file), OpenMode::Daemon);
    assert_eq!(entry.len(), 128);
    assert_eq!(u64_at(&entry, 0), Some(3));
    assert_eq!(u64_at(&entry, 16), Some(1));
    assert_eq!(u32_at(&entry, 32), Some(500_000_000));

    let got = encode(Reply::Attr(file), OpenMode::Daemon);
    assert_eq!(got.len(), 104);
    assert_eq!(u64_at(&got, 24), Some(5000), "size");
    assert_eq!(u64_at(&got, 48), Some(11), "modification time");
    assert_eq!(u32_at(&got, 68), Some(12), "its nanoseconds");
    assert_eq!(u32_at(&got, 76), Some(S_IFREG | 0o644));

    let opened = encode(Reply::Opened(9), OpenMode::Passthrough(4));
    assert_eq!(opened.len(), 16);
    assert_eq!(u32_at(&opened, 8), Some(1 << 7));
    assert_eq!(u32_at(&opened, 12), Some(4));
    let created = encode(Reply::Created(file, 9), OpenMode::Daemon);
    assert_eq!(created.len(), 144);
    assert_eq!(u64_at(&created, 128), Some(9));
    assert_eq!(u32_at(&created, 136), Some(0));

    assert_eq!(encode(Reply::Written(3), OpenMode::Daemon).len(), 8);
    let usage = crate::node_fs::Usage {
        blocks: 1,
        blocks_free: 2,
        blocks_available: 3,
        files: 4,
        files_free: 5,
        block_size: 4096,
        name_max: 255,
    };
    assert_eq!(encode(Reply::Usage(usage), OpenMode::Daemon).len(), 80);
    assert!(encode(Reply::Done, OpenMode::Daemon).is_empty());
}

#[test]
fn an_answer_header_carries_a_negated_error() {
    let ok = encode_header(42, Ok(128));
    assert_eq!(u32_at(&ok, 0), Some(144));
    assert_eq!(u32_at(&ok, 4), Some(0));
    assert_eq!(u64_at(&ok, 8), Some(42));
    let failed = encode_header(42, Err(FsError(libc::ENOENT)));
    assert_eq!(u32_at(&failed, 0), Some(16));
    assert_eq!(
        u32_at(&failed, 4).map(u32::cast_signed),
        Some(-libc::ENOENT)
    );
}

/// The positions and names in an encoded listing.
fn names(mut bytes: &[u8]) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    while !bytes.is_empty() {
        let position = u64_at(bytes, 8).unwrap();
        let length = u32_at(bytes, 16).unwrap() as usize;
        let name = String::from_utf8(bytes[24..24 + length].to_vec()).unwrap();
        out.push((position, name));
        bytes = &bytes[(24 + length).next_multiple_of(8)..];
    }
    out
}

#[test]
fn a_listing_resumes_where_the_buffer_filled() {
    let child = |ino, name: &str| NodeEntry {
        ino,
        mode: S_IFDIR,
        name: name.into(),
    };
    let children = vec![child(2, "a"), child(5, "bravo"), child(9, "c")];
    let list = |children: &[NodeEntry], from, size| {
        names(&encode_payload(
            (1, (from, size)),
            Reply::Children(children.to_vec().into()),
            Duration::ZERO,
            OpenMode::Daemon,
        ))
    };
    let whole: Vec<_> = [(1, "."), (2, ".."), (3, "a"), (6, "bravo"), (10, "c")]
        .map(|(position, name)| (position, name.to_owned()))
        .to_vec();
    assert_eq!(list(&children, 0, 4096), whole);

    // Three entries of 32 bytes fit, and the fourth starts the next request.
    assert_eq!(list(&children, 0, 100), whole[..3]);
    assert_eq!(list(&children, 3, 100), whole[3..]);
    // A child that was removed between the requests moves none of the others.
    assert_eq!(list(&children[1..], 3, 100), whole[3..]);
}

#[test]
fn a_command_names_its_commit_and_queue() {
    let area = command(42, 3);
    assert_eq!(u64_at(&area, 8), Some(42));
    assert_eq!(area[16..18], 3_u16.to_ne_bytes());
    assert!(area[18..].iter().all(|&byte| byte == 0));
}

#[test]
fn an_entry_header_ends_with_the_state_of_the_entry() {
    let mut header = vec![0; ENTRY_STATE_AT];
    for word in halves(1).into_iter().chain(halves(42)) {
        header.extend(word.to_ne_bytes());
    }
    header.extend(77_u32.to_ne_bytes());
    header.resize(ENTRY_HEADER_SIZE, 0);
    assert_eq!(entry_state(&header), Some((42, 77)));
    header[PAYLOAD_SIZE_RANGE].copy_from_slice(&5_u32.to_ne_bytes());
    assert_eq!(entry_state(&header), Some((42, 5)));
}

#[test]
fn processor_lists_are_counted() {
    assert_eq!(count_cpus("0-3\n"), Some(4));
    assert_eq!(count_cpus("0"), Some(1));
    assert_eq!(count_cpus("0-3,8,10-11"), Some(7));
    assert_eq!(count_cpus(""), None);
    assert_eq!(count_cpus("3-0"), None);
}

#[test]
fn the_connection_of_a_mount_is_its_device_minor() {
    let info = "36 25 0:33 / /mnt/with\\040space rw shared:1 - fuse fabric-cas rw\n\
                37 25 0:34 / /mnt/other rw - fuse fabric-cas rw\n\
                38 36 0:35 / /mnt/with\\040space rw - fuse fabric-cas rw\n";
    assert_eq!(connection_of(info, "/mnt/with space"), Some(35));
    assert_eq!(connection_of(info, "/mnt/other"), Some(34));
    assert_eq!(connection_of(info, "/mnt"), None);
}
