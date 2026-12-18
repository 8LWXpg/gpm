use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

use crate::cli::args::InitArgs;
use crate::config::registry::Registry;
use crate::context::CTX;
use crate::error::{IoResultExt, Result};
use crate::ui::success;

const LUA_META: &[u8] = crate::assets::META.as_bytes();
const LUARC: &[u8] = crate::assets::LUARC.as_bytes();
const GITIGNORE: &[u8] = crate::assets::GITIGNORE.as_bytes();

pub fn init(_cmd: InitArgs) -> Result<()> {
	fs::create_dir_all(&CTX.handlers_dir).at(&CTX.handlers_dir)?;
	fs::create_dir_all(&CTX.stores_dir).at(&CTX.stores_dir)?;
	fs::create_dir_all(&CTX.lib_dir).at(&CTX.lib_dir)?;
	let registry = Registry::load()?;
	registry.save()?;

	create_file(CTX.lib_dir.join("meta.lua"), LUA_META)?;
	create_file(CTX.home.join(".luarc.json"), LUARC)?;
	create_file(CTX.home.join(".gitignore"), GITIGNORE)?;

	success!("Initialized at {}", CTX.home.display());
	Ok(())
}

fn create_file(path: PathBuf, buf: &[u8]) -> Result<()> {
	File::create(&path).at(&path)?.write(buf).at(path)?;
	Ok(())
}
