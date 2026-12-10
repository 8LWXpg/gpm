---@type gpm.Handler
return {
	latest = function(_)
		local result = sh.echo("hello")
		assert(result.code == 0)
		assert(result.stdout:find("hello"))
		local ok, err = pcall(sh["false"])
		assert(not ok)
		assert(tostring(err):find("code 1"), tostring(err))
		return "ok"
	end,
	install = function(_, version)
		return version
	end,
}
