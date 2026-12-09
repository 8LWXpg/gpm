//! A package as recorded in a store manifest.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum PackageError {
	#[error("package '{0}' does not exist")]
	NotFound(String),
	#[error("package '{0}' already exists")]
	Exists(String),
	#[error("invalid package id '{0}'")]
	InvalidId(String),
}

/// Values of handler options, keyed by option name.
pub type OptionMap = BTreeMap<String, toml::Value>;

/// The id is the manifest key and the file/folder name inside the store.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
	pub handler: String,
	/// Last installed version, as returned by the handler's `latest`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub version: Option<String>,
	#[serde(default)]
	pub options: OptionMap,
}
