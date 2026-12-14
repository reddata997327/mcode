# ex-tools

Extensions: tools that are not compiled into the server. Add one to `tool.json` and it becomes a
first-class tool on the next boot — same list, same call path, same permissions as `bash` or
`skill_run`. No rebuild.

The server reads three manifests and later ones win:

```
mcode/ex-tools/tool.json             shipped here (examples + defaults)
~/.config/mcode/ex-tools.json        operator overrides
~/.local/share/mcode/ex-tools/tool.json   installed tools — where `roma tool add` writes
```

## Entry

```json
{
  "name": "nmap",
  "kind": "cli",
  "description": "Port and service scan. Argument: flags and target.",
  "command": "nmap {input}",
  "enabled": true,
  "params": [
    { "name": "input", "type": "string", "required": true, "description": "Flags and target." }
  ]
}
```

* `kind: cli` — `command` is a shell line; every `{param}` is replaced with the call's argument, and
  a template with no placeholder gets the free-form `input`/`args` appended. Runs with
  `timeout 120 bash -lc`, in the session directory.
* `kind: http` — `url` is fetched with `curl`; `body`/`method` arguments are honoured.
* `kind: mcp` — the command is whatever wrapper speaks the protocol (`mcp-proxy`, `mcporter`, a
  small script); the server treats it like `cli` and the output comes back as the tool result.

`params` is what the model sees. Model the schema to the tool: one `input` string for a CLI that
takes a free-form argument list, named fields when the tool has distinct settings.

## From the agent

```bash
roma tool add --name feroxbuster --kind cli --command "feroxbuster -u {input} --silent" \
  --description "Recursive content discovery." \
  --install "cargo install feroxbuster --locked"
roma tool remove feroxbuster
roma tool list
```

`roma tool add` writes the manifest, runs the installer when `--install` is given, and then syncs
the brain so `roma` knows the tool immediately. Add `--global` to write the config copy instead of
the repository one.

## Why this exists

The tree already carries a lot: scanners, a database attacker, a range, XAMPP, audio, cloning,
RE tooling, 3,900 imported skills. The next tool is always missing anyway. This folder is the seam:
install it, register it, call it, and let the agent learn it on the next sync.
