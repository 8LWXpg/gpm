//! Handler files and the declarations they return.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use clap::builder::{PathBufValueParser, TypedValueParser};
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use mlua::{FromLua, Function, IntoLua, Lua, LuaSerdeExt, RegistryKey, Table, Value};

use crate::config::package::OptionMap;
use crate::context::CTX;
use crate::error::{IoResultExt, Kind, Result};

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
		if name == "help" {
			return Err(Kind::Lua(format!("{prefix}: reserved name")).into());
		}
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

	/// Builds the clap argument, using the stored value as default when present.
	fn arg(&self, base: Option<&OptionMap>) -> Result<Arg> {
		let arg = Arg::new(&self.name).long(&self.name).help(&self.help);
		let stored = base.and_then(|base| base.get(&self.name));
		let mismatch = || {
			Kind::Invalid(format!(
				"option '--{}': stored value does not match the handler's declared type",
				self.name
			))
		};

		let arg = match &self.default {
			Value::Boolean(default) => {
				let default = match stored {
					Some(toml::Value::Boolean(b)) => *b,
					Some(_) => return Err(mismatch().into()),
					None => *default,
				};
				arg.action(if default {
					ArgAction::SetFalse
				} else {
					ArgAction::SetTrue
				})
			}
			Value::String(default) => {
				let default = match stored {
					Some(toml::Value::String(s)) => s.clone(),
					Some(_) => return Err(mismatch().into()),
					None => default.to_str()?.to_string(),
				};
				let arg = if self.path {
					arg.value_parser(PathBufValueParser::new().try_map(std::path::absolute))
				} else {
					arg.value_parser(value_parser!(String))
				};
				arg.default_value(default)
			}
			Value::Integer(default) => {
				let default = match stored {
					Some(toml::Value::Integer(i)) => *i,
					Some(_) => return Err(mismatch().into()),
					None => *default,
				};
				arg.value_parser(value_parser!(i64))
					.allow_negative_numbers(true)
					.default_value(default.to_string())
			}
			Value::Number(default) => {
				let default = match stored {
					Some(toml::Value::Float(f)) => *f,
					Some(_) => return Err(mismatch().into()),
					None => *default,
				};
				arg.value_parser(value_parser!(f64))
					.allow_negative_numbers(true)
					.default_value(default.to_string())
			}
			_ => unreachable!("default type is validated when the handler loads"),
		};
		Ok(arg)
	}

	/// Reads the resolved option value from clap's matches.
	fn value(&self, lua: &Lua, matches: &ArgMatches) -> Result<Value> {
		let name = &self.name;
		let missing = || Kind::Lua(format!("options.{name}: missing from parsed arguments"));
		let value = match &self.default {
			Value::Boolean(_) => Value::Boolean(matches.get_flag(name)),
			Value::String(_) if self.path => {
				let path = matches.get_one::<PathBuf>(name).ok_or_else(missing)?;
				Value::String(lua.create_string(path.as_os_str().as_encoded_bytes())?)
			}
			Value::String(_) => {
				let s = matches.get_one::<String>(name).ok_or_else(missing)?;
				Value::String(lua.create_string(s)?)
			}
			Value::Integer(_) => Value::Integer(*matches.get_one::<i64>(name).ok_or_else(missing)?),
			Value::Number(_) => Value::Number(*matches.get_one::<f64>(name).ok_or_else(missing)?),
			_ => unreachable!("default type is validated when the handler loads"),
		};
		Ok(value)
	}
}

/// A handler script: the declarations the host reads and the functions it calls.
pub struct HandlerDef {
	pub name: String,
	pub requires: Vec<String>,
	pub options: Vec<OptionSpec>,
	pub latest: RegistryKey,
	pub install: RegistryKey,
}

impl HandlerDef {
	/// Load `<handlers>/<name>.lua` and read `requires`, `options`, `latest` and `install`.
	pub fn new(name: &str, lua: &Lua) -> Result<Self> {
		let path = script_path(name);
		let source = fs::read_to_string(&path).at(&path)?;
		let table: Table = lua.load(&source).set_name(format!("@{}", path.display())).eval()?;
		let requires = match optional::<_, Table>(&table, "requires", "requires")? {
			Some(r) => r
				.sequence_values::<String>()
				.enumerate()
				.map(|(i, v)| v.map_err(|e| Kind::Lua(format!("requires[{}]: {e}", i + 1)).into()))
				.collect::<Result<Vec<_>>>()?,
			None => Vec::new(),
		};

		let options = match optional::<_, Table>(&table, "options", "options")? {
			Some(options) => options
				.pairs::<String, Table>()
				.map(|entry| {
					let (name, option) = entry.map_err(|e| Kind::Lua(format!("options: {e}")))?;
					OptionSpec::from_table(name, &option)
				})
				.collect::<Result<Vec<_>>>()?,
			None => Vec::new(),
		};

		let latest = lua.create_registry_value(required::<_, Function>(&table, "latest", "latest")?)?;
		let install = lua.create_registry_value(required::<_, Function>(&table, "install", "install")?)?;

		Ok(Self {
			name: name.to_owned(),
			latest,
			install,
			requires,
			options,
		})
	}

	/// Build the clap command for this handler's declared options.
	pub fn command(&self, base: Option<&OptionMap>) -> Result<Command> {
		let usage = match base {
			None => format!("--handler {} --", self.name),
			Some(_) => "--".to_owned(),
		};
		let mut command = Command::new(&self.name)
			.bin_name(usage)
			.no_binary_name(true)
			.styles(crate::cli::styles());
		for spec in &self.options {
			command = command.arg(spec.arg(base)?);
		}
		Ok(command)
	}

	/// Parse CLI overrides over `base`: `None` applies handler defaults, `Some` uses
	/// stored values as defaults, with CLI arguments taking precedence.
	pub fn resolve_options(
		&self,
		lua: &Lua,
		args: &[String],
		base: Option<&OptionMap>,
	) -> Result<HashMap<String, Value>> {
		let matches = self.command(base)?.try_get_matches_from(args).map_err(Kind::Clap)?;

		let mut options = match base {
			Some(base) => base
				.iter()
				.map(|(name, value)| Ok((name.clone(), lua.to_value(&value)?)))
				.collect::<mlua::Result<HashMap<_, _>>>()?,
			None => HashMap::new(),
		};
		for spec in &self.options {
			options.insert(spec.name.clone(), spec.value(lua, &matches)?);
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
