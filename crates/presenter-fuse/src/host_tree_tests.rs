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
    let made = fs.mkdir(ROOT_INODE, name("made"), 0o777, None).unwrap();
    assert_eq!(
        made.mode,
        S_IFDIR | 0o777,
        "the umask of the process has no say"
    );
    let (file, handle) = fs
        .create(
            made.ino,
            name("file"),
            0o666,
            libc::O_WRONLY | libc::O_EXCL,
            None,
        )
        .unwrap();
    assert_eq!(file.mode, S_IFREG | 0o666);
    let flags = libc::O_WRONLY | libc::O_EXCL;
    let again = fs.create(made.ino, name("file"), 0o600, flags, None);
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
    let link = allowed.symlink(ROOT_INODE, name("link"), name("target"), None);
    assert_eq!(allowed.read_link(link.unwrap().ino).unwrap(), b"target");
    let options = HostTreeOptions {
        symlinks: false,
        ..allowed.options
    };
    let refused = HostTree::open(dir.path(), options).unwrap();
    let result = refused.symlink(ROOT_INODE, name("other"), name("target"), None);
    assert_eq!(errno(result), libc::EPERM);
    assert!(std::fs::symlink_metadata(dir.path().join("other")).is_err());
}

#[test]
fn the_names_of_one_file_lead_to_one_node() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("first"), b"shared").unwrap();
    let fs = tree(dir.path());
    let sub = fs.lookup(ROOT_INODE, name("sub")).unwrap();
    let first = fs.lookup(ROOT_INODE, name("first")).unwrap();
    let second = fs.link(first.ino, sub.ino, name("second")).unwrap();
    assert_eq!((second.ino, second.nlink), (first.ino, 2));
    // A link that this host made leads to the same node.
    let (from, to) = (dir.path().join("first"), dir.path().join("third"));
    std::fs::hard_link(from, to).unwrap();
    let third = fs.lookup(ROOT_INODE, name("third")).unwrap();
    assert_eq!((third.ino, third.nlink), (first.ino, 3));

    // A rename of one name of a file onto another changes nothing.
    fs.rename(ROOT_INODE, name("first"), ROOT_INODE, name("third"), 0)
        .unwrap();
    for (parent, one) in [
        (ROOT_INODE, "first"),
        (sub.ino, "second"),
        (ROOT_INODE, "third"),
    ] {
        assert_eq!(fs.lookup(parent, name(one)).unwrap().ino, first.ino);
    }

    // The name that was looked up last leads there, whatever this host did to the others.
    std::fs::rename(dir.path().join("first"), dir.path().join("away")).unwrap();
    assert_eq!(fs.getattr(first.ino).unwrap().nlink, 3);
    std::fs::rename(dir.path().join("away"), dir.path().join("first")).unwrap();

    // The node is reached by any name that is left.
    fs.unlink(ROOT_INODE, name("first")).unwrap();
    fs.unlink(ROOT_INODE, name("third")).unwrap();
    assert_eq!(fs.getattr(first.ino).unwrap().nlink, 1);
    fs.rename(sub.ino, name("second"), ROOT_INODE, name("moved"), 0)
        .unwrap();
    let handle = fs.open(first.ino, libc::O_RDONLY).unwrap();
    assert_eq!(fs.read(first.ino, handle, 0, 9).unwrap(), b"shared");
    fs.release(first.ino, handle);
    fs.unlink(ROOT_INODE, name("moved")).unwrap();
    assert_eq!(errno(fs.getattr(first.ino)), libc::ESTALE);
}

#[test]
fn a_name_that_is_taken_gets_no_link() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("file"), b"one").unwrap();
    std::fs::write(dir.path().join("taken"), b"other").unwrap();
    let fs = tree(dir.path());
    let file = fs.lookup(ROOT_INODE, name("file")).unwrap();
    let result = fs.link(file.ino, ROOT_INODE, name("taken"));
    assert_eq!(errno(result), libc::EEXIST);
    assert_eq!(std::fs::read(dir.path().join("taken")).unwrap(), b"other");
}

#[test]
fn a_directory_passes_its_group_bit_on() {
    let dir = tempfile::tempdir().unwrap();
    let fs = tree(dir.path());
    let shared = fs.mkdir(ROOT_INODE, name("shared"), 0o755, None).unwrap();
    let change = SetAttr {
        mode: Some(0o2775),
        ..SetAttr::default()
    };
    let shared = fs.setattr(shared.ino, &change).unwrap();
    assert_eq!(shared.mode, S_IFDIR | 0o2775);
    // Linux alone passes the bit on to the directories that are made in such a directory.
    let inherited = if cfg!(target_os = "linux") { 0o2000 } else { 0 };
    let inner = fs.mkdir(shared.ino, name("inner"), 0o750, None).unwrap();
    assert_eq!(inner.mode, S_IFDIR | 0o750 | inherited);
}

#[cfg(target_os = "linux")]
#[test]
fn a_device_of_this_host_is_never_made() {
    let dir = tempfile::tempdir().unwrap();
    let fs = tree(dir.path());
    let make = |kind: u32, called| fs.mknod(ROOT_INODE, name(called), kind | 0o622, 0, None);
    for (kind, called) in [
        (libc::S_IFIFO, "pipe"),
        (libc::S_IFSOCK, "socket"),
        (libc::S_IFREG, "file"),
    ] {
        assert_eq!(make(kind, called).unwrap().mode, kind | 0o622);
    }
    // The number of /dev/mem.
    let memory = 0x0101;
    let character = fs.mknod(
        ROOT_INODE,
        name("memory"),
        libc::S_IFCHR | 0o600,
        memory,
        None,
    );
    assert_eq!(errno(character), libc::EPERM);
    assert_eq!(errno(make(libc::S_IFBLK, "block")), libc::EPERM);
    let entries = std::fs::read_dir(dir.path()).unwrap().count();
    assert_eq!(entries, 3);
}

#[cfg(target_os = "linux")]
#[test]
fn space_is_reserved_and_given_back() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("file"), vec![7; 8192]).unwrap();
    let fs = tree(dir.path());
    let file = fs.lookup(ROOT_INODE, name("file")).unwrap();
    let handle = fs.open(file.ino, libc::O_RDWR).unwrap();
    fs.allocate(file.ino, handle, 0, 16384, 0).unwrap();
    assert_eq!(fs.getattr(file.ino).unwrap().size, 16384);
    let hole = (libc::FALLOC_FL_PUNCH_HOLE | libc::FALLOC_FL_KEEP_SIZE).cast_unsigned();
    fs.allocate(file.ino, handle, 0, 4096, hole).unwrap();
    let content = std::fs::read(dir.path().join("file")).unwrap();
    assert_eq!(content[..4096], [0; 4096]);
    assert_eq!(content[4096..8192], [7; 4096]);
    let unknown = fs.allocate(file.ino, handle + 1, 0, 1, 0);
    assert_eq!(errno(unknown), libc::EBADF);
}
