//! The civilization, as the tool reaches it: one connection, kept, and
//! what is asked of it. Nothing asked here needs a grant.

use diverge_sdk::civilization::endpoints::info;
use diverge_sdk::container_proxy::inside::Client;
use diverge_sdk::wire::client::handle::Handle;
use tokio::sync::Mutex;

/// The connection to the civilization: dialled on first use, and again
/// when an ask finds it gone.
#[derive(Default)]
pub struct Civilization {
    handle: Mutex<Option<Handle>>,
}

impl Civilization {
    /// The connection held, or a new one dialled.
    async fn handle(&self, client: &Client) -> Result<Handle, String> {
        let mut held = self.handle.lock().await;
        if let Some(handle) = held.as_ref() {
            return Ok(handle.clone());
        }
        let handle = client.civilization().await.map_err(|error| format!("the civilization could not be reached: {error}"))?;
        *held = Some(handle.clone());
        Ok(handle)
    }

    /// The version of Diverge the civilization runs. A connection found
    /// gone is forgotten, so the next ask dials again.
    pub async fn version(&self, client: &Client) -> Result<String, String> {
        let handle = self.handle(client).await?;
        match info::client::execute::execute(&handle, &info::client::request::Frame::default()).await {
            Ok(info::server::response::Frame::Info(info)) => Ok(info.version),
            Ok(info::server::response::Frame::Forbidden) => Err("the civilization does not let the tool ask its version".to_string()),
            Ok(info::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => {
                *self.handle.lock().await = None;
                Err(format!("the civilization could not be asked: {error}"))
            }
        }
    }
}
