---@type gpm.Handler
return {
	options = {
		word = { "", help = "word to echo" },
	},
	latest = function(ctx)
		local file = assert(io.open(ctx.name .. ".latest", "w"))
		file:write(ctx.options.word)
		file:close()
		return table.concat({ ctx.name, ctx.options.word, ctx.platform.os, ctx.platform.arch }, "|")
	end,
	install = function(ctx, version)
		assert(fs.exists(ctx.name .. ".latest"), "latest should leave files for install")
		return version
	end,
}
