use crate::cli::args::{StoreAddArgs, StoreCommand, StoreRemoveArgs};
use crate::error::Result;
use crate::model::registry::Registry;
use crate::model::store::Store;

pub fn store(cmd: StoreCommand) -> Result<()> {
	match cmd {
		StoreCommand::Add(args) => store_add(args),
		StoreCommand::Remove(args) => store_remove(args),
		StoreCommand::List => store_list(),
	}
}

fn store_add(args: StoreAddArgs) -> Result<()> {
	let mut reg = Registry::load()?;
	let store = reg.insert(args.name, args.path)?;
	reg.save()?;
	Ok(())
}

fn store_remove(args: StoreRemoveArgs) -> Result<()> {
	todo!()
}

fn store_list() -> Result<()> {
	todo!()
}
