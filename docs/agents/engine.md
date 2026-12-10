# Task: implement the `engine` module

Read first: `docs/architecture.md`, `assets/meta.lua` (authoritative for the contract and host API),
`assets/handler_template.lua` (the reference handler), and the current `src/engine.rs` +
`src/engine/**` skeletons.

Use the architecture's names (**handler**, **store**). Rename leftovers (`type`, `vault`) only
inside the files you touch.

## Scope

Replace every `todo!()` in `src/engine.rs` and `src/engine/**`
(`runtime.rs`, `ctx.rs`, `api.rs`, `api/{fs,http,sh}.rs`, tests in `tests.rs`).
Delete `engine/prelude.rs`: embedded helper modules were dropped.

Out of scope: option parsing/completion, the install pipeline, stores, CLI.

## Design

- One plain Lua 5.4 state (`mlua`, `lua54` + `vendored`, `Lua::new()`) per `LoadedHandler`.
  Handlers are trusted code: **no sandbox**.
- **One `LoadedHandler` is one package run.** The host loads the handler fresh for each package and
  calls `latest` and `install` on that same instance; `install` is only ever called after `latest`.
- **The engine knows nothing about temp dirs.** The caller makes the package's temp dir the process
  working directory before calling `latest`/`install` and restores it afterwards. Host API
  functions are therefore stateless: relative paths and `sh` use the process cwd. Never call
  `set_current_dir` inside the engine.
- `load(name)` resolves the script through the global `CTX`; no directory is passed.

## Behaviour

**`load`**: read the handler script (missing: `NotFound`), evaluate it with the path as chunk name,
expect a table. Ignore unknown keys. Fields:
- `requires`: optional array of strings
- `options`: optional array of `{ name, kind?, positional?, required?, default?, help? }`, built into
  `OptionSpec` (`kind` default `"string"`; `default` becomes `toml::Value`)
- `latest`, `install`: required functions, kept as `mlua::RegistryKey`

Errors name the field (`options[2].kind: ...`).

**`latest(rc)` / `install(rc, version)`**: call with the context table; the result must be a
non-empty string, returned unchanged (path validation belongs to the caller).

**`RunContext::to_lua`**: `{ name, options, platform = { os, arch } }`. `os` is
`"linux"|"windows"|"macos"`; `arch` is `std::env::consts::ARCH`. Options convert from `toml::Value`
recursively.

**Host API** (names and shapes per `meta.lua`; relative paths are relative to the cwd):
- `fs.find(glob)`: `glob` crate, sorted, first match; raise if none
- `fs.exists(path)`, `fs.sha256(path)` (lowercase hex), `fs.copy(src, dst?)` (file or directory,
  `dst` defaults to `./<src file name>`, returns `dst`)
- `http.get_text(url)`, `http.get_json(url)` (via `mlua` `serialize` + `serde_json`; `null` is
  `nil`), `http.redirect(url)` (no redirect following; first `Location` of a 3xx, else `nil`),
  `http.download(url, name)` (stream the body to `name`, return `name`). Non-2xx raises with status
  and URL. Use `ureq` with a `User-Agent: gpm/<version>`.
- `sh.<tool>(...)`: `sh` is a table whose `__index` returns a runner for any key. Run
  `Command::new(tool).args(args)` directly (no shell), stdout/stderr captured. Return
  `{ code, stdout, stderr }`; non-zero exit raises with tool, code and stderr; a missing tool
  raises with the tool name.

## Lua files

| File | Role | Your job |
|---|---|---|
| `assets/meta.lua` | Contract and host API docs for LuaLS | Do not change the contract's shape. You may fix doc comments where the implementation makes behaviour concrete; list each change in the report. |
| `assets/handler_template.lua` | Working local-file handler, written by `gpm handler add` | Must load and run correctly through your engine (tested below). |
| `tests/fixtures/handlers/*.lua` | Fixture handlers for tests | Real `.lua` files, not inline Rust strings, annotated with `---@type gpm.Handler`. |

- Use tabs in Lua files, like the rest of the repo.
- Lua errors (syntax, `error()`, `assert`) become a flat `Error` whose message keeps the Lua
  message and its `file:line` position; do not rewrite it.
- Add `.luarc.json` at the repo root (`runtime.version` `Lua 5.4`, `workspace.library` `["assets"]`)
  so LuaLS type-checks the template and fixtures against `meta.lua`.

## Rules

- Follow the error convention in `docs/architecture.md`: flat `Error` enum, add leaf variants as
  needed (e.g. `Lua`, `Http`), `.context(|| ...)` for prefixes, `.at(path)` last resort.
- No mutable global state, no printing, no `unwrap`/`expect` outside tests.
- New dependencies allowed: `serde_json` and `mlua`'s `serialize` feature. Ask before anything else.
- Match existing style (tabs, `rustfmt`).

## Tests

In `src/engine/tests.rs`, using fixtures from `tests/fixtures/handlers/`. No network.

The process cwd is global, so tests that run a handler go through one helper that takes a static
`Mutex`, sets the cwd to a fresh temp dir, runs the closure, and restores the cwd even on panic.

- the template: load `handler_template.lua` and check its definition (one positional, required
  `path` option of kind `path`); run it end to end on a temp file: `latest` is a 12-character
  hash, `install` returns the copied file name, and the file changing between the two fails
- `meta.lua` and the runtime agree: `http` has `get_json`, `get_text`, `redirect`, `download`;
  `fs` has `find`, `exists`, `sha256`, `copy`; `sh` indexes any name
- a handler that fails with `error("boom")` reports `boom` with its position
- `load`: valid fixture and defaults; missing `latest`, bad `kind` each error
- `latest`/`install`: a fixture using `ctx.name`, `ctx.options`, `ctx.platform`; a file written by
  `latest` is visible in `install`
- `fs`: `find` order and no-match, `sha256("abc")` is
  `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`, `copy`
- `sh`: `echo` and `false`; skipped when the tools are not on PATH
- `http`: a `std::net::TcpListener` on localhost serving fixed responses for each function

## Done when

No `todo!()` left in scope; `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` pass. If
`lua-language-server` is installed, `lua-language-server --check .` reports nothing for the Lua
files. Report what you did, decisions where this document was silent, deviations, new
dependencies, anything unfinished.
