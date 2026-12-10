//! Lua state setup: one state per loaded handler, no sandbox.

use super::api;
use crate::error::Result;

pub struct Runtime {
	pub(super) lua: mlua::Lua,
}

impl Runtime {
	/// Lua 5.4 state with the host API available.
	pub fn new() -> Result<Self> {
		let lua = mlua::Lua::new();
		api::register(&lua)?;
		Ok(Self { lua })
	}
}
