//! A store: a directory gpm manages, holding installed packages and a manifest.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::context::Context;
use crate::error::Result;
use crate::model::manifest::Manifest;
use crate::model::package::Package;

#[derive(Debug)]
pub struct Store {
	pub name: String,
	pub path: PathBuf,
	manifest: Manifest,
}

impl Store {
	/// Create the directory and an empty manifest, then register it.
	/// `path` is resolved against the cwd and cleaned; default is `<stores_dir>/<name>`.
	/// Refuses (`Error::DirExists`) to use a directory that already exists.
	pub(super) fn create(name: &str, path: Option<PathBuf>) -> Result<Self> {
		todo!()
	}

	/// Delete the store directory and unregister it.
	pub fn destroy(name: &str) -> Result<()> {
		todo!()
	}

	/// Write the manifest.
	pub fn save(&self) -> Result<()> {
		todo!()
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

	/// Insert or replace a manifest entry.
	pub fn insert(&mut self, id: String, package: Package) {
		self.manifest.packages.insert(id, package);
	}

	/// Delete `<store>/<id>` and its manifest entry.
	pub fn remove_package(&mut self, id: &str) -> Result<()> {
		todo!()
	}
}
