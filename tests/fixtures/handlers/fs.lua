---@type gpm.Handler
return {
	latest = function(_)
		assert(fs.exists("a.txt"))
		assert(not fs.exists("missing.txt"))
		assert(
			fs.sha256("abc.txt") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
		)

		assert(fs.find("*.txt") == "a.txt")
		assert(not pcall(fs.find, "*.nope"), "no match should raise")

		assert(fs.copy("a.txt", "b.txt") == "b.txt")
		assert(fs.exists("b.txt"))
		assert(fs.copy("dir", "dir2") == "dir2")
		assert(fs.exists("dir2/x.txt"))
		return "ok"
	end,
	install = function(ctx)
		return ctx.name
	end,
}
