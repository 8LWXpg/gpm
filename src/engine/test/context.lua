---@type gpm.Handler
return {
	options = {
		word = { "", help = "word to echo" },
		count = { 3, help = "an integer" },
		ratio = { 1.5, help = "a number" },
	},
	latest = function(ctx)
		assert(math.type(ctx.options.count) == "integer", "count lost its integer type")
		assert(math.type(ctx.options.ratio) == "float", "ratio lost its number type")
		local file = assert(io.open(ctx.name .. ".latest", "w"))
		file:write(ctx.options.word)
		file:close()
		return table.concat({ ctx.name, ctx.options.word, ctx.platform.os, ctx.platform.arch }, "|")
	end,
	install = function(ctx, version)
		assert(gpm.fs.exists(ctx.name .. ".latest"), "latest should leave files for install")
		local file = assert(io.open(version, "w"))
		file:close()
		return version
	end,
}
