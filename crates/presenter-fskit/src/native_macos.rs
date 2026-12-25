//! What the file system interfaces of this Mac can do, and the projection of stored files into a directory that `virtio-fs` shares.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::policy::{GENERIC_URL_SINCE, MacOsVersion};

/// Selected native macOS filesystem presentation backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacOsFsBackend {
    FsKit,
    FileProvider,
    UnsupportedNonMacOs,
}

/// Detected macOS `FSKit`, File Provider, and APFS `F_FULLFSYNC` capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct MacOsFsCapabilities {
    pub is_macos: bool,
    pub os_major: u32,
    pub os_minor: u32,
    pub fskit_framework_present: bool,
    pub file_provider_framework_present: bool,
    pub selected_backend: MacOsFsBackend,
    pub apfs_fullfsync_supported: bool,
}

impl MacOsFsCapabilities {
    /// The version of macOS, which is 0.0 elsewhere.
    #[must_use]
    pub const fn version(&self) -> MacOsVersion {
        MacOsVersion {
            major: self.os_major,
            minor: self.os_minor,
        }
    }
}

/// Choose `FSKit` where it can mount a URL, and File Provider on the versions before.
#[must_use]
pub const fn select_macos_backend(
    os_major: u32,
    os_minor: u32,
    fskit_present: bool,
    file_provider_present: bool,
) -> MacOsFsBackend {
    let since = GENERIC_URL_SINCE;
    let mounts_urls =
        os_major > since.major || (os_major == since.major && os_minor >= since.minor);
    if mounts_urls && fskit_present {
        MacOsFsBackend::FsKit
    } else if os_major >= 14 && file_provider_present {
        MacOsFsBackend::FileProvider
    } else {
        MacOsFsBackend::UnsupportedNonMacOs
    }
}

/// Parse `sw_vers -productVersion` strings such as `"15.4.1"` or `"27.0"` into `(major, minor)`.
#[must_use]
pub fn parse_macos_major_minor(version: &str) -> (u32, u32) {
    let mut parts = version.trim().split('.');
    let major = parts
        .next()
        .and_then(|p| p.parse::<u32>().ok())
        .unwrap_or(0);
    let minor = parts
        .next()
        .and_then(|p| p.parse::<u32>().ok())
        .unwrap_or(0);
    (major, minor)
}

#[cfg(target_os = "macos")]
fn durable_sync_file(file: &std::fs::File) -> std::io::Result<()> {
    match rustix::fs::fcntl_fullfsync(file).map_err(std::io::Error::from) {
        Ok(()) => Ok(()),
        Err(e)
            if e.kind() == std::io::ErrorKind::Unsupported
                || e.kind() == std::io::ErrorKind::InvalidInput =>
        {
            file.sync_all()
        }
        Err(e) => Err(e),
    }
}

#[cfg(not(target_os = "macos"))]
fn durable_sync_file(file: &std::fs::File) -> std::io::Result<()> {
    file.sync_all()
}

/// Probe `FSKit`, File Provider, and APFS `F_FULLFSYNC` support.
#[cfg(target_os = "macos")]
#[must_use]
pub fn probe_macos_fs_capabilities() -> MacOsFsCapabilities {
    let ver = std::process::Command::new("sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default();
    let (os_major, os_minor) = parse_macos_major_minor(&ver);

    let fw = Path::new("/System/Library/Frameworks");
    let fskit_framework_present = fw.join("FSKit.framework").exists();
    let file_provider_framework_present = fw.join("FileProvider.framework").exists();
    let selected_backend = select_macos_backend(
        os_major,
        os_minor,
        fskit_framework_present,
        file_provider_framework_present,
    );

    let probe_path =
        std::env::temp_dir().join(format!(".cascade-fskit-probe-{}", std::process::id()));
    let apfs_fullfsync_supported = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&probe_path)
        .and_then(|mut f| {
            f.write_all(b"f_fullfsync")?;
            durable_sync_file(&f)
        })
        .is_ok();
    let _ = std::fs::remove_file(&probe_path);

    MacOsFsCapabilities {
        is_macos: true,
        os_major,
        os_minor,
        fskit_framework_present,
        file_provider_framework_present,
        selected_backend,
        apfs_fullfsync_supported,
    }
}

/// Probe macOS `FSKit` capabilities (non-macOS platforms return `UnsupportedNonMacOs`).
#[cfg(not(target_os = "macos"))]
#[must_use]
pub const fn probe_macos_fs_capabilities() -> MacOsFsCapabilities {
    MacOsFsCapabilities {
        is_macos: false,
        os_major: 0,
        os_minor: 0,
        fskit_framework_present: false,
        file_provider_framework_present: false,
        selected_backend: MacOsFsBackend::UnsupportedNonMacOs,
        apfs_fullfsync_supported: false,
    }
}

/// Deterministic BLAKE3 manifest describing a projected host CAS tree for `virtio-fs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedCasManifest {
    pub root_dir: PathBuf,
    pub file_count: usize,
    pub merkle_root: [u8; 32],
}

/// Atomically projects CAS blobs onto a host directory with `F_FULLFSYNC` durability on APFS.
#[derive(Debug, Clone)]
pub struct VirtioFsCasProjector {
    root_dir: PathBuf,
}

impl VirtioFsCasProjector {
    /// Construct a CAS projector rooted at `root_dir`.
    pub fn new(root_dir: impl Into<PathBuf>) -> Self {
        Self {
            root_dir: root_dir.into(),
        }
    }

    /// Return the root directory path suitable for `virtio-fs` sharing into a `core.vz` VM.
    #[must_use]
    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// Write and durably promote a file under `rel_path` inside the projected root.
    pub fn project_file(&self, rel_path: &str, bytes: &[u8]) -> Result<PathBuf> {
        let rel = rel_path.trim_start_matches(['/', '\\']);
        let dest = self.root_dir.join(rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = dest.with_extension("tmp");
        {
            let mut f = OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&tmp)?;
            f.write_all(bytes)?;
            durable_sync_file(&f)?;
        }
        std::fs::rename(&tmp, &dest)?;
        Ok(dest)
    }

    /// Remove a projected file if present on disk.
    pub fn remove_file(&self, rel_path: &str) -> Result<()> {
        let rel = rel_path.trim_start_matches(['/', '\\']);
        let dest = self.root_dir.join(rel);
        if dest.exists() {
            std::fs::remove_file(&dest)?;
        }
        Ok(())
    }

    /// Walk `root_dir` deterministically and compute a canonical BLAKE3 Merkle digest.
    pub fn manifest(&self) -> Result<ProjectedCasManifest> {
        std::fs::create_dir_all(&self.root_dir)?;
        let mut collected = BTreeMap::new();
        collect_projected_files(&self.root_dir, &self.root_dir, &mut collected)?;

        let mut hasher = blake3::Hasher::new();
        hasher.update(b"cascade/virtiofs-projection/v1");
        for (rel, file_hash) in &collected {
            let rel_bytes = rel.as_bytes();
            let rel_len = u32::try_from(rel_bytes.len()).unwrap_or(u32::MAX);
            hasher.update(&rel_len.to_le_bytes());
            hasher.update(rel_bytes);
            hasher.update(file_hash);
        }

        Ok(ProjectedCasManifest {
            root_dir: self.root_dir.clone(),
            file_count: collected.len(),
            merkle_root: *hasher.finalize().as_bytes(),
        })
    }
}

fn collect_projected_files(
    base: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, [u8; 32]>,
) -> Result<()> {
    let mut entries: Vec<_> =
        std::fs::read_dir(dir)?.collect::<std::result::Result<Vec<_>, _>>()?;
    entries.sort_by_key(std::fs::DirEntry::file_name);

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_projected_files(base, &path, out)?;
        } else if path.is_file() {
            if path.extension().and_then(|e| e.to_str()) == Some("tmp") {
                continue;
            }
            let rel = path.strip_prefix(base)?.to_string_lossy().to_string();
            let bytes = std::fs::read(&path)?;
            out.insert(rel, *blake3::hash(&bytes).as_bytes());
        }
    }
    Ok(())
}
