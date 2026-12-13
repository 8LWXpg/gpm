//! The `gpm.Context` table handed to scripts.

use std::collections::HashMap;

use mlua::{Lua, Table, Value};

pub struct RunContext {
	/// Package id.
	pub package_id: String,
	pub options: HashMap<String, Value>,
}

impl RunContext {
	/// Build the Lua table that passed as context to functions.
	pub fn build(&self, lua: &Lua) -> mlua::Result<Table> {
		let ctx = lua.create_table()?;
		ctx.set("name", self.package_id.as_str())?;
		let options = lua.create_table()?;
		for (name, value) in &self.options {
			options.set(name.as_str(), value.clone())?;
		}
		ctx.set("options", options)?;
		let platform = lua.create_table()?;
		platform.set("os", std::env::consts::OS)?;
		platform.set("arch", std::env::consts::ARCH)?;
		ctx.set("platform", platform)?;
		Ok(ctx)
	}
}
