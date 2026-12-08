//! `<home>/config.toml`: store name -> directory.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::context::{CTX, Context};
use crate::error::{IoResultExt, Result};
use crate::model::store::Store;

/// `<home>/config.toml`: store name -> directory
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Registry {
	#[serde(default)]
	stores: BTreeMap<String, PathBuf>,
}

impl Registry {
	/// Empty registry if the file does not exist.
	pub fn load() -> Result<Self> {
		if CTX.registry.exists() {
			toml::from_str(&fs::read_to_string(&CTX.registry).at(&CTX.registry)?).map_err(Into::into)
		} else {
			Ok(Self {
				stores: BTreeMap::new(),
			})
		}
	}

	pub fn save(&self) -> Result<()> {
		fs::write(&CTX.registry, toml::to_string(self)?).at(&CTX.registry)
	}

	/// `Error::StoreExists` if the name is taken.
	pub fn insert(&mut self, name: String, path: Option<PathBuf>) -> Result<Store> {
		let store = Store::create(&name, path)?;
		self.stores.insert(name, store.path.clone());
		Ok(store)
	}

	/// `Error::StoreNotFound` if not registered.
	pub fn open(&self, name: &str) -> Result<Store> {
		todo!()
	}

	/// Every registered store, sorted by name.
	pub fn open_all(&self) -> Result<Vec<Store>> {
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
