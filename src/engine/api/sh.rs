//! `sh.<tool>(args...)`: a table whose `__index` returns a runner for any tool name.
//! Runs with the process cwd; a non-zero exit raises; returns `{ code, stdout, stderr }`.

use std::process::Command;

use super::runtime_error;

pub fn register(lua: &mlua::Lua) -> mlua::Result<()> {
	let sh = lua.create_table()?;
	let meta = lua.create_table()?;
	meta.set(
		"__index",
		lua.create_function(|lua, (_, tool): (mlua::Table, String)| {
			lua.create_function(move |lua, args: mlua::Variadic<String>| run(lua, &tool, args))
		})?,
	)?;
	sh.set_metatable(Some(meta))?;
	lua.globals().set("sh", sh)
}

fn run(lua: &mlua::Lua, tool: &str, args: mlua::Variadic<String>) -> mlua::Result<mlua::Table> {
	let output = Command::new(tool)
		.args(args.iter())
		.output()
		.map_err(|e| runtime_error(format!("sh.{tool}: {e}")))?;
	let code = output.status.code().unwrap_or(-1);
	let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
	let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
	if !output.status.success() {
		return Err(runtime_error(format!("sh.{tool}: exited with code {code}: {stderr}")));
	}
	let result = lua.create_table()?;
	result.set("code", code)?;
	result.set("stdout", stdout)?;
	result.set("stderr", stderr)?;
	Ok(result)
}
