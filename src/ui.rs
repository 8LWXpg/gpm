use std::io::{self, Write};

use crate::error::Result;

/// `println!` with custom color and symbol, does nothing if [`json`] is `true`.
macro_rules! print_message {
	($symbol:expr, $color:ident, $($arg:tt)*) => {{
		use owo_colors::OwoColorize;
		println!("{} {}", $symbol.$color().bold(), format!($($arg)*))
	}};
}
pub(crate) use print_message;

macro_rules! eprint_message {
	($symbol:expr, $color:ident, $($arg:tt)*) => {{
		use owo_colors::OwoColorize;
		eprintln!("{} {}", $symbol.$color().bold(), format!($($arg)*))
	}};
}
pub(crate) use eprint_message;

macro_rules! info {
	($($arg:tt)*) => { $crate::ui::print_message!("›", cyan, $($arg)*) };
}
pub(crate) use info;

macro_rules! success {
	($($arg:tt)*) => { $crate::ui::print_message!("✓", green, $($arg)*) };
}
pub(crate) use success;

macro_rules! warning {
	($($arg:tt)*) => { $crate::ui::eprint_message!("▲", yellow, $($arg)*) };
}
pub(crate) use warning;

/// For a chained error: `error!("{}", err)`.
macro_rules! error {
	($($arg:tt)*) => { $crate::ui::eprint_message!("×", bright_red, $($arg)*) };
}
pub(crate) use error;

/// Print the fatal error from `main`.
pub fn fail(error: impl std::fmt::Display) {
	error!("{error}");
}

/// Print message for adding an item.
macro_rules! add {
    ($($arg:tt)*) => { $crate::ui::print_message!("+", bright_green, $($arg)*) };
}
pub(crate) use add;

/// Print message for cloning an item.
macro_rules! clone {
    ($($arg:tt)*) => { $crate::ui::print_message!("=", bright_blue, $($arg)*) };
}
pub(crate) use clone;

/// Print message for removing an item.
macro_rules! remove {
    ($($arg:tt)*) => { $crate::ui::print_message!("-", bright_red, $($arg)*) };
}
pub(crate) use remove;

/// Prompt the user for a yes/no response.
///
/// # Arguments
/// `message` - The prompt to display, appended with " [y/N]: "
pub fn prompt(message: &str) -> bool {
	let mut input = String::new();
	print!("{message} [y/N]: ");
	io::stdout().flush().unwrap(); // Make sure the prompt is immediately displayed
	io::stdin().read_line(&mut input).unwrap();
	match input.trim().to_lowercase().as_str() {
		"y" => true,
		"n" => false,
		_ => false,
	}
}
