//! `fs.find`, `fs.exists`, `fs.sha256`, `fs.copy`. Relative paths use the process cwd;
//! absolute paths are used as given.

use std::fs as std_fs;
use std::io;
use std::path::Path;

use glob::glob;
use sha2::{Digest, Sha256};

use super::runtime_error;

pub fn register(lua: &mlua::Lua) -> mlua::Result<()> {
	let fs = lua.create_table()?;
	fs.set("find", lua.create_function(|_, pattern: String| find(&pattern))?)?;
	fs.set(
		"exists",
		lua.create_function(|_, path: String| Ok(Path::new(&path).exists()))?,
	)?;
	fs.set("sha256", lua.create_function(|_, path: String| sha256(&path))?)?;
	fs.set(
		"copy",
		lua.create_function(|_, (src, dst): (String, Option<String>)| copy(&src, dst.as_deref()))?,
	)?;
	lua.globals().set("fs", fs)
}

fn find(pattern: &str) -> mlua::Result<String> {
	let mut paths = glob(pattern)
		.map_err(|e| runtime_error(format!("fs.find: {pattern}: {e}")))?
		.filter_map(std::result::Result::ok)
		.collect::<Vec<_>>();
	paths.sort();
	let found = paths
		.first()
		.ok_or_else(|| runtime_error(format!("fs.find: no match for '{pattern}'")))?;
	Ok(found.to_string_lossy().into_owned())
}

fn sha256(path: &str) -> mlua::Result<String> {
	let bytes = std_fs::read(path).map_err(|e| io_error("fs.sha256", Path::new(path), e))?;
	let digest = Sha256::digest(bytes);
	Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn copy(src: &str, dst: Option<&str>) -> mlua::Result<String> {
	let src = Path::new(src);
	let dst = dst
		.map(str::to_owned)
		.or_else(|| src.file_name().map(|n| n.to_string_lossy().into_owned()))
		.ok_or_else(|| runtime_error(format!("fs.copy: '{}' has no file name", src.display())))?;
	copy_path(src, Path::new(&dst)).map_err(|e| io_error("fs.copy", Path::new(&dst), e))?;
	Ok(dst)
}

fn copy_path(src: &Path, dst: &Path) -> io::Result<()> {
	if src.is_dir() {
		std_fs::create_dir_all(dst)?;
		for entry in std_fs::read_dir(src)? {
			let entry = entry?;
			copy_path(&entry.path(), &dst.join(entry.file_name()))?;
		}
		Ok(())
	} else {
		if let Some(parent) = dst.parent() {
			std_fs::create_dir_all(parent)?;
		}
		std_fs::copy(src, dst).map(|_| ())
	}
}

fn io_error(api: &str, path: &Path, error: io::Error) -> mlua::Error {
	runtime_error(format!("{api}: {}: {error}", path.display()))
}
