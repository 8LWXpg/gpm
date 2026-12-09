//! A store: a directory gpm manages, holding installed packages and a manifest.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::config::manifest::{Manifest, ManifestError};
use crate::config::package::{Package, PackageError};
use crate::context::CTX;

pub type Result<T> = std::result::Result<T, StoreError>;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
	#[error("store '{0}' does not exist")]
	NotFound(String),
	#[error("store '{0}' already exists")]
	Exists(String),
	#[error("parent directory of '{}' does not exist", .0.display())]
	ParentNotFound(PathBuf),
	#[error("{0}")]
	Other(String),
	#[error("manifest: {0}")]
	Manifest(#[from] ManifestError),
	#[error("package: {0}")]
	Package(#[from] PackageError),
}

trait StoreIoExt<T> {
	/// Map selected [`io::ErrorKind`]s to a [`StoreError`]; everything else becomes [`StoreError::Other`].
	fn store(self, path: &Path, map: impl Fn(io::ErrorKind) -> Option<StoreError>) -> Result<T>;
}

impl<T> StoreIoExt<T> for io::Result<T> {
	fn store(self, path: &Path, map: impl Fn(io::ErrorKind) -> Option<StoreError>) -> Result<T> {
		self.map_err(|source| {
			map(source.kind()).unwrap_or_else(|| StoreError::Other(format!("{}: {source}", path.display())))
		})
	}
}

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
		fs::create_dir(&path).store(&path, |kind| {
			(kind == io::ErrorKind::NotFound).then(|| StoreError::ParentNotFound(path.clone()))
		})?;
		let manifest = Manifest::load(&path)?;
		manifest.save(&path)?;
		Ok(Self { name, path, manifest })
	}

	/// Open store `name` at `path`, error if any of the file/folder does not exist.
	pub(super) fn open(name: String, path: PathBuf) -> Result<Self> {
		if !path.exists() {
			return Err(StoreError::NotFound(name));
		}
		match Manifest::open(&path) {
			Ok(manifest) => Ok(Self { name, path, manifest }),
			Err(_) => Err(StoreError::NotFound(name)),
		}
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
	fn store_io_maps_selected_kind_and_falls_back_to_other() {
		let mapped = io::Result::<()>::Err(io::Error::from(io::ErrorKind::NotFound))
			.store(Path::new("store"), |kind| {
				(kind == io::ErrorKind::NotFound).then(|| StoreError::ParentNotFound("store".into()))
			})
			.unwrap_err();
		assert!(matches!(mapped, StoreError::ParentNotFound(_)));

		let other = io::Result::<()>::Err(io::Error::from(io::ErrorKind::PermissionDenied))
			.store(Path::new("store"), |_| None)
			.unwrap_err();
		assert!(matches!(other, StoreError::Other(_)));
	}
}
