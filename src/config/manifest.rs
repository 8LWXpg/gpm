//! `<store>/versions.toml`: the packages in one store.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::config::package::Package;
use crate::error::{Error, Result, ResultExt};

static MANIFEST_FILE: &str = "versions.toml";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Manifest {
	/// Key: package id.
	#[serde(default)]
	pub packages: BTreeMap<String, Package>,
}

impl Manifest {
	fn get_path(dir: &Path) -> PathBuf {
		dir.join(MANIFEST_FILE)
	}

	/// Reject ids that cannot name a package: empty, or the manifest file itself.
	pub fn check_id(id: &str) -> Result<()> {
		if id.is_empty() || id == MANIFEST_FILE {
			Err(Error::InvalidId)
		} else {
			Ok(())
		}
	}

	/// Loads dir/MANIFEST_FILE, empty if not exist.
	pub fn load(dir: &Path) -> Result<Self> {
		let path = Self::get_path(dir);
		Ok(if path.exists() {
			Self::read(&path)?
		} else {
			Self {
				packages: BTreeMap::new(),
			}
		})
	}

	/// Open manifest in `dir`, Error if not exist.
	pub fn open(dir: &Path) -> Result<Self> {
		Self::read(&Self::get_path(dir))
	}

	/// Saves at dir/MANIFEST_FILE.
	pub fn save(&self, dir: &Path) -> Result<()> {
		let path = Self::get_path(dir);
		let text = toml::to_string(self).context(|| path.display())?;
		fs::write(&path, text).map_err(|e| match e.kind() {
			io::ErrorKind::NotFound => Error::ParentNotFound(path.clone()),
			_ => Error::Io {
				path: path.clone(),
				source: e,
			},
		})
	}

	fn read(path: &Path) -> Result<Self> {
		let text = match fs::read_to_string(path) {
			Ok(text) => text,
			Err(e) if e.kind() == io::ErrorKind::NotFound => {
				return Err(Error::NotExists(path.into()));
			}
			Err(e) => {
				return Err(Error::Io {
					path: path.into(),
					source: e,
				});
			}
		};
		toml::from_str(&text).context(|| path.display())
	}
}
