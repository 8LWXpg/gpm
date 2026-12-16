//! Handler files and the declarations they return.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use mlua::{FromLua, Function, IntoLua, Lua, LuaSerdeExt, RegistryKey, Table, Value};

use crate::config::package::OptionMap;
use crate::context::CTX;
use crate::error::{Error, IoResultExt, Kind, Result};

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
			return Err(Kind::Lua(format!(
				"{prefix}.default: expected a string, integer, number or boolean"
			))
			.into());
		}
		let path = optional::<_, bool>(option, "path", &format!("{prefix}.path"))?.unwrap_or(false);
		if path && !matches!(default, Value::String(_)) {
			return Err(Kind::Lua(format!("{prefix}.path: only string options can be paths")).into());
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
	pub fn parse(&self, lua: &Lua, raw: &str) -> Result<Value> {
		let value = match &self.default {
			Value::String(_) => Value::String(lua.create_string(raw)?),
			Value::Integer(_) => Value::Integer(
				raw.parse()
					.map_err(|_| Kind::Invalid(format!("option '--{}': expected integer, got '{raw}'", self.name)))?,
			),
			Value::Number(_) => Value::Number(
				raw.parse()
					.map_err(|_| Kind::Invalid(format!("option '--{}': expected number, got '{raw}'", self.name)))?,
			),
			Value::Boolean(b) => Value::Boolean(!b),
			_ => unreachable!("default type is validated when the handler loads"),
		};
		self.finish(lua, value)
	}

	/// Resolve path options against the cwd; every other value passes through.
	/// An empty path stays empty: handlers use it for "not given".
	/// `std::path::absolute` is lexical: a path through a symlink is not resolved.
	fn finish(&self, lua: &Lua, value: Value) -> Result<Value> {
		match value {
			Value::String(s) if self.path && !s.as_bytes().is_empty() => {
				let raw = s.to_string_lossy();
				let path = std::path::absolute(Path::new(&*raw)).at(&*raw)?;
				Ok(Value::String(lua.create_string(path.to_string_lossy().as_bytes())?))
			}
			value => Ok(value),
		}
	}

	fn default_value(&self, lua: &Lua) -> Result<Value> {
		self.finish(lua, self.default.clone())
	}
}

/// A handler script: the declarations the host reads and the functions it calls.
pub struct HandlerDef {
	pub requires: Vec<String>,
	pub options: Vec<OptionSpec>,
	pub latest: RegistryKey,
	pub install: RegistryKey,
}

impl HandlerDef {
	/// Read `requires`, `options`, `latest` and `install` from a loaded handler table.
	pub fn from_table(lua: &Lua, table: &Table) -> Result<Self> {
		let requires = match optional::<_, Table>(table, "requires", "requires")? {
			Some(r) => r
				.sequence_values::<String>()
				.enumerate()
				.map(|(i, v)| v.map_err(|e| Kind::Lua(format!("requires[{}]: {e}", i + 1)).into()))
				.collect::<Result<Vec<_>>>()?,
			None => Vec::new(),
		};

		let options = match optional::<_, Table>(table, "options", "options")? {
			Some(options) => options
				.pairs::<String, Table>()
				.map(|entry| {
					let (name, option) = entry.map_err(|e| Kind::Lua(format!("options: {e}")))?;
					OptionSpec::from_table(name, &option)
				})
				.collect::<Result<Vec<_>>>()?,
			None => Vec::new(),
		};

		let latest = lua.create_registry_value(required::<_, Function>(table, "latest", "latest")?)?;
		let install = lua.create_registry_value(required::<_, Function>(table, "install", "install")?)?;

		Ok(Self {
			latest,
			install,
			requires,
			options,
		})
	}

	/// Parse `--name value` / `--flag` against the declarations, filling defaults.
	pub fn parse_options(&self, lua: &Lua, args: &[String]) -> Result<HashMap<String, Value>> {
		self.resolve_options(lua, args, None)
	}

	/// Parse CLI overrides over `base`: `None` applies defaults, `Some` requires every
	/// declared name and leaves stored values untouched.
	pub fn resolve_options(
		&self,
		lua: &Lua,
		args: &[String],
		base: Option<&OptionMap>,
	) -> Result<HashMap<String, Value>> {
		let mut options = match base {
			Some(base) => base
				.iter()
				.map(|(name, value)| Ok((name.clone(), lua.to_value(value)?)))
				.collect::<mlua::Result<HashMap<_, _>>>()?,
			None => self
				.options
				.iter()
				.map(|o| Ok((o.name.clone(), o.default_value(lua)?)))
				.collect::<Result<HashMap<_, _>>>()?,
		};

		let mut args = args.iter();
		while let Some(arg) = args.next() {
			let Some(name) = arg.strip_prefix("--") else {
				return Err(Kind::Invalid(format!("expected '--<name>', got '{arg}'")).into());
			};
			let spec = self
				.options
				.iter()
				.find(|o| o.name == name)
				.ok_or_else(|| Kind::Invalid(format!("unknown option '--{name}'")))?;
			let option = if spec.is_flag() {
				Value::Boolean(!spec.default.as_boolean().unwrap_or_default())
			} else {
				let value = args
					.next()
					.ok_or_else(|| Kind::Invalid(format!("option '--{name}' expects a value")))?;
				spec.parse(lua, value)?
			};
			options.insert(spec.name.clone(), option);
		}

		if base.is_some()
			&& let Some(spec) = self.options.iter().find(|s| !options.contains_key(&s.name))
		{
			return Err(Kind::Invalid(format!("missing option '{}' (pass --{} <value>)", spec.name, spec.name)).into());
		}

		Ok(options)
	}
}

fn optional<K: IntoLua, V: FromLua>(table: &Table, key: K, error_label: &str) -> Result<Option<V>> {
	table
		.get::<Option<V>>(key)
		.map_err(|e| Kind::Lua(format!("{error_label}: {e}")).into())
}

fn required<K: IntoLua, V: FromLua>(table: &Table, key: K, error_label: &str) -> Result<V> {
	optional(table, key, error_label)?.ok_or_else(|| Kind::Lua(format!("{error_label}: missing")).into())
}
