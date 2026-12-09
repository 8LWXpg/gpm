//! `<home>/config.toml`: store name -> directory.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::store::{Store, StoreError};
use crate::context::CTX;

pub type Result<T> = std::result::Result<T, RegistryError>;

#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
	#[error("failed to read: {0}")]
	Read(String),
	#[error("failed to write: {0}")]
	Write(String),
	#[error("toml deserialize: {0}")]
	TomlDeserialize(String),
	#[error("toml serialize: {0}")]
	TomlSerialize(String),
	#[error("store '{0}' does not exist")]
	StoreNotFound(String),
	#[error("store '{0}' already exists")]
	StoreExists(String),
	#[error("store: {0}")]
	Store(#[from] StoreError),
}

macro_rules! store_msg {
	($msg:ident, $name:expr, $path:expr) => {
		use crate::ui::*;
		$msg!("{} {} ({})", "store".cyan(), $name, $path.display().dimmed())
	};
}

/// `<home>/config.toml`: store name -> directory
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Registry {
	#[serde(default)]
	stores: BTreeMap<String, PathBuf>,
}

impl Registry {
	/// Empty registry if the file does not exist.
	pub fn load() -> Result<Self> {
		Ok(if CTX.registry.exists() {
			let text = fs::read_to_string(&CTX.registry)
				.map_err(|e| RegistryError::Read(format!("{}: {e}", CTX.registry.display())))?;
			toml::from_str(&text).map_err(|e| RegistryError::TomlDeserialize(e.to_string()))?
		} else {
			Self {
				stores: BTreeMap::new(),
			}
		})
	}

	pub fn save(&self) -> Result<()> {
		let text = toml::to_string(self).map_err(|e| RegistryError::TomlSerialize(e.to_string()))?;
		fs::write(&CTX.registry, text).map_err(|e| RegistryError::Write(format!("{}: {e}", CTX.registry.display())))
	}

	/// Create new store and add into registry. Error if exists.
	pub fn add(&mut self, name: String, path: Option<PathBuf>) -> Result<Store> {
		if let Entry::Vacant(e) = self.stores.entry(name.clone()) {
			let store = Store::create(name, path)?;
			e.insert(store.path.clone());
			store_msg!(add, store.name, store.path);
			Ok(store)
		} else {
			Err(RegistryError::StoreExists(name))
		}
	}

	/// Remove stores in list, ignore if error.
	pub fn remove(&mut self, names: &[String]) -> BTreeMap<String, PathBuf> {
		self.stores
			.extract_if(.., |k, _| names.contains(k))
			.filter_map(|(n, p)| {
				if let Err(e) = fs::remove_dir_all(&p) {
					error!("failed to remove {} {} ({})", "store".cyan(), n, p.display().dimmed());
					return None;
				}
				store_msg!(remove, n, p);
				Some((n, p))
			})
			.collect()
	}

	pub fn list(&self) {
		for (n, p) in self.iter() {
			store_msg!(info, n, p);
		}
	}

	/// `Error::StoreNotFound` if not registered.
	pub fn open(&self, name: &str) -> Result<Store> {
		todo!()
	}

	/// Every registered store, sorted by name.
	pub fn open_all(&self) -> Result<Vec<Store>> {
		todo!()
	}

	pub fn get(&self, name: &str) -> Option<&Path> {
		todo!()
	}

	/// Sorted by name.
	fn iter(&self) -> impl Iterator<Item = (&String, &PathBuf)> {
		self.stores.iter()
	}
}
