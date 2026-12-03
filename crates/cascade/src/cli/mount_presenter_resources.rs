//! Teardown of everything one presenter attempt started; split out of
//! `mount.rs` to keep that file under the source-length cap.

use std::sync::Arc;

use cascade_engine::engine::NativeEngine;

/// Resources held by a running presenter attempt.
///
/// When a mount strategy fails, [`PresenterResources::shutdown`] must be
/// called to stop every component that was started during the attempt
/// (sync task, presenter, engine background tasks).  This prevents leaked
/// tasks from an earlier attempt surviving into the next fallback.
pub(super) struct PresenterResources {
    /// The engine instance (dropped last so cancel signals reach tasks). Held as
    /// an `Arc` so the management-plane dispatcher wired into the P2P backend at
    /// startup ([`NativeEngine::wire_manage_dispatch`]) can share ownership.
    pub(super) engine: Arc<NativeEngine>,
    /// Join handle for the cache-manager background task.
    pub(super) engine_handle: cascade_engine::engine::EngineHandle,
    /// Join handle for the sync runner task.
    pub(super) sync_handle: tokio::task::JoinHandle<()>,
}

impl PresenterResources {
    /// Shut down all components in reverse start order: abort the sync runner,
    /// signal the engine to cancel, which quiesces the cache-manager task, then
    /// close every backend and wait for its tasks to end.
    pub(super) async fn shutdown(self) {
        self.sync_handle.abort();
        self.engine.shutdown();
        // Abort the cache-manager task immediately rather than waiting up to a
        // full sweep interval for it to observe the cancel flag `shutdown` set.
        self.engine_handle.abort();
        drop(self.engine_handle);
        // Close every backend so its background tasks have released its
        // files before the next presenter attempt or the process exit reopens
        // or removes them.
        if let Err(e) = self.engine.close_backends().await {
            tracing::warn!(error = %e, "a backend failed to close cleanly");
        }
        // `engine` is dropped here, releasing the VFS tree and cancel token.
    }
}
