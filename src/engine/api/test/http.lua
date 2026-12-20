-- `base` is set by the Rust test to the local server URL.
---@type string
local base = _G.base
assert(gpm.http.get_text(base .. "/text") == "hello")

local data = gpm.http.get_json(base .. "/json")
assert(data.name == "gpm")
assert(data.missing == nil)

local location = gpm.http.redirect(base .. "/redirect")
assert(location == "/next", tostring(location))
assert(gpm.http.redirect(base .. "/text") == nil)

local file = gpm.http.download(base .. "/download", "file.bin")
assert(file == "file.bin")
assert(gpm.fs.exists(file))

local named = gpm.http.download(base .. "/download")
assert(named == "file.bin", named)
assert(gpm.fs.exists(named))

assert(not pcall(gpm.http.get_text, base .. "/missing"), "404 should raise")
assert(not pcall(gpm.http.download, base .. "/missing", "missing.bin"), "404 should raise")
assert(not pcall(gpm.http.download, base .. "/download-noname"), "missing filename should raise")
