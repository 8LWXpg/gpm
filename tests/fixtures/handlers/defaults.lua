---@type gpm.Handler
return {
	requires = { "tar" },
	options = {
		repo = { "", help = "owner/name" },
		asset = { "linux.tar.gz", help = "release asset" },
		flag = { true, help = "toggle" },
		count = { 3, help = "how many" },
	},
	latest = function(_)
		return "1"
	end,
	install = function(ctx)
		return ctx.name
	end,
}
