# Package

A package is one installed file or folder in a store, where its id is the file or folder name inside the store.

The store's `versions.toml` manifest records each package by id.

## `versions.toml`

The manifest records each package:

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

## Commands

Package commands are top-level commands.

### `add`

Add a package to a store.

```
Usage: gpm add --handler <HANDLER> --store <STORE> <ID> [-- <OPTIONS>...]

Arguments:
  <ID>          Package id (the file/folder name inside the store)
  [OPTIONS]...  Handler-specific options after `--`

Options:
  -H, --handler <HANDLER>  Package handler
  -s, --store <STORE>      Store to add to
  -h, --help               Print help
```

- `<ID>` must be one normal path component.
- `<ID>` may not be `versions.toml`.
- Handler options are `--<name> <value>`.
- Pass handler options after `--`.
- A boolean option is a flag and takes no value.
- Handler options depend on the handler declaration. See [handler](./handler.md).

Example:

```shell
gpm add mytool -H local -s tools -- --path ./mytool
```

### `remove`

Remove packages from a store.
Removes `<store>/<id>` and its manifest entry.

```
Usage: gpm remove --store <STORE> [IDS]...

Arguments:
  [IDS]...  Package ids

Options:
  -s, --store <STORE>  Store to remove from
  -h, --help           Print help
```

Example:

```shell
gpm remove mytool -s tools
```

### `clone`

Copy packages from a store to a directory.
The default destination is the current directory.

```
Usage: gpm clone [OPTIONS] --store <STORE> [IDS]...

Arguments:
  [IDS]...  Package ids

Options:
  -s, --store <STORE>  Store to clone from
  -d, --dir <DIR>      Destination directory [default: current directory]
      --rename <NAME>  Save the clone under this name instead of the package id
  -h, --help           Print help
```

Example:

```shell
gpm clone mytool -s tools -d ./out
gpm clone mytool -s tools --rename othertool
```

### `update`

Check for updates, or update packages.

```
Usage: gpm update [OPTIONS] --store <STORE> [IDS]... [-- <OPTIONS>...]

Arguments:
  [IDS]...      Package ids; with none and without `--all`, only check for updates
  [OPTIONS]...  Handler-specific options after `--`, parsed against the handler's declaration

Options:
  -s, --store <STORE>  Store to use
  -a, --all            Update every outdated package
  -h, --help           Print help
```

- No ids and no `--all`: check for updates and change nothing.
- `--all`: update every outdated package.
- With ids: update those packages.
- Handler options go after `--`.
- Handler options need exactly one id.
- `--all` conflicts with ids and handler options.

Examples:

```shell
gpm update -s tools
gpm update -s tools --all
gpm update mytool -s tools -- --path ./new-mytool
```

### `list`

List packages in a store.

```
Usage: gpm list --store <STORE>

Options:
  -s, --store <STORE>  Store to list
  -h, --help           Print help
```

Example:

```shell
gpm list -s tools
```
