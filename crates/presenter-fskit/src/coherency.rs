//! The part of `FSKit` that macOS 27.0 added, which lets a file system decide how the kernel caches each item.
//!
//! Nothing here may be used on an earlier version: the classes and the protocol do not exist there.

use std::ptr;

use block2::DynBlock;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, NSObject, NSObjectProtocol};
use objc2::{Encode, Encoding, RefEncode, extern_protocol, msg_send};
use objc2_foundation::NSError;
use objc2_fs_kit::{FSItem, FSVolumeOpenModes};

use crate::policy::VolumeKind;

/// `FSDataCacheMode`: what the kernel would like to cache.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheMode(pub isize);

impl CacheMode {
    pub const NONE: Self = Self(0);
    pub const READ: Self = Self(1);
    pub const READ_WRITE: Self = Self(2);
}

/// `FSKernelCacheCoherencyType`: how the kernel may cache.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheGrant(pub isize);

impl CacheGrant {
    pub const NO_CACHE: Self = Self(0);
    pub const READ_CACHE: Self = Self(1);
    pub const WRITE_THROUGH: Self = Self(2);
}

// SAFETY: Both are transparent over the `NSInteger` that the Objective-C enumerations have.
unsafe impl Encode for CacheMode {
    const ENCODING: Encoding = isize::ENCODING;
}
// SAFETY: As above.
unsafe impl RefEncode for CacheMode {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}
// SAFETY: As above.
unsafe impl Encode for CacheGrant {
    const ENCODING: Encoding = isize::ENCODING;
}
// SAFETY: As above.
unsafe impl RefEncode for CacheGrant {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

/// How the kernel may cache an item of a volume.
///
/// Every write reaches the file before the writer goes on, so what a crash of the kernel can lose is what the disk itself had not stored, as on any other volume.
#[must_use]
pub const fn grant(kind: VolumeKind, asked: CacheMode) -> CacheGrant {
    match (kind, asked) {
        (_, CacheMode::READ) | (VolumeKind::Snapshot, CacheMode::READ_WRITE) => {
            CacheGrant::READ_CACHE
        }
        (VolumeKind::SingleWriter, CacheMode::READ_WRITE) => CacheGrant::WRITE_THROUGH,
        _ => CacheGrant::NO_CACHE,
    }
}

extern_protocol!(
    // The macro copies the documentation to an item of its own without the section on safety.
    #[allow(clippy::missing_safety_doc)]
    /// Conformed to by a volume that agrees with the kernel on how it caches each item.
    ///
    /// # Safety
    /// The methods have to be called and implemented as `FSVolumeDataCacheHandler.h` says. A context is an `FSContext`, and a result an `FSOpenItemResult` or an `FSUpgradeItemResult`.
    pub unsafe trait FSVolumeDataCacheHandler: NSObjectProtocol {
        #[unsafe(method(openItem:modes:cacheMode:context:replyHandler:))]
        unsafe fn open_item(
            &self,
            item: &FSItem,
            modes: FSVolumeOpenModes,
            cache_mode: CacheMode,
            context: &NSObject,
            reply: &DynBlock<dyn Fn(*mut NSObject, *mut NSError)>,
        );

        #[unsafe(method(closeItem:context:replyHandler:))]
        unsafe fn close_item(&self, item: &FSItem, context: &NSObject, reply: &DynBlock<dyn Fn()>);

        #[unsafe(method(upgradeItem:cacheMode:context:replyHandler:))]
        unsafe fn upgrade_item(
            &self,
            item: &FSItem,
            cache_mode: CacheMode,
            context: &NSObject,
            reply: &DynBlock<dyn Fn(*mut NSObject, *mut NSError)>,
        );
    }
);

/// Which request a grant answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Granted {
    Open,
    Upgrade,
}

/// The object that answers a request with `grant`, or `None` when this version of macOS has no such class or refuses the grant.
pub(crate) fn grant_result(request: Granted, grant: CacheGrant) -> Option<Retained<NSObject>> {
    let class = AnyClass::get(match request {
        Granted::Open => c"FSOpenItemResult",
        Granted::Upgrade => c"FSUpgradeItemResult",
    })?;
    // SAFETY: Both classes are subclasses of `NSObject` with this designated initialiser, which may return nil.
    unsafe {
        let result: Allocated<AnyObject> = msg_send![class, alloc];
        let result: Option<Retained<AnyObject>> =
            msg_send![result, initWithGrantedCoherency: grant];
        result.map(|result| Retained::cast_unchecked(result))
    }
}

/// The pointer of an argument that may be absent, for a reply.
pub(crate) fn pointer<T>(object: Option<&Retained<T>>) -> *mut T
where
    T: objc2::Message,
{
    object.map_or(ptr::null_mut(), |object| {
        Retained::as_ptr(object).cast_mut()
    })
}
