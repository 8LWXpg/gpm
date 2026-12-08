//! Paths and constants gpm runs against.

use std::env;
use std::path::PathBuf;
use std::sync::LazyLock;

pub static CTX: LazyLock<Context> = LazyLock::new(Context::default);

/// Program globals
pub struct Context {
	/// `$GPM_HOME` if set, otherwise `~/.gpm`.
	pub home: PathBuf,
	/// Global store registry, `<home>/config.toml`.
	pub registry: PathBuf,
	/// Default parent of newly created stores.
	pub stores_dir: PathBuf,
	/// Handler scripts, `<home>/scripts`.
	pub handlers_dir: PathBuf,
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
			stores_dir: home.join("stores"),
			handlers_dir: home.join("handlers"),
			lib_dir: home.join("lib"),
			home,
		}
	}
}
