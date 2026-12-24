# gpm

## Commands

```
Usage: gpm <COMMAND>

Commands:
  init      Create the directories gpm needs [alias: i]
  store     Manage stores [alias: s]
  handler   Manage package handlers [alias: h]
  add       Add a package to a store [alias: a]
  remove    Remove packages from a store [alias: r]
  clone     Clone packages to a directory [alias: c]
  update    Check for updates, or update packages [alias: u]
  list      List packages [alias: l]
  complete  Print completion candidates (not implemented)
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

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
  -p, --path <PATH>    Destination directory [default: current directory]
      --rename <NAME>  Save the clone under this name instead of the package id
  -h, --help           Print help
```

Example:

```shell
gpm clone mytool -s tools -p ./out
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

### `complete`

Print completion candidates for a partial command line.

```
Usage: gpm complete [LINE]...

Arguments:
  [LINE]...  Words typed so far

Options:
  -h, --help  Print help
```

> [!NOTE]
> This command is not implemented yet.
