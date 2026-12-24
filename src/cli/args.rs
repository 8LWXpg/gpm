use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum, ValueHint};
use clap_complete::engine::ArgValueCandidates;

use super::{complete, styles};

#[derive(Parser)]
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

#[derive(Subcommand)]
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
	#[command(hide = true)]
	Complete(CompleteArgs),

	/// Prints shell completion
	Completion(CompletionArgs),
}

#[derive(Args)]
pub struct InitArgs {}

#[derive(Subcommand)]
pub enum StoreCommand {
	/// Create a store
	#[clap(visible_alias = "a")]
	#[command(arg_required_else_help = true)]
	Add(StoreAddArgs),

	/// Remove stores and their packages
	#[clap(visible_alias = "r")]
	#[command(arg_required_else_help = true)]
	Remove(StoreRemoveArgs),

	/// List all stores
	#[clap(visible_alias = "l")]
	List,
}

#[derive(Args)]
pub struct StoreAddArgs {
	/// Store name
	pub name: String,

	/// Store directory [default: <home>/stores/<NAME>]
	#[clap(short, long, value_hint = ValueHint::DirPath)]
	pub path: Option<PathBuf>,
}

#[derive(Args)]
pub struct StoreRemoveArgs {
	/// Store names
	#[clap(num_args = 1.., add = ArgValueCandidates::new(complete::stores))]
	pub names: Vec<String>,
}

#[derive(Subcommand)]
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

#[derive(Args)]
pub struct HandlerAddArgs {
	/// Handler name; creates <home>/handlers/<NAME>.lua
	pub name: String,
}

#[derive(Args)]
pub struct HandlerRemoveArgs {
	/// Handler names
	#[clap(num_args = 1.., add = ArgValueCandidates::new(complete::handlers))]
	pub names: Vec<String>,
}

#[derive(Args)]
pub struct AddArgs {
	/// Package id (the file/folder name inside the store)
	pub id: String,

	/// Package handler
	#[clap(short = 'H', long, add = ArgValueCandidates::new(complete::handlers))]
	pub handler: String,

	/// Store to add to
	#[clap(short, long, add = ArgValueCandidates::new(complete::stores))]
	pub store: String,

	/// Handler-specific options after `--`
	#[clap(last = true, allow_hyphen_values = true)]
	pub options: Vec<String>,
}

#[derive(Args)]
pub struct RemoveArgs {
	/// Package ids
	#[clap(required = true)]
	pub ids: Vec<String>,

	/// Store to remove from
	#[clap(short, long, add = ArgValueCandidates::new(complete::stores))]
	pub store: String,
}

#[derive(Args)]
pub struct CloneArgs {
	/// Package ids
	#[clap(required = true)]
	pub ids: Vec<String>,

	/// Store to clone from
	#[clap(short, long, add = ArgValueCandidates::new(complete::stores))]
	pub store: String,

	/// Destination directory [default: .]
	#[clap(short, long, value_hint = ValueHint::DirPath)]
	pub path: Option<PathBuf>,

	/// Save the clone under this name instead of the package id
	#[clap(long)]
	pub rename: Option<String>,
}

#[derive(Args)]
pub struct UpdateArgs {
	/// Package ids; with none and without `--all`, only check for updates
	#[clap(num_args = 1..)]
	pub ids: Vec<String>,

	/// Store to use
	#[clap(short, long, add = ArgValueCandidates::new(complete::stores))]
	pub store: String,

	/// Update every outdated package
	#[clap(short, long, conflicts_with_all = ["ids", "options"])]
	pub all: bool,

	/// Handler-specific options after `--`, parsed against the handler's declaration
	#[clap(last = true, allow_hyphen_values = true)]
	pub options: Vec<String>,
}

#[derive(Args)]
pub struct ListArgs {
	/// Store to list
	#[clap(short, long, add = ArgValueCandidates::new(complete::stores))]
	pub store: String,
}

#[derive(Args)]
pub struct CompleteArgs {
	/// Word under the cursor
	#[arg(long, allow_hyphen_values = true)]
	pub current: String,
	/// Words before it, including the binary name
	#[arg(last = true)]
	pub words: Vec<String>,
}

#[derive(Args)]
pub struct CompletionArgs {
	pub shell: Shell,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Shell {
	Powershell,
	Bash,
	Zsh,
	Fish,
}
