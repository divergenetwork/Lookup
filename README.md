# Lookup

A tool for [Diverge](https://github.com/divergenetwork/Diverge): an agent
looks things up about Diverge with it.

| tool | what it does |
|---|---|
| `diverge_version` | the version of Diverge the agent's civilization runs |
| `agent` | one agent of the civilization's |
| `tool` | one tool of the civilization's, without its template's arguments |
| `account_agent` | one agent an account holds on the civilization |
| `agent_template` | one agent template, without its arguments |
| `tool_template` | one tool template, without its arguments |
| `agent_template_arguments` | one agent template's arguments, alone |
| `tool_template_arguments` | one tool template's arguments, alone |
| `image_readme` | an image's readme |
| `image_schema` | the schema of an image's arguments |
| `image_info` | the rest of what an image says of itself |
| `image_source` | the GitHub source an image is built from, at the registry |
| `image_supported_diverge_version` | the version of Diverge an image is built for, at the registry |

The [document](.diverge/DIVERGE.md) says how to give an agent the
tool, and the rest.

What follows is for building and releasing the image.

## Building

```sh
cargo test --locked
podman build -f Containerfile .
```

## Releasing

By hand: Actions, `release lookup`, Run workflow. The image's version is
the `version` of `Cargo.toml`. [RELEASE.md](RELEASE.md) has the whole of it.

## License

[MIT](LICENSE), © Objective Artificial Intelligence, Inc.
