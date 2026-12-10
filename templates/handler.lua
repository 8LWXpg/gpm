-- Local file handler: keeps <store>/<id> in sync with a file on disk.
--   gpm add <id> <handler> -s <store> <path>
-- Copy this file, rename it, and change latest/install for other sources.

---@type gpm.Handler
return {
	-- External tools `install` runs through `sh`. The host checks they are on PATH first.
	requires = {},

	options = {
		-- "path" options are made absolute when the package is added, so the stored
		-- value still works from ctx.tmp. Absolute paths are used as given by fs.*.
		{ name = "path", kind = "path", positional = true, required = true, help = "source file" },
	},

	-- A short content hash: editing the source counts as a new version.
	-- The host compares it with ctx.installed (nil on first install) by plain inequality.
	latest = function(ctx)
		return fs.sha256(ctx.options.path):sub(1, 12)
	end,

	-- Work inside ctx.tmp (also the cwd), then return ONE relative path (file or folder).
	-- fs.copy puts the file into ctx.tmp under its own name and returns that path;
	-- the host validates it and renames it to <store>/<ctx.name>.
	install = function(ctx, version)
		local copied = fs.copy(ctx.options.path)
		assert(fs.sha256(copied):sub(1, 12) == version, "source changed during install")
		return copied
	end,
}
