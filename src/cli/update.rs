use crate::cli::args::UpdateArgs;
use crate::config::registry::Registry;
use crate::error::{Kind, Result};

pub fn update(cmd: UpdateArgs) -> Result<()> {
	let reg = Registry::load()?;
	let mut store = reg.open(&cmd.store)?;

	if !cmd.options.is_empty() && cmd.ids.len() != 1 {
		return Err(Kind::Invalid("handler options need exactly one package".into()).into());
	}

	if cmd.all {
		store.update_all();
	} else if cmd.ids.is_empty() {
		store.check_updates();
		return Ok(());
	} else {
		store.updates(&cmd.ids, &cmd.options);
	}
	store.save()
}
