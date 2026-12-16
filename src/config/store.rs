//! A store: a directory gpm manages, holding installed packages and a manifest.

use std::collections::btree_map::Entry;
use std::path::PathBuf;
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

	/// Re-run one package; returns true if it was updated.
	pub fn update(&mut self, id: &str, args: &[String]) -> Result<bool> {
		let path = self.path.clone();
		let package = self
			.manifest
			.packages
			.get_mut(id)
			.ok_or_else(|| Error::notfound(format!("package '{id}'")))?;
		if package.update(id, &path, args).context(|| format!("package {id}"))? {
			pkg_msg!(add, id, &package.version);
			Ok(true)
		} else {
			pkg_msg!(equal, id, &package.version);
			Ok(false)
		}
	}

	/// Update all package, skip and print error for failed update
	pub fn update_all(&mut self) {
		for (id, package) in self.manifest.packages.iter_mut() {
			match package.update(id, &self.path, &[]).context(|| format!("package {id}")) {
				Ok(true) => pkg_msg!(add, id, &package.version),
				Ok(false) => pkg_msg!(equal, id, &package.version),
				Err(e) => error!("{e}"),
			}
		}
	}
}

/// Package runs change the cwd, so store paths must be absolute.
fn absolute(path: PathBuf) -> Result<PathBuf> {
	std::path::absolute(&path).at(path)
}
