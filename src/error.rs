//! Error types. Domain errors are typed so tests can match on them;
//! I/O and TOML errors wrap their source.

use std::io;
use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
	#[error("{}: {source}", path.display())]
	Io {
		path: PathBuf,
		#[source]
		source: io::Error,
	},
	#[error(transparent)]
	TomlDe(#[from] toml::de::Error),
	#[error(transparent)]
	TomlSer(#[from] toml::ser::Error),
	#[error("store '{0}' does not exist")]
	StoreNotFound(String),
	#[error("store '{0}' already exists")]
	StoreExists(String),
	#[error("package '{0}' does not exist")]
	PackageNotFound(String),
	#[error("package '{0}' already exists")]
	PackageExists(String),
	#[error("invalid package id '{0}'")]
	InvalidId(String),
	#[error("handler '{0}' does not exist")]
	HandlerNotFound(String),
	#[error("handler '{0}' already exists")]
	HandlerExists(String),
	#[error("handler '{name}' targets api {found}, host supports {supported}")]
	UnsupportedApi { name: String, found: u32, supported: u32 },
	#[error("required tool '{0}' not found")]
	MissingTool(String),
	#[error("script returned invalid path '{path}': {reason}")]
	InvalidResult { path: String, reason: String },
}

pub trait IoResultExt<T> {
	fn at(self, path: impl Into<PathBuf>) -> Result<T>;
}

impl<T> IoResultExt<T> for io::Result<T> {
	/// IO error with path noted.
	fn at(self, path: impl Into<PathBuf>) -> Result<T> {
		self.map_err(|source| Error::Io {
			path: path.into(),
			source,
		})
	}
}
