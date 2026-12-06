//! `<store>/version.toml`: the packages in one store.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::model::package::Package;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Manifest {
	/// Key: package id.
	#[serde(default)]
	pub packages: BTreeMap<String, Package>,
}

impl Manifest {
	pub fn load(path: &Path) -> Result<Self> {
		todo!()
	}

	pub fn save(&self, path: &Path) -> Result<()> {
		todo!()
	}
}
