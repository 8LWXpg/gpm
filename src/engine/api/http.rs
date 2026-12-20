//! `gpm.http.get_json`, `gpm.http.get_text`, `gpm.http.redirect`, `gpm.http.download`.
//! `download` writes the body to the given name and returns it.

use std::path::Path;
use std::sync::LazyLock;
use std::{fs, io};

use mlua::{Lua, Table};

use super::api_error;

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
			super::json::parse(lua, &text).map_err(|e| api_error("http.get_json", &url, e))
		})?,
	)?;

	http.set("redirect", lua.create_function(|_, url: String| redirect(&url))?)?;

	http.set(
		"download",
		lua.create_function(|_, (url, name): (String, Option<String>)| download(&url, name.as_deref()))?,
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
	let mut response = agent(true).get(url).call().map_err(|e| api_error(api, url, e))?;
	check_status(api, url, response.status())?;
	response.body_mut().read_to_string().map_err(|e| api_error(api, url, e))
}

fn redirect(url: &str) -> mlua::Result<Option<String>> {
	let response = agent(false)
		.get(url)
		.call()
		.map_err(|e| api_error("http.redirect", url, e))?;
	if !response.status().is_redirection() {
		return Ok(None);
	}
	Ok(response
		.headers()
		.get("location")
		.and_then(|v| v.to_str().ok())
		.map(str::to_owned))
}

fn download(url: &str, name: Option<&str>) -> mlua::Result<String> {
	let mut response = agent(true)
		.get(url)
		.call()
		.map_err(|e| api_error("http.download", url, e))?;
	check_status("http.download", url, response.status())?;

	let name = name
		.map(str::to_owned)
		.or_else(|| disposition_name(response.headers()))
		.ok_or_else(|| api_error("http.download", url, "no filename in Content-Disposition"))?;

	let path = Path::new(&name);
	let mut file =
		fs::File::create(path).map_err(|e| api_error("http.download", url, format!("{}: {e}", path.display())))?;
	io::copy(&mut response.body_mut().as_reader(), &mut file)
		.map_err(|e| api_error("http.download", url, format!("{}: {e}", path.display())))?;
	Ok(name)
}

/// `filename` parameter of `Content-Disposition`, quoted or bare, stripped to its final path
/// component.
// shortcut: only `filename`; `filename*` (RFC 5987) is ignored, upgrade if servers send only that.
fn disposition_name(headers: &ureq::http::HeaderMap) -> Option<String> {
	let value = headers.get("Content-Disposition")?.to_str().ok()?;
	value.split(';').find_map(|part| {
		let (key, value) = part.split_once('=')?;
		if !key.trim().eq_ignore_ascii_case("filename") {
			return None;
		}
		let file = Path::new(value.trim().trim_matches('"')).file_name()?;
		Some(file.to_string_lossy().into_owned())
	})
}

fn check_status(api: &str, url: &str, status: ureq::http::StatusCode) -> mlua::Result<()> {
	if status.is_success() {
		return Ok(());
	}
	Err(api_error(
		api,
		url,
		format!("HTTP {} {}", status.as_u16(), status.canonical_reason().unwrap_or("")),
	))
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
				let (status, body, content_type, location, disposition) = match path {
					"/text" => (200, "hello", "text/plain", None, None),
					"/json" => (200, r#"{"name":"gpm","missing":null}"#, "application/json", None, None),
					"/redirect" => (302, "", "text/plain", Some("/next"), None),
					"/download" => (
						200,
						"bytes",
						"application/octet-stream",
						None,
						Some("attachment; filename=\"file.bin\""),
					),
					"/download-noname" => (200, "bytes", "application/octet-stream", None, None),
					_ => (404, "", "text/plain", None, None),
				};
				let mut response = format!(
					"HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nContent-Type: {content_type}\r\nConnection: close\r\n",
					body.len()
				);
				if let Some(location) = location {
					response.push_str(&format!("Location: {location}\r\n"));
				}
				if let Some(disposition) = disposition {
					response.push_str(&format!("Content-Disposition: {disposition}\r\n"));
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
