//! A store: a directory gpm manages, holding installed packages and a manifest.

use std::collections::btree_map::Entry;
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::config::manifest::Manifest;
use crate::config::package::Package;
use crate::context::CTX;
use crate::error::{Error, IoResultExt, Kind, Result, ResultExt};
use crate::ui::{add, equal, error, info, success};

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
	/// Create the directory and an empty manifest.
	/// Default is `<stores_dir>/<name>`.
	pub(super) fn create(name: String, path: Option<PathBuf>) -> Result<Self> {
		let path = match path {
			Some(p) => p,
			None => CTX.stores_dir.join(&name),
		};
		match fs::create_dir(&path) {
			Ok(()) => {}
			Err(e) if e.kind() == io::ErrorKind::NotFound => {
				return Err(Error::notfound(format!("parent directory of '{}'", path.display())))
					.context(|| format!("store {name}"));
			}
			Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
				return Err(Kind::Exists).context(|| format!("store {name}"));
			}
			Err(e) => return Err(e).at(&path).context(|| format!("store {name}")),
		}
		let path = absolute(path)?;
		let manifest = Manifest::load(&path).context(|| format!("store {name}"))?;
		manifest.save(&path).context(|| format!("store {name}"))?;
		Ok(Self { name, path, manifest })
	}

	/// Open an existing store; error if its manifest is missing.
	pub(super) fn open(name: String, path: PathBuf) -> Result<Self> {
		let path = absolute(path)?;
		let manifest = Manifest::open(&path).context(|| format!("store {name}"))?;
		Ok(Self { name, path, manifest })
	}

	/// Add a package. Error if exists.
	pub fn add(&mut self, id: String, handler: String, options: Vec<String>) -> Result<()> {
		Manifest::check_id(&id).context(|| format!("package {id}"))?;
		if let Entry::Vacant(e) = self.manifest.packages.entry(id.clone()) {
			let package = Package::create(&id, &self.path, handler, options).context(|| format!("package {id}"))?;
			pkg_msg!(add, id, &package.version);
			e.insert(package);
			Ok(())
		} else {
			Err(Kind::Exists).context(|| format!("package {id}"))
		}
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

	/// Remove packages; errors are printed and skipped.
	pub fn removes(&mut self, ids: &[String]) {
		for id in ids {
			if let Err(e) = self.remove(id) {
				error!("{e}");
			}
		}
	}

	fn remove(&mut self, id: &str) -> Result<()> {
		Manifest::check_id(id).context(|| format!("package {id}"))?;
		let version = match self.manifest.packages.get(id) {
			Some(package) => &package.version,
			None => return Err(Error::notfound(format!("package '{id}'"))),
		};
		let path = self.path.join(id);
		let result = if path.is_dir() {
			fs::remove_dir_all(&path)
		} else {
			fs::remove_file(&path)
		};
		match result {
			Ok(()) => {}
			Err(e) if e.kind() == io::ErrorKind::NotFound => {}
			Err(e) => return Err(e).at(&path).context(|| format!("package {id}")),
		}
		pkg_msg!(remove, id, version);
		self.manifest.packages.remove(id);
		Ok(())
	}

	/// Clone packages to `dir`, or the cwd; errors are printed and skipped.
	pub fn clones(&self, ids: &[String], dir: Option<PathBuf>) {
		let dir = dir.unwrap_or_else(|| PathBuf::from("."));
		for id in ids {
			if let Err(e) = self.clone(id, &dir) {
				error!("{e}");
			}
		}
	}

	fn clone(&self, id: &str, dir: &Path) -> Result<()> {
		Manifest::check_id(id).context(|| format!("package {id}"))?;
		let Some(package) = self.manifest.packages.get(id) else {
			return Err(Error::notfound(format!("package '{id}'")));
		};
		let from = self.path.join(id);
		let to = dir.join(id);
		if to.exists() {
			return Err(Kind::Exists).context(|| format!("package {id}"));
		}
		fs::create_dir_all(dir).at(dir).context(|| format!("package {id}"))?;
		if from.is_dir() {
			copy_dir_all(&from, &to).at(&to).context(|| format!("package {id}"))?;
		} else {
			fs::copy(&from, &to).at(&to).context(|| format!("package {id}"))?;
		}
		pkg_msg!(equal, id, &package.version);
		Ok(())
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

	fn update(&mut self, id: &str, args: &[String]) {
		let Some(package) = self.manifest.packages.get_mut(id) else {
			error!("{}", Error::notfound(format!("package '{id}'")));
			return;
		};
		match package.update(id, &self.path, args).context(|| format!("package {id}")) {
			Ok(true) => pkg_msg!(add, id, &package.version),
			Ok(false) => pkg_msg!(equal, id, &package.version),
			Err(e) => error!("{e}"),
		}
	}

	/// Update packages; errors are printed and skipped.
	pub fn updates(&mut self, ids: &[String], args: &[String]) {
		for id in ids {
			self.update(id, args);
		}
	}

	/// Update all packages via [`Store::updates`].
	pub fn update_all(&mut self) {
		let cloned: Vec<String> = self.manifest.packages.keys().cloned().collect();
		for id in cloned {
			self.update(&id, &[]);
		}
	}
}

/// Package runs change the cwd, so store paths must be absolute.
fn absolute(path: PathBuf) -> Result<PathBuf> {
	std::path::absolute(&path).at(path)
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
