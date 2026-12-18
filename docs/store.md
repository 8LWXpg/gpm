# `store`

Manage stores.

A store is a directory managed by `gpm`.
It holds installed packages and a `versions.toml` manifest.

The registry at `~/.gpm/config.toml` maps store names to directories.
Set `GPM_HOME` to use another home directory.

## Layout

```
~/.gpm/
├── config.toml
└── stores/
    └── tools/
        ├── versions.toml
        ├── fzf
        └── mytool/
```

```toml
# ~/.gpm/config.toml
[stores]
tools = "/home/user/.gpm/stores/tools"
```

## Commands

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

### `add`

Create a store and add it to the registry.

```
Usage: gpm store add [OPTIONS] <NAME>

Arguments:
  <NAME>  Store name

Options:
  -p, --path <PATH>  Store directory [default: <home>/stores/<NAME>]
  -h, --help         Print help
```

- Default path is `~/.gpm/stores/<NAME>`.
- Use `-p <PATH>` to specify directory path.
- An existing plain directory is adopted.
- Error if the name is already registered.
- Error if the directory already has a `versions.toml`.

### `remove`

Remove stores, space separated.

```
Usage: gpm store remove [NAMES]...

Arguments:
  [NAMES]...  Store names

Options:
  -h, --help  Print help
```

- Remove every package in the store.
- Delete `versions.toml`.
- Remove the directory only if it is empty.
- If a package fails to remove, keep the store and its registry entry.
- Report unknown store names.

### `list`

List all stores, sorted by name.

```
Usage: gpm store list

Options:
  -h, --help  Print help
```

## `versions.toml`

The manifest records each package by id:

```toml
[packages.fzf]
handler = "gh_tar"
version = "0.55.0"

[packages.fzf.options]
repo = "junegunn/fzf"
asset = "linux_amd64.tar.gz"
```

## Package Ids

- A package id must be a single normal path component.
- It must not be `versions.toml`.
- The installed file or folder is `<store>/<id>`.

Package commands are top-level commands.
See [commands](./commands.md) for `add`, `remove`, `clone`, `update`, and `list`.
