---@meta gpm
---@diagnostic disable: missing-fields

-- Definitions for the gpm host API and type contract (LuaLS annotations).
-- Written by `gpm init` into ~/.gpm/lib/; never edit by hand.

---@alias gpm.OptionKind "string"|"bool"|"number"|"path"

---@class gpm.Option
---@field name string
---@field kind? gpm.OptionKind
---@field positional? boolean
---@field required? boolean
---@field default? any
---@field help? string

---@class gpm.Platform
---@field os "linux"|"windows"|"macos"
---@field arch string

---@class gpm.Context
---@field name string            package id
---@field options table<string, any>
---@field tmp string             temp dir; also the cwd of the script
---@field installed? string      currently installed version, if any
---@field platform gpm.Platform

---@class gpm.Handler
---@field requires? string[]     external tools needed by `install`
---@field options gpm.Option[]
---@field latest fun(ctx: gpm.Context): string
---@field install fun(ctx: gpm.Context, version: string): string  -- relative path inside ctx.tmp

---@class gpm.ExecResult
---@field code integer
---@field stdout string
---@field stderr string

---@class gpm.Http
---@field get_json fun(url: string): any
---@field get_text fun(url: string): string
---@field redirect fun(url: string): string?   Location of the first redirect, not followed
---@field download fun(url: string): string    saves into the temp dir, returns the relative filename

---@class gpm.Fs
---@field find fun(glob: string): string       first match under the temp dir; errors if none
---@field exists fun(path: string): boolean
---@field sha256 fun(path: string): string
---@field copy fun(src: string, dst?: string): string

http = {} --[[@as gpm.Http]]

fs = {} --[[@as gpm.Fs]]

--- sh.<tool>(args...) runs <tool> with cwd = temp dir; a non-zero exit raises.
---@type table<string, fun(...: string): gpm.ExecResult>
sh = {}
