---@type gpm.Handler
return {
	-- External tools runs through `sh`. The host checks they are on PATH first.
	requires = {},

	options = {
		-- The first element is the default; `path` resolves it against the caller's cwd.
		path = { "", path = true, help = "local file to install" },
	},

	-- Use short content hash to track difference.
	-- The host compares it with the installed version by plain inequality.
	latest = function(ctx)
		return fs.sha256(ctx.options.path):sub(1, 12)
	end,

	-- Runs in the same temp directory as `latest`. Return ONE relative path (file or folder);
	-- fs.copy puts the file there under its own name and returns that path.
	-- The host validates it and renames it to <store>/<ctx.name>.
	install = function(ctx, version)
		local copied = fs.copy(ctx.options.path)
		assert(fs.sha256(copied):sub(1, 12) == version, "source changed during install")
		return copied
	end,
}
