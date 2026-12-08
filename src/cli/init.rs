use std::fs::{self, File};

use dirs::home_dir;

use crate::cli::args::InitArgs;
use crate::context::CTX;
use crate::error::{IoResultExt, Result};
use crate::model::registry::Registry;
use crate::ui::{info, success};

pub fn init(cmd: InitArgs) -> Result<()> {
	fs::create_dir_all(&CTX.handlers_dir).at(&CTX.handlers_dir)?;
	fs::create_dir_all(&CTX.lib_dir).at(&CTX.lib_dir)?;
	let registry = Registry::load()?;
	registry.save()?;
	// TODO: create lua meta
	success!("Initialized at {}", CTX.home.display());
	Ok(())
}
