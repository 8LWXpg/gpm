# gpm

```
Usage: gpm <COMMAND>

Commands:
  init        Create the directories gpm needs [alias: i]
  store       Manage stores [alias: s]
  handler     Manage package handlers [alias: h]
  add         Add a package to a store [alias: a]
  remove      Remove packages from a store [alias: r]
  clone       Clone packages to a directory [alias: c]
  update      Check for updates, or update packages [alias: u]
  list        List packages [alias: l]
  completion  Prints shell completion
  help        Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

## General

### `init`

Create the directories and files `gpm` needs.

```
Usage: gpm init

Options:
  -h, --help  Print help
```

Created files and directories:

- `~/.gpm/`
- `~/.gpm/config.toml`
- `~/.gpm/handlers/`
- `~/.gpm/stores/`
- `~/.gpm/lib/meta.lua`
- `~/.gpm/.luarc.json`
- `~/.gpm/.gitignore`

## Store

### `store`

Manage stores.
See [store](./store.md) for `store add`, `store remove`, and `store list`.

```
Usage: gpm store <COMMAND>

Commands:
  add     Create a store [alias: a]
  remove  Remove stores and their packages [alias: r]
  list    List all stores [alias: l]
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

## Handlers

### `handler`

Manage package handlers.
See [handler](./handler.md) for the handler API and `handler add`, `handler remove`, and `handler list`.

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

## Packages

Package commands are top-level commands: `add`, `remove`, `clone`, `update`, and `list`.
See [package](./package.md) for their usage, examples, and the `versions.toml` manifest.

## Completion

### `completion`

Print the shell completion script for a shell. Add the output to your shell profile to enable completion.

```
Usage: gpm completion <SHELL>

Arguments:
  <SHELL>  [possible values: powershell, bash, zsh, fish]

Options:
  -h, --help  Print help
```

