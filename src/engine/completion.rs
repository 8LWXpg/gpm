use clap::Command;
use mlua::Lua;

use crate::engine::handlers::HandlerDef;
use crate::error::Result;

/// Get list of defined option names in handler.
///
///
/// # Returns
/// Vec of option names and Command built from that.
pub fn handler_command(name: &str) -> Result<Command> {
	let lua = Lua::new();
	let h = HandlerDef::new(name, &lua)?;
	let cmd = h.command(None)?;
	Ok(cmd)
}
