//! The file system that `FSKit` starts, which serves the presentation that a URL names.

use std::path::PathBuf;
use std::ptr::null_mut;

use block2::DynBlock;
use cascade_presenter_fuse::node_fs::{FsError, FsResult};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{AnyThread, ClassType, DefinedClass, define_class, msg_send};
use objc2_foundation::{NSBundle, NSError, NSFileManager, NSProcessInfo, NSString};
use objc2_fs_kit::{
    FSContainerIdentifier, FSContainerStatus, FSFileSystemBase, FSGenericURLResource,
    FSProbeResult, FSResource, FSTaskOptions, FSUnaryFileSystem, FSUnaryFileSystemOperations,
    FSVolume,
};

use crate::bundle::{GROUP_KEY, SHORT_NAME};
use crate::coherency::pointer;
use crate::location::{PRESENTATIONS_DIR, TreeLocation};
use crate::policy::{Coherency, MacOsVersion, coherency_on};
use crate::volume::{answer, error_object, open_volume, uuid};

/// Where a [`FileSystem`] looks for presentations, and what it runs on.
#[derive(Debug)]
pub struct Host {
    /// `None` when the bundle names no application group that this process belongs to.
    presentations: Option<PathBuf>,
    version: MacOsVersion,
}

impl Host {
    /// What the bundle of this process and the system say.
    fn of_this_process() -> Self {
        let container = NSBundle::mainBundle()
            .objectForInfoDictionaryKey(&NSString::from_str(GROUP_KEY))
            .and_then(|group| group.downcast::<NSString>().ok())
            .and_then(|group| {
                NSFileManager::defaultManager()
                    .containerURLForSecurityApplicationGroupIdentifier(&group)
            })
            .and_then(|container| container.path());
        Self {
            presentations: container
                .map(|path| PathBuf::from(path.to_string()).join(PRESENTATIONS_DIR)),
            version: running_version(),
        }
    }

    /// The presentation that a resource names, and how its volume stays coherent.
    fn admit(&self, resource: &FSResource) -> FsResult<(TreeLocation, Coherency)> {
        let resource: &AnyObject = resource;
        // A block device or a path is a resource of another class.
        let resource: &FSGenericURLResource =
            resource.downcast_ref().ok_or(FsError(libc::ENOTSUP))?;
        // SAFETY: The property has no precondition.
        let url = unsafe { resource.url() }.absoluteString();
        let location = url
            .and_then(|url| url.to_string().parse().ok())
            .ok_or(FsError(libc::EINVAL))?;
        let coherency = coherency_on(self.version).map_err(|refusal| {
            tracing::error!(%refusal, "refusing a volume");
            FsError(libc::ENOTSUP)
        })?;
        Ok((location, coherency))
    }

    fn load(&self, resource: &FSResource) -> FsResult<Retained<FSVolume>> {
        let (location, coherency) = self.admit(resource)?;
        let presentations = self.presentations.as_ref().ok_or(FsError(libc::EPERM))?;
        let volume = open_volume(
            location.content(presentations),
            location.session,
            location.kind,
            coherency,
        )?;
        Ok(Retained::into_super(volume))
    }
}

/// The version of macOS that this process runs on. A process that was built for an older one may be told an older one, which only ever refuses more.
fn running_version() -> MacOsVersion {
    let version = NSProcessInfo::processInfo().operatingSystemVersion();
    let part = |part| u32::try_from(part).unwrap_or_default();
    MacOsVersion {
        major: part(version.majorVersion),
        minor: part(version.minorVersion),
    }
}

define_class!(
    /// Serves one presentation, named by an [`FSGenericURLResource`].
    // SAFETY: `FSUnaryFileSystem` is made to be subclassed, and its initialiser is overridden only to call it.
    #[unsafe(super(FSUnaryFileSystem, NSObject))]
    #[name = "CascadeFileSystem"]
    #[ivars = Host]
    #[derive(Debug)]
    pub struct FileSystem;

    // SAFETY: The signature is that of `init`.
    impl FileSystem {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Retained<Self> {
            Self::init_with(this, Host::of_this_process())
        }
    }

    // SAFETY: The superclass implements it.
    unsafe impl NSObjectProtocol for FileSystem {}

    // SAFETY: The signatures are those of the protocol.
    unsafe impl FSUnaryFileSystemOperations for FileSystem {
        #[unsafe(method(probeResource:replyHandler:))]
        fn probe(
            &self,
            resource: &FSResource,
            reply: &DynBlock<dyn Fn(*mut FSProbeResult, *mut NSError)>,
        ) {
            // SAFETY: The constructors take any name and identifier.
            let result = unsafe {
                self.ivars().admit(resource).map_or_else(
                    |_| FSProbeResult::notRecognizedProbeResult(),
                    |(location, _)| {
                        FSProbeResult::usableProbeResultWithName_containerID(
                            &NSString::from_str(SHORT_NAME),
                            &FSContainerIdentifier::initWithUUID(
                                FSContainerIdentifier::alloc(),
                                &uuid(location.session),
                            ),
                        )
                    },
                )
            };
            reply.call((pointer(Some(&result)), null_mut()));
        }

        #[unsafe(method(loadResource:options:replyHandler:))]
        fn load(
            &self,
            resource: &FSResource,
            _options: &FSTaskOptions,
            reply: &DynBlock<dyn Fn(*mut FSVolume, *mut NSError)>,
        ) {
            match self.ivars().load(resource) {
                Ok(volume) => {
                    // SAFETY: The superclass has the property, which takes any status.
                    unsafe { self.setContainerStatus(&FSContainerStatus::ready()) };
                    reply.call((pointer(Some(&volume)), null_mut()));
                }
                Err(error) => {
                    reply.call((null_mut(), pointer(Some(&error_object(error)))));
                }
            }
        }

        #[unsafe(method(unloadResource:options:replyHandler:))]
        fn unload(
            &self,
            _resource: &FSResource,
            _options: &FSTaskOptions,
            reply: &DynBlock<dyn Fn(*mut NSError)>,
        ) {
            answer(reply, Ok(()));
        }
    }
);

impl FileSystem {
    fn init_with(this: Allocated<Self>, host: Host) -> Retained<Self> {
        let this = this.set_ivars(host);
        // SAFETY: `init` is the designated initialiser of `FSUnaryFileSystem`.
        unsafe { msg_send![super(this), init] }
    }

    /// Serve the presentations below `presentations`, as macOS `version` can.
    #[must_use]
    pub fn new(presentations: PathBuf, version: MacOsVersion) -> Retained<Self> {
        let host = Host {
            presentations: Some(presentations),
            version,
        };
        Self::init_with(Self::alloc(), host)
    }
}

/// Run the extension. macOS starts it, and it returns only when macOS ends it.
#[must_use]
pub fn run_extension() -> std::ffi::c_int {
    use std::ffi::{c_char, c_int};

    unsafe extern "C" {
        fn _NSGetArgc() -> *mut c_int;
        fn _NSGetArgv() -> *mut *mut *mut c_char;
        fn NSExtensionMain(argc: c_int, argv: *mut *mut c_char) -> c_int;
    }
    // Registers the class, which macOS then finds by its name.
    let _ = FileSystem::class();
    // SAFETY: Foundation, which this crate links, defines the last function, which takes the arguments of `main`. The others return where the C library keeps those, for as long as the process runs.
    unsafe { NSExtensionMain(*_NSGetArgc(), *_NSGetArgv()) }
}

#[cfg(test)]
#[path = "file_system_tests.rs"]
mod tests;
