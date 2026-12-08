use crate::cli::args::{HandlerAddArgs, HandlerCommand, HandlerRemoveArgs};
use crate::error::Result;

pub fn handler(cmd: HandlerCommand) -> Result<()> {
	match cmd {
		HandlerCommand::Add(args) => handler_add(args),
		HandlerCommand::Remove(args) => handler_remove(args),
		HandlerCommand::List => handler_list(),
	}
}

fn handler_add(args: HandlerAddArgs) -> Result<()> {
	todo!()
}

fn handler_remove(args: HandlerRemoveArgs) -> Result<()> {
	todo!()
}

fn handler_list() -> Result<()> {
	todo!()
}
