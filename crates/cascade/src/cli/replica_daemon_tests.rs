use super::*;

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
