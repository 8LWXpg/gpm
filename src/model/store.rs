//! A store: a directory gpm manages, holding installed packages and a manifest.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::context::Context;
use crate::error::Result;
use crate::model::manifest::Manifest;
use crate::model::package::Package;

pub const MANIFEST_FILE: &str = "version.toml";
/// Scratch space inside the store so the final move never crosses volumes.
pub const TMP_DIR: &str = ".tmp";

#[derive(Debug)]
pub struct Store {
	name: String,
	path: PathBuf,
	manifest: Manifest,
}

impl Store {
	/// Create the directory and an empty manifest, then register it.
	/// `path` is resolved against the cwd and cleaned; default is `<stores_dir>/<name>`.
	/// Refuses (`Error::DirExists`) to use a directory that already exists.
	pub fn create(ctx: &Context, name: &str, path: Option<PathBuf>) -> Result<Self> {
		todo!()
	}

	/// `Error::StoreNotFound` if not registered.
	pub fn open(ctx: &Context, name: &str) -> Result<Self> {
		todo!()
	}

	/// Every registered store, sorted by name.
	pub fn open_all(ctx: &Context) -> Result<Vec<Self>> {
		todo!()
	}

	/// Delete the store directory and unregister it.
	pub fn destroy(ctx: &Context, name: &str) -> Result<()> {
		todo!()
	}

	/// Write the manifest.
	pub fn save(&self) -> Result<()> {
		todo!()
	}

	pub fn name(&self) -> &str {
		&self.name
	}

	pub fn path(&self) -> &Path {
		&self.path
	}

	pub fn packages(&self) -> &BTreeMap<String, Package> {
		&self.manifest.packages
	}

	pub fn package(&self, id: &str) -> Option<&Package> {
		self.manifest.packages.get(id)
	}

	/// Where the installed package lives: `<store>/<id>`.
	pub fn dest(&self, id: &str) -> PathBuf {
		self.path.join(id)
	}

	/// Scratch directory for one install: `<store>/.tmp/<id>`.
	pub fn tmp(&self, id: &str) -> PathBuf {
		self.path.join(TMP_DIR).join(id)
	}

	/// Insert or replace a manifest entry (in memory; call `save`).
	pub fn insert(&mut self, id: String, package: Package) {
		self.manifest.packages.insert(id, package);
	}

	/// Delete `<store>/<id>` and its manifest entry (in memory; call `save`).
	pub fn remove_package(&mut self, id: &str) -> Result<()> {
		todo!()
	}
}
