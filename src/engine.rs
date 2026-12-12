//! Lua runtime. Knows nothing about stores or manifests: it loads a handler script
//! and runs its `latest` / `install` functions.

mod api;
mod ctx;
mod runtime;

pub use ctx::RunContext;
pub use runtime::Runtime;

#[cfg(test)]
mod tests;

use std::fs;
use std::io::ErrorKind;

use mlua::{Function, Lua, RegistryKey, Table};

use crate::config::handlers::{self, HandlerDef};
use crate::error::{Error, Result, ResultExt};

/// A handler script evaluated once; its functions are kept for later calls.
pub struct LoadedHandler {
	def: HandlerDef,
	runtime: Runtime,
	latest: RegistryKey,
	install: RegistryKey,
}

impl LoadedHandler {
	/// Evaluate `<handlers>/<name>.lua` and read its table.
	pub fn load(name: &str) -> Result<Self> {
		let path = handlers::script_path(name);
		let source = match fs::read_to_string(&path) {
			Ok(source) => source,
			Err(source) => return Err(Error::Io { path, source }),
		};

		let runtime = Runtime::new()?;
		let lua = &runtime.lua;
		let table: Table = lua.load(&source).set_name(format!("@{}", path.display())).eval()?;
		let def = HandlerDef::from_table(&table)?;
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

	fn call<T, F: FnOnce(&Lua, Table) -> mlua::Result<T>>(&self, rc: &RunContext, call: F) -> Result<T> {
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

fn required_function(table: &Table, field: &str) -> Result<Function> {
	match table
		.get::<Option<Function>>(field)
		.map_err(|e| Error::Lua(format!("{field}: {e}")))?
	{
		Some(function) => Ok(function),
		None => Err(Error::Lua(format!("{field}: missing"))),
	}
}
