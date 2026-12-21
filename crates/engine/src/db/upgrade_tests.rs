//! Opening the state database: the files are readable by their owner only.

#[cfg(unix)]
mod permissions {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::{Path, PathBuf};

    use super::super::StateDb;

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    fn side(path: &Path, suffix: &str) -> PathBuf {
        let mut side = path.as_os_str().to_owned();
        side.push(suffix);
        PathBuf::from(side)
    }

    #[test]
    fn a_new_database_its_directory_and_its_log_files_are_private() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("config").join("state.db");
        let db = StateDb::open(&path).unwrap();
        db.set_daemon_secret("written").unwrap();
        assert_eq!(mode(path.parent().unwrap()), 0o700);
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(&side(&path, "-wal")), 0o600);
        assert_eq!(mode(&side(&path, "-shm")), 0o600);
    }

    #[test]
    fn an_existing_readable_database_and_log_are_narrowed_on_open() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("state.db");
        drop(StateDb::open(&path).unwrap());
        let wal = side(&path, "-wal");
        std::fs::write(&wal, b"").unwrap();
        for file in [&path, &wal] {
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        let _db = StateDb::open(&path).unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(&wal), 0o600);
    }
}
