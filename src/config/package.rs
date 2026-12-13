//! A package as recorded in a store manifest.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::engine::Handler;
use crate::error::{IoResultExt, Result};
use crate::scopedir::ScopeDir;

/// Values of handler options, keyed by option name.
pub type OptionMap = BTreeMap<String, toml::Value>;

/// The id is the manifest key and the file/folder name inside the store.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
	pub handler: String,
	/// Last installed version, as returned by the handler's `latest`.
	pub version: String,
	#[serde(default)]
	pub options: OptionMap,
}

impl Package {
	/// Load `handler`, run it in a scoped dir under `store`, and move the result to
	/// `store/<id>`. Options are parsed before the cwd changes.
	pub fn create(id: &str, store: &Path, handler: String, options: Vec<String>) -> Result<Self> {
		let h = Handler::load(&handler, id, &options, None)?;
		h.check_requires()?;

		let _scoped = ScopeDir::create(store)?;
		let version = h.latest()?;
		let result = h.install(&version)?;
		replace(&store.join(id), &result)?;

		Ok(Self {
			handler,
			version,
			options: h.options()?,
		})
	}

	/// Re-run `latest`; install and update the record only if the version changed.
	/// `args` are CLI overrides resolved against the stored options.
	pub fn update(&mut self, id: &str, store: &Path, args: &[String]) -> Result<bool> {
		let h = Handler::load(&self.handler, id, args, Some(&self.options))?;
		h.check_requires()?;

		let _scoped = ScopeDir::create(store)?;
		let version = h.latest()?;
		if version == self.version {
			return Ok(false);
		}
		let result = h.install(&version)?;
		replace(&store.join(id), &result)?;
		self.version = version;
		self.options = h.options()?;
		Ok(true)
	}

	/// Newest version for this package, without installing.
	pub fn latest(&self, id: &str, store: &Path) -> Result<String> {
		let h = Handler::load(&self.handler, id, &[], Some(&self.options))?;
		let _scoped = ScopeDir::create(store)?;
		h.latest()
	}
}

/// Delete `dest` if present, then move `source` into place.
fn replace(dest: &Path, source: &Path) -> Result<()> {
	if dest.exists() {
		if dest.is_dir() {
			fs::remove_dir_all(dest)
		} else {
			fs::remove_file(dest)
		}
		.at(dest)?;
	}
	fs::rename(source, dest).at(dest)
}
