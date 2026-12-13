use std::path::{Path, PathBuf};
use std::{env, fs};

use rand::RngExt;
use rand::distr::Alphanumeric;

use crate::error::{Error, IoResultExt, Result};

/// A scratch directory with a random name under `root`.
///
/// Creating it makes it the process working directory; dropping it restores the previous
/// directory before removing the scratch dir.
#[derive(Debug)]
pub struct ScopeDir {
	pub path: PathBuf,
	previous: PathBuf,
}

impl ScopeDir {
	/// Create `<root>/.tmp.<random>`; `root` must already exist.
	pub fn create(root: &Path) -> Result<Self> {
		if !root.exists() {
			return Err(Error::NotExists(root.to_owned()));
		}
		let previous = env::current_dir().at(".")?;
		let path = root.join(format!(
			".tmp.{}",
			rand::rng()
				.sample_iter(Alphanumeric)
				.take(16)
				.map(char::from)
				.collect::<String>(),
		));
		fs::create_dir(&path).at(&path)?;
		if let Err(e) = env::set_current_dir(&path) {
			let _ = fs::remove_dir_all(&path);
			return Err(e).at(&path);
		}
		Ok(Self { path, previous })
	}
}

impl Drop for ScopeDir {
	fn drop(&mut self) {
		let _ = env::set_current_dir(&self.previous);
		let _ = fs::remove_dir_all(&self.path);
	}
}
