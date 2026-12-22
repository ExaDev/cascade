//! Wake-ups for watchers of state the engine updates from its own loops.
//!
//! A source that changes (the sync runner's change feed, a composite backend's placement passes) calls [`Observers::notify`] after each update, and a watcher that wants to wait for the next one registers a listener with [`Observers::add`]. The engine core is runtime-neutral, so a listener is a plain callback: the watcher decides how it wakes, such as sending on a channel of its own.

use std::sync::{Arc, Mutex, Weak};

/// What a watcher runs when its source has something new.
pub type Listener = dyn Fn() + Send + Sync;

/// The listeners of one source. A listener is held weakly, so a watcher that stops listening drops its `Arc` and the source forgets it on the next notification.
#[derive(Default)]
pub struct Observers {
    listeners: Mutex<Vec<Weak<Listener>>>,
}

impl Observers {
    /// Run `listener` on every notification for as long as the caller keeps the `Arc` alive.
    pub fn add(&self, listener: &Arc<Listener>) {
        self.lock().push(Arc::downgrade(listener));
    }

    /// Run every live listener, forgetting those whose watcher has gone.
    pub fn notify(&self) {
        // Listeners are called outside the lock, since one may call back into the source.
        let live: Vec<Arc<Listener>> = {
            let mut listeners = self.lock();
            listeners.retain(|listener| listener.strong_count() > 0);
            listeners.iter().filter_map(Weak::upgrade).collect()
        };
        for listener in live {
            listener();
        }
    }

    /// How many listeners are registered, dead ones not yet forgotten included.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    /// Whether no listener is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Weak<Listener>>> {
        self.listeners
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl std::fmt::Debug for Observers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Observers")
            .field("registered", &self.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_listener_runs_on_each_notification_and_is_forgotten_once_dropped() {
        let observers = Observers::default();
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let listener: Arc<Listener> = Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        observers.add(&listener);
        observers.notify();
        observers.notify();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        drop(listener);
        observers.notify();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert!(observers.is_empty());
    }

    #[test]
    fn a_listener_may_call_back_into_its_source() {
        let observers = Arc::new(Observers::default());
        let again = Arc::clone(&observers);
        let listener: Arc<Listener> = Arc::new(move || {
            let _ = again.len();
        });
        observers.add(&listener);
        observers.notify();
    }
}
