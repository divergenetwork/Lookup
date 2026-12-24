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

Looks things up about Diverge for an agent: the version of Diverge its civilization runs.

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

## What it is allowed to do

Nothing beyond reading what it reports. It changes nothing, and keeps nothing.

Source: [github.com/divergenetwork/Lookup](https://github.com/divergenetwork/Lookup).
