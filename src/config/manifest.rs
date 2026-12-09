//! `<store>/version.toml`: the packages in one store.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::package::Package;

static MANIFEST_FILE: &str = "versions.toml";

pub type Result<T> = std::result::Result<T, ManifestError>;

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
	#[error("failed to read: {0}")]
	Read(String),
	#[error("failed to write: {0}")]
	Write(String),
	#[error("toml deserialize: {0}")]
	TomlDeserialize(String),
	#[error("toml serialize: {0}")]
	TomlSerialize(String),
}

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
		let text = toml::to_string(self).map_err(|e| ManifestError::TomlSerialize(e.to_string()))?;
		fs::write(&path, text).map_err(|e| ManifestError::Write(format!("{}: {e}", path.display())))
	}

	fn read(path: &Path) -> Result<Self> {
		let text = fs::read_to_string(path).map_err(|e| ManifestError::Read(format!("{}: {e}", path.display())))?;
		toml::from_str(&text).map_err(|e| ManifestError::TomlDeserialize(e.to_string()))
	}
}
