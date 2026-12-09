# gpm architecture

## Purpose

gpm keeps a set of *artifacts* (executables, config files, templates, whole directories) up to
date from wherever they come from (GitHub releases, a URL, a local file), without a hand-written
update routine per artifact.

Two things are fixed by design:

- **Fetching, unpacking and installing logic is not in the binary.** It lives in small Lua
  scripts, so a new way of handling artifacts needs no recompile.
- **Everything around that logic is in the binary:** state, version comparison, confinement,
  replacement, error reporting. Scripts stay short and the host stays testable.

## Concepts

| Term | Meaning |
|---|---|
| **package** | One installed artifact. Identified by an arbitrary **id**; its file or folder is `<store>/<id>`. |
| **store** | A directory gpm manages. Holds packages, a manifest and scratch space. Several stores may exist, at any paths. |
| **handler** | A Lua script that knows how to resolve, download and unpack one kind of package. Packages are classified by handler. Store and handler are independent. |
| **registry** | Global list of stores (`config.toml`). |
| **manifest** | Per-store record of its packages (`version.toml`). |
| **scoped dir** | Random temp directory a handler runs in; deleted when dropped. |

### How the concepts relate

Ownership runs top to bottom, with one cross-link between the two halves:

```
gpm home (~/.gpm)
├── registry (config.toml)        lists  ──▶  store   (1 : N)
└── handlers/                     holds  ──▶  handler (1 : N)

store (a directory)
├── manifest (version.toml)       holds  ──▶  package record (1 : N)
├── <id>                          the installed artifact, one per record
└── .tmp/                         holds  ──▶  scoped dir, one per running install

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
2. The host loads the handler and builds the context from the id, the stored options, the
   installed version and a scoped dir.
3. The scoped dir is created under the store's `.tmp/`; it is the only place the script works.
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
| `install(ctx, version)`: work inside `ctx.tmp`, return one relative path | Create and delete the scoped dir; validate the returned path; replace `<store>/<id>`; write the manifest |
| Declare `options` it needs | Parse options from the command line; complete them in the shell |
| Declare `requires` (external tools) | Check the tools exist on PATH before `install` |
| Call `http`, `fs`, `sh` | Implement them, confined to `ctx.tmp`; check exit codes (`sh` raises on non-zero) |

Rules that follow from this:

- A handler returns a single file or folder. Several files means several packages.
- The result is renamed to `<id>` by the host, so scripts do not care about the destination name.
- Scripts never touch the store, the manifest or the registry.

### Handler contract

Authoritative definition: `assets/meta.lua` (LuaLS annotations, written to `~/.gpm/lib/` by `init`).
Its table structure may change; `api` versions it.

```lua
---@type gpm.Type
return {
	api = 1,
	requires = { "tar" },
	options = {
		{ name = "repo", positional = true, required = true, help = "owner/name" },
		{ name = "asset", required = true },
	},
	latest = function(ctx)
		return http.get_json("https://api.github.com/repos/" .. ctx.options.repo .. "/releases/latest").tag_name
	end,
	install = function(ctx, version)
		local url = ("https://github.com/%s/releases/download/%s/%s"):format(ctx.options.repo, version, ctx.options.asset)
		local file = http.download(url)
		sh.tar("-xf", file)
		return fs.find("**/" .. ctx.name)
	end,
}
```

- The script's cwd is `ctx.tmp`; every path argument is relative to it.
- The top level of the script is evaluated without side effects (`Inspect` mode) to read
  `api`, `requires` and `options` for argument parsing and completion.
- Runtime is Lua 5.4. Side effects go through the host API only.

## Lifecycle

**add** `gpm add <id> <handler> -s <store> [handler options]`
1. Open the store; reject an existing id.
2. Load the handler (Inspect), check `api`, parse options against its declaration.
3. Check `requires`.
4. `latest` -> create scoped dir -> `install(ctx, latest)` -> validate the path -> delete the old
   `<store>/<id>` if any -> rename the result into place.
5. Record handler, version and options in the manifest; save.

**update** `gpm update [ids] [-s <store>] [--all]`
- No ids, no `--all`: run `latest` for every package and report; change nothing.
- `--all`: update every package where `latest != installed`.
- With ids: update those. Per package: steps 3-5 of add, using the stored options.

**remove** `gpm remove <ids> -s <store>`: delete `<store>/<id>`, drop the manifest entry.

## On-disk layout

```
~/.gpm/                          (override with $GPM_HOME)
├── config.toml                  registry: store name -> path
├── stores/                      default location of new stores
├── handlers/                    <name>.lua, one per handler
└── lib/meta.lua                 editor definitions, rewritten by `init`

<store>/
├── version.toml                 manifest
├── .tmp/                        scoped dirs, one per running install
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

One package: a library plus a thin binary. Module form is `foo.rs` + `foo/` (no `mod.rs`).

```
src/
  main.rs               parse args, build Context, run, map error to exit code
  lib.rs
  context.rs            Context { home }: all paths derive from it; no global statics
  error.rs              typed domain errors + anyhow Result
  pathutil.rs           confine(base, rel), remove_any
  scoped_dir.rs         ScopedDir: random-named temp dir, removed on Drop
  assets.rs             embedded meta.lua, handler template, prelude
  ui.rs                 the only module that prints
  package.rs            Package { handler, version, options }, id validation

  config.rs             on-disk TOML models
  config/registry.rs      config.toml
  config/manifest.rs      version.toml

  store.rs              Store { name, path, manifest }: create/open/destroy, package insert/remove

  handlers.rs           HandlerDef, discovery, create/remove script files
  handlers/options.rs   OptionSpec, parse CLI words, complete

  engine.rs             LoadedHandler: load script, call latest/install
  engine/runtime.rs       Lua 5.4 state, sandbox, Inspect/Run modes
  engine/ctx.rs           gpm.Context table
  engine/prelude.rs       embedded Lua helper modules (gpm.github, ...)
  engine/api.rs           registers the host API
  engine/api/{fs,http,sh}.rs

  install.rs            add / check / update pipeline; Outcome, Status
  install/path.rs         validate the returned path
  install/swap.rs         delete old, rename new

  cli.rs                App, TopCommand, `Run` trait, dispatch
  cli/complete.rs         `gpm complete`
  cli/cmd.rs
  cli/cmd/{init,store,handler,add,remove,update,list}.rs

assets/                 meta.lua, handler_template.lua, prelude/*.lua
tests/                  integration tests (temp home, fixture handlers)
```

### Dependency rules

Layers, lowest first; a module may use only layers below it:

`error`, `pathutil`, `scoped_dir`, `assets`, `context`
-> `package`, `config`, `handlers`
-> `store`, `engine`
-> `install`
-> `ui`
-> `cli`

- Only `ui` prints. Everything below returns values and errors; `cli` hands them to `ui`.
- `engine` knows nothing about stores or manifests: it takes a handler name, a `RunContext` and
  returns strings.
- `install` is the only module that touches both `engine` and `store`.
- `config` is used only by `store` and by the `store list` command.
- A command's `run` only translates arguments into domain calls and results into `ui` calls.
  Logic beyond a few lines belongs in `store` or `install`.

## Cross-cutting rules

- **No global state.** Paths come from `Context`; tests use a temp home.
- **Errors.** Domain failures are variants of `Error` so tests can match on them; the rest travel
  as `anyhow`. Failure in one item of a multi-item command is reported and the command continues,
  but the exit code is non-zero if anything failed.
- **Confinement.** Handler paths go through `pathutil::confine`: relative only, no `..` escape.
  The returned path must also exist.
- **Replacement is delete-then-move**, not atomic. A move failing after the delete is accepted as rare.
- **Cleanup.** `ScopedDir` removes itself on drop, covering success, `?` and unwinding. Stale
  dirs from crashes or aborts are swept by age on creation.
- **Versions** are opaque strings compared for inequality; no ordering.

## CLI surface

```
gpm init
gpm store   add <name> [-p <path>] | remove <names>... | list
gpm handler add <name> | remove <names>... | list
gpm add <id> <handler> -s <store> [handler options...]
gpm remove <ids>... -s <store>
gpm update [ids...] [-s <store>] [--all]
gpm list [-s <store>]
gpm complete <words...>
```

`-s` is required except on `update` and `list`. Handler options are the trailing words, parsed
against the handler's declaration. `complete` is dynamic so handlers unknown at compile time
complete too. Names and flags can change cheaply; the structure above is what matters.

## Testing

- Unit tests for the pure parts: `confine`, id validation, option parse/complete, manifest round trip.
- Integration tests build a temp `Context`, create a store, and run `install` with fixture
  handlers that use only `fs` and `sh`, so tests never need the network.
- `http` stays thin; the GitHub helper is tested against recorded JSON.

## Build order

1. `context`, `pathutil`, `package`, `ui`
2. `config`, `store`
3. `handlers`, `init`, `store` and `handler` commands (no Lua yet)
4. `engine` load only (`Inspect`)
5. `handlers::options`, `complete`
6. `engine` run: `fs`, `sh`, then `prelude`, then `http`
7. `scoped_dir`, `install/{path,swap}`, `install`
8. `add`, `remove`, `update`, `list`
9. Real handlers (GitHub helper, port existing scripts), error messages, README

## Open questions

- Final names for store, handler and the handler directory.
- How strictly to sandbox Lua (drop `io` and `os.execute`, or leave them).
- Version policy for `api` and when the table shape may break.
- Whether `latest` results should be cached during a single `update` run.
