//! Paths and constants gpm runs against.

use std::path::PathBuf;
use std::sync::LazyLock;

pub static CTX: LazyLock<Context> = LazyLock::new(Context::default);

/// Program globals
pub struct Context {
	pub home: PathBuf,
	/// Global vault registry.
	pub registry: PathBuf,
	pub vault_config: &'static str,
	/// Default parent of newly created vaults.
	pub vaults_dir: PathBuf,
	/// Type scripts, `<name>.lua`.
	pub scripts_dir: PathBuf,
	pub types_config: PathBuf,
	/// Definition files for the editor (`meta.lua`).
	pub lib_dir: PathBuf,
}

impl Default for Context {
	fn default() -> Self {
		let home = dirs::home_dir().unwrap().join(".gpm");
		Self {
			registry: home.join("config.toml"),
			vault_config: "version.toml",
			vaults_dir: home.join("vaults"),
			scripts_dir: home.join("scripts"),
			types_config: home.join("types.toml"),
			lib_dir: home.join("lib"),
			home,
		}
	}
}
