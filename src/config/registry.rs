//! `<home>/config.toml`: store name -> directory.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::store::Store;
use crate::config::{read_toml, write_toml};
use crate::context::CTX;
use crate::error::{Error, Kind, Result, ResultExt};
use crate::ui::error;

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
		match read_toml(&CTX.registry) {
			Err(e) if matches!(e.kind, Kind::NotFound) => Ok(Self::default()),
			r => r,
		}
	}

	pub fn save(&self) -> Result<()> {
		write_toml(&CTX.registry, self)
	}

	/// Create new store and add into registry. Error if exists.
	pub fn add(&mut self, name: String, path: Option<PathBuf>) -> Result<()> {
		if let Entry::Vacant(e) = self.stores.entry(name.clone()) {
			let store = Store::create(name, path)?;
			store_msg!(add, store.name, &store.path);
			e.insert(store.path);
			Ok(())
		} else {
			Err(Kind::Exists).context(|| format!("store {name}"))
		}
	}

	/// Remove stores: delete their packages, then the directory if it is empty.
	/// A store with a package that failed to remove stays in the registry.
	pub fn remove(&mut self, names: &[String]) {
		for name in names {
			let Some(path) = self.stores.get(name) else {
				error!("store '{name}': not found");
				continue;
			};
			let result = Store::open(name.clone(), path.clone()).and_then(|mut store| store.remove_all());
			match result {
				Ok(true) => {
					store_msg!(remove, name, path);
					self.stores.remove(name);
				}
				Ok(false) => error!("store {name}: failed to remove all packages"),
				Err(e) => error!("{e}"),
			}
		}
	}

	pub fn list(&self) {
		for (n, p) in self.iter() {
			store_msg!(info, n, p);
		}
	}

	/// Open store in registry.
	pub fn open(&self, name: &str) -> Result<Store> {
		let path = self
			.stores
			.get(name)
			.ok_or_else(|| Error::notfound(format!("store '{name}'")))?
			.as_path();
		Store::open(name.to_owned(), path.to_owned()).context(|| format!("store {name}"))
	}

	/// Sorted by name.
	fn iter(&self) -> impl Iterator<Item = (&String, &PathBuf)> {
		self.stores.iter()
	}
}

impl IntoIterator for Registry {
	type Item = (String, PathBuf);
	type IntoIter = std::collections::btree_map::IntoIter<String, PathBuf>;

	fn into_iter(self) -> Self::IntoIter {
		self.stores.into_iter()
	}
}
