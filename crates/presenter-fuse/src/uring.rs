//! FUSE over `io_uring`: one thread that takes requests from the ring of each processor and answers them there.
//!
//! The kernel copies a request into the buffers of a ring entry, completes the command that the entry waits on, and copies the answer out while it runs the next command. It sends no request through the ring before every possible processor has an entry, and it holds back all requests until then, so the ring exists before the filesystem is mounted.

use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::SyncSender;

use io_uring::squeue::Entry128;
use io_uring::{IoUring, cqueue, opcode, types};

use crate::connection::Connection;
use crate::node_fs::{FsError, Op, Reply, Server};
use crate::passthrough::Backings;
use crate::wire::{self, OpenMode, RawRequest};

/// `FUSE_IO_URING_CMD_REGISTER`: hand an entry to the kernel and wait for its first request.
const REGISTER: u32 = 1;
/// `FUSE_IO_URING_CMD_COMMIT_AND_FETCH`: answer the request of an entry and wait for the next.
const COMMIT_AND_FETCH: u32 = 2;

/// The two buffers that the kernel fills, and the addresses it finds them at.
struct RingEntry {
    header: Box<[u8]>,
    payload: Box<[u8]>,
    /// Two `struct iovec`, kept as plain numbers so that the entry can move to the thread that serves it.
    vectors: Box<[usize; 4]>,
}

impl RingEntry {
    fn new(payload_size: usize) -> Self {
        let mut header = vec![0; wire::ENTRY_HEADER_SIZE].into_boxed_slice();
        let mut payload = vec![0; payload_size].into_boxed_slice();
        let vectors = Box::new([
            header.as_mut_ptr().expose_provenance(),
            header.len(),
            payload.as_mut_ptr().expose_provenance(),
            payload.len(),
        ]);
        Self {
            header,
            payload,
            vectors,
        }
    }

    fn request(&self) -> Option<(u64, wire::Request<'_>)> {
        let (commit, payload_size) = wire::entry_state(&self.header)?;
        let raw = RawRequest {
            header: self.header.get(..wire::OP_HEADER_AT)?,
            op_header: self.header.get(wire::OP_HEADER_AT..wire::ENTRY_STATE_AT)?,
            payload: self.payload.get(..payload_size)?,
        };
        Some((commit, wire::decode(raw)?))
    }

    /// Put an answer where the kernel looks for it.
    fn write_answer(&mut self, unique: u64, answer: Result<Vec<u8>, FsError>) {
        let outcome = answer.and_then(|answer| {
            let size = u32::try_from(answer.len()).ok();
            let room = self.payload.get_mut(..answer.len());
            let field = self.header.get_mut(wire::PAYLOAD_SIZE_RANGE);
            let (Some(size), Some(room), Some(field)) = (size, room, field) else {
                return Err(FsError(libc::EIO));
            };
            room.copy_from_slice(&answer);
            field.copy_from_slice(&size.to_ne_bytes());
            Ok(answer.len())
        });
        let header = wire::encode_header(unique, outcome);
        for (slot, byte) in self.header.iter_mut().zip(header) {
            *slot = byte;
        }
    }
}

/// A ring with its buffers, not yet known to any FUSE connection.
///
/// The field order matters: the ring is closed before the buffers are freed.
pub struct Ring {
    ring: IoUring<Entry128>,
    entries: Vec<RingEntry>,
}

impl std::fmt::Debug for Ring {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ring")
            .field("entries", &self.entries.len())
            .finish_non_exhaustive()
    }
}

impl Ring {
    /// Create a ring with one entry for every processor that this kernel could bring online, each with room for `payload_size` bytes.
    pub fn prepare(payload_size: usize) -> io::Result<Self> {
        let list = std::fs::read_to_string("/sys/devices/system/cpu/possible")?;
        let queues = wire::count_cpus(&list)
            .ok_or_else(|| io::Error::other(format!("not a list of processors: {list:?}")))?;
        let ring = IoUring::<Entry128>::builder()
            .setup_coop_taskrun()
            .build(u32::from(queues).next_power_of_two())?;
        Ok(Self {
            ring,
            entries: (0..queues).map(|_| RingEntry::new(payload_size)).collect(),
        })
    }
}

/// Aborts the FUSE connection when it is dropped, so that callers get an error in place of waiting for a server that has gone.
#[derive(Debug)]
struct AbortOnDrop(Option<Connection>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        if let Some(connection) = self.0.take() {
            connection.abort();
        }
    }
}

/// A backing file registered on the FUSE device, until it is dropped.
#[derive(Debug)]
struct RegisteredBacking {
    device: Arc<OwnedFd>,
    id: i32,
}

/// `struct fuse_backing_map`.
#[repr(C)]
struct BackingMap {
    fd: i32,
    flags: u32,
    padding: u64,
}

/// The type number of the ioctls on `/dev/fuse`.
const DEVICE_IOCTLS: u32 = 229;

impl RegisteredBacking {
    #[allow(unsafe_code)] // FUSE_DEV_IOC_BACKING_OPEN has no wrapper.
    fn open(device: &Arc<OwnedFd>, file: &File) -> io::Result<Self> {
        let map = BackingMap {
            fd: file.as_raw_fd(),
            flags: 0,
            padding: 0,
        };
        let request = libc::_IOW::<BackingMap>(DEVICE_IOCTLS, 1);
        // SAFETY: the kernel only reads `map`, which has the layout that the request number states, and both descriptors are open.
        let id = unsafe { libc::ioctl(device.as_raw_fd(), request, &raw const map) };
        if id <= 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            device: Arc::clone(device),
            id,
        })
    }
}

impl Drop for RegisteredBacking {
    #[allow(unsafe_code)] // FUSE_DEV_IOC_BACKING_CLOSE has no wrapper.
    fn drop(&mut self) {
        let request = libc::_IOW::<u32>(DEVICE_IOCTLS, 2);
        // SAFETY: the kernel only reads the 32-bit number, and the descriptor is open.
        let closed = unsafe { libc::ioctl(self.device.as_raw_fd(), request, &raw const self.id) };
        if closed != 0 {
            let error = io::Error::last_os_error();
            tracing::warn!(%error, "cannot release a FUSE backing file");
        }
    }
}

/// Whether the kernel ended a command because the connection has gone.
pub const fn is_disconnect(errno: i32) -> bool {
    matches!(errno, libc::ENOTCONN | libc::ECONNABORTED | libc::ECANCELED)
}

/// Move the entries whose request the kernel issued by itself to the front, and keep the order of arrival otherwise.
fn serve_background_first(waiting: &mut [u16], is_background: impl Fn(u16) -> bool) {
    waiting.sort_by_key(|&queue| !is_background(queue));
}

/// Serves one FUSE connection through its ring.
#[derive(Debug)]
pub struct RingServer {
    pub ring: Ring,
    pub device: Arc<OwnedFd>,
    pub server: Arc<Server>,
    pub passthrough: bool,
    pub connection: Connection,
}

impl RingServer {
    /// Register the ring, report on `ready` whether the kernel took it, and serve requests until the filesystem is unmounted.
    ///
    /// # Errors
    /// Fails when the kernel refuses a command for any reason but the end of the connection. The connection is aborted then.
    pub fn run(self, ready: &SyncSender<io::Result<()>>) -> io::Result<()> {
        let mut abort = AbortOnDrop(Some(self.connection));
        let mut worker = Worker {
            ring: self.ring,
            device: self.device,
            server: self.server,
            backings: self.passthrough.then(Backings::new),
        };
        let first = worker.register();
        let failed = first.is_err();
        let (first, outcome) = match first {
            Ok(first) => (first, Ok(())),
            Err(error) => (Vec::new(), Err(error)),
        };
        // The mount waits for this message, so only a mount that gave up has dropped the receiver.
        if ready.send(outcome).is_err() || failed {
            return Ok(());
        }
        worker.serve(first)?;
        abort.0 = None;
        Ok(())
    }
}

struct Worker {
    ring: Ring,
    device: Arc<OwnedFd>,
    server: Arc<Server>,
    /// `None` when the kernel is not to read backing files.
    backings: Option<Backings<RegisteredBacking>>,
}

impl Worker {
    /// Queue a command for the entry `queue`.
    #[allow(unsafe_code)] // Submission entries carry raw addresses.
    fn push(&mut self, operation: u32, queue: u16, commit: u64) -> io::Result<()> {
        let entry = self
            .ring
            .entries
            .get(usize::from(queue))
            .ok_or_else(|| io::Error::other("no such ring entry"))?;
        let command = opcode::UringCmd80::new(types::Fd(self.device.as_raw_fd()), operation)
            .cmd(wire::command(commit, queue))
            .addr(Some(entry.vectors.as_ptr().expose_provenance() as u64))
            .len(2)
            .build()
            .user_data(u64::from(queue));
        // SAFETY: the vectors and the buffers they name stay allocated until the ring is closed. This process touches the buffers of an entry only between the completion of its command and the next push for it, and the kernel copies to and from them only while this thread submits or waits.
        unsafe { self.ring.ring.submission().push(&command) }.map_err(io::Error::other)
    }

    fn completions(&mut self) -> Vec<cqueue::Entry> {
        self.ring.ring.completion().collect()
    }

    /// Hand every entry to the kernel, and return the requests that it already sent.
    fn register(&mut self) -> io::Result<Vec<cqueue::Entry>> {
        for queue in 0..u16::try_from(self.ring.entries.len()).map_err(io::Error::other)? {
            self.push(REGISTER, queue, 0)?;
        }
        self.ring.ring.submit()?;
        let first = self.completions();
        if let Some(refused) = first.iter().find(|done| done.result() < 0) {
            return Err(io::Error::from_raw_os_error(-refused.result()));
        }
        Ok(first)
    }

    fn serve(&mut self, mut completed: Vec<cqueue::Entry>) -> io::Result<()> {
        let mut registered = self.ring.entries.len();
        loop {
            let mut waiting = Vec::with_capacity(completed.len());
            for done in completed {
                let queue = u16::try_from(done.user_data()).map_err(io::Error::other)?;
                match -done.result() {
                    ..=0 => waiting.push(queue),
                    errno if is_disconnect(errno) => registered -= 1,
                    errno => return Err(io::Error::from_raw_os_error(errno)),
                }
            }
            serve_background_first(&mut waiting, |queue| self.is_background(queue));
            for queue in waiting {
                self.answer(queue)?;
            }
            if registered == 0 {
                return Ok(());
            }
            completed = self.completions();
            if completed.is_empty() {
                match self.ring.ring.submit_and_wait(1) {
                    Err(error) if error.kind() != io::ErrorKind::Interrupted => return Err(error),
                    _ => completed = self.completions(),
                }
            }
        }
    }

    fn entry(&self, queue: u16) -> Option<&RingEntry> {
        self.ring.entries.get(usize::from(queue))
    }

    fn is_background(&self, queue: u16) -> bool {
        self.entry(queue)
            .and_then(RingEntry::request)
            .is_some_and(|(_, request)| request.op.is_background())
    }

    /// Answer the request in the entry `queue` and submit the answer at once, so that no other request of the batch delays it.
    fn answer(&mut self, queue: u16) -> io::Result<()> {
        let (commit, request) = self
            .entry(queue)
            .and_then(RingEntry::request)
            .ok_or_else(|| io::Error::other("the kernel sent a request that cannot be decoded"))?;
        let (unique, ino, listing) = (request.unique, request.ino, request.listing);
        let resizes = matches!(request.op, Op::SetAttr(change) if change.size.is_some());
        let released = match request.op {
            Op::Release { handle } => Some(handle),
            _ => None,
        };

        let fs = Arc::clone(&self.server.fs);
        if resizes {
            fs.size_change_started(ino);
        }
        let reply = self.server.serve(ino, request.op);
        if let (Some(handle), Some(backings)) = (released, self.backings.as_mut()) {
            backings.release(ino, handle);
        }
        let answer = reply.map(|reply| {
            let mode = self.open_mode(ino, &reply);
            wire::encode_payload((ino, listing), reply, fs.time_to_live(), mode)
        });
        if let Some(entry) = self.ring.entries.get_mut(usize::from(queue)) {
            entry.write_answer(unique, answer);
        }
        self.push(COMMIT_AND_FETCH, queue, commit)?;
        self.ring.ring.submit()?;
        if resizes {
            fs.size_change_finished(ino);
        }
        self.server
            .traffic
            .ring_requests
            .fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn open_mode(&mut self, ino: u64, reply: &Reply) -> OpenMode {
        let (Reply::Opened(handle), Some(backings)) = (reply, self.backings.as_mut()) else {
            return OpenMode::Daemon;
        };
        match backings.acquire(ino, *handle, || {
            let file = self.server.fs.backing(ino, *handle);
            RegisteredBacking::open(&self.device, &*file.ok_or(io::ErrorKind::Unsupported)?)
        }) {
            Ok(backing) => OpenMode::Passthrough(backing.id),
            Err(error) => {
                tracing::debug!(%error, ino, "a file is read through this process");
                OpenMode::Daemon
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_requests_of_a_batch_go_first_in_order_of_arrival() {
        let mut waiting = [5, 2, 7, 1, 4];
        serve_background_first(&mut waiting, |queue| matches!(queue, 7 | 4));
        assert_eq!(waiting, [7, 4, 5, 2, 1]);
    }

    #[test]
    fn an_answer_that_does_not_fit_its_entry_becomes_an_error() {
        let mut entry = RingEntry::new(8);
        entry.write_answer(42, Ok(vec![1; 9]));
        let expected = wire::encode_header(42, Err(FsError(libc::EIO)));
        assert_eq!(entry.header[..wire::OUT_HEADER_SIZE], expected);
        entry.write_answer(42, Ok(vec![1; 8]));
        assert_eq!(
            entry.header[..wire::OUT_HEADER_SIZE],
            wire::encode_header(42, Ok(8))
        );
        assert_eq!(*entry.payload, [1; 8]);
    }
}
