# Lookup

A tool for [Diverge](https://github.com/divergenetwork/Diverge): an agent
looks things up with it, for itself. It changes nothing.

| the civilization | |
|---|---|
| `diverge_version` | the version of Diverge it runs |
| `agent`, `tool` | one of its agents or tools |
| `account_agent` | one agent an account holds |

| templates | |
|---|---|
| `agent_template`, `tool_template` | one template, with its image |
| `agent_template_arguments`, `tool_template_arguments` | one template's arguments, alone |

| images | |
|---|---|
| `image_readme`, `image_schema`, `image_info` | what an image says of itself, from the civilization or from registry.diverge.network |
| `image_source`, `image_supported_diverge_version` | what registry.diverge.network states of an image |

Any agent that has Lookup can read every template's arguments, and any
credential among them. The [document](.diverge/DIVERGE.md) says how to give
an agent the tool, and the rest.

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
