# `handler`

Manage package handlers.

## What is a package handler?

A package handler decides how `gpm` install and update packages.

For example, a configuration file for a package handler could look like this:

```toml
[shell]
pwsh = ["-nop"]  # default arg for shell

[handlers.gh]
ext = "ps1"      # file extension for script file
shell = "pwsh"   # shell to use
```

This executes `pwsh -nop gh.ps1 [ARGS]...` when executing `gpm store <NAME> add <PACKAGE> gh [ARGS]...`.

## Writing a script for a package handler

As mentioned above, a package handler is a script file that is executed by `gpm`.

Here is how a command executed by `gpm`:

```shell
<SHELL> [SHELL_ARGS]... <HANDLER> "-n" <NAME> ["-d" <CWD>] ["-t" <TAG>] [ARGS]...
```

It should look like this in practice:

```shell
cd "/home/user/.gpm/stores/exe" && "pwsh" "-nop" "/home/user/.gpm/scripts/zip_exe.ps1" "-n" "fzf" "-t" "0.55.0" "junegunn/fzf" "linux_amd64"
```

Hence the script must be able to process these arguments

```
-n <NAME>
[-d <CWD>]
[-t <TAG>]
[ARGS]...
```

With the following rules:

- The script must able to process arguments described below:
  - `-n <PACKAGE>`: The name of the package.
  - `[-d <CWD>]`: If `--cwd` is passed, the current working directory will be passed to the script.
  - `[-t <TAG>]`: If the script returns a string in `stdout`, it will be saved and passed to the script on the next run.
  - `[ARGS]...`: Additional positional arguments passed when adding the package
- The script must return a tag or an empty string (nothing) in `stdout`.
- The resulted file/folder must be the same name as the package name. For example, if the package name is `test`, the resulted file/folder must be `test` at store root.

### Example

Check [script.md](./script.md)

## Commands

```
Manage package handlers

Usage: gpm handler <COMMAND>

Commands:
  add     Add a new package handler [aliases: a]
  remove  Remove package handlers [aliases: r]
  list    List all package handlers [aliases: l]
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

### `add`

Add a new package handler.

```
Usage: gpm handler add <NAME> <EXT> <SHELL>

Arguments:
  <NAME>  Package handler
  <EXT>   Script file extension
  <SHELL>  Shell to use

Options:
  -h, --help  Print help
```

### `remove`

Remove package handlers, space separated.

```
Usage: gpm handler remove [NAME]...

Arguments:
  [NAME]...  Handler name

Options:
  -h, --help  Print help
```

### `list`

List all package handlers.
