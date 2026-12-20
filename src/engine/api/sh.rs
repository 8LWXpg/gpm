//! `gpm.sh.<tool>(args...)`: a table whose `__index` returns a runner for any tool name.
//! Runs with the process cwd; a non-zero exit raises; returns stdout.

use std::process::Command;

use mlua::{Lua, Table, Variadic};

use super::api_error_no_args;

pub fn register(lua: &Lua, gpm: &Table) -> mlua::Result<()> {
	let sh = lua.create_table()?;
	let meta = lua.create_table()?;
	meta.set(
		"__index",
		lua.create_function(|lua, (_, tool): (Table, String)| {
			lua.create_function(move |_, args: Variadic<String>| run(&tool, args))
		})?,
	)?;
	sh.set_metatable(Some(meta))?;
	gpm.set("sh", sh)
}

fn run(tool: &str, args: Variadic<String>) -> mlua::Result<String> {
	let api = format!("sh.{tool}");
	let output = Command::new(tool)
		.args(args.iter())
		.output()
		.map_err(|e| api_error_no_args(&api, e))?;
	if !output.status.success() {
		let code = output.status.code().unwrap_or(-1);
		let stderr = String::from_utf8_lossy(&output.stderr);
		return Err(api_error_no_args(&format!("{api} exited with code {code}"), stderr));
	}
	Ok(String::from_utf8_lossy(&output.stdout).into_owned())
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
