use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

use objc2_foundation::NSURL;
use objc2_fs_kit::{FSBlockDeviceResource, FSPathURLResource};

use super::*;
use crate::policy::VolumeKind;

const TAHOE: MacOsVersion = MacOsVersion {
    major: 26,
    minor: 0,
};
const LOCATION: TreeLocation = TreeLocation {
    kind: VolumeKind::Snapshot,
    session: [7; 16],
};

fn resource(url: &str) -> Retained<FSResource> {
    let url = NSURL::URLWithString(&NSString::from_str(url)).unwrap();
    let url = unsafe { FSGenericURLResource::initWithURL(FSGenericURLResource::alloc(), &url) };
    Retained::into_super(url)
}

fn load(system: &FileSystem, resource: &FSResource) -> Result<String, isize> {
    let loaded = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&loaded);
    let reply = block2::RcBlock::new(move |volume: *mut FSVolume, error: *mut NSError| {
        let result = match (unsafe { volume.as_ref() }, unsafe { error.as_ref() }) {
            (Some(volume), None) => Ok(volume.class().to_string()),
            (None, Some(error)) => Err(error.code()),
            other => panic!("{other:?}"),
        };
        seen.replace(Some(result));
    });
    let reply: &DynBlock<dyn Fn(*mut FSVolume, *mut NSError)> = &reply;
    unsafe {
        system.loadResource_options_replyHandler(resource, &FSTaskOptions::new(), reply);
    }
    loaded.take().unwrap()
}

fn recognised(system: &FileSystem, resource: &FSResource) -> bool {
    let found = Rc::new(RefCell::new(None));
    let seen = Rc::clone(&found);
    let reply = block2::RcBlock::new(move |result: *mut FSProbeResult, error: *mut NSError| {
        assert!(error.is_null());
        let result = unsafe { result.as_ref().unwrap().result() };
        seen.replace(Some(result != objc2_fs_kit::FSMatchResult::NotRecognized));
    });
    let reply: &DynBlock<dyn Fn(*mut FSProbeResult, *mut NSError)> = &reply;
    unsafe { system.probeResource_replyHandler(resource, reply) };
    found.take().unwrap()
}

fn presentations() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(LOCATION.content(dir.path())).unwrap();
    dir
}

/// The class is registered under the name that the bundle gives, and `FSKit` finds the methods it calls by protocol.
#[test]
fn the_principal_class_is_a_unary_file_system() {
    let class = FileSystem::class();
    assert_eq!(
        class.name().to_str().unwrap(),
        crate::bundle::PRINCIPAL_CLASS
    );
    let protocol = objc2::runtime::AnyProtocol::get(c"FSUnaryFileSystemOperations").unwrap();
    assert!(class.conforms_to(protocol));
    assert_eq!(class.superclass(), Some(FSUnaryFileSystem::class()));
}

#[test]
fn only_a_generic_url_of_a_presentation_is_loaded() {
    let dir = presentations();
    let system = FileSystem::new(dir.path().to_path_buf(), TAHOE);
    let good = resource(&LOCATION.to_string());
    assert!(recognised(&system, &good));
    load(&system, &good).unwrap();

    let other = resource("https://example.com/tree");
    assert!(!recognised(&system, &other));
    assert_eq!(load(&system, &other), Err(libc::EINVAL as isize));

    let missing = TreeLocation {
        session: [8; 16],
        ..LOCATION
    };
    let missing = resource(&missing.to_string());
    assert_eq!(load(&system, &missing), Err(libc::ENOENT as isize));

    let path = NSURL::fileURLWithPath(&NSString::from_str(dir.path().to_str().unwrap()));
    let path =
        unsafe { FSPathURLResource::initWithURL_writable(FSPathURLResource::alloc(), &path, true) };
    let path: Retained<FSResource> = Retained::into_super(path);
    assert!(!recognised(&system, &path));
    assert_eq!(load(&system, &path), Err(libc::ENOTSUP as isize));
    // A block device can be made by FSKit only, so its class is all there is to compare.
    assert_ne!(
        FSBlockDeviceResource::class(),
        FSGenericURLResource::class()
    );
}

/// The extension does not rely on the process that mounted the volume to have asked the policy.
#[test]
fn the_version_that_runs_decides_what_is_loaded() {
    let dir = presentations();
    let loaded = |major, minor| {
        let system = FileSystem::new(dir.path().to_path_buf(), MacOsVersion { major, minor });
        load(&system, &resource(&LOCATION.to_string()))
    };
    assert_eq!(loaded(15, 4), Err(libc::ENOTSUP as isize));
    assert_eq!(loaded(26, 7), Ok("CascadeUncontrolledVolume".to_owned()));
    if running_version() >= crate::policy::CACHE_COHERENCY_SINCE {
        assert_eq!(loaded(27, 0), Ok("CascadeCoherentVolume".to_owned()));
    }
}
