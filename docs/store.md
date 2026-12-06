# `store`

Manage packages in a store.

## Commands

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

### `add`

Add a package to the store, doc for handlers [here](./handler.md).

```
Usage: gpm store <NAME> add <NAME> <HANDLER> [ARGS]...

Arguments:
  <NAME>       Package name
  <HANDLER>    Package handler
  [ARGS]...    Args get passed to the script

Options:
  -c, --cwd   If we passing cwd to the script
  -h, --help  Print help
```

> [!IMPORTANT]
> Package name must be the same as file/folder name in order to work properly.

### `remove`

Remove packages in the store, space separated.

```
Usage: gpm store <NAME> remove [NAME]...

Arguments:
  [NAME]...  The name of the package

Options:
  -r, --registry  Remove registry only
  -h, --help  Print help
```

### `remove-tag`

Remove tag field for all packages in the store

```
Usage: gpm store <NAME> remove-tag

Options:
  -h, --help  Print help
```

### `update`

Update packages in the store, space separated.

```
Usage: gpm store <NAME> update [OPTIONS] [NAME]...

Arguments:
  [NAME]...  Package name

Options:
  -a, --all   Update all
  -h, --help  Print help
```

### `clone`

Clone packages in the store to the current directory, space separated.

```
Usage: gpm store <NAME> clone [NAME]...

Arguments:
  [NAME]...  Package name

Options:
  -h, --help  Print help
```

### `list`

List all packages in the store.
