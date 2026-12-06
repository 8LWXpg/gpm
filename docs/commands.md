
# `gpm`

## Commands

```
Usage: gpm <COMMAND>

Commands:
  init      Initialize the package manager, creating the necessary directories [aliases: i]
  add       Add a new store [aliases: a]
  remove    Remove stores [aliases: r]
  list      List all stores [aliases: l]
  store     Manage packages in a store
  handler   Manage package handlers [aliases: h]
  generate  Generate shell completion scripts
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

### `init`

create the necessary directories

- `~/.gpm/`
- `~/.gpm/stores/`
- `~/.gpm/scripts/`

### `add`

Add a new store, default path is `~/.gpm/stores/<NAME>`

```
Usage: gpm add [OPTIONS] <NAME>

Arguments:
  <NAME>  Store name

Options:
  -p, --path <PATH>  Store path
  -h, --help         Print help
```

### `remove`

Remove stores

```
Usage: gpm remove [NAME]...

Arguments:
  [NAME]...  Store name

Options:
  -r, --registry  Remove registry only
  -h, --help  Print help
```

### `list`

List all stores

### `store`

Manage packages in a store, detailed documentation [here](./store.md)

```
Usage: gpm store <NAME> <COMMAND>

Commands:
  add     Add a package to the store [aliases: a]
  remove  Remove packages in the store [aliases: r]
  update  Update packages in the store [aliases: u]
  clone   Clone packages in the store to the current directory [aliases: c]
  list    List all packages in the store [aliases: l]
  help    Print this message or the help of the given subcommand(s)

Arguments:
  <NAME>  Store name

Options:
  -h, --help  Print help
```

### `handler`

Manage package handlers

```
Usage: gpm handler <COMMAND>

Commands:
  add     Add a new package handler [aliases: a]
  remove  Remove package handlers [aliases: r]
  list    List all package handlers [aliases: l]
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

### `generate`

Generate shell completion scripts

```
Usage: gpm generate <SHELL>

Arguments:
  <SHELL>  The shell to generate the completion script for [possible values: bash, elvish, fish, powershell, zsh]

Options:
  -h, --help  Print help
```
