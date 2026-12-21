use super::*;

/// An entry whose path is absolute on every platform.
fn entry() -> ReplicaConfig {
    let mut entry: ReplicaConfig = toml::from_str(
        r#"
        name = "vault"
        path = "vault"
        folder = "shared/notes"
        "#,
    )
    .unwrap();
    entry.path = std::env::temp_dir().join("vault");
    entry
}

#[test]
fn an_entry_defaults_to_every_preset_forking_and_a_thirty_second_poll() {
    let entry = entry();
    assert_eq!(entry.presets().unwrap(), Preset::ALL);
    assert_eq!(entry.conflicts(), Conflicts::Fork);
    assert_eq!(entry.poll_interval(), Duration::from_secs(30));
}

#[test]
fn secrets_applies_even_when_exclude_leaves_it_out() {
    let mut entry = entry();
    entry.exclude = Vec::new();
    assert_eq!(entry.presets().unwrap(), [Preset::Secrets]);
    entry.exclude = vec!["vcs".to_owned(), "vcs".to_owned()];
    assert_eq!(entry.presets().unwrap(), [Preset::Secrets, Preset::Vcs]);
    for mask in 0..1_u32 << Preset::ALL.len() {
        let named: Vec<Preset> = Preset::ALL
            .into_iter()
            .enumerate()
            .filter(|(bit, _)| mask & (1 << bit) != 0)
            .map(|(_, preset)| preset)
            .collect();
        assert_eq!(effective_presets(&named).first(), Some(&Preset::Secrets));
    }
}

#[test]
fn conflicts_and_poll_are_read_from_the_entry() {
    let entry: ReplicaConfig = toml::from_str(
        r#"
        name = "vault"
        path = "vault"
        folder = "shared/notes"
        exclude = ["vcs"]
        conflicts = "reject"
        poll_secs = 5
        "#,
    )
    .unwrap();
    assert_eq!(entry.conflicts(), Conflicts::Reject);
    assert_eq!(entry.poll_interval(), Duration::from_secs(5));
}

#[test]
fn an_entry_the_daemon_could_not_run_is_refused() {
    entry().validate().unwrap();
    let changes: [fn(&mut ReplicaConfig); 7] = [
        |e: &mut ReplicaConfig| e.name = String::new(),
        |e: &mut ReplicaConfig| e.name = "../escape".to_owned(),
        |e: &mut ReplicaConfig| e.name = ".hidden".to_owned(),
        |e: &mut ReplicaConfig| e.path = PathBuf::from("relative/vault"),
        |e: &mut ReplicaConfig| e.folder = "/".to_owned(),
        |e: &mut ReplicaConfig| e.exclude = vec!["everything".to_owned()],
        |e: &mut ReplicaConfig| e.poll_secs = Some(0),
    ];
    for change in changes {
        let mut entry = entry();
        change(&mut entry);
        assert!(entry.validate().is_err(), "{entry:?}");
    }
}
