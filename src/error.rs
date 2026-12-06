//! Error types. Domain errors are typed so tests can match on them;
//! everything else travels as `anyhow::Error`.

use std::path::PathBuf;

pub use anyhow::Result;

#[derive(Debug, thiserror::Error)]
pub enum Error {
	#[error("store '{0}' does not exist")]
	StoreNotFound(String),
	#[error("store '{0}' already exists")]
	StoreExists(String),
	#[error("directory '{}' already exists", .0.display())]
	DirExists(PathBuf),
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
