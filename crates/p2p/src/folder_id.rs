//! The one mapping between a P2P backend's operator-facing name and its canonical BEP folder id.
//!
//! The folder id is also the P2P backend's instance id, so it is what the engine registers the backend under in the state database. Every consumer that turns a name into a folder id, or a registered id back into a name, goes through these two functions so the prefix is applied exactly once.

/// The prefix that turns a P2P backend's name into its folder id.
const FOLDER_ID_PREFIX: &str = "p2p-";

/// The canonical BEP folder id of the P2P backend named `name`.
///
/// The prefix is applied unconditionally: a backend named `p2p` has the folder id `p2p-p2p`, and one named `p2p-x` has `p2p-p2p-x`, so every name maps to a distinct id and [`name_of_folder_id`] inverts it.
#[must_use]
pub fn folder_id_for(name: &str) -> String {
    format!("{FOLDER_ID_PREFIX}{name}")
}

/// The operator-facing name of the P2P backend whose folder id is `folder_id`, or `None` when `folder_id` is not one [`folder_id_for`] can produce. Strips the prefix once, so it is the exact inverse of [`folder_id_for`].
#[must_use]
pub fn name_of_folder_id(folder_id: &str) -> Option<&str> {
    folder_id.strip_prefix(FOLDER_ID_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prefix_is_applied_once_and_inverted_once() {
        for name in ["shared", "p2p", "p2p-shared", "p2p-p2p", ""] {
            let id = folder_id_for(name);
            assert_eq!(id, format!("p2p-{name}"));
            assert_eq!(name_of_folder_id(&id), Some(name), "round trip of `{name}`");
        }
    }

    #[test]
    fn an_id_without_the_prefix_names_no_p2p_backend() {
        assert_eq!(name_of_folder_id("shared"), None);
        assert_eq!(name_of_folder_id("p2p"), None);
    }
}
