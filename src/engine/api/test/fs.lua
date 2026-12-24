assert(gpm.fs.exists("a.txt"))
assert(not gpm.fs.exists("missing.txt"))
assert(
	gpm.fs.sha256("abc.txt") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
)

assert(gpm.fs.find("*.txt") == "a.txt")
assert(not pcall(gpm.fs.find, "*.nope"), "no match should raise")

assert(gpm.fs.copy("a.txt", "b.txt") == "b.txt")
assert(gpm.fs.exists("b.txt"))
local dir_hash = gpm.fs.sha256("dir")
assert(gpm.fs.copy("dir", "dir2") == "dir2")
assert(gpm.fs.exists("dir2/x.txt"))
assert(gpm.fs.sha256("dir2") == dir_hash)
assert(gpm.fs.sha256("order1") == gpm.fs.sha256("order2"))
