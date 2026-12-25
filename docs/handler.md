# `handler`

Manage package handlers.

A package handler is a Lua 5.5 script that knows how to resolve, download, and unpack one kind of package. Handlers live at `~/.gpm/handlers/<NAME>.lua`.

Run `gpm handler add <NAME>` to scaffold a new handler from the template, or create the file manually.

## Quick Start

1. Scaffold a new handler:

```sh
gpm handler add <NAME>
```

2. Open `~/.gpm/handlers/<NAME>.lua` in an editor with Lua LSP support ([`emmylua-analyzer-rust`](https://github.com/EmmyLuaLs/emmylua-analyzer-rust) recommended, [`lua-language-server`](https://github.com/LuaLS/lua-language-server) also works).

3. Follow the inline comments in the template and rely on the generated type definitions (`~/.gpm/lib/meta.lua`, written by `gpm init`) for autocomplete, signatures, and docs. They cover everything you need to write a handler.

## Commands

```
Usage: gpm handler <COMMAND>

Commands:
  add     Create a handler from the template [alias: a]
  remove  Remove handlers and delete their scripts [alias: r]
  list    List all handlers [alias: l]
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

### `add`

Create `~/.gpm/handlers/<NAME>.lua` from the template. Errors if the handler already exists.

```

Usage: gpm handler add 

Arguments:
  Handler name; creates /handlers/.lua

Options:
-h, --help  Print help

```

### `remove`

Remove handler scripts, space separated. Reports an error for missing handlers.

```

Usage: gpm handler remove [NAMES]...

Arguments:
[NAMES]...  Handler names

Options:
-h, --help  Print help

```

### `list`

List all handlers in `~/.gpm/handlers/`.

```

Usage: gpm handler list

Options:
-h, --help  Print help

```

## Handler Contract

A handler returns a table matching `gpm.Handler`:

```lua
---@type gpm.Handler
return {
	requires = { "tar" },
	options = {
		repo = { "", help = "owner/name" },
		asset = { "", help = "release asset" },
	},
	latest = function(ctx)
		return gpm.http.get_json("https://api.github.com/repos/" .. ctx.options.repo .. "/releases/latest").tag_name
	end,
	install = function(ctx, version)
		local url = ("https://github.com/%s/releases/download/%s/%s"):format(ctx.options.repo, version, ctx.options.asset)
		local file = gpm.http.download(url, ctx.options.asset)
		gpm.sh.tar("-xf", file)
		return gpm.fs.find("**/" .. ctx.name)
	end,
}
```

- `requires`: optional list of external CLI tools checked before running `latest` and `install`. `gpm.sh.<tool>` still works if omitted, but declaring tools here fails fast with a clearer error than failing mid-run.
- `options`: optional table of command-line options passed after `--`.
- `latest(ctx)`: returns the newest version string. Versions are opaque strings; the host detects updates via plain inequality against the installed version.
- `install(ctx, version)`: returns one path (file or directory) relative to the temporary working directory.

### Context (`ctx`)

- `ctx.name`: package id.
- `ctx.options`: option values by name, with defaults applied. Every declared option name is always present.
- `ctx.platform.os`: `linux`, `windows`, or `macos`.
- `ctx.platform.arch`: `x86_64`, `aarch64`.

### Lifecycle & Working Directory

- The script is loaded fresh for each package run; top-level code runs on load.
- `latest` always runs before `install` in the same per-package temporary directory, which is deleted after the run.
- Relative paths and `gpm.sh` commands execute inside that temporary directory. `install` can reuse files written by `latest` and rely on validation already performed by `latest`.
- `install` returns one relative path. The host verifies it stays inside the temporary directory and moves it to `<store>/<ctx.name>`.
- Handlers never touch the store, manifest, or registry.

### Options

Each option is declared as `name = { default, path?, help }`:

- Index `1` is the default value, and its Lua type defines the option type (`string`, `integer`, `number`, or `boolean`).
- Boolean options are flags: they take no value and toggle their default when passed.
- `path = true` (string options only) resolves the value against the caller's working directory—not the handler's temporary directory.
- `help` provides the help text shown in `--help`.
- Pass options as `--<name> <value>` or `--<name>=<value>`. For `gpm add` and `gpm update`, pass handler options after `--` (`-- --help` prints the handler's options).
- Priority order: command line → stored values in `versions.toml` → handler defaults. Stored options are plain TOML values.

## Host API

Everything lives on the global `gpm` table.

### `gpm.http`

- `gpm.http.get_json(url)`: parse the response body as JSON. Non-2xx raises.
- `gpm.http.get_text(url)`: return the response body as text. Non-2xx raises.
- `gpm.http.redirect(url)`: return the first `Location` header, or `nil`. Does not follow redirects.
- `gpm.http.download(url, name?)`: write the response body to `name` and return `name`. Defaults to the `Content-Disposition` filename; raises if absent.

### `gpm.json`

- `gpm.json.decode(text)`: parse a JSON string into Lua values. Objects become tables, arrays become sequence tables, and `null` becomes `nil`. Invalid JSON raises.
- `gpm.json.encode(value)`: encode a Lua value as a compact JSON string. Consecutive integer keys become arrays; other tables become objects; empty tables become `{}`. Mixed tables, functions/userdata, and reference cycles raise. Object key order is not guaranteed.

### `gpm.fs`

- `gpm.fs.find(glob)`: return the first match under the working directory, sorted. Raises if none.
- `gpm.fs.exists(path)`: return `true` if the path exists.
- `gpm.fs.sha256(path)`: return the lowercase hex SHA-256 of a file, directory, or symlink. Directories hash their sorted entries; symlinks hash their target path without following it.
- `gpm.fs.copy(src, dst?)`: copy a file, directory, or symlink, preserving symlinks. `dst` defaults to `./<src file name>`. Returns `dst`.

### `gpm.sh`

- `gpm.sh.<tool>(args...)`: run `<tool>` directly, without a shell, in the working directory. All arguments must be strings.
- Returns stdout; a non-zero exit code raises with stderr.
- Declare required tools in `requires` to fail fast before execution.

## Editor Support

`gpm init` writes:

- `~/.gpm/lib/meta.lua`: LuaLS annotations for the host API and handler contract.
- `~/.gpm/.luarc.json`: LuaLS settings for `~/.gpm`.

This gives you type checking and autocomplete out of the box in any editor using [lua-language-server](https://github.com/LuaLS/lua-language-server) or [emmylua-analyzer-rust](https://github.com/EmmyLuaLs/emmylua-analyzer-rust).

## Examples

- Template handler (demonstrates local path resolution and content-hash versioning): [handler_template.lua](../assets/handler_template.lua)
- Community/author scripts: [8LWXpg/gpm-scripts](https://github.com/8LWXpg/gpm-scripts)

