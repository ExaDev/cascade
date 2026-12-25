//! The COMPOUND procedure: a list of operations that the server runs in order until one fails.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use super::attr::{
    FileView, MAX_IO, MAX_NAME, Ownership, Requested, needs_space, put_fattr, put_fattr_error,
    read_fattr,
};
use super::codec::{BadXdr, Reader, put_bitmap, put_bool, put_opaque, put_u32, put_u64};
use super::handles::{FileId, FileTable, ROOT};
#[allow(clippy::wildcard_imports)] // The module is the protocol's table of numbers.
use super::proto::*;
use super::state::{
    Failure, Io, LockRequest, Outcome, Owner, Range, Replay, StateId, StateTable, Turn, valid_share,
};
use crate::nfs::volume::{
    Attributes, Space, Stability, Volume, VolumeError, child_path, parent_path,
};

impl From<BadXdr> for Failure {
    fn from(BadXdr: BadXdr) -> Self {
        NFS4ERR_BADXDR.into()
    }
}

impl From<VolumeError> for Failure {
    fn from(error: VolumeError) -> Self {
        match error {
            VolumeError::NotFound => NFS4ERR_NOENT,
            VolumeError::Exists => NFS4ERR_EXIST,
            VolumeError::NotDirectory => NFS4ERR_NOTDIR,
            VolumeError::IsDirectory => NFS4ERR_ISDIR,
            VolumeError::NotEmpty => NFS4ERR_NOTEMPTY,
            VolumeError::Invalid => NFS4ERR_INVAL,
            VolumeError::Forbidden => NFS4ERR_ACCESS,
            VolumeError::ReadOnly => NFS4ERR_ROFS,
            VolumeError::NoSpace => NFS4ERR_NOSPC,
            VolumeError::Io => NFS4ERR_IO,
        }
        .into()
    }
}

/// [`VolumeError::NotFound`] for a file that a handle names means that the handle is stale.
fn stale(error: VolumeError) -> Failure {
    if error == VolumeError::NotFound {
        NFS4ERR_STALE.into()
    } else {
        error.into()
    }
}

/// What the server does with a WRITE that the client lets it keep in memory until a COMMIT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnstableWrites {
    /// Leaves the data to the COMMIT, which is right for a client that heeds the answer to it.
    AwaitCommit,
    /// Makes the data durable before the answer, which tells the client that no COMMIT is needed.
    MakeDurable,
}

impl UnstableWrites {
    /// The choice for the client of the operating system that this runs on.
    ///
    /// On macOS `fsync(2)` succeeds when the server refuses the COMMIT, and also when the verifier of the COMMIT says that the server has lost the data, and the client does not send the data again in either case. It fails only when a WRITE was refused, so a WRITE must not succeed before its data is durable.
    pub const HOST: Self = if cfg!(target_os = "macos") {
        Self::MakeDurable
    } else {
        Self::AwaitCommit
    };
}

/// An `NFSv4.0` server for one volume.
#[derive(Debug)]
pub struct Nfs4Server {
    volume: Arc<dyn Volume>,
    unstable_writes: UnstableWrites,
    owner: Ownership,
    /// Tells a client that the server restarted and lost its unstable writes.
    write_verifier: [u8; 8],
    files: Mutex<FileTable>,
    /// Locked before `files` by an operation that needs both.
    state: Mutex<StateTable>,
}

/// The filehandles of one COMPOUND.
#[derive(Debug, Default)]
struct Session {
    current: Option<FileId>,
    saved: Option<FileId>,
    principal: Option<u32>,
}

impl Session {
    fn current(&self) -> Result<FileId, u32> {
        self.current.ok_or(NFS4ERR_NOFILEHANDLE)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic in one operation leaves the tables usable: no operation holds a lock over a partial change.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn name<'a>(args: &mut Reader<'a>) -> Outcome<&'a str> {
    let name = std::str::from_utf8(args.opaque()?).map_err(|_| Failure::from(NFS4ERR_INVAL))?;
    match name {
        "" => Err(NFS4ERR_INVAL.into()),
        "." | ".." => Err(NFS4ERR_BADNAME.into()),
        _ if name.contains(['/', '\0']) => Err(NFS4ERR_BADNAME.into()),
        _ if name.len() > MAX_NAME => Err(NFS4ERR_NAMETOOLONG.into()),
        _ => Ok(name),
    }
}

fn owner(args: &mut Reader<'_>) -> Result<Owner, BadXdr> {
    Ok(Owner {
        client: args.u64()?,
        name: args.opaque()?.to_vec(),
    })
}

fn lock_type(args: &mut Reader<'_>) -> Outcome<bool> {
    match args.u32()? {
        // A lock that waits is one that the client asks for again: the server never blocks.
        READ_LT | READW_LT => Ok(false),
        WRITE_LT | WRITEW_LT => Ok(true),
        _ => Err(NFS4ERR_BADXDR.into()),
    }
}

/// The position of a name in a directory listing. It depends only on the name, so a listing goes on correctly after entries come and go. RFC 7530 reserves 0, 1 and 2, and clients keep a position in a signed 64-bit integer.
fn cookie(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish() >> 2 | 1 << 62
}

/// The `change_info4` of a directory. It is never atomic: something else may change the volume at the same time.
fn put_change(out: &mut Vec<u8>, before: u64, after: u64) {
    put_bool(out, false);
    put_u64(out, before);
    put_u64(out, after);
}

/// How an OPEN creates a file.
enum Create {
    No,
    Unchecked(Requested),
    Guarded(Requested),
    Exclusive([u8; 8]),
}

struct OpenRequest<'a> {
    owner: Owner,
    access: u32,
    deny: u32,
    create: Create,
    directory: FileId,
    name: &'a str,
}

impl Nfs4Server {
    /// `instance` differs between runs of the server, so that a client can tell that its handles and state are gone.
    #[must_use]
    pub fn new(volume: Arc<dyn Volume>, unstable_writes: UnstableWrites, instance: u64) -> Self {
        Self {
            volume,
            unstable_writes,
            owner: Ownership::of_server(),
            write_verifier: instance.to_be_bytes(),
            files: Mutex::new(FileTable::new(instance)),
            state: Mutex::new(StateTable::new(
                u32::try_from(instance >> 32).unwrap_or(u32::MAX),
            )),
        }
    }

    /// Runs a COMPOUND and returns its result. `principal` is the user of the RPC, if it names one.
    ///
    /// # Errors
    ///
    /// Fails when the arguments up to the first operation cannot be decoded.
    pub fn compound(&self, args: &[u8], principal: Option<u32>) -> Result<Vec<u8>, BadXdr> {
        let mut args = Reader::new(args);
        let tag = args.opaque()?;
        let minor_version = args.u32()?;
        let operations = args.u32()?;
        let mut session = Session {
            principal,
            ..Session::default()
        };
        let mut status = NFS4_OK;
        let mut done: u32 = 0;
        let mut results = Vec::new();
        if minor_version == 0 {
            while done < operations && status == NFS4_OK {
                let Ok(operation) = args.u32() else {
                    status = NFS4ERR_BADXDR;
                    break;
                };
                let result = self.operation(operation, &mut args, &mut session);
                let known = (OP_ACCESS..=OP_RELEASE_LOCKOWNER).contains(&operation);
                put_u32(&mut results, if known { operation } else { OP_ILLEGAL });
                let body = match result {
                    Ok(body) => body,
                    Err(failure) => {
                        status = failure.status;
                        // SETATTR says which attributes it set, even when it fails.
                        if operation == OP_SETATTR && failure.body.is_empty() {
                            vec![0; 4]
                        } else {
                            failure.body
                        }
                    }
                };
                put_u32(&mut results, status);
                results.extend_from_slice(&body);
                done += 1;
            }
        } else {
            status = NFS4ERR_MINOR_VERS_MISMATCH;
        }
        let mut reply = Vec::new();
        put_u32(&mut reply, status);
        put_opaque(&mut reply, tag);
        put_u32(&mut reply, done);
        reply.extend_from_slice(&results);
        Ok(reply)
    }

    fn operation(
        &self,
        operation: u32,
        args: &mut Reader<'_>,
        session: &mut Session,
    ) -> Outcome<Vec<u8>> {
        match operation {
            OP_ACCESS => self.access(args, session),
            OP_CLOSE => self.close(args, session),
            OP_COMMIT => self.commit(args, session),
            OP_CREATE => self.create(args, session),
            OP_GETATTR => self.getattr(args, session),
            OP_GETFH => {
                let mut out = Vec::new();
                put_opaque(&mut out, &lock(&self.files).handle(session.current()?));
                Ok(out)
            }
            OP_LOCK => self.lock(args, session),
            OP_LOCKT => self.lockt(args, session),
            OP_LOCKU => self.locku(args, session),
            OP_LOOKUP => {
                let name = name(args)?;
                let directory = session.current()?;
                session.current = Some(self.lookup(directory, name)?);
                Ok(Vec::new())
            }
            OP_LOOKUPP => self.lookup_parent(session),
            OP_NVERIFY => {
                if self.same_attributes(args, session)? {
                    Err(NFS4ERR_SAME.into())
                } else {
                    Ok(Vec::new())
                }
            }
            OP_VERIFY => {
                if self.same_attributes(args, session)? {
                    Ok(Vec::new())
                } else {
                    Err(NFS4ERR_NOT_SAME.into())
                }
            }
            OP_OPEN => self.open(args, session),
            OP_OPEN_CONFIRM => self.open_confirm(args, session),
            OP_OPEN_DOWNGRADE => self.open_downgrade(args, session),
            OP_PUTFH => {
                session.current = Some(lock(&self.files).resolve(args.opaque()?)?);
                Ok(Vec::new())
            }
            OP_PUTPUBFH | OP_PUTROOTFH => {
                session.current = Some(ROOT);
                Ok(Vec::new())
            }
            OP_READ => self.read(args, session),
            OP_READDIR => self.readdir(args, session),
            // The volume has no symbolic links.
            OP_READLINK => Err(NFS4ERR_INVAL.into()),
            OP_REMOVE => self.remove(args, session),
            OP_RENAME => self.rename(args, session),
            OP_RENEW => {
                lock(&self.state).renew(args.u64()?, Instant::now())?;
                Ok(Vec::new())
            }
            OP_RESTOREFH => {
                session.current = Some(session.saved.ok_or(NFS4ERR_RESTOREFH)?);
                Ok(Vec::new())
            }
            OP_SAVEFH => {
                session.saved = Some(session.current()?);
                Ok(Vec::new())
            }
            OP_SECINFO => {
                let name = name(args)?;
                self.lookup(session.current()?, name)?;
                let mut out = Vec::new();
                put_u32(&mut out, 1);
                put_u32(&mut out, AUTH_SYS);
                Ok(out)
            }
            OP_SETATTR => self.setattr(args, session),
            OP_SETCLIENTID => self.set_client_id(args, session),
            OP_SETCLIENTID_CONFIRM => {
                let (id, confirm) = (args.u64()?, args.fixed()?);
                lock(&self.state).confirm_client_id(
                    id,
                    confirm,
                    session.principal,
                    Instant::now(),
                )?;
                Ok(Vec::new())
            }
            OP_WRITE => self.write(args, session),
            OP_RELEASE_LOCKOWNER => {
                let owner = owner(args)?;
                lock(&self.state).release_lock_owner(&owner, Instant::now())?;
                Ok(Vec::new())
            }
            OP_DELEGPURGE | OP_DELEGRETURN | OP_LINK | OP_OPENATTR => Err(NFS4ERR_NOTSUPP.into()),
            _ => Err(NFS4ERR_OP_ILLEGAL.into()),
        }
    }

    // Files

    fn path(&self, file: FileId) -> Result<String, u32> {
        lock(&self.files)
            .path(file)
            .map(ToOwned::to_owned)
            .ok_or(NFS4ERR_STALE)
    }

    /// Runs `action` on the path of a file, again if a rename moves the file meanwhile.
    fn at_path<T>(
        &self,
        file: FileId,
        action: impl Fn(&str) -> Result<T, VolumeError>,
    ) -> Outcome<T> {
        loop {
            let path = self.path(file)?;
            match action(&path) {
                Err(VolumeError::NotFound) if self.path(file)? != path => {}
                result => return result.map_err(stale),
            }
        }
    }

    /// The attributes of a file, whose change attribute also counts the changes made through this server: two of them may leave the volume with the same times and sizes.
    fn attributes(&self, file: FileId) -> Outcome<Attributes> {
        let generation = lock(&self.files).generation(file);
        let mut attributes = self.at_path(file, |path| self.volume.attributes(path))?;
        attributes.change = combine(attributes.change, generation);
        Ok(attributes)
    }

    fn directory_attributes(&self, file: FileId) -> Outcome<Attributes> {
        let attributes = self.attributes(file)?;
        if attributes.is_dir {
            Ok(attributes)
        } else {
            Err(NFS4ERR_NOTDIR.into())
        }
    }

    fn file_attributes(&self, file: FileId) -> Outcome<Attributes> {
        let attributes = self.attributes(file)?;
        if attributes.is_dir {
            Err(NFS4ERR_ISDIR.into())
        } else {
            Ok(attributes)
        }
    }

    fn changed(&self, file: FileId) {
        lock(&self.files).changed(file);
    }

    fn check_writable(&self) -> Result<(), u32> {
        if self.volume.writable() {
            Ok(())
        } else {
            Err(NFS4ERR_ROFS)
        }
    }

    fn lookup(&self, directory: FileId, name: &str) -> Outcome<FileId> {
        self.directory_attributes(directory)?;
        let path = child_path(&self.path(directory)?, name);
        // A file that has a handle is still looked for: something else may have removed it.
        self.volume.attributes(&path)?;
        Ok(lock(&self.files).id(&path))
    }

    fn lookup_parent(&self, session: &mut Session) -> Outcome<Vec<u8>> {
        let directory = session.current()?;
        self.directory_attributes(directory)?;
        let mut files = lock(&self.files);
        let path = files.path(directory).ok_or(NFS4ERR_STALE)?;
        let parent = parent_path(path).ok_or(NFS4ERR_NOENT)?.to_owned();
        session.current = Some(files.id(&parent));
        Ok(Vec::new())
    }

    // Attributes

    fn access(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let requested = args.u32()?;
        let attributes = self.attributes(session.current()?)?;
        let known = ACCESS4_READ
            | ACCESS4_LOOKUP
            | ACCESS4_MODIFY
            | ACCESS4_EXTEND
            | ACCESS4_DELETE
            | ACCESS4_EXECUTE;
        let mut allowed = ACCESS4_READ;
        if attributes.is_dir {
            allowed |= ACCESS4_LOOKUP;
        }
        if attributes.executable {
            allowed |= ACCESS4_EXECUTE;
        }
        if self.volume.writable() {
            allowed |= ACCESS4_MODIFY | ACCESS4_EXTEND | ACCESS4_DELETE;
        }
        let mut out = Vec::new();
        put_u32(&mut out, requested & known);
        put_u32(&mut out, requested & allowed);
        Ok(out)
    }

    fn put_attributes(&self, out: &mut Vec<u8>, requested: &[u32], file: FileId) -> Outcome<()> {
        let attributes = self.attributes(file)?;
        let space = if needs_space(requested) {
            self.volume.space()?
        } else {
            Space { total: 0, free: 0 }
        };
        let handle = lock(&self.files).handle(file);
        put_fattr(
            out,
            requested,
            &FileView {
                id: file,
                handle: &handle,
                attributes,
                writable: self.volume.writable(),
                space,
                owner: &self.owner,
            },
        );
        Ok(())
    }

    fn getattr(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let requested = args.bitmap()?;
        let mut out = Vec::new();
        self.put_attributes(&mut out, &requested, session.current()?)?;
        Ok(out)
    }

    fn same_attributes(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<bool> {
        let attributes = args.bitmap()?;
        let values = args.opaque()?;
        let mut given = Vec::new();
        put_bitmap(&mut given, &attributes);
        put_opaque(&mut given, values);
        let mut actual = Vec::new();
        self.put_attributes(&mut actual, &attributes, session.current()?)?;
        if Reader::new(&actual).bitmap()? != attributes {
            return Err(NFS4ERR_ATTRNOTSUPP.into());
        }
        Ok(given == actual)
    }

    fn setattr(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let state = StateId::decode(args)?;
        let requested = read_fattr(args, &self.owner)??;
        let file = session.current()?;
        self.check_writable()?;
        if requested.change.size.is_some() {
            self.file_attributes(file)?;
            lock(&self.state).check_io(state, file, Io::Write, Instant::now())?;
        }
        self.at_path(file, |path| {
            self.volume.set_attributes(path, &requested.change)
        })?;
        self.changed(file);
        let mut out = Vec::new();
        put_bitmap(&mut out, &requested.attributes);
        Ok(out)
    }

    // Directories

    fn readdir(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let from = args.u64()?;
        let _cookie_verifier: [u8; 8] = args.fixed()?;
        let _directory_bytes = args.u32()?;
        let maximum = usize::try_from(args.u32()?.min(MAX_IO)).unwrap_or(usize::MAX);
        let requested = args.bitmap()?;
        if matches!(from, 1 | 2) {
            return Err(NFS4ERR_BAD_COOKIE.into());
        }
        let directory = session.current()?;
        self.directory_attributes(directory)?;
        let path = self.path(directory)?;
        let mut entries: Vec<(u64, String)> = self
            .volume
            .list(&path)
            .map_err(stale)?
            .into_iter()
            .map(|name| (cookie(&name), name))
            .filter(|(cookie, _)| *cookie > from)
            .collect();
        entries.sort_unstable();

        // A cookie depends only on a name, so a listing needs no verifier.
        let mut out = vec![0; 8];
        // The status and the two booleans that end the listing.
        let room = maximum.saturating_sub(12);
        let mut complete = true;
        let mut listed = false;
        for (cookie, name) in entries {
            let mut entry = Vec::new();
            put_bool(&mut entry, true);
            put_u64(&mut entry, cookie);
            put_opaque(&mut entry, name.as_bytes());
            let file = lock(&self.files).id(&child_path(&path, &name));
            match self.put_attributes(&mut entry, &requested, file) {
                Ok(()) => {}
                // The entry was removed after the listing was read.
                Err(failure) if failure.status == NFS4ERR_STALE => continue,
                Err(failure) if requested.contains(&FATTR4_RDATTR_ERROR) => {
                    put_fattr_error(&mut entry, failure.status);
                }
                Err(failure) => return Err(failure),
            }
            if out.len() + entry.len() > room {
                complete = false;
                break;
            }
            out.extend_from_slice(&entry);
            listed = true;
        }
        if !complete && !listed {
            return Err(NFS4ERR_TOOSMALL.into());
        }
        put_bool(&mut out, false);
        put_bool(&mut out, complete);
        Ok(out)
    }

    fn create(&self, args: &mut Reader<'_>, session: &mut Session) -> Outcome<Vec<u8>> {
        match args.u32()? {
            NF4DIR => {}
            // The volume has no links, devices, sockets or pipes, and OPEN creates regular files.
            _ => return Err(NFS4ERR_BADTYPE.into()),
        }
        let name = name(args)?;
        let requested = read_fattr(args, &self.owner)??;
        self.check_writable()?;
        let directory = session.current()?;
        let before = self.directory_attributes(directory)?.change;
        let created = {
            let mut files = lock(&self.files);
            let path = child_path(files.path(directory).ok_or(NFS4ERR_STALE)?, name);
            self.volume.create_dir(&path)?;
            files.changed(directory);
            files.id(&path)
        };
        let after = self.attributes(directory)?.change;
        session.current = Some(created);
        let mut out = Vec::new();
        put_change(&mut out, before, after);
        put_bitmap(&mut out, &requested.attributes);
        Ok(out)
    }

    fn remove(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let name = name(args)?;
        self.check_writable()?;
        let directory = session.current()?;
        let before = self.directory_attributes(directory)?.change;
        {
            let mut state = lock(&self.state);
            let mut files = lock(&self.files);
            let path = child_path(files.path(directory).ok_or(NFS4ERR_STALE)?, name);
            self.volume.remove(&path)?;
            files.changed(directory);
            state.files_removed(&files.removed(&path));
        }
        let mut out = Vec::new();
        put_change(&mut out, before, self.attributes(directory)?.change);
        Ok(out)
    }

    fn rename(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let old_name = name(args)?;
        let new_name = name(args)?;
        self.check_writable()?;
        let source = session.saved.ok_or(NFS4ERR_NOFILEHANDLE)?;
        let target = session.current()?;
        let source_before = self.directory_attributes(source)?.change;
        let target_before = self.directory_attributes(target)?.change;
        {
            let mut state = lock(&self.state);
            let mut files = lock(&self.files);
            let from = child_path(files.path(source).ok_or(NFS4ERR_STALE)?, old_name);
            let to = child_path(files.path(target).ok_or(NFS4ERR_STALE)?, new_name);
            if to.starts_with(&format!("{from}/")) {
                return Err(NFS4ERR_INVAL.into());
            }
            let moved = self.volume.attributes(&from)?;
            if from != to {
                match self.volume.attributes(&to) {
                    Err(VolumeError::NotFound) => {}
                    Err(error) => return Err(error.into()),
                    Ok(replaced) if replaced.is_dir != moved.is_dir => {
                        return Err(NFS4ERR_EXIST.into());
                    }
                    Ok(replaced) if replaced.is_dir && !self.volume.list(&to)?.is_empty() => {
                        return Err(NFS4ERR_NOTEMPTY.into());
                    }
                    Ok(_) => {}
                }
                self.volume.rename(&from, &to)?;
                state.files_removed(&files.renamed(&from, &to));
                files.changed(source);
                files.changed(target);
            }
        }
        let mut out = Vec::new();
        put_change(&mut out, source_before, self.attributes(source)?.change);
        put_change(&mut out, target_before, self.attributes(target)?.change);
        Ok(out)
    }

    // Data

    fn read(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let state = StateId::decode(args)?;
        let offset = args.u64()?;
        let count = args.u32()?.min(MAX_IO);
        let file = session.current()?;
        lock(&self.state).check_io(state, file, Io::Read, Instant::now())?;
        let size = self.file_attributes(file)?.size;
        let data = self.at_path(file, |path| self.volume.read(path, offset, count))?;
        let end = offset.saturating_add(u64::try_from(data.len()).unwrap_or(u64::MAX));
        let mut out = Vec::new();
        put_bool(&mut out, end >= size);
        put_opaque(&mut out, &data);
        Ok(out)
    }

    fn write(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let state = StateId::decode(args)?;
        let offset = args.u64()?;
        let stable = args.u32()?;
        let data = args.opaque()?;
        if stable > FILE_SYNC4 {
            return Err(NFS4ERR_BADXDR.into());
        }
        let count = u32::try_from(data.len()).unwrap_or(u32::MAX);
        if count > MAX_IO {
            return Err(NFS4ERR_INVAL.into());
        }
        if offset.saturating_add(u64::from(count)) > i64::MAX.unsigned_abs() {
            return Err(NFS4ERR_FBIG.into());
        }
        let file = session.current()?;
        self.check_writable()?;
        lock(&self.state).check_io(state, file, Io::Write, Instant::now())?;
        self.file_attributes(file)?;
        let durable = stable != UNSTABLE4 || self.unstable_writes == UnstableWrites::MakeDurable;
        let stability =
            self.at_path(file, |path| self.volume.write(path, offset, data, durable))?;
        self.changed(file);
        let mut out = Vec::new();
        put_u32(&mut out, count);
        put_u32(
            &mut out,
            match stability {
                Stability::Durable => FILE_SYNC4,
                Stability::Unstable => UNSTABLE4,
            },
        );
        out.extend_from_slice(&self.write_verifier);
        Ok(out)
    }

    /// COMMIT covers the whole file, which includes the range that the client names.
    fn commit(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let offset = args.u64()?;
        let count = args.u32()?;
        if offset.checked_add(u64::from(count)).is_none() {
            return Err(NFS4ERR_INVAL.into());
        }
        let file = session.current()?;
        self.file_attributes(file)?;
        self.at_path(file, |path| self.volume.commit(path))?;
        Ok(self.write_verifier.to_vec())
    }

    // Clients, opens and locks

    fn set_client_id(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let verifier = args.fixed()?;
        let name = args.opaque()?;
        // The callback program, network and address: this server grants no delegation, so it never calls back.
        args.u32()?;
        args.opaque()?;
        args.opaque()?;
        args.u32()?;
        let (id, confirm) =
            lock(&self.state).set_client_id(name, verifier, session.principal, Instant::now())?;
        let mut out = Vec::new();
        put_u64(&mut out, id);
        out.extend_from_slice(&confirm);
        Ok(out)
    }

    fn open(&self, args: &mut Reader<'_>, session: &mut Session) -> Outcome<Vec<u8>> {
        let now = Instant::now();
        let seqid = args.u32()?;
        let access = args.u32()?;
        let deny = args.u32()?;
        let owner = owner(args)?;
        let create = match args.u32()? {
            OPEN4_NOCREATE => Ok(Create::No),
            OPEN4_CREATE => match args.u32()? {
                UNCHECKED4 => read_fattr(args, &self.owner)?.map(Create::Unchecked),
                GUARDED4 => read_fattr(args, &self.owner)?.map(Create::Guarded),
                EXCLUSIVE4 => Ok(Create::Exclusive(args.fixed()?)),
                _ => return Err(NFS4ERR_BADXDR.into()),
            },
            _ => return Err(NFS4ERR_BADXDR.into()),
        };
        let claim = args.u32()?;
        // A reclaim names no file but the current one, so it has no name to decode.
        let name = if claim == CLAIM_NULL {
            name(args)
        } else {
            Ok("")
        };
        let directory = session.current()?;

        let mut state = lock(&self.state);
        if let Turn::Repeat(replay) = state.open_turn(&owner, seqid, now)? {
            session.current = replay.current.or(session.current);
            return replay.outcome;
        }
        let outcome = (|| {
            match claim {
                CLAIM_NULL => {}
                // The handles of an earlier run are stale, so no client has anything to reclaim.
                CLAIM_PREVIOUS => return Err(NFS4ERR_NO_GRACE.into()),
                _ => return Err(NFS4ERR_NOTSUPP.into()),
            }
            if !valid_share(access, deny) {
                return Err(NFS4ERR_INVAL.into());
            }
            self.open_file(
                &mut state,
                OpenRequest {
                    owner: owner.clone(),
                    access,
                    deny,
                    create: create?,
                    directory,
                    name: name?,
                },
            )
        })();
        let outcome = outcome.map(|(file, body)| {
            session.current = Some(file);
            body
        });
        let replay = Replay {
            outcome: outcome.clone(),
            current: session.current,
        };
        state.open_done(&owner, seqid, replay, now);
        outcome
    }

    fn open_file(
        &self,
        state: &mut StateTable,
        request: OpenRequest<'_>,
    ) -> Outcome<(FileId, Vec<u8>)> {
        if !matches!(request.create, Create::No) || request.access & OPEN4_SHARE_ACCESS_WRITE != 0 {
            self.check_writable()?;
        }
        let before = self.directory_attributes(request.directory)?.change;
        let (file, set) = self.open_or_create(state, &request)?;
        let (id, confirm) = state.open(&request.owner, file, request.access, request.deny)?;
        let after = self.attributes(request.directory)?.change;
        let mut out = Vec::new();
        id.encode(&mut out);
        put_change(&mut out, before, after);
        let confirm = if confirm { OPEN4_RESULT_CONFIRM } else { 0 };
        put_u32(&mut out, confirm | OPEN4_RESULT_LOCKTYPE_POSIX);
        put_bitmap(&mut out, &set);
        put_u32(&mut out, OPEN_DELEGATE_NONE);
        Ok((file, out))
    }

    /// The file to open and the attributes that the request set on it.
    fn open_or_create(
        &self,
        state: &StateTable,
        request: &OpenRequest<'_>,
    ) -> Outcome<(FileId, Vec<u32>)> {
        let mut files = lock(&self.files);
        let directory = files.path(request.directory).ok_or(NFS4ERR_STALE)?;
        let path = child_path(directory, request.name);
        let found = match self.volume.attributes(&path) {
            Ok(attributes) => Some(attributes),
            Err(VolumeError::NotFound) if !matches!(request.create, Create::No) => None,
            Err(error) => return Err(error.into()),
        };
        let Some(attributes) = found else {
            self.volume.create_file(&path)?;
            files.changed(request.directory);
            let file = files.id(&path);
            return match &request.create {
                Create::Unchecked(requested) | Create::Guarded(requested) => {
                    self.volume.set_attributes(&path, &requested.change)?;
                    Ok((file, requested.attributes.clone()))
                }
                Create::Exclusive(verifier) => {
                    files.created_exclusively(file, *verifier);
                    Ok((file, Vec::new()))
                }
                Create::No => Ok((file, Vec::new())),
            };
        };
        let file = files.id(&path);
        match &request.create {
            Create::Guarded(_) => return Err(NFS4ERR_EXIST.into()),
            // The client repeats a request whose reply it lost.
            Create::Exclusive(verifier) if files.create_verifier(file) != Some(*verifier) => {
                return Err(NFS4ERR_EXIST.into());
            }
            _ => {}
        }
        if attributes.is_dir {
            return Err(NFS4ERR_ISDIR.into());
        }
        state.check_share(&request.owner, file, request.access, request.deny)?;
        // Of the attributes of a file that exists, UNCHECKED sets only a size of zero (RFC 7530, section 16.16.5).
        if let Create::Unchecked(requested) = &request.create
            && requested.change.size == Some(0)
        {
            self.volume.set_attributes(
                &path,
                &crate::nfs::volume::AttributeChange {
                    size: Some(0),
                    ..Default::default()
                },
            )?;
            files.changed(file);
            return Ok((file, vec![FATTR4_SIZE]));
        }
        Ok((file, Vec::new()))
    }

    /// Runs a request that changes the open `id`, in the order that the owner's sequence number gives.
    fn on_open(
        &self,
        id: StateId,
        seqid: u32,
        session: &Session,
        action: impl FnOnce(&mut StateTable, FileId) -> Outcome<Vec<u8>>,
    ) -> Outcome<Vec<u8>> {
        let file = session.current()?;
        let now = Instant::now();
        let mut state = lock(&self.state);
        let (owner, turn) = state.open_state_turn(id, seqid, now)?;
        if let Turn::Repeat(replay) = turn {
            return replay.outcome;
        }
        let outcome = action(&mut state, file);
        let replay = Replay {
            outcome: outcome.clone(),
            current: session.current,
        };
        state.open_done(&owner, seqid, replay, now);
        outcome
    }

    fn open_confirm(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let id = StateId::decode(args)?;
        let seqid = args.u32()?;
        self.on_open(id, seqid, session, |state, file| {
            Ok(encoded(state.confirm_open(id, file)?))
        })
    }

    fn open_downgrade(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let id = StateId::decode(args)?;
        let seqid = args.u32()?;
        let (access, deny) = (args.u32()?, args.u32()?);
        self.on_open(id, seqid, session, |state, file| {
            Ok(encoded(state.downgrade(id, file, access, deny)?))
        })
    }

    fn close(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let seqid = args.u32()?;
        let id = StateId::decode(args)?;
        self.on_open(id, seqid, session, |state, file| {
            Ok(encoded(state.close(id, file)?))
        })
    }

    fn lock(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let write = lock_type(args)?;
        let reclaim = args.bool()?;
        let (offset, length) = (args.u64()?, args.u64()?);
        let request = |file| -> Outcome<LockRequest> {
            if reclaim {
                return Err(NFS4ERR_NO_GRACE.into());
            }
            Ok(LockRequest {
                file,
                range: Range::new(offset, length)?,
                write,
            })
        };
        if args.bool()? {
            let open_seqid = args.u32()?;
            let open_id = StateId::decode(args)?;
            let lock_seqid = args.u32()?;
            let owner = owner(args)?;
            return self.on_open(open_id, open_seqid, session, |state, file| {
                let now = Instant::now();
                Ok(encoded(state.lock_new(
                    open_id,
                    &owner,
                    lock_seqid,
                    request(file)?,
                    now,
                )?))
            });
        }
        let id = StateId::decode(args)?;
        let seqid = args.u32()?;
        self.on_lock(id, seqid, session, |state, file| {
            Ok(encoded(state.lock_more(id, request(file)?)?))
        })
    }

    fn locku(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        lock_type(args)?;
        let seqid = args.u32()?;
        let id = StateId::decode(args)?;
        let (offset, length) = (args.u64()?, args.u64()?);
        self.on_lock(id, seqid, session, |state, file| {
            Ok(encoded(state.unlock(
                id,
                file,
                Range::new(offset, length)?,
            )?))
        })
    }

    fn on_lock(
        &self,
        id: StateId,
        seqid: u32,
        session: &Session,
        action: impl FnOnce(&mut StateTable, FileId) -> Outcome<Vec<u8>>,
    ) -> Outcome<Vec<u8>> {
        let file = session.current()?;
        let now = Instant::now();
        let mut state = lock(&self.state);
        let (owner, turn) = state.lock_state_turn(id, seqid, now)?;
        if let Turn::Repeat(replay) = turn {
            return replay.outcome;
        }
        let outcome = action(&mut state, file);
        let replay = Replay {
            outcome: outcome.clone(),
            current: session.current,
        };
        state.lock_done(&owner, seqid, replay, now);
        outcome
    }

    fn lockt(&self, args: &mut Reader<'_>, session: &Session) -> Outcome<Vec<u8>> {
        let write = lock_type(args)?;
        let range = Range::new(args.u64()?, args.u64()?);
        let owner = owner(args)?;
        let file = session.current()?;
        self.file_attributes(file)?;
        let request = LockRequest {
            file,
            range: range?,
            write,
        };
        lock(&self.state).test_lock(&owner, request, Instant::now())?;
        Ok(Vec::new())
    }
}

fn encoded(id: StateId) -> Vec<u8> {
    let mut out = Vec::new();
    id.encode(&mut out);
    out
}

fn combine(change: u64, generation: u64) -> u64 {
    let mut hasher = DefaultHasher::new();
    (change, generation).hash(&mut hasher);
    hasher.finish()
}
