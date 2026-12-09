use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use crate::cli::args::{HandlerAddArgs, HandlerCommand, HandlerRemoveArgs};
use crate::context::CTX;
use crate::error::{Error, IoResultExt, Result, ResultExt};
use crate::ui::{add, error, info, remove};

const HANDLER: &[u8] = include_bytes!("../../templates/handler.lua");

pub fn handler(cmd: HandlerCommand) -> Result<()> {
	match cmd {
		HandlerCommand::Add(args) => handler_add(args),
		HandlerCommand::Remove(args) => handler_remove(args),
		HandlerCommand::List => handler_list(),
	}
}

#[inline]
fn path(name: &str) -> PathBuf {
	CTX.handlers_dir.join(format!("{name}.lua"))
}

pub fn list_lua() -> Vec<(String, PathBuf)> {
	if let Ok(dir) = fs::read_dir(&CTX.handlers_dir) {
		dir.filter_map(|e| {
			let path = e.ok()?.path();
			if path.extension()? != "lua" {
				return None;
			}
			let name = path.file_stem()?.to_str()?.to_owned();
			Some((name, path))
		})
		.collect()
	} else {
		Vec::new()
	}
}

fn handler_add(args: HandlerAddArgs) -> Result<()> {
	let path = path(&args.name);
	match File::create_new(&path) {
		Ok(mut f) => {
			f.write_all(HANDLER).at(&path)?;
			add!("{} {} ({})", "handler".cyan(), args.name, path.display());
			Ok(())
		}
		Err(e) => match e.kind() {
			ErrorKind::AlreadyExists => Err(Error::Exists).context(|| format!("handler {}", args.name)),
			_ => Err(e).at(path),
		},
	}
}

fn handler_remove(args: HandlerRemoveArgs) -> Result<()> {
	for (name, path) in args.names.iter().map(|n| (n, path(n))) {
		match fs::remove_file(&path) {
			Ok(()) => remove!("{} {} ({})", "handler".cyan(), name, path.display()),
			Err(e) => error!(
				"failed to remove {} {} ({}): {e}",
				"handler".cyan(),
				name,
				path.display()
			),
		}
	}
	Ok(())
}

fn handler_list() -> Result<()> {
	for (name, path) in list_lua() {
		info!("{} {} ({})", "handler".cyan(), name, path.display());
	}
	Ok(())
}
