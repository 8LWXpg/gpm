#![allow(unused)] // TODO: remove this after finish prototyping.

use std::process::ExitCode;

use clap::Parser;

use crate::cli::args::App;

mod cli;
mod config;
mod context;
mod error;
mod scopedir;
mod ui;

fn main() -> ExitCode {
	match cli::dispatch(App::parse()) {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			ui::error!("{}", e);
			ExitCode::FAILURE
		}
	}
}
