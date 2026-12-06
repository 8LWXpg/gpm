pub mod args;
mod add;
mod complete;
mod init;
mod list;
mod remove;
mod r#type;
mod update;
mod vault;

pub(crate) use args::dispatch;
