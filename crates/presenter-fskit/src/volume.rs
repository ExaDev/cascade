//! A presented tree as a volume of `FSKit`.
//!
//! The methods translate between the types of `FSKit` and the requests of [`Server`], which serves the tree. That also applies the rules of a read-only volume, so they hold whatever the kernel lets through.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use block2::{DynBlock, StackBlock};
use cascade_presenter_fuse::held_lock::HeldLock;
use cascade_presenter_fuse::host_tree::{HostTree, HostTreeOptions};
use cascade_presenter_fuse::node_fs::{
    FsError, FsResult, NewTime, NodeAttr, NodeEntry, NodeFs, Op, Reply, Server, SetAttr, Timestamp,
};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{AnyThread, DefinedClass, Encode, Encoding, Message, define_class, msg_send, sel};
use objc2_foundation::{NSData, NSError, NSString, NSUUID};
use objc2_fs_kit::{
    FSDeactivateOptions, FSDirectoryCookie, FSDirectoryEntryPacker, FSDirectoryVerifier,
    FSFileName, FSItem, FSItemAttribute, FSItemAttributes, FSItemGetAttributesRequest, FSItemID,
    FSItemSetAttributesRequest, FSItemType, FSMutableFileDataBuffer, FSStatFSResult, FSSyncFlags,
    FSTaskOptions, FSVolume, FSVolumeCaseFormat, FSVolumeIdentifier, FSVolumeOpenCloseOperations,
    FSVolumeOpenModes, FSVolumeOperations, FSVolumePathConfOperations, FSVolumeReadWriteOperations,
    FSVolumeSupportedCapabilities, fs_errorForPOSIXError,
};

use crate::bundle::SHORT_NAME;
use crate::coherency::{
    CacheMode, FSVolumeDataCacheHandler, Granted, grant, grant_result, pointer,
};
use crate::policy::{Coherency, VolumeKind};

/// The number of the root in [`HostTree`].
const ROOT: u64 = 1;

/// `FSKit` numbers the root 2, and gives 1 to the directory above it. A tree numbers its root 1 and everything else from there on.
const fn item_id(ino: u64) -> FSItemID {
    FSItemID(ino + 1)
}

/// Where the entries of a directory begin after `.` and `..`. The cookie of an entry is the position of the next one, and no position is the initial cookie, zero.
const FIRST_CHILD: u64 = 2;

/// Any verifier but the initial one. The entries that one pass over a directory returns are those of its start, so no pass becomes invalid.
const VERIFIER: FSDirectoryVerifier = 1;

pub(crate) fn error_object(error: FsError) -> Retained<NSError> {
    // SAFETY: The function takes any error number.
    unsafe { fs_errorForPOSIXError(error.0) }
}

/// Answer a request that returns nothing but whether it failed.
pub(crate) fn answer(reply: &DynBlock<dyn Fn(*mut NSError)>, result: FsResult<()>) {
    let error = result.err().map(error_object);
    reply.call((pointer(error.as_ref()),));
}

fn answer_count(reply: &DynBlock<dyn Fn(usize, *mut NSError)>, result: FsResult<usize>) {
    match result {
        Ok(count) => reply.call((count, std::ptr::null_mut())),
        Err(error) => reply.call((0, pointer(Some(&error_object(error))))),
    }
}

fn answer_with<T: Message>(
    reply: &DynBlock<dyn Fn(*mut T, *mut NSError)>,
    result: FsResult<Retained<T>>,
) {
    match result {
        Ok(value) => reply.call((pointer(Some(&value)), std::ptr::null_mut())),
        Err(error) => reply.call((std::ptr::null_mut(), pointer(Some(&error_object(error))))),
    }
}

fn answer_item(
    reply: &DynBlock<dyn Fn(*mut FSItem, *mut FSFileName, *mut NSError)>,
    result: FsResult<(Retained<Item>, Retained<FSFileName>)>,
) {
    use std::ptr::null_mut;
    match result {
        Ok((item, name)) => {
            let item = Retained::into_super(item);
            reply.call((pointer(Some(&item)), pointer(Some(&name)), null_mut()));
        }
        Err(error) => reply.call((null_mut(), null_mut(), pointer(Some(&error_object(error))))),
    }
}

fn bytes_of(name: &FSFileName) -> OsString {
    // SAFETY: The property has no precondition.
    OsString::from_vec(unsafe { name.data() }.to_vec())
}

fn file_name(name: &OsStr) -> Retained<FSFileName> {
    // SAFETY: As in [`bytes_of`].
    unsafe { FSFileName::nameWithData(&NSData::with_bytes(name.as_bytes())) }
}

/// The identifier whose bytes are `bytes`.
///
/// `NSUUID::from_bytes` sends a message whose encoding differs from the method's in some versions of macOS, which a debug build refuses.
pub(crate) fn uuid(bytes: [u8; 16]) -> Retained<NSUUID> {
    let mut text = format!("{:032x}", u128::from_be_bytes(bytes));
    for at in [20, 16, 12, 8] {
        text.insert(at, '-');
    }
    NSUUID::initWithUUIDString(NSUUID::alloc(), &NSString::from_str(&text))
        .unwrap_or_else(|| unreachable!("the text has the form of an identifier"))
}

/// `struct timespec`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TimeSpec {
    seconds: i64,
    nanoseconds: i64,
}

// SAFETY: The fields are those of the C structure, whose `long` has the encoding of `i64` on every Mac.
unsafe impl Encode for TimeSpec {
    const ENCODING: Encoding = Encoding::Struct("timespec", &[i64::ENCODING, i64::ENCODING]);
}

impl From<Timestamp> for TimeSpec {
    fn from(time: Timestamp) -> Self {
        Self {
            seconds: time.seconds,
            nanoseconds: time.nanoseconds.into(),
        }
    }
}

impl From<TimeSpec> for NewTime {
    fn from(time: TimeSpec) -> Self {
        Self::At(Timestamp {
            seconds: time.seconds,
            nanoseconds: u32::try_from(time.nanoseconds).unwrap_or_default(),
        })
    }
}

const fn item_type(mode: u32) -> FSItemType {
    match mode & 0o170_000 {
        0o040_000 => FSItemType::Directory,
        0o100_000 => FSItemType::File,
        0o120_000 => FSItemType::Symlink,
        0o010_000 => FSItemType::FIFO,
        0o020_000 => FSItemType::CharDevice,
        0o060_000 => FSItemType::BlockDevice,
        0o140_000 => FSItemType::Socket,
        _ => FSItemType::Unknown,
    }
}

fn attributes(attr: &NodeAttr, parent: FSItemID) -> Retained<FSItemAttributes> {
    // SAFETY: Each property takes any value of its type, and those of the times take a `struct timespec`.
    unsafe {
        let to = FSItemAttributes::new();
        to.setType(item_type(attr.mode));
        to.setMode(attr.mode & 0o7777);
        to.setLinkCount(attr.nlink);
        to.setUid(attr.uid);
        to.setGid(attr.gid);
        to.setFlags(0);
        to.setSize(attr.size);
        to.setAllocSize(attr.blocks * 512);
        to.setFileID(item_id(attr.ino));
        to.setParentID(parent);
        let _: () = msg_send![&to, setAccessTime: TimeSpec::from(attr.accessed)];
        let _: () = msg_send![&to, setModifyTime: TimeSpec::from(attr.modified)];
        let _: () = msg_send![&to, setChangeTime: TimeSpec::from(attr.changed)];
        // The tree does not record when a file was made. No file is younger than its last change.
        let _: () = msg_send![&to, setBirthTime: TimeSpec::from(attr.modified)];
        to
    }
}

/// The files that an item keeps open, by the number that the tree gave each.
#[derive(Debug, Default)]
struct Handles {
    reader: Option<u64>,
    writer: Option<u64>,
}

/// State of an [`Item`].
#[derive(Debug)]
pub struct ItemState {
    ino: u64,
    handles: Mutex<Handles>,
    /// What the pass over the directory that is under way returns.
    listing: Mutex<Arc<Vec<NodeEntry>>>,
}

define_class!(
    /// A file, directory or symbolic link of a [`Volume`].
    // SAFETY: `FSItem` may be subclassed, and this subclass overrides nothing and has no `Drop`.
    #[unsafe(super(FSItem, NSObject))]
    #[name = "CascadeItem"]
    #[ivars = ItemState]
    #[derive(Debug)]
    pub struct Item;

    // SAFETY: The superclass implements it.
    unsafe impl NSObjectProtocol for Item {}
);

impl Item {
    fn new(ino: u64) -> Retained<Self> {
        let this = Self::alloc().set_ivars(ItemState {
            ino,
            handles: Mutex::default(),
            listing: Mutex::default(),
        });
        // SAFETY: `init` is the designated initialiser of `FSItem`.
        unsafe { msg_send![super(this), init] }
    }

    fn handles(&self) -> MutexGuard<'_, Handles> {
        locked(&self.ivars().handles)
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn own(item: &FSItem) -> FsResult<&Item> {
    let item: &AnyObject = item;
    item.downcast_ref().ok_or(FsError(libc::EINVAL))
}

/// State of a [`Volume`].
#[derive(Debug)]
pub struct VolumeState {
    tree: Arc<HostTree>,
    server: Server,
    kind: VolumeKind,
    content: PathBuf,
    /// Held while the volume is active, so that no two volumes write one tree and none writes a tree that another shows as a snapshot.
    claim: Mutex<Option<HeldLock>>,
    /// Every item that the kernel knows. It gets the same object for a file each time.
    items: Mutex<BTreeMap<u64, Retained<Item>>>,
    /// Nodes that changed since the last synchronisation.
    changed: Mutex<BTreeSet<u64>>,
}

impl VolumeState {
    fn open(content: PathBuf, kind: VolumeKind) -> std::io::Result<Self> {
        let options = HostTreeOptions {
            // Only the kernel side of FUSE asks for it.
            time_to_live: Duration::ZERO,
            // The store follows a link when it takes the tree in.
            symlinks: false,
        };
        let tree = Arc::new(HostTree::open(&content, options)?);
        Ok(Self {
            server: Server::new(tree.clone(), kind == VolumeKind::Snapshot),
            tree,
            kind,
            content,
            claim: Mutex::default(),
            items: Mutex::default(),
            changed: Mutex::default(),
        })
    }

    fn claim(&self) -> FsResult<()> {
        let mut claim = locked(&self.claim);
        if claim.is_none() {
            let dir = File::open(&self.content)?;
            let claimed = match self.kind {
                VolumeKind::Snapshot => HeldLock::shared(dir),
                VolumeKind::SingleWriter => HeldLock::exclusive(dir),
            };
            *claim = Some(claimed.map_err(|_| FsError(libc::EBUSY))?);
        }
        Ok(())
    }

    fn changed(&self, nodes: impl IntoIterator<Item = u64>) {
        locked(&self.changed).extend(nodes);
    }

    fn attr(&self, item: &Item) -> FsResult<NodeAttr> {
        match self.server.serve(item.ivars().ino, Op::GetAttr)? {
            Reply::Attr(attr) => Ok(attr),
            _ => Err(FsError(libc::EIO)),
        }
    }

    fn attributes(&self, attr: &NodeAttr) -> Retained<FSItemAttributes> {
        attributes(attr, self.parent_of(attr.ino))
    }

    fn parent_of(&self, ino: u64) -> FSItemID {
        self.tree
            .parent(ino)
            .map_or(FSItemID::ParentOfRoot, item_id)
    }

    /// The object of the node, made if the kernel has none. The caller holds the lock on the items until the kernel has the object, so no reclaim comes between.
    fn item(items: &mut BTreeMap<u64, Retained<Item>>, ino: u64) -> Retained<Item> {
        items.entry(ino).or_insert_with(|| Item::new(ino)).clone()
    }

    fn open_node(&self, ino: u64, flags: i32) -> FsResult<u64> {
        match self.server.serve(ino, Op::Open { flags })? {
            Reply::Opened(handle) => Ok(handle),
            _ => Err(FsError(libc::EIO)),
        }
    }

    fn release(&self, ino: u64, handle: u64) {
        // Releasing a handle cannot fail.
        let _ = self.server.serve(ino, Op::Release { handle });
    }

    fn reader(&self, item: &Item) -> FsResult<u64> {
        let mut handles = item.handles();
        if let Some(handle) = handles.reader {
            return Ok(handle);
        }
        let handle = self.open_node(item.ivars().ino, libc::O_RDONLY)?;
        Ok(*handles.reader.insert(handle))
    }

    fn writer(&self, item: &Item) -> FsResult<u64> {
        let mut handles = item.handles();
        if let Some(handle) = handles.writer {
            return Ok(handle);
        }
        if self.server.read_only {
            return Err(FsError(libc::EROFS));
        }
        let handle = self.open_node(item.ivars().ino, libc::O_WRONLY)?;
        Ok(*handles.writer.insert(handle))
    }

    fn open_item(&self, item: &Item, modes: FSVolumeOpenModes) -> FsResult<()> {
        if modes.contains(FSVolumeOpenModes::Read) {
            self.reader(item)?;
        }
        if modes.contains(FSVolumeOpenModes::Write) {
            self.writer(item)?;
        }
        Ok(())
    }

    fn close_item(&self, item: &Item, keeping: FSVolumeOpenModes) {
        let mut handles = item.handles();
        let close = |handle: &mut Option<u64>, mode| {
            if !keeping.contains(mode)
                && let Some(handle) = handle.take()
            {
                self.release(item.ivars().ino, handle);
            }
        };
        close(&mut handles.reader, FSVolumeOpenModes::Read);
        close(&mut handles.writer, FSVolumeOpenModes::Write);
    }

    fn reclaim(&self, item: &Item) {
        let mut items = locked(&self.items);
        // From macOS 27.0 on, FSKit knows whether the kernel was given the item again since it asked for this. The lock keeps the answer true until the item is gone.
        let unused = if item.respondsToSelector(sel!(tryReclaimWithBlock:)) {
            let nothing = StackBlock::new(|| ());
            // SAFETY: The method takes a block without parameters, which it runs before it returns.
            unsafe { msg_send![item, tryReclaimWithBlock: &*nothing] }
        } else {
            true
        };
        if unused {
            items.remove(&item.ivars().ino);
            self.close_item(item, FSVolumeOpenModes::empty());
            self.tree.forget(item.ivars().ino, u64::MAX);
        }
    }

    fn set_attributes(
        &self,
        asked: &FSItemSetAttributesRequest,
        item: &Item,
    ) -> FsResult<NodeAttr> {
        // SAFETY: Each property is read only when the request says that it is valid.
        let (change, consumed) = unsafe { changes(asked) };
        let kind = self.attr(item)?.mode & 0o170_000;
        let change = SetAttr {
            // As FSKit asks, the size of anything else is left alone without an error.
            size: change.size.filter(|_| kind == 0o100_000),
            handle: item.handles().writer,
            ..change
        };
        let ino = item.ivars().ino;
        let Reply::Attr(attr) = self.server.serve(ino, Op::SetAttr(change))? else {
            return Err(FsError(libc::EIO));
        };
        self.changed([ino]);
        // SAFETY: The property takes any set of attributes.
        unsafe { asked.setConsumedAttributes(consumed) };
        Ok(attr)
    }

    fn create(
        &self,
        items: &mut BTreeMap<u64, Retained<Item>>,
        name: &OsStr,
        kind: FSItemType,
        directory: &Item,
        asked: &FSItemSetAttributesRequest,
    ) -> FsResult<Retained<Item>> {
        let parent = directory.ivars().ino;
        // SAFETY: As in [`Self::set_attributes`].
        let (change, _) = unsafe { changes(asked) };
        let item = match kind {
            FSItemType::File => {
                let op = Op::Create {
                    name,
                    mode: change.mode.unwrap_or(0o644),
                    flags: libc::O_RDWR | libc::O_CREAT | libc::O_EXCL,
                    owner: None,
                };
                let Reply::Created(attr, handle) = self.server.serve(parent, op)? else {
                    return Err(FsError(libc::EIO));
                };
                let item = Self::item(items, attr.ino);
                // The mode may forbid what the process that creates a file may still do through its own descriptor.
                item.handles().writer = Some(handle);
                item
            }
            FSItemType::Directory => {
                let op = Op::MkDir {
                    name,
                    mode: change.mode.unwrap_or(0o755),
                    owner: None,
                };
                let Reply::Entry(attr) = self.server.serve(parent, op)? else {
                    return Err(FsError(libc::EIO));
                };
                Self::item(items, attr.ino)
            }
            _ => return Err(FsError(libc::ENOTSUP)),
        };
        // The owner is the process that serves the volume, which may give a file to nobody else.
        // SAFETY: The property takes any set of attributes.
        unsafe { asked.setConsumedAttributes(FSItemAttribute::Mode) };
        self.changed([parent, item.ivars().ino]);
        Ok(item)
    }

    /// Have the disk store everything that changed.
    fn synchronise(&self) -> FsResult<()> {
        let changed = std::mem::take(&mut *locked(&self.changed));
        let stored = changed.iter().try_for_each(|&ino| self.store(ino));
        if stored.is_err() {
            self.changed(changed);
        }
        stored
    }

    fn store(&self, ino: u64) -> FsResult<()> {
        let handle = match self.open_node(ino, libc::O_RDONLY) {
            Ok(handle) => handle,
            // The name is gone, and what changed with it.
            Err(FsError(libc::ENOENT | libc::ESTALE)) => return Ok(()),
            Err(error) => return Err(error),
        };
        let op = Op::Fsync {
            handle,
            data_only: false,
        };
        let synced = self.server.serve(ino, op);
        self.release(ino, handle);
        synced.map(|_| ())
    }

    fn enumerate(
        &self,
        directory: &Item,
        cookie: FSDirectoryCookie,
        with_attributes: bool,
        packer: &FSDirectoryEntryPacker,
    ) -> FsResult<()> {
        let ino = directory.ivars().ino;
        let children = {
            let mut listing = locked(&directory.ivars().listing);
            if cookie == 0 {
                let handle = 0;
                let Reply::Children(children) =
                    self.server.serve(ino, Op::ReadDir { handle, from: 0 })?
                else {
                    return Err(FsError(libc::EIO));
                };
                *listing = children;
            }
            Arc::clone(&listing)
        };
        let pack = |name: &OsStr, kind, id, next, attributes: Option<&FSItemAttributes>| {
            // SAFETY: The packer is that of the request which this answers.
            unsafe {
                packer.packEntryWithName_itemType_itemID_nextCookie_attributes(
                    &file_name(name),
                    kind,
                    id,
                    next,
                    attributes,
                )
            }
        };
        if !with_attributes {
            let dots = [(".", item_id(ino)), ("..", self.parent_of(ino))];
            for (position, (name, id)) in (0..).zip(dots) {
                if position >= cookie
                    && !pack(name.as_ref(), FSItemType::Directory, id, position + 1, None)
                {
                    return Ok(());
                }
            }
        }
        let start = usize::try_from(cookie.saturating_sub(FIRST_CHILD)).unwrap_or(usize::MAX);
        for (position, child) in (0..).zip(children.iter()).skip(start) {
            let attributes = if with_attributes {
                match self.server.serve(child.ino, Op::GetAttr) {
                    Ok(Reply::Attr(attr)) => Some(self.attributes(&attr)),
                    // It was removed after the pass began.
                    _ => continue,
                }
            } else {
                None
            };
            if !pack(
                &child.name,
                item_type(child.mode),
                item_id(child.ino),
                FIRST_CHILD + position + 1,
                attributes.as_deref(),
            ) {
                return Ok(());
            }
        }
        Ok(())
    }
}

/// The changes that a request asks for and a tree can make, and which attributes those are.
///
/// # Safety
/// `asked` is a request that `FSKit` made.
unsafe fn changes(asked: &FSItemSetAttributesRequest) -> (SetAttr, FSItemAttribute) {
    let mut consumed = FSItemAttribute::empty();
    // SAFETY: Every property is read only when it is valid, and those of the times are a `struct timespec`.
    unsafe {
        let mut wants = |attribute| {
            let wanted = asked.isValid(attribute);
            if wanted {
                consumed |= attribute;
            }
            wanted
        };
        let time = |time: TimeSpec| Some(NewTime::from(time));
        let change = SetAttr {
            mode: wants(FSItemAttribute::Mode).then(|| asked.mode() & 0o7777),
            uid: wants(FSItemAttribute::UID).then(|| asked.uid()),
            gid: wants(FSItemAttribute::GID).then(|| asked.gid()),
            size: wants(FSItemAttribute::Size).then(|| asked.size()),
            accessed: if wants(FSItemAttribute::AccessTime) {
                time(msg_send![asked, accessTime])
            } else {
                None
            },
            modified: if wants(FSItemAttribute::ModifyTime) {
                time(msg_send![asked, modifyTime])
            } else {
                None
            },
            handle: None,
        };
        (change, consumed)
    }
}

define_class!(
    /// The methods of a volume. The classes below it declare the protocols that these belong to.
    ///
    /// Which protocol declares a method differs between versions of macOS, and a method that is found in a superclass satisfies all of them.
    // SAFETY: `FSVolume` may be subclassed, and this class overrides its designated initialiser only to call it.
    #[unsafe(super(FSVolume, NSObject))]
    #[name = "CascadeVolume"]
    #[ivars = OnceLock<VolumeState>]
    #[derive(Debug)]
    pub struct Volume;

    // SAFETY: The superclass implements it.
    unsafe impl NSObjectProtocol for Volume {}

    // SAFETY: The signatures are those that `FSVolume.h` gives for the selectors.
    impl Volume {
        #[unsafe(method_id(initWithVolumeID:volumeName:))]
        fn init_with(
            this: Allocated<Self>,
            id: &FSVolumeIdentifier,
            name: &FSFileName,
        ) -> Retained<Self> {
            let this = this.set_ivars(OnceLock::new());
            // SAFETY: This is the designated initialiser of `FSVolume`.
            unsafe { msg_send![super(this), initWithVolumeID: id, volumeName: name] }
        }

        #[unsafe(method(maximumLinkCount))]
        fn maximum_link_count(&self) -> isize {
            1
        }

        #[unsafe(method(maximumNameLength))]
        fn maximum_name_length(&self) -> isize {
            255
        }

        #[unsafe(method(restrictsOwnershipChanges))]
        fn restricts_ownership_changes(&self) -> bool {
            true
        }

        #[unsafe(method(truncatesLongNames))]
        fn truncates_long_names(&self) -> bool {
            false
        }

        #[unsafe(method_id(supportedVolumeCapabilities))]
        fn capabilities(&self) -> Retained<FSVolumeSupportedCapabilities> {
            // SAFETY: Each property takes any value of its type.
            unsafe {
                let can = FSVolumeSupportedCapabilities::new();
                can.setSupportsSymbolicLinks(true);
                can.setSupportsSparseFiles(true);
                can.setSupports2TBFiles(true);
                can.setSupports64BitObjectIDs(true);
                can.setDoesNotSupportImmutableFiles(true);
                can.setCaseFormat(FSVolumeCaseFormat::Sensitive);
                can
            }
        }

        #[unsafe(method_id(volumeStatistics))]
        fn statistics(&self) -> Retained<FSStatFSResult> {
            // SAFETY: Each property takes any value of its type.
            unsafe {
                let result = FSStatFSResult::initWithFileSystemTypeName(
                    FSStatFSResult::alloc(),
                    &NSString::from_str(SHORT_NAME),
                );
                let usage = self
                    .state()
                    .and_then(|state| state.server.serve(ROOT, Op::Usage));
                // The method cannot report an error, and a result without counts says that they are unknown.
                if let Ok(Reply::Usage(usage)) = usage {
                    let block = isize::try_from(usage.block_size).unwrap_or(4096);
                    result.setBlockSize(block);
                    result.setIoSize(1 << 20);
                    result.setTotalBlocks(usage.blocks);
                    result.setFreeBlocks(usage.blocks_free);
                    result.setAvailableBlocks(usage.blocks_available);
                    result.setUsedBlocks(usage.blocks.saturating_sub(usage.blocks_free));
                    result.setTotalFiles(usage.files);
                    result.setFreeFiles(usage.files_free);
                }
                result
            }
        }

        #[unsafe(method(activateWithOptions:replyHandler:))]
        fn activate(
            &self,
            _options: &FSTaskOptions,
            reply: &DynBlock<dyn Fn(*mut FSItem, *mut NSError)>,
        ) {
            let root = self.state().and_then(|state| {
                state.claim()?;
                Ok(VolumeState::item(&mut locked(&state.items), ROOT))
            });
            answer_with(reply, root.map(Retained::into_super));
        }

        #[unsafe(method(deactivateWithOptions:replyHandler:))]
        fn deactivate(
            &self,
            _options: FSDeactivateOptions,
            reply: &DynBlock<dyn Fn(*mut NSError)>,
        ) {
            let ended = self.state().map(|state| {
                locked(&state.items).clear();
                *locked(&state.claim) = None;
            });
            answer(reply, ended);
        }

        #[unsafe(method(mountWithOptions:replyHandler:))]
        fn mount(&self, _options: &FSTaskOptions, reply: &DynBlock<dyn Fn(*mut NSError)>) {
            answer(reply, self.state().map(|_| ()));
        }

        #[unsafe(method(unmountWithReplyHandler:))]
        fn unmount(&self, reply: &DynBlock<dyn Fn()>) {
            if let Err(FsError(error)) = self.state().and_then(VolumeState::synchronise) {
                tracing::error!(error, "cannot store the changes of a volume that is unmounted");
            }
            reply.call(());
        }

        #[unsafe(method(synchronizeWithFlags:replyHandler:))]
        fn synchronise(&self, flags: FSSyncFlags, reply: &DynBlock<dyn Fn(*mut NSError)>) {
            // A caller that does not wait has no use for an answer that took the disk.
            let result = if flags == FSSyncFlags::NoWait {
                self.state().map(|_| ())
            } else {
                self.state().and_then(VolumeState::synchronise)
            };
            answer(reply, result);
        }

        #[unsafe(method(getAttributes:ofItem:replyHandler:))]
        fn attributes_of(
            &self,
            _asked: &FSItemGetAttributesRequest,
            item: &FSItem,
            reply: &DynBlock<dyn Fn(*mut FSItemAttributes, *mut NSError)>,
        ) {
            answer_with(
                reply,
                self.on(item, |state, item| {
                    Ok(state.attributes(&state.attr(item)?))
                }),
            );
        }

        #[unsafe(method(setAttributes:onItem:replyHandler:))]
        fn set_attributes(
            &self,
            asked: &FSItemSetAttributesRequest,
            item: &FSItem,
            reply: &DynBlock<dyn Fn(*mut FSItemAttributes, *mut NSError)>,
        ) {
            answer_with(
                reply,
                self.on(item, |state, item| {
                    Ok(state.attributes(&state.set_attributes(asked, item)?))
                }),
            );
        }

        #[unsafe(method(lookupItemNamed:inDirectory:replyHandler:))]
        fn look_up(
            &self,
            name: &FSFileName,
            directory: &FSItem,
            reply: &DynBlock<dyn Fn(*mut FSItem, *mut FSFileName, *mut NSError)>,
        ) {
            let state = match self.state() {
                Ok(state) => state,
                Err(error) => return answer_item(reply, Err(error)),
            };
            let mut items = locked(&state.items);
            let found = own(directory).and_then(|directory| {
                let name = bytes_of(name);
                match state
                    .server
                    .serve(directory.ivars().ino, Op::Lookup { name: &name })?
                {
                    Reply::Entry(attr) => {
                        Ok((VolumeState::item(&mut items, attr.ino), file_name(&name)))
                    }
                    _ => Err(FsError(libc::EIO)),
                }
            });
            answer_item(reply, found);
        }

        #[unsafe(method(reclaimItem:replyHandler:))]
        fn reclaim(&self, item: &FSItem, reply: &DynBlock<dyn Fn(*mut NSError)>) {
            answer(
                reply,
                self.on(item, |state, item| {
                    state.reclaim(item);
                    Ok(())
                }),
            );
        }

        #[unsafe(method(readSymbolicLink:replyHandler:))]
        fn read_link(
            &self,
            item: &FSItem,
            reply: &DynBlock<dyn Fn(*mut FSFileName, *mut NSError)>,
        ) {
            answer_with(
                reply,
                self.on(item, |state, item| {
                    match state.server.serve(item.ivars().ino, Op::ReadLink)? {
                        Reply::Data(target) => Ok(file_name(OsStr::from_bytes(&target))),
                        _ => Err(FsError(libc::EIO)),
                    }
                }),
            );
        }

        #[unsafe(method(createItemNamed:type:inDirectory:attributes:replyHandler:))]
        fn create(
            &self,
            name: &FSFileName,
            kind: FSItemType,
            directory: &FSItem,
            asked: &FSItemSetAttributesRequest,
            reply: &DynBlock<dyn Fn(*mut FSItem, *mut FSFileName, *mut NSError)>,
        ) {
            let state = match self.state() {
                Ok(state) => state,
                Err(error) => return answer_item(reply, Err(error)),
            };
            let mut items = locked(&state.items);
            let made = own(directory).and_then(|directory| {
                let name = bytes_of(name);
                let item = state.create(&mut items, &name, kind, directory, asked)?;
                Ok((item, file_name(&name)))
            });
            answer_item(reply, made);
        }

        #[unsafe(method(createSymbolicLinkNamed:inDirectory:attributes:linkContents:replyHandler:))]
        fn create_link(
            &self,
            name: &FSFileName,
            directory: &FSItem,
            _asked: &FSItemSetAttributesRequest,
            target: &FSFileName,
            reply: &DynBlock<dyn Fn(*mut FSItem, *mut FSFileName, *mut NSError)>,
        ) {
            let refused = self.on(directory, |state, directory| {
                let (name, target) = (bytes_of(name), bytes_of(target));
                let op = Op::Symlink {
                    name: &name,
                    target: &target,
                    owner: None,
                };
                state.server.serve(directory.ivars().ino, op)
            });
            // The tree is opened without the right to create one.
            answer_item(reply, Err(refused.err().unwrap_or(FsError(libc::EIO))));
        }

        #[unsafe(method(createLinkToItem:named:inDirectory:replyHandler:))]
        fn create_hard_link(
            &self,
            _item: &FSItem,
            _name: &FSFileName,
            _directory: &FSItem,
            reply: &DynBlock<dyn Fn(*mut FSFileName, *mut NSError)>,
        ) {
            answer_with(reply, Err(FsError(libc::ENOTSUP)));
        }

        #[unsafe(method(removeItem:named:fromDirectory:replyHandler:))]
        fn remove(
            &self,
            item: &FSItem,
            name: &FSFileName,
            directory: &FSItem,
            reply: &DynBlock<dyn Fn(*mut NSError)>,
        ) {
            answer(
                reply,
                self.on(item, |state, item| {
                    let (name, parent) = (bytes_of(name), own(directory)?.ivars().ino);
                    let op = if state.attr(item)?.mode & 0o170_000 == 0o040_000 {
                        Op::RmDir { name: &name }
                    } else {
                        Op::Unlink { name: &name }
                    };
                    state.server.serve(parent, op)?;
                    state.changed([parent]);
                    Ok(())
                }),
            );
        }

        #[unsafe(method(renameItem:inDirectory:named:toNewName:inDirectory:overItem:replyHandler:))]
        fn rename(
            &self,
            _item: &FSItem,
            from: &FSItem,
            name: &FSFileName,
            new_name: &FSFileName,
            to: &FSItem,
            _over: Option<&FSItem>,
            reply: &DynBlock<dyn Fn(*mut FSFileName, *mut NSError)>,
        ) {
            answer_with(
                reply,
                self.on(from, |state, from| {
                    let (from, to) = (from.ivars().ino, own(to)?.ivars().ino);
                    let (name, new_name) = (bytes_of(name), bytes_of(new_name));
                    let op = Op::Rename {
                        name: &name,
                        new_parent: to,
                        new_name: &new_name,
                        flags: 0,
                    };
                    state.server.serve(from, op)?;
                    state.changed([from, to]);
                    Ok(file_name(&new_name))
                }),
            );
        }

        #[unsafe(method(enumerateDirectory:startingAtCookie:verifier:providingAttributes:usingPacker:replyHandler:))]
        fn enumerate(
            &self,
            directory: &FSItem,
            cookie: FSDirectoryCookie,
            _verifier: FSDirectoryVerifier,
            asked: Option<&FSItemGetAttributesRequest>,
            packer: &FSDirectoryEntryPacker,
            reply: &DynBlock<dyn Fn(FSDirectoryVerifier, *mut NSError)>,
        ) {
            let packed = self.on(directory, |state, directory| {
                state.enumerate(directory, cookie, asked.is_some(), packer)
            });
            let error = packed.err().map(error_object);
            reply.call((VERIFIER, pointer(error.as_ref())));
        }

        #[unsafe(method(openItem:withModes:replyHandler:))]
        fn open(
            &self,
            item: &FSItem,
            modes: FSVolumeOpenModes,
            reply: &DynBlock<dyn Fn(*mut NSError)>,
        ) {
            answer(
                reply,
                self.on(item, |state, item| state.open_item(item, modes)),
            );
        }

        #[unsafe(method(closeItem:keepingModes:replyHandler:))]
        fn close(
            &self,
            item: &FSItem,
            keeping: FSVolumeOpenModes,
            reply: &DynBlock<dyn Fn(*mut NSError)>,
        ) {
            answer(
                reply,
                self.on(item, |state, item| {
                    state.close_item(item, keeping);
                    Ok(())
                }),
            );
        }

        #[unsafe(method(readFromFile:offset:length:intoBuffer:replyHandler:))]
        fn read(
            &self,
            item: &FSItem,
            offset: i64,
            length: usize,
            buffer: &FSMutableFileDataBuffer,
            reply: &DynBlock<dyn Fn(usize, *mut NSError)>,
        ) {
            let read = self.on(item, |state, item| {
                // SAFETY: The property has no precondition.
                let room = unsafe { buffer.length() };
                let op = Op::Read {
                    handle: state.reader(item)?,
                    offset: u64::try_from(offset).map_err(|_| FsError(libc::EINVAL))?,
                    size: u32::try_from(length.min(room)).map_err(|_| FsError(libc::EINVAL))?,
                };
                let Reply::Data(data) = state.server.serve(item.ivars().ino, op)? else {
                    return Err(FsError(libc::EIO));
                };
                let count = data.len().min(room);
                // SAFETY: The buffer has room for `count` bytes, and is this request's alone until the reply.
                unsafe {
                    let to = buffer.mutableBytes().cast::<u8>().as_ptr();
                    std::ptr::copy_nonoverlapping(data.as_ptr(), to, count);
                }
                Ok(count)
            });
            answer_count(reply, read);
        }

        #[unsafe(method(writeContents:toFile:atOffset:replyHandler:))]
        fn write(
            &self,
            contents: &NSData,
            item: &FSItem,
            offset: i64,
            reply: &DynBlock<dyn Fn(usize, *mut NSError)>,
        ) {
            let written = self.on(item, |state, item| {
                let data = contents.to_vec();
                let ino = item.ivars().ino;
                let op = Op::Write {
                    handle: state.writer(item)?,
                    offset: u64::try_from(offset).map_err(|_| FsError(libc::EINVAL))?,
                    data: &data,
                    from_cache: false,
                };
                state.changed([ino]);
                match state.server.serve(ino, op)? {
                    Reply::Written(count) => {
                        usize::try_from(count).map_err(|_| FsError(libc::EIO))
                    }
                    _ => Err(FsError(libc::EIO)),
                }
            });
            answer_count(reply, written);
        }
    }
);

impl Volume {
    fn state(&self) -> FsResult<&VolumeState> {
        self.ivars().get().ok_or(FsError(libc::EIO))
    }

    /// Do `work` on an item of this volume.
    fn on<T>(
        &self,
        item: &FSItem,
        work: impl FnOnce(&VolumeState, &Item) -> FsResult<T>,
    ) -> FsResult<T> {
        work(self.state()?, own(item)?)
    }
}

define_class!(
    /// A volume whose pages the kernel caches as it sees fit, as every version from macOS 26.0 on does.
    // SAFETY: `Volume` may be subclassed, and this class overrides nothing.
    #[unsafe(super(Volume, FSVolume, NSObject))]
    #[name = "CascadeUncontrolledVolume"]
    #[derive(Debug)]
    pub struct UncontrolledVolume;

    // SAFETY: The superclass implements it.
    unsafe impl NSObjectProtocol for UncontrolledVolume {}
    // SAFETY: The superclass has every required method.
    unsafe impl FSVolumePathConfOperations for UncontrolledVolume {}
    // SAFETY: As above.
    unsafe impl FSVolumeOperations for UncontrolledVolume {}
    // SAFETY: As above.
    unsafe impl FSVolumeOpenCloseOperations for UncontrolledVolume {}
    // SAFETY: As above.
    unsafe impl FSVolumeReadWriteOperations for UncontrolledVolume {}
);

define_class!(
    /// A volume that decides how the kernel caches each item, from macOS 27.0 on.
    // SAFETY: As for [`UncontrolledVolume`].
    #[unsafe(super(Volume, FSVolume, NSObject))]
    #[name = "CascadeCoherentVolume"]
    #[derive(Debug)]
    pub struct CoherentVolume;

    // SAFETY: The superclass implements it.
    unsafe impl NSObjectProtocol for CoherentVolume {}
    // SAFETY: The superclass has every required method.
    unsafe impl FSVolumePathConfOperations for CoherentVolume {}
    // SAFETY: As above.
    unsafe impl FSVolumeOperations for CoherentVolume {}
    // SAFETY: As above.
    unsafe impl FSVolumeOpenCloseOperations for CoherentVolume {}
    // SAFETY: As above.
    unsafe impl FSVolumeReadWriteOperations for CoherentVolume {}

    // SAFETY: The signatures are those of the protocol.
    unsafe impl FSVolumeDataCacheHandler for CoherentVolume {
        #[unsafe(method(openItem:modes:cacheMode:context:replyHandler:))]
        fn open_cached(
            &self,
            item: &FSItem,
            modes: FSVolumeOpenModes,
            cache_mode: CacheMode,
            _context: &NSObject,
            reply: &DynBlock<dyn Fn(*mut NSObject, *mut NSError)>,
        ) {
            answer_with(
                reply,
                self.on(item, |state, item| {
                    state.open_item(item, modes)?;
                    grant_result(Granted::Open, grant(state.kind, cache_mode))
                        .ok_or(FsError(libc::EIO))
                }),
            );
        }

        #[unsafe(method(closeItem:context:replyHandler:))]
        fn close_cached(&self, item: &FSItem, _context: &NSObject, reply: &DynBlock<dyn Fn()>) {
            // The method cannot report an error, and an item of another volume has nothing to close.
            let _ = self.on(item, |state, item| {
                state.close_item(item, FSVolumeOpenModes::empty());
                Ok(())
            });
            reply.call(());
        }

        #[unsafe(method(upgradeItem:cacheMode:context:replyHandler:))]
        fn upgrade_cached(
            &self,
            item: &FSItem,
            cache_mode: CacheMode,
            _context: &NSObject,
            reply: &DynBlock<dyn Fn(*mut NSObject, *mut NSError)>,
        ) {
            answer_with(
                reply,
                self.on(item, |state, _| {
                    grant_result(Granted::Upgrade, grant(state.kind, cache_mode))
                        .ok_or(FsError(libc::EIO))
                }),
            );
        }
    }
);

/// The volume that serves the directory `content`, as the presentation `session`.
///
/// # Errors
/// Fails when `content` is not a directory that this process may list.
pub fn open_volume(
    content: PathBuf,
    session: [u8; 16],
    kind: VolumeKind,
    coherency: Coherency,
) -> std::io::Result<Retained<Volume>> {
    let state = VolumeState::open(content, kind)?;
    let name = file_name(SHORT_NAME.as_ref());
    // SAFETY: The initialiser is that of `FSVolume`, and both classes inherit it.
    let volume: Retained<Volume> = unsafe {
        let id = FSVolumeIdentifier::initWithUUID(FSVolumeIdentifier::alloc(), &uuid(session));
        match coherency {
            Coherency::UnmountBeforeTransfer => {
                let volume: Retained<UncontrolledVolume> = msg_send![
                    UncontrolledVolume::alloc(),
                    initWithVolumeID: &*id,
                    volumeName: &*name
                ];
                Retained::into_super(volume)
            }
            Coherency::WholeItem => {
                let volume: Retained<CoherentVolume> = msg_send![
                    CoherentVolume::alloc(),
                    initWithVolumeID: &*id,
                    volumeName: &*name
                ];
                Retained::into_super(volume)
            }
        }
    };
    // Nobody else has the volume yet, so its state is still unset.
    let _ = volume.ivars().set(state);
    Ok(volume)
}

#[cfg(test)]
#[path = "volume_tests.rs"]
mod tests;
