//! The MCP server at `/mcp`: the tools an agent calls.
//!
//! To add a tool: a parameters type, an entry in [`NAMES`] and in
//! [`all`], and an arm in [`call`].

use std::sync::Arc;

use rmcp::model::{CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use diverge_sdk::civilization::endpoints::accounts::Reference;
use diverge_sdk::civilization::reference;
use diverge_sdk::shared::containers::request::Image;
use diverge_sdk::shared::mcp::attestation::AccountAgent;

use crate::NAME;
use crate::image;
use crate::registry::{self, Stated, What};
use crate::state::Shared;

/// Every tool's name, in the order they are listed.
pub const NAMES: [&str; 13] = ["diverge_version", "agent", "tool", "account_agent", "agent_template", "tool_template", "agent_template_arguments", "tool_template_arguments", "image_readme", "image_schema", "image_info", "image_source", "image_supported_diverge_version"];

/// A repository at registry.diverge.network.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegistryRepository {
    /// The account that owns it, by its username: `diverge`.
    pub owner: String,
    /// The repository's name there: `time`.
    pub diverge_repository: String,
}

/// What the two tools of what the registry states of an image take.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatedOf {
    /// The image's digest: `sha256:…`.
    pub digest: String,
    /// The repository at registry.diverge.network to ask. Absent, the
    /// public repositories that hold the digest are looked up and asked.
    #[serde(default)]
    pub registry_repository: Option<RegistryRepository>,
}

/// What the three tools of an image take.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImageOf {
    /// The image, as a template names it: its `digest`, and the
    /// `references` it may be fetched by, each `{"registry":…,"name":…}`.
    pub image: Image,
}

/// Nothing: `{}`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Nothing {}

/// What `agent` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    /// The agent: by its name, `{"name":…}`, or by its template and
    /// index, `{"template":…,"index":…}`.
    pub agent: reference::Agent,
}

/// What `tool` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolOf {
    /// The tool: its template, by id, and whose it is. `"owner"` is
    /// `{"agent":{"name":…}}` or `{"agent":{"template":…,"index":…}}`
    /// for one agent's own, or `"template"` for the one every agent
    /// given the template shares.
    pub tool: reference::Tool,
}

/// What `account_agent` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AccountAgentOf {
    /// The account that holds the agent, by its identity:
    /// `{"issuer":…,"subject":…}`.
    pub account: Reference,
    /// The agent: the civilization it is of, by that civilization's
    /// identity, and its template and index there.
    pub agent: AccountAgent,
}

/// What the four tools of a template take.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Template {
    /// The template's id, as an agent's or a tool's `template` names it.
    pub id: String,
}

/// A template's arguments, out of the whole template the civilization
/// answered with them: the `arguments` of its `template`, or why there
/// are none.
fn arguments_of(answered: Value) -> Result<Value, String> {
    match answered.get("template").and_then(|template| template.get("arguments")) {
        Some(arguments) if !arguments.is_null() => Ok(arguments.clone()),
        _ => Ok(Value::String("the template has no arguments".to_string())),
    }
}

/// Every tool, as `tools/list` states them.
///
/// A description is what an agent reads to decide whether to call the
/// tool and how: say what it does and what it answers.
pub fn all() -> Vec<Tool> {
    vec![
        tool::<Nothing>("diverge_version", "The version of Diverge the civilization this tool runs on is at, as `1.1.1` is."),
        tool::<Agent>("agent", "One agent of the civilization's, by its name or by its template and index: as `agents get` answers it, with its template, whether it is deployed and active, its tools and its permissions."),
        tool::<ToolOf>("tool", "One tool of the civilization's, by its template and whose it is: as `tools get` answers it, with its owner, its mode and scope, the agents that have it, whether it is deployed and active, and its permissions. Its template's arguments are never shown."),
        tool::<AccountAgentOf>("account_agent", "One agent an account holds on the civilization, by the account's identity and the agent's civilization, template and index: as `accounts agents get` answers it, with the tools attached to it and when it expires."),
        tool::<Template>("agent_template", "One agent template, by its id, as an agent's `template` names it: as `agents templates get` answers it, with its image, by digest and references, and its memory and disk. Its arguments are `agent_template_arguments`."),
        tool::<Template>("tool_template", "One tool template, by its id, as a tool's `template` names it: as `tools templates get` answers it, with its image, by digest and references, and its memory and disk. Its arguments are `tool_template_arguments`."),
        tool::<Template>("agent_template_arguments", "One agent template's arguments, by its id, and nothing else. They may carry a credential: ask for them only when they are needed."),
        tool::<Template>("tool_template_arguments", "One tool template's arguments, by its id, and nothing else. They may carry a credential: ask for them only when they are needed."),
        tool::<ImageOf>("image_readme", "An image's readme, by its digest and references: the body of its `DIVERGE.md`, as Markdown. It says what the image does and how to set it up. Read from the civilization, or from registry.diverge.network where the civilization cannot."),
        tool::<ImageOf>("image_schema", "The JSON Schema of an image's arguments, by its digest and references: what the `arguments` of a template of it may be. Read from the civilization, or from registry.diverge.network where the civilization cannot."),
        tool::<ImageOf>("image_info", "What an image says of itself, by its digest and references, less its readme and schema: its `type`, `name`, `description`, `memory` and `disk`, and a tool's `mode`, `scope`, `frontend` and `api`, or an agent's `chat` and `structured_decisions`. Read from the civilization, or from registry.diverge.network where the civilization cannot."),
        tool::<StatedOf>("image_source", "The GitHub source an image is built from, as registry.diverge.network states it: `github_source`, its `repository` and `commit`, or null where none is stated; and `diverge_repository`, the repository at registry.diverge.network that states it, as `owner/name`. Asked of `registry_repository` where given, or else of each public repository that holds the digest, the first that states one."),
        tool::<StatedOf>("image_supported_diverge_version", "The version of Diverge an image is built for, as registry.diverge.network states it: `diverge_version`, or null where none is stated; and `diverge_repository`, the repository at registry.diverge.network that states it, as `owner/name`. Asked of `registry_repository` where given, or else of each public repository that holds the digest, the first that states one."),
    ]
}

/// Call the tool `name` with `arguments`. A tool's own failure is its
/// error result, for the agent to read.
async fn call(state: &Shared, name: &str, arguments: JsonObject) -> CallToolResult {
    let outcome = async {
        Ok(match name {
            "diverge_version" => {
                parameters::<Nothing>(arguments)?;
                Value::String(state.civilization.version(&state.client).await?)
            }
            "agent" => {
                let Agent { agent } = parameters(arguments)?;
                state.civilization.agent(&state.client, agent).await?
            }
            "tool" => {
                let ToolOf { tool } = parameters(arguments)?;
                state.civilization.tool(&state.client, tool).await?
            }
            "account_agent" => {
                let AccountAgentOf { account, agent } = parameters(arguments)?;
                state.civilization.account_agent(&state.client, account, agent).await?
            }
            "agent_template" => {
                let Template { id } = parameters(arguments)?;
                state.civilization.agent_template(&state.client, id, false).await?
            }
            "tool_template" => {
                let Template { id } = parameters(arguments)?;
                state.civilization.tool_template(&state.client, id, false).await?
            }
            "agent_template_arguments" => {
                let Template { id } = parameters(arguments)?;
                arguments_of(state.civilization.agent_template(&state.client, id, true).await?)?
            }
            "tool_template_arguments" => {
                let Template { id } = parameters(arguments)?;
                arguments_of(state.civilization.tool_template(&state.client, id, true).await?)?
            }
            "image_readme" | "image_schema" | "image_info" => {
                let ImageOf { image } = parameters(arguments)?;
                let what = match name {
                    "image_readme" => What::Readme,
                    "image_schema" => What::Schema,
                    _ => What::Info,
                };
                image::read(state, image, what).await?
            }
            "image_source" | "image_supported_diverge_version" => {
                let StatedOf { digest, registry_repository } = parameters(arguments)?;
                let at = registry_repository.map(|named| registry::named(&named.owner, &named.diverge_repository)).transpose()?;
                let stated = if name == "image_source" { Stated::GithubSource } else { Stated::DivergeVersion };
                registry::stated(&state.http, &digest, at, stated).await?
            }
            _ => return Err(format!("there is no tool named {name}")),
        })
    }
    .await;
    // A structured result is an object; anything else is said as text.
    match outcome {
        Ok(Value::String(said)) => CallToolResult::success(vec![ContentBlock::text(said)]),
        Ok(value @ Value::Object(_)) => CallToolResult::structured(value),
        Ok(value) => CallToolResult::success(vec![ContentBlock::text(value.to_string())]),
        Err(why) => CallToolResult::error(vec![ContentBlock::text(why)]),
    }
}

/// A tool, its input schema the JSON Schema of its parameters.
fn tool<P: JsonSchema>(name: &'static str, description: &'static str) -> Tool {
    let schema = serde_json::to_value(schemars::schema_for!(P)).ok().and_then(|value| value.as_object().cloned()).unwrap_or_default();
    Tool::new(name, description, Arc::new(schema))
}

/// The call's arguments, read as the tool's parameters.
fn parameters<P: DeserializeOwned>(arguments: JsonObject) -> Result<P, String> {
    serde_json::from_value(Value::Object(arguments)).map_err(|error| format!("the parameters are not what this tool takes: {error}"))
}

/// The MCP server: the tools, over the state they share.
#[derive(Clone)]
pub struct Server(pub Shared);

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_server_info(Implementation::new(NAME, env!("CARGO_PKG_VERSION")))
    }

    async fn list_tools(&self, _request: Option<PaginatedRequestParams>, _context: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(all()))
    }

    async fn call_tool(&self, request: CallToolRequestParams, _context: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        if !NAMES.contains(&request.name.as_ref()) {
            return Err(ErrorData::invalid_params(format!("there is no tool named {}", request.name), None));
        }
        Ok(CallToolResponse::from(call(&self.0, &request.name, request.arguments.clone().unwrap_or_default()).await))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_a_tool_and_no_description_breaks_a_line() {
        let all = all();
        assert_eq!(all.iter().map(|tool| tool.name.as_ref()).collect::<Vec<_>>(), NAMES);
        for tool in &all {
            let description = tool.description.as_deref().unwrap_or_default();
            assert!(!description.is_empty() && !description.contains('\n') && !description.contains("  "), "{}", tool.name);
        }
    }

    #[test]
    fn a_tool_that_takes_nothing_refuses_anything() {
        assert!(parameters::<Nothing>(JsonObject::new()).is_ok());
        let mut given = JsonObject::new();
        given.insert("verbose".to_string(), Value::Bool(true));
        assert!(parameters::<Nothing>(given).is_err());
    }

    fn given(value: Value) -> JsonObject {
        value.as_object().expect("an object").clone()
    }

    #[test]
    fn an_agent_a_tool_and_an_accounts_agent_are_named_as_the_civilization_names_them() {
        assert!(parameters::<Agent>(given(serde_json::json!({ "agent": { "name": "echo" } }))).is_ok());
        assert!(parameters::<Agent>(given(serde_json::json!({ "agent": { "template": "9f2c", "index": 2 } }))).is_ok());
        assert!(parameters::<Agent>(given(serde_json::json!({ "agent": "echo" }))).is_err());
        assert!(parameters::<ToolOf>(given(serde_json::json!({ "tool": { "template": "77aa", "owner": "template" } }))).is_ok());
        assert!(parameters::<ToolOf>(given(serde_json::json!({ "tool": { "template": "77aa", "owner": { "agent": { "name": "echo" } } } }))).is_ok());
        assert!(parameters::<ToolOf>(given(serde_json::json!({ "tool": { "template": "77aa" } }))).is_err());
        let agent = serde_json::json!({ "civilization_issuer": "https://identity.diverge.network", "civilization_subject": "acme", "template": "9f2c", "index": 2 });
        let account = serde_json::json!({ "issuer": "https://identity.diverge.network", "subject": "github.12345" });
        assert!(parameters::<AccountAgentOf>(given(serde_json::json!({ "account": account, "agent": agent }))).is_ok());
        assert!(parameters::<AccountAgentOf>(given(serde_json::json!({ "agent": agent }))).is_err());
        assert!(parameters::<AccountAgentOf>(given(serde_json::json!({ "account": account, "agent": agent, "relay": [] }))).is_err());
    }

    #[test]
    fn a_template_is_asked_for_by_its_id_alone() {
        assert!(parameters::<Template>(given(serde_json::json!({ "id": "9f2c" }))).is_ok());
        assert!(parameters::<Template>(given(serde_json::json!({ "id": "9f2c", "arguments": true }))).is_err());
        assert!(parameters::<Template>(given(serde_json::json!({}))).is_err());
    }

    #[test]
    fn an_image_is_named_as_a_template_names_it() {
        let image = serde_json::json!({ "digest": "sha256:aa", "references": [{ "registry": "registry.diverge.network", "name": "diverge/time" }] });
        assert!(parameters::<ImageOf>(given(serde_json::json!({ "image": image }))).is_ok());
        assert!(parameters::<ImageOf>(given(serde_json::json!({ "image": { "digest": "sha256:aa" } }))).is_ok());
        assert!(parameters::<ImageOf>(given(serde_json::json!({ "image": "sha256:aa" }))).is_err());
        assert!(parameters::<ImageOf>(given(serde_json::json!({ "digest": "sha256:aa" }))).is_err());
    }

    #[test]
    fn a_registry_repository_is_both_members_or_none() {
        assert!(parameters::<StatedOf>(given(serde_json::json!({ "digest": "sha256:aa" }))).is_ok());
        assert!(parameters::<StatedOf>(given(serde_json::json!({ "digest": "sha256:aa", "registry_repository": { "owner": "diverge", "diverge_repository": "time" } }))).is_ok());
        assert!(parameters::<StatedOf>(given(serde_json::json!({ "digest": "sha256:aa", "registry_repository": { "owner": "diverge" } }))).is_err());
        assert!(parameters::<StatedOf>(given(serde_json::json!({ "digest": "sha256:aa", "registry_repository": { "diverge_repository": "time" } }))).is_err());
        assert!(parameters::<StatedOf>(given(serde_json::json!({ "digest": "sha256:aa", "owner": "diverge", "diverge_repository": "time" }))).is_err());
    }

    #[test]
    fn a_templates_arguments_are_its_arguments_alone() {
        let answered = serde_json::json!({ "id": "9f2c", "template": { "image": { "digest": "sha256:aa" }, "extra_memory": 0, "arguments": { "key": "secret" } } });
        assert_eq!(arguments_of(answered), Ok(serde_json::json!({ "key": "secret" })));
        let none = serde_json::json!({ "id": "9f2c", "template": { "image": { "digest": "sha256:aa" }, "extra_memory": 0 } });
        assert_eq!(arguments_of(none), Ok(Value::String("the template has no arguments".to_string())));
    }
}
