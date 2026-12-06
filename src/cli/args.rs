use std::path::PathBuf;
use std::sync::LazyLock;

use clap::{Args, Parser, Subcommand, builder::styling};

use crate::cli::{add, complete, init, list, remove, r#type, update, vault};
use crate::error::Result;

static ARGS: LazyLock<App> = LazyLock::new(|| App::parse());

pub fn dispatch() -> Result<()> {
	match &ARGS.command {
		TopCommand::Init(cmd) => init::init(cmd),
		TopCommand::Vault(cmd) => vault::vault(cmd),
		TopCommand::Type(cmd) => r#type::r#type(cmd),
		TopCommand::Add(cmd) => add::add(cmd),
		TopCommand::Remove(cmd) => remove::remove(cmd),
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

	/// Manage vaults
	#[clap(subcommand, visible_alias = "v")]
	#[command(arg_required_else_help = true)]
	Vault(VaultCommand),

	/// Manage package types
	#[clap(subcommand, visible_alias = "t")]
	#[command(arg_required_else_help = true)]
	Type(TypeCommand),

	/// Add a package to a vault
	#[clap(visible_alias = "a")]
	#[command(arg_required_else_help = true)]
	Add(AddArgs),

	/// Remove packages from a vault
	#[clap(visible_alias = "r")]
	#[command(arg_required_else_help = true)]
	Remove(RemoveArgs),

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
pub enum VaultCommand {
	/// Create a vault
	#[clap(visible_alias = "a")]
	#[command(arg_required_else_help = true)]
	Add(VaultAddArgs),

	/// Remove vaults and delete their directories
	#[clap(visible_alias = "r")]
	#[command(arg_required_else_help = true)]
	Remove(VaultRemoveArgs),

	/// List all vaults
	#[clap(visible_alias = "l")]
	List,
}

#[derive(Debug, Args)]
pub struct VaultAddArgs {
	/// Vault name
	pub name: String,

	/// Vault directory [default: <home>/vaults/<NAME>]
	#[clap(short, long)]
	pub path: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct VaultRemoveArgs {
	/// Vault names
	#[clap(num_args = 1..)]
	pub names: Vec<String>,
}

#[derive(Debug, Subcommand)]
pub enum TypeCommand {
	/// Create a type from the template
	#[clap(visible_alias = "a")]
	#[command(arg_required_else_help = true)]
	Add(TypeAddArgs),

	/// Remove types and delete their scripts
	#[clap(visible_alias = "r")]
	#[command(arg_required_else_help = true)]
	Remove(TypeRemoveArgs),

	/// List all types
	#[clap(visible_alias = "l")]
	List,
}

#[derive(Debug, Args)]
pub struct TypeAddArgs {
	/// Type name; creates <home>/scripts/<NAME>.lua
	pub name: String,
}

#[derive(Debug, Args)]
pub struct TypeRemoveArgs {
	/// Type names
	#[clap(num_args = 1..)]
	pub names: Vec<String>,
}

#[derive(Debug, Args)]
pub struct AddArgs {
	/// Package id (the file/folder name inside the vault)
	pub id: String,

	/// Package type
	pub r#type: String,

	/// Vault to add to
	#[clap(short, long)]
	pub vault: String,

	/// Type-specific options, parsed against the options the type declares
	#[clap(trailing_var_arg = true, allow_hyphen_values = true)]
	pub options: Vec<String>,
}

#[derive(Debug, Args)]
pub struct RemoveArgs {
	/// Package ids
	#[clap(num_args = 1..)]
	pub ids: Vec<String>,

	/// Vault to remove from
	#[clap(short, long)]
	pub vault: String,
}

#[derive(Debug, Args)]
pub struct UpdateArgs {
	/// Package ids; with none and without `--all`, only check for updates
	pub ids: Vec<String>,

	/// Vault to use [default: all vaults]
	#[clap(short, long)]
	pub vault: Option<String>,

	/// Update every outdated package
	#[clap(short, long)]
	pub all: bool,
}

#[derive(Debug, Args)]
pub struct ListArgs {
	/// Vault to list [default: all vaults]
	#[clap(short, long)]
	pub vault: Option<String>,
}

#[derive(Debug, Args)]
pub struct CompleteArgs {
	/// Words typed so far
	#[clap(trailing_var_arg = true, allow_hyphen_values = true)]
	pub line: Vec<String>,
}
