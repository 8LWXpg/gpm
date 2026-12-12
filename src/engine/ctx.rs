//! The `gpm.Context` table handed to scripts.

use mlua::{Lua, LuaSerdeExt, Table};

use crate::config::package::OptionMap;

pub struct RunContext {
	/// Package id.
	pub name: String,
	pub options: OptionMap,
}

impl RunContext {
	/// Build the Lua table, including `platform { os, arch }`.
	pub fn to_lua(&self, lua: &Lua) -> mlua::Result<Table> {
		let ctx = lua.create_table()?;
		ctx.set("name", self.name.as_str())?;
		ctx.set("options", lua.to_value(&self.options)?)?;
		let platform = lua.create_table()?;
		platform.set("os", std::env::consts::OS)?;
		platform.set("arch", std::env::consts::ARCH)?;
		ctx.set("platform", platform)?;
		Ok(ctx)
	}
}
