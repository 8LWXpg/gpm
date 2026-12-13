//! Lua runtime. Knows nothing about stores or manifests: it loads a handler script
//! and runs its `latest` / `install` functions.

mod api;
mod ctx;
mod handlers;
mod runtime;

pub use ctx::RunContext;
pub use handlers::script_path;
pub use runtime::Runtime;

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

use mlua::{Function, Lua, LuaSerdeExt, Table};

use crate::config::package::OptionMap;
use crate::engine::handlers::HandlerDef;
use crate::error::{Error, IoResultExt, Result};

/// One handler script evaluated for one package run: its Lua state, the declarations
/// and functions it loaded, and the context those functions receive.
pub struct Handler {
	def: HandlerDef,
	runtime: Runtime,
	ctx: RunContext,
}

impl Handler {
	/// Evaluate `<handlers>/<name>.lua` for package `id`.
	///
	/// `base` is the stored options for update; `None` applies the declared defaults
	/// (add). Options are resolved here, before the caller enters the scoped dir.
	pub fn load(name: &str, id: &str, args: &[String], base: Option<&OptionMap>) -> Result<Self> {
		let path = handlers::script_path(name);
		let source = match fs::read_to_string(&path) {
			Ok(source) => source,
			Err(source) => return Err(Error::Io { path, source }),
		};

		let runtime = Runtime::new()?;
		let lua = &runtime.lua;
		let table: Table = lua.load(&source).set_name(format!("@{}", path.display())).eval()?;
		let def = HandlerDef::from_table(lua, &table)?;
		let options = def.resolve_options(lua, args, base)?;

		Ok(Self {
			def,
			runtime,
			ctx: RunContext {
				package_id: id.to_owned(),
				options,
			},
		})
	}

	/// Call `latest(ctx)`.
	pub fn latest(&self) -> Result<String> {
		let version = self.call(|lua, ctx| lua.registry_value::<Function>(&self.def.latest)?.call(ctx))?;
		non_empty("latest", version)
	}

	/// Call `install(ctx, version)`, validate and return absolute path.
	pub fn install(&self, version: &str) -> Result<PathBuf> {
		let raw = self.call(|lua, ctx| lua.registry_value::<Function>(&self.def.install)?.call((ctx, version)))?;
		let raw = non_empty("install", raw)?;
		confine(&raw)
	}

	/// The resolved options, converted to TOML for the store manifest.
	pub fn options(self) -> Result<OptionMap> {
		let lua = self.runtime.lua;
		self.ctx
			.options
			.into_iter()
			.map(|(name, value)| Ok((name, lua.from_value(value)?)))
			.collect()
	}

	/// Fail if a declared external tool is not on PATH.
	pub fn check_requires(&self) -> Result<()> {
		for tool in &self.def.requires {
			if which::which(tool).is_err() {
				return Err(Error::MissingTool(tool.clone()));
			}
		}
		Ok(())
	}

	fn call<T, F: FnOnce(&Lua, Table) -> mlua::Result<T>>(&self, call: F) -> Result<T> {
		let lua = &self.runtime.lua;
		let ctx = self.ctx.build(lua)?;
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

/// A handler's result: relative, inside the cwd, and existing.
fn confine(result: &str) -> Result<PathBuf> {
	let path = Path::new(result);
	if path.is_absolute() {
		return Err(Error::invalid_result(result, "must be relative"));
	}
	let cwd = std::env::current_dir().at(".")?;
	let path = std::path::absolute(path).at(result)?;
	if !path.starts_with(&cwd) {
		return Err(Error::invalid_result(
			result,
			"returned path is outside of working directory",
		));
	}
	if !path.exists() {
		return Err(Error::invalid_result(result, "does not exist"));
	}
	Ok(path)
}
