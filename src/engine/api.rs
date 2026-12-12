//! Host functions exposed to scripts as globals: `http`, `fs`, `sh` (see `assets/meta.lua`).
//! They are stateless: relative paths and `sh` use the process working directory.

mod fs;
mod http;
mod sh;

use mlua::Lua;

/// Register the real implementations.
pub fn register(lua: &Lua) -> mlua::Result<()> {
	fs::register(lua)?;
	http::register(lua)?;
	sh::register(lua)?;
	Ok(())
}
