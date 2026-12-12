//! `sh.<tool>(args...)`: a table whose `__index` returns a runner for any tool name.
//! Runs with the process cwd; a non-zero exit raises; returns `{ code, stdout, stderr }`.

use std::process::Command;

use mlua::{Lua, Table, Variadic};

pub fn register(lua: &Lua) -> mlua::Result<()> {
	let sh = lua.create_table()?;
	let meta = lua.create_table()?;
	meta.set(
		"__index",
		lua.create_function(|lua, (_, tool): (Table, String)| {
			lua.create_function(move |lua, args: Variadic<String>| run(lua, &tool, args))
		})?,
	)?;
	sh.set_metatable(Some(meta))?;
	lua.globals().set("sh", sh)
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
