//! Error types. Domain failures are variants of [`Kind`]; each layer adds
//! context with [`ResultExt::context`].

use std::fmt::{self, Display};
use std::io;
use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Kind {
	#[error("not found")]
	NotFound,
	#[error("already exists")]
	Exists,
	#[error("{0}")]
	Invalid(String),
	#[error("{0}")]
	Clap(clap::Error),
	#[error("toml: {0}")]
	Toml(String),
	#[error("lua {0}")]
	Lua(String),
	/// Last resort, anything not mapped above.
	#[error("{0}")]
	Io(io::Error),
}

#[derive(Debug)]
pub struct Error {
	pub kind: Kind,
	ctx: Vec<String>, // innermost first
}

impl Error {
	/// A missing thing, e.g. `Error::notfound(format!("store '{name}'"))`.
	pub fn notfound<C: Display>(context: C) -> Self {
		Self::from(Kind::NotFound).context(context)
	}

	/// A handler returned a path that cannot be installed.
	pub fn invalid_result<S: Into<String>>(path: S, reason: S) -> Self {
		Self::from(Kind::Invalid(reason.into())).context(format!("invalid path '{}'", path.into()))
	}

	pub fn context(mut self, c: impl Display) -> Self {
		self.ctx.push(c.to_string());
		self
	}
}

impl Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		for c in self.ctx.iter().rev() {
			write!(f, "{c}: ")?;
		}
		write!(f, "{}", self.kind)
	}
}

impl std::error::Error for Error {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		Some(&self.kind)
	}
}

impl<E: Into<Kind>> From<E> for Error {
	fn from(e: E) -> Self {
		Self {
			kind: e.into(),
			ctx: Vec::new(),
		}
	}
}

impl From<mlua::error::Error> for Kind {
	fn from(value: mlua::error::Error) -> Self {
		Self::Lua(value.to_string())
	}
}

impl From<toml::de::Error> for Kind {
	fn from(value: toml::de::Error) -> Self {
		Self::Toml(value.to_string())
	}
}

impl From<toml::ser::Error> for Kind {
	fn from(value: toml::ser::Error) -> Self {
		Self::Toml(value.to_string())
	}
}

pub trait ResultExt<T> {
	/// Prefix the error with `ctx`, e.g. `.context(|| format!("store {name}"))`.
	fn context<C: Display>(self, ctx: impl FnOnce() -> C) -> Result<T>;
}

impl<T, E: Into<Error>> ResultExt<T> for std::result::Result<T, E> {
	fn context<C: Display>(self, ctx: impl FnOnce() -> C) -> Result<T> {
		self.map_err(|e| e.into().context(ctx()))
	}
}

pub trait IoResultExt<T> {
	fn at(self, path: impl Into<PathBuf>) -> Result<T>;
}

impl<T> IoResultExt<T> for io::Result<T> {
	fn at(self, path: impl Into<PathBuf>) -> Result<T> {
		let path = path.into();
		self.map_err(|e| Error::from(Kind::Io(e)).context(path.display()))
	}
}
