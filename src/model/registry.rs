//! `<home>/config.toml`: store name -> directory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::context::Context;
use crate::error::Result;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Registry {
	#[serde(default)]
	stores: BTreeMap<String, StoreEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoreEntry {
	path: PathBuf,
}

impl Registry {
	/// Empty registry if the file does not exist.
	pub fn load(ctx: &Context) -> Result<Self> {
		todo!()
	}

	pub fn save(&self, ctx: &Context) -> Result<()> {
		todo!()
	}

	/// `Error::StoreExists` if the name is taken.
	pub fn insert(&mut self, name: String, path: PathBuf) -> Result<()> {
		todo!()
	}

	pub fn remove(&mut self, name: &str) -> Option<PathBuf> {
		todo!()
	}

	pub fn get(&self, name: &str) -> Option<&Path> {
		todo!()
	}

	/// Sorted by name.
	pub fn iter(&self) -> Vec<(&str, &Path)> {
		todo!()
	}
}
