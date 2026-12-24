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

use diverge_sdk::shared::containers::request::Image;
use serde_json::Value;

/// Where the registry is.
const REGISTRY: &str = "https://registry.diverge.network";

/// The registry's host, as an image's reference names it.
pub const HOST: &str = "registry.diverge.network";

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

/// Ask the registry `GET` at `segments`, with `query`: its status and
/// its body.
async fn get(http: &reqwest::Client, segments: &[&str], query: &[(&str, String)]) -> Result<(u16, String), String> {
    let mut url = address(segments)?;
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query.iter().map(|(name, value)| (*name, value.as_str())));
    }
    let response = http.get(url).send().await.map_err(|error| format!("could not be asked: {error}"))?;
    let status = response.status().as_u16();
    let body = response.text().await.map_err(|error| format!("answered what could not be read: {error}"))?;
    Ok((status, body))
}

/// The public repositories that hold `digest`: rule 1's second way.
async fn lookup(http: &reqwest::Client, digest: &str) -> Result<Vec<Repository>, String> {
    let (status, body) = get(http, &["digests", digest], &[]).await.map_err(|why| format!("{HOST} {why}"))?;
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
    let (status, body) = get(http, &["namespaces", &at.namespace, "repositories", &at.repository, what.path(), digest], &[]).await?;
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

/// What the registry states of an image, in a repository that holds it:
/// a member of the image's item in that repository's list of images.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stated {
    /// The version of Diverge it is built for.
    DivergeVersion,
    /// The GitHub source it is built from.
    GithubSource,
}

impl Stated {
    /// The member, as the registry and the tool's answer name it.
    fn member(self) -> &'static str {
        match self {
            Stated::DivergeVersion => "diverge_version",
            Stated::GithubSource => "github_source",
        }
    }
}

/// A repository named by the caller, checked.
pub fn named(owner: &str, repository: &str) -> Result<Repository, String> {
    let fits = |name: &str| !name.is_empty() && !name.contains(['/', '?', '#', '%', ' ']);
    if !fits(owner) || !fits(repository) {
        return Err(format!("`diverge_repository` is an `owner`, a namespace, and a `name` of a repository there, and {owner:?} and {repository:?} are not"));
    }
    Ok(Repository { namespace: owner.to_string(), repository: repository.to_string() })
}

/// The item for `digest` among a page of a repository's images.
fn item(answered: &Value, digest: &str) -> Option<Value> {
    answered.get("results").and_then(Value::as_array)?.iter().find(|item| item.get("digest").and_then(Value::as_str) == Some(digest)).cloned()
}

/// The item for `digest` in `at`'s list of images, read a page at a time
/// from the newest: `None` where the repository holds it under no item
/// of its own.
async fn manifest(http: &reqwest::Client, at: &Repository, digest: &str) -> Result<Option<Value>, String> {
    let mut page = 1u64;
    loop {
        let (status, body) = get(http, &["namespaces", &at.namespace, "repositories", &at.repository, "manifests"], &[("page", page.to_string())]).await?;
        if !(200..300).contains(&status) {
            return Err(format!("answered {status}"));
        }
        let answered: Value = serde_json::from_str(&body).map_err(|error| format!("answered what does not read as JSON: {error}"))?;
        if let Some(found) = item(&answered, digest) {
            return Ok(Some(found));
        }
        // The count bounds the pages, whatever `next` says.
        let more = answered.get("next").is_some_and(|next| !next.is_null());
        let total = answered.get("count").and_then(Value::as_u64).unwrap_or(0);
        if !more || page * 10 >= total {
            return Ok(None);
        }
        page += 1;
    }
}

/// The answer, from what each repository asked answered, in order: the
/// first that states it; or, where those that hold the image state
/// nothing, `null`, with the first of them; or every reason none holds it.
fn chosen(asked: Vec<(Repository, Result<Option<Value>, String>)>, stated: Stated) -> Result<Value, String> {
    let member = stated.member();
    let mut holding: Option<Repository> = None;
    let mut failures = Vec::new();
    for (at, answered) in asked {
        match answered {
            Ok(Some(item)) => match item.get(member) {
                Some(said) if !said.is_null() => return Ok(serde_json::json!({ "diverge_repository": at.to_string(), member: said })),
                _ => {
                    holding.get_or_insert(at);
                }
            },
            Ok(None) => failures.push(format!("{at} holds it under no image of its own")),
            Err(why) => failures.push(format!("{at} {why}")),
        }
    }
    match holding {
        Some(at) => Ok(serde_json::json!({ "diverge_repository": at.to_string(), member: Value::Null })),
        None => Err(format!("{HOST} did not have it: {}", failures.join("; "))),
    }
}

/// What the registry states of the image `digest`: in `at`, where it is
/// named; or else in the public repositories that hold the digest, found
/// by looking it up.
pub async fn stated(http: &reqwest::Client, digest: &str, at: Option<Repository>, stated: Stated) -> Result<Value, String> {
    let repositories = match at {
        Some(at) => vec![at],
        None => lookup(http, digest).await?,
    };
    let mut asked = Vec::new();
    for at in repositories {
        let answered = manifest(http, &at, digest).await;
        let states = matches!(&answered, Ok(Some(item)) if item.get(stated.member()).is_some_and(|said| !said.is_null()));
        asked.push((at, answered));
        // The first that states it is the answer: none after it is asked.
        if states {
            break;
        }
    }
    chosen(asked, stated)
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

    fn at(name: &str) -> Repository {
        repository(name).expect("a repository")
    }

    #[test]
    fn a_named_repository_is_an_owner_and_a_name() {
        assert_eq!(named("diverge", "time"), Ok(at("diverge/time")));
        for (owner, name) in [("", "time"), ("diverge", ""), ("a/b", "time"), ("diverge", "t?me")] {
            assert!(named(owner, name).is_err(), "{owner} {name}");
        }
    }

    #[test]
    fn an_images_item_is_found_by_its_digest() {
        let page = json!({ "count": 2, "next": null, "results": [{ "digest": "sha256:aa", "diverge_version": "1.1.1" }, { "digest": "sha256:bb", "diverge_version": null }] });
        assert_eq!(item(&page, "sha256:bb"), Some(json!({ "digest": "sha256:bb", "diverge_version": null })));
        assert_eq!(item(&page, "sha256:cc"), None);
    }

    #[test]
    fn the_answer_is_the_first_that_states_it() {
        let source = json!({ "repository": "divergenetwork/Time", "commit": "0ea8607" });
        let asked = vec![
            (at("ronald/time"), Ok(Some(json!({ "digest": "sha256:aa", "github_source": null })))),
            (at("diverge/time"), Ok(Some(json!({ "digest": "sha256:aa", "github_source": source })))),
        ];
        assert_eq!(chosen(asked, Stated::GithubSource), Ok(json!({ "diverge_repository": "diverge/time", "github_source": source })));
    }

    #[test]
    fn where_nothing_is_stated_it_is_null_with_the_first_that_holds_it() {
        let asked = vec![
            (at("acme/time"), Err("answered 500".to_string())),
            (at("ronald/time"), Ok(Some(json!({ "digest": "sha256:aa" })))),
            (at("diverge/time"), Ok(Some(json!({ "digest": "sha256:aa", "diverge_version": null })))),
        ];
        assert_eq!(chosen(asked, Stated::DivergeVersion), Ok(json!({ "diverge_repository": "ronald/time", "diverge_version": null })));
    }

    #[test]
    fn where_none_holds_it_every_reason_is_said() {
        let asked = vec![(at("diverge/time"), Ok(None)), (at("ronald/time"), Err("answered 401".to_string()))];
        let why = chosen(asked, Stated::DivergeVersion).expect_err("none holds it");
        assert!(why.contains("diverge/time holds it under no image of its own") && why.contains("ronald/time answered 401"), "{why}");
    }

    #[test]
    fn each_part_of_an_address_is_its_own() {
        assert_eq!(address(&["namespaces", "diverge", "repositories", "time", "info", "sha256:aa"]).expect("an address").as_str(), "https://registry.diverge.network/namespaces/diverge/repositories/time/info/sha256:aa");
        assert_eq!(address(&["digests", "a/b?c"]).expect("an address").as_str(), "https://registry.diverge.network/digests/a%2Fb%3Fc");
    }
}
