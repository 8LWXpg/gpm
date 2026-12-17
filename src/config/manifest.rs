//! `<store>/versions.toml`: the packages in one store.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::package::Package;
use crate::config::{read_toml, write_toml};
use crate::error::{Kind, Result};

static MANIFEST_FILE: &str = "versions.toml";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Manifest {
	/// Key: package id.
	#[serde(default)]
	pub packages: BTreeMap<String, Package>,
}

impl Manifest {
	/// Path of the manifest file in `dir`.
	pub fn path(dir: &Path) -> PathBuf {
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

	/// Look up a package; `NotFound` if missing. Caller adds context.
	pub fn get(&self, id: &str) -> Result<&Package> {
		Ok(self.packages.get(id).ok_or(Kind::NotFound)?)
	}

	/// Look up a package mutably; `NotFound` if missing. Caller adds context.
	pub fn get_mut(&mut self, id: &str) -> Result<&mut Package> {
		Ok(self.packages.get_mut(id).ok_or(Kind::NotFound)?)
	}

	/// Open manifest in `dir`, Error if not exist.
	pub fn open(dir: &Path) -> Result<Self> {
		read_toml(&Self::path(dir))
	}

	/// Saves at dir/MANIFEST_FILE.
	pub fn save(&self, dir: &Path) -> Result<()> {
		write_toml(&Self::path(dir), self)
	}
}

#[cfg(test)]
mod tests {
	use super::Manifest;
	use crate::error::Kind;

	#[test]
	fn check_id_allows_only_one_normal_name() {
		assert!(Manifest::check_id("fzf").is_ok());
		for bad in ["", "../x", "a/b", "versions.toml"] {
			let err = Manifest::check_id(bad).unwrap_err();
			assert!(matches!(err.kind, Kind::Invalid(_)), "{bad}: {err:?}");
		}
	}
}
