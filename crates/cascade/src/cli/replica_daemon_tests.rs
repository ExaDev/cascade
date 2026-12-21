use super::*;

fn prefixes() -> Vec<(String, String)> {
    vec![
        ("root".to_owned(), String::new()),
        ("shared".to_owned(), "shared".to_owned()),
        ("team".to_owned(), "shared/team".to_owned()),
    ]
}

#[test]
fn a_folder_belongs_to_the_backend_with_the_longest_mount_prefix() {
    let mount = mount_of(&prefixes(), "shared/team/notes").unwrap();
    assert_eq!(
        mount,
        FolderMount {
            backend: "team".to_owned(),
            prefix: "shared/team".to_owned(),
            folder: "notes".to_owned(),
        }
    );
    assert_eq!(
        mount_of(&prefixes(), "/shared/vault/").unwrap().folder,
        "vault"
    );
    assert_eq!(mount_of(&prefixes(), "shared").unwrap().folder, "");
    assert_eq!(
        mount_of(&prefixes(), "elsewhere/x").unwrap().backend,
        "root"
    );
    // A prefix matches whole components only.
    assert_eq!(
        mount_of(&prefixes(), "sharedfolder").unwrap().backend,
        "root"
    );
}

#[test]
fn a_folder_under_no_mount_is_refused() {
    let prefixes = vec![("shared".to_owned(), "shared".to_owned())];
    assert!(mount_of(&prefixes, "other/notes").is_err());
}

#[test]
fn mount_prefixes_follow_the_backend_entries() {
    let config: CascadeConfig = toml::from_str(
        r#"
        [backends.notes]
        type = "local"

        [backends.everything]
        type = "local"
        mount = "/"

        [backends.team]
        type = "p2p"
        mount = "shared/team/"
        "#,
    )
    .unwrap();
    let mut prefixes = mount_prefixes(&config).unwrap();
    prefixes.sort();
    assert_eq!(
        prefixes,
        [
            ("everything".to_owned(), String::new()),
            ("notes".to_owned(), "notes".to_owned()),
            ("team".to_owned(), "shared/team".to_owned()),
        ]
    );
}

#[test]
fn check_refuses_an_entry_the_daemon_could_not_run() {
    let config = |replicas: &str| -> CascadeConfig {
        toml::from_str(&format!("[backends.shared]\ntype = \"local\"\n{replicas}")).unwrap()
    };
    let path = std::env::temp_dir().join("vault");
    let entry = |name: &str, folder: &str| {
        format!("[[replica]]\nname = \"{name}\"\npath = {path:?}\nfolder = \"{folder}\"\n")
    };
    check(&config("")).unwrap();
    check(&config(&entry("vault", "shared/notes"))).unwrap();
    assert!(check(&config(&entry("vault", "other/notes"))).is_err());
    assert!(check(&config(&entry("../vault", "shared/notes"))).is_err());
    let twice = entry("vault", "shared/a") + &entry("vault", "shared/b");
    assert!(check(&config(&twice)).is_err());
}
