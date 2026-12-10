---@meta gpm
---@diagnostic disable: missing-fields

-- Definitions for the gpm host API and the handler contract (LuaLS annotations).
-- Written by `gpm init` into ~/.gpm/lib/; never edit by hand.

---@alias gpm.OptionKind "string"|"bool"|"number"|"path"

--- A handler-specific command-line option.
--- Given as `--<name> <value>` (or positionally), read back as `ctx.options.<name>`.
---@class gpm.Option
---@field name string            option name; also the key in `ctx.options`
---@field kind? gpm.OptionKind   default "string"; "bool" gives a boolean, "number" a number, others a string
---@field positional? boolean    taken without a flag, in declaration order
---@field required? boolean      default false
---@field default? any           used when the option is not given; must match `kind`
---@field help? string

---@class gpm.Platform
---@field os "linux"|"windows"|"macos"
---@field arch string            e.g. "x86_64", "aarch64"

--- Passed to `latest` and `install`.
---@class gpm.Context
---@field name string            package id; the host renames the result of `install` to this
---@field options table<string, any>  option values by name, defaults applied
---@field platform gpm.Platform

--- What a handler script returns.
--- `latest` and `install` of one package run in the same temp directory, which is the working
--- directory: relative paths and `sh` refer to it. `install` always runs after `latest`, so it
--- can use files `latest` left there.
---@class gpm.Handler
---@field requires? string[]     external tools `install` runs through `sh`; the host checks they exist first
---@field options? gpm.Option[]
---@field latest fun(ctx: gpm.Context): string  the newest version; the host compares it with the installed one for inequality
---@field install fun(ctx: gpm.Context, version: string): string  returns ONE path (file or folder) relative to the working directory

---@class gpm.ExecResult
---@field code integer
---@field stdout string
---@field stderr string

---@class gpm.Http
---@field get_json fun(url: string): any       a non-2xx response raises
---@field get_text fun(url: string): string    a non-2xx response raises
---@field redirect fun(url: string): string?   Location of the first redirect, not followed; nil if none
---@field download fun(url: string, name: string): string  writes the response body to `name` and returns `name`

---@class gpm.Fs
---@field find fun(glob: string): string       first match under the working directory, sorted; raises if none
---@field exists fun(path: string): boolean
---@field sha256 fun(path: string): string     lowercase hex
---@field copy fun(src: string, dst?: string): string  file or directory; `dst` defaults to `./<src file name>`; returns `dst`

http = {} --[[@as gpm.Http]]

fs = {} --[[@as gpm.Fs]]

--- sh.<tool>(args...) runs <tool> directly (no shell) in the working directory.
--- All arguments are strings. A non-zero exit raises.
---@type table<string, fun(...: string): gpm.ExecResult>
sh = {}
