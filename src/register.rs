//! `POST /register`: the registration, once.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use diverge_sdk::container_proxy::inside::register::request::Request;
use diverge_sdk::container_proxy::inside::register::response::Response;
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::state::Shared;

/// `POST /register`. The rules:
///
/// 1. Arguments that are not [`Arguments`] are `400`, with why.
/// 2. A second registration is `409`, whatever it carries.
/// 3. Otherwise `200`, asking for nothing: what the tool asks of the
///    civilization needs no grant, and a tool declares no tools.
pub async fn register(State(state): State<Shared>, Json(request): Json<Request>) -> Result<(StatusCode, Json<Response>), (StatusCode, Json<Value>)> {
    // Rule 1.
    serde_json::from_value::<Arguments>(request.arguments.clone()).map_err(|error| (StatusCode::BAD_REQUEST, Json(json!({ "kind": "arguments", "error": error.to_string() }))))?;
    // Rule 2.
    if state.registered.set(()).is_err() {
        return Err((StatusCode::CONFLICT, Json(json!({ "kind": "registered", "error": "already registered, and it never changes" }))));
    }
    // Rule 3.
    Ok((StatusCode::OK, Json(Response { dependencies: Vec::new(), permissions: Vec::new() })))
}
