# GPM

So you want to make your own package manager?

For something that feels like overkill to create standalone package manager, but is just too lazy to manually check for updates and download.

## Introduction

`gpm` is a lightweight command runner and configuration manager that centralizes the information required to execute scripts across custom-defined package handlers. It simplifies managing reusable scripts, stores, and execution environments in a structured and extensible way.

By default, `gpm` organizes your environment with the following directory layout:

```
.gpm
├── config.toml     - Stores global store configuration
├── handlers.toml   - Defines available package handlers and their shell arguments
├── stores          - Managed stores and package data
│   └── dir
│       ├── .editorconfig
│       ├── FUNDING.yml
│       ├── LICENSE
│       ├── Localizing.md
│       ├── template.typ
│       ├── version.toml    - Contains metadata and script arguments
│       └── ISSUE_TEMPLATE
└── scripts         - Script for all handlers defined in handlers.toml
    ├── dir.ps1
    ├── exe.ps1
    ├── file.ps1
    ├── README.md
    ├── zip_exe.ps1
    └── lib
        └── gh_dl.ps1
```

### Core Concept

- Store - A folder that stores packages
- Handler - Defines how the package is handled by the script with the same name.

## Installation

### Download

Download from [latest release](https://github.com/8LWXpg/gpm/releases/latest)

### Install with `cargo-binstall`

```shell
cargo binstall --git https://github.com/8LWXpg/gpm gpm
```

### Compile from source

```shell
cargo install --git https://github.com/8LWXpg/gpm.git
```

## Quick Start

### Initialize the package manager

```shell
gpm init
```

### Add a new package handler

```shell
gpm handler add <NAME> <EXT> <SHELL>
```

Change your shell config at `~/.gpm/handlers.toml`.

> [!NOTE]
> `EXT` is the file extension of the script file.

### Edit the script

Script file is created at `~/.gpm/scripts/<NAME>.<EXT>`, see [here](./docs/handler.md) for more information.

### Add a new store

```shell
gpm add <NAME> 
```

For more information see [here](./docs/store.md).

### Add a package to the store

```shell
gpm store <NAME> add <NAME> <HANDLER> [ARGS]...
```

> [!IMPORTANT]
> Package name must be the same as resulted package file/folder name in order to work properly.

### Make an alias for the store

```shell
alias <NAME>='gpm store <NAME>'
```

## Features

### Download third party cargo subcommand instead of compile locally

1. Add a new store `gpm add cargo --path ~/.cargo/bin`
2. Download the subcommand `gpm store cargo add <NAME> <HANDLER> [ARGS]...`

### Port packages

1. Remove Tag field under `<store>/version.toml` with `gpm store <store> remove-tag`
2. Add a new store.
3. Copy the `<store>/version.toml` to the new store.
4. Update all packages with `gpm store <store> update -a`

## Documentation

- [Commands](./docs/commands.md)
- [Store](./docs/store.md)
- [Handler](./docs/handler.md)
- [Script Example](./docs/script.md)

## Windows

There's no standard way to pass arguments to executables in Windows, each executable has its own parsing logic. So, if you have issues with passing arguments to certain executables, please open an issue.
