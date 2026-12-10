//! Host functions exposed to scripts as globals: `http`, `fs`, `sh` (see `assets/meta.lua`).
//! They are stateless: relative paths and `sh` use the process working directory.

pub mod fs;
pub mod http;
pub mod sh;

/// Register the real implementations.
pub fn register(lua: &mlua::Lua) -> mlua::Result<()> {
	fs::register(lua)?;
	http::register(lua)?;
	sh::register(lua)?;
	Ok(())
}

pub fn runtime_error(message: impl std::fmt::Display) -> mlua::Error {
	mlua::Error::RuntimeError(message.to_string())
}
