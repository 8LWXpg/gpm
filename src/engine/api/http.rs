//! `gpm.http.get_json`, `gpm.http.get_text`, `gpm.http.redirect`, `gpm.http.download`.
//! `download` writes the body to the given name and returns it.

use std::path::Path;
use std::sync::LazyLock;
use std::{fs, io};

use mlua::{Lua, Table};

pub fn register(lua: &Lua, gpm: &Table) -> mlua::Result<()> {
	let http = lua.create_table()?;

	http.set(
		"get_text",
		lua.create_function(|_, url: String| text("http.get_text", &url))?,
	)?;

	http.set(
		"get_json",
		lua.create_function(|lua, url: String| {
			let text = text("http.get_json", &url)?;
			super::json::parse(lua, &text).map_err(|e| mlua::Error::runtime(format!("http.get_json: {url}: {e}")))
		})?,
	)?;

	http.set("redirect", lua.create_function(|_, url: String| redirect(&url))?)?;

	http.set(
		"download",
		lua.create_function(|_, (url, name): (String, String)| download(&url, &name))?,
	)?;

	gpm.set("http", http)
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

#[cfg(test)]
mod tests {
	use std::io::{Read, Write};
	use std::net::TcpListener;
	use std::thread;

	use mlua::Lua;

	use crate::testutil::in_dir;

	fn serve(listener: TcpListener) {
		thread::spawn(move || {
			for _ in 0..16 {
				let Ok((mut stream, _)) = listener.accept() else {
					return;
				};
				let mut buffer = [0; 4096];
				let Ok(n) = stream.read(&mut buffer) else {
					continue;
				};
				let request = String::from_utf8_lossy(&buffer[..n]);
				let path = request.split_whitespace().nth(1).unwrap_or("/");
				let (status, body, content_type, location) = match path {
					"/text" => (200, "hello", "text/plain", None),
					"/json" => (200, r#"{"name":"gpm","missing":null}"#, "application/json", None),
					"/redirect" => (302, "", "text/plain", Some("/next")),
					"/download" => (200, "bytes", "application/octet-stream", None),
					_ => (404, "", "text/plain", None),
				};
				let mut response = format!(
					"HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nContent-Type: {content_type}\r\nConnection: close\r\n",
					body.len()
				);
				if let Some(location) = location {
					response.push_str(&format!("Location: {location}\r\n"));
				}
				response.push_str("\r\n");
				response.push_str(body);
				let _ = stream.write_all(response.as_bytes());
			}
		});
	}

	#[test]
	fn http_functions() {
		let listener = TcpListener::bind("127.0.0.1:0").unwrap();
		let addr = listener.local_addr().unwrap();
		serve(listener);

		let lua = Lua::new();
		super::super::register(&lua).unwrap();
		lua.globals().set("base", format!("http://{addr}")).unwrap();
		in_dir(|| {
			lua.load(include_str!("test/http.lua"))
				.set_name("test/http.lua")
				.exec()
				.unwrap();
		});
	}
}
