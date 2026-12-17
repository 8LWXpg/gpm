#![allow(unused)] // TODO: remove this after finishing the rewrite.

mod assets;
mod cli;
mod config;
mod context;
mod engine;
mod error;
mod scopedir;
#[cfg(test)]
mod testutil;
mod ui;

use std::process::ExitCode;

use clap::Parser;
use cli::args::App;
use ui::error;

fn main() -> ExitCode {
	match cli::dispatch(App::parse()) {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			error!("{e}");
			ExitCode::FAILURE
		}
	}
}
