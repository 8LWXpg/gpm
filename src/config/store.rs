//! A store: a directory gpm manages, holding installed packages and a manifest.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::config::manifest::Manifest;
use crate::config::package::Package;
use crate::context::CTX;
use crate::error::{Error, Result, ResultExt};

#[derive(Debug)]
pub struct Store {
	pub name: String,
	pub path: PathBuf,
	manifest: Manifest,
}

impl Store {
	/// Create the directory and an empty manifest.
	/// Default is `<stores_dir>/<name>`.
	pub(super) fn create(name: String, path: Option<PathBuf>) -> Result<Self> {
		let path = match path {
			Some(p) => p,
			None => CTX.stores_dir.join(&name).to_owned(),
		};
		fs::create_dir(&path)
			.map_err(|e| match e.kind() {
				io::ErrorKind::NotFound => Error::ParentNotFound(path.clone()),
				io::ErrorKind::AlreadyExists => Error::Exists,
				_ => Error::Io {
					path: path.clone(),
					source: e,
				},
			})
			.context(|| format!("store {name}"))?;
		let manifest = Manifest::load(&path).context(|| format!("store {name}"))?;
		manifest.save(&path).context(|| format!("store {name}"))?;
		Ok(Self { name, path, manifest })
	}

	/// Open store `name` at `path`, error if any of the file/folder does not exist.
	pub(super) fn open(name: String, path: PathBuf) -> Result<Self> {
		let manifest = Manifest::open(&path).context(|| format!("store {name}"))?;
		Ok(Self { name, path, manifest })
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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn open_missing_manifest_is_not_found() {
		let dir = tempfile::tempdir().unwrap();
		let err = Store::open("s".into(), dir.path().to_path_buf()).unwrap_err();
		assert!(matches!(err.root(), Error::NotFound(p) if p == &dir.path().join("versions.toml")));
	}

	#[test]
	fn open_invalid_manifest_propagates() {
		let dir = tempfile::tempdir().unwrap();
		fs::write(dir.path().join("versions.toml"), "not toml").unwrap();
		let err = Store::open("s".into(), dir.path().to_path_buf()).unwrap_err();
		assert!(matches!(err.root(), Error::TomlDe(_)));
	}
}
