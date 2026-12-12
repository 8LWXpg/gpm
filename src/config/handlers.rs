//! Handler files and the declarations they return.

use std::path::PathBuf;

use mlua::{FromLua, IntoLua, Lua, Table, Value};
use path_clean::PathClean;

use crate::context::CTX;
use crate::error::{Error, Result};

/// Where handler `name` lives.
pub fn script_path(name: &str) -> PathBuf {
	CTX.handlers_dir.join(format!("{name}.lua"))
}

/// A declared handler option.
///
/// The type of `default` is the option's type: string, integer, number or boolean.
/// A boolean option is a flag and takes no value on the command line.
#[derive(Debug, Clone)]
pub struct OptionSpec {
	pub name: String,
	pub default: Value,
	pub help: String,
	/// String options only: resolve the value against the user's cwd.
	pub path: bool,
}

impl OptionSpec {
	/// Build one spec from its declaration table, `name = { default, path?, help }`.
	fn from_table(name: String, option: &Table) -> Result<Self> {
		let prefix = format!("options.{name}");
		let default = required::<_, Value>(option, 1, &format!("{prefix}.default"))?;
		if !matches!(
			default,
			Value::String(_) | Value::Integer(_) | Value::Number(_) | Value::Boolean(_)
		) {
			return Err(Error::Lua(format!(
				"{prefix}.default: expected a string, integer, number or boolean"
			)));
		}
		let path = optional::<_, bool>(option, "path", &format!("{prefix}.path"))?.unwrap_or(false);
		if path && !matches!(default, Value::String(_)) {
			return Err(Error::Lua(format!("{prefix}.path: only string options can be paths")));
		}
		let help = required::<_, String>(option, "help", &format!("{prefix}.help"))?;

		Ok(Self {
			name,
			default,
			help,
			path,
		})
	}

	/// A flag takes no value; passing it toggles `default`.
	pub fn is_flag(&self) -> bool {
		matches!(self.default, Value::Boolean(_))
	}

	/// Build the Lua value for this option from a command line string.
	///
	/// Must run before the process switches into the package's scoped dir:
	/// path options resolve against the cwd gpm was called from.
	pub fn parse(&self, lua: &Lua, s: &str) -> mlua::Result<Value> {
		use Value;
		Ok(match &self.default {
			Value::String(_) if self.path && !s.is_empty() => {
				let cwd = std::env::current_dir().map_err(mlua::Error::external)?;
				let p = cwd.join(s).clean();
				Value::String(lua.create_string(p.to_string_lossy().as_bytes())?)
			}
			Value::String(_) => Value::String(lua.create_string(s)?),
			Value::Integer(_) => Value::Integer(s.parse().map_err(mlua::Error::external)?),
			Value::Number(_) => Value::Number(s.parse().map_err(mlua::Error::external)?),
			Value::Boolean(b) => Value::Boolean(!b),
			_ => unreachable!("default type is validated when the handler loads"),
		})
	}
}

/// The parts of a handler table the host reads: declarations and functions.
pub struct HandlerDef {
	pub requires: Vec<String>,
	pub options: Vec<OptionSpec>,
}

impl HandlerDef {
	/// Read `requires` and `options` from a loaded handler table.
	pub fn from_table(table: &Table) -> Result<Self> {
		let requires = match optional::<_, Table>(table, "requires", "requires")? {
			Some(r) => r
				.sequence_values::<String>()
				.enumerate()
				.map(|(i, v)| v.map_err(|e| Error::Lua(format!("requires[{}]: {e}", i + 1))))
				.collect::<Result<Vec<_>>>()?,
			None => Vec::new(),
		};

		let mut options = match optional::<_, Table>(table, "options", "options")? {
			Some(options) => options
				.pairs::<String, Table>()
				.map(|entry| {
					let (name, option) = entry.map_err(|e| Error::Lua(format!("options: {e}")))?;
					OptionSpec::from_table(name, &option)
				})
				.collect::<Result<Vec<_>>>()?,
			None => Vec::new(),
		};

		Ok(Self { requires, options })
	}
}

fn optional<K: IntoLua, V: FromLua>(table: &Table, key: K, error_label: &str) -> Result<Option<V>> {
	table
		.get::<Option<V>>(key)
		.map_err(|e| Error::Lua(format!("{error_label}: {e}")))
}

fn required<K: IntoLua, V: FromLua>(table: &Table, key: K, error_label: &str) -> Result<V> {
	optional(table, key, error_label)?.ok_or_else(|| Error::Lua(format!("{error_label}: missing")))
}
