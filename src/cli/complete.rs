//! Custom dynamic completion engine that builds on [clap_complete::engine::complete]
//!
//! Tracking issues:
//! - https://github.com/clap-rs/clap/issues/5515
//! - https://github.com/clap-rs/clap/issues/5784

use std::ffi::OsString;

use clap::{ArgMatches, Command, CommandFactory};
use clap_complete::engine::{ArgValueCandidates, CompletionCandidate};

use super::args::{App, CompleteArgs};
use crate::cli::handler::get_handlers;
use crate::config::registry::Registry;
use crate::engine::completion::handler_command;
use crate::error::Result;

/// Entry point of `gpm complete`: prints one candidate per line.
pub fn complete(cmd: CompleteArgs) -> Result<()> {
	let typed = Typed::parse(&cmd.words);

	match cmd.words.iter().position(|w| w == "--") {
		// Our own CLI
		None => print_candidates(with_packages(typed.get("store")), cmd.words, cmd.current),
		// The handler's options; stay quiet if it can't be loaded
		Some(pos) => {
			if let Some(command) = typed.handler() {
				print_candidates(command, cmd.words[pos + 1..].to_vec(), cmd.current);
			}
		}
	}
	Ok(())
}

/// What has been typed so far: the subcommand and its arguments.
struct Typed(Option<(String, ArgMatches)>);

impl Typed {
	/// Lenient parse, as the line is unfinished.
	fn parse(words: &[String]) -> Self {
		let matches = App::command().ignore_errors(true).try_get_matches_from(words);
		Self(matches.ok().and_then(|mut m| m.remove_subcommand()))
	}

	/// First value of an argument, if typed.
	fn get(&self, key: &str) -> Option<String> {
		let (_, matches) = self.0.as_ref()?;
		matches.try_get_one::<String>(key).ok().flatten().cloned()
	}

	/// Handler used in typed command.
	fn handler(&self) -> Option<Command> {
		handler_command(&match self.0.as_ref()?.0.as_str() {
			"add" => self.get("handler")?,
			"update" => package_handler(&self.get("store")?, &self.get("ids")?)?,
			_ => return None,
		})
		.ok()
	}
}

/// Run clap's completion engine on `words` followed by `current`.
fn print_candidates(command: Command, words: Vec<String>, current: String) {
	// `--help` and `--version` aren't worth suggesting
	let mut command = command
		.disable_help_flag(true)
		.disable_version_flag(true)
		.disable_help_subcommand(true);

	let index = words.len(); // position of `current`
	let mut args: Vec<OsString> = words.iter().map(Into::into).collect();
	args.push(current.into());

	let dir = std::env::current_dir().ok();
	let found = clap_complete::engine::complete(&mut command, args, index, dir.as_deref());
	for c in found.unwrap_or_default() {
		let value = match c.get_id().and_then(|id| id.strip_prefix("command::")) {
			Some(name) => name.to_owned(),
			None => c.get_value().to_string_lossy().into_owned(),
		};
		// Basic workaround for clap#5515.
		if words.contains(&value) {
			continue;
		}
		match c.get_help() {
			// `to_string` drops ANSI styling; keep one line per candidate
			Some(help) => println!("{value}\t{}", help.to_string().lines().next().unwrap_or_default()),
			None => println!("{value}"),
		}
	}
}

/// Package ids depend on `--store`, so they're attached at runtime.
fn with_packages(store: Option<String>) -> Command {
	let ids = ArgValueCandidates::new(move || packages(store.as_deref()));

	["remove", "clone", "update"]
		.into_iter()
		.fold(App::command(), |app, name| {
			app.mut_subcommand(name, |c| {
				c.mut_args(|a| if a.get_id() == "ids" { a.add(ids.clone()) } else { a })
			})
		})
}

fn candidates(names: Option<Vec<String>>) -> Vec<CompletionCandidate> {
	let Some(names) = names else { return Vec::new() };
	names.into_iter().map(CompletionCandidate::new).collect()
}

/// Store name candidates, used by `add = ...` in args.rs.
pub fn stores() -> Vec<CompletionCandidate> {
	candidates(Registry::load().ok().map(|r| r.into_iter().map(|(n, _)| n).collect()))
}

/// Handler name candidates, used by `add = ...` in args.rs.
pub fn handlers() -> Vec<CompletionCandidate> {
	candidates(get_handlers().ok().map(|h| h.map(|(n, _)| n).collect()))
}

/// Package ids in `store`; empty if no store has been typed yet.
fn packages(store: Option<&str>) -> Vec<CompletionCandidate> {
	candidates(
		store
			.and_then(|name| Registry::load().ok()?.open(name).ok())
			.map(|opened| opened.into_iter().map(|(n, _)| n).collect()),
	)
}

/// Handler used by installed package.
fn package_handler(store: &str, id: &str) -> Option<String> {
	Registry::load()
		.ok()?
		.open(store)
		.ok()?
		.into_iter()
		.find(|(n, _)| n == id)
		.map(|(_, p)| p.handler)
}
