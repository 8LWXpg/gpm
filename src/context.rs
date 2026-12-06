//! Paths and constants gpm runs against.

use std::env;
use std::path::PathBuf;
use std::sync::LazyLock;

pub static CTX: LazyLock<Context> = LazyLock::new(Context::default);

/// Program globals
pub struct Context {
	/// `$GPM_HOME` if set, otherwise `~/.gpm`.
	pub home: PathBuf,
	/// Global store registry.
	pub registry: PathBuf,
	pub store_config: &'static str,
	/// Default parent of newly created stores.
	pub stores_dir: PathBuf,
	/// Handler scripts, `<name>.lua`.
	pub scripts_dir: PathBuf,
	pub handlers_config: PathBuf,
	/// Definition files for the editor (`meta.lua`).
	pub lib_dir: PathBuf,
}

impl Default for Context {
	fn default() -> Self {
		let home: PathBuf = if let Ok(s) = env::var("GPM_HOME") {
			s.into()
		} else {
			dirs::home_dir().unwrap().join(".gpm")
		};
		Self {
			registry: home.join("config.toml"),
			store_config: "version.toml",
			stores_dir: home.join("stores"),
			scripts_dir: home.join("scripts"),
			handlers_config: home.join("handlers.toml"),
			lib_dir: home.join("lib"),
			home,
		}
	}
}
