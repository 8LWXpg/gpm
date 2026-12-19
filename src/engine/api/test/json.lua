local decode = gpm.json.decode
local encode = gpm.json.encode

local value = decode('{"name":"gpm","list":[1,2],"missing":null}')
assert(value.name == "gpm")
assert(value.list[1] == 1 and value.list[2] == 2)
assert(value.missing == nil)
assert(not pcall(decode, "{"), "invalid JSON should raise")

assert(encode(nil) == "null")
assert(encode(true) == "true")
assert(encode(42) == "42")
assert(encode("x") == '"x"')

assert(encode({}) == "{}")
assert(encode({ 1, 2 }) == "[1,2]")
assert(encode(decode("[]")) == "[]")
assert(encode(decode("{}")) == "{}")

local back = decode(encode({ name = "gpm", list = { 1, 2 }, flag = true }))
assert(back.name == "gpm" and back.list[2] == 2 and back.flag == true)

assert(not pcall(encode, { 1, x = 2 }), "mixed table should raise")
assert(not pcall(encode, function() end), "function should raise")
local cycle = {}
cycle.self = cycle
assert(not pcall(encode, cycle), "cycle should raise")
