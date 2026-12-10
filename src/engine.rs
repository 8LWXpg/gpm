//! Lua runtime. Knows nothing about stores or manifests: it loads a handler script
//! and runs its `latest` / `install` functions.

pub mod api;
pub mod ctx;
pub mod runtime;

pub use ctx::RunContext;
pub use runtime::Runtime;

#[cfg(test)]
mod tests;

use std::fs;
use std::io::ErrorKind;

use mlua::{Function, LuaSerdeExt, Table};

use crate::config::handlers::{self, HandlerDef, OptionKind, OptionSpec};
use crate::error::{Error, Result, ResultExt};

/// A handler script evaluated once; its functions are kept for later calls.
pub struct LoadedHandler {
	def: HandlerDef,
	runtime: Runtime,
	latest: mlua::RegistryKey,
	install: mlua::RegistryKey,
}

impl LoadedHandler {
	/// Evaluate `<handlers>/<name>.lua` and read its table.
	pub fn load(name: &str) -> Result<Self> {
		let path = handlers::script_path(name);
		let source = match fs::read_to_string(&path) {
			Ok(source) => source,
			Err(e) if e.kind() == ErrorKind::NotFound => {
				return Err(Error::NotFound(path)).context(|| format!("handler {name}"));
			}
			Err(source) => return Err(Error::Io { path, source }),
		};

		let runtime = Runtime::new()?;
		let lua = &runtime.lua;
		let table: Table = lua.load(&source).set_name(format!("@{}", path.display())).eval()?;
		let def = parse_def(lua, &table)?;
		let latest = lua.create_registry_value(required_function(&table, "latest")?)?;
		let install = lua.create_registry_value(required_function(&table, "install")?)?;

		Ok(Self {
			def,
			runtime,
			latest,
			install,
		})
	}

	/// Call `latest(ctx)`.
	pub fn latest(&self, rc: &RunContext) -> Result<String> {
		let version = self.call(rc, |lua, ctx| lua.registry_value::<Function>(&self.latest)?.call(ctx))?;
		non_empty("latest", version)
	}

	/// Call `install(ctx, version)`. Returns the path exactly as the script gave it;
	/// validating it is the host's job (`install::path`).
	pub fn install(&self, rc: &RunContext, version: &str) -> Result<String> {
		let path = self.call(rc, |lua, ctx| {
			lua.registry_value::<Function>(&self.install)?.call((ctx, version))
		})?;
		non_empty("install", path)
	}

	fn call<T>(&self, rc: &RunContext, call: impl FnOnce(&mlua::Lua, Table) -> mlua::Result<T>) -> Result<T> {
		let lua = &self.runtime.lua;
		let ctx = rc.to_lua(lua)?;
		Ok(call(lua, ctx)?)
	}
}

fn non_empty(field: &str, value: String) -> Result<String> {
	if value.is_empty() {
		Err(Error::Lua(format!("{field}: returned an empty string")))
	} else {
		Ok(value)
	}
}

fn parse_def(lua: &mlua::Lua, table: &Table) -> Result<HandlerDef> {
	let requires = match optional_table(table, "requires")? {
		Some(requires) => {
			let mut out = Vec::new();
			for (i, value) in requires.sequence_values::<String>().enumerate() {
				out.push(value.map_err(|e| Error::Lua(format!("requires[{}]: {e}", i + 1)))?);
			}
			out
		}
		None => Vec::new(),
	};

	let options = match optional_table(table, "options")? {
		Some(options) => {
			let mut out = Vec::new();
			for (i, option) in options.sequence_values::<Table>().enumerate() {
				let prefix = format!("options[{}]", i + 1);
				let option = option.map_err(|e| Error::Lua(format!("{prefix}: {e}")))?;
				out.push(parse_option(lua, &option, &prefix)?);
			}
			out
		}
		None => Vec::new(),
	};

	Ok(HandlerDef { requires, options })
}

fn parse_option(lua: &mlua::Lua, option: &Table, prefix: &str) -> Result<OptionSpec> {
	let name = required_string(option, "name", prefix)?;
	let kind = match optional_string(option, "kind", prefix)? {
		Some(kind) => match kind.as_str() {
			"string" => OptionKind::String,
			"bool" => OptionKind::Bool,
			"number" => OptionKind::Number,
			"path" => OptionKind::Path,
			other => {
				return Err(Error::Lua(format!("{prefix}.kind: unknown kind '{other}'")));
			}
		},
		None => OptionKind::String,
	};
	let positional = optional_bool(option, "positional", prefix)?.unwrap_or(false);
	let required = optional_bool(option, "required", prefix)?.unwrap_or(false);
	let default = match option
		.get::<Option<mlua::Value>>("default")
		.map_err(|e| Error::Lua(format!("{prefix}.default: {e}")))?
	{
		Some(value) => Some(
			lua.from_value::<toml::Value>(value)
				.map_err(|e| Error::Lua(format!("{prefix}.default: {e}")))?,
		),
		None => None,
	};
	let help = optional_string(option, "help", prefix)?;

	Ok(OptionSpec {
		name,
		kind,
		positional,
		required,
		default,
		help,
	})
}

fn optional_table(table: &Table, field: &str) -> Result<Option<Table>> {
	table
		.get::<Option<Table>>(field)
		.map_err(|e| Error::Lua(format!("{field}: {e}")))
}

fn required_function(table: &Table, field: &str) -> Result<mlua::Function> {
	match table
		.get::<Option<mlua::Function>>(field)
		.map_err(|e| Error::Lua(format!("{field}: {e}")))?
	{
		Some(function) => Ok(function),
		None => Err(Error::Lua(format!("{field}: missing"))),
	}
}

fn required_string(table: &Table, field: &str, prefix: &str) -> Result<String> {
	optional_string(table, field, prefix)?.ok_or_else(|| Error::Lua(format!("{prefix}.{field}: missing")))
}

fn optional_string(table: &Table, field: &str, prefix: &str) -> Result<Option<String>> {
	table
		.get::<Option<String>>(field)
		.map_err(|e| Error::Lua(format!("{prefix}.{field}: {e}")))
}

fn optional_bool(table: &Table, field: &str, prefix: &str) -> Result<Option<bool>> {
	table
		.get::<Option<bool>>(field)
		.map_err(|e| Error::Lua(format!("{prefix}.{field}: {e}")))
}
