//! `gpm.fs.find`, `gpm.fs.exists`, `gpm.fs.sha256`, `gpm.fs.copy`. Relative paths use
//! the process cwd; absolute paths are used as given.

use std::io::Read;
use std::path::Path;
use std::{fs as std_fs, io};

use glob::glob;
use mlua::{Lua, Table};
use sha2::{Digest, Sha256};

use super::api_error;
use crate::ui::warning;

pub fn register(lua: &Lua, gpm: &Table) -> mlua::Result<()> {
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
	gpm.set("fs", fs)
}

fn find(pattern: &str) -> mlua::Result<String> {
	let mut paths = glob(pattern)
		.map_err(|e| api_error("fs.find", pattern, e))?
		.filter_map(std::result::Result::ok)
		.collect::<Vec<_>>();
	let found = paths.first().ok_or_else(|| api_error("fs.find", pattern, "no match"))?;

	Ok(found.to_string_lossy().into_owned())
}

fn sha256(path: &str) -> mlua::Result<String> {
	let digest = hash(Path::new(path)).map_err(|e| api_error("fs.sha256", path, e))?;
	Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn hash(path: &Path) -> io::Result<[u8; 32]> {
	let meta = std_fs::symlink_metadata(path)?;
	if meta.is_dir() {
		hash_dir(path)
	} else if meta.is_file() {
		hash_file(path)
	} else if meta.is_symlink() {
		hash_link(path)
	} else {
		Err(io::Error::other("unsupported file type"))
	}
}

fn hash_file(path: &Path) -> io::Result<[u8; 32]> {
	let mut file = std_fs::File::open(path)?;
	let mut h = Sha256::new();
	let mut buf = [0u8; 64 * 1024];
	loop {
		let n = file.read(&mut buf)?;
		if n == 0 {
			break;
		}
		h.update(&buf[..n]);
	}
	Ok(h.finalize().into())
}

fn hash_link(path: &Path) -> io::Result<[u8; 32]> {
	let target = std_fs::read_link(path)?;
	Ok(Sha256::digest(target.as_os_str().as_encoded_bytes()).into())
}

fn hash_dir(root: &Path) -> io::Result<[u8; 32]> {
	let mut h = Sha256::new();
	hash_dir_into(root, &mut Vec::new(), &mut h)?;
	Ok(h.finalize().into())
}

fn hash_dir_into(dir: &Path, prefix: &mut Vec<u8>, h: &mut Sha256) -> io::Result<()> {
	let mut entries = std_fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
	entries.sort_by_key(|entry| entry.file_name());

	for entry in entries {
		let len = prefix.len();
		if !prefix.is_empty() {
			prefix.push(b'/');
		}
		prefix.extend_from_slice(entry.file_name().as_encoded_bytes());

		let path = entry.path();
		let ty = entry.file_type()?;

		let kind = if ty.is_dir() {
			0
		} else if ty.is_file() {
			1
		} else if ty.is_symlink() {
			2
		} else {
			return Err(io::Error::other(format!("unsupported entry: {}", path.display())));
		};

		h.update([kind]);
		h.update((prefix.len() as u64).to_le_bytes());
		h.update(&*prefix);

		match kind {
			0 => hash_dir_into(&path, prefix, h)?,
			1 => h.update(hash_file(&path)?),
			2 => h.update(hash_link(&path)?),
			_ => unreachable!(),
		}

		prefix.truncate(len);
	}
	Ok(())
}

fn copy(src: &str, dst: Option<&str>) -> mlua::Result<String> {
	let src = Path::new(src);
	let dst = dst
		.map(str::to_owned)
		.or_else(|| src.file_name().map(|n| n.to_string_lossy().into_owned()))
		.ok_or_else(|| api_error("fs.copy", src.display(), "no file name"))?;
	copy_path(src, Path::new(&dst)).map_err(|e| api_error("fs.copy", &dst, e))?;
	Ok(dst)
}

fn copy_path(src: &Path, dst: &Path) -> io::Result<()> {
	let meta = std_fs::symlink_metadata(src)?;
	if meta.is_symlink() {
		if let Some(parent) = dst.parent() {
			std_fs::create_dir_all(parent)?;
		}
		copy_link(src, dst)
	} else if meta.is_dir() {
		std_fs::create_dir_all(dst)?;
		for entry in std_fs::read_dir(src)? {
			let entry = entry?;
			copy_path(&entry.path(), &dst.join(entry.file_name()))?;
		}
		Ok(())
	} else if meta.is_file() {
		if let Some(parent) = dst.parent() {
			std_fs::create_dir_all(parent)?;
		}
		std_fs::copy(src, dst).map(|_| ())
	} else {
		Err(io::Error::other(format!("unsupported entry: {}", src.display())))
	}
}

#[cfg(unix)]
fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
	std::os::unix::fs::symlink(std_fs::read_link(src)?, dst)
}

#[cfg(windows)]
fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
	let target = std_fs::read_link(src)?;
	if std_fs::metadata(src).map(|m| m.is_dir()).unwrap_or(false) {
		std::os::windows::fs::symlink_dir(target, dst)
	} else {
		std::os::windows::fs::symlink_file(target, dst)
	}
}

#[cfg(not(any(unix, windows)))]
fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
	let _ = (src, dst);
	Err(io::Error::other("symlinks are not supported"))
}

#[cfg(test)]
mod tests {
	use std::fs;
	use std::path::Path;

	use mlua::Lua;

	use crate::testutil::in_dir;

	#[test]
	fn fs_functions() {
		let lua = Lua::new();
		super::super::register(&lua).unwrap();
		in_dir(|| {
			fs::write("a.txt", "a").unwrap();
			fs::write("abc.txt", "abc").unwrap();
			fs::create_dir("dir").unwrap();
			fs::write("dir/x.txt", "x").unwrap();
			fs::create_dir("order1").unwrap();
			fs::write("order1/a.txt", "a").unwrap();
			fs::write("order1/b.txt", "b").unwrap();
			fs::create_dir("order2").unwrap();
			fs::write("order2/b.txt", "b").unwrap();
			fs::write("order2/a.txt", "a").unwrap();
			lua.load(include_str!("test/fs.lua"))
				.set_name("test/fs.lua")
				.exec()
				.unwrap();
		});
	}

	#[cfg(unix)]
	#[test]
	fn symlink_hash_tracks_target_not_contents() {
		use std::os::unix::fs::symlink;

		in_dir(|| {
			fs::write("target.txt", "one").unwrap();
			symlink("target.txt", "link").unwrap();
			let before = super::sha256("link").unwrap();

			fs::write("target.txt", "two").unwrap();
			assert_eq!(super::sha256("link").unwrap(), before);

			fs::remove_file("link").unwrap();
			symlink("other.txt", "link").unwrap();
			assert_ne!(super::sha256("link").unwrap(), before);
		});
	}

	#[cfg(unix)]
	#[test]
	fn copy_preserves_symlinks_and_hash() {
		use std::os::unix::fs::symlink;

		in_dir(|| {
			fs::create_dir("src").unwrap();
			fs::write("src/file.txt", "x").unwrap();
			symlink("file.txt", "src/link").unwrap();

			super::copy("src", Some("dst")).unwrap();
			assert!(fs::symlink_metadata("dst/link").unwrap().file_type().is_symlink());
			assert_eq!(fs::read_link("dst/link").unwrap(), Path::new("file.txt"));
			assert_eq!(super::sha256("src").unwrap(), super::sha256("dst").unwrap());
		});
	}
}
