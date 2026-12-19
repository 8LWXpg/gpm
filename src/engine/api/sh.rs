//! `gpm.sh.<tool>(args...)`: a table whose `__index` returns a runner for any tool name.
//! Runs with the process cwd; a non-zero exit raises; returns `{ code, stdout, stderr }`.

use std::process::Command;

use mlua::{Lua, Table, Variadic};

pub fn register(lua: &Lua, gpm: &Table) -> mlua::Result<()> {
	let sh = lua.create_table()?;
	let meta = lua.create_table()?;
	meta.set(
		"__index",
		lua.create_function(|lua, (_, tool): (Table, String)| {
			lua.create_function(move |lua, args: Variadic<String>| run(lua, &tool, args))
		})?,
	)?;
	sh.set_metatable(Some(meta))?;
	gpm.set("sh", sh)
}

fn run(lua: &Lua, tool: &str, args: Variadic<String>) -> mlua::Result<Table> {
	let output = Command::new(tool)
		.args(args.iter())
		.output()
		.map_err(|e| mlua::Error::runtime(format!("sh.{tool}: {e}")))?;
	let code = output.status.code().unwrap_or(-1);
	let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
	let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
	if !output.status.success() {
		return Err(mlua::Error::runtime(format!(
			"sh.{tool}: exited with code {code}: {stderr}"
		)));
	}
	let result = lua.create_table()?;
	result.set("code", code)?;
	result.set("stdout", stdout)?;
	result.set("stderr", stderr)?;
	Ok(result)
}

#[cfg(test)]
mod tests {
	use mlua::Lua;

	#[test]
	fn sh_runs_tools() {
		// Windows has no `false`/`echo` exe outside Git Bash; put Git's usr/bin on PATH.
		#[cfg(windows)]
		unsafe {
			let git = std::path::Path::new(r"C:\Program Files\Git\usr\bin");
			let path = std::env::var_os("PATH").unwrap_or_default();
			let joined = std::env::join_paths(std::iter::once(git.to_path_buf()).chain(std::env::split_paths(&path)))
				.expect("valid PATH");
			std::env::set_var("PATH", joined);
		}
		if which::which("echo").is_err() || which::which("false").is_err() {
			return;
		}
		let lua = Lua::new();
		super::super::register(&lua).unwrap();
		lua.load(include_str!("test/sh.lua"))
			.set_name("test/sh.lua")
			.exec()
			.unwrap();
	}
}
