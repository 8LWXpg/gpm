//! `<store>/versions.toml`: the packages in one store.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::config::package::Package;
use crate::error::{Error, IoResultExt, Kind, Result, ResultExt};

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

	/// Reject ids that cannot name a package: not a single normal path component,
	/// or the manifest file itself.
	pub fn check_id(id: &str) -> Result<()> {
		let mut comps = Path::new(id).components();
		let single = matches!((comps.next(), comps.next()), (Some(Component::Normal(_)), None));
		if !single || id == MANIFEST_FILE {
			Err(Kind::Invalid("invalid id".into()).into())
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
		match fs::write(&path, text) {
			Ok(()) => Ok(()),
			Err(e) if e.kind() == io::ErrorKind::NotFound => {
				Err(Error::notfound(format!("parent directory of '{}'", path.display())))
			}
			Err(e) => Err(e).at(&path),
		}
	}

	fn read(path: &Path) -> Result<Self> {
		let text = match fs::read_to_string(path) {
			Ok(text) => text,
			Err(e) if e.kind() == io::ErrorKind::NotFound => {
				return Err(Error::notfound(path.display()));
			}
			Err(e) => return Err(e).at(path),
		};
		toml::from_str(&text).context(|| path.display())
	}
}
