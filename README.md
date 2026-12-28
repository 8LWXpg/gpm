# gpm

So you want to make your own package manager?

For something that feels like overkill to create standalone package manager, but too cumbersome to manually check for updates and download.

## Introduction

`gpm` is a lightweight package manager. It keeps files and folders up to date through Lua package handlers.

By default, `gpm` uses this layout:

```
~/.gpm
├── config.toml     - Registry of stores
├── handlers        - Lua handlers, one file per handler
├── lib             - Editor definitions for handlers
└── stores          - Default location of new stores
    └── <store>
        ├── versions.toml  - Installed packages and their options
        └── <id>           - Installed package file or folder
```

Set `GPM_HOME` to use another home directory.

### Core Concept

- Store - A directory that holds packages and a `versions.toml` manifest.
- Handler - A Lua script that knows how to check and install one kind of package.
- Package - One installed file or folder in a store. Its name is its id.

## Installation

### Download

Download the latest binary from the [releases page](https://github.com/8LWXpg/gpm/releases/latest).

### Install With `cargo-binstall`

```shell
cargo binstall --git https://github.com/8LWXpg/gpm gpm
```

### Build from Source

```shell
cargo install --git https://github.com/8LWXpg/gpm.git
```

## Quick Start - Managing Local Packages

### 1. Initialize `gpm`

```shell
gpm init
```

### 2. Add Store `my-store`

```shell
gpm store add my-store
```

Stores are created in `~/.gpm/stores/my-store` by default. Pass `-p <PATH>` to specify a different directory. See the [store documentation](./docs/store.md) for more details.

### 3. Add Package Handler `local`

```shell
gpm handler add local
```

This generates `~/.gpm/handlers/local.lua` from the [default template](./assets/handler_template.lua), which treats a local file or folder as the package source. See the [handler documentation](./docs/handler.md) for how to write a handler and full handler API. or simply clone and modify my [handlers](https://github.com/8LWXpg/gpm-scripts/tree/main/handlers)

### 4. Add and Clone a Package

```shell
gpm add -s <STORE> <ID> -H <HANDLER> -- [OPTIONS]...
```

Pass handler-specific options after `--` using `--<name> <value>`. Boolean options act as flags and takes no value.

For example, using the default handler:

```shell
gpm add -s my-store my-file -H local -- --path my-file
```

Once added, clone the package into your current working directory:

```shell
gpm clone -s my-store my-file
```

### 5. Manage Packages

```shell
# List packages in a store
gpm list -s <STORE>

# Update packages in a store
gpm update -s <STORE>
gpm update -s <STORE> --all

# Remove a package
gpm remove -s <STORE> <ID>

# Clone a package into a specific directory
gpm clone <ID> -s <STORE> -d <DIR>
```

## Shell Completion

Shell completion significantly improves the CLI experience by completing:

- Store names
- Handler names
- Package names
- Handler options

To enable it, add the output of the following command to your shell profile:

```shell
gpm completion <SHELL>
```

## Documentation

- [Commands](./docs/commands.md)
- [Store](./docs/store.md)
- [Package](./docs/package.md)
- [Handler](./docs/handler.md)
- [Architecture](./docs/architecture.md) - for development.
