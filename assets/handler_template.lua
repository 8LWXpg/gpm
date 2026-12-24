---@type gpm.Handler
return {
	-- External CLI tools checked by the host before running `latest` and `install`.
	-- `gpm.sh.<tool>` still works if omitted, but declaring tools here fails fast
	-- with a clearer error than failing mid-run.
	requires = {},

	-- Handler options passed after `--` (for example, `--path <file_or_dir>`).
	options = {
		-- Index 1 is the default value; `path = true` resolves string values
		-- against the caller's working directory.
		path = { "", path = true, help = "local file or directory to install" },
	},

	-- Checks whether an update is available; ALWAYS runs before `install`.
	-- Executes in a per-package temporary directory shared with `install` and
	-- deleted after the run.
	latest = function(ctx)
		local path = ctx.options.path ---@type string
		-- Validate CLI options explicitly before using them.
		assert(path ~= "", "option --path missing")
		-- Return a short content digest; the host detects updates via plain
		-- inequality against the previously installed version.
		return gpm.fs.sha256(path):sub(1, 12)
	end,

	-- Runs in the same temporary directory as `latest`. Return ONE path (file or
	-- directory) relative to that directory; the host validates it and moves it
	-- to `<store>/<ctx.name>`.
	install = function(ctx, version)
		---@cast ctx.options.path string
		-- `latest` already validated `ctx.options.path`.
		-- `gpm.fs.copy` copies the target into the temporary working directory.
		local copied = gpm.fs.copy(ctx.options.path)
		assert(gpm.fs.sha256(copied):sub(1, 12) == version, "source changed during install")
		return copied
	end,
}
