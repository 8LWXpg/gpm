use crate::cli::args::{StoreAddArgs, StoreCommand, StoreRemoveArgs};
use crate::config::registry::Registry;
use crate::config::store::Store;
use crate::error::Result;
use crate::ui::{add, remove, success};

pub fn store(cmd: StoreCommand) -> Result<()> {
	match cmd {
		StoreCommand::Add(args) => store_add(args),
		StoreCommand::Remove(args) => store_remove(args),
		StoreCommand::List => store_list(),
	}
}

fn store_add(args: StoreAddArgs) -> Result<()> {
	let mut reg = Registry::load()?;
	let store = reg.add(args.name, args.path)?;
	reg.save()?;
	Ok(())
}

fn store_remove(args: StoreRemoveArgs) -> Result<()> {
	let mut reg = Registry::load()?;
	let stores = reg.remove(&args.names);
	for s in stores {
		// remove!("store {} removed at {}", s.name, s.path.display());
	}
	reg.save()?;
	Ok(())
}

fn store_list() -> Result<()> {
	let registry = Registry::load()?;
	registry.list();
	Ok(())
}
