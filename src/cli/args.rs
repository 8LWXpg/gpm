use std::path::PathBuf;

use clap::builder::styling;
use clap::{Args, Parser, Subcommand};

use crate::cli::{add, clone, complete, handler, init, list, remove, store, update};
use crate::error::Result;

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
	}
}

fn styles() -> styling::Styles {
	styling::Styles::default()
		.usage(styling::AnsiColor::BrightGreen.on_default())
		.header(styling::AnsiColor::BrightGreen.on_default())
		.literal(styling::AnsiColor::BrightCyan.on_default())
		.invalid(styling::AnsiColor::BrightYellow.on_default())
		.error(styling::AnsiColor::BrightRed.on_default().bold())
		.valid(styling::AnsiColor::BrightGreen.on_default())
		.placeholder(styling::AnsiColor::Cyan.on_default())
}

#[derive(Debug, Parser)]
#[command(
    about,
	version,
	styles = styles(),
	arg_required_else_help = true,
)]
pub struct App {
	#[clap(subcommand)]
	pub command: TopCommand,
}

#[derive(Debug, Subcommand)]
pub enum TopCommand {
	/// Create the directories gpm needs
	#[clap(visible_alias = "i")]
	Init(InitArgs),

	/// Manage stores
	#[clap(subcommand, visible_alias = "s")]
	#[command(arg_required_else_help = true)]
	Store(StoreCommand),

	/// Manage package handlers
	#[clap(subcommand, visible_alias = "h")]
	#[command(arg_required_else_help = true)]
	Handler(HandlerCommand),

	/// Add a package to a store
	#[clap(visible_alias = "a")]
	#[command(arg_required_else_help = true)]
	Add(AddArgs),

	/// Remove packages from a store
	#[clap(visible_alias = "r")]
	#[command(arg_required_else_help = true)]
	Remove(RemoveArgs),

	/// Clone packages to a directory
	#[clap(visible_alias = "c")]
	#[command(arg_required_else_help = true)]
	Clone(CloneArgs),

	/// Check for updates, or update packages
	#[clap(visible_alias = "u")]
	Update(UpdateArgs),

	/// List packages
	#[clap(visible_alias = "l")]
	List(ListArgs),

	/// Print completion candidates for a partial command line
	Complete(CompleteArgs),
}

#[derive(Debug, Args)]
pub struct InitArgs {}

#[derive(Debug, Subcommand)]
pub enum StoreCommand {
	/// Create a store
	#[clap(visible_alias = "a")]
	#[command(arg_required_else_help = true)]
	Add(StoreAddArgs),

	/// Remove stores and delete their directories
	#[clap(visible_alias = "r")]
	#[command(arg_required_else_help = true)]
	Remove(StoreRemoveArgs),

	/// List all stores
	#[clap(visible_alias = "l")]
	List,
}

#[derive(Debug, Args)]
pub struct StoreAddArgs {
	/// Store name
	pub name: String,

	/// Store directory [default: <home>/stores/<NAME>]
	#[clap(short, long)]
	pub path: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct StoreRemoveArgs {
	/// Store names
	#[clap(num_args = 1..)]
	pub names: Vec<String>,
}

#[derive(Debug, Subcommand)]
pub enum HandlerCommand {
	/// Create a handler from the template
	#[clap(visible_alias = "a")]
	#[command(arg_required_else_help = true)]
	Add(HandlerAddArgs),

	/// Remove handlers and delete their scripts
	#[clap(visible_alias = "r")]
	#[command(arg_required_else_help = true)]
	Remove(HandlerRemoveArgs),

	/// List all handlers
	#[clap(visible_alias = "l")]
	List,
}

#[derive(Debug, Args)]
pub struct HandlerAddArgs {
	/// Handler name; creates <home>/scripts/<NAME>.lua
	pub name: String,
}

#[derive(Debug, Args)]
pub struct HandlerRemoveArgs {
	/// Handler names
	#[clap(num_args = 1..)]
	pub names: Vec<String>,
}

#[derive(Debug, Args)]
pub struct AddArgs {
	/// Package id (the file/folder name inside the store)
	pub id: String,

	/// Package handler
	#[clap(short = 'H', long)]
	pub handler: String,

	/// Store to add to
	#[clap(short, long)]
	pub store: String,

	/// Handler-specific options, parsed against the options the handler declares
	#[clap(trailing_var_arg = true, allow_hyphen_values = true)]
	pub options: Vec<String>,
}

#[derive(Debug, Args)]
pub struct RemoveArgs {
	/// Package ids
	#[clap(num_args = 1..)]
	pub ids: Vec<String>,

	/// Store to remove from
	#[clap(short, long)]
	pub store: String,
}

#[derive(Debug, Args)]
pub struct CloneArgs {
	/// Package ids
	#[clap(num_args = 1..)]
	pub ids: Vec<String>,

	/// Store to clone from
	#[clap(short, long)]
	pub store: String,

	/// Destination directory [default: current directory]
	#[clap(short, long)]
	pub path: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct UpdateArgs {
	/// Package ids; with none and without `--all`, only check for updates
	pub ids: Vec<String>,

	/// Store to use
	#[clap(short, long)]
	pub store: String,

	/// Update every outdated package
	#[clap(short, long, conflicts_with_all = ["ids", "options"])]
	pub all: bool,

	/// Handler-specific options after `--`, parsed against the handler's declaration
	#[clap(last = true, allow_hyphen_values = true)]
	pub options: Vec<String>,
}

#[derive(Debug, Args)]
pub struct ListArgs {
	/// Store to list
	#[clap(short, long)]
	pub store: String,
}

#[derive(Debug, Args)]
pub struct CompleteArgs {
	/// Words typed so far
	#[clap(trailing_var_arg = true, allow_hyphen_values = true)]
	pub line: Vec<String>,
}
