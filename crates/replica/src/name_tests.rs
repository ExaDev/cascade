use super::*;

const COMPOSED: &str = "caf\u{e9}.md";
const DECOMPOSED: &str = "cafe\u{301}.md";

#[test]
fn a_name_in_either_normalisation_has_one_tree_path() {
    assert_ne!(COMPOSED, DECOMPOSED);
    let composed = tree_path(&Path::new("notes").join(COMPOSED)).unwrap();
    let decomposed = tree_path(&Path::new("notes").join(DECOMPOSED)).unwrap();
    assert_eq!(composed, decomposed);
    assert_eq!(composed, format!("notes/{COMPOSED}"));
}

#[test]
fn a_tree_path_joins_components_with_slashes() {
    let relative = Path::new("a").join("b").join("c.md");
    assert_eq!(tree_path(&relative).unwrap(), "a/b/c.md");
    assert_eq!(
        disk_path(Path::new("root"), "a/b/c.md"),
        Path::new("root").join(&relative)
    );
}

#[test]
fn a_path_that_leaves_the_root_has_no_tree_path() {
    for path in ["", "..", "../x", "a/../../x"] {
        assert!(
            matches!(tree_path(Path::new(path)), Err(NameError::NotRelative(_))),
            "{path:?}"
        );
    }
    assert!(tree_path(&std::env::temp_dir()).is_err());
}

#[cfg(unix)]
#[test]
fn a_name_that_is_not_utf8_has_no_tree_path() {
    use std::os::unix::ffi::OsStrExt as _;
    let name = std::ffi::OsStr::from_bytes(b"bad\xff.md");
    assert!(matches!(
        tree_path(Path::new(name)),
        Err(NameError::NotUtf8(_))
    ));
}

#[test]
fn names_one_insensitive_filesystem_would_merge_share_a_fold_key() {
    assert_eq!(fold_key("Notes/Plan.md"), fold_key("notes/plan.md"));
    assert_eq!(fold_key(COMPOSED), fold_key(DECOMPOSED));
    assert_eq!(fold_key("CAF\u{c9}.md"), fold_key(DECOMPOSED));
    assert_ne!(fold_key("notes/plan.md"), fold_key("notes/plan2.md"));
}
