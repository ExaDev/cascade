use super::*;
use cascade_replica::config::every_preset;

/// A config directory with one local backend mounted at `shared`, and a directory to replicate.
fn setup() -> (tempfile::TempDir, tempfile::TempDir) {
    let config = tempfile::tempdir().unwrap();
    std::fs::write(
        config.path().join("config.toml"),
        "[backends.shared]\ntype = \"local\"\n",
    )
    .unwrap();
    let vault = tempfile::tempdir().unwrap();
    (config, vault)
}

#[test]
fn add_writes_an_entry_with_every_preset_and_remove_deletes_it_and_its_state_only() {
    let (config, vault) = setup();
    let entry = add(
        config.path(),
        vault.path(),
        "/shared/notes/",
        Some("vault".to_owned()),
        None,
        Conflicts::Fork,
        None,
    )
    .unwrap();
    assert_eq!(entry.folder, "shared/notes");
    assert_eq!(entry.exclude, every_preset());
    let written = read_config(config.path()).unwrap();
    assert_eq!(written.replicas, [entry]);
    assert!(written.backends.contains_key("shared"));

    let state = state_dir(config.path(), "vault");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(state.join("state.db"), b"state").unwrap();
    std::fs::write(vault.path().join("note.md"), b"kept").unwrap();
    remove(config.path(), "vault").unwrap();
    assert!(read_config(config.path()).unwrap().replicas.is_empty());
    assert!(!state.exists());
    assert_eq!(
        std::fs::read(vault.path().join("note.md")).unwrap(),
        b"kept"
    );
    assert!(remove(config.path(), "vault").is_err());
}

#[test]
fn add_refuses_a_folder_no_backend_mounts_a_duplicate_name_and_an_overlapping_directory() {
    let (config, vault) = setup();
    let add_at = |path: &Path, folder: &str, name: &str| {
        add(
            config.path(),
            path,
            folder,
            Some(name.to_owned()),
            None,
            Conflicts::Fork,
            None,
        )
    };
    assert!(add_at(vault.path(), "elsewhere/notes", "vault").is_err());
    add_at(vault.path(), "shared/notes", "vault").unwrap();
    let other = tempfile::tempdir().unwrap();
    assert!(add_at(other.path(), "shared/other", "vault").is_err());
    let inside = vault.path().join("sub");
    std::fs::create_dir(&inside).unwrap();
    assert!(add_at(&inside, "shared/sub", "sub").is_err());
    assert!(add_at(&vault.path().join("missing"), "shared/x", "x").is_err());
    assert_eq!(read_config(config.path()).unwrap().replicas.len(), 1);
}
