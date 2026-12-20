//! Host functions exposed to scripts on the global `gpm` table: `gpm.http`, `gpm.fs`,
//! `gpm.json`, `gpm.sh` (see `assets/meta.lua`). They are stateless: relative paths and
//! `gpm.sh` use the process working directory.

mod fs;
mod http;
mod json;
mod sh;

use mlua::Lua;

/// Lua runtime error in the `api(args): error` shape.
fn api_error(api: &str, args: impl std::fmt::Display, error: impl std::fmt::Display) -> mlua::Error {
	mlua::Error::runtime(format!("{api}({args}): {error}"))
}

/// Lua runtime error in the `api: error` shape, for calls with no argument to show.
fn api_error_no_args(api: &str, error: impl std::fmt::Display) -> mlua::Error {
	mlua::Error::runtime(format!("{api}: {error}"))
}

/// Register the real implementations.
pub fn register(lua: &Lua) -> mlua::Result<()> {
	let gpm = lua.create_table()?;
	fs::register(lua, &gpm)?;
	http::register(lua, &gpm)?;
	json::register(lua, &gpm)?;
	sh::register(lua, &gpm)?;
	lua.globals().set("gpm", gpm)
}
