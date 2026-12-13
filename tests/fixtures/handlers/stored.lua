---@type gpm.Handler
return {
	options = {
		out = { ".", path = true, help = "output dir" },
	},
	latest = function(_)
		return "1"
	end,
	install = function(ctx)
		return ctx.name
	end,
}
