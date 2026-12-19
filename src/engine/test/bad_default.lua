---@type gpm.Handler
return {
	options = {
		x = { {}, help = "bad default" },
	},
	latest = function(_)
		return "1"
	end,
	install = function(_)
		return "x"
	end,
}
