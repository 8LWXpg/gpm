//! On-disk TOML models. Only `store` and the `store list` command touch these directly.

pub(crate) mod manifest;
pub mod package;
pub mod registry;
mod store;

use std::path::Path;
use std::{fs, io};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{Error, IoResultExt, Result, ResultExt};

/// Read and parse a TOML file; a missing file is `notfound(path)`.
pub(crate) fn read_toml<T: DeserializeOwned>(path: &Path) -> Result<T> {
	let text = match fs::read_to_string(path) {
		Ok(text) => text,
		Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(Error::notfound(path.display())),
		Err(e) => return Err(e).at(path),
	};
	toml::from_str(&text).context(|| path.display())
}

/// Serialize and write a TOML file; a missing parent directory is `notfound`.
pub(crate) fn write_toml<T: Serialize>(path: &Path, value: &T) -> Result<()> {
	let text = toml::to_string(value).context(|| path.display())?;
	match fs::write(path, text) {
		Ok(()) => Ok(()),
		Err(e) if e.kind() == io::ErrorKind::NotFound => {
			Err(Error::notfound(format!("parent directory of '{}'", path.display())))
		}
		Err(e) => Err(e).at(path),
	}
}
