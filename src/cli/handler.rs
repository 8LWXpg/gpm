use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use crate::cli::args::{HandlerAddArgs, HandlerCommand, HandlerRemoveArgs};
use crate::context::CTX;
use crate::engine::script_path;
use crate::error::{IoResultExt, Kind, Result, ResultExt};
use crate::ui::{add, error, info, remove};

const HANDLER: &[u8] = crate::assets::HANDLER_TEMPLATE.as_bytes();

pub fn handler(cmd: HandlerCommand) -> Result<()> {
	match cmd {
		HandlerCommand::Add(args) => handler_add(args),
		HandlerCommand::Remove(args) => handler_remove(args),
		HandlerCommand::List => handler_list(),
	}
}

fn handler_add(args: HandlerAddArgs) -> Result<()> {
	let path = script_path(&args.name);
	match File::create_new(&path) {
		Ok(mut f) => {
			f.write_all(HANDLER).at(&path)?;
			add!("{} {} ({})", "handler".cyan(), args.name, path.display());
			Ok(())
		}
		Err(e) => match e.kind() {
			ErrorKind::AlreadyExists => Err(Kind::Exists).context(|| format!("handler {}", args.name)),
			_ => Err(e).at(path),
		},
	}
}

fn handler_remove(args: HandlerRemoveArgs) -> Result<()> {
	for (name, path) in args.names.iter().map(|n| (n, script_path(n))) {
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

pub fn get_handlers() -> Result<impl Iterator<Item = (String, PathBuf)>> {
	Ok(fs::read_dir(&CTX.handlers_dir).at(&CTX.handlers_dir)?.filter_map(|e| {
		let path = e.ok()?.path();
		if path.extension()? != "lua" {
			return None;
		}
		let name = path.file_stem()?.to_str()?.to_owned();
		Some((name, path))
	}))
}

fn handler_list() -> Result<()> {
	let lua = get_handlers()?;
	for (name, path) in lua {
		info!("{} {} ({})", "handler".cyan(), name, path.display());
	}
	Ok(())
}
