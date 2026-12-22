use super::*;

fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, body) in files {
        let path = root.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    root
}

#[test]
fn a_tree_of_valid_cascade_files_validates() {
    let root = tree(&[
        (".cascade", "*.tmp\n:policy class=sync\n"),
        ("work/.cascade.toml", "[policy]\nwriters = \"lease\"\n"),
    ]);
    validate_tree(root.path(), &mut Vec::new()).unwrap();
}

/// A volume scope is the configure-time error while the class is disabled,
/// in any format and at any depth.
#[test]
fn a_volume_class_setting_fails_validation() {
    for (name, body) in [
        (".cascade", ":policy class=volume\n"),
        (".cascade.toml", "[policy]\nclass = \"volume\"\n"),
        (".cascade.yaml", "policy:\n  class: volume\n"),
        (".cascade.json", r#"{"policy": {"class": "volume"}}"#),
    ] {
        let root = tree(&[(&format!("db/{name}"), body)]);
        let error = validate_tree(root.path(), &mut Vec::new()).unwrap_err();
        assert!(
            format!("{error:#}").contains("volume class is disabled"),
            "{name}: {error:#}"
        );
        assert!(format!("{error:#}").contains(name), "{name}: {error:#}");
    }
}

/// A file the daemon would refuse to read fails validation rather than
/// passing with a warning.
#[test]
fn an_unparseable_cascade_file_fails_validation() {
    let root = tree(&[("db/.cascade", ":policy writers=sometimes\n")]);
    let error = validate_tree(root.path(), &mut Vec::new()).unwrap_err();
    assert!(format!("{error:#}").contains(".cascade"), "{error:#}");
}
