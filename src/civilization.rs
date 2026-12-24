//! The civilization, as the tool reaches it: one connection, kept, and
//! what is asked of it. Its version needs no grant; each `get` needs
//! the one [`register`](crate::register) declares for it.

use diverge_sdk::civilization::endpoints::accounts::Reference;
use diverge_sdk::civilization::endpoints::{accounts, agents, images, info, tools};
use diverge_sdk::civilization::reference;
use diverge_sdk::container_proxy::inside::Client;
use diverge_sdk::shared::containers::info::Document;
use diverge_sdk::shared::containers::request::Image;
use diverge_sdk::shared::mcp::attestation::AccountAgent;
use diverge_sdk::wire::client::handle::Handle;
use serde_json::Value;
use tokio::sync::Mutex;

/// What a `get` answered, said as the tool answers it: the thing, as
/// JSON; or why there is none.
fn found<T: serde::Serialize>(what: &str, answered: Result<Option<T>, String>) -> Result<Value, String> {
    match answered? {
        Some(found) => serde_json::to_value(found).map_err(|error| format!("the civilization's answer could not be read: {error}")),
        None => Err(format!("there is no such {what}")),
    }
}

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

    /// The version of Diverge the civilization runs.
    pub async fn version(&self, client: &Client) -> Result<String, String> {
        let handle = self.handle(client).await?;
        match info::client::execute::execute(&handle, &info::client::request::Frame::default()).await {
            Ok(info::server::response::Frame::Info(info)) => Ok(info.version),
            Ok(info::server::response::Frame::Forbidden) => Err("the civilization does not let the tool ask its version".to_string()),
            Ok(info::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        }
    }

    /// One agent of the civilization's, as its `agents get` answers it.
    pub async fn agent(&self, client: &Client, agent: reference::Agent) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let answered = match agents::get::client::execute::execute(&handle, &agents::get::client::request::Frame { agent, relay: None }).await {
            Ok(agents::get::server::response::Frame::Found(item)) => Ok(Some(item)),
            Ok(agents::get::server::response::Frame::NotFound) => Ok(None),
            Ok(agents::get::server::response::Frame::Forbidden) => Err(FORBIDDEN.to_string()),
            Ok(agents::get::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        };
        found("agent", answered)
    }

    /// One tool of the civilization's, as its `tools get` answers it,
    /// without its template's arguments: those may carry a credential,
    /// and are never asked for.
    pub async fn tool(&self, client: &Client, tool: reference::Tool) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let answered = match tools::get::client::execute::execute(&handle, &tools::get::client::request::Frame { tool, arguments: false, relay: None }).await {
            Ok(tools::get::server::response::Frame::Found(listed)) => Ok(Some(listed)),
            Ok(tools::get::server::response::Frame::NotFound) => Ok(None),
            Ok(tools::get::server::response::Frame::Forbidden) => Err(FORBIDDEN.to_string()),
            Ok(tools::get::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        };
        found("tool", answered)
    }

    /// One agent an account holds on the civilization, as its
    /// `accounts agents get` answers it.
    pub async fn account_agent(&self, client: &Client, account: Reference, agent: AccountAgent) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let request = accounts::agents::get::client::request::Frame { account: Some(account), agent, relay: None };
        let answered = match accounts::agents::get::client::execute::execute(&handle, &request).await {
            Ok(accounts::agents::get::server::response::Frame::Found(agent)) => Ok(Some(agent)),
            Ok(accounts::agents::get::server::response::Frame::NotFound) => Ok(None),
            Ok(accounts::agents::get::server::response::Frame::Forbidden) => Err(FORBIDDEN.to_string()),
            Ok(accounts::agents::get::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        };
        found("agent of that account's", answered)
    }

    /// One agent template, as `agents templates get` answers it: with
    /// its arguments where `arguments` is true.
    pub async fn agent_template(&self, client: &Client, id: String, arguments: bool) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let request = agents::templates::get::client::request::Frame { id, arguments, relay: None };
        let answered = match agents::templates::get::client::execute::execute(&handle, &request).await {
            Ok(agents::templates::get::server::response::Frame::Found(listed)) => Ok(Some(listed)),
            Ok(agents::templates::get::server::response::Frame::NotFound) => Ok(None),
            Ok(agents::templates::get::server::response::Frame::Forbidden) => Err(FORBIDDEN.to_string()),
            Ok(agents::templates::get::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        };
        found("agent template", answered)
    }

    /// One tool template, as `tools templates get` answers it: with its
    /// arguments where `arguments` is true.
    pub async fn tool_template(&self, client: &Client, id: String, arguments: bool) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let request = tools::templates::get::client::request::Frame { id, arguments, relay: None };
        let answered = match tools::templates::get::client::execute::execute(&handle, &request).await {
            Ok(tools::templates::get::server::response::Frame::Found(listed)) => Ok(Some(listed)),
            Ok(tools::templates::get::server::response::Frame::NotFound) => Ok(None),
            Ok(tools::templates::get::server::response::Frame::Forbidden) => Err(FORBIDDEN.to_string()),
            Ok(tools::templates::get::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        };
        found("tool template", answered)
    }

    /// What `image` says of itself, as the civilization reads it from a
    /// source that has it: its `DIVERGE.md`, or `None` where it ships
    /// none; or why the civilization could not read it.
    pub async fn document(&self, client: &Client, image: Image) -> Result<Option<Document>, String> {
        let handle = self.handle(client).await?;
        let request = images::read::client::request::Frame { image, platforms: None, ignore: Vec::new(), relay: None };
        let held = match images::read::client::execute::execute(&handle, &request).await {
            Ok(held) => held,
            Err(images::read::client::execute::ExecuteError::NotFound) => return Err("the civilization found no source that has the image".to_string()),
            Err(images::read::client::execute::ExecuteError::Forbidden) => return Err(FORBIDDEN.to_string()),
            Err(images::read::client::execute::ExecuteError::Civilization(error)) => return Err(error.0.to_string()),
            Err(error) => return Err(self.lost(error).await),
        };
        // The document is asked from the first source that has the image,
        // and the looking is then ended.
        let answered = held.info().await;
        let _ = held.cancel().await;
        held.wait().await;
        answered.map_err(|error| format!("the civilization could not read the image's DIVERGE.md: {error}"))
    }

    /// A connection found gone, forgotten, so the next ask dials again;
    /// and what the ask that found it answers.
    async fn lost(&self, error: impl std::fmt::Display) -> String {
        *self.handle.lock().await = None;
        format!("the civilization could not be asked: {error}")
    }
}

/// What a `get` the civilization refused answers. The tool asks for every
/// grant it uses, so a refusal is a civilization that has not given them.
const FORBIDDEN: &str = "the civilization does not let this tool look it up";
