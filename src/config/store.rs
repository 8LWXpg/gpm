//! A store: a directory gpm manages, holding installed packages and a manifest.

use std::collections::btree_map::Entry;
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::config::manifest::Manifest;
use crate::config::package::Package;
use crate::context::CTX;
use crate::error::{IoResultExt, Kind, Result, ResultExt};
use crate::ui::{add, equal, error, info};

macro_rules! pkg_msg {
	($msg:ident, $id:expr, $version:expr) => {{
		use crate::ui::*;
		$msg!("{} {} ({})", "pkg".bright_green(), $id, $version.dimmed());
	}};
}

#[derive(Debug)]
pub struct Store {
	pub name: String,
	pub path: PathBuf,
	manifest: Manifest,
}

impl Store {
	/// Create the directory if needed and an empty manifest.
	/// Default is `<stores_dir>/<name>`. Errors if the directory is already a store.
	pub fn create(name: String, path: Option<PathBuf>) -> Result<Self> {
		let path = match path {
			Some(p) => p,
			None => CTX.stores_dir.join(&name),
		};
		if path.exists() {
			if !path.is_dir() || Manifest::path(&path).exists() {
				return Err(Kind::Exists).context(|| format!("store {name}"));
			}
		} else {
			fs::create_dir_all(&path)
				.at(&path)
				.context(|| format!("store {name}"))?;
		}
		let path = std::path::absolute(&path).at(path)?;
		let manifest = Manifest::default();
		manifest.save(&path).context(|| format!("store {name}"))?;
		Ok(Self { name, path, manifest })
	}

	/// Open an existing store; error if its manifest is missing.
	pub fn open(name: String, path: PathBuf) -> Result<Self> {
		let manifest = Manifest::open(&path).context(|| format!("store {name}"))?;
		Ok(Self { name, path, manifest })
	}

	/// Add a package. Error if exists.
	pub fn add(&mut self, id: String, handler: String, options: Vec<String>) -> Result<()> {
		{
			Manifest::check_id(&id)?;
			if let Entry::Vacant(e) = self.manifest.packages.entry(id.to_owned()) {
				let package = Package::create(&id, &self.path, handler, options)?;
				pkg_msg!(add, &id, &package.version);
				e.insert(package);
				Result::Ok(())
			} else {
				Err(Kind::Exists.into())
			}
		}
		.context(|| format!("package {id}"))
	}

	/// Write the manifest.
	pub fn save(&self) -> Result<()> {
		self.manifest
			.save(&self.path)
			.context(|| format!("store {}", self.name))
	}

	/// Print a message for each package.
	pub fn list(&self) {
		for (id, package) in self.manifest.packages.iter() {
			pkg_msg!(info, id, &package.version);
		}
	}

	fn remove(&mut self, id: &str) -> Result<()> {
		Manifest::check_id(id)?;
		let version = &self.manifest.get(id)?.version;
		let path = self.path.join(id);
		let result = if path.is_dir() {
			fs::remove_dir_all(&path)
		} else {
			fs::remove_file(&path)
		};
		match result {
			Ok(()) => {}
			Err(e) if e.kind() == io::ErrorKind::NotFound => {}
			Err(e) => return Err(e).at(&path),
		}
		pkg_msg!(remove, id, version);
		self.manifest.packages.remove(id);
		Ok(())
	}

	/// Remove packages; errors are printed and skipped. Returns `false` if any failed.
	pub fn removes(&mut self, ids: &[String]) -> bool {
		let mut ok = true;
		for id in ids {
			if let Err(e) = self.remove(id).context(|| format!("package {id}")) {
				error!("{e}");
				ok = false;
			}
		}
		ok
	}

	/// Remove all packages, delete the manifest, and remove the directory if it is
	/// then empty. If any failed, Returns `false`, keeping the failed packages.
	pub fn remove_all(&mut self) -> Result<bool> {
		let ids: Vec<String> = self.manifest.packages.keys().cloned().collect();
		if !self.removes(&ids) {
			self.save()?;
			return Ok(false);
		}
		let manifest = Manifest::path(&self.path);
		match fs::remove_file(&manifest) {
			Ok(()) => {}
			Err(e) if e.kind() == io::ErrorKind::NotFound => {}
			Err(e) => return Err(e).at(&manifest),
		}
		match fs::remove_dir(&self.path) {
			Ok(()) => {}
			Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty) => {}
			Err(e) => return Err(e).at(&self.path),
		}
		Ok(true)
	}

	fn clone(&self, id: &str, dir: &Path, name: Option<&str>) -> Result<()> {
		Manifest::check_id(id)?;
		let package = self.manifest.get(id)?;
		let from = self.path.join(id);
		let to = dir.join(name.unwrap_or(id));
		if to.exists() {
			return Err(Kind::Exists.into());
		}
		fs::create_dir_all(dir).at(dir)?;
		if from.is_dir() {
			copy_dir_all(&from, &to).at(&to)?;
		} else {
			fs::copy(&from, &to).at(&to)?;
		}
		pkg_msg!(equal, id, &package.version);
		Ok(())
	}

	/// Clone packages to `dir`, or the cwd; errors are printed and skipped.
	pub fn clones(&self, ids: &[String], dir: Option<PathBuf>, rename: Option<&str>) {
		let dir = dir.unwrap_or_else(|| PathBuf::from("."));
		for id in ids {
			if let Err(e) = self.clone(id, &dir, rename).context(|| format!("package {id}")) {
				error!("{e}");
			}
		}
	}

	/// Check for update and prints message
	pub fn check_updates(&self) {
		for (id, package) in self.manifest.packages.iter() {
			match package.latest(id, &self.path).context(|| format!("package {id}")) {
				Ok(latest) if latest != package.version => info!(
					"{} {} -> {}",
					id.bright_cyan(),
					package.version.bright_red(),
					latest.bright_green()
				),
				Ok(_) => info!("{} {} is up to date", id.bright_cyan(), package.version.bright_purple()),
				Err(e) => error!("{e}"),
			}
		}
	}

	fn update(&mut self, id: &str, args: &[String]) -> Result<()> {
		let package = self.manifest.get_mut(id)?;
		if package.update(id, &self.path, args)? {
			pkg_msg!(add, id, &package.version);
		} else {
			pkg_msg!(equal, id, &package.version);
		}
		Ok(())
	}

	/// Update packages; errors are printed and skipped.
	pub fn updates(&mut self, ids: &[String], args: &[String]) {
		for id in ids {
			if let Err(e) = self.update(id, args).context(|| format!("package {id}")) {
				error!("{e}");
			}
		}
	}

	/// Update all packages via [`Store::updates`].
	pub fn update_all(&mut self) {
		let cloned: Vec<String> = self.manifest.packages.keys().cloned().collect();
		self.updates(&cloned, &[]);
	}
}

impl IntoIterator for Store {
	type Item = (String, Package);
	type IntoIter = std::collections::btree_map::IntoIter<String, Package>;

	fn into_iter(self) -> Self::IntoIter {
		self.manifest.packages.into_iter()
	}
}

fn copy_dir_all(src: &Path, dst: &Path) -> io::Result<()> {
	fs::create_dir_all(dst)?;
	for entry in fs::read_dir(src)? {
		let entry = entry?;
		let target = dst.join(entry.file_name());
		if entry.file_type()?.is_dir() {
			copy_dir_all(&entry.path(), &target)?;
		} else {
			fs::copy(entry.path(), target)?;
		}
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::config::package::Package;
	use crate::testutil::ctx;

	#[test]
	fn remove_all_keeps_directory_with_user_files() {
		let dir = ctx().home.join("store-userfile");
		let mut store = Store::create("userfile".into(), Some(dir.clone())).unwrap();
		fs::write(dir.join("user.txt"), "keep").unwrap();

		assert!(store.remove_all().unwrap());
		assert!(!Manifest::path(&dir).exists());
		assert_eq!(fs::read(dir.join("user.txt")).unwrap(), b"keep");
	}

	#[test]
	fn clone_uses_rename() {
		let dir = ctx().home.join("store-rename");
		let mut manifest = Manifest::default();
		manifest.packages.insert(
			"pkg".into(),
			Package {
				handler: "x".into(),
				version: "1".into(),
				options: Default::default(),
			},
		);
		fs::create_dir_all(dir.join("pkg")).unwrap();
		fs::write(dir.join("pkg/a.txt"), "x").unwrap();
		manifest.save(&dir).unwrap();

		let store = Store::open("rename".into(), dir).unwrap();
		let out = ctx().home.join("out-rename");
		store.clone("pkg", &out, Some("other")).unwrap();
		assert!(out.join("other/a.txt").exists());
		assert!(!out.join("pkg").exists());
	}

	#[test]
	fn remove_all_keeps_store_when_a_package_fails() {
		let dir = ctx().home.join("store-failed");
		let mut manifest = Manifest::default();
		manifest.packages.insert(
			"../bad".into(),
			Package {
				handler: "x".into(),
				version: "1".into(),
				options: Default::default(),
			},
		);
		fs::create_dir_all(&dir).unwrap();
		manifest.save(&dir).unwrap();

		let mut store = Store::open("failed".into(), dir.clone()).unwrap();
		assert!(!store.remove_all().unwrap());
		assert!(Manifest::path(&dir).exists());
		let saved = Manifest::open(&dir).unwrap();
		assert!(saved.packages.contains_key("../bad"));
	}
}
