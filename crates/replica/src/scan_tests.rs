use super::*;

fn write(root: &Path, path: &str, body: &[u8]) {
    let abs = crate::name::disk_path(root, path);
    std::fs::create_dir_all(abs.parent().unwrap()).unwrap();
    std::fs::write(abs, body).unwrap();
}

fn paths(scan: &Scan) -> Vec<&str> {
    scan.files.keys().map(String::as_str).collect()
}

#[test]
fn a_scan_reports_files_by_tree_path_with_one_lstat_each_and_no_reads() {
    let dir = tempfile::tempdir().unwrap();
    for index in 0..50 {
        write(dir.path(), &format!("notes/{index:02}.md"), b"note");
    }
    write(dir.path(), "a/b/c.md", b"deep");
    let work = Work::default();
    let scan = Scanner::new(dir.path(), &[]).scan(&work).unwrap();
    assert_eq!(scan.files.len(), 51);
    assert_eq!(
        scan.files["a/b/c.md"].disk,
        Path::new("a").join("b").join("c.md")
    );
    assert_eq!(scan.files["a/b/c.md"].stamp.size, 4);
    // One lstat of the root and one per file; directories are known from their listing.
    assert_eq!(work.stats(), 52);
    assert_eq!(work.hashes(), 0);
}

#[test]
fn a_scan_leaves_out_what_the_presets_exclude_and_replica_temporaries() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "note.md", b"n");
    write(dir.path(), ".git/HEAD", b"ref");
    write(dir.path(), ".env", b"KEY=1");
    write(dir.path(), ".obsidian/workspace.json", b"{}");
    write(dir.path(), ".obsidian/app.json", b"{}");
    write(dir.path(), &format!("{TEMP_PREFIX}1-2"), b"partial");
    let scan = Scanner::new(dir.path(), &Preset::ALL)
        .scan(&Work::default())
        .unwrap();
    assert_eq!(paths(&scan), [".obsidian/app.json", "note.md"]);
    assert_eq!(scan.excluded, 3);
    assert_eq!(
        scan.temporaries,
        [PathBuf::from(format!("{TEMP_PREFIX}1-2"))]
    );
}

#[test]
fn exclusion_applies_through_every_directory_above_a_path() {
    let dir = tempfile::tempdir().unwrap();
    let scanner = Scanner::new(dir.path(), &Preset::ALL);
    let deep = Path::new(".git").join("objects").join("ab");
    assert!(scanner.is_excluded(&deep, false));
    assert!(scanner.is_excluded(Path::new(".env"), false));
    assert!(scanner.is_excluded(Path::new(&format!("{TEMP_PREFIX}9")), false));
    assert!(!scanner.is_excluded(&Path::new("notes").join("a.md"), false));
}

#[test]
fn a_scan_within_paths_walks_only_below_them() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a/one.md", b"1");
    write(dir.path(), "a/sub/two.md", b"2");
    write(dir.path(), "b/three.md", b"3");
    write(dir.path(), "c.md", b"c");
    let scan = Scanner::new(dir.path(), &[])
        .scan_within(
            &[
                PathBuf::from("a"),
                PathBuf::from("c.md"),
                PathBuf::from("gone.md"),
            ],
            &Work::default(),
        )
        .unwrap();
    assert_eq!(paths(&scan), ["a/one.md", "a/sub/two.md", "c.md"]);
}

#[test]
fn a_scan_within_an_excluded_directory_finds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), ".git/objects/ab", b"blob");
    let scan = Scanner::new(dir.path(), &[Preset::Vcs])
        .scan_within(&[Path::new(".git").join("objects")], &Work::default())
        .unwrap();
    assert!(scan.files.is_empty());
}

#[cfg(unix)]
#[test]
fn a_scan_never_follows_or_reports_a_symlink() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    write(outside.path(), "secret-notes/a.md", b"outside");
    write(dir.path(), "real.md", b"real");
    std::os::unix::fs::symlink(
        outside.path().join("secret-notes"),
        dir.path().join("linked"),
    )
    .unwrap();
    std::os::unix::fs::symlink(dir.path().join("real.md"), dir.path().join("alias.md")).unwrap();
    let scanner = Scanner::new(dir.path(), &[]);
    let scan = scanner.scan(&Work::default()).unwrap();
    assert_eq!(paths(&scan), ["real.md"]);
    assert_eq!(scan.symlinks, 2);
    let within = scanner
        .scan_within(
            &[
                PathBuf::from("linked"),
                PathBuf::from("alias.md"),
                Path::new("linked").join("a.md"),
                Path::new("linked").join("secret-notes"),
            ],
            &Work::default(),
        )
        .unwrap();
    assert!(within.files.is_empty());
    assert_eq!(
        scanner
            .read_stable(Path::new("alias.md"), &Work::default())
            .unwrap(),
        Stable::NotAFile
    );
}

#[test]
fn names_differing_only_in_case_or_normalisation_are_one_file_and_the_rest_collide() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "Plan.md", b"upper");
    // On a case-insensitive filesystem the second write replaces the first file's content; on a case-sensitive one it is a second file.
    write(dir.path(), "plan.md", b"lower");
    let scan = Scanner::new(dir.path(), &[])
        .scan(&Work::default())
        .unwrap();
    assert_eq!(scan.files.len(), 1, "{:?}", scan.files);
    let distinct_on_disk = std::fs::read_dir(dir.path()).unwrap().count();
    assert_eq!(scan.collisions.len(), distinct_on_disk - 1);
}

#[test]
fn a_decomposed_name_on_disk_has_the_composed_tree_path() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "cafe\u{301}.md", b"x");
    let scan = Scanner::new(dir.path(), &[])
        .scan(&Work::default())
        .unwrap();
    assert_eq!(paths(&scan), ["caf\u{e9}.md"]);
}

#[test]
fn read_stable_returns_the_bytes_and_their_hash() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a.md", b"hello");
    let work = Work::default();
    let Stable::Read {
        data,
        sha256,
        stamp,
    } = Scanner::new(dir.path(), &[])
        .read_stable(Path::new("a.md"), &work)
        .unwrap()
    else {
        panic!("expected a read");
    };
    assert_eq!(data, b"hello");
    assert_eq!(sha256, sha256_hex(b"hello"));
    assert_eq!(stamp.size, 5);
    assert_eq!((work.stats(), work.hashes()), (2, 1));
}

#[test]
fn read_stable_reports_a_missing_file_as_gone() {
    let dir = tempfile::tempdir().unwrap();
    let scanner = Scanner::new(dir.path(), &[]);
    assert_eq!(
        scanner
            .read_stable(Path::new("none.md"), &Work::default())
            .unwrap(),
        Stable::Gone
    );
    std::fs::create_dir(dir.path().join("folder")).unwrap();
    assert_eq!(
        scanner
            .read_stable(Path::new("folder"), &Work::default())
            .unwrap(),
        Stable::NotAFile
    );
}

#[test]
fn a_read_is_stable_only_when_the_file_did_not_move_under_it() {
    let stamp = Stamp {
        size: 3,
        mtime_ns: 1_000,
    };
    let read =
        |after: Option<Stamp>, data: &[u8]| judge(stamp, data.to_vec(), sha256_hex(data), after);
    assert!(matches!(read(Some(stamp), b"abc"), Stable::Read { .. }));
    // Written again during the read: the modification time moved.
    let rewritten = Stamp {
        mtime_ns: 2_000,
        ..stamp
    };
    assert_eq!(read(Some(rewritten), b"abc"), Stable::Changing);
    // Appended to within one clock tick: the stats agree but the bytes read are more than the size they saw.
    assert_eq!(read(Some(stamp), b"abcd"), Stable::Changing);
    // Truncated by a writer that is about to write it again.
    assert_eq!(read(Some(stamp), b""), Stable::Changing);
    // Replaced by a directory or a symbolic link.
    assert_eq!(read(None, b"abc"), Stable::Changing);
}
