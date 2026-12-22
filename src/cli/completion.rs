use crate::assets;
use crate::cli::args::{CompletionArgs, Shell};
use crate::error::Result;

pub fn completion(args: CompletionArgs) -> Result<()> {
	print!(
		"{}",
		match args.shell {
			Shell::Powershell => assets::COMPLETION_POWERSHELL,
			Shell::Bash => assets::COMPLETION_BASH,
			Shell::Zsh => assets::COMPLETION_ZSH,
			Shell::Fish => assets::COMPLETION_FISH,
		}
	);
	Ok(())
}
