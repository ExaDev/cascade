//! Clients, their leases, and the opens and byte-range locks that they hold (RFC 7530, sections 9 and 16).
//!
//! Every method that depends on time takes the current [`Instant`]. A lease that a client has let lapse is ended by `StateTable::expire`, which each method calls first, so a lapsed client can never keep another one out.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use super::codec::{BadXdr, Reader, put_opaque, put_u32, put_u64};
use super::handles::FileId;
use super::proto::{
    NFS4_OK, NFS4ERR_BAD_SEQID, NFS4ERR_BAD_STATEID, NFS4ERR_BADXDR, NFS4ERR_CLID_INUSE,
    NFS4ERR_DENIED, NFS4ERR_EXPIRED, NFS4ERR_INVAL, NFS4ERR_LOCKED, NFS4ERR_LOCKS_HELD,
    NFS4ERR_NOFILEHANDLE, NFS4ERR_OLD_STATEID, NFS4ERR_OPENMODE, NFS4ERR_SHARE_DENIED,
    NFS4ERR_STALE_CLIENTID, NFS4ERR_STALE_STATEID, OPEN4_SHARE_ACCESS_BOTH,
    OPEN4_SHARE_ACCESS_READ, OPEN4_SHARE_ACCESS_WRITE, OPEN4_SHARE_DENY_BOTH,
    OPEN4_SHARE_DENY_READ, OPEN4_SHARE_DENY_WRITE, READ_LT, WRITE_LT,
};

/// How long a client keeps its state without renewing it.
pub const LEASE: Duration = Duration::from_secs(90);

pub type ClientId = u64;

/// Why an operation failed, with the result that some statuses carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub status: u32,
    pub body: Vec<u8>,
}

impl From<u32> for Failure {
    fn from(status: u32) -> Self {
        Self {
            status,
            body: Vec::new(),
        }
    }
}

pub type Outcome<T> = Result<T, Failure>;

/// A `stateid4`, whose opaque part is the server instance and the number of the state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateId {
    seqid: u32,
    instance: u32,
    number: u64,
}

impl StateId {
    /// Names no state: I/O by a client that has not opened the file.
    pub const ANONYMOUS: Self = Self {
        seqid: 0,
        instance: 0,
        number: 0,
    };
    /// As [`Self::ANONYMOUS`], and a READ with it ignores share reservations.
    pub const READ_BYPASS: Self = Self {
        seqid: u32::MAX,
        instance: u32::MAX,
        number: u64::MAX,
    };

    pub fn decode(args: &mut Reader<'_>) -> Result<Self, BadXdr> {
        Ok(Self {
            seqid: args.u32()?,
            instance: args.u32()?,
            number: args.u64()?,
        })
    }

    pub fn encode(self, out: &mut Vec<u8>) {
        put_u32(out, self.seqid);
        put_u32(out, self.instance);
        put_u64(out, self.number);
    }
}

/// An open-owner or a lock-owner: a client and the name that it chose.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Owner {
    pub client: ClientId,
    pub name: Vec<u8>,
}

/// A byte range with an inclusive end, so that a range to the end of the file ends at [`u64::MAX`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    start: u64,
    end: u64,
}

impl Range {
    /// The range of a LOCK, LOCKT or LOCKU, in which a length of all ones means to the end of the file.
    pub fn new(offset: u64, length: u64) -> Result<Self, u32> {
        let end = match length {
            0 => return Err(NFS4ERR_INVAL),
            u64::MAX => u64::MAX,
            _ => offset.checked_add(length - 1).ok_or(NFS4ERR_INVAL)?,
        };
        Ok(Self { start: offset, end })
    }

    const fn overlaps(self, other: Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    const fn touches(self, other: Self) -> bool {
        self.start <= other.end.saturating_add(1) && other.start <= self.end.saturating_add(1)
    }

    const fn length(self) -> u64 {
        if self.end == u64::MAX {
            u64::MAX
        } else {
            self.end - self.start + 1
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HeldLock {
    owner: Owner,
    range: Range,
    write: bool,
}

/// The reply to the latest request of an owner, returned again when the client repeats the request.
#[derive(Debug, Clone)]
pub struct Replay {
    pub outcome: Outcome<Vec<u8>>,
    /// The current filehandle after the operation.
    pub current: Option<FileId>,
}

#[derive(Debug)]
struct Sequence {
    seqid: u32,
    replay: Option<Replay>,
    used: Instant,
}

/// What to do with a request that carries an owner's sequence number.
#[derive(Debug)]
pub enum Turn {
    Run,
    Repeat(Replay),
}

#[derive(Debug)]
struct OpenOwner {
    sequence: Sequence,
    confirmed: bool,
    /// The open that the latest request closed, by which a repeated CLOSE finds this owner.
    closed: Option<u64>,
}

#[derive(Debug)]
struct Open {
    owner: Owner,
    file: FileId,
    access: u32,
    deny: u32,
    seqid: u32,
}

#[derive(Debug)]
struct LockState {
    owner: Owner,
    open: u64,
    file: FileId,
    seqid: u32,
}

#[derive(Debug)]
struct Client {
    name: Vec<u8>,
    verifier: [u8; 8],
    principal: Option<u32>,
    confirm: [u8; 8],
    renewed: Instant,
    /// The state that ended with the lease, until the client identifies itself again.
    expired: HashSet<u64>,
}

#[derive(Debug)]
struct Unconfirmed {
    id: ClientId,
    verifier: [u8; 8],
    principal: Option<u32>,
    confirm: [u8; 8],
    made: Instant,
}

/// How a request will use a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Io {
    Read,
    Write,
}

/// The lock that a LOCK or LOCKT asks for.
#[derive(Debug, Clone, Copy)]
pub struct LockRequest {
    pub file: FileId,
    pub range: Range,
    pub write: bool,
}

#[derive(Debug)]
pub struct StateTable {
    instance: u32,
    next: u64,
    clients: HashMap<ClientId, Client>,
    unconfirmed: HashMap<Vec<u8>, Unconfirmed>,
    open_owners: HashMap<Owner, OpenOwner>,
    opens: HashMap<u64, Open>,
    lock_owners: HashMap<Owner, Sequence>,
    lock_states: HashMap<u64, LockState>,
    held: HashMap<FileId, Vec<HeldLock>>,
}

/// Statuses after which the owner's sequence number stays as it was (RFC 7530, section 9.1.7).
const fn keeps_seqid(status: u32) -> bool {
    matches!(
        status,
        NFS4ERR_STALE_CLIENTID
            | NFS4ERR_STALE_STATEID
            | NFS4ERR_BAD_STATEID
            | NFS4ERR_BAD_SEQID
            | NFS4ERR_BADXDR
            | NFS4ERR_NOFILEHANDLE
    )
}

impl StateTable {
    /// `instance` tells the state of this server from that of an earlier one.
    #[must_use]
    pub fn new(instance: u32) -> Self {
        Self {
            instance,
            next: 1,
            clients: HashMap::new(),
            unconfirmed: HashMap::new(),
            open_owners: HashMap::new(),
            opens: HashMap::new(),
            lock_owners: HashMap::new(),
            lock_states: HashMap::new(),
            held: HashMap::new(),
        }
    }

    const fn state_id(&self, number: u64, seqid: u32) -> StateId {
        StateId {
            seqid,
            instance: self.instance,
            number,
        }
    }

    const fn number(&mut self) -> u64 {
        let number = self.next;
        self.next += 1;
        number
    }

    /// Ends the leases that have lapsed. A client without state has nothing to lose, so its identity stays.
    fn expire(&mut self, now: Instant) {
        let lapsed: Vec<ClientId> = self
            .clients
            .iter()
            .filter(|(_, client)| now.duration_since(client.renewed) > LEASE)
            .map(|(id, _)| *id)
            .collect();
        for id in lapsed {
            let lost = self.drop_state(id);
            if let Some(client) = self.clients.get_mut(&id) {
                client.expired.extend(lost);
            }
        }
        self.unconfirmed
            .retain(|_, pending| now.duration_since(pending.made) <= LEASE);
        let in_use: HashSet<&Owner> = self.opens.values().map(|open| &open.owner).collect();
        self.open_owners.retain(|owner, record| {
            in_use.contains(owner) || now.duration_since(record.sequence.used) <= LEASE
        });
    }

    /// Releases everything that a client holds and returns the numbers of its states.
    fn drop_state(&mut self, client: ClientId) -> Vec<u64> {
        let opens = self
            .opens
            .iter()
            .filter(|(_, open)| open.owner.client == client)
            .map(|(id, _)| *id);
        let locks = self
            .lock_states
            .iter()
            .filter(|(_, lock)| lock.owner.client == client)
            .map(|(id, _)| *id);
        let lost: Vec<u64> = opens.chain(locks).collect();
        self.opens.retain(|_, open| open.owner.client != client);
        self.lock_states
            .retain(|_, lock| lock.owner.client != client);
        self.open_owners.retain(|owner, _| owner.client != client);
        self.lock_owners.retain(|owner, _| owner.client != client);
        self.held.retain(|_, locks| {
            locks.retain(|lock| lock.owner.client != client);
            !locks.is_empty()
        });
        lost
    }

    // Clients

    /// SETCLIENTID: returns the client id and the verifier with which to confirm it.
    pub fn set_client_id(
        &mut self,
        name: &[u8],
        verifier: [u8; 8],
        principal: Option<u32>,
        now: Instant,
    ) -> Outcome<(ClientId, [u8; 8])> {
        self.expire(now);
        let known = self
            .clients
            .iter()
            .find(|(_, client)| client.name == name)
            .map(|(id, client)| (*id, client.verifier, client.principal));
        let id = match known {
            Some((id, _, holder)) if holder != principal && self.holds_state(id) => {
                // The body is the address of the client that uses the name. Every client is on this host, and the port that it used says nothing, so the address is the unspecified one.
                let mut body = Vec::new();
                put_opaque(&mut body, b"tcp");
                put_opaque(&mut body, b"0.0.0.0.0.0");
                return Err(Failure {
                    status: NFS4ERR_CLID_INUSE,
                    body,
                });
            }
            // The client did not restart: it only changes its callback, which this server never uses.
            Some((id, before, holder)) if before == verifier && holder == principal => id,
            _ => u64::from(self.instance) << 32 | (self.number() & u64::from(u32::MAX)),
        };
        let confirm = self.number().to_be_bytes();
        self.unconfirmed.insert(
            name.to_vec(),
            Unconfirmed {
                id,
                verifier,
                principal,
                confirm,
                made: now,
            },
        );
        Ok((id, confirm))
    }

    pub fn confirm_client_id(
        &mut self,
        id: ClientId,
        confirm: [u8; 8],
        principal: Option<u32>,
        now: Instant,
    ) -> Outcome<()> {
        self.expire(now);
        let pending = self
            .unconfirmed
            .iter()
            .find(|(_, pending)| pending.id == id && pending.confirm == confirm)
            .map(|(name, _)| name.clone());
        let Some(name) = pending else {
            // A repeated confirmation has nothing left to do.
            return match self.clients.get(&id) {
                Some(client) if client.confirm == confirm => Ok(()),
                _ => Err(NFS4ERR_STALE_CLIENTID.into()),
            };
        };
        let Some(pending) = self.unconfirmed.remove(&name) else {
            return Err(NFS4ERR_STALE_CLIENTID.into());
        };
        if pending.principal != principal {
            self.unconfirmed.insert(name, pending);
            return Err(NFS4ERR_CLID_INUSE.into());
        }
        // A client that restarted no longer knows the state of its earlier run.
        let earlier: Vec<ClientId> = self
            .clients
            .iter()
            .filter(|(known, client)| client.name == name && **known != id)
            .map(|(known, _)| *known)
            .collect();
        for client in earlier {
            self.drop_state(client);
            self.clients.remove(&client);
        }
        self.clients.insert(
            id,
            Client {
                name,
                verifier: pending.verifier,
                principal,
                confirm,
                renewed: now,
                expired: HashSet::new(),
            },
        );
        Ok(())
    }

    pub fn renew(&mut self, id: ClientId, now: Instant) -> Outcome<()> {
        self.expire(now);
        let client = self
            .clients
            .get_mut(&id)
            .ok_or_else(|| Failure::from(NFS4ERR_STALE_CLIENTID))?;
        if !client.expired.is_empty() {
            return Err(NFS4ERR_EXPIRED.into());
        }
        client.renewed = now;
        Ok(())
    }

    fn holds_state(&self, client: ClientId) -> bool {
        self.opens.values().any(|open| open.owner.client == client)
    }

    // Sequence numbers

    fn turn(sequence: &Sequence, seqid: u32) -> Outcome<Turn> {
        if seqid == sequence.seqid.wrapping_add(1) {
            return Ok(Turn::Run);
        }
        match &sequence.replay {
            Some(replay) if seqid == sequence.seqid => Ok(Turn::Repeat(replay.clone())),
            _ => Err(NFS4ERR_BAD_SEQID.into()),
        }
    }

    /// Whether an OPEN is new or a repetition. An owner that never confirmed its first open may start again with any number, and loses that open.
    pub fn open_turn(&mut self, owner: &Owner, seqid: u32, now: Instant) -> Outcome<Turn> {
        self.renew(owner.client, now)?;
        let Some(record) = self.open_owners.get(owner) else {
            return Ok(Turn::Run);
        };
        match Self::turn(&record.sequence, seqid) {
            Ok(Turn::Run) if record.confirmed => Ok(Turn::Run),
            Ok(Turn::Repeat(replay)) => Ok(Turn::Repeat(replay)),
            _ if !record.confirmed => {
                self.open_owners.remove(owner);
                self.opens.retain(|_, open| open.owner != *owner);
                Ok(Turn::Run)
            }
            other => other,
        }
    }

    /// Whether a request on an open is new or a repetition, and the owner of the open.
    pub fn open_state_turn(
        &mut self,
        id: StateId,
        seqid: u32,
        now: Instant,
    ) -> Outcome<(Owner, Turn)> {
        self.expire(now);
        let number = self.number_of(id)?;
        let owner = match self.opens.get(&number) {
            Some(open) => open.owner.clone(),
            None => self
                .open_owners
                .iter()
                .find(|(_, record)| record.closed == Some(number))
                .map(|(owner, _)| owner.clone())
                .ok_or_else(|| self.unknown(number))?,
        };
        self.renew(owner.client, now)?;
        let record = self
            .open_owners
            .get(&owner)
            .ok_or_else(|| Failure::from(NFS4ERR_BAD_STATEID))?;
        let turn = Self::turn(&record.sequence, seqid)?;
        Ok((owner, turn))
    }

    pub fn lock_state_turn(
        &mut self,
        id: StateId,
        seqid: u32,
        now: Instant,
    ) -> Outcome<(Owner, Turn)> {
        self.expire(now);
        let number = self.number_of(id)?;
        let owner = self
            .lock_states
            .get(&number)
            .map(|lock| lock.owner.clone())
            .ok_or_else(|| self.unknown(number))?;
        self.renew(owner.client, now)?;
        let sequence = self
            .lock_owners
            .get(&owner)
            .ok_or_else(|| Failure::from(NFS4ERR_BAD_STATEID))?;
        let turn = Self::turn(sequence, seqid)?;
        Ok((owner, turn))
    }

    /// Records the outcome of a request of an open-owner. The owner exists from its first request on.
    pub fn open_done(&mut self, owner: &Owner, seqid: u32, replay: Replay, now: Instant) {
        if keeps_seqid(status_of(&replay)) {
            return;
        }
        let sequence = Sequence {
            seqid,
            replay: Some(replay),
            used: now,
        };
        if let Some(record) = self.open_owners.get_mut(owner) {
            record.sequence = sequence;
        } else {
            self.open_owners.insert(
                owner.clone(),
                OpenOwner {
                    sequence,
                    confirmed: false,
                    closed: None,
                },
            );
        }
    }

    pub fn lock_done(&mut self, owner: &Owner, seqid: u32, replay: Replay, now: Instant) {
        if keeps_seqid(status_of(&replay)) {
            return;
        }
        if let Some(sequence) = self.lock_owners.get_mut(owner) {
            *sequence = Sequence {
                seqid,
                replay: Some(replay),
                used: now,
            };
        }
    }

    // Opens

    /// Whether `owner` may open `file` so, beside the opens of others.
    pub fn check_share(
        &self,
        owner: &Owner,
        file: FileId,
        access: u32,
        deny: u32,
    ) -> Result<(), u32> {
        let conflict = self.opens.values().any(|open| {
            open.file == file
                && open.owner != *owner
                && (open.deny & access != 0 || open.access & deny != 0)
        });
        if conflict {
            Err(NFS4ERR_SHARE_DENIED)
        } else {
            Ok(())
        }
    }

    /// Opens `file`, or widens the open that the owner has on it. Returns the state and whether the owner must confirm it.
    pub fn open(
        &mut self,
        owner: &Owner,
        file: FileId,
        access: u32,
        deny: u32,
    ) -> Result<(StateId, bool), u32> {
        self.check_share(owner, file, access, deny)?;
        let known = self
            .opens
            .iter_mut()
            .find(|(_, open)| open.file == file && open.owner == *owner);
        let (number, seqid) = if let Some((number, open)) = known {
            open.access |= access;
            open.deny |= deny;
            open.seqid += 1;
            (*number, open.seqid)
        } else {
            let number = self.number();
            self.opens.insert(
                number,
                Open {
                    owner: owner.clone(),
                    file,
                    access,
                    deny,
                    seqid: 1,
                },
            );
            (number, 1)
        };
        let confirmed = self
            .open_owners
            .get(owner)
            .is_some_and(|record| record.confirmed);
        Ok((self.state_id(number, seqid), !confirmed))
    }

    pub fn confirm_open(&mut self, id: StateId, file: FileId) -> Result<StateId, u32> {
        let number = self.current_open(id, file)?;
        let open = self.opens.get_mut(&number).ok_or(NFS4ERR_BAD_STATEID)?;
        let record = self
            .open_owners
            .get_mut(&open.owner)
            .ok_or(NFS4ERR_BAD_STATEID)?;
        if record.confirmed {
            return Err(NFS4ERR_BAD_STATEID);
        }
        record.confirmed = true;
        open.seqid += 1;
        let seqid = open.seqid;
        Ok(self.state_id(number, seqid))
    }

    pub fn downgrade(
        &mut self,
        id: StateId,
        file: FileId,
        access: u32,
        deny: u32,
    ) -> Result<StateId, u32> {
        let number = self.current_open(id, file)?;
        let open = self.opens.get_mut(&number).ok_or(NFS4ERR_BAD_STATEID)?;
        if !valid_share(access, deny) || access & !open.access != 0 || deny & !open.deny != 0 {
            return Err(NFS4ERR_INVAL);
        }
        open.access = access;
        open.deny = deny;
        open.seqid += 1;
        let seqid = open.seqid;
        Ok(self.state_id(number, seqid))
    }

    /// Closes an open and releases the locks that depend on it.
    pub fn close(&mut self, id: StateId, file: FileId) -> Result<StateId, u32> {
        let number = self.current_open(id, file)?;
        let open = self.opens.remove(&number).ok_or(NFS4ERR_BAD_STATEID)?;
        if let Some(record) = self.open_owners.get_mut(&open.owner) {
            record.closed = Some(number);
        }
        let owners: Vec<Owner> = self
            .lock_states
            .values()
            .filter(|lock| lock.open == number)
            .map(|lock| lock.owner.clone())
            .collect();
        self.lock_states.retain(|_, lock| lock.open != number);
        for owner in &owners {
            self.release(owner, file, FULL);
            self.forget_idle_lock_owner(owner);
        }
        Ok(self.state_id(number, open.seqid.wrapping_add(1)))
    }

    /// Ends the state on files that no longer exist, whose handles are stale.
    pub fn files_removed(&mut self, files: &[FileId]) {
        self.opens.retain(|_, open| !files.contains(&open.file));
        self.lock_states
            .retain(|_, lock| !files.contains(&lock.file));
        for file in files {
            self.held.remove(file);
        }
    }

    /// The number of a confirmed or unconfirmed open whose state id is current.
    fn current_open(&self, id: StateId, file: FileId) -> Result<u64, u32> {
        let number = self.number_of(id).map_err(|failure| failure.status)?;
        let open = self
            .opens
            .get(&number)
            .ok_or_else(|| self.unknown(number).status)?;
        check_seqid(id.seqid, open.seqid)?;
        if open.file == file {
            Ok(number)
        } else {
            Err(NFS4ERR_BAD_STATEID)
        }
    }

    fn number_of(&self, id: StateId) -> Outcome<u64> {
        if id == StateId::ANONYMOUS || id == StateId::READ_BYPASS {
            return Err(NFS4ERR_BAD_STATEID.into());
        }
        if id.instance == self.instance {
            Ok(id.number)
        } else {
            Err(NFS4ERR_STALE_STATEID.into())
        }
    }

    fn unknown(&self, number: u64) -> Failure {
        let expired = self
            .clients
            .values()
            .any(|client| client.expired.contains(&number));
        if expired {
            NFS4ERR_EXPIRED.into()
        } else {
            NFS4ERR_BAD_STATEID.into()
        }
    }

    /// Whether the holder of `id` may read or write `file`. Renews the holder's lease.
    pub fn check_io(&mut self, id: StateId, file: FileId, io: Io, now: Instant) -> Outcome<()> {
        self.expire(now);
        if id == StateId::ANONYMOUS || id == StateId::READ_BYPASS {
            if id == StateId::READ_BYPASS && io == Io::Read {
                return Ok(());
            }
            let denied = match io {
                Io::Read => OPEN4_SHARE_DENY_READ,
                Io::Write => OPEN4_SHARE_DENY_WRITE,
            };
            let locked = self
                .opens
                .values()
                .any(|open| open.file == file && open.deny & denied != 0);
            return if locked {
                Err(NFS4ERR_LOCKED.into())
            } else {
                Ok(())
            };
        }
        let number = self.number_of(id)?;
        let lock = self.lock_states.get(&number);
        let open = self
            .opens
            .get(&lock.map_or(number, |lock| lock.open))
            .ok_or_else(|| self.unknown(number))?;
        check_seqid(id.seqid, lock.map_or(open.seqid, |lock| lock.seqid))?;
        let confirmed = self
            .open_owners
            .get(&open.owner)
            .is_some_and(|owner| owner.confirmed);
        if open.file != file || !confirmed {
            return Err(NFS4ERR_BAD_STATEID.into());
        }
        // A client that opened a file only to write may still read it, to fill the rest of a page (RFC 7530, section 9.1.6 allows this).
        if io == Io::Write && open.access & OPEN4_SHARE_ACCESS_WRITE == 0 {
            return Err(NFS4ERR_OPENMODE.into());
        }
        let client = open.owner.client;
        self.renew(client, now)
    }

    // Byte-range locks

    /// LOCK by a lock-owner that has no lock on the file yet, on behalf of the open `id`.
    pub fn lock_new(
        &mut self,
        id: StateId,
        owner: &Owner,
        seqid: u32,
        request: LockRequest,
        now: Instant,
    ) -> Outcome<StateId> {
        let open_number = self.current_open(id, request.file)?;
        let open = self
            .opens
            .get(&open_number)
            .ok_or_else(|| Failure::from(NFS4ERR_BAD_STATEID))?;
        if open.owner.client != owner.client {
            return Err(NFS4ERR_INVAL.into());
        }
        if let Some(sequence) = self.lock_owners.get(owner)
            && !matches!(Self::turn(sequence, seqid), Ok(Turn::Run))
        {
            return Err(NFS4ERR_BAD_SEQID.into());
        }
        check_lock_mode(open, request.write)?;
        self.acquire(owner, request)?;
        self.lock_owners.insert(
            owner.clone(),
            Sequence {
                seqid,
                replay: None,
                used: now,
            },
        );
        let known = self
            .lock_states
            .iter_mut()
            .find(|(_, lock)| lock.owner == *owner && lock.file == request.file);
        if let Some((number, lock)) = known {
            lock.open = open_number;
            lock.seqid += 1;
            let (number, seqid) = (*number, lock.seqid);
            return Ok(self.state_id(number, seqid));
        }
        let number = self.number();
        self.lock_states.insert(
            number,
            LockState {
                owner: owner.clone(),
                open: open_number,
                file: request.file,
                seqid: 1,
            },
        );
        Ok(self.state_id(number, 1))
    }

    /// LOCK by a lock-owner that has the lock state `id`.
    pub fn lock_more(&mut self, id: StateId, request: LockRequest) -> Outcome<StateId> {
        let (number, owner) = self.current_lock(id, request.file)?;
        let open = self
            .lock_states
            .get(&number)
            .and_then(|lock| self.opens.get(&lock.open))
            .ok_or_else(|| Failure::from(NFS4ERR_BAD_STATEID))?;
        check_lock_mode(open, request.write)?;
        self.acquire(&owner, request)?;
        Ok(self.advance_lock(number)?)
    }

    pub fn unlock(&mut self, id: StateId, file: FileId, range: Range) -> Outcome<StateId> {
        let (number, owner) = self.current_lock(id, file)?;
        self.release(&owner, file, range);
        Ok(self.advance_lock(number)?)
    }

    /// LOCKT: whether `owner` could take the lock.
    pub fn test_lock(&mut self, owner: &Owner, request: LockRequest, now: Instant) -> Outcome<()> {
        self.renew(owner.client, now)?;
        self.conflict(owner, request)
    }

    /// `RELEASE_LOCKOWNER`: the client will not use the lock-owner again.
    pub fn release_lock_owner(&mut self, owner: &Owner, now: Instant) -> Outcome<()> {
        self.renew(owner.client, now)?;
        if self
            .held
            .values()
            .flatten()
            .any(|lock| lock.owner == *owner)
        {
            return Err(NFS4ERR_LOCKS_HELD.into());
        }
        self.lock_states.retain(|_, lock| lock.owner != *owner);
        self.lock_owners.remove(owner);
        Ok(())
    }

    fn current_lock(&self, id: StateId, file: FileId) -> Outcome<(u64, Owner)> {
        let number = self.number_of(id)?;
        let lock = self
            .lock_states
            .get(&number)
            .ok_or_else(|| self.unknown(number))?;
        check_seqid(id.seqid, lock.seqid)?;
        if lock.file == file {
            Ok((number, lock.owner.clone()))
        } else {
            Err(NFS4ERR_BAD_STATEID.into())
        }
    }

    fn advance_lock(&mut self, number: u64) -> Result<StateId, u32> {
        let lock = self
            .lock_states
            .get_mut(&number)
            .ok_or(NFS4ERR_BAD_STATEID)?;
        lock.seqid += 1;
        let seqid = lock.seqid;
        Ok(self.state_id(number, seqid))
    }

    fn conflict(&self, owner: &Owner, request: LockRequest) -> Outcome<()> {
        let holder = self.held.get(&request.file).and_then(|locks| {
            locks.iter().find(|lock| {
                lock.owner != *owner
                    && (lock.write || request.write)
                    && lock.range.overlaps(request.range)
            })
        });
        holder.map_or(Ok(()), |lock| {
            let mut body = Vec::new();
            put_u64(&mut body, lock.range.start);
            put_u64(&mut body, lock.range.length());
            put_u32(&mut body, if lock.write { WRITE_LT } else { READ_LT });
            put_u64(&mut body, lock.owner.client);
            put_opaque(&mut body, &lock.owner.name);
            Err(Failure {
                status: NFS4ERR_DENIED,
                body,
            })
        })
    }

    fn acquire(&mut self, owner: &Owner, request: LockRequest) -> Outcome<()> {
        self.conflict(owner, request)?;
        self.release(owner, request.file, request.range);
        let locks = self.held.entry(request.file).or_default();
        let mut range = request.range;
        locks.retain(|lock| {
            let joins =
                lock.owner == *owner && lock.write == request.write && lock.range.touches(range);
            if joins {
                range.start = range.start.min(lock.range.start);
                range.end = range.end.max(lock.range.end);
            }
            !joins
        });
        locks.push(HeldLock {
            owner: owner.clone(),
            range,
            write: request.write,
        });
        Ok(())
    }

    /// Releases the part of the owner's locks that is in `range`.
    fn release(&mut self, owner: &Owner, file: FileId, range: Range) {
        let Some(locks) = self.held.get_mut(&file) else {
            return;
        };
        let (mine, mut kept): (Vec<_>, Vec<_>) = std::mem::take(locks)
            .into_iter()
            .partition(|lock| lock.owner == *owner && lock.range.overlaps(range));
        for lock in mine {
            if lock.range.start < range.start {
                let mut below = lock.clone();
                below.range.end = range.start - 1;
                kept.push(below);
            }
            if lock.range.end > range.end {
                let mut above = lock;
                above.range.start = range.end + 1;
                kept.push(above);
            }
        }
        if kept.is_empty() {
            self.held.remove(&file);
        } else {
            *locks = kept;
        }
    }

    fn forget_idle_lock_owner(&mut self, owner: &Owner) {
        if !self.lock_states.values().any(|lock| lock.owner == *owner) {
            self.lock_owners.remove(owner);
        }
    }
}

const FULL: Range = Range {
    start: 0,
    end: u64::MAX,
};

fn status_of(replay: &Replay) -> u32 {
    replay
        .outcome
        .as_ref()
        .map_or_else(|failure| failure.status, |_| NFS4_OK)
}

const fn check_seqid(given: u32, current: u32) -> Result<(), u32> {
    if given == current {
        Ok(())
    } else if given < current {
        Err(NFS4ERR_OLD_STATEID)
    } else {
        Err(NFS4ERR_BAD_STATEID)
    }
}

const fn check_lock_mode(open: &Open, write: bool) -> Result<(), u32> {
    let needed = if write {
        OPEN4_SHARE_ACCESS_WRITE
    } else {
        OPEN4_SHARE_ACCESS_READ
    };
    if open.access & needed == 0 {
        Err(NFS4ERR_OPENMODE)
    } else {
        Ok(())
    }
}

/// Whether an OPEN may ask for this access and denial.
#[must_use]
pub const fn valid_share(access: u32, deny: u32) -> bool {
    access != 0 && access <= OPEN4_SHARE_ACCESS_BOTH && deny <= OPEN4_SHARE_DENY_BOTH
}
