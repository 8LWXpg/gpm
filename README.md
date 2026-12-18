# gpm

So you want to make your own package manager?

For something that feels like overkill to create standalone package manager, but is just too lazy to manually check for updates and download.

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

Download from [latest release](https://github.com/8LWXpg/gpm/releases/latest)

### Install With `cargo-binstall`

```shell
cargo binstall --git https://github.com/8LWXpg/gpm gpm
```

### Compile from Source

```shell
cargo install --git https://github.com/8LWXpg/gpm.git
```

## Quick Start

### Initialize the Package Manager

```shell
gpm init
```

### Add a Store

```shell
gpm store add <NAME>
```

The default path is `~/.gpm/stores/<NAME>`.
Use `-p <PATH>` for another directory.
See [store](./docs/store.md) for details.

### Add a Package Handler

```shell
gpm handler add <NAME>
```

This creates `~/.gpm/handlers/<NAME>.lua` from the template.
See [handler](./docs/handler.md) for the handler API.

### Add a Package

```shell
gpm add <ID> -H <HANDLER> -s <STORE> -- [OPTIONS]...
```

Handler options are passed after `--` as `--<name> <value>`.
A boolean option is a flag and takes no value.

### Manage Packages

```shell
gpm list -s <STORE>
gpm update -s <STORE>
gpm update -s <STORE> --all
gpm remove <ID> -s <STORE>
gpm clone <ID> -s <STORE> -p <DIR>
```

## Features

### Download a Third-Party Cargo Subcommand Instead of Building It

1. Add Cargo's bin directory as a store: `gpm store add cargo -p ~/.cargo/bin`
2. Add the subcommand: `gpm add <NAME> -H <HANDLER> -s cargo -- [OPTIONS]...`

## Documentation

- [Commands](./docs/commands.md)
- [Store](./docs/store.md)
- [Handler](./docs/handler.md)
- [Architecture](./docs/architecture.md)

## Windows

There's no standard way to pass arguments to executables in Windows, each executable has its own parsing logic. So, if you have issues with passing arguments to certain executables, please open an issue.
