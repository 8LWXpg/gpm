# `handler`

Manage package handlers.

## What Is a Package Handler?

A package handler is a Lua 5.5 script.
It knows how to resolve, download, and unpack one kind of package.

Handlers live at `~/.gpm/handlers/<NAME>.lua`.

Run `gpm handler add <NAME>` to create one from the template.

Handlers are trusted code. There is no sandbox.

## Handler Contract

A handler returns a table:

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

- `requires`: optional list of external tools that checked for existence before each run.
- `options`: optional table of command-line options.
- `latest(ctx)`: return the newest version string.
- `install(ctx, version)`: return one relative path to a file or folder.

Fields on `ctx`:

- `ctx.name`: package id.
- `ctx.options`: option values by name, with defaults applied.
- `ctx.platform.os`: `linux`, `windows`, or `macos`.
- `ctx.platform.arch`: e.g. `x86_64`, `aarch64`.

The host compares `latest` with the installed version by plain inequality.
Versions are opaque strings.

### Working Directory

- `latest` and `install` for one package run in the same temporary directory.
- That directory is the working directory.
- Relative paths and `gpm.sh` refer to it.
- `install` always runs after `latest`.
- `install` can use files `latest` left behind.
- `install` returns one relative path.
- The host checks the path stays inside the working directory.
- The host renames the result to `<store>/<id>`.
- Handlers never touch the store, the manifest, or the registry.
- The script is loaded for each package run. Top-level code runs on load.

### Options

Each option is `name = { default, path?, help }`.

- The type of `default` is the option type: string, integer, number, or boolean.
- A boolean option is a flag. It takes no value on the command line.
- Passing a boolean flag toggles its default.
- `path = true` resolves a string value against the caller's cwd.
- `path` is for string options only.
- `help` is the option help text.
- On the command line, pass `--<name> <value>` or `--<name>=<value>`.
- For `gpm add` and `gpm update`, pass handler options after `--`; `-- --help` prints the handler's options.
- Option priority is command line, then stored values in `versions.toml`, then handler defaults.
- `ctx.options` always has every declared name.
- Stored options are plain TOML values in `versions.toml`.

## Host API

Everything lives on the global `gpm` table.

### `gpm.http`

- `gpm.http.get_json(url)`: parse the response body as JSON. Non-2xx raises.
- `gpm.http.get_text(url)`: return the response body as text. Non-2xx raises.
- `gpm.http.redirect(url)`: return the first `Location` header, or nil. Does not follow.
- `gpm.http.download(url, name?)`: write the response body to `name` and return `name`. `name` defaults to the `Content-Disposition` filename; raise if it is absent.

### `gpm.json`

- `gpm.json.decode(text)`: parse a JSON string into Lua values.
- JSON objects become tables, arrays become sequence tables, and `null` becomes `nil`.
- Invalid JSON raises.
- `gpm.json.encode(value)`: encode a Lua value as a compact JSON string.
- Tables with consecutive integer keys become arrays; other tables become objects; empty tables become `{}`.
- Mixed tables (array and non-integer keys), functions/userdata, and reference cycles raise.
- Object key order is not guaranteed.

### `gpm.fs`

- `gpm.fs.find(glob)`: return the first match under the working directory, sorted. Raises if none.
- `gpm.fs.exists(path)`: return true if the path exists.
- `gpm.fs.sha256(path)`: return the lowercase hex SHA-256 of a file, directory, or symlink. Directories hash their sorted entries; symlinks hash their target path without following it, and relative targets print a warning.
- `gpm.fs.copy(src, dst?)`: copy a file, directory, or symlink, preserving symlinks. `dst` defaults to `./<src file name>`. Return `dst`.

### `gpm.sh`

- `gpm.sh.<tool>(args...)`: run `<tool>` directly, without a shell, in the working directory.
- All arguments are strings.
- Returns stdout.
- A non-zero exit code raises with stderr.
- Use `requires` to list external tools.

## Editor Support

`gpm init` writes:

- `~/.gpm/lib/meta.lua`: LuaLS annotations for the host API and handler contract.
- `~/.gpm/.luarc.json`: LuaLS settings for `~/.gpm`.

The definitions are also in [meta.lua](../assets/meta.lua).

See [architecture](./architecture.md) for host internals.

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

Create `~/.gpm/handlers/<NAME>.lua` from the template.
Error if the handler already exists.

```
Usage: gpm handler add <NAME>

Arguments:
  <NAME>  Handler name; creates <home>/handlers/<NAME>.lua

Options:
  -h, --help  Print help
```

### `remove`

Remove handler scripts, space separated.
Missing handlers report an error.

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
