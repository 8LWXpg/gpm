use crate::cli::args::CloneArgs;
use crate::config::registry::Registry;
use crate::error::Result;

pub fn clone(cmd: CloneArgs) -> Result<()> {
	let reg = Registry::load()?;
	reg.open(&cmd.store)?.clones(&cmd.ids, cmd.path);
	Ok(())
}
