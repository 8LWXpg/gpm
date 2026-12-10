---@type gpm.Handler
return {
	requires = { "tar" },
	options = {
		{ name = "repo", positional = true, required = true, help = "owner/name" },
		{ name = "asset", default = "linux.tar.gz" },
		{ name = "flag", kind = "bool", default = true },
		{ name = "count", kind = "number", default = 3 },
	},
	latest = function(_)
		return "1"
	end,
	install = function(ctx)
		return ctx.name
	end,
}
