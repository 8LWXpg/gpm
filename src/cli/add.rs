use crate::cli::args::AddArgs;
use crate::config::registry::Registry;
use crate::error::Result;

pub fn add(cmd: AddArgs) -> Result<()> {
	let reg = Registry::load()?;
	let mut store = reg.open(&cmd.store)?;
	store.add(cmd.id, cmd.handler, cmd.options)?;
	store.save()
}
