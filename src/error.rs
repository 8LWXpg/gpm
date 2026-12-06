//! Error types. Domain errors are typed so tests can match on them;
//! everything else travels as `anyhow::Error`.

use std::path::PathBuf;

pub use anyhow::Result;

#[derive(Debug, thiserror::Error)]
pub enum Error {
	#[error("vault '{0}' does not exist")]
	VaultNotFound(String),
	#[error("vault '{0}' already exists")]
	VaultExists(String),
	#[error("directory '{}' already exists", .0.display())]
	DirExists(PathBuf),
	#[error("package '{0}' does not exist")]
	PackageNotFound(String),
	#[error("package '{0}' already exists")]
	PackageExists(String),
	#[error("invalid package id '{0}'")]
	InvalidId(String),
	#[error("type '{0}' does not exist")]
	TypeNotFound(String),
	#[error("type '{0}' already exists")]
	TypeExists(String),
	#[error("type '{name}' targets api {found}, host supports {supported}")]
	UnsupportedApi { name: String, found: u32, supported: u32 },
	#[error("required tool '{0}' not found")]
	MissingTool(String),
	#[error("script returned invalid path '{path}': {reason}")]
	InvalidResult { path: String, reason: String },
}
