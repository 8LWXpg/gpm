//! Error types. Domain errors are typed so tests can match on them;
//! each model owns its error and this type adds the model context.

use std::io;
use std::path::PathBuf;

use crate::config::manifest::ManifestError;
use crate::config::package::PackageError;
use crate::config::registry::RegistryError;
use crate::config::store::StoreError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
	#[error("{}: {source}", path.display())]
	Io {
		path: PathBuf,
		#[source]
		source: io::Error,
	},
	#[error("manifest: {0}")]
	Manifest(#[from] ManifestError),
	#[error("registry: {0}")]
	Registry(#[from] RegistryError),
	#[error("store: {0}")]
	Store(#[from] StoreError),
	#[error("package: {0}")]
	Package(#[from] PackageError),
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
		self.map_err(|source| {
			source.kind();
			Error::Io {
				path: path.into(),
				source,
			}
		})
	}
}
