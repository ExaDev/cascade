//! The volumes of a [`LocalCasLeaseStore`], as layers of extents in `manifests/`.
//!
//! A commit stores the extents that it writes, and names the layer below by its digest. It takes the layers below into its own until the next one has at least twice as many extents. A volume of `n` extents thus has at most `log2(n) + 1` layers, and `n` commits that write one new extent each store at most `n * (log2(n) + 1)` extents. Extents that later writes hide are dropped, so commits of the same range store that range alone.
//!
//! No layer is ever removed: a root stays readable for whoever holds it, and the store does not know who does.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fabric_schema::lease::Digest32;
use fabric_traits::{FabricError, FabricResult};
use minicbor::{Decode, Encode};

use crate::{LocalCasLeaseStore, encode_hex, write_file_durable};

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
pub struct ExtentRef {
    #[n(1)]
    pub offset: u64,
    #[n(2)]
    pub chunk_digest: Digest32,
    #[n(3)]
    pub len: u32,
}

impl ExtentRef {
    pub fn end(&self) -> u64 {
        self.offset.saturating_add(u64::from(self.len))
    }
}

/// One layer of a volume. Its extents hide those of the layers below, and later ones hide earlier ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
pub struct VolumeManifest {
    /// The length of the volume with the layers below.
    #[n(1)]
    pub total_len: u64,
    #[n(2)]
    pub extents: Vec<ExtentRef>,
    /// Absent from the lowest layer, and from every manifest that was written before volumes had layers.
    #[n(3)]
    below: Option<LayerRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct LayerRef {
    #[n(1)]
    digest: Digest32,
    /// How many extents the layer has, which decides whether a commit has to read it.
    #[n(2)]
    extents: u64,
}

impl VolumeManifest {
    const fn count(&self) -> u64 {
        self.extents.len() as u64
    }

    /// Puts the extents of this layer over those of `below`, and goes on above what is below that.
    fn absorb(&mut self, below: Self) {
        self.total_len = self.total_len.max(below.total_len);
        let above = std::mem::replace(&mut self.extents, below.extents);
        self.extents.extend(above);
        self.below = below.below;
    }

    /// Drops the extents that later ones hide in full.
    fn drop_hidden(&mut self) {
        let mut covered = Ranges::default();
        let mut visible: Vec<ExtentRef> = Vec::new();
        for extent in std::mem::take(&mut self.extents).into_iter().rev() {
            if covered.add(extent.offset, extent.end()) {
                visible.push(extent);
            }
        }
        visible.reverse();
        self.extents = visible;
    }
}

/// A set of bytes, as the end of each range by its start. No two ranges touch.
#[derive(Default)]
struct Ranges(BTreeMap<u64, u64>);

impl Ranges {
    /// Adds `start..end`, and says whether any of it is new.
    fn add(&mut self, mut start: u64, mut end: u64) -> bool {
        if let Some((_, &reached)) = self.0.range(..=start).next_back()
            && reached >= end
        {
            return false;
        }
        while let Some((&other_start, &other_end)) = self.0.range(..=end).next_back()
            && other_end >= start
        {
            start = start.min(other_start);
            end = end.max(other_end);
            self.0.remove(&other_start);
        }
        self.0.insert(start, end);
        true
    }
}

impl LocalCasLeaseStore {
    fn manifest_path(&self, root: Digest32) -> PathBuf {
        self.root_dir
            .join("manifests")
            .join(format!("{}.cbor", encode_hex(&root.0)))
    }

    pub(crate) fn store_manifest(&self, manifest: &VolumeManifest) -> FabricResult<Digest32> {
        let bytes = minicbor::to_vec(manifest)
            .map_err(|e| FabricError::Transport(format!("encode manifest: {e}")))?;
        let digest = Digest32(*blake3::hash(&bytes).as_bytes());
        if !self.manifest_path(digest).exists() {
            let name = format!("{}.cbor", encode_hex(&digest.0));
            write_file_durable(&self.root_dir.join("manifests"), &name, &bytes)?;
        }
        Ok(digest)
    }

    /// A layer that a volume names, so that it is an error if the store does not have it.
    fn layer(&self, digest: Digest32) -> FabricResult<VolumeManifest> {
        let bytes = fs::read(self.manifest_path(digest))
            .map_err(|e| FabricError::NotFound(format!("read manifest: {e}")))?;
        minicbor::decode(&bytes)
            .map_err(|e| FabricError::Transport(format!("decode manifest: {e}")))
    }

    /// The top layer of the volume `root`. A root that the store does not have is an empty volume.
    fn top_layer(&self, root: Digest32) -> FabricResult<VolumeManifest> {
        if self.manifest_path(root).exists() {
            self.layer(root)
        } else {
            Ok(VolumeManifest::default())
        }
    }

    /// The volume `root` as one layer.
    pub(crate) fn volume(&self, root: Digest32) -> FabricResult<VolumeManifest> {
        let mut volume = self.top_layer(root)?;
        while let Some(below) = &volume.below {
            volume.absorb(self.layer(below.digest)?);
        }
        volume.drop_hidden();
        Ok(volume)
    }

    /// Stores what the volume `root` becomes when `written` is written to it, in this order, and returns the new root.
    pub(crate) fn commit_layer(
        &self,
        root: Digest32,
        written: Vec<ExtentRef>,
    ) -> FabricResult<Digest32> {
        if written.is_empty() {
            return self.copy_volume(root);
        }
        let previous = self.top_layer(root)?;
        let mut layer = VolumeManifest {
            total_len: written
                .iter()
                .map(ExtentRef::end)
                .fold(previous.total_len, u64::max),
            extents: written,
            below: (!previous.extents.is_empty()).then(|| LayerRef {
                digest: root,
                extents: previous.count(),
            }),
        };
        layer.drop_hidden();
        while let Some(below) = &layer.below
            && below.extents < layer.count().saturating_mul(2)
        {
            layer.absorb(self.layer(below.digest)?);
            layer.drop_hidden();
        }
        self.store_manifest(&layer)
    }

    /// A root for the content of the volume `root`. Layers do not change, so both share theirs.
    pub(crate) fn copy_volume(&self, root: Digest32) -> FabricResult<Digest32> {
        self.store_manifest(&self.top_layer(root)?)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use fabric_schema::clock::LeaseTimingPolicy;
    use tempfile::TempDir;

    use super::*;

    fn store() -> (LocalCasLeaseStore, TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let store = LocalCasLeaseStore::open(dir.path(), LeaseTimingPolicy::default()).unwrap();
        (store, dir)
    }

    fn extent(offset: u64, len: u32, tag: u8) -> ExtentRef {
        ExtentRef {
            offset,
            chunk_digest: Digest32([tag; 32]),
            len,
        }
    }

    fn layer(extents: &[ExtentRef]) -> VolumeManifest {
        VolumeManifest {
            total_len: 0,
            extents: extents.to_vec(),
            below: None,
        }
    }

    #[test]
    fn an_extent_is_dropped_only_when_later_ones_hide_all_of_it() {
        let hidden_by_two = extent(10, 10, 1);
        let start_shows = extent(29, 11, 2);
        let end_shows = extent(50, 11, 3);
        let above = [
            extent(15, 5, 4),
            extent(5, 10, 5),
            extent(30, 10, 6),
            extent(50, 10, 7),
        ];
        let mut volume = layer(&[hidden_by_two, start_shows.clone(), end_shows.clone()]);
        volume.extents.extend(above.clone());
        volume.drop_hidden();

        let mut left = vec![start_shows, end_shows];
        left.extend(above);
        assert_eq!(volume.extents, left);
    }

    #[test]
    fn every_layer_has_twice_the_extents_of_the_one_above() {
        let (store, _dir) = store();
        let mut root = Digest32([0; 32]);
        for commit in 0_u8..40 {
            // Commits of several sizes.
            let written = (0..=u64::from(commit % 5))
                .map(|n| extent(u64::from(commit) * 100 + n * 10, 10, commit))
                .collect();
            root = store.commit_layer(root, written).unwrap();
            let mut top = store.layer(root).unwrap();
            while let Some(below) = &top.below {
                let next = store.layer(below.digest).unwrap();
                assert_eq!(below.extents, next.count());
                assert!(next.count() >= 2 * top.count());
                top = next;
            }
        }
    }

    /// What [`VolumeManifest`] was before volumes had layers.
    #[derive(Encode)]
    #[cbor(map)]
    struct FlatManifest {
        #[n(1)]
        total_len: u64,
        #[n(2)]
        extents: Vec<ExtentRef>,
    }

    #[test]
    fn a_volume_from_before_there_were_layers_is_read_and_written() {
        let (store, _dir) = store();
        let old = [extent(0, 10, 1), extent(0, 10, 2), extent(10, 10, 3)];
        let bytes = minicbor::to_vec(FlatManifest {
            total_len: 20,
            extents: old.to_vec(),
        })
        .unwrap();
        let root = Digest32(*blake3::hash(&bytes).as_bytes());
        fs::write(store.manifest_path(root), bytes).unwrap();

        assert_eq!(store.copy_volume(root).unwrap(), root);
        assert_eq!(store.commit_layer(root, Vec::new()).unwrap(), root);
        let next = store.commit_layer(root, vec![extent(20, 5, 4)]).unwrap();
        let volume = store.volume(next).unwrap();
        assert_eq!(volume.total_len, 25);
        assert_eq!(
            volume.extents,
            [extent(0, 10, 2), extent(10, 10, 3), extent(20, 5, 4)]
        );
    }

    #[test]
    fn a_volume_without_one_of_its_layers_is_an_error_and_not_empty() {
        let (store, _dir) = store();
        let written = (0..4).map(|n| extent(n * 10, 10, 1)).collect();
        let below = store.commit_layer(Digest32([0; 32]), written).unwrap();
        let root = store.commit_layer(below, vec![extent(0, 10, 2)]).unwrap();
        fs::remove_file(store.manifest_path(below)).unwrap();
        assert!(matches!(store.volume(root), Err(FabricError::NotFound(_))));
    }
}
