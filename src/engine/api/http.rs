//! `http.get_json`, `http.get_text`, `http.redirect`, `http.download`.
//! `download` writes the body to the given name and returns it.

use std::path::Path;
use std::sync::LazyLock;
use std::{fs, io};

use mlua::{Lua, LuaSerdeExt};

pub fn register(lua: &Lua) -> mlua::Result<()> {
	let http = lua.create_table()?;

	http.set(
		"get_text",
		lua.create_function(|_, url: String| text("http.get_text", &url))?,
	)?;

	http.set(
		"get_json",
		lua.create_function(|lua, url: String| {
			let text = text("http.get_json", &url)?;
			let value: serde_json::Value =
				serde_json::from_str(&text).map_err(|e| mlua::Error::runtime(format!("http.get_json: {url}: {e}")))?;
			let options = mlua::serde::SerializeOptions::new()
				.serialize_none_to_null(false)
				.serialize_unit_to_null(false);
			lua.to_value_with(&value, options)
		})?,
	)?;

	http.set("redirect", lua.create_function(|_, url: String| redirect(&url))?)?;

	http.set(
		"download",
		lua.create_function(|_, (url, name): (String, String)| download(&url, &name))?,
	)?;

	lua.globals().set("http", http)
}

fn agent(follow_redirects: bool) -> &'static ureq::Agent {
	static FOLLOW: LazyLock<ureq::Agent> = LazyLock::new(|| build_agent(true));
	static NO_FOLLOW: LazyLock<ureq::Agent> = LazyLock::new(|| build_agent(false));
	if follow_redirects { &FOLLOW } else { &NO_FOLLOW }
}

fn build_agent(follow_redirects: bool) -> ureq::Agent {
	ureq::Agent::config_builder()
		.user_agent(format!("gpm/{}", env!("CARGO_PKG_VERSION")))
		.http_status_as_error(false)
		.max_redirects(if follow_redirects { 10 } else { 0 })
		.build()
		.into()
}

fn text(api: &str, url: &str) -> mlua::Result<String> {
	let mut response = agent(true)
		.get(url)
		.call()
		.map_err(|e| mlua::Error::runtime(format!("{api}: {url}: {e}")))?;
	check_status(api, url, response.status())?;
	response
		.body_mut()
		.read_to_string()
		.map_err(|e| mlua::Error::runtime(format!("{api}: {url}: {e}")))
}

fn redirect(url: &str) -> mlua::Result<Option<String>> {
	let response = agent(false)
		.get(url)
		.call()
		.map_err(|e| mlua::Error::runtime(format!("http.redirect: {url}: {e}")))?;
	if !response.status().is_redirection() {
		return Ok(None);
	}
	Ok(response
		.headers()
		.get("location")
		.and_then(|v| v.to_str().ok())
		.map(str::to_owned))
}

fn download(url: &str, name: &str) -> mlua::Result<String> {
	let mut response = agent(true)
		.get(url)
		.call()
		.map_err(|e| mlua::Error::runtime(format!("http.download: {url}: {e}")))?;
	check_status("http.download", url, response.status())?;

	let mut file = fs::File::create(name).map_err(|e| io_error(url, Path::new(name), e))?;
	io::copy(&mut response.body_mut().as_reader(), &mut file).map_err(|e| io_error(url, Path::new(name), e))?;
	Ok(name.to_owned())
}

fn check_status(api: &str, url: &str, status: ureq::http::StatusCode) -> mlua::Result<()> {
	if status.is_success() {
		return Ok(());
	}
	Err(mlua::Error::runtime(format!(
		"{api}: {url}: HTTP {} {}",
		status.as_u16(),
		status.canonical_reason().unwrap_or("")
	)))
}

fn io_error(url: &str, path: &Path, error: io::Error) -> mlua::Error {
	mlua::Error::runtime(format!("http.download: {url}: {}: {error}", path.display()))
}
