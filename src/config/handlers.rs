//! Handler files and the declarations they return.

use std::path::PathBuf;

use crate::context::CTX;

/// Where handler `name` lives.
pub fn script_path(name: &str) -> PathBuf {
	CTX.handlers_dir.join(format!("{name}.lua"))
}

/// A declared handler option.
#[derive(Debug, Clone)]
pub struct OptionSpec {
	pub name: String,
	pub kind: OptionKind,
	pub positional: bool,
	pub required: bool,
	pub default: Option<toml::Value>,
	pub help: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OptionKind {
	#[default]
	String,
	Bool,
	Number,
	Path,
}

/// The parts of a handler table the host reads: declarations and functions.
pub struct HandlerDef {
	pub requires: Vec<String>,
	pub options: Vec<OptionSpec>,
}
