use std::io::{self, Write};

use crate::error::Result;

/// `println!` with custom color and symbol, does nothing if [`json`] is `true`.
macro_rules! print_message {
	($symbol:expr, $color:ident, $($arg:tt)*) => {{
		if !$crate::ui::json() {
			use colored::Colorize;
			println!("{} {}", $symbol.$color().bold(), format!($($arg)*))
		}
	}};
}
pub(crate) use print_message;

macro_rules! eprint_message {
	($symbol:expr, $color:ident, $($arg:tt)*) => {{
		use colored::Colorize;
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

/// For an anyhow chain: `error!("{:#}", err)`.
macro_rules! error {
	($($arg:tt)*) => { $crate::ui::eprint_message!("×", bright_red, $($arg)*) };
}
pub(crate) use error;

/// Prompt the user for a yes/no response.
///
/// # Arguments
/// `message` - The prompt to display, appended with " [y/N]: "
pub fn prompt(message: &str) -> Result<bool> {
	let mut input = String::new();
	print!("{message} [y/N]: ");
	io::stdout().flush()?; // Make sure the prompt is immediately displayed
	io::stdin().read_line(&mut input)?;
	match input.trim().to_lowercase().as_str() {
		"y" => Ok(true),
		"n" => Ok(false),
		_ => Ok(false),
	}
}
