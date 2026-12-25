use super::*;
use crate::node_fs::{S_IFDIR, S_IFMT};

fn tree(dir: &Path) -> HostTree {
    let options = HostTreeOptions {
        time_to_live: Duration::ZERO,
        symlinks: true,
    };
    HostTree::open(dir, options).unwrap()
}

fn name(text: &str) -> &OsStr {
    OsStr::new(text)
}

fn errno<T: std::fmt::Debug>(result: FsResult<T>) -> i32 {
    result.unwrap_err().0
}

#[test]
fn files_in_nested_directories_are_read_and_written() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("a/b")).unwrap();
    std::fs::write(dir.path().join("a/b/file"), b"content").unwrap();
    let fs = tree(dir.path());

    let a = fs.lookup(ROOT_INODE, name("a")).unwrap();
    assert_eq!(a.mode & S_IFMT, S_IFDIR);
    let b = fs.lookup(a.ino, name("b")).unwrap();
    let file = fs.lookup(b.ino, name("file")).unwrap();
    assert_eq!((file.size, file.mode & S_IFMT), (7, S_IFREG));
    assert_eq!(errno(fs.lookup(b.ino, name("missing"))), libc::ENOENT);

    let handle = fs.open(file.ino, libc::O_RDWR).unwrap();
    assert_eq!(fs.read(file.ino, handle, 3, 100).unwrap(), b"tent");
    assert_eq!(fs.read(file.ino, handle, 7, 100).unwrap(), b"");
    assert_eq!(fs.write(file.ino, handle, 5, b"ary!"), Ok(4));
    fs.release(file.ino, handle);
    assert_eq!(errno(fs.read(file.ino, handle, 0, 1)), libc::EBADF);
    let on_disk = std::fs::read(dir.path().join("a/b/file")).unwrap();
    assert_eq!(on_disk, b"conteary!");
}

#[test]
fn a_link_is_shown_and_never_followed() {
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret"), b"secret").unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("way-out")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("secret"), dir.path().join("file")).unwrap();
    std::fs::create_dir(dir.path().join("real")).unwrap();
    std::fs::write(dir.path().join("real/secret"), b"mine").unwrap();
    let fs = tree(dir.path());

    let way_out = fs.lookup(ROOT_INODE, name("way-out")).unwrap();
    assert_eq!(way_out.mode & S_IFMT, 0o120_000);
    let target = fs.read_link(way_out.ino).unwrap();
    assert_eq!(target, outside.path().as_os_str().as_bytes());
    assert!(fs.lookup(way_out.ino, name("secret")).is_err());
    let file = fs.lookup(ROOT_INODE, name("file")).unwrap();
    assert!(fs.open(file.ino, libc::O_RDONLY).is_err());

    // A directory that turns into a link after its node was learned leads nowhere either.
    let real = fs.lookup(ROOT_INODE, name("real")).unwrap();
    let inner = fs.lookup(real.ino, name("secret")).unwrap();
    std::fs::rename(dir.path().join("real"), dir.path().join("moved")).unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("real")).unwrap();
    assert!(fs.open(inner.ino, libc::O_RDONLY).is_err());
    assert!(fs.lookup(real.ino, name("secret")).is_err());
}

#[test]
fn a_replaced_file_is_a_new_node() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("file"), b"old").unwrap();
    let fs = tree(dir.path());
    let old = fs.lookup(ROOT_INODE, name("file")).unwrap();
    assert_eq!(fs.lookup(ROOT_INODE, name("file")).unwrap().ino, old.ino);
    let handle = fs.open(old.ino, libc::O_RDONLY).unwrap();

    std::fs::write(dir.path().join("next"), b"newer").unwrap();
    std::fs::rename(dir.path().join("next"), dir.path().join("file")).unwrap();
    let new = fs.lookup(ROOT_INODE, name("file")).unwrap();
    assert_ne!(new.ino, old.ino);
    assert_eq!(new.size, 5);
    // The open file is still the old one.
    assert_eq!(fs.read(old.ino, handle, 0, 9).unwrap(), b"old");
    assert_eq!(fs.getattr(old.ino).unwrap().size, 3);

    // Its node goes with the last reference and the last handle.
    fs.forget(old.ino, 2);
    assert!(fs.nodes().by_ino.contains_key(&old.ino));
    fs.release(old.ino, handle);
    assert!(!fs.nodes().by_ino.contains_key(&old.ino));
    assert_eq!(errno(fs.getattr(old.ino)), libc::ESTALE);
}

#[test]
fn names_move_with_their_nodes() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("from")).unwrap();
    std::fs::write(dir.path().join("from/file"), b"moving").unwrap();
    std::fs::write(dir.path().join("target"), b"replaced").unwrap();
    let fs = tree(dir.path());
    let from = fs.lookup(ROOT_INODE, name("from")).unwrap();
    let file = fs.lookup(from.ino, name("file")).unwrap();
    let target = fs.lookup(ROOT_INODE, name("target")).unwrap();

    // A node below a renamed directory follows it.
    fs.rename(ROOT_INODE, name("from"), ROOT_INODE, name("to"), 0)
        .unwrap();
    assert_eq!(fs.getattr(file.ino).unwrap().size, 6);
    fs.rename(from.ino, name("file"), ROOT_INODE, name("target"), 0)
        .unwrap();
    assert_eq!(fs.lookup(ROOT_INODE, name("target")).unwrap().ino, file.ino);
    assert_eq!(errno(fs.getattr(target.ino)), libc::ESTALE);
    assert_eq!(std::fs::read(dir.path().join("target")).unwrap(), b"moving");
    assert_eq!(fs.node_at(Path::new("to")), Some(from.ino));
    assert_eq!(fs.node_at(Path::new("to/file")), None);
}

#[test]
fn changes_reach_the_directory() {
    let dir = tempfile::tempdir().unwrap();
    let fs = tree(dir.path());
    let made = fs.mkdir(ROOT_INODE, name("made"), 0o777).unwrap();
    assert_eq!(
        made.mode,
        S_IFDIR | 0o777,
        "the umask of the process has no say"
    );
    let (file, handle) = fs
        .create(made.ino, name("file"), 0o666, libc::O_WRONLY | libc::O_EXCL)
        .unwrap();
    assert_eq!(file.mode, S_IFREG | 0o666);
    let again = fs.create(made.ino, name("file"), 0o600, libc::O_WRONLY | libc::O_EXCL);
    assert_eq!(errno(again), libc::EEXIST);
    fs.write(file.ino, handle, 0, b"0123456789").unwrap();
    fs.release(file.ino, handle);

    let time = Timestamp {
        seconds: 1_000_000_000,
        nanoseconds: 0,
    };
    let change = SetAttr {
        size: Some(4),
        mode: Some(0o400),
        modified: Some(NewTime::At(time)),
        ..SetAttr::default()
    };
    let changed = fs.setattr(file.ino, &change).unwrap();
    assert_eq!((changed.size, changed.mode), (4, S_IFREG | 0o400));
    assert_eq!(changed.modified, time);

    let children = fs.read_dir(made.ino).unwrap();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].ino, file.ino);
    assert_eq!(errno(fs.rmdir(ROOT_INODE, name("made"))), libc::ENOTEMPTY);
    fs.unlink(made.ino, name("file")).unwrap();
    fs.rmdir(ROOT_INODE, name("made")).unwrap();
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn links_are_made_only_where_they_are_allowed() {
    let dir = tempfile::tempdir().unwrap();
    let allowed = tree(dir.path());
    let link = allowed.symlink(ROOT_INODE, name("link"), name("target"));
    assert_eq!(allowed.read_link(link.unwrap().ino).unwrap(), b"target");
    let options = HostTreeOptions {
        symlinks: false,
        ..allowed.options
    };
    let refused = HostTree::open(dir.path(), options).unwrap();
    let result = refused.symlink(ROOT_INODE, name("other"), name("target"));
    assert_eq!(errno(result), libc::EPERM);
    assert!(std::fs::symlink_metadata(dir.path().join("other")).is_err());
}
