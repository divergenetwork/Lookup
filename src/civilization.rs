//! The civilization, as the tool reaches it: one connection, kept, and
//! what is asked of it. Each request says why it is made, for the
//! authorizer that decides it.

use diverge_sdk::civilization::endpoints::{agents, images, info, tools};
use diverge_sdk::civilization::reference;
use diverge_sdk::container_proxy::inside::Client;
use diverge_sdk::shared::containers::info::Document;
use diverge_sdk::shared::containers::request::Image;
use diverge_sdk::wire::client::handle::Handle;
use serde_json::Value;
use tokio::sync::Mutex;

/// Why each request is made, for the authorizer: an agent asked.
const VERSION: &str = "Telling an agent that has this Lookup which version of Diverge its civilization runs, as it asked";
const AGENT: &str = "Looking up an agent for an agent that has this Lookup, as it asked";
const TOOL: &str = "Looking up a tool for an agent that has this Lookup, as it asked";
const AGENT_TEMPLATE: &str = "Looking up an agent template, without its arguments, for an agent that has this Lookup, as it asked";
const AGENT_TEMPLATE_ARGUMENTS: &str = "Reading an agent template's arguments for an agent that has this Lookup, as it asked";
const TOOL_TEMPLATE: &str = "Looking up a tool template, without its arguments, for an agent that has this Lookup, as it asked";
const TOOL_TEMPLATE_ARGUMENTS: &str = "Reading a tool template's arguments for an agent that has this Lookup, as it asked";
const IMAGE: &str = "Reading what an image says of itself for an agent that has this Lookup, as it asked";

/// A request the authorizer refused: what it was for, and what was said
/// of it, if anything was.
fn unauthorized(what: &str, why: Option<String>) -> String {
    let why = why.map(|why| format!(": {why}")).unwrap_or_default();
    format!("Lookup is not authorized to {what}{why}")
}

/// A request the authorizer gave no answer to, and why.
fn unanswered(what: &str, why: &str) -> String {
    format!("whether Lookup may {what} could not be asked of its authorizer: {why}")
}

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
        match info::client::execute::execute(&handle, &info::client::request::Frame { justification: Some(VERSION.to_string()), relay: None }).await {
            Ok(info::server::response::Frame::Info(info)) => Ok(info.version),
            Ok(info::server::response::Frame::Unauthorized) => Err(unauthorized("ask the civilization's version", None)),
            Ok(info::server::response::Frame::UnauthorizedWithMessage(why)) => Err(unauthorized("ask the civilization's version", Some(why))),
            Ok(info::server::response::Frame::UnauthorizedWithError(error)) => Err(unanswered("ask the civilization's version", &error.0.to_string())),
            Ok(info::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        }
    }

    /// One agent of the civilization's, as its `agents get` answers it.
    pub async fn agent(&self, client: &Client, agent: reference::Agent) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let answered = match agents::get::client::execute::execute(&handle, &agents::get::client::request::Frame { agent, justification: Some(AGENT.to_string()), relay: None }).await {
            Ok(agents::get::server::response::Frame::Found(item)) => Ok(Some(item)),
            Ok(agents::get::server::response::Frame::NotFound) => Ok(None),
            Ok(agents::get::server::response::Frame::Unauthorized) => Err(unauthorized("read an agent", None)),
            Ok(agents::get::server::response::Frame::UnauthorizedWithMessage(why)) => Err(unauthorized("read an agent", Some(why))),
            Ok(agents::get::server::response::Frame::UnauthorizedWithError(error)) => Err(unanswered("read an agent", &error.0.to_string())),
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
        let answered = match tools::get::client::execute::execute(&handle, &tools::get::client::request::Frame { tool, arguments: false, justification: Some(TOOL.to_string()), relay: None }).await {
            Ok(tools::get::server::response::Frame::Found(listed)) => Ok(Some(listed)),
            Ok(tools::get::server::response::Frame::NotFound) => Ok(None),
            Ok(tools::get::server::response::Frame::Unauthorized) => Err(unauthorized("read a tool", None)),
            Ok(tools::get::server::response::Frame::UnauthorizedWithMessage(why)) => Err(unauthorized("read a tool", Some(why))),
            Ok(tools::get::server::response::Frame::UnauthorizedWithError(error)) => Err(unanswered("read a tool", &error.0.to_string())),
            Ok(tools::get::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        };
        found("tool", answered)
    }

    /// One agent template, as `agents templates get` answers it: with
    /// its arguments where `arguments` is true.
    pub async fn agent_template(&self, client: &Client, id: String, arguments: bool) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let (what, why) = if arguments { ("read an agent template's arguments", AGENT_TEMPLATE_ARGUMENTS) } else { ("read an agent template", AGENT_TEMPLATE) };
        let request = agents::templates::get::client::request::Frame { id, arguments, justification: Some(why.to_string()), relay: None };
        let answered = match agents::templates::get::client::execute::execute(&handle, &request).await {
            Ok(agents::templates::get::server::response::Frame::Found(listed)) => Ok(Some(listed)),
            Ok(agents::templates::get::server::response::Frame::NotFound) => Ok(None),
            Ok(agents::templates::get::server::response::Frame::Unauthorized) => Err(unauthorized(what, None)),
            Ok(agents::templates::get::server::response::Frame::UnauthorizedWithMessage(why)) => Err(unauthorized(what, Some(why))),
            Ok(agents::templates::get::server::response::Frame::UnauthorizedWithError(error)) => Err(unanswered(what, &error.0.to_string())),
            Ok(agents::templates::get::server::response::Frame::Error(error)) => Err(error.0.to_string()),
            Err(error) => Err(self.lost(error).await),
        };
        found("agent template", answered)
    }

    /// One tool template, as `tools templates get` answers it: with its
    /// arguments where `arguments` is true.
    pub async fn tool_template(&self, client: &Client, id: String, arguments: bool) -> Result<Value, String> {
        let handle = self.handle(client).await?;
        let (what, why) = if arguments { ("read a tool template's arguments", TOOL_TEMPLATE_ARGUMENTS) } else { ("read a tool template", TOOL_TEMPLATE) };
        let request = tools::templates::get::client::request::Frame { id, arguments, justification: Some(why.to_string()), relay: None };
        let answered = match tools::templates::get::client::execute::execute(&handle, &request).await {
            Ok(tools::templates::get::server::response::Frame::Found(listed)) => Ok(Some(listed)),
            Ok(tools::templates::get::server::response::Frame::NotFound) => Ok(None),
            Ok(tools::templates::get::server::response::Frame::Unauthorized) => Err(unauthorized(what, None)),
            Ok(tools::templates::get::server::response::Frame::UnauthorizedWithMessage(why)) => Err(unauthorized(what, Some(why))),
            Ok(tools::templates::get::server::response::Frame::UnauthorizedWithError(error)) => Err(unanswered(what, &error.0.to_string())),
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
        let request = images::read::client::request::Frame { image, platforms: None, ignore: Vec::new(), justification: Some(IMAGE.to_string()), relay: None };
        let held = match images::read::client::execute::execute(&handle, &request).await {
            Ok(held) => held,
            Err(images::read::client::execute::ExecuteError::NotFound) => return Err("the civilization found no source that has the image".to_string()),
            Err(images::read::client::execute::ExecuteError::Unauthorized) => return Err(unauthorized("read an image", None)),
            Err(images::read::client::execute::ExecuteError::UnauthorizedWithMessage(why)) => return Err(unauthorized("read an image", Some(why))),
            Err(images::read::client::execute::ExecuteError::UnauthorizedWithError(error)) => return Err(unanswered("read an image", &error.0.to_string())),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_says_what_was_refused_and_what_was_said_of_it() {
        assert_eq!(unauthorized("read a tool", None), "Lookup is not authorized to read a tool");
        assert_eq!(unauthorized("read a tool", Some("not that one".to_string())), "Lookup is not authorized to read a tool: not that one");
        assert_eq!(unanswered("read a tool", "it is down"), "whether Lookup may read a tool could not be asked of its authorizer: it is down");
    }
}
