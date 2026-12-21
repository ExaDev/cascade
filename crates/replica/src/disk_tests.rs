use super::*;

fn stamp(root: &Path, relative: &str) -> Stamp {
    Stamp::of(&std::fs::symlink_metadata(root.join(relative)).unwrap()).unwrap()
}

#[test]
fn a_write_creates_its_directories_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let relative = Path::new("a").join("b").join("note.md");
    let written = write_atomic(
        dir.path(),
        &relative,
        b"body",
        Expect::Absent,
        &Work::default(),
    )
    .unwrap();
    assert_eq!(std::fs::read(dir.path().join(&relative)).unwrap(), b"body");
    assert_eq!(written, stamp(dir.path(), "a/b/note.md"));
    let names: Vec<_> = std::fs::read_dir(dir.path().join("a").join("b"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["note.md"]);
}

#[test]
fn a_write_is_abandoned_when_the_target_moved_since_it_was_seen() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("note.md"), b"seen").unwrap();
    let seen = stamp(dir.path(), "note.md");
    std::fs::write(dir.path().join("note.md"), b"edited since").unwrap();
    let result = write_atomic(
        dir.path(),
        Path::new("note.md"),
        b"remote",
        Expect::File(seen),
        &Work::default(),
    );
    assert!(matches!(result, Err(DiskError::Moved(_))));
    assert_eq!(
        std::fs::read(dir.path().join("note.md")).unwrap(),
        b"edited since"
    );
    // Created since it was found absent.
    let result = write_atomic(
        dir.path(),
        Path::new("note.md"),
        b"remote",
        Expect::Absent,
        &Work::default(),
    );
    assert!(matches!(result, Err(DiskError::Moved(_))));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn a_write_keeps_the_permissions_of_the_file_it_replaces() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("run.sh"), b"old").unwrap();
    std::fs::set_permissions(
        dir.path().join("run.sh"),
        std::fs::Permissions::from_mode(0o750),
    )
    .unwrap();
    let seen = stamp(dir.path(), "run.sh");
    write_atomic(
        dir.path(),
        Path::new("run.sh"),
        b"new",
        Expect::File(seen),
        &Work::default(),
    )
    .unwrap();
    let mode = std::fs::metadata(dir.path().join("run.sh"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o750);
}

#[cfg(unix)]
#[test]
fn a_write_never_passes_through_or_replaces_a_symlink() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("target.md"), b"outside").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("linked")).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("target.md"),
        dir.path().join("alias.md"),
    )
    .unwrap();
    let through = write_atomic(
        dir.path(),
        &Path::new("linked").join("new.md"),
        b"x",
        Expect::Absent,
        &Work::default(),
    );
    assert!(matches!(through, Err(DiskError::Blocked(_))));
    let over = write_atomic(
        dir.path(),
        Path::new("alias.md"),
        b"x",
        Expect::Absent,
        &Work::default(),
    );
    assert!(matches!(over, Err(DiskError::Blocked(_))));
    assert!(!outside.path().join("new.md").exists());
    assert_eq!(
        std::fs::read(outside.path().join("target.md")).unwrap(),
        b"outside"
    );
}

#[test]
fn a_removal_or_rename_happens_only_while_the_file_is_as_seen() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.md"), b"a").unwrap();
    let seen = stamp(dir.path(), "a.md");
    std::fs::write(dir.path().join("a.md"), b"edited").unwrap();
    assert!(matches!(
        remove_if(dir.path(), Path::new("a.md"), seen, &Work::default()),
        Err(DiskError::Moved(_))
    ));
    assert!(matches!(
        rename_if(
            dir.path(),
            Path::new("a.md"),
            Path::new("b.md"),
            seen,
            &Work::default()
        ),
        Err(DiskError::Moved(_))
    ));
    let now = stamp(dir.path(), "a.md");
    std::fs::write(dir.path().join("taken.md"), b"t").unwrap();
    assert!(matches!(
        rename_if(
            dir.path(),
            Path::new("a.md"),
            Path::new("taken.md"),
            now,
            &Work::default()
        ),
        Err(DiskError::Moved(_))
    ));
    rename_if(
        dir.path(),
        Path::new("a.md"),
        Path::new("b.md"),
        now,
        &Work::default(),
    )
    .unwrap();
    assert_eq!(std::fs::read(dir.path().join("b.md")).unwrap(), b"edited");
    let moved = stamp(dir.path(), "b.md");
    assert_eq!(moved, now, "a rename keeps the stamp");
    remove_if(dir.path(), Path::new("b.md"), moved, &Work::default()).unwrap();
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}
