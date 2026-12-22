mod add;
pub mod args;
mod clone;
mod complete;
mod completion;
mod handler;
mod init;
mod list;
mod remove;
mod store;
mod update;

use args::{App, TopCommand};
use clap::builder::styling;

use crate::error::Result;

pub(crate) fn styles() -> styling::Styles {
	styling::Styles::default()
		.usage(styling::AnsiColor::BrightGreen.on_default())
		.header(styling::AnsiColor::BrightGreen.on_default())
		.literal(styling::AnsiColor::BrightCyan.on_default())
		.invalid(styling::AnsiColor::BrightYellow.on_default())
		.error(styling::AnsiColor::BrightRed.on_default().bold())
		.valid(styling::AnsiColor::BrightGreen.on_default())
		.placeholder(styling::AnsiColor::Cyan.on_default())
}

pub fn dispatch(args: App) -> Result<()> {
	match args.command {
		TopCommand::Init(cmd) => init::init(cmd),
		TopCommand::Store(cmd) => store::store(cmd),
		TopCommand::Handler(cmd) => handler::handler(cmd),
		TopCommand::Add(cmd) => add::add(cmd),
		TopCommand::Remove(cmd) => remove::remove(cmd),
		TopCommand::Clone(cmd) => clone::clone(cmd),
		TopCommand::Update(cmd) => update::update(cmd),
		TopCommand::List(cmd) => list::list(cmd),
		TopCommand::Complete(cmd) => complete::complete(cmd),
		TopCommand::Completion(cmd) => completion::completion(cmd),
	}
}
