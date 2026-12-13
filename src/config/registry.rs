//! `<home>/config.toml`: store name -> directory.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::PathBuf;
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::config::store::Store;
use crate::context::CTX;
use crate::error::{Error, Result, ResultExt};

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
		match fs::read_to_string(&CTX.registry) {
			Ok(text) => toml::from_str(&text).context(|| CTX.registry.display()),
			Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
			Err(e) => Err(Error::Io {
				path: CTX.registry.clone(),
				source: e,
			}),
		}
	}

	pub fn save(&self) -> Result<()> {
		let text = toml::to_string(self).context(|| CTX.registry.display())?;
		fs::write(&CTX.registry, text).map_err(|e| match e.kind() {
			io::ErrorKind::NotFound => Error::ParentNotFound(CTX.registry.clone()),
			_ => Error::Io {
				path: CTX.registry.clone(),
				source: e,
			},
		})
	}

	/// Create new store and add into registry. Error if exists.
	pub fn add(&mut self, name: String, path: Option<PathBuf>) -> Result<()> {
		if let Entry::Vacant(e) = self.stores.entry(name.clone()) {
			let store = Store::create(name, path)?;
			store_msg!(add, store.name, &store.path);
			e.insert(store.path);
			Ok(())
		} else {
			Err(Error::Exists).context(|| format!("store {name}"))
		}
	}

	/// Remove stores in list, ignore if error.
	pub fn remove(&mut self, names: &[String]) -> BTreeMap<String, PathBuf> {
		names
			.iter()
			.filter_map(|n| self.stores.remove_entry(n))
			.filter_map(|(n, p)| {
				if let Err(e) = fs::remove_dir_all(&p) {
					error!(
						"failed to remove {} {} ({}): {e}",
						"store".cyan(),
						n,
						p.display().dimmed()
					);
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

	/// Open store in registry.
	pub fn open(&self, name: &str) -> Result<Store> {
		let path = self
			.stores
			.get(name)
			.ok_or_else(|| Error::NotFound(name.to_owned()))
			.context(|| format!("store {name}"))?
			.as_path();
		Store::open(name.to_owned(), path.to_owned()).context(|| format!("store {name}"))
	}

	/// Every registered store, sorted by name.
	pub fn open_all(&self) -> Result<Vec<Store>> {
		self.iter()
			.map(|(n, p)| Store::open(n.clone(), p.clone()).context(|| format!("store {n}")))
			.collect()
	}

	/// Sorted by name.
	fn iter(&self) -> impl Iterator<Item = (&String, &PathBuf)> {
		self.stores.iter()
	}
}
