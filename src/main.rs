#![allow(unused)] // TODO: remove this after finish prototyping.

use std::process::ExitCode;

mod cli;
mod context;
mod error;
mod model;
mod scopedir;
mod ui;

fn main() -> ExitCode {
	match cli::dispatch() {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			ui::error!("{}", e);
			ExitCode::FAILURE
		}
	}
}
