//! Lua state setup: one state per loaded handler, no sandbox.

use mlua::Lua;

use super::api;
use crate::error::Result;

pub struct Runtime {
	pub(super) lua: Lua,
}

impl Runtime {
	/// Lua 5.5 state with the host API available.
	pub fn new() -> Result<Self> {
		let lua = Lua::new();
		api::register(&lua)?;
		Ok(Self { lua })
	}
}
