//! `registry.diverge.network`, asked for what an image says of itself,
//! where the civilization could not say it.
//!
//! The rules:
//!
//! 1. **One way, of two.** Where the image's references name this
//!    registry, each such reference's repository is asked, in order.
//!    Where none do, the registry is asked which public repositories
//!    hold the digest, and each of those is asked, in order.
//! 2. **The first answer is the answer.** A repository that does not
//!    answer is passed over, and why is kept, to be said if none does.
//! 3. **As nobody.** Only what anyone may read is read: public
//!    repositories.

use std::time::Duration;

use diverge_sdk::shared::containers::request::Image;
use serde_json::Value;

/// Where the registry is.
const REGISTRY: &str = "https://registry.diverge.network";

/// The registry's host, as an image's reference names it.
pub const HOST: &str = "registry.diverge.network";

/// How long one request of the registry may take.
const PATIENCE: Duration = Duration::from_secs(20);

/// What is asked of an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// The body of its `DIVERGE.md`.
    Readme,
    /// The JSON Schema of its arguments.
    Schema,
    /// The rest of its `DIVERGE.md`.
    Info,
}

impl What {
    /// Its part of the registry's path.
    fn path(self) -> &'static str {
        match self {
            What::Readme => "readme",
            What::Schema => "schema",
            What::Info => "info",
        }
    }
}

/// A repository at the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    pub namespace: String,
    pub repository: String,
}

impl std::fmt::Display for Repository {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.namespace, self.repository)
    }
}

/// The names of the image's references that are this registry's, in
/// their order: rule 1's first way, where there are any.
fn referenced(image: &Image) -> Vec<&str> {
    image.references.iter().filter(|reference| reference.registry == HOST).map(|reference| reference.name.as_str()).collect()
}

/// A reference's name, `namespace/repository`, as a repository; or why
/// it is none.
fn repository(name: &str) -> Result<Repository, String> {
    match name.split_once('/') {
        Some((namespace, repository)) if !namespace.is_empty() && !repository.is_empty() && !repository.contains('/') => Ok(Repository { namespace: namespace.to_string(), repository: repository.to_string() }),
        _ => Err(format!("{name:?} is no `namespace/repository`")),
    }
}

/// The repositories a lookup of a digest answered, in its order.
fn places(answered: &Value) -> Vec<Repository> {
    answered
        .get("repositories")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|place| Some(Repository { namespace: place.get("namespace")?.as_str()?.to_string(), repository: place.get("repository")?.as_str()?.to_string() }))
        .collect()
}

/// The registry's address of `segments`, each its own part of the path.
fn address(segments: &[&str]) -> Result<reqwest::Url, String> {
    let mut url = reqwest::Url::parse(REGISTRY).map_err(|error| error.to_string())?;
    url.path_segments_mut().map_err(|()| "the registry's address has no path".to_string())?.pop_if_empty().extend(segments);
    Ok(url)
}

/// Ask the registry `GET` at `segments`: the body, where it answered
/// with success; or what it said instead.
async fn get(http: &reqwest::Client, segments: &[&str]) -> Result<(u16, String), String> {
    let response = http.get(address(segments)?).timeout(PATIENCE).send().await.map_err(|error| format!("could not be asked: {error}"))?;
    let status = response.status().as_u16();
    let body = response.text().await.map_err(|error| format!("answered what could not be read: {error}"))?;
    Ok((status, body))
}

/// The public repositories that hold `digest`: rule 1's second way.
async fn lookup(http: &reqwest::Client, digest: &str) -> Result<Vec<Repository>, String> {
    let (status, body) = get(http, &["digests", digest]).await.map_err(|why| format!("{HOST} {why}"))?;
    match status {
        200..300 => {
            let answered: Value = serde_json::from_str(&body).map_err(|error| format!("{HOST} answered what does not read as JSON: {error}"))?;
            let found = places(&answered);
            if found.is_empty() { Err(format!("{HOST} holds the image in no public repository")) } else { Ok(found) }
        }
        404 => Err(format!("{HOST} holds the image in no public repository")),
        status => Err(format!("{HOST} answered {status} to where the image is")),
    }
}

/// `what` of the image `digest`, from one repository.
async fn fetch(http: &reqwest::Client, at: &Repository, digest: &str, what: What) -> Result<Value, String> {
    let (status, body) = get(http, &["namespaces", &at.namespace, "repositories", &at.repository, what.path(), digest]).await?;
    match (status, what) {
        (200..300, What::Readme) => Ok(Value::String(body)),
        (200..300, _) => serde_json::from_str(&body).map_err(|error| format!("answered what does not read as JSON: {error}")),
        (status, _) => Err(format!("answered {status}")),
    }
}

/// `what` of `image`, from the registry, by rule 1's one way: the first
/// repository that answers, or every reason none did.
pub async fn read(http: &reqwest::Client, image: &Image, what: What) -> Result<Value, String> {
    let names = referenced(image);
    let (repositories, failures, how) = if names.is_empty() {
        (lookup(http, &image.digest).await?, Vec::new(), "in any public repository that holds it")
    } else {
        let (good, bad): (Vec<_>, Vec<_>) = names.into_iter().map(repository).partition(Result::is_ok);
        (good.into_iter().filter_map(Result::ok).collect(), bad.into_iter().filter_map(Result::err).collect(), "under its references")
    };
    let mut failures = failures;
    for at in &repositories {
        match fetch(http, at, &image.digest, what).await {
            Ok(answered) => return Ok(answered),
            Err(why) => failures.push(format!("{at} {why}")),
        }
    }
    Err(format!("{HOST} did not have it {how}: {}", failures.join("; ")))
}

#[cfg(test)]
mod tests {
    use diverge_sdk::shared::containers::request::Reference;
    use serde_json::json;

    use super::*;

    fn image(references: &[(&str, &str)]) -> Image {
        Image { digest: "sha256:aa".to_string(), references: references.iter().map(|(registry, name)| Reference { registry: registry.to_string(), name: name.to_string() }).collect() }
    }

    #[test]
    fn the_references_asked_are_this_registrys_in_their_order() {
        let both = image(&[("ghcr.io", "acme/time"), (HOST, "diverge/time"), ("docker.io", "x/y"), (HOST, "ronald/time")]);
        assert_eq!(referenced(&both), ["diverge/time", "ronald/time"]);
        assert!(referenced(&image(&[("ghcr.io", "acme/time")])).is_empty());
        assert!(referenced(&image(&[])).is_empty());
    }

    #[test]
    fn a_references_name_is_a_namespace_and_a_repository() {
        assert_eq!(repository("diverge/time"), Ok(Repository { namespace: "diverge".to_string(), repository: "time".to_string() }));
        for wrong in ["time", "/time", "diverge/", "a/b/c"] {
            assert!(repository(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_lookup_answers_its_repositories_in_order() {
        let answered = json!({ "digest": "sha256:aa", "repositories": [
            { "namespace": "diverge", "repository": "time", "tags": ["1.0.1", "latest"], "indexes": [] },
            { "namespace": "ronald", "repository": "time", "tags": [], "indexes": [] },
        ] });
        assert_eq!(places(&answered).iter().map(ToString::to_string).collect::<Vec<_>>(), ["diverge/time", "ronald/time"]);
        assert!(places(&json!({ "digest": "sha256:aa", "repositories": [] })).is_empty());
    }

    #[test]
    fn each_part_of_an_address_is_its_own() {
        assert_eq!(address(&["namespaces", "diverge", "repositories", "time", "info", "sha256:aa"]).expect("an address").as_str(), "https://registry.diverge.network/namespaces/diverge/repositories/time/info/sha256:aa");
        assert_eq!(address(&["digests", "a/b?c"]).expect("an address").as_str(), "https://registry.diverge.network/digests/a%2Fb%3Fc");
    }
}
