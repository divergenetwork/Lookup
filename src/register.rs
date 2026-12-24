//! `POST /register`: the registration, once.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register::request::Request;
use diverge_sdk::container_proxy::inside::register::response::Response;
use diverge_sdk::shared::permission::{Grant, Reach, accounts, agents, agents_templates, providers, tools, tools_templates};
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::state::Shared;

/// What the tool asks of the civilization: to `get` any agent, any tool,
/// any agent any account holds, and any agent template and tool
/// template with its arguments; and to read an image through any
/// provider, which is what an image's own account of itself is read by.
/// Not a tool's own arguments: `tool` never shows them.
fn permissions() -> Vec<Grant> {
    vec![
        Grant::Agents(agents::Permission::Over { actions: vec![agents::Over::Get], within: agents::Within::Any }),
        Grant::Tools(tools::Permission::Over { actions: vec![tools::Over::Get], within: tools::Within::Any }),
        Grant::Accounts(accounts::Permission::Over { actions: vec![accounts::Over::AgentsGet], within: Reach::Any }),
        Grant::AgentsTemplates(agents_templates::Permission::Over { actions: vec![agents_templates::Over::Get, agents_templates::Over::Arguments], within: agents_templates::Within::Any }),
        Grant::ToolsTemplates(tools_templates::Permission::Over { actions: vec![tools_templates::Over::Get, tools_templates::Over::Arguments], within: tools_templates::Within::Any }),
        Grant::Providers(providers::Permission::Over { actions: vec![providers::Over::Read], within: Reach::Any }),
    ]
}

/// `POST /register`. The rules:
///
/// 1. Arguments that are not [`Arguments`] are `400`, with why.
/// 2. A second registration is `409`, whatever it carries.
/// 3. Otherwise `200`, with [`permissions`]. A tool declares no tools.
pub async fn register(State(state): State<Shared>, Json(request): Json<Request>) -> Result<(StatusCode, Json<Response>), (StatusCode, Json<Value>)> {
    // Rule 1.
    serde_json::from_value::<Arguments>(request.arguments.clone()).map_err(|error| (StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error.to_string() }))))?;
    // Rule 2.
    if state.registered.set(()).is_err() {
        return Err((StatusCode::CONFLICT, Json(json!({ "kind": "registered", "error": "already registered, and it never changes" }))));
    }
    // Rule 3.
    Ok((StatusCode::OK, Json(Response { dependencies: Vec::new(), permissions: permissions() })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tool_asks_to_get_what_it_looks_up_and_nothing_else() {
        assert_eq!(
            serde_json::to_value(permissions()).expect("the grants are JSON"),
            json!([
                { "agents": { "actions": ["get"], "within": "any" } },
                { "tools": { "actions": ["get"], "within": "any" } },
                { "accounts": { "actions": ["agents_get"], "within": "any" } },
                { "agents_templates": { "actions": ["get", "arguments"], "within": "any" } },
                { "tools_templates": { "actions": ["get", "arguments"], "within": "any" } },
                { "providers": { "actions": ["read"], "within": "any" } },
            ])
        );
    }
}
