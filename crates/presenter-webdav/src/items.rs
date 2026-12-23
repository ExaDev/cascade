//! The items the server knows, found by id, by path or by parent without looking at any other item.
//!
//! A store holding a whole shared tree has hundreds of thousands of them, and every request asks about one path, so there is deliberately no way to walk them all.

use std::collections::{BTreeSet, HashMap};

use cascade_engine::types::{CacheState, ItemId, VfsItem};

/// [`VfsItem`]s indexed by id, path and parent. The indexes follow every insert and remove.
#[derive(Debug, Default)]
pub struct ItemStore {
    items: HashMap<String, VfsItem>,
    /// Ids by [`VfsItem::path`] without a leading `/`.
    paths: HashMap<String, BTreeSet<String>>,
    /// Ids by parent id.
    children: HashMap<String, BTreeSet<String>>,
}

fn path_key(path: &str) -> &str {
    path.strip_prefix('/').unwrap_or(path)
}

fn unindex(index: &mut HashMap<String, BTreeSet<String>>, key: &str, id: &str) {
    if let Some(ids) = index.get_mut(key) {
        ids.remove(id);
        if ids.is_empty() {
            index.remove(key);
        }
    }
}

impl ItemStore {
    /// Hold `item` under `key`, its id, replacing what was held there.
    ///
    /// A parent with the native id `/`, the root of a backend whose ids are paths, is held as the `<backend>:root` alias that top-level items are listed under.
    pub fn insert(&mut self, key: String, mut item: VfsItem) {
        self.remove(&key);
        if item.parent_id.native_id() == "/" {
            item.parent_id = ItemId(format!("{}:root", item.parent_id.backend_id()));
        }
        self.paths
            .entry(path_key(&item.path).to_owned())
            .or_default()
            .insert(key.clone());
        self.children
            .entry(item.parent_id.0.clone())
            .or_default()
            .insert(key.clone());
        self.items.insert(key, item);
    }

    /// Drop the item with id `key`.
    pub fn remove(&mut self, key: &str) -> Option<VfsItem> {
        let item = self.items.remove(key)?;
        unindex(&mut self.paths, path_key(&item.path), key);
        unindex(&mut self.children, &item.parent_id.0, key);
        Some(item)
    }

    /// The item with id `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&VfsItem> {
        self.items.get(key)
    }

    /// Whether an item with id `key` is held.
    #[must_use]
    pub fn contains_key(&self, key: &str) -> bool {
        self.items.contains_key(key)
    }

    /// An item whose path is `path`, with or without a leading `/`.
    #[must_use]
    pub fn at_path(&self, path: &str) -> Option<&VfsItem> {
        let id = self.paths.get(path_key(path))?.first()?;
        self.items.get(id)
    }

    /// The items whose parent has id `parent`.
    pub fn children(&self, parent: &str) -> impl Iterator<Item = &VfsItem> {
        self.children
            .get(parent)
            .into_iter()
            .flatten()
            .filter_map(|id| self.items.get(id))
    }

    /// Record what the cache holds of the item with id `key`.
    pub fn set_cache_state(&mut self, key: &str, state: CacheState) {
        if let Some(item) = self.items.get_mut(key) {
            item.cache_state = state;
        }
    }

    /// The backend ids the items belong to. This walks every item, so it is only for a server with no mount table to read them from.
    #[must_use]
    pub fn backend_ids(&self) -> BTreeSet<String> {
        self.items
            .keys()
            .filter_map(|id| id.split(':').next().map(str::to_owned))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cascade_engine::types::ItemId;

    fn item(id: &str, parent: &str, path: &str) -> VfsItem {
        VfsItem {
            id: ItemId(id.to_owned()),
            parent_id: ItemId(parent.to_owned()),
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            path: path.to_owned(),
            is_dir: false,
            size: None,
            mod_time: None,
            cache_state: CacheState::Online,
            mime_type: None,
        }
    }

    /// An item replaced under its id, or removed, is no longer found by its old path or parent.
    #[test]
    fn the_indexes_follow_inserts_and_removals() {
        let mut store = ItemStore::default();
        store.insert("b:a".into(), item("b:a", "b:root", "m/a"));
        store.insert("b:b".into(), item("b:b", "b:root", "m/b"));
        store.insert("b:a".into(), item("b:a", "b:dir", "m/dir/a"));

        assert!(store.at_path("m/a").is_none());
        assert_eq!(
            store.at_path("/m/dir/a").map(|i| i.id.0.as_str()),
            Some("b:a")
        );
        let under =
            |parent| -> Vec<&str> { store.children(parent).map(|i| i.id.0.as_str()).collect() };
        assert_eq!(under("b:root"), ["b:b"]);
        assert_eq!(under("b:dir"), ["b:a"]);

        store.remove("b:a");
        assert!(store.at_path("m/dir/a").is_none());
        assert_eq!(store.children("b:dir").count(), 0);
        assert_eq!(store.paths.len(), 1);
        assert_eq!(store.children.len(), 1);
    }
}
