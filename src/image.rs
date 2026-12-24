//! What an image says of itself: asked of the civilization, and of the
//! registry where the civilization cannot say.
//!
//! The rules:
//!
//! 1. **The civilization first.** What it answers is the answer, an
//!    image that ships no `DIVERGE.md` among it: the registry holds no
//!    such image, so could say no more.
//! 2. **Otherwise the registry**, by [`registry::read`].
//! 3. **Neither is both reasons**, said together.

use diverge_sdk::shared::containers::info::Document;
use diverge_sdk::shared::containers::request::Image;
use serde_json::Value;

use crate::registry::{self, What};
use crate::state::Shared;

/// `what` of `image`.
pub async fn read(state: &Shared, image: Image, what: What) -> Result<Value, String> {
    // Rule 1.
    let civilization = match state.civilization.document(&state.client, image.clone()).await {
        Ok(Some(document)) => return Ok(piece(&document, what)),
        Ok(None) => return Err("the image ships no DIVERGE.md: it says nothing of itself".to_string()),
        Err(why) => why,
    };
    // Rules 2 and 3.
    registry::read(&state.http, &image, what).await.map_err(|registry| format!("{civilization}; and {registry}"))
}

/// `what` of a document: its body, as text; its schema; or the rest of
/// it, which is the document less those two, as the registry's own info
/// is.
fn piece(document: &Document, what: What) -> Value {
    match what {
        What::Readme => Value::String(document.body().to_string()),
        What::Schema => document.schema().clone(),
        What::Info => {
            let mut info = serde_json::to_value(document).unwrap_or(Value::Null);
            if let Some(members) = info.as_object_mut() {
                members.remove("schema");
                members.remove("body");
            }
            info
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const DOCUMENT: &str = "---\n{\n  \"type\": \"tool\",\n  \"name\": \"echo\",\n  \"description\": \"Says it back.\",\n  \"schema\": {\"type\": \"object\", \"additionalProperties\": false},\n  \"memory\": 134217728,\n  \"disk\": 268435456,\n  \"mode\": \"lazy\",\n  \"scope\": \"template\"\n}\n---\n# Echo\n\nSays it back.\n";

    #[test]
    fn each_piece_is_taken_from_the_document() {
        let document = Document::parse(DOCUMENT, false).expect("a document");
        assert_eq!(piece(&document, What::Readme), Value::String("# Echo\n\nSays it back.\n".to_string()));
        assert_eq!(piece(&document, What::Schema), json!({ "type": "object", "additionalProperties": false }));
        let info = piece(&document, What::Info);
        assert_eq!((info["type"].clone(), info["name"].clone(), info["scope"].clone()), (json!("tool"), json!("echo"), json!("template")));
        assert!(info.get("schema").is_none() && info.get("body").is_none(), "{info}");
    }
}
