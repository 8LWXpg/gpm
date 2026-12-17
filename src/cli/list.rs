use crate::cli::args::ListArgs;
use crate::config::registry::Registry;
use crate::error::Result;

pub fn list(cmd: ListArgs) -> Result<()> {
	let reg = Registry::load()?;
	reg.open(&cmd.store)?.list();
	Ok(())
}
