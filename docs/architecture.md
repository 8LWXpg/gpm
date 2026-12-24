# gpm Architecture

## Purpose

gpm keeps a set of *artifacts* (executables, config files, templates, whole directories) up to
date from wherever they come from (GitHub releases, a URL, a local file), without a hand-written
update routine per artifact.

Two things are fixed by design:

- **Fetching, unpacking, and installing logic is not in the binary.** It lives in small Lua
  scripts, so a new way of handling artifacts needs no recompile.
- **Everything around that logic is in the binary:** state, version comparison, path validation,
  replacement, error reporting. Scripts stay short and the host stays testable.

## Concepts

- **package**: One installed artifact. Identified by an arbitrary **id**; its file or folder is `<store>/<id>`.
- **store**: A directory gpm manages. Holds packages, a manifest, and scratch space. Several stores may exist, at any paths.
- **handler**: A Lua script that knows how to resolve, download, and unpack one kind of package. Packages are classified by handler. Store and handler are independent.
- **registry**: Global list of stores (`config.toml`).
- **manifest**: Per-store record of its packages (`versions.toml`).
- **scoped dir**: Random temp directory that is the working directory of one package run, shared by `latest` and `install`; created at the start, deleted at the end.

### How the Concepts Relate

Ownership runs top to bottom, with one cross-link between the two halves:

```
gpm home (~/.gpm)
├── registry (config.toml)        lists  ──▶  store   (1 : N)
└── handlers/                     holds  ──▶  handler (1 : N)

store (a directory)
├── manifest (versions.toml)      holds  ──▶  package record (1 : N)
├── <id>                          the installed artifact, one per record
└── .tmp.<random>/                one scoped dir per package run, removed when dropped

package record = { handler name, version, options }
                      └── refers to a handler by name (N : 1)
```

- **gpm home** owns two global things: the registry (which stores exist) and the handlers
  (which ways of handling a package exist).
- **Registry to store.** A store is just a directory; the registry maps a name to its path,
  so stores can live anywhere.
- **Store to manifest to package.** A store owns one manifest, with one record per package.
  Each record corresponds to the file or folder `<store>/<id>`.
- **Package to handler** is the only link between the two halves, and it is by name. Many
  packages can share one handler. The store never knows how a handler works, and a handler
  never knows which store it runs for. This is what "store and handler are independent" means.
- **Handler.** The host calls its declared contract (`options`, `requires`, `latest`,
  `install`) and never interprets the script's internals.

The same hierarchy at runtime:

1. A command picks a store and a package id; the record names a handler.
2. The host loads the handler and builds the context from the id and the stored options.
3. The scoped dir is created directly under the store as `.tmp.<random>` and becomes the working
   directory; it is the only place the script works.
4. The handler returns one path inside the scoped dir. The host validates it and renames it
   onto `<store>/<id>`.
5. The scoped dir is dropped and deleted, and the manifest record gets the new version.

Each level knows only the level directly below it, apart from the by-name package-to-handler
link. That is why `store` and `engine` sit side by side in the code layers, and `package` is the
only module that joins them.

## Host and Script Boundary

The handler answers *what is the newest version* and *how do I produce the files*.
The host does everything else.

| Handler (Lua) | Host (Rust) |
|---|---|
| `latest(ctx)`: return a version string | Decide whether an update is needed (plain inequality with the installed version) |
| `install(ctx, version)`: work in the current directory, return one relative path | Create the scoped dir, make it the working directory, delete it afterward; validate the returned path; replace `<store>/<id>`; write the manifest |
| Declare `options` it needs | Parse options from the command line; complete them in the shell |
| Declare `requires` (external tools) | Check the tools exist on PATH before `install` |
| Call `gpm.http`, `gpm.fs`, `gpm.json`, `gpm.sh` | Implement them, relative to the working directory; check exit codes (`gpm.sh` raises on non-zero) |

Rules that follow from this:

- A handler returns a single file or folder. Several files means several packages.
- The result is renamed to `<id>` by the host, so scripts do not care about the destination name.
- Scripts never touch the store, the manifest, or the registry.

### Handler Contract

Authoritative definition: `assets/meta.lua` (LuaLS annotations, written to `~/.gpm/lib/` by `init`).
Its table structure may change.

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

- The working directory is the scoped dir, shared by `latest` and `install` of the same package
  and created before `latest` runs. Relative paths and `gpm.sh` refer to it; there is no `ctx.tmp`.
  `install` always runs after `latest`, so it can use files `latest` left behind.
- The script is evaluated on load, and the host loads it again for each package, so a loaded
  handler serves exactly one package run; its top level declares `requires` and `options`,
  which the host reads for argument parsing and completion.
- Each option is `name = { default, path?, help }`. The type of `default` is the option's type
  (string, integer, number, or boolean); a boolean is a flag and takes no value on the command
  line. `path = true` (string options only) resolves the value against the caller's cwd before
  the host switches into the scoped dir. The host builds a clap `Command` from these declarations;
  command line values override stored values, which override handler defaults, so `ctx.options`
  always has every declared name. The parsed values are stored in the manifest as plain TOML
  values.
- Runtime is Lua 5.5. Handlers are trusted code; there is no sandbox.

## Lifecycle

**add** `gpm add <id> --handler <handler> --store <store> [-- handler options...]`
1. Open the store; reject an existing id, ids that are not one normal path component, and
   `versions.toml`.
2. Load the handler, parse options against its declaration.
3. Check `requires`.
4. In a fresh scoped dir used as the working directory: `latest` -> `install(ctx, latest)` -> validate the path -> delete the old
   `<store>/<id>` if any -> rename the result into place.
5. Record handler, version, and options in the manifest; save.

**update** `gpm update [ids] [--store <store>] [--all] [-- handler options...]`
- No ids, no `--all`: run `latest` for every package and report; change nothing.
- `--all`: update every package where `latest != installed`.
- With ids: update those. Per package: steps 3-5 of add, using the stored options plus any
  overrides after `--`.
- Handler options are accepted only after `--`, and only when exactly one id is named and `--all`
  is not set. Overrides are saved only when the install succeeds.

**remove** `gpm remove <ids> --store <store>`: delete `<store>/<id>`, drop the manifest entry.

**store add** `gpm store add <name> [-p <path>]`: create the directory if missing, or adopt an
existing plain directory; error if the directory already holds a manifest.

**store remove** `gpm store remove <names>...`: remove every package in each store, delete its
manifest, then remove the directory only if it is empty. A package that fails to remove keeps the
store and its registry entry.

## On-Disk Layout

```
~/.gpm/                          (override with $GPM_HOME)
├── config.toml                  registry: store name -> path
├── stores/                      default location of new stores
├── handlers/                    <name>.lua, one per handler
├── lib/                         editor definitions, rewritten by `init`
│   └── meta.lua
├── .luarc.json                  LuaLS settings for `~/.gpm`
└── .gitignore                   ignores stores/ and config.toml

<store>/
├── versions.toml                manifest
├── .tmp.<random>/               the running package's scoped dir, removed when dropped
└── <id>                         installed package (file or folder)
```

```toml
# versions.toml
[packages.fzf]
handler = "gh_tar"
version = "0.55.0"

[packages.fzf.options]
repo = "junegunn/fzf"
asset = "linux_amd64.tar.gz"
```

The scoped dir lives inside the store so the final rename never crosses volumes.
Ids must be a single normal path component and may not equal `versions.toml`.

## Code Structure

One package: a library plus a thin binary, in `foo.rs` + `foo/` module form.

```
src/
  main.rs         parse args, run, set the exit code
  cli/            argument definitions, one file per command
  ui.rs           the only module that prints
  config.rs       shared TOML read/write helpers
  config/         on-disk TOML and the commands that act on it
    registry.rs   store name -> path (config.toml)
    store.rs      one store: its directory, manifest and packages
    manifest.rs   versions.toml
    package.rs    package record and the add run: swap the result in
  engine/         Lua runtime: load a handler, call latest/install, option parsing, host API (fs, http, sh)
  scopedir.rs     random temp dir, removed on drop
  context.rs      every path, derived from one home directory
  error.rs        typed errors
  testutil.rs     shared test home and fixture copy (tests only)
assets/           embedded meta.lua, .luarc.json and handler template
tests/            Lua fixture handlers
```

Dependencies are mostly downward, with one meeting point:

```
cli -> ui -> config <-> engine -> scopedir, context, error
```

- Only `ui` prints; everything below returns values and errors.
- `engine` knows nothing about stores. `config/package.rs` is the only place that uses both: it
  drives one handler run and owns the scoped dir and the final swap.
- `engine` keeps resolved options as Lua values; `OptionMap` (plain TOML values) is only the
  manifest shape, built in `Handler::options`.
- A command's `run` only translates arguments into domain calls; any real logic lives below it.

## Cross-Cutting Rules

- **No mutable global state.** Paths come from the read-only `CTX`; tests point `GPM_HOME` at a temp home.
- **Errors.** Domain failures are variants of `Kind` so tests can match on them. `Error` adds
  context with `.context(|| ...)`. A failed item in a multi-item command is reported and the
  command continues.
- **Returned path.** `Handler::install` validates the path a handler returns (relative only, no
  `..` escape) and requires it to exist, then yields an absolute `PathBuf`. API paths are simply
  relative to the working directory.
- **Replacement is delete-then-move**, not atomic. A move failing after the delete is accepted as rare.
- **Cleanup.** `ScopeDir::create` makes the new directory the working directory; dropping it
  restores the previous one (Windows cannot delete a process's current directory) and then removes
  it, covering success, `?` and unwinding. A crash or abort can leave a `.tmp.<random>` directory
  under the store; delete it by hand.
- **Working directory.** For one package run gpm changes into the scoped dir and restores the
  previous directory before the scoped dir is removed (Windows cannot delete a process's current
  directory). Everything the host uses meanwhile is an absolute path, and packages run one at a time
  because the working directory is process-wide.
- **Versions** are opaque strings compared for inequality; no ordering.

## CLI Surface

```
gpm init
gpm store   add <name> [-p <path>] | remove <names>... | list
gpm handler add <name> | remove <names>... | list
gpm add <id> --handler <handler> --store <store> [-- handler options...]
gpm remove <ids>... --store <store>
gpm clone <ids>... --store <store> [-p <path>] [--rename <name>]
gpm update [ids...] --store <store> [--all] [-- handler options...]
gpm list --store <store>
gpm complete [words...]         (not implemented)
```

`--store` (`-s`) is required on `add`, `remove`, `clone`, `update`, and `list`. `add` also requires
`-H`. `clone` takes `-p` for the destination and `--rename` for a different filename
(single id only).

Handler options are `--<name> <value>`. A boolean flag takes no value. Options are parsed against
the handler's declaration. A `path` option resolves against the caller's cwd. `add` and `update`
take them after `--`. `update` also needs exactly one id.

`complete` is a placeholder and currently panics. Names and flags can change cheaply; the structure
above is what matters.

## Testing

- Unit tests live in the modules they test: `confine`, id validation, option parsing, and store
  removal.
- `src/testutil.rs` sets one temp `GPM_HOME` per test binary, copies the Lua fixtures from
  `src/engine/test/` once, and provides `in_dir` which holds the shared cwd lock. Tests call
  `ctx()` before loading a handler.
- Engine tests run the add and update pipeline with fixture handlers. Host API tests live beside
  each module in `src/engine/api/` and load plain Lua scripts from `src/engine/api/test/`
  (`fs.lua`, `http.lua`, `json.lua`, `sh.lua`). The `http` test uses a local TCP listener; tests
  never need the network.
