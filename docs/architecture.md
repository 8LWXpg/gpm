# gpm architecture

## Purpose

gpm keeps a set of *artifacts* (executables, config files, templates, whole directories) up to
date from wherever they come from (GitHub releases, a URL, a local file), without a hand-written
update routine per artifact.

Two things are fixed by design:

- **Fetching, unpacking and installing logic is not in the binary.** It lives in small Lua
  scripts, so a new way of handling artifacts needs no recompile.
- **Everything around that logic is in the binary:** state, version comparison, path validation,
  replacement, error reporting. Scripts stay short and the host stays testable.

## Concepts

| Term | Meaning |
|---|---|
| **package** | One installed artifact. Identified by an arbitrary **id**; its file or folder is `<store>/<id>`. |
| **store** | A directory gpm manages. Holds packages, a manifest and scratch space. Several stores may exist, at any paths. |
| **handler** | A Lua script that knows how to resolve, download and unpack one kind of package. Packages are classified by handler. Store and handler are independent. |
| **registry** | Global list of stores (`config.toml`). |
| **manifest** | Per-store record of its packages (`version.toml`). |
| **scoped dir** | Random temp directory that is the working directory of one package run, shared by `latest` and `install`; created at the start, deleted at the end. |

### How the concepts relate

Ownership runs top to bottom, with one cross-link between the two halves:

```
gpm home (~/.gpm)
├── registry (config.toml)        lists  ──▶  store   (1 : N)
└── handlers/                     holds  ──▶  handler (1 : N)

store (a directory)
├── manifest (version.toml)       holds  ──▶  package record (1 : N)
├── <id>                          the installed artifact, one per record
└── .tmp/                         holds  ──▶  scoped dir, one per package run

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
3. The scoped dir is created under the store's `.tmp/` and becomes the working directory; it is
   the only place the script works.
4. The handler returns one path inside the scoped dir. The host validates it and renames it
   onto `<store>/<id>`.
5. The scoped dir is dropped and deleted, and the manifest record gets the new version.

Each level knows only the level directly below it, apart from the by-name package-to-handler
link. That is why `store` and `engine` sit side by side in the code layers, and `install` is the
only module that joins them.

## Host and script boundary

The handler answers *what is the newest version* and *how do I produce the files*.
The host does everything else.

| Handler (Lua) | Host (Rust) |
|---|---|
| `latest(ctx)`: return a version string | Decide whether an update is needed (plain inequality with the installed version) |
| `install(ctx, version)`: work in the current directory, return one relative path | Create the scoped dir, make it the working directory, delete it afterwards; validate the returned path; replace `<store>/<id>`; write the manifest |
| Declare `options` it needs | Parse options from the command line; complete them in the shell |
| Declare `requires` (external tools) | Check the tools exist on PATH before `install` |
| Call `http`, `fs`, `sh` | Implement them, relative to the working directory; check exit codes (`sh` raises on non-zero) |

Rules that follow from this:

- A handler returns a single file or folder. Several files means several packages.
- The result is renamed to `<id>` by the host, so scripts do not care about the destination name.
- Scripts never touch the store, the manifest or the registry.

### Handler contract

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
		return http.get_json("https://api.github.com/repos/" .. ctx.options.repo .. "/releases/latest").tag_name
	end,
	install = function(ctx, version)
		local url = ("https://github.com/%s/releases/download/%s/%s"):format(ctx.options.repo, version, ctx.options.asset)
		local file = http.download(url, ctx.options.asset)
		sh.tar("-xf", file)
		return fs.find("**/" .. ctx.name)
	end,
}
```

- The working directory is the scoped dir, shared by `latest` and `install` of the same package
  and created before `latest` runs. Relative paths and `sh` refer to it; there is no `ctx.tmp`.
  `install` always runs after `latest`, so it can use files `latest` left behind.
- The script is evaluated on load, and the host loads it again for each package, so a loaded
  handler serves exactly one package run; its top level declares `requires` and `options`,
  which the host reads for argument parsing and completion.
- Each option is `name = { default, path?, help }`. The type of `default` is the option's type
  (string, integer, number or boolean); a boolean is a flag and takes no value on the command
  line. `path = true` (string options only) resolves the value against the caller's cwd before
  the host switches into the scoped dir.
- Runtime is Lua 5.4. Handlers are trusted code; there is no sandbox.

## Lifecycle

**add** `gpm add <id> --handler <handler> --store <store> [handler options]`
1. Open the store; reject an existing id.
2. Load the handler, parse options against its declaration.
3. Check `requires`.
4. In a fresh scoped dir used as the working directory: `latest` -> `install(ctx, latest)` -> validate the path -> delete the old
   `<store>/<id>` if any -> rename the result into place.
5. Record handler, version and options in the manifest; save.

**update** `gpm update [ids] [--store <store>] [--all]`
- No ids, no `--all`: run `latest` for every package and report; change nothing.
- `--all`: update every package where `latest != installed`.
- With ids: update those. Per package: steps 3-5 of add, using the stored options.

**remove** `gpm remove <ids> --store <store>`: delete `<store>/<id>`, drop the manifest entry.

## On-disk layout

```
~/.gpm/                          (override with $GPM_HOME)
├── config.toml                  registry: store name -> path
├── stores/                      default location of new stores
├── handlers/                    <name>.lua, one per handler
└── lib/meta.lua                 editor definitions, rewritten by `init`

<store>/
├── version.toml                 manifest
├── .tmp/                        the running package's scoped dir
└── <id>                         installed package (file or folder)
```

```toml
# version.toml
[packages.fzf]
handler = "gh_tar"
version = "0.55.0"

[packages.fzf.options]
repo = "junegunn/fzf"
asset = "linux_amd64.tar.gz"
```

The scoped dir lives inside the store so the final rename never crosses volumes.
Ids may not start with `.` or equal `version.toml`.

## Code structure

One package: a library plus a thin binary, in `foo.rs` + `foo/` module form.

```
src/
  main.rs         parse args, run, set the exit code
  cli/            argument definitions, one file per command
  ui.rs           the only module that prints
  install/        add / check / update pipeline: validate the result, swap it in
  store.rs        one store: its directory, manifest and packages
  engine/         Lua runtime: load a handler, call latest/install, host API (fs, http, sh)
  handlers/       handler files and their option parsing
  config/         on-disk TOML: registry and manifest
  package.rs      package record
  scopedir.rs   random temp dir, removed on drop
  pathutil.rs     path confinement
  context.rs      every path, derived from one home directory
  error.rs        typed errors
assets/           embedded meta.lua and handler template
tests/            integration tests
```

Each layer uses only the ones below it:

```
cli -> ui -> install -> store, engine -> config, handlers, package -> context, error, pathutil, scopedir
```

- Only `ui` prints; everything below returns values and errors.
- `engine` knows nothing about stores. `install` is the only module that uses both.
- A command's `run` only translates arguments into domain calls; any real logic lives below it.

## Cross-cutting rules

- **No mutable global state.** Paths come from the read-only `CTX`; tests point `GPM_HOME` at a temp home.
- **Errors.** Domain failures are variants of `Error` so tests can match on them; the rest travel
  as `anyhow`. Failure in one item of a multi-item command is reported and the command continues,
  but the exit code is non-zero if anything failed.
- **Returned path.** The path a handler returns goes through `pathutil::confine` (relative only,
  no `..` escape) and must exist. API paths are simply relative to the working directory.
- **Replacement is delete-then-move**, not atomic. A move failing after the delete is accepted as rare.
- **Cleanup.** `ScopedDir` is only created and dropped: it removes itself on drop, covering
  success, `?` and unwinding. A crash or abort can leave a directory under `<store>/.tmp`; delete it by hand.
- **Working directory.** For one package run gpm changes into the scoped dir and restores the
  previous directory before the scoped dir is removed (Windows cannot delete a process's current
  directory). Everything the host uses meanwhile is an absolute path, and packages run one at a time
  because the working directory is process-wide.
- **Versions** are opaque strings compared for inequality; no ordering.

## CLI surface

```
gpm init
gpm store   add <name> [-p <path>] | remove <names>... | list
gpm handler add <name> | remove <names>... | list
gpm add <id> --handler <handler> --store <store> [handler options...]
gpm remove <ids>... --store <store>
gpm update [ids...] [--store <store>] [--all]
gpm list [--store <store>]
gpm complete <words...>
```

`--store` is required except on `update` and `list`; `add` also requires `--handler` (`-H`).
Handler options are `--<name> <value>` (a boolean flag takes no value), parsed against the handler's
declaration and resolved against the caller's cwd when the option is declared `path`. `complete`
is dynamic so handlers unknown at compile time complete too. Names and flags can change cheaply;
the structure above is what matters.

## Testing

- Unit tests for the pure parts: `confine`, id validation, option parse/complete, manifest round trip.
- Integration tests build a temp `Context`, create a store, and run `install` with fixture
  handlers that use only `fs` and `sh`, so tests never need the network.
- `http` stays thin; the GitHub helper is tested against recorded JSON.

## Build order

1. `context`, `pathutil`, `scopedir`, `package`, `ui`
2. `config`, `store`
3. `handlers`, `init`, `store` and `handler` commands (no Lua yet)
4. `engine` load
5. `handlers::options`, `complete`
6. `engine` run: `fs`, `sh`, then `http`
7. `install/{path,swap}`, `install`
8. `add`, `remove`, `update`, `list`
9. Real handlers (GitHub helper, port existing scripts), error messages, README

## Open questions

- Final names for store, handler and the handler directory.
- Whether `latest` results should be cached during a single `update` run.
