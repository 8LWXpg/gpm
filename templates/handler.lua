---@type gpm.Handler
local M = {
	options = {
		{ name = "source", kind = "path", positional = true, required = true, help = "file or directory to track" },
	},
	latest = function(ctx)
		return fs.sha256(ctx.options.source):sub(1, 12)
	end,
	install = function(ctx)
		return ctx.options.source
	end,
}

return M
