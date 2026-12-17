use crate::cli::args::RemoveArgs;
use crate::config::registry::Registry;
use crate::error::Result;

pub fn remove(cmd: RemoveArgs) -> Result<()> {
	let reg = Registry::load()?;
	let mut store = reg.open(&cmd.store)?;
	store.removes(&cmd.ids);
	store.save()
}
