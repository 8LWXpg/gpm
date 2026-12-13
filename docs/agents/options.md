# Handler options

How handler options are declared, resolved, stored and passed to Lua.
Read `engine.md` first for the runtime layout.

## Concepts

| Thing | Owner | Purpose |
|---|---|---|
| `options` table (Lua) | handler author | `name = { default, path?, help }`: the declaration |
| `OptionSpec` (Rust) | `engine/handlers.rs` | Declaration read once at load: name, default, path, help |
| `Options` (Rust) | `engine/handlers.rs` | Resolved values, `HashMap<String, mlua::Value>` |
| `OptionMap` (Rust) | `config/package.rs` | The same values as `BTreeMap<String, toml::Value>` for the manifest |
| `RunContext` (Rust) | `engine/ctx.rs` | `{ package_id, options }`, stored on the `Handler` for one run |
| `ctx.options` (Lua table) | `engine/ctx.rs` | The resolved map, copied into a Lua table |

Rules:

- The stored map is the **resolved value**. `update` does not apply defaults again.
- The engine does no defaulting when running a handler; it converts options and validates the
  path `install` returns.
- Options stay `mlua::Value` end to end. TOML is only the manifest format: `Handler::options`
  converts to `OptionMap`, and `base` is converted back on load.
- An empty string `path` value means "not given" and stays empty. Every other path value is absolute.

## Flows

```
add:     defaults + CLI overrides ──resolve(base=None)──▶ Options ──Handler::options──▶ manifest
update:  stored OptionMap + CLI    ──resolve(base=Some)──▶ Options ──Handler::options──▶ manifest
both:    Options ──copy──▶ ctx.options
```

`resolve_options` is the only place where the declaration and the command line meet.
`Handler::options` is the only place that builds TOML values from options.

## Declaring options in Lua

```lua
---@type gpm.Handler
return {
  options = {
    asset  = { "x64",  help = "release asset suffix" },
    strip  = { false,  help = "strip the binary" },
    jobs   = { 4,      help = "parallel jobs" },
    scale  = { 1.5,    help = "scale factor" },
    outdir = { ".",    path = true, help = "where to copy extra files" },
  },
  latest = function(ctx) ... end,
  install = function(ctx, version) ... end,
}
```

- The key is the option name and the key in `ctx.options`. The CLI flag is `--` + the name.
  Underscores are not translated to dashes.
- The first element is the required default. Its Lua type fixes the option type:
  - string: `"x64"`
  - integer: `4` (`math.type(v) == "integer"`)
  - number: `1.5` (`math.type(v) == "float"`)
  - boolean: `false` / `true`
- A boolean is a flag and takes no value. Passing it sets the value to the opposite of the
  declared default; it does not inspect the stored value.
- `path = true` is allowed on string options only. A non-empty value is resolved against the
  caller's cwd; `""` stays `""`.
- `help` is required. It is reserved for handler help and completion, which are not wired yet.
- Unknown fields in an option table are ignored. Lua table iteration order is unspecified;
  `OptionMap` sorts by name.

`meta.lua` defines the same contract as `gpm.Option`.

## Rust types

```rust
// engine/handlers.rs
#[derive(Debug, Clone)]
pub struct OptionSpec {
    pub name: String,
    pub default: Value,
    pub help: String,
    pub path: bool,
}

pub struct HandlerDef {
    pub latest: RegistryKey,
    pub install: RegistryKey,
    pub requires: Vec<String>,
    pub options: Vec<OptionSpec>,
}
```

`OptionSpec::from_table` reads `option[1]`, `option.path` and `option.help` by hand. It never
goes through `from_value`. Declaration errors are `Error::Lua` and name the field:

- `options.x.default: missing`
- `options.x.default: expected a string, integer, number or boolean`
- `options.x.path: only string options can be paths`
- `options.x.help: missing`

`OptionSpec` methods:

```rust
impl OptionSpec {
    pub fn is_flag(&self) -> bool;
    /// Parse one CLI string; path values use the current cwd.
    pub fn parse(&self, lua: &Lua, raw: &str) -> Result<Value>;
}
```

`parse` returns `Error::Options` for a bad type:

- `option '--jobs': expected integer, got 'abc'`
- `option '--scale': expected number, got 'abc'`

## resolve

```rust
// engine/handlers.rs
impl HandlerDef {
    /// Add: defaults are applied.
    pub fn parse_options(&self, lua: &Lua, args: &[String]) -> Result<HashMap<String, Value>> {
        self.resolve_options(lua, args, None)
    }

    /// Update: base is the stored map; no defaults are applied.
    pub fn resolve_options(
        &self,
        lua: &Lua,
        args: &[String],
        base: Option<&OptionMap>,
    ) -> Result<HashMap<String, Value>>;
}

// engine.rs
impl Handler {
    /// Load the script for one package run and resolve the options.
    pub fn load(name: &str, id: &str, args: &[String], base: Option<&OptionMap>) -> Result<Self>;
    pub fn latest(&self) -> Result<String>;
    pub fn install(&self, version: &str) -> Result<PathBuf>;
    /// Convert the resolved Lua values to TOML for the manifest.
    pub fn options(&self) -> Result<OptionMap>;
}
```

`Handler::load` calls `resolve_options` and stores the package id plus the resolved map in its
`RunContext`; `latest`/`install` read that state, so the caller never builds a context.
`HandlerDef` holds the loaded script itself: its `latest` / `install` registry keys plus the
`requires` / `options` declarations.
Loading happens before the scoped dir is created, so option paths use the caller's cwd.

Rules:

- `resolve_options` no longer takes a `cwd`: `OptionSpec::finish` reads
  `std::env::current_dir()` itself, only when it resolves a non-empty path value.
  `Handler::load` runs before the scoped dir is entered.
- Add (`base = None`): every declared name is inserted from its default. Defaults are resolved
  as paths too, so `outdir = { ".", path = true }` is stored as the caller's cwd.
- Update (`base = Some`): start from the stored map, apply CLI overrides, never apply defaults.
  A declared name missing from the result is `Error::MissingOption`:
  `missing option 'jobs' (pass --jobs <value>)`.
- Stored keys that are not in the declaration are kept and passed through to `ctx.options`.
- Stored path values are already absolute and are **not** resolved again. Only a CLI override
  goes through `parse` / `finish`.
- CLI tokenizer: `--name value`; a boolean is bare `--name`. A token that does not start with
  `--` is an error. A duplicate option is applied in order, last wins.
- Boolean flags set `!default`, not `--no-x` and not the stored value.

Not supported: `--name=value`, `--no-name`, and `name_with_underscore` → `--name-with-underscore`.

## CLI wiring

```rust
// cli/args.rs
pub struct AddArgs {
    pub id: String,
    #[clap(short = 'H', long)] pub handler: String,
    #[clap(short, long)] pub store: String,
    #[clap(trailing_var_arg = true, allow_hyphen_values = true)]
    pub options: Vec<String>,
}

pub struct UpdateArgs {
    pub ids: Vec<String>,
    #[clap(short, long)] pub store: Option<String>,
    #[clap(short, long)] pub all: bool,
    /// After `--`.
    #[clap(last = true, allow_hyphen_values = true)]
    pub options: Vec<String>,
}
```

- `add` takes handler options as trailing arguments; flags may come after the id.
- `update` takes handler options only after `--`, and only when exactly one id is named and
  `--all` is not set. Otherwise: `handler options need exactly one package`.
- `--all` with ids is rejected: `'--all' takes no package ids`.

## Command flow

```rust
// add
let h = Handler::load(&handler, id, &rest, None)?;   // defaults + CLI
h.check_requires()?;
let _scoped = ScopeDir::create(store)?;              // enters it; drop restores
let version = h.latest()?;
let result = h.install(&version)?;
// replace <store>/<id>, then save version + h.options()

// update (one package)
let h = Handler::load(&package.handler, id, &rest, Some(&package.options))?; // no defaults
h.check_requires()?;
let _scoped = ScopeDir::create(store)?;
let latest = h.latest()?;
if latest != package.version {
    let result = h.install(&latest)?;
    // replace <store>/<id>, then save version + h.options()
}
```

- `update` with no ids and no `--all` runs `latest` for every package and reports; it installs
  nothing and saves nothing.
- `--all` updates packages whose `latest` differs from the installed version.
- With ids, each package is checked and installed only if the version changed.
- Stored options are replaced only after a successful install, so overrides passed to an
  already-current package are not persisted.
- One failed package aborts the command; it is not collected with the others yet.

## Stored form

```toml
[packages.fzf]
handler = "gh"
version = "0.55.0"

[packages.fzf.options]
asset = "linux_amd64"
strip = false
jobs = 4
scale = 1.5
outdir = "C:\\Users\\me\\docs"
```

## Examples

Add with defaults:

```
$ gpm add fzf -s exe -H gh
# options: asset="x64" strip=false jobs=4 scale=1.5 outdir="<cwd>"
```

Add with overrides:

```
$ gpm add fzf -s exe -H gh --asset linux_amd64 --strip --jobs 8 --outdir ../docs
# outdir is stored as the absolute form of ../docs relative to the caller's cwd
```

Turn a default-true flag off:

```
# strip = { true } in the handler
$ gpm add fzf -s exe -H gh --strip
# stored strip = false: the flag writes !default
```

Check for updates:

```
$ gpm update -s exe
# pkg 0.55.0 -> 0.56.0   (nothing installed)
# pkg foo 1.0.0 is up to date
```

Update one package with overrides:

```
$ gpm update fzf -s exe -- --asset linux_arm64
# handler options are only accepted after `--`
```

Update everything outdated:

```
$ gpm update --all -s exe
```

Rejected:

```
$ gpm update --all -- --asset linux_arm64
error: handler options need exactly one package

$ gpm update a b -- --asset linux_arm64
error: handler options need exactly one package

$ gpm update nope -s exe
error: package 'nope' not found

$ gpm add fzf -s exe -H gh --jobs abc
error: option '--jobs': expected integer, got 'abc'

$ gpm update fzf -s exe -- --channel stable
error: package fzf: missing option 'channel' (pass --channel <value>)
```

Handler reading options:

```lua
install = function(ctx, version)
  local o = ctx.options
  http.download(("https://.../%s_%s.tar.gz"):format(version, o.asset), "pkg.tar.gz")
  sh.tar({ "-xf", "pkg.tar.gz" })
  if o.strip then sh.strip({ "fzf" }) end
  fs.copy("extra", o.outdir)     -- absolute, safe after the cwd switch
  return "fzf"
end,
```

## Tests

- `OptionSpec` loading: integer vs number default (`4` vs `1.5`), missing default, bad default
  type, `path` on non-string.
- `HandlerDef::parse_options` add: defaults applied, flag `!default`, path default and CLI path
  made absolute against the cwd, unknown flag, missing value, bad type.
- `HandlerDef::resolve_options` update: stored value kept, override replaces and is absolutized,
  missing declared name gives `MissingOption`, unknown stored key preserved, stored path not
  changed.
- Update pipeline: changed version installs and updates the record; same version is a no-op;
  a stored map missing a declared option fails.
- CLI parsing: `add` accepts flags after the id; `update` accepts multiple ids and options only
  after `--`.
- Lua round trip: `ctx.options` keeps string values; integer vs number is checked with
  `math.type` in the `context` fixture, and the `update` fixture checks a stored float.

## Checklist

- [x] `mlua` appears only under `engine/`.
- [x] `OptionSpec.default` is an `mlua::Value`; TOML is built only in `Handler::options`.
- [x] `engine/handlers.rs` has `OptionSpec`, `HandlerDef::parse_options`, and
      `HandlerDef::resolve_options`.
- [x] `config/package.rs` owns `OptionMap`; `engine` converts to and from it.
- [x] `cwd` is read before the scoped dir is entered; default and CLI paths are absolute.
- [x] Stored path values are not resolved again on update.
- [x] `cli/args.rs` puts update options after `--` and `cli/update.rs` rejects them unless
      exactly one package is named.
- [x] `Error::MissingOption`, `Error::Options` and `Error::PackageNotFound` exist.
- [x] Options are persisted only after a successful install.
- [x] `meta.lua` has `gpm.Option`.
- [ ] Handler help and completion read `OptionSpec.help`.
- [ ] `--name=value`, `--no-name`, and underscore-to-dash flags.
- [ ] Multi-package update continues after one failure.
