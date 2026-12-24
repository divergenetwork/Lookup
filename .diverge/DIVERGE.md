---
{
  "type": "tool",
  "name": "lookup",
  "description": "Lets an agent look up its civilization's agents, tools, templates and images, and the version of Diverge it runs.",
  "schema": {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "Arguments",
    "description": "Lookup takes no arguments: `{}`. Any member is refused.",
    "type": "object",
    "additionalProperties": false
  },
  "memory": 134217728,
  "disk": 268435456,
  "mode": "lazy",
  "scope": "template"
}
---
# Lookup

Lets an agent look things up for itself: any agent, tool or template of its civilization, the agents its
accounts hold, what an image says of itself, and which version of Diverge the civilization runs. It
changes nothing.

**Any agent that has Lookup can read every template's arguments**, and with them any credential a
template carries: an API key, a token. Give it only to agents you would trust with those.

## Setting it up

The tool takes no arguments. Make its template, and give it to each agent that should have it:

```bash
diverge run tools templates create '{
  "image": {"digest": "sha256:<this image's digest>",
            "references": [{"registry": "registry.diverge.network", "name": "diverge/lookup"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {}
}'
# {"created":"<tool template id>"}
diverge run agents edit '{"agent":{"name":"<agent>"},"patch":[{"op":"add","path":"/tools/<tool template id>","value":{}}]}'
```

Every agent given the same template shares one Lookup. It runs only while it is being used.

Being shared, it can also be given to an agent on another civilization, or to an agent an account
holds. What it looks up is always the civilization it runs on: so another civilization's agent uses it
to look this one up.

## What an agent does with it

An agent sees each tool as `lookup_<name>`.

| the civilization | |
|---|---|
| `diverge_version` | the version of Diverge it runs |
| `agent` | one agent, by its name or its template and index |
| `tool` | one tool, by its template and whose it is |
| `account_agent` | one agent an account holds |

| templates | |
|---|---|
| `agent_template`, `tool_template` | one template, by its id, with its image |
| `agent_template_arguments`, `tool_template_arguments` | one template's arguments, and nothing else |

| images | |
|---|---|
| `image_readme` | an image's readme |
| `image_schema` | the schema of an image's arguments |
| `image_info` | the rest of what an image says of itself: what it is, its name, memory and disk |
| `image_source` | the GitHub repository and commit it is built from |
| `image_supported_diverge_version` | the version of Diverge it is built for |

- **The civilization and its templates are answered as `diverge run` answers them**: `agents get`,
  `tools get`, `accounts agents get`, `agents templates get` and `tools templates get`. None of them shows
  arguments; only the two `_arguments` tools do.
- **An image is read by the civilization.** Where it cannot read one, Lookup asks
  `registry.diverge.network` for it instead, among its public images.
- **An image's source and version of Diverge are what `registry.diverge.network` states of it**, so they
  are known only of an image released there.

## What it is allowed to do

It reads any agent, any tool, any agent any account holds, and any template **with its arguments**, and
reads images through any of the civilization's providers. It changes nothing, and keeps nothing. You grant
it nothing yourself.

Where it asks `registry.diverge.network`, it does so over the internet, sending the image's digest.

## If it does not work

- **"There is no such agent", tool or template**: nothing of the civilization's is named so. An agent's
  name, or a template's id, is matched exactly.
- **An image answered with two reasons**: neither the civilization nor a public repository at
  `registry.diverge.network` has the image. A private image at the registry is not read.
- **An image's source or version answered as null**: the registry holds the image, and states none of it.

Source: [github.com/divergenetwork/Lookup](https://github.com/divergenetwork/Lookup).
