use std::fs::{self, File};
use std::io::Write;

use dirs::home_dir;

use crate::cli::args::InitArgs;
use crate::config::registry::Registry;
use crate::context::CTX;
use crate::error::{IoResultExt, Result};
use crate::ui::{info, success};

const LUA_META: &[u8] = include_bytes!("../../templates/meta.lua");
const LUARC: &[u8] = include_bytes!("../../templates/.luarc.json");

pub fn init(cmd: InitArgs) -> Result<()> {
	fs::create_dir_all(&CTX.handlers_dir).at(&CTX.handlers_dir)?;
	fs::create_dir_all(&CTX.stores_dir).at(&CTX.stores_dir)?;
	fs::create_dir_all(&CTX.lib_dir).at(&CTX.lib_dir)?;
	let registry = Registry::load()?;
	registry.save()?;

	let lua_meta = CTX.lib_dir.join("meta.lua");
	File::create(&lua_meta).at(&lua_meta)?.write(LUA_META).at(lua_meta)?;
	let luarc = CTX.lib_dir.join(".luarc.json");
	File::create(&luarc).at(&luarc)?.write(LUARC).at(luarc)?;

	success!("Initialized at {}", CTX.home.display());
	Ok(())
}
