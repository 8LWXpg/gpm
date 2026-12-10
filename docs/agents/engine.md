# Task: implement the `engine` module

Read first: `docs/architecture.md`, `assets/meta.lua` (authoritative for the contract and host API),
`assets/handler_template.lua` (the reference handler), and the current `src/engine.rs` +
`src/engine/**` skeletons.

Use the architecture's names (**handler**, **store**). The skeleton may still say
`types`/`LoadedType`; rename only inside the files you touch.

## Scope

Replace every `todo!()` in `src/engine.rs` and `src/engine/**`. Out of scope: option
parsing/completion, `install/*`, `store`, CLI, the real content of `assets/prelude/github.lua`.

## Design

- One plain Lua 5.4 state (`mlua`, `lua54` + `vendored`, `Lua::new()`) per `LoadedHandler`.
  Handlers are trusted code: **no sandbox**.
- **No `Mode`.** `LoadedHandler::load(ctx, name)` evaluates the script once; the result serves both
  for reading declarations and for running. Remove `Mode` and `register_stubs`.
- The host API needs a temp dir only while running. `Runtime` holds
  `pub type TmpSlot = Rc<RefCell<Option<PathBuf>>>`, passed to every `register`. `latest` and
  `install` set it from `rc.tmp` for the call and clear it afterwards. An API function called while
  it is empty raises `"<name> is only available while a handler runs"`.
- Never call `set_current_dir`. API paths are `tmp.join(rel)` and `sh` spawns with `current_dir(tmp)`.

## Behaviour

**`load`**: read `handlers::script_path(ctx, name)` (missing: `NotFound`), evaluate it with the
path as chunk name, expect a table. Ignore unknown keys. Fields:
- `requires`: optional array of strings
- `options`: optional array of `{ name, kind?, positional?, required?, default?, help? }`, built into
  `OptionSpec` (`kind` default `"string"`; `default` becomes `toml::Value`)
- `latest`, `install`: required functions, kept as `mlua::RegistryKey`

Errors name the field (`options[2].kind: ...`).

**`latest(rc)` / `install(rc, version)`**: call with the context table; the result must be a
non-empty string, returned unchanged (path validation belongs to `install::path`).

**`RunContext::to_lua`**: `{ name, options, tmp, installed, platform = { os, arch } }`. `installed`
is `nil` when `None`; `os` is `"linux"|"windows"|"macos"`; `arch` is `std::env::consts::ARCH`.

**Prelude**: put each `prelude::MODULES` entry in `package.preload`.

**Host API** (names and shapes per `meta.lua`; paths relative to `tmp`):
- `fs.find(glob)`: `glob` crate, sorted, first match relative to `tmp`; raise if none
- `fs.exists(path)`, `fs.sha256(path)` (lowercase hex), `fs.copy(src, dst?)` (file or directory,
  `dst` defaults to the file name, returns `dst`)
- `http.get_text(url)`, `http.get_json(url)` (via `mlua` `serialize` + `serde_json`; `null` is
  `nil`), `http.redirect(url)` (no redirect following; first `Location` of a 3xx, else `nil`),
  `http.download(url)` (stream into `tmp`; name from `Content-Disposition` or the last URL
  segment; returns the relative name). Non-2xx raises with status and URL. Use `ureq` with a
  `User-Agent: gpm/<version>`.
- `sh.<tool>(...)`: `sh` is a table whose `__index` returns a runner for any key. Run
  `Command::new(tool).args(args)` directly (no shell), stdout/stderr captured. Return
  `{ code, stdout, stderr }`; non-zero exit raises with tool, code and stderr.

## Lua files

The engine's real input is Lua, so treat these files as part of the work:

| File | Role | Your job |
|---|---|---|
| `assets/meta.lua` | Contract and host API docs for LuaLS | Do not change the contract's shape. You may fix doc comments where the implementation makes behaviour concrete (e.g. absolute paths are used as given); list each change in the report. |
| `assets/handler_template.lua` | Working local-file handler, written by `gpm handler add` | Must load and run correctly through your engine (tested below). |
| `assets/prelude/*.lua` | Helper modules for `require("gpm.<name>")` | Must load via `require`; the stub's `error("todo")` surfaces as a clean error. |
| `tests/fixtures/handlers/*.lua` | Fixture handlers for tests | Create these as real `.lua` files, not inline Rust strings. Annotate with `---@type gpm.Handler`. |

- Every Lua file is embedded or read as UTF-8 text; use tabs, like the rest of the repo.
- Lua errors (syntax, `error()`, `assert`) become a flat `Error` whose message keeps the Lua
  message and its `file:line` position; do not rewrite it.
- Add `.luarc.json` at the repo root (`runtime.version` `Lua 5.4`, `workspace.library` `["assets"]`)
  so LuaLS type-checks the template and fixtures against `meta.lua`.

## Rules

- Follow the error convention in `docs/architecture.md`: flat `Error` enum, add leaf variants as
  needed (e.g. `Lua`, `Http`), `.context(|| ...)` for prefixes, `.at(path)` last resort.
- No global state, no printing, no `unwrap`/`expect` outside tests.
- New dependencies allowed: `serde_json` and `mlua`'s `serialize` feature. Ask before anything else.
- Match existing style (tabs, `rustfmt`).

## Tests

`tests/engine.rs`, using a temp `Context` and the Lua fixtures from `tests/fixtures/handlers/`
(a helper copies them into the temp handlers dir). No network.
- the template: load `handler_template.lua` and check its `HandlerDef` (one positional, required
  `path` option of kind `path`); run it end to end on a temp file: `latest` is a 12-character
  hash, `install` returns the copied file name, and the file changing between the two fails
- `meta.lua` and the runtime agree: in run mode `http` has `get_json`, `get_text`, `redirect`,
  `download`; `fs` has `find`, `exists`, `sha256`, `copy`; `sh` indexes any name
- `require("gpm.github")` loads; a handler that fails with `error("boom")` reports `boom` with its
  position
- `load`: valid fixture and defaults; missing `latest`, bad `kind` each error
- `latest`/`install`: a fixture using `ctx.name`, `ctx.options`, `ctx.platform`; API call outside a
  run raises
- `fs`: `find` order and no-match, `sha256("abc")` is
  `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`, `copy`
- `sh`: `#[cfg(unix)]` with `echo` and `false`
- `http`: a `std::net::TcpListener` on localhost serving fixed responses for each function

## Done when

No `todo!()` left in scope; `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` pass. If
`lua-language-server` is installed, `lua-language-server --check .` reports nothing for the Lua files. Report
what you did, decisions where this document was silent, deviations, new dependencies, anything
unfinished.
