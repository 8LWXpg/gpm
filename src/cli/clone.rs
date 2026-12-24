use crate::cli::args::CloneArgs;
use crate::config::manifest::Manifest;
use crate::config::registry::Registry;
use crate::error::{Kind, Result};

pub fn clone(cmd: CloneArgs) -> Result<()> {
	if let Some(name) = &cmd.rename {
		if cmd.ids.len() != 1 {
			return Err(Kind::Invalid("--rename needs exactly one package".into()).into());
		}
		Manifest::check_id(name)?;
	}
	let reg = Registry::load()?;
	reg.open(&cmd.store)?.clones(&cmd.ids, cmd.path, cmd.rename.as_deref());
	Ok(())
}
