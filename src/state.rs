//! What every door of the program shares.

use std::sync::Arc;

use diverge_sdk::container_proxy::inside::Client;
use tokio::sync::OnceCell;

use crate::civilization::Civilization;

/// The container's own: its client of the proxy beside it, the
/// civilization it asks, and whether it is registered.
#[derive(Default)]
pub struct State {
    /// The proxy, as one client.
    pub client: Client,
    /// The registry, asked where the civilization cannot say what an
    /// image says of itself.
    pub http: reqwest::Client,
    /// The civilization.
    pub civilization: Civilization,
    /// Set once, by the registration.
    pub registered: OnceCell<()>,
}

/// The state, shared.
pub type Shared = Arc<State>;
