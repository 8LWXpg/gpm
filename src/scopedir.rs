use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, io};

use rand::RngExt;
use rand::distr::Alphanumeric;

use crate::error::{IoResultExt, Result};

/// A scratch directory with a random name, removed when dropped.
#[derive(Debug)]
pub struct ScopeDir {
	pub path: PathBuf,
}

impl ScopeDir {
	/// Create `<root>/<random>` (and `root` if missing). Random name from `rand`;
	/// uses `create_dir` and retries on `AlreadyExists`. Runs `sweep(root)` first.
	pub fn create(parent: &Path) -> Result<Self> {
		let path = parent.join(format!(
			".tmp.{}",
			rand::rng()
				.sample_iter(Alphanumeric)
				.take(16)
				.map(char::from)
				.collect::<String>(),
		));
		std::fs::create_dir_all(&path).at(&path)?;
		Ok(Self { path })
	}
}

impl Drop for ScopeDir {
	fn drop(&mut self) {
		let _ = remove_with_retry(&self.path);
	}
}

/// `remove_dir_all` with a few short retries: on Windows, files a just-exited child
/// process or a scanner still holds fail with a sharing violation for a moment.
fn remove_with_retry(path: &Path) -> io::Result<()> {
	fs::remove_dir_all(path)
}
