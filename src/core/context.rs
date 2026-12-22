use std::sync::{Arc, OnceLock};

use libcore::{
    facade::{CoreFacade, IptvFacade},
    services::{
        CatalogService, FavoritesService, GuideService, LoadOutcome, PlaybackController,
        RecentsService,
    },
};
use tokio::runtime::{Handle, Runtime};

/// Application-wide services, initialised once before QML loads.
/// Also provides access to tokio runtime and the application wide
/// access to the core library entrypoint. Note that the application
/// context is a singleton
pub struct AppContext {
    facade: Arc<IptvFacade>,
    runtime: Runtime,
}

impl AppContext {
    pub fn new(facade: Arc<IptvFacade>, runtime: Runtime) -> Self {
        Self { facade, runtime }
    }

    // ── Core services ────────────────────────────────────────────
    pub fn catalog(&self) -> Arc<dyn CatalogService> {
        self.facade.get_catalog_service()
    }

    /// Program guide service handle.
    pub fn guide(&self) -> Arc<dyn GuideService> {
        self.facade.get_guide_service()
    }

    /// Whether the channel has at least one guide source.
    pub fn has_guide(&self, channel_id: &str) -> bool {
        self.guide()
            .get_guides_by_channel(channel_id)
            .iter()
            .any(|guide| !guide.sources.is_empty())
    }

    /// Favorites service handle.
    pub fn favorites(&self) -> Arc<dyn FavoritesService> {
        self.facade.get_favorites_service()
    }

    /// Recents service handle.
    pub fn recents(&self) -> Arc<dyn RecentsService> {
        self.facade.get_recents_service()
    }

    pub fn playback(&self) -> Arc<dyn PlaybackController> {
        self.facade.get_playback_controller()
    }

    // ── Async helpers ────────────────────────────────────────────
    /// Spawn async work on the tokio worker pool.
    pub fn spawn<F>(&self, future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        self.runtime.spawn(future);
    }

    /// Run blocking work on the tokio blocking pool.
    pub fn spawn_blocking<F, R>(&self, f: F) -> tokio::task::JoinHandle<R>
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        self.runtime.spawn_blocking(f)
    }

    /// A cheap clone of the runtime handle, for APIs that need one.
    pub fn handle(&self) -> Handle {
        self.runtime.handle().clone()
    }

    /// Load the catalog, preferring a fresh cache and falling back to the
    /// network when the cache is missing or stale.
    pub fn load(&self) -> anyhow::Result<LoadOutcome> {
        self.facade.get_catalog_service().load()
    }

    /// Force a catalog refresh from the network.
    ///
    /// Kept for a future manual refresh action; startup uses [`Self::load`].
    #[allow(dead_code)]
    pub fn refresh(&self) -> anyhow::Result<()> {
        self.facade.get_catalog_service().refresh()
    }
}

static CONTEXT: OnceLock<AppContext> = OnceLock::new();

/// Initialise the global context. Must run before QML loads.
pub fn init(facade: Arc<IptvFacade>, runtime: Runtime) {
    CONTEXT
        .set(AppContext::new(facade, runtime))
        .ok()
        .expect("AppContext already initialised");
}

/// Access the global context.
pub fn get() -> &'static AppContext {
    CONTEXT
        .get()
        .expect("context::init must run before QML loads")
}
