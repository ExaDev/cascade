//! Which backing file the kernel reads for each open node.

use std::collections::{BTreeMap, BTreeSet};

/// The backing files registered with the kernel, one for each node that is open for passthrough.
///
/// The kernel refuses an open whose backing file is not the one that the other opens of the node use, so they share one registration `B`, which is dropped with the last of their handles.
#[derive(Debug)]
pub struct Backings<B> {
    by_node: BTreeMap<u64, (B, BTreeSet<u64>)>,
}

impl<B> Backings<B> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            by_node: BTreeMap::new(),
        }
    }

    /// The registration for a new `handle` on the node `ino`, made by `register` when the node has none.
    ///
    /// # Errors
    /// Returns the error of `register`; the handle is then not recorded.
    pub fn acquire<E>(
        &mut self,
        ino: u64,
        handle: u64,
        register: impl FnOnce() -> Result<B, E>,
    ) -> Result<&B, E> {
        use std::collections::btree_map::Entry;
        let (backing, handles) = match self.by_node.entry(ino) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert((register()?, BTreeSet::new())),
        };
        handles.insert(handle);
        Ok(backing)
    }

    /// Forget a handle that the kernel released, whether or not it used a backing file.
    pub fn release(&mut self, ino: u64, handle: u64) {
        let last = self.by_node.get_mut(&ino).is_some_and(|(_, handles)| {
            handles.remove(&handle);
            handles.is_empty()
        });
        if last {
            self.by_node.remove(&ino);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn opens_of_a_node_share_one_registration_until_the_last_release() {
        let mut backings = Backings::new();
        let first = Rc::new(1);
        let acquire = |backings: &mut Backings<Rc<u32>>, handle, new: &Rc<u32>| {
            let got = backings.acquire(7, handle, || Ok::<_, ()>(Rc::clone(new)));
            **got.unwrap()
        };
        assert_eq!(acquire(&mut backings, 10, &first), 1);
        let second = acquire(&mut backings, 11, &Rc::new(2));
        assert_eq!(second, 1, "a second backing file is refused");

        backings.release(7, 10);
        // A handle that the daemon served leaves the others alone.
        backings.release(7, 99);
        assert_eq!(Rc::strong_count(&first), 2);
        backings.release(7, 11);
        assert_eq!(Rc::strong_count(&first), 1);
        assert_eq!(acquire(&mut backings, 12, &Rc::new(3)), 3);
    }

    #[test]
    fn a_refused_registration_leaves_no_trace() {
        let mut backings = Backings::<u32>::new();
        assert_eq!(backings.acquire(7, 10, || Err("denied")), Err("denied"));
        assert!(backings.by_node.is_empty());
    }
}
