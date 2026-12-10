//! Error types. Domain errors are typed so tests can match on them;
//! leaves carry no model context, each layer adds it with [`ResultExt::context`].

use std::fmt::Display;
use std::io;
use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
	// leaves: no model context, caller adds it
	#[error("{} does not exist", .0.display())]
	NotFound(PathBuf),
	#[error("already exists")]
	Exists,
	#[error("invalid id")]
	InvalidId,
	#[error("parent directory of '{}' does not exist", .0.display())]
	ParentNotFound(PathBuf),
	#[error("{}: {source}", path.display())]
	Io { path: PathBuf, source: io::Error },
	#[error("toml: {0}")]
	TomlDe(#[from] toml::de::Error),
	#[error("toml: {0}")]
	TomlSer(#[from] toml::ser::Error),
	#[error("api {found} unsupported, host supports {supported}")]
	UnsupportedApi { found: u32, supported: u32 },
	#[error("required tool '{0}' not found")]
	MissingTool(String),
	#[error("invalid path '{path}': {reason}")]
	InvalidResult { path: String, reason: String },
	#[error("{0}")]
	Lua(String),

	// layer
	#[error("{context}: {source}")]
	Context { context: String, source: Box<Error> },
}

impl Error {
	/// Innermost error, for matching in tests: `matches!(e.root(), Error::NotFound(_))`.
	pub fn root(&self) -> &Error {
		match self {
			Self::Context { source, .. } => source.root(),
			e => e,
		}
	}
}

pub trait ResultExt<T> {
	/// Prefix the error with `ctx`, e.g. `.context(|| format!("store {name}"))`.
	fn context<C: Display>(self, ctx: impl FnOnce() -> C) -> Result<T>;
}

impl<T, E: Into<Error>> ResultExt<T> for std::result::Result<T, E> {
	fn context<C: Display>(self, ctx: impl FnOnce() -> C) -> Result<T> {
		self.map_err(|e| Error::Context {
			context: ctx().to_string(),
			source: Box::new(e.into()),
		})
	}
}

pub trait IoResultExt<T> {
	fn at(self, path: impl Into<PathBuf>) -> Result<T>;
}

impl<T> IoResultExt<T> for io::Result<T> {
	fn at(self, path: impl Into<PathBuf>) -> Result<T> {
		self.map_err(|source| Error::Io {
			path: path.into(),
			source,
		})
	}
}

impl From<mlua::error::Error> for Error {
	fn from(value: mlua::error::Error) -> Self {
		Self::Lua(value.to_string())
	}
}
