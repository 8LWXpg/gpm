---@type gpm.Handler
return {
	options = {
		{ name = "x", kind = "float" },
	},
	latest = function(_)
		return "1"
	end,
	install = function(_)
		return "x"
	end,
}
