---@type gpm.Handler
return {
	options = {
		source = { "", path = true, help = "source file" },
		version = { "1", help = "version to report" },
		ratio = { 1.5, help = "ratio" },
	},
	latest = function(ctx)
		return ctx.options.version
	end,
	install = function(ctx)
		return gpm.fs.copy(ctx.options.source)
	end,
}
