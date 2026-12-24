---
{
  "type": "tool",
  "name": "lookup",
  "description": "Looks things up about Diverge for an agent, such as the version of Diverge its civilization runs.",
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

Looks things up about Diverge for an agent: the version of Diverge its civilization runs, and any of
its agents, its tools, and the agents its accounts hold.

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

## What an agent does with it

An agent sees each tool as `lookup_<name>`.

| tool | what it does |
|---|---|
| `diverge_version` | the version of Diverge the civilization runs, as `1.1.1` |
| `agent` | one agent of the civilization's, by its name or by its template and index |
| `tool` | one tool of the civilization's, by its template and whose it is |
| `account_agent` | one agent an account holds on the civilization |
| `agent_template` | one agent template, with its image |
| `tool_template` | one tool template, with its image |
| `agent_template_arguments` | one agent template's arguments, alone |
| `tool_template_arguments` | one tool template's arguments, alone |
| `image_readme` | an image's readme, by its digest and references |
| `image_schema` | the schema of an image's arguments |
| `image_info` | the rest of what an image says of itself: its type, name, description, memory, disk |
| `image_source` | the GitHub repository and commit an image is built from, as `registry.diverge.network` states it |
| `image_supported_diverge_version` | the version of Diverge an image is built for, as `registry.diverge.network` states it |

`agent`, `tool`, `account_agent`, `agent_template` and `tool_template` answer what
`diverge run agents get`, `tools get`, `accounts agents get`, `agents templates get` and
`tools templates get` answer, and never show arguments. Only the two `_arguments` tools do.

## What it is allowed to do

It looks up any agent, any tool, any agent any account holds, and any agent template and tool template
**with its arguments**, and reads images through any of the civilization's providers. It changes
nothing, and keeps nothing.

An image the civilization cannot read, Lookup looks for at `registry.diverge.network`, over the
internet: it sends the registry the image's digest, and reads only what anyone may.

**Any agent that has Lookup can read every template's arguments**, and with them any credential a
template carries: an API key, a token. Give Lookup only to agents you would trust with those.

Source: [github.com/divergenetwork/Lookup](https://github.com/divergenetwork/Lookup).
