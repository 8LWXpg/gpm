---@type gpm.Handler
return {
	options = {
		base = { "", help = "http base url" },
	},
	latest = function(ctx)
		local base = ctx.options.base
		assert(http.get_text(base .. "/text") == "hello")

		local json = http.get_json(base .. "/json")
		assert(json.name == "gpm")
		assert(json.missing == nil)

		local location = http.redirect(base .. "/redirect")
		assert(location == "/next", tostring(location))
		assert(http.redirect(base .. "/text") == nil)

		local file = http.download(base .. "/download", "file.bin")
		assert(file == "file.bin")
		assert(fs.exists(file))
		return "ok"
	end,
	install = function(_, version)
		return version
	end,
}
