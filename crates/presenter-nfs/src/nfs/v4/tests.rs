//! Drives [`Nfs4Server`] with encoded COMPOUNDs, over a volume in memory.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::codec::{Reader, put_bitmap, put_bool, put_opaque, put_u32, put_u64};
use super::compound::{Nfs4Server, UnstableWrites};
#[allow(clippy::wildcard_imports)] // The module is the protocol's table of numbers.
use super::proto::*;
use super::state::{LEASE, Owner, Replay, StateId, StateTable, Turn};
use crate::nfs::volume::{
    AttributeChange, Attributes, Space, Stability, Volume, VolumeError, VolumeResult, child_path,
    parent_path,
};

/// Files in memory, where a write is unstable until it is committed. The attributes never tell one content from another of the same size, which is the worst that a volume may do.
#[derive(Debug, Default)]
struct MemoryVolume {
    /// `None` is a directory.
    entries: Mutex<BTreeMap<String, Option<Vec<u8>>>>,
    commits: Mutex<Vec<String>>,
    commits_fail: AtomicBool,
    read_only: bool,
}

impl MemoryVolume {
    fn file<T>(&self, path: &str, action: impl FnOnce(&mut Vec<u8>) -> T) -> VolumeResult<T> {
        match self.entries.lock().unwrap().get_mut(path) {
            Some(Some(content)) => Ok(action(content)),
            Some(None) => Err(VolumeError::IsDirectory),
            None => Err(VolumeError::NotFound),
        }
    }

    fn insert(&self, path: &str, entry: Option<Vec<u8>>) -> VolumeResult<()> {
        let mut entries = self.entries.lock().unwrap();
        if entries.contains_key(path) {
            return Err(VolumeError::Exists);
        }
        entries.insert(path.to_owned(), entry);
        Ok(())
    }
}

impl Volume for MemoryVolume {
    fn writable(&self) -> bool {
        !self.read_only
    }

    fn space(&self) -> VolumeResult<Space> {
        Ok(Space {
            total: 100,
            free: 50,
        })
    }

    fn attributes(&self, path: &str) -> VolumeResult<Attributes> {
        let attributes = |is_dir, size| Attributes {
            is_dir,
            size,
            executable: is_dir,
            change: size,
            modified: None,
        };
        if path == "/" {
            return Ok(attributes(true, 0));
        }
        match self.entries.lock().unwrap().get(path) {
            Some(Some(content)) => Ok(attributes(false, content.len() as u64)),
            Some(None) => Ok(attributes(true, 0)),
            None => Err(VolumeError::NotFound),
        }
    }

    fn list(&self, path: &str) -> VolumeResult<Vec<String>> {
        let entries = self.entries.lock().unwrap();
        Ok(entries
            .keys()
            .filter(|entry| parent_path(entry) == Some(path))
            .map(|entry| entry.rsplit('/').next().unwrap().to_owned())
            .collect())
    }

    fn read(&self, path: &str, offset: u64, len: u32) -> VolumeResult<Vec<u8>> {
        self.file(path, |content| {
            let start = usize::try_from(offset).unwrap().min(content.len());
            let end = (start + len as usize).min(content.len());
            content[start..end].to_vec()
        })
    }

    fn write(
        &self,
        path: &str,
        offset: u64,
        data: &[u8],
        durable: bool,
    ) -> VolumeResult<Stability> {
        if durable && self.commits_fail.load(Ordering::SeqCst) {
            return Err(VolumeError::Io);
        }
        self.file(path, |content| {
            let start = usize::try_from(offset).unwrap();
            let end = start + data.len();
            if content.len() < end {
                content.resize(end, 0);
            }
            content[start..end].copy_from_slice(data);
            if durable {
                Stability::Durable
            } else {
                Stability::Unstable
            }
        })
    }

    fn commit(&self, path: &str) -> VolumeResult<()> {
        if self.commits_fail.load(Ordering::SeqCst) {
            return Err(VolumeError::Io);
        }
        self.commits.lock().unwrap().push(path.to_owned());
        Ok(())
    }

    fn create_file(&self, path: &str) -> VolumeResult<()> {
        self.insert(path, Some(Vec::new()))
    }

    fn create_dir(&self, path: &str) -> VolumeResult<()> {
        self.insert(path, None)
    }

    fn set_attributes(&self, path: &str, change: &AttributeChange) -> VolumeResult<()> {
        if let Some(size) = change.size {
            self.file(path, |content| {
                content.resize(usize::try_from(size).unwrap(), 0);
            })?;
        }
        Ok(())
    }

    fn remove(&self, path: &str) -> VolumeResult<()> {
        if !self.list(path)?.is_empty() {
            return Err(VolumeError::NotEmpty);
        }
        self.entries
            .lock()
            .unwrap()
            .remove(path)
            .map(drop)
            .ok_or(VolumeError::NotFound)
    }

    fn rename(&self, from: &str, to: &str) -> VolumeResult<()> {
        let mut entries = self.entries.lock().unwrap();
        entries.remove(to);
        let moved: Vec<String> = entries
            .keys()
            .filter(|path| *path == from || path.starts_with(&child_path(from, "")))
            .cloned()
            .collect();
        for path in moved {
            let entry = entries.remove(&path).unwrap();
            entries.insert(format!("{to}{}", &path[from.len()..]), entry);
        }
        Ok(())
    }
}

type Handle = Vec<u8>;
type Result4 = Result<Vec<u8>, (u32, Vec<u8>)>;

const USER: u32 = 501;

struct Harness {
    volume: Arc<MemoryVolume>,
    server: Nfs4Server,
    root: Handle,
}

/// Builds the arguments of an operation.
fn args(build: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut out = Vec::new();
    build(&mut out);
    out
}

fn compound(minor_version: u32, tag: &[u8], operations: &[(u32, Vec<u8>)]) -> Vec<u8> {
    args(|out| {
        put_opaque(out, tag);
        put_u32(out, minor_version);
        put_u32(out, u32::try_from(operations.len()).unwrap());
        for (operation, arguments) in operations {
            put_u32(out, *operation);
            out.extend_from_slice(arguments);
        }
    })
}

/// A client with an open-owner and a lock-owner of one name.
struct Client {
    id: u64,
    name: &'static [u8],
    seqid: u32,
}

#[derive(Clone)]
struct Opened {
    state: Vec<u8>,
    file: Handle,
}

impl Harness {
    fn new() -> Self {
        Self::over(MemoryVolume::default())
    }

    fn over(volume: MemoryVolume) -> Self {
        Self::with(volume, UnstableWrites::AwaitCommit)
    }

    fn with(volume: MemoryVolume, unstable_writes: UnstableWrites) -> Self {
        let volume = Arc::new(volume);
        let server = Nfs4Server::new(volume.clone(), unstable_writes, 0x0102_0304_0506_0708);
        let mut harness = Self {
            volume,
            server,
            root: Vec::new(),
        };
        let reply = harness.reply(
            0,
            &[(OP_PUTROOTFH, Vec::new()), (OP_GETFH, Vec::new())],
            USER,
        );
        let mut results = Reader::new(&reply);
        // The status, the tag, the count, and the results of PUTROOTFH and GETFH.
        for word in [NFS4_OK, 0, 2, OP_PUTROOTFH, NFS4_OK, OP_GETFH, NFS4_OK] {
            assert_eq!(results.u32(), Ok(word));
        }
        harness.root = results.opaque().unwrap().to_vec();
        harness
    }

    fn reply(&self, minor_version: u32, operations: &[(u32, Vec<u8>)], user: u32) -> Vec<u8> {
        self.server
            .compound(&compound(minor_version, b"", operations), Some(user))
            .unwrap()
    }

    /// Runs one operation with the last of `handles` as the current filehandle and the one before it saved.
    fn run_as(&self, user: u32, handles: &[&Handle], operation: u32, args: Vec<u8>) -> Result4 {
        let mut operations = Vec::new();
        for handle in handles {
            operations.push((OP_SAVEFH, Vec::new()));
            operations.push((OP_PUTFH, self::args(|out| put_opaque(out, handle))));
        }
        // Nothing is current before the first handle, so there is nothing to save.
        if !operations.is_empty() {
            operations.remove(0);
        }
        operations.push((operation, args));
        let reply = self.reply(0, &operations, user);
        let mut results = Reader::new(&reply);
        let status = results.u32().unwrap();
        results.opaque().unwrap();
        assert_eq!(results.u32(), Ok(u32::try_from(operations.len()).unwrap()));
        for (before, _) in &operations[..operations.len() - 1] {
            assert_eq!(results.u32(), Ok(*before));
            assert_eq!(results.u32(), Ok(NFS4_OK));
        }
        assert_eq!(results.u32(), Ok(operation));
        assert_eq!(results.u32(), Ok(status));
        let body = results.rest().to_vec();
        if status == NFS4_OK {
            Ok(body)
        } else {
            Err((status, body))
        }
    }

    fn run(&self, handles: &[&Handle], operation: u32, args: Vec<u8>) -> Result4 {
        self.run_as(USER, handles, operation, args)
    }

    /// Runs one operation that has no result but its status.
    fn status(&self, handles: &[&Handle], operation: u32, args: Vec<u8>) -> u32 {
        self.run(handles, operation, args)
            .map_or_else(|(status, _)| status, |_| NFS4_OK)
    }

    fn set_client_id(
        &self,
        user: u32,
        name: &[u8],
        verifier: u64,
    ) -> Result<(u64, [u8; 8]), (u32, Vec<u8>)> {
        let args = args(|out| {
            put_u64(out, verifier);
            put_opaque(out, name);
            put_u32(out, 0x4000_0000);
            put_opaque(out, b"tcp");
            put_opaque(out, b"127.0.0.1.3.233");
            put_u32(out, 1);
        });
        let body = self.run_as(user, &[], OP_SETCLIENTID, args)?;
        let mut body = Reader::new(&body);
        Ok((body.u64().unwrap(), body.fixed().unwrap()))
    }

    fn confirm(&self, user: u32, (id, confirm): (u64, [u8; 8])) -> Result4 {
        let args = args(|out| {
            put_u64(out, id);
            out.extend_from_slice(&confirm);
        });
        self.run_as(user, &[], OP_SETCLIENTID_CONFIRM, args)
    }

    fn client(&self, name: &'static [u8]) -> Client {
        let id = self.set_client_id(USER, name, 1).unwrap();
        self.confirm(USER, id).unwrap();
        Client {
            id: id.0,
            name,
            seqid: 0,
        }
    }

    fn handle(&self, name: &str) -> Result<Handle, u32> {
        let reply = self.reply(
            0,
            &[
                (OP_PUTROOTFH, Vec::new()),
                (OP_LOOKUP, args(|out| put_opaque(out, name.as_bytes()))),
                (OP_GETFH, Vec::new()),
            ],
            USER,
        );
        let mut results = Reader::new(&reply);
        match results.u32().unwrap() {
            NFS4_OK => {}
            status => return Err(status),
        }
        for _ in 0..8 {
            results.u32().unwrap();
        }
        Ok(results.opaque().unwrap().to_vec())
    }

    fn change(&self, file: &Handle) -> u64 {
        let body = self
            .run(
                &[file],
                OP_GETATTR,
                args(|out| put_bitmap(out, &[FATTR4_CHANGE])),
            )
            .unwrap();
        let mut body = Reader::new(&body);
        body.bitmap().unwrap();
        Reader::new(body.opaque().unwrap()).u64().unwrap()
    }

    fn open_args(client: &Client, name: &str, access: u32, deny: u32, how: &[u8]) -> Vec<u8> {
        args(|out| {
            put_u32(out, client.seqid);
            put_u32(out, access);
            put_u32(out, deny);
            put_u64(out, client.id);
            put_opaque(out, client.name);
            out.extend_from_slice(how);
            put_u32(out, CLAIM_NULL);
            put_opaque(out, name.as_bytes());
        })
    }

    /// Opens a file, and confirms the open when the server asks for it.
    fn open_with(
        &self,
        client: &mut Client,
        name: &str,
        access: u32,
        deny: u32,
        how: &[u8],
    ) -> Result<Opened, u32> {
        client.seqid += 1;
        let request = Self::open_args(client, name, access, deny, how);
        let body = self
            .run(&[&self.root], OP_OPEN, request)
            .map_err(|(status, _)| status)?;
        let state = body[..16].to_vec();
        // The state id and the change of the directory come before the flags.
        let flags = Reader::new(&body[36..]).u32().unwrap();
        assert_ne!(flags & OPEN4_RESULT_LOCKTYPE_POSIX, 0);
        let file = self.handle(name).unwrap();
        let mut opened = Opened { state, file };
        if flags & OPEN4_RESULT_CONFIRM != 0 {
            client.seqid += 1;
            opened.state = self
                .run(
                    &[&opened.file],
                    OP_OPEN_CONFIRM,
                    [&opened.state[..], &client.seqid.to_be_bytes()].concat(),
                )
                .unwrap();
        }
        Ok(opened)
    }

    fn open(&self, client: &mut Client, name: &str) -> Opened {
        self.open_with(
            client,
            name,
            OPEN4_SHARE_ACCESS_BOTH,
            OPEN4_SHARE_DENY_NONE,
            &create(UNCHECKED4),
        )
        .unwrap()
    }

    fn write(&self, opened: &Opened, offset: u64, stable: u32, data: &[u8]) -> Result4 {
        let args = args(|out| {
            out.extend_from_slice(&opened.state);
            put_u64(out, offset);
            put_u32(out, stable);
            put_opaque(out, data);
        });
        self.run(&[&opened.file], OP_WRITE, args)
    }

    fn read(&self, opened: &Opened, offset: u64, count: u32) -> Result<(bool, Vec<u8>), u32> {
        let args = args(|out| {
            out.extend_from_slice(&opened.state);
            put_u64(out, offset);
            put_u32(out, count);
        });
        let body = self
            .run(&[&opened.file], OP_READ, args)
            .map_err(|(status, _)| status)?;
        let mut body = Reader::new(&body);
        Ok((body.bool().unwrap(), body.opaque().unwrap().to_vec()))
    }

    fn close(&self, client: &mut Client, opened: &Opened) -> Result4 {
        client.seqid += 1;
        let request = [&client.seqid.to_be_bytes(), &opened.state[..]].concat();
        self.run(&[&opened.file], OP_CLOSE, request)
    }

    /// The first lock of the client on the file.
    fn lock(
        &self,
        client: &mut Client,
        opened: &Opened,
        kind: u32,
        offset: u64,
        length: u64,
    ) -> Result4 {
        client.seqid += 1;
        let request = args(|out| {
            put_u32(out, kind);
            put_bool(out, false);
            put_u64(out, offset);
            put_u64(out, length);
            put_bool(out, true);
            put_u32(out, client.seqid);
            out.extend_from_slice(&opened.state);
            put_u32(out, 1);
            put_u64(out, client.id);
            put_opaque(out, client.name);
        });
        self.run(&[&opened.file], OP_LOCK, request)
    }

    /// A later lock, or with `unlock` its release.
    fn relock(
        &self,
        file: &Handle,
        state: &[u8],
        seqid: u32,
        unlock: bool,
        kind: u32,
        (offset, length): (u64, u64),
    ) -> Result4 {
        let request = args(|out| {
            put_u32(out, kind);
            if unlock {
                put_u32(out, seqid);
                out.extend_from_slice(state);
                put_u64(out, offset);
                put_u64(out, length);
            } else {
                put_bool(out, false);
                put_u64(out, offset);
                put_u64(out, length);
                put_bool(out, false);
                out.extend_from_slice(state);
                put_u32(out, seqid);
            }
        });
        self.run(&[file], if unlock { OP_LOCKU } else { OP_LOCK }, request)
    }

    fn test_lock(
        &self,
        client: &Client,
        file: &Handle,
        kind: u32,
        offset: u64,
        length: u64,
    ) -> Result4 {
        let request = args(|out| {
            put_u32(out, kind);
            put_u64(out, offset);
            put_u64(out, length);
            put_u64(out, client.id);
            put_opaque(out, client.name);
        });
        self.run(&[file], OP_LOCKT, request)
    }
}

/// An `openflag4` that creates, without attributes or with a verifier of zero.
fn create(mode: u32) -> Vec<u8> {
    args(|out| {
        put_u32(out, OPEN4_CREATE);
        put_u32(out, mode);
        // An empty bitmap and empty values, or the verifier: both are eight bytes of zero.
        put_u64(out, 0);
    })
}

/// An `openflag4` that creates with a size.
fn create_sized(mode: u32, size: u64) -> Vec<u8> {
    args(|out| {
        put_u32(out, OPEN4_CREATE);
        put_u32(out, mode);
        put_bitmap(out, &[FATTR4_SIZE]);
        put_opaque(out, &size.to_be_bytes());
    })
}

fn no_create() -> Vec<u8> {
    OPEN4_NOCREATE.to_be_bytes().to_vec()
}

fn status(result: Result4) -> u32 {
    result.map_or_else(|(status, _)| status, |_| NFS4_OK)
}

// COMPOUND

#[test]
fn a_compound_stops_at_the_first_failure_and_names_each_operation_that_ran() {
    let harness = Harness::new();
    let request = compound(
        0,
        b"tag",
        &[
            (OP_PUTROOTFH, Vec::new()),
            (OP_LOOKUP, args(|out| put_opaque(out, b"absent"))),
            (OP_GETFH, Vec::new()),
        ],
    );
    let reply = harness.server.compound(&request, None).unwrap();
    let expected = args(|out| {
        put_u32(out, NFS4ERR_NOENT);
        put_opaque(out, b"tag");
        put_u32(out, 2);
        for word in [OP_PUTROOTFH, NFS4_OK, OP_LOOKUP, NFS4ERR_NOENT] {
            put_u32(out, word);
        }
    });
    assert_eq!(reply, expected);
}

#[test]
fn an_unknown_operation_is_illegal_and_an_unsupported_one_is_not() {
    let harness = Harness::new();
    let words = |reply: Vec<u8>| -> Vec<u32> {
        reply
            .chunks(4)
            .map(|word| u32::from_be_bytes(word.try_into().unwrap()))
            .collect()
    };
    let illegal = harness.reply(0, &[(2, Vec::new())], USER);
    assert_eq!(
        words(illegal),
        [NFS4ERR_OP_ILLEGAL, 0, 1, OP_ILLEGAL, NFS4ERR_OP_ILLEGAL]
    );
    let unsupported = harness.reply(0, &[(OP_LINK, Vec::new())], USER);
    assert_eq!(
        words(unsupported),
        [NFS4ERR_NOTSUPP, 0, 1, OP_LINK, NFS4ERR_NOTSUPP]
    );
    let version = harness.reply(1, &[(OP_PUTROOTFH, Vec::new())], USER);
    assert_eq!(words(version), [NFS4ERR_MINOR_VERS_MISMATCH, 0, 0]);
}

#[test]
fn a_failed_setattr_still_says_that_it_set_nothing() {
    let harness = Harness::new();
    let request = args(|out| {
        put_u64(out, 0);
        put_u64(out, 0);
        put_bitmap(out, &[FATTR4_SIZE]);
        put_opaque(out, &[0; 8]);
    });
    assert_eq!(
        harness.run(&[&harness.root], OP_SETATTR, request),
        Err((NFS4ERR_ISDIR, vec![0; 4]))
    );
}

// Files and directories

#[test]
fn a_listing_in_parts_has_every_entry_once_while_entries_are_removed() {
    let harness = Harness::new();
    for number in 0..40 {
        harness
            .volume
            .create_file(&format!("/file-{number}"))
            .unwrap();
    }
    let mut cookie = 0;
    let mut names = Vec::new();
    loop {
        let request = args(|out| {
            put_u64(out, cookie);
            put_u64(out, 0);
            put_u32(out, 256);
            put_u32(out, 256);
            put_bitmap(out, &[FATTR4_FILEID]);
        });
        let body = harness.run(&[&harness.root], OP_READDIR, request).unwrap();
        // The status is part of the result that `maxcount` limits.
        assert!(body.len() + 4 <= 256);
        let mut body = Reader::new(&body);
        body.u64().unwrap();
        let mut last = None;
        while body.bool().unwrap() {
            cookie = body.u64().unwrap();
            assert!(cookie > 2 && cookie <= i64::MAX.unsigned_abs());
            let name = String::from_utf8(body.opaque().unwrap().to_vec()).unwrap();
            assert_eq!(body.bitmap(), Ok(vec![FATTR4_FILEID]));
            body.opaque().unwrap();
            last = Some(name.clone());
            names.push(name);
        }
        // The position stays valid when its entry goes.
        harness
            .volume
            .remove(&format!("/{}", last.unwrap()))
            .unwrap();
        if body.bool().unwrap() {
            break;
        }
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 40);
}

#[test]
fn a_listing_with_no_room_for_an_entry_is_refused() {
    let harness = Harness::new();
    harness.volume.create_file("/file").unwrap();
    let request = args(|out| {
        put_u64(out, 0);
        put_u64(out, 0);
        put_u32(out, 16);
        put_u32(out, 16);
        put_bitmap(out, &[]);
    });
    assert_eq!(
        harness.status(&[&harness.root], OP_READDIR, request),
        NFS4ERR_TOOSMALL
    );
}

#[test]
fn the_change_attribute_moves_with_every_write_and_every_entry() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    let before = harness.change(&harness.root);
    let opened = harness.open(&mut client, "file");
    assert_ne!(harness.change(&harness.root), before);
    harness.write(&opened, 0, FILE_SYNC4, b"aaaa").unwrap();
    let before = harness.change(&opened.file);
    assert_eq!(harness.change(&opened.file), before);
    harness.write(&opened, 0, FILE_SYNC4, b"bbbb").unwrap();
    assert_ne!(harness.change(&opened.file), before);
}

#[test]
fn a_handle_and_its_open_survive_a_rename_and_end_with_the_file() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    let opened = harness.open(&mut client, "old");
    let rename = args(|out| {
        put_opaque(out, b"old");
        put_opaque(out, b"new");
    });
    harness
        .run(&[&harness.root, &harness.root], OP_RENAME, rename)
        .unwrap();
    harness.write(&opened, 0, FILE_SYNC4, b"data").unwrap();
    assert_eq!(harness.volume.read("/new", 0, 9).unwrap(), b"data");
    assert_eq!(harness.handle("new"), Ok(opened.file.clone()));

    harness
        .run(
            &[&harness.root],
            OP_REMOVE,
            args(|out| put_opaque(out, b"new")),
        )
        .unwrap();
    assert_eq!(
        harness.status(&[], OP_PUTFH, args(|out| put_opaque(out, &opened.file))),
        NFS4ERR_STALE
    );
}

#[test]
fn a_rename_replaces_only_a_file_by_a_file_or_an_empty_directory_by_a_directory() {
    let harness = Harness::new();
    for directory in ["/full", "/empty", "/dir"] {
        harness.volume.create_dir(directory).unwrap();
    }
    harness.volume.create_file("/full/file").unwrap();
    harness.volume.create_file("/file").unwrap();
    let rename = |from: &str, to: &str| {
        let request = args(|out| {
            put_opaque(out, from.as_bytes());
            put_opaque(out, to.as_bytes());
        });
        harness.status(&[&harness.root, &harness.root], OP_RENAME, request)
    };
    assert_eq!(rename("dir", "full"), NFS4ERR_NOTEMPTY);
    assert_eq!(rename("dir", "file"), NFS4ERR_EXIST);
    assert_eq!(rename("file", "dir"), NFS4ERR_EXIST);
    assert_eq!(rename("absent", "dir"), NFS4ERR_NOENT);
    assert_eq!(rename("dir", "empty"), NFS4_OK);
}

#[test]
fn names_that_would_leave_their_directory_are_refused() {
    let harness = Harness::new();
    let long = "x".repeat(256);
    for (name, expected) in [
        ("", NFS4ERR_INVAL),
        ("..", NFS4ERR_BADNAME),
        ("a/b", NFS4ERR_BADNAME),
        (long.as_str(), NFS4ERR_NAMETOOLONG),
    ] {
        assert_eq!(harness.handle(name), Err(expected), "{name}");
    }
}

#[test]
fn a_read_only_volume_refuses_every_change_and_allows_reads() {
    let volume = MemoryVolume {
        read_only: true,
        ..MemoryVolume::default()
    };
    volume.create_file("/file").unwrap();
    let harness = Harness::over(volume);
    let mut client = harness.client(b"a");
    let (read, both) = (OPEN4_SHARE_ACCESS_READ, OPEN4_SHARE_ACCESS_BOTH);
    let mut open = |name, access, how: Vec<u8>| {
        harness
            .open_with(&mut client, name, access, 0, &how)
            .map(|_| ())
    };
    assert_eq!(open("file", both, no_create()), Err(NFS4ERR_ROFS));
    assert_eq!(open("new", read, create(UNCHECKED4)), Err(NFS4ERR_ROFS));
    assert_eq!(open("file", read, no_create()), Ok(()));
    let remove = args(|out| put_opaque(out, b"file"));
    assert_eq!(
        harness.status(&[&harness.root], OP_REMOVE, remove),
        NFS4ERR_ROFS
    );
}

// Opens

#[test]
fn each_way_to_create_treats_a_file_that_exists_as_rfc_7530_says() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    let opened = harness.open(&mut client, "file");
    harness.write(&opened, 0, FILE_SYNC4, b"data").unwrap();
    let mut open = |name, how: Vec<u8>| {
        harness
            .open_with(&mut client, name, OPEN4_SHARE_ACCESS_BOTH, 0, &how)
            .map(|_| ())
    };
    let size = || harness.volume.attributes("/file").unwrap().size;
    assert_eq!(open("file", create(GUARDED4)), Err(NFS4ERR_EXIST));
    assert_eq!(open("file", create(EXCLUSIVE4)), Err(NFS4ERR_EXIST));
    assert_eq!(open("file", create_sized(UNCHECKED4, 9)), Ok(()));
    assert_eq!(size(), 4);
    assert_eq!(open("file", create_sized(UNCHECKED4, 0)), Ok(()));
    assert_eq!(size(), 0);
    assert_eq!(open("absent", no_create()), Err(NFS4ERR_NOENT));
    // A repeated exclusive create, whose first reply was lost, succeeds.
    assert_eq!(open("only", create(EXCLUSIVE4)), Ok(()));
    assert_eq!(open("only", create(EXCLUSIVE4)), Ok(()));
}

#[test]
fn an_open_is_usable_only_after_its_owner_is_confirmed() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    client.seqid = 1;
    let request = Harness::open_args(&client, "file", 3, 0, &create(UNCHECKED4));
    let body = harness.run(&[&harness.root], OP_OPEN, request).unwrap();
    let mut opened = Opened {
        state: body[..16].to_vec(),
        file: harness.handle("file").unwrap(),
    };
    assert_eq!(harness.read(&opened, 0, 1), Err(NFS4ERR_BAD_STATEID));
    let confirm = [&opened.state[..], &2_u32.to_be_bytes()].concat();
    opened.state = harness
        .run(&[&opened.file], OP_OPEN_CONFIRM, confirm)
        .unwrap();
    assert_eq!(harness.read(&opened, 0, 1), Ok((true, Vec::new())));
}

#[test]
fn a_repeated_open_or_close_gets_the_first_reply_and_a_wrong_seqid_is_refused() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    harness.open(&mut client, "first");
    client.seqid += 1;
    let request = Harness::open_args(&client, "second", 3, 0, &create(GUARDED4));
    let first = harness.run(&[&harness.root], OP_OPEN, request.clone());
    assert!(first.is_ok());
    // Run again, GUARDED would find the file that it created.
    assert_eq!(harness.run(&[&harness.root], OP_OPEN, request), first);

    let opened = Opened {
        state: first.unwrap()[..16].to_vec(),
        file: harness.handle("second").unwrap(),
    };
    client.seqid += 3;
    assert_eq!(
        status(harness.close(&mut client, &opened)),
        NFS4ERR_BAD_SEQID
    );
    client.seqid -= 4;
    let closed = harness.close(&mut client, &opened);
    assert!(closed.is_ok());
    client.seqid -= 1;
    assert_eq!(harness.close(&mut client, &opened), closed);
    assert_eq!(
        status(harness.close(&mut client, &opened)),
        NFS4ERR_BAD_STATEID
    );
}

#[test]
fn share_reservations_bind_other_owners_and_io_without_an_open() {
    let harness = Harness::new();
    let (mut one, mut two) = (harness.client(b"one"), harness.client(b"two"));
    let (read, both) = (OPEN4_SHARE_ACCESS_READ, OPEN4_SHARE_ACCESS_BOTH);
    let opened = harness
        .open_with(
            &mut one,
            "file",
            both,
            OPEN4_SHARE_DENY_WRITE,
            &create(UNCHECKED4),
        )
        .unwrap();
    let mut open = |access, deny| {
        harness
            .open_with(&mut two, "file", access, deny, &no_create())
            .map(|_| ())
    };
    assert_eq!(open(both, 0), Err(NFS4ERR_SHARE_DENIED));
    assert_eq!(
        open(read, OPEN4_SHARE_DENY_WRITE),
        Err(NFS4ERR_SHARE_DENIED)
    );
    assert_eq!(open(read, 0), Ok(()));
    let anonymous = Opened {
        state: vec![0; 16],
        file: opened.file.clone(),
    };
    assert_eq!(
        status(harness.write(&anonymous, 0, FILE_SYNC4, b"x")),
        NFS4ERR_LOCKED
    );

    one.seqid += 1;
    let downgrade = args(|out| {
        out.extend_from_slice(&opened.state);
        put_u32(out, one.seqid);
        put_u32(out, read);
        put_u32(out, 0);
    });
    let state = harness
        .run(&[&opened.file], OP_OPEN_DOWNGRADE, downgrade)
        .unwrap();
    let opened = Opened { state, ..opened };
    assert_eq!(open(both, 0), Ok(()));
    assert_eq!(
        status(harness.write(&opened, 0, FILE_SYNC4, b"x")),
        NFS4ERR_OPENMODE
    );
}

// Writes

/// The macOS client ignores the answer to a COMMIT, so the server for it must not acknowledge data that can still be lost.
#[test]
fn a_server_that_makes_unstable_writes_durable_refuses_them_when_it_cannot() {
    let harness = Harness::with(MemoryVolume::default(), UnstableWrites::MakeDurable);
    let mut client = harness.client(b"a");
    let opened = harness.open(&mut client, "file");
    let written = harness.write(&opened, 0, UNSTABLE4, b"data").unwrap();
    assert_eq!(
        written[..8],
        args(|out| {
            put_u32(out, 4);
            put_u32(out, FILE_SYNC4);
        })
    );
    harness.volume.commits_fail.store(true, Ordering::SeqCst);
    let refused = harness.write(&opened, 0, UNSTABLE4, b"lost");
    assert_eq!(refused.unwrap_err().0, NFS4ERR_IO);
}

#[test]
fn a_commit_covers_unstable_writes_and_repeats_their_verifier() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    let opened = harness.open(&mut client, "file");
    let written = harness.write(&opened, 0, UNSTABLE4, b"data").unwrap();
    assert_eq!(written[..8], [0, 0, 0, 4, 0, 0, 0, 0]);
    let request = |offset: u64, count: u32| {
        args(|out| {
            put_u64(out, offset);
            put_u32(out, count);
        })
    };
    let verifier = harness.run(&[&opened.file], OP_COMMIT, request(0, 0));
    assert_eq!(verifier, Ok(written[8..].to_vec()));
    assert_eq!(*harness.volume.commits.lock().unwrap(), ["/file"]);

    // Another server has another verifier, by which a client knows to write again.
    let restarted = Nfs4Server::new(harness.volume.clone(), UnstableWrites::AwaitCommit, 9);
    let reply = restarted
        .compound(
            &compound(
                0,
                b"",
                &[
                    (OP_PUTROOTFH, Vec::new()),
                    (OP_LOOKUP, args(|out| put_opaque(out, b"file"))),
                    (OP_COMMIT, request(0, 0)),
                ],
            ),
            None,
        )
        .unwrap();
    assert_ne!(reply[reply.len() - 8..], verifier.unwrap()[..]);

    harness.volume.commits_fail.store(true, Ordering::SeqCst);
    assert_eq!(
        harness.status(&[&opened.file], OP_COMMIT, request(0, 4)),
        NFS4ERR_IO
    );
    assert_eq!(
        harness.status(&[&opened.file], OP_COMMIT, request(u64::MAX, 4)),
        NFS4ERR_INVAL
    );
    assert_eq!(
        harness.status(&[&opened.file], OP_COMMIT, vec![0; 8]),
        NFS4ERR_BADXDR
    );
    assert_eq!(
        harness.status(&[&harness.root], OP_COMMIT, request(0, 0)),
        NFS4ERR_ISDIR
    );
}

// Clients

#[test]
fn a_client_id_is_valid_from_its_confirmation_until_the_client_restarts() {
    let harness = Harness::new();
    let renew = |id: u64| harness.status(&[], OP_RENEW, args(|out| put_u64(out, id)));
    let first = harness.set_client_id(USER, b"name", 1).unwrap();
    assert_eq!(renew(first.0), NFS4ERR_STALE_CLIENTID);
    assert_eq!(
        status(harness.confirm(USER, (first.0, [9; 8]))),
        NFS4ERR_STALE_CLIENTID
    );
    assert_eq!(status(harness.confirm(USER + 1, first)), NFS4ERR_CLID_INUSE);
    harness.confirm(USER, first).unwrap();
    harness.confirm(USER, first).unwrap();
    assert_eq!(renew(first.0), NFS4_OK);

    // The same verifier means the same run of the client.
    let again = harness.set_client_id(USER, b"name", 1).unwrap();
    assert_eq!(again.0, first.0);
    let restarted = harness.set_client_id(USER, b"name", 2).unwrap();
    assert_ne!(restarted.0, first.0);
    assert_eq!(renew(first.0), NFS4_OK);
    harness.confirm(USER, restarted).unwrap();
    assert_eq!(renew(first.0), NFS4ERR_STALE_CLIENTID);
}

#[test]
fn a_client_that_restarts_loses_the_state_of_its_earlier_run() {
    let harness = Harness::new();
    let (mut one, mut two) = (harness.client(b"one"), harness.client(b"two"));
    let opened = harness.open(&mut one, "file");
    harness.lock(&mut one, &opened, WRITE_LT, 0, 1).unwrap();
    let id = harness.set_client_id(USER, b"one", 2).unwrap();
    let theirs = harness.open(&mut two, "file");
    assert_eq!(
        status(harness.lock(&mut two, &theirs, WRITE_LT, 0, 1)),
        NFS4ERR_DENIED
    );
    harness.confirm(USER, id).unwrap();
    harness.lock(&mut two, &theirs, WRITE_LT, 0, 1).unwrap();
}

#[test]
fn another_user_cannot_take_the_name_of_a_client_with_state() {
    let harness = Harness::new();
    let mut client = harness.client(b"name");
    let opened = harness.open(&mut client, "file");
    let (status, body) = harness.set_client_id(USER + 1, b"name", 7).unwrap_err();
    assert_eq!(status, NFS4ERR_CLID_INUSE);
    let mut body = Reader::new(&body);
    assert_eq!(body.opaque(), Ok(&b"tcp"[..]));
    assert!(body.opaque().is_ok() && body.is_empty());
    harness.close(&mut client, &opened).unwrap();
    assert!(harness.set_client_id(USER + 1, b"name", 7).is_ok());
}

// Byte-range locks

#[test]
fn a_write_lock_keeps_others_out_of_its_range_and_names_its_holder() {
    let harness = Harness::new();
    let (mut one, mut two) = (harness.client(b"one"), harness.client(b"two"));
    let (mine, theirs) = (
        harness.open(&mut one, "file"),
        harness.open(&mut two, "file"),
    );
    harness.lock(&mut one, &mine, WRITE_LT, 10, 10).unwrap();
    let holder = args(|out| {
        put_u64(out, 10);
        put_u64(out, 10);
        put_u32(out, WRITE_LT);
        put_u64(out, one.id);
        put_opaque(out, b"one");
    });
    let denied = Err((NFS4ERR_DENIED, holder));
    for (offset, length) in [(0, 11), (19, 1), (12, 2), (0, u64::MAX)] {
        let result = harness.test_lock(&two, &mine.file, READ_LT, offset, length);
        assert_eq!(result, denied, "{offset}+{length}");
    }
    for (offset, length) in [(0, 10), (20, u64::MAX)] {
        let result = harness.test_lock(&two, &mine.file, WRITE_LT, offset, length);
        assert_eq!(result, Ok(Vec::new()), "{offset}+{length}");
    }
    assert_eq!(harness.lock(&mut two, &theirs, WRITEW_LT, 19, 5), denied);
    // The holder itself has no conflict.
    assert!(harness.test_lock(&one, &mine.file, WRITE_LT, 0, 50).is_ok());
}

#[test]
fn read_locks_share_a_range_and_a_write_lock_does_not_join_them() {
    let harness = Harness::new();
    let (mut one, mut two) = (harness.client(b"one"), harness.client(b"two"));
    let (mine, theirs) = (
        harness.open(&mut one, "file"),
        harness.open(&mut two, "file"),
    );
    let lock = harness.lock(&mut one, &mine, READ_LT, 0, 10).unwrap();
    harness.lock(&mut two, &theirs, READ_LT, 5, 10).unwrap();
    let upgrade = |range| harness.relock(&mine.file, &lock, 2, false, WRITE_LT, range);
    assert_eq!(status(upgrade((0, 10))), NFS4ERR_DENIED);
}

#[test]
fn an_unlock_in_the_middle_of_a_range_leaves_both_ends() {
    let harness = Harness::new();
    let mut one = harness.client(b"one");
    let two = harness.client(b"two");
    let mine = harness.open(&mut one, "file");
    let state = harness
        .lock(&mut one, &mine, WRITE_LT, 0, u64::MAX)
        .unwrap();
    let state = harness
        .relock(&mine.file, &state, 2, true, WRITE_LT, (10, 10))
        .unwrap();
    let free = |offset, length| {
        harness
            .test_lock(&two, &mine.file, WRITE_LT, offset, length)
            .is_ok()
    };
    assert!(free(10, 10));
    assert!(!free(9, 1) && !free(20, 1) && !free(1 << 40, u64::MAX));
    // Locked again, the range is one lock: its holder is shown with all of it.
    harness
        .relock(&mine.file, &state, 3, false, WRITE_LT, (10, 10))
        .unwrap();
    let (_, holder) = harness
        .test_lock(&two, &mine.file, WRITE_LT, 15, 1)
        .unwrap_err();
    assert_eq!(holder[..16], [[0; 8], [0xff; 8]].concat());
}

#[test]
fn a_repeated_lock_gets_the_first_reply_and_a_failed_one_is_not_held() {
    let harness = Harness::new();
    let (mut one, mut two) = (harness.client(b"one"), harness.client(b"two"));
    let (mine, theirs) = (
        harness.open(&mut one, "file"),
        harness.open(&mut two, "file"),
    );
    let first = harness.lock(&mut one, &mine, WRITE_LT, 0, 1);
    assert!(first.is_ok());
    one.seqid -= 1;
    assert_eq!(harness.lock(&mut one, &mine, WRITE_LT, 0, 1), first);

    assert_eq!(
        status(harness.lock(&mut two, &theirs, WRITE_LT, 0, 5)),
        NFS4ERR_DENIED
    );
    assert!(harness.test_lock(&one, &mine.file, WRITE_LT, 0, 5).is_ok());
    // The owner is as new to the server as it was before the failure.
    harness.lock(&mut two, &theirs, WRITE_LT, 1, 5).unwrap();
}

#[test]
fn a_lock_needs_a_range_and_an_open_that_allows_it() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    let mine = harness
        .open_with(
            &mut client,
            "file",
            OPEN4_SHARE_ACCESS_READ,
            0,
            &create(UNCHECKED4),
        )
        .unwrap();
    let mut lock =
        |kind, offset, length| status(harness.lock(&mut client, &mine, kind, offset, length));
    assert_eq!(lock(WRITE_LT, 0, 1), NFS4ERR_OPENMODE);
    assert_eq!(lock(READ_LT, 0, 0), NFS4ERR_INVAL);
    assert_eq!(lock(READ_LT, u64::MAX, 2), NFS4ERR_INVAL);
    assert_eq!(lock(READ_LT, u64::MAX, 1), NFS4_OK);
}

#[test]
fn a_close_releases_the_locks_of_the_open() {
    let harness = Harness::new();
    let mut one = harness.client(b"one");
    let two = harness.client(b"two");
    let mine = harness.open(&mut one, "file");
    harness.lock(&mut one, &mine, WRITE_LT, 0, 9).unwrap();
    let release = args(|out| {
        put_u64(out, one.id);
        put_opaque(out, b"one");
    });
    assert_eq!(
        harness.status(&[], OP_RELEASE_LOCKOWNER, release.clone()),
        NFS4ERR_LOCKS_HELD
    );
    assert!(harness.test_lock(&two, &mine.file, WRITE_LT, 0, 1).is_err());
    harness.close(&mut one, &mine).unwrap();
    assert!(harness.test_lock(&two, &mine.file, WRITE_LT, 0, 1).is_ok());
    assert_eq!(harness.status(&[], OP_RELEASE_LOCKOWNER, release), NFS4_OK);
}

#[test]
fn a_reclaim_is_refused_because_no_state_outlives_the_server() {
    let harness = Harness::new();
    let mut client = harness.client(b"a");
    let mine = harness.open(&mut client, "file");
    client.seqid += 1;
    let request = args(|out| {
        put_u32(out, WRITE_LT);
        put_bool(out, true);
        put_u64(out, 0);
        put_u64(out, 1);
        put_bool(out, true);
        put_u32(out, client.seqid);
        out.extend_from_slice(&mine.state);
        put_u32(out, 1);
        put_u64(out, client.id);
        put_opaque(out, client.name);
    });
    assert_eq!(
        harness.status(&[&mine.file], OP_LOCK, request),
        NFS4ERR_NO_GRACE
    );
}

// Leases, for which the tests supply the time

/// A client of `table` with a confirmed open of file 5.
fn holder(table: &mut StateTable, name: &[u8], now: Instant) -> (Owner, StateId) {
    let (client, confirm) = table.set_client_id(name, [1; 8], Some(USER), now).unwrap();
    table
        .confirm_client_id(client, confirm, Some(USER), now)
        .unwrap();
    let owner = Owner {
        client,
        name: name.to_vec(),
    };
    assert!(matches!(table.open_turn(&owner, 1, now), Ok(Turn::Run)));
    let (state, confirm) = table
        .open(&owner, 5, OPEN4_SHARE_ACCESS_BOTH, OPEN4_SHARE_DENY_NONE)
        .unwrap();
    assert!(confirm);
    let replay = Replay {
        outcome: Ok(Vec::new()),
        current: None,
    };
    table.open_done(&owner, 1, replay, now);
    (owner, table.confirm_open(state, 5).unwrap())
}

#[test]
fn a_lapsed_lease_releases_the_locks_and_the_client_learns_it() {
    use super::state::{Io, LockRequest, Range};
    let start = Instant::now();
    let mut table = StateTable::new(1);
    let (one, mine) = holder(&mut table, b"one", start);
    let (two, _) = holder(&mut table, b"two", start);
    let request = LockRequest {
        file: 5,
        range: Range::new(0, 1).unwrap(),
        write: true,
    };
    table.lock_new(mine, &one, 1, request, start).unwrap();

    // Renewed in time, the lock holds past the first lease.
    let renewed = start + LEASE;
    table.renew(one.client, renewed).unwrap();
    table.renew(two.client, renewed).unwrap();
    let held = renewed + LEASE;
    let denied = table.test_lock(&two, request, held).unwrap_err();
    assert_eq!(denied.status, NFS4ERR_DENIED);

    let lapsed = held + Duration::from_millis(1);
    table.test_lock(&two, request, lapsed).unwrap();
    let expired = Err(NFS4ERR_EXPIRED.into());
    assert_eq!(table.check_io(mine, 5, Io::Write, lapsed), expired);
    assert_eq!(table.renew(one.client, lapsed), expired);

    // Once it has identified itself again, the client starts afresh.
    let (id, confirm) = table
        .set_client_id(b"one", [1; 8], Some(USER), lapsed)
        .unwrap();
    assert_eq!(id, one.client);
    table
        .confirm_client_id(id, confirm, Some(USER), lapsed)
        .unwrap();
    assert_eq!(table.renew(id, lapsed), Ok(()));
}

#[test]
fn a_client_without_state_keeps_its_identity_past_the_lease() {
    let start = Instant::now();
    let mut table = StateTable::new(1);
    let (client, confirm) = table.set_client_id(b"idle", [1; 8], None, start).unwrap();
    table
        .confirm_client_id(client, confirm, None, start)
        .unwrap();
    assert_eq!(table.renew(client, start + LEASE * 10), Ok(()));
}

#[test]
fn state_of_another_run_of_the_server_is_stale() {
    use super::state::Io;
    let now = Instant::now();
    let (_, state) = holder(&mut StateTable::new(1), b"one", now);
    let mut restarted = StateTable::new(2);
    assert_eq!(
        restarted.check_io(state, 5, Io::Read, now),
        Err(NFS4ERR_STALE_STATEID.into())
    );
}
