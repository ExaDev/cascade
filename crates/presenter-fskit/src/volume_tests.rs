// The type of a message is that of its last expression, which a semicolon would leave unknown.
#![allow(clippy::semicolon_if_nothing_returned)]

use std::cell::{Cell, RefCell};
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::rc::Rc;

use block2::RcBlock;
use objc2::ClassType;
use objc2::runtime::{AnyClass, AnyProtocol, Bool};

use super::*;
use crate::coherency::CacheGrant;
use crate::policy::CACHE_COHERENCY_SINCE;

/// What a reply block was called with.
type Outcome<T> = Result<T, i32>;

fn failure(error: *mut NSError) -> Option<i32> {
    unsafe { error.as_ref() }.map(|error| i32::try_from(error.code()).unwrap())
}

/// Call a method whose reply holds only an error.
fn done(call: impl FnOnce(&DynBlock<dyn Fn(*mut NSError)>)) -> Outcome<()> {
    let outcome = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&outcome);
    let block = RcBlock::new(move |error: *mut NSError| {
        seen.replace(Some(failure(error).map_or(Ok(()), Err)));
    });
    call(&block);
    outcome.take().expect("the method replied")
}

/// Call a method whose reply holds an object.
fn object<T: Message + 'static>(
    call: impl FnOnce(&DynBlock<dyn Fn(*mut T, *mut NSError)>),
) -> Outcome<Retained<T>> {
    let outcome = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&outcome);
    let block = RcBlock::new(move |value: *mut T, error: *mut NSError| {
        let value = unsafe { Retained::retain(value) };
        seen.replace(Some(failure(error).map_or_else(|| Ok(value.unwrap()), Err)));
    });
    call(&block);
    outcome.take().expect("the method replied")
}

fn item(
    call: impl FnOnce(&DynBlock<dyn Fn(*mut FSItem, *mut FSFileName, *mut NSError)>),
) -> Outcome<Retained<FSItem>> {
    let outcome = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&outcome);
    let block = RcBlock::new(
        move |item: *mut FSItem, _: *mut FSFileName, error: *mut NSError| {
            let item = unsafe { Retained::retain(item) };
            seen.replace(Some(failure(error).map_or_else(|| Ok(item.unwrap()), Err)));
        },
    );
    call(&block);
    outcome.take().expect("the method replied")
}

fn count(call: impl FnOnce(&DynBlock<dyn Fn(usize, *mut NSError)>)) -> Outcome<usize> {
    let outcome = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&outcome);
    let block = RcBlock::new(move |count: usize, error: *mut NSError| {
        seen.replace(Some(failure(error).map_or(Ok(count), Err)));
    });
    call(&block);
    outcome.take().expect("the method replied")
}

define_class!(
    /// A buffer for one read.
    #[unsafe(super(FSMutableFileDataBuffer, NSObject))]
    #[ivars = RefCell<Vec<u8>>]
    struct Buffer;

    impl Buffer {
        #[unsafe(method(length))]
        fn length(&self) -> usize {
            self.ivars().borrow().len()
        }

        #[unsafe(method(mutableBytes))]
        fn mutable_bytes(&self) -> *mut std::ffi::c_void {
            self.ivars().borrow_mut().as_mut_ptr().cast()
        }
    }
);

#[derive(Debug, Default)]
struct Packed {
    room: Cell<usize>,
    entries: RefCell<Vec<(String, u64, FSItemType, u64, bool)>>,
}

define_class!(
    /// Takes a limited number of entries.
    #[unsafe(super(FSDirectoryEntryPacker, NSObject))]
    #[ivars = Packed]
    struct Packer;

    impl Packer {
        #[unsafe(method(packEntryWithName:itemType:itemID:nextCookie:attributes:))]
        fn pack(
            &self,
            name: &FSFileName,
            kind: FSItemType,
            id: FSItemID,
            next: FSDirectoryCookie,
            attributes: Option<&FSItemAttributes>,
        ) -> Bool {
            let packed = self.ivars();
            if packed.room.get() == 0 {
                return Bool::NO;
            }
            packed.room.set(packed.room.get() - 1);
            let name = bytes_of(name).into_string().unwrap();
            let entry = (name, id.0, kind, next, attributes.is_some());
            packed.entries.borrow_mut().push(entry);
            Bool::YES
        }
    }
);

struct Mounted {
    dir: tempfile::TempDir,
    volume: Retained<Volume>,
    root: Retained<FSItem>,
}

fn volume_of(dir: &tempfile::TempDir, kind: VolumeKind) -> Retained<Volume> {
    let content = dir.path().to_path_buf();
    open_volume(content, [1; 16], kind, Coherency::UnmountBeforeTransfer).unwrap()
}

fn activate(volume: &Volume) -> Outcome<Retained<FSItem>> {
    object(|reply| unsafe {
        msg_send![volume, activateWithOptions: &*FSTaskOptions::new(), replyHandler: reply]
    })
}

fn deactivate(volume: &Volume) {
    done(|reply| unsafe {
        msg_send![volume, deactivateWithOptions: FSDeactivateOptions::empty(), replyHandler: reply]
    })
    .unwrap();
}

/// A directory with a file, a directory and a link, served as `kind`.
fn mounted(kind: VolumeKind) -> Mounted {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("file"), b"content").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    symlink("file", dir.path().join("link")).unwrap();
    let volume = volume_of(&dir, kind);
    let root = activate(&volume).unwrap();
    Mounted { dir, volume, root }
}

fn name(name: &str) -> Retained<FSFileName> {
    file_name(name.as_ref())
}

fn asked(mode: Option<u32>, size: Option<u64>) -> Retained<FSItemSetAttributesRequest> {
    unsafe {
        let request = FSItemSetAttributesRequest::new();
        if let Some(mode) = mode {
            request.setMode(mode);
        }
        if let Some(size) = size {
            request.setSize(size);
        }
        request
    }
}

impl Mounted {
    fn look_up(&self, at: &str) -> Outcome<Retained<FSItem>> {
        item(|reply| unsafe {
            msg_send![
                &self.volume,
                lookupItemNamed: &*name(at),
                inDirectory: &*self.root,
                replyHandler: reply
            ]
        })
    }

    fn create(&self, at: &str, kind: FSItemType, mode: u32) -> Outcome<Retained<FSItem>> {
        item(|reply| unsafe {
            msg_send![
                &self.volume,
                createItemNamed: &*name(at),
                type: kind,
                inDirectory: &*self.root,
                attributes: &*asked(Some(mode), None),
                replyHandler: reply
            ]
        })
    }

    fn write(&self, item: &FSItem, offset: i64, data: &[u8]) -> Outcome<usize> {
        count(|reply| unsafe {
            msg_send![
                &self.volume,
                writeContents: &*NSData::with_bytes(data),
                toFile: item,
                atOffset: offset,
                replyHandler: reply
            ]
        })
    }

    fn read(&self, item: &FSItem, offset: i64, length: usize) -> Outcome<Vec<u8>> {
        let buffer = Buffer::alloc().set_ivars(RefCell::new(vec![0xAA; length]));
        let buffer: Retained<Buffer> = unsafe { msg_send![super(buffer), init] };
        let read = count(|reply| unsafe {
            msg_send![
                &self.volume,
                readFromFile: item,
                offset: offset,
                length: length,
                intoBuffer: &*buffer,
                replyHandler: reply
            ]
        })?;
        let mut data = buffer.ivars().take();
        assert!(data.split_off(read).iter().all(|byte| *byte == 0xAA));
        Ok(data)
    }

    fn attributes(&self, item: &FSItem) -> Outcome<Retained<FSItemAttributes>> {
        object(|reply| unsafe {
            msg_send![
                &self.volume,
                getAttributes: &*FSItemGetAttributesRequest::new(),
                ofItem: item,
                replyHandler: reply
            ]
        })
    }

    fn set(&self, item: &FSItem, to: &FSItemSetAttributesRequest) -> Outcome<()> {
        object::<FSItemAttributes>(|reply| unsafe {
            msg_send![&self.volume, setAttributes: to, onItem: item, replyHandler: reply]
        })
        .map(|_| ())
    }

    fn remove(&self, item: &FSItem, at: &str) -> Outcome<()> {
        done(|reply| unsafe {
            msg_send![
                &self.volume,
                removeItem: item,
                named: &*name(at),
                fromDirectory: &*self.root,
                replyHandler: reply
            ]
        })
    }

    fn rename(&self, item: &FSItem, from: &str, to: &str) -> Outcome<()> {
        object::<FSFileName>(|reply| unsafe {
            msg_send![
                &self.volume,
                renameItem: item,
                inDirectory: &*self.root,
                named: &*name(from),
                toNewName: &*name(to),
                inDirectory: &*self.root,
                overItem: None::<&FSItem>,
                replyHandler: reply
            ]
        })
        .map(|_| ())
    }

    fn link(&self, at: &str, target: &str) -> Outcome<()> {
        item(|reply| unsafe {
            msg_send![
                &self.volume,
                createSymbolicLinkNamed: &*name(at),
                inDirectory: &*self.root,
                attributes: &*asked(None, None),
                linkContents: &*name(target),
                replyHandler: reply
            ]
        })
        .map(|_| ())
    }

    fn open(&self, item: &FSItem, modes: FSVolumeOpenModes) -> Outcome<()> {
        done(|reply| unsafe {
            msg_send![&self.volume, openItem: item, withModes: modes, replyHandler: reply]
        })
    }

    fn close(&self, item: &FSItem) {
        done(|reply| unsafe {
            msg_send![
                &self.volume,
                closeItem: item,
                keepingModes: FSVolumeOpenModes::empty(),
                replyHandler: reply
            ]
        })
        .unwrap();
    }

    fn synchronise(&self) -> Outcome<()> {
        done(|reply| unsafe {
            msg_send![
                &self.volume,
                synchronizeWithFlags: FSSyncFlags::Wait,
                replyHandler: reply
            ]
        })
    }

    fn open_files(&self) -> bool {
        let state = self.volume.state().unwrap();
        let items = locked(&state.items);
        items
            .values()
            .any(|item| item.handles().reader.is_some() || item.handles().writer.is_some())
    }
}

#[test]
fn an_identifier_keeps_the_order_of_its_bytes() {
    let bytes = std::array::from_fn(|index| u8::try_from(index).unwrap());
    let text = uuid(bytes).UUIDString().to_string();
    assert_eq!(text, "00010203-0405-0607-0809-0A0B0C0D0E0F");
}

fn conforms(class: &AnyClass, protocol: &std::ffi::CStr) -> bool {
    class.conforms_to(AnyProtocol::get(protocol).unwrap())
}

/// `FSKit` asks a volume for the protocols it conforms to, and calls only the methods of those.
#[test]
fn a_volume_conforms_to_what_the_kernel_needs_of_it() {
    // Every volume has to have the methods of these, so a framework may call them without asking. The runtime then does not know the protocol.
    for name in [c"FSVolumeOperations", c"FSVolumePathConfOperations"] {
        if let Some(required) = AnyProtocol::get(name) {
            assert!(
                UncontrolledVolume::class().conforms_to(required),
                "{name:?}"
            );
            assert!(CoherentVolume::class().conforms_to(required), "{name:?}");
        }
    }
    for method in [
        sel!(activateWithOptions:replyHandler:),
        sel!(lookupItemNamed:inDirectory:replyHandler:),
        sel!(maximumLinkCount),
        sel!(maximumNameLength),
        sel!(restrictsOwnershipChanges),
        sel!(truncatesLongNames),
    ] {
        assert!(
            Volume::class().instance_method(method).is_some(),
            "{method}"
        );
    }
    let served = [
        c"FSVolumeOpenCloseOperations",
        c"FSVolumeReadWriteOperations",
    ];
    for protocol in served {
        assert!(
            conforms(UncontrolledVolume::class(), protocol),
            "{protocol:?}"
        );
    }
    if AnyProtocol::get(c"FSVolumeDataCacheHandler").is_none() {
        return;
    }
    assert!(!conforms(
        UncontrolledVolume::class(),
        c"FSVolumeDataCacheHandler"
    ));
    for protocol in served.into_iter().chain([c"FSVolumeDataCacheHandler"]) {
        assert!(conforms(CoherentVolume::class(), protocol), "{protocol:?}");
    }
}

/// The system has the protocol from the version that the policy names on.
#[test]
fn the_policy_names_the_version_that_brought_cache_coherency() {
    let version = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
    let since = CACHE_COHERENCY_SINCE;
    let has_it = AnyProtocol::get(c"FSVolumeDataCacheHandler").is_some();
    assert_eq!(
        has_it,
        version.majorVersion >= isize::try_from(since.major).unwrap()
    );
}

#[test]
fn a_writable_volume_changes_the_files_it_serves() {
    let mounted = mounted(VolumeKind::SingleWriter);
    let host = mounted.dir.path();
    let file = mounted.look_up("file").unwrap();
    assert_eq!(mounted.read(&file, 0, 64), Ok(b"content".to_vec()));
    assert_eq!(mounted.read(&file, 3, 2), Ok(b"te".to_vec()));
    assert_eq!(mounted.read(&file, 64, 8), Ok(Vec::new()));
    assert_eq!(mounted.write(&file, 7, b" and more"), Ok(9));
    assert_eq!(fs::read(host.join("file")).unwrap(), b"content and more");
    assert_eq!(mounted.write(&file, -1, b"x"), Err(libc::EINVAL));

    mounted.set(&file, &asked(Some(0o600), Some(4))).unwrap();
    assert_eq!(fs::read(host.join("file")).unwrap(), b"cont");
    assert_eq!(
        fs::metadata(host.join("file")).unwrap().mode() & 0o7777,
        0o600
    );
    // The size of a directory is ignored without an error.
    let sub = mounted.look_up("sub").unwrap();
    mounted.set(&sub, &asked(None, Some(1))).unwrap();

    mounted.rename(&file, "file", "renamed").unwrap();
    assert_eq!(mounted.look_up("file").unwrap_err(), libc::ENOENT);
    assert_eq!(fs::read(host.join("renamed")).unwrap(), b"cont");

    let made = mounted
        .create("made", FSItemType::Directory, 0o750)
        .unwrap();
    assert_eq!(
        fs::metadata(host.join("made")).unwrap().mode() & 0o7777,
        0o750
    );
    assert_eq!(
        mounted.create("made", FSItemType::File, 0o644).unwrap_err(),
        libc::EEXIST
    );
    mounted.remove(&made, "made").unwrap();
    assert!(!host.join("made").exists());
    mounted.synchronise().unwrap();
}

/// The mode of a new file binds later opens, not the one that made it, as programs that make read-only files rely on.
#[test]
fn a_file_made_read_only_takes_the_writes_of_its_maker() {
    let mounted = mounted(VolumeKind::SingleWriter);
    let file = mounted.create("sealed", FSItemType::File, 0o444).unwrap();
    mounted.open(&file, FSVolumeOpenModes::Write).unwrap();
    assert_eq!(mounted.write(&file, 0, b"once"), Ok(4));
    mounted.close(&file);
    let path = mounted.dir.path().join("sealed");
    assert_eq!(fs::read(&path).unwrap(), b"once");
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o444);
    // Anybody may write a file as root.
    if !rustix::process::geteuid().is_root() {
        assert_eq!(
            mounted.open(&file, FSVolumeOpenModes::Write),
            Err(libc::EACCES)
        );
    }
}

#[test]
fn a_snapshot_refuses_every_change() {
    let mounted = mounted(VolumeKind::Snapshot);
    let file = mounted.look_up("file").unwrap();
    let refused = Err(libc::EROFS);
    assert_eq!(mounted.write(&file, 0, b"x").map(|_| ()), refused);
    assert_eq!(mounted.open(&file, FSVolumeOpenModes::Write), refused);
    assert_eq!(mounted.set(&file, &asked(Some(0o600), None)), refused);
    assert_eq!(mounted.set(&file, &asked(None, Some(0))), refused);
    assert_eq!(mounted.rename(&file, "file", "renamed"), refused);
    assert_eq!(mounted.remove(&file, "file"), refused);
    assert_eq!(mounted.link("new", "file"), refused);
    for kind in [FSItemType::File, FSItemType::Directory] {
        assert_eq!(mounted.create("new", kind, 0o644).map(|_| ()), refused);
    }
    assert_eq!(mounted.read(&file, 0, 64), Ok(b"content".to_vec()));
    let mut names: Vec<_> = fs::read_dir(mounted.dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["file", "link", "sub"]);
}

/// The store follows a link when it takes a tree in, so one that the workload made could bring in any file of the host.
#[test]
fn a_link_is_read_but_never_made() {
    let mounted = mounted(VolumeKind::SingleWriter);
    let link = mounted.look_up("link").unwrap();
    let target = object::<FSFileName>(|reply| unsafe {
        msg_send![&mounted.volume, readSymbolicLink: &*link, replyHandler: reply]
    });
    assert_eq!(bytes_of(&target.unwrap()), "file");
    assert_eq!(mounted.link("escape", "/etc"), Err(libc::EPERM));
    assert!(fs::symlink_metadata(mounted.dir.path().join("escape")).is_err());
}

#[test]
fn attributes_are_those_of_the_file() {
    let mounted = mounted(VolumeKind::Snapshot);
    let path = mounted.dir.path().join("file");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let file = mounted.look_up("file").unwrap();
    let (found, host) = (
        mounted.attributes(&file).unwrap(),
        fs::metadata(&path).unwrap(),
    );
    unsafe {
        assert_eq!(found.r#type(), FSItemType::File);
        assert_eq!(found.mode(), 0o640);
        assert_eq!(found.size(), 7);
        assert_eq!((found.uid(), found.gid()), (host.uid(), host.gid()));
        assert_eq!(found.parentID(), FSItemID::RootDirectory);
        let modified: TimeSpec = msg_send![&found, modifyTime];
        assert_eq!(
            (modified.seconds, modified.nanoseconds),
            (host.mtime(), host.mtime_nsec())
        );
        let root = mounted.attributes(&mounted.root).unwrap();
        assert_eq!(root.r#type(), FSItemType::Directory);
        assert_eq!(root.fileID(), FSItemID::RootDirectory);
        assert_eq!(root.parentID(), FSItemID::ParentOfRoot);
    }
}

/// The kernel numbers an object by its item, so one file must stay one item until it is reclaimed.
#[test]
fn a_file_is_one_item_until_it_is_reclaimed() {
    let mounted = mounted(VolumeKind::SingleWriter);
    let file = mounted.look_up("file").unwrap();
    let is_same = || Retained::as_ptr(&file) == Retained::as_ptr(&mounted.look_up("file").unwrap());
    let reclaim = || {
        // `FSKit` notes how often the kernel says that it was given the item before it passes a request on. Versions without a count leave the race to the kernel.
        if file.respondsToSelector(sel!(setKernelLookupCount:)) {
            let _: () = unsafe { msg_send![&file, setKernelLookupCount: 0_i32] };
        }
        done(|reply| unsafe {
            msg_send![&mounted.volume, reclaimItem: &*file, replyHandler: reply]
        })
        .unwrap();
    };
    assert!(is_same());
    mounted.read(&file, 0, 1).unwrap();
    assert!(mounted.open_files());
    // A lookup that the kernel has not heard of yet keeps the item.
    if file.respondsToSelector(sel!(setLookupCount:)) {
        let _: () = unsafe { msg_send![&file, setLookupCount: 1_u32] };
        reclaim();
        assert!(mounted.open_files() && is_same());
        let _: () = unsafe { msg_send![&file, setLookupCount: 0_u32] };
    }
    reclaim();
    assert!(!mounted.open_files());
    assert!(!is_same());
}

#[test]
fn a_directory_is_listed_once_whatever_fits_in_an_answer() {
    let mounted = mounted(VolumeKind::Snapshot);
    for with_attributes in [false, true] {
        for room in 1..=6 {
            let (mut cookie, mut listed) = (0, Vec::new());
            loop {
                let packer = Packer::alloc().set_ivars(Packed {
                    room: Cell::new(room),
                    ..Packed::default()
                });
                let packer: Retained<Packer> = unsafe { msg_send![super(packer), init] };
                let wanted = with_attributes.then(|| unsafe { FSItemGetAttributesRequest::new() });
                let outcome = Rc::new(RefCell::new(None));
                let seen = Rc::clone(&outcome);
                let block =
                    RcBlock::new(move |verifier: FSDirectoryVerifier, error: *mut NSError| {
                        seen.replace(Some((verifier, failure(error))));
                    });
                let reply: &DynBlock<dyn Fn(FSDirectoryVerifier, *mut NSError)> = &block;
                let _: () = unsafe {
                    msg_send![
                        &mounted.volume,
                        enumerateDirectory: &*mounted.root,
                        startingAtCookie: cookie,
                        verifier: 0_u64,
                        providingAttributes: wanted.as_deref(),
                        usingPacker: &*packer,
                        replyHandler: reply
                    ]
                };
                let (verifier, error) = outcome.take().unwrap();
                assert_eq!(error, None);
                assert_ne!(verifier, 0, "a verifier of zero is the initial one");
                let entries = packer.ivars().entries.take();
                let Some(last) = entries.last() else { break };
                cookie = last.3;
                listed.extend(entries);
            }
            let mut names: Vec<_> = listed.iter().map(|entry| entry.0.as_str()).collect();
            names.sort_unstable();
            let expected: &[&str] = if with_attributes {
                &["file", "link", "sub"]
            } else {
                &[".", "..", "file", "link", "sub"]
            };
            assert_eq!(names, expected, "room for {room}");
            for (name, id, kind, _, attributes) in &listed {
                assert_eq!(*attributes, with_attributes);
                let expected = match name.as_str() {
                    "file" => FSItemType::File,
                    "link" => FSItemType::Symlink,
                    _ => FSItemType::Directory,
                };
                assert_eq!(*kind, expected, "{name}");
                if !name.starts_with('.') {
                    let item = mounted.look_up(name).unwrap();
                    let attributes = mounted.attributes(&item).unwrap();
                    assert_eq!(unsafe { attributes.fileID() }.0, *id, "{name}");
                }
            }
        }
    }
}

/// Another mount of the same tree would make two writers, or change what is shown as a snapshot.
#[test]
fn a_tree_has_one_writer_or_only_readers() {
    use VolumeKind::{SingleWriter, Snapshot};
    let dir = tempfile::tempdir().unwrap();
    for (first, second, both) in [
        (SingleWriter, SingleWriter, false),
        (SingleWriter, Snapshot, false),
        (Snapshot, SingleWriter, false),
        (Snapshot, Snapshot, true),
    ] {
        let (one, other) = (volume_of(&dir, first), volume_of(&dir, second));
        activate(&one).unwrap();
        let outcome = activate(&other).map(|_| ());
        let expected = if both { Ok(()) } else { Err(libc::EBUSY) };
        assert_eq!(outcome, expected, "{first:?} then {second:?}");
        deactivate(&one);
        activate(&other).unwrap();
        deactivate(&other);
    }
}

#[test]
fn a_writable_item_is_cached_only_with_every_write_passed_on() {
    use VolumeKind::{SingleWriter, Snapshot};
    for (kind, asked, granted) in [
        (Snapshot, CacheMode::NONE, CacheGrant::NO_CACHE),
        (Snapshot, CacheMode::READ, CacheGrant::READ_CACHE),
        (Snapshot, CacheMode::READ_WRITE, CacheGrant::READ_CACHE),
        (SingleWriter, CacheMode::NONE, CacheGrant::NO_CACHE),
        (SingleWriter, CacheMode::READ, CacheGrant::READ_CACHE),
        (
            SingleWriter,
            CacheMode::READ_WRITE,
            CacheGrant::WRITE_THROUGH,
        ),
    ] {
        assert_eq!(grant(kind, asked), granted, "{kind:?} {asked:?}");
    }
}

/// Runs where the system has the classes of macOS 27.0.
#[test]
fn a_coherent_volume_grants_a_cache_with_each_open() {
    let Some(opened) = AnyClass::get(c"FSOpenItemResult") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("file"), b"content").unwrap();
    let volume = open_volume(
        dir.path().to_path_buf(),
        [1; 16],
        VolumeKind::Snapshot,
        Coherency::WholeItem,
    )
    .unwrap();
    let root = activate(&volume).unwrap();
    let mounted = Mounted { dir, volume, root };
    let file = mounted.look_up("file").unwrap();
    let context = NSObject::new();
    let open = |modes: FSVolumeOpenModes, cache_mode: CacheMode| {
        object::<NSObject>(|reply| unsafe {
            msg_send![
                &mounted.volume,
                openItem: &*file,
                modes: modes,
                cacheMode: cache_mode,
                context: &*context,
                replyHandler: reply
            ]
        })
    };
    let result = open(FSVolumeOpenModes::Read, CacheMode::READ).unwrap();
    assert_eq!(result.class(), opened);
    assert!(mounted.open_files());
    assert_eq!(
        open(FSVolumeOpenModes::Write, CacheMode::READ_WRITE).unwrap_err(),
        libc::EROFS
    );
    let upgraded = object::<NSObject>(|reply| unsafe {
        msg_send![
            &mounted.volume,
            upgradeItem: &*file,
            cacheMode: CacheMode::READ,
            context: &*context,
            replyHandler: reply
        ]
    });
    assert_eq!(
        Some(upgraded.unwrap().class()),
        AnyClass::get(c"FSUpgradeItemResult")
    );
    let closed = Rc::new(Cell::new(false));
    let seen = Rc::clone(&closed);
    let block = RcBlock::new(move || seen.set(true));
    let reply: &DynBlock<dyn Fn()> = &block;
    let _: () = unsafe {
        msg_send![&mounted.volume, closeItem: &*file, context: &*context, replyHandler: reply]
    };
    assert!(closed.get());
    assert!(!mounted.open_files());
}
