//! The FUSE kernel ABI as the ring carries it: a request split into the common header, the header of its operation and a payload, and an answer split into a header and a payload.
//!
//! The layouts are those of `include/uapi/linux/fuse.h`. Every integer has the byte order of the host.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::time::Duration;

use crate::node_fs::{
    FsError, NewTime, NodeAttr, NodeEntry, Op, Owner, Reply, SetAttr, Timestamp, Usage,
    position_after,
};

/// Size of `struct fuse_out_header`.
pub const OUT_HEADER_SIZE: usize = 16;

/// `FOPEN_PASSTHROUGH`: the kernel reads the open file from its backing file.
pub const FOPEN_PASSTHROUGH: u32 = 1 << 7;

mod opcode {
    pub const LOOKUP: u32 = 1;
    pub const GETATTR: u32 = 3;
    pub const SETATTR: u32 = 4;
    pub const READLINK: u32 = 5;
    pub const SYMLINK: u32 = 6;
    pub const MKNOD: u32 = 8;
    pub const MKDIR: u32 = 9;
    pub const UNLINK: u32 = 10;
    pub const RMDIR: u32 = 11;
    pub const RENAME: u32 = 12;
    pub const LINK: u32 = 13;
    pub const OPEN: u32 = 14;
    pub const READ: u32 = 15;
    pub const WRITE: u32 = 16;
    pub const STATFS: u32 = 17;
    pub const RELEASE: u32 = 18;
    pub const FSYNC: u32 = 20;
    pub const FLUSH: u32 = 25;
    pub const OPENDIR: u32 = 27;
    pub const READDIR: u32 = 28;
    pub const RELEASEDIR: u32 = 29;
    pub const FSYNCDIR: u32 = 30;
    pub const CREATE: u32 = 35;
    pub const DESTROY: u32 = 38;
    pub const FALLOCATE: u32 = 43;
    pub const RENAME2: u32 = 45;
}

/// Bits of `fuse_setattr_in.valid`.
mod valid {
    pub const MODE: u32 = 1 << 0;
    pub const UID: u32 = 1 << 1;
    pub const GID: u32 = 1 << 2;
    pub const SIZE: u32 = 1 << 3;
    pub const ACCESSED: u32 = 1 << 4;
    pub const MODIFIED: u32 = 1 << 5;
    pub const HANDLE: u32 = 1 << 6;
    pub const ACCESSED_NOW: u32 = 1 << 7;
    pub const MODIFIED_NOW: u32 = 1 << 8;
}

/// `FUSE_WRITE_CACHE`: the page cache wrote the data back.
const WRITE_FROM_CACHE: u32 = 1 << 0;
/// `FUSE_FSYNC_FDATASYNC`.
const FSYNC_DATA_ONLY: u32 = 1 << 0;

/// The parts of a request that the kernel wrote into a ring entry.
#[derive(Debug, Clone, Copy)]
pub struct RawRequest<'a> {
    /// Starts with `struct fuse_in_header`.
    pub header: &'a [u8],
    /// Starts with the input structure of the operation, where it has one.
    pub op_header: &'a [u8],
    /// Names, link targets or data.
    pub payload: &'a [u8],
}

/// A decoded request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<'a> {
    /// Identifies the request in its answer.
    pub unique: u64,
    pub ino: u64,
    pub op: Op<'a>,
    /// Where a directory listing resumes and how many bytes of it fit; zero for every other operation.
    pub listing: (u64, u32),
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let field = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_ne_bytes(field.try_into().ok()?))
}

fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    let field = bytes.get(at..at.checked_add(8)?)?;
    Some(u64::from_ne_bytes(field.try_into().ok()?))
}

/// Split the first NUL-terminated name off `bytes`.
fn split_name(bytes: &[u8]) -> Option<(&OsStr, &[u8])> {
    let end = bytes.iter().position(|&byte| byte == 0)?;
    let rest = bytes.get(end.checked_add(1)?..)?;
    Some((OsStr::from_bytes(bytes.get(..end)?), rest))
}

fn decode_setattr(input: &[u8]) -> Option<SetAttr> {
    let set = u32_at(input, 0)?;
    let when = |chosen: u32, now: u32, seconds: usize, nanoseconds: usize| -> Option<_> {
        if set & now != 0 {
            return Some(Some(NewTime::Now));
        }
        if set & chosen == 0 {
            return Some(None);
        }
        Some(Some(NewTime::At(Timestamp {
            seconds: u64_at(input, seconds)?.cast_signed(),
            nanoseconds: u32_at(input, nanoseconds)?,
        })))
    };
    let word = |bit: u32, at: usize| -> Option<Option<u32>> {
        if set & bit == 0 {
            return Some(None);
        }
        u32_at(input, at).map(Some)
    };
    let double = |bit: u32, at: usize| -> Option<Option<u64>> {
        if set & bit == 0 {
            return Some(None);
        }
        u64_at(input, at).map(Some)
    };
    Some(SetAttr {
        handle: double(valid::HANDLE, 8)?,
        size: double(valid::SIZE, 16)?,
        accessed: when(valid::ACCESSED, valid::ACCESSED_NOW, 32, 56)?,
        modified: when(valid::MODIFIED, valid::MODIFIED_NOW, 40, 60)?,
        mode: word(valid::MODE, 68)?,
        uid: word(valid::UID, 76)?,
        gid: word(valid::GID, 80)?,
    })
}

fn decode_op(raw: RawRequest<'_>) -> Option<Op<'_>> {
    let (opcode, input, payload) = (u32_at(raw.header, 4)?, raw.op_header, raw.payload);
    let owner = Some(Owner {
        uid: u32_at(raw.header, 24)?,
        gid: u32_at(raw.header, 28)?,
    });
    let name = || split_name(payload).map(|(name, _)| name);
    Some(match opcode {
        opcode::LOOKUP => Op::Lookup { name: name()? },
        opcode::GETATTR => Op::GetAttr,
        opcode::SETATTR => Op::SetAttr(decode_setattr(input)?),
        opcode::READLINK => Op::ReadLink,
        opcode::SYMLINK => {
            let (name, rest) = split_name(payload)?;
            let (target, _) = split_name(rest)?;
            Op::Symlink {
                name,
                target,
                owner,
            }
        }
        opcode::MKDIR => Op::MkDir {
            mode: u32_at(input, 0)? & !u32_at(input, 4)?,
            name: name()?,
            owner,
        },
        opcode::MKNOD => Op::MkNod {
            mode: u32_at(input, 0)? & !u32_at(input, 8)?,
            device: u32_at(input, 4)?,
            name: name()?,
            owner,
        },
        opcode::UNLINK => Op::Unlink { name: name()? },
        opcode::RMDIR => Op::RmDir { name: name()? },
        opcode::RENAME | opcode::RENAME2 => {
            let (name, rest) = split_name(payload)?;
            let (new_name, _) = split_name(rest)?;
            Op::Rename {
                name,
                new_parent: u64_at(input, 0)?,
                new_name,
                flags: if opcode == opcode::RENAME2 {
                    u32_at(input, 8)?
                } else {
                    0
                },
            }
        }
        opcode::OPEN => Op::Open {
            flags: u32_at(input, 0)?.cast_signed(),
        },
        opcode::CREATE => Op::Create {
            flags: u32_at(input, 0)?.cast_signed(),
            mode: u32_at(input, 4)? & !u32_at(input, 8)?,
            name: name()?,
            owner,
        },
        opcode::READ => Op::Read {
            handle: u64_at(input, 0)?,
            offset: u64_at(input, 8)?,
            size: u32_at(input, 16)?,
        },
        opcode::WRITE => Op::Write {
            handle: u64_at(input, 0)?,
            offset: u64_at(input, 8)?,
            data: payload.get(..usize::try_from(u32_at(input, 16)?).ok()?)?,
            from_cache: u32_at(input, 20)? & WRITE_FROM_CACHE != 0,
        },
        opcode::FLUSH => Op::Flush {
            handle: u64_at(input, 0)?,
        },
        opcode::FSYNC => Op::Fsync {
            handle: u64_at(input, 0)?,
            data_only: u32_at(input, 8)? & FSYNC_DATA_ONLY != 0,
        },
        opcode::RELEASE => Op::Release {
            handle: u64_at(input, 0)?,
        },
        opcode::OPENDIR => Op::OpenDir,
        opcode::READDIR => Op::ReadDir {
            handle: u64_at(input, 0)?,
            from: u64_at(input, 8)?,
        },
        opcode::RELEASEDIR => Op::ReleaseDir {
            handle: u64_at(input, 0)?,
        },
        opcode::LINK => Op::Link {
            node: u64_at(input, 0)?,
            name: name()?,
        },
        opcode::FALLOCATE => Op::Allocate {
            handle: u64_at(input, 0)?,
            offset: u64_at(input, 8)?,
            length: u64_at(input, 16)?,
            mode: u32_at(input, 24)?,
        },
        opcode::STATFS => Op::Usage,
        opcode::FSYNCDIR | opcode::DESTROY => Op::Accept,
        _ => Op::Unsupported,
    })
}

/// Decode a request, or return `None` when it is shorter than its operation says, which the kernel never sends.
#[must_use]
pub fn decode(raw: RawRequest<'_>) -> Option<Request<'_>> {
    let opcode = u32_at(raw.header, 4)?;
    let listing = if opcode == opcode::READDIR {
        (u64_at(raw.op_header, 8)?, u32_at(raw.op_header, 16)?)
    } else {
        (0, 0)
    };
    Some(Request {
        unique: u64_at(raw.header, 8)?,
        ino: u64_at(raw.header, 16)?,
        op: decode_op(raw)?,
        listing,
    })
}

/// How the kernel is to serve reads and writes of a file that was just opened.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OpenMode {
    /// It asks this process.
    #[default]
    Daemon,
    /// It uses the backing file registered under this number.
    Passthrough(i32),
}

#[derive(Debug, Default)]
struct Encoder(Vec<u8>);

impl Encoder {
    fn u16(&mut self, value: u16) {
        self.0.extend_from_slice(&value.to_ne_bytes());
    }
    fn u32(&mut self, value: u32) {
        self.0.extend_from_slice(&value.to_ne_bytes());
    }
    fn u64(&mut self, value: u64) {
        self.0.extend_from_slice(&value.to_ne_bytes());
    }

    /// `struct fuse_attr`.
    fn attr(&mut self, attr: &NodeAttr) {
        let times = [attr.accessed, attr.modified, attr.changed];
        self.u64(attr.ino);
        self.u64(attr.size);
        self.u64(attr.blocks);
        for time in times {
            self.u64(time.seconds.cast_unsigned());
        }
        for time in times {
            self.u32(time.nanoseconds);
        }
        self.u32(attr.mode);
        self.u32(attr.nlink);
        self.u32(attr.uid);
        self.u32(attr.gid);
        self.u32(attr.rdev);
        self.u32(BLOCK_SIZE);
        self.u32(0);
    }

    /// `struct fuse_entry_out`.
    fn entry(&mut self, attr: &NodeAttr, ttl: Duration) {
        self.u64(attr.ino);
        // The generation: a node number is never given to a second node.
        self.u64(0);
        self.u64(ttl.as_secs());
        self.u64(ttl.as_secs());
        self.u32(ttl.subsec_nanos());
        self.u32(ttl.subsec_nanos());
        self.attr(attr);
    }

    /// `struct fuse_open_out`.
    fn open(&mut self, handle: u64, mode: OpenMode) {
        self.u64(handle);
        match mode {
            OpenMode::Daemon => {
                self.u32(0);
                self.u32(0);
            }
            OpenMode::Passthrough(backing) => {
                self.u32(FOPEN_PASSTHROUGH);
                self.u32(backing.cast_unsigned());
            }
        }
    }

    /// `struct fuse_kstatfs`.
    fn usage(&mut self, usage: &Usage) {
        self.u64(usage.blocks);
        self.u64(usage.blocks_free);
        self.u64(usage.blocks_available);
        self.u64(usage.files);
        self.u64(usage.files_free);
        self.u32(usage.block_size);
        self.u32(usage.name_max);
        self.u32(usage.block_size);
        self.0.resize(self.0.len() + 7 * 4, 0);
    }

    /// One `struct fuse_dirent`; false when it does not fit into `limit` bytes.
    fn dirent(&mut self, ino: u64, position: u64, mode: u32, name: &[u8], limit: usize) -> bool {
        let start = self.0.len();
        self.u64(ino);
        self.u64(position);
        self.u32(u32::try_from(name.len()).unwrap_or(u32::MAX));
        self.u32((mode & crate::node_fs::S_IFMT) >> 12);
        self.0.extend_from_slice(name);
        self.0.resize(self.0.len().next_multiple_of(8), 0);
        let fits = self.0.len() <= limit;
        if !fits {
            self.0.truncate(start);
        }
        fits
    }
}

/// Preferred size of a read or a write, as `st_blksize` reports it.
pub const BLOCK_SIZE: u32 = 4096;

fn encode_listing(ino: u64, children: &[NodeEntry], (from, size): (u64, u32)) -> Vec<u8> {
    let limit = usize::try_from(size).unwrap_or(usize::MAX);
    let mut out = Encoder::default();
    let dots = [(1, "."), (2, "..")];
    let fits = dots.iter().all(|&(position, name)| {
        position <= from
            || out.dirent(
                ino,
                position,
                crate::node_fs::S_IFDIR,
                name.as_bytes(),
                limit,
            )
    });
    if fits {
        let left = children
            .iter()
            .filter(|child| position_after(child.ino) > from);
        for child in left {
            let position = position_after(child.ino);
            if !out.dirent(
                child.ino,
                position,
                child.mode,
                child.name.as_bytes(),
                limit,
            ) {
                break;
            }
        }
    }
    out.0
}

/// Encode the payload of an answer to `request`.
#[must_use]
pub fn encode_payload(
    request: (u64, (u64, u32)),
    reply: Reply,
    ttl: Duration,
    mode: OpenMode,
) -> Vec<u8> {
    let (ino, listing) = request;
    let mut out = Encoder::default();
    match reply {
        Reply::Entry(attr) => out.entry(&attr, ttl),
        Reply::Attr(attr) => {
            out.u64(ttl.as_secs());
            out.u32(ttl.subsec_nanos());
            out.u32(0);
            out.attr(&attr);
        }
        Reply::Opened(handle) => out.open(handle, mode),
        Reply::Created(attr, handle) => {
            out.entry(&attr, ttl);
            out.open(handle, mode);
        }
        Reply::Data(data) => return data,
        Reply::Written(size) => {
            out.u32(size);
            out.u32(0);
        }
        Reply::Children(children) => return encode_listing(ino, &children, listing),
        Reply::Usage(usage) => out.usage(&usage),
        Reply::Done => {}
    }
    out.0
}

/// Encode `struct fuse_out_header`. Its length covers the header and the payload.
#[must_use]
pub fn encode_header(unique: u64, outcome: Result<usize, FsError>) -> [u8; OUT_HEADER_SIZE] {
    let (payload, error) = match outcome {
        Ok(payload) => (payload, 0),
        Err(FsError(errno)) => (0, errno.saturating_neg()),
    };
    let length = u32::try_from(OUT_HEADER_SIZE.saturating_add(payload)).unwrap_or(u32::MAX);
    let mut out = Encoder::default();
    out.u32(length);
    out.u32(error.cast_unsigned());
    out.u64(unique);
    let mut header = [0; OUT_HEADER_SIZE];
    header.copy_from_slice(&out.0);
    header
}

/// Bytes of `struct fuse_uring_req_header`: a request header, an operation header and `struct fuse_uring_ent_in_out`.
pub const ENTRY_HEADER_SIZE: usize = 288;
/// Where the operation header starts in an entry header.
pub const OP_HEADER_AT: usize = 128;
/// Where `struct fuse_uring_ent_in_out` starts in an entry header.
pub const ENTRY_STATE_AT: usize = 256;

/// The commit number and the payload length that the kernel left in an entry header.
#[must_use]
pub fn entry_state(header: &[u8]) -> Option<(u64, usize)> {
    let commit = u64_at(header, ENTRY_STATE_AT + 8)?;
    let payload = u32_at(header, ENTRY_STATE_AT + 16)?;
    Some((commit, usize::try_from(payload).ok()?))
}

/// The field of an entry header that holds the payload length of an answer.
pub const PAYLOAD_SIZE_RANGE: std::ops::Range<usize> = ENTRY_STATE_AT + 16..ENTRY_STATE_AT + 20;

/// The command area of a submission: `struct fuse_uring_cmd_req`.
#[must_use]
pub fn command(commit: u64, queue: u16) -> [u8; 80] {
    let mut out = Encoder::default();
    out.u64(0);
    out.u64(commit);
    out.u16(queue);
    let mut area = [0; 80];
    for (slot, byte) in area.iter_mut().zip(out.0) {
        *slot = byte;
    }
    area
}

/// Count the processors in a kernel list such as `0-3,8`.
#[must_use]
pub fn count_cpus(list: &str) -> Option<u16> {
    list.trim().split(',').try_fold(0_u16, |total, range| {
        let (low, high) = range.split_once('-').unwrap_or((range, range));
        let (low, high) = (low.parse::<u16>().ok()?, high.parse::<u16>().ok()?);
        total.checked_add(high.checked_sub(low)?.checked_add(1)?)
    })
}

/// The number of the FUSE connection behind `mount_point`, from `/proc/self/mountinfo`. The topmost mount is the last line that names the path.
#[must_use]
pub fn connection_of(mount_info: &str, mount_point: &str) -> Option<u32> {
    let device = mount_info
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(' ').skip(2);
            let device = fields.next()?;
            (unescape_octal(fields.nth(1)?) == mount_point.as_bytes()).then_some(device)
        })
        .next_back()?;
    device.split_once(':')?.1.parse().ok()
}

/// Decode the `\040` style escapes of `/proc/self/mountinfo`.
fn unescape_octal(field: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(field.len());
    let mut rest = field.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        let escaped = (byte == b'\\')
            .then(|| after.get(..3))
            .flatten()
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        if let Some(value) = escaped {
            out.push(value);
            rest = after.get(3..).unwrap_or_default();
        } else {
            out.push(byte);
            rest = after;
        }
    }
    out
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
