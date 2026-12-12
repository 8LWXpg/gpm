use std::io::{Read, Write};
use std::net::TcpListener;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::{fs, thread};

use crate::config::package::OptionMap;
use crate::context::{CTX, Context};
use crate::engine::{LoadedHandler, RunContext, Runtime};
use crate::error::Error;
use crate::scopedir::ScopeDir;

/// One shared `GPM_HOME` for the whole test binary; `CTX` reads it once.
static HOME: LazyLock<ScopeDir> = LazyLock::new(|| {
	let dir = ScopeDir::create(&std::env::temp_dir()).unwrap();
	// SAFETY: set before the engine reads CTX, and tests run in one process.
	unsafe { std::env::set_var("GPM_HOME", &dir.path) };
	let _ = &*CTX;
	fs::create_dir_all(&CTX.handlers_dir).unwrap();
	dir
});

/// The process cwd is global; handler runs take turns.
static CWD: Mutex<()> = Mutex::new(());

fn ctx() -> &'static Context {
	LazyLock::force(&HOME);
	&CTX
}

fn fixture(name: &str) {
	let src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("tests/fixtures/handlers")
		.join(format!("{name}.lua"));
	fs::copy(src, ctx().handlers_dir.join(format!("{name}.lua"))).unwrap();
}

fn template() {
	fs::write(
		ctx().handlers_dir.join("local.lua"),
		include_str!("../../assets/handler_template.lua"),
	)
	.unwrap();
}

/// Run `f` in a fresh scoped dir, restoring the previous cwd even on panic.
fn in_dir<T>(f: impl FnOnce() -> T) -> T {
	let _guard = CWD.lock().unwrap_or_else(|e| e.into_inner());
	let dir = ScopeDir::create(&ctx().home).unwrap();
	let old = std::env::current_dir().unwrap();
	std::env::set_current_dir(&dir.path).unwrap();
	let result = catch_unwind(AssertUnwindSafe(f));
	std::env::set_current_dir(old).unwrap();
	match result {
		Ok(value) => value,
		Err(panic) => resume_unwind(panic),
	}
}

fn run_context(name: &str, options: impl IntoIterator<Item = (&'static str, toml::Value)>) -> RunContext {
	RunContext {
		name: name.to_owned(),
		options: options
			.into_iter()
			.map(|(k, v)| (k.to_owned(), v))
			.collect::<OptionMap>(),
	}
}

fn text(value: impl Into<String>) -> toml::Value {
	toml::Value::String(value.into())
}

#[test]
fn template_loads_and_runs() {
	template();

	let handler = LoadedHandler::load("local").unwrap();
	assert!(handler.def.requires.is_empty());
	assert_eq!(handler.def.options.len(), 1);
	let option = &handler.def.options[0];
	assert_eq!(option.name, "path");
	assert!(!option.is_flag());
	assert!(option.path);
	assert_eq!(option.default.as_string().unwrap().to_string_lossy(), "");
	assert_eq!(option.help, "local file to install");

	in_dir(|| {
		let resolved = option.parse(&handler.runtime.lua, "source.txt").unwrap();
		assert_eq!(
			resolved.as_string().unwrap().to_string_lossy(),
			std::env::current_dir().unwrap().join("source.txt").to_string_lossy()
		);

		let source = ctx().home.join("source.txt");
		fs::write(&source, "abc").unwrap();
		let rc = run_context("local", [("path", text(source.to_string_lossy()))]);

		let version = handler.latest(&rc).unwrap();
		assert_eq!(version, "ba7816bf8f01");
		let copied = handler.install(&rc, &version).unwrap();
		assert_eq!(copied, "source.txt");
		assert_eq!(fs::read(&copied).unwrap(), b"abc");

		fs::write(&source, "changed").unwrap();
		assert!(handler.install(&rc, &version).is_err());
	});
}

#[test]
fn load_reads_declarations_and_defaults() {
	fixture("defaults");
	let handler = LoadedHandler::load("defaults").unwrap();
	let def = &handler.def;
	assert_eq!(def.requires, vec!["tar"]);
	let options = &def.options;
	assert_eq!(options.len(), 4);
	let option = |name: &str| options.iter().find(|o| o.name == name).unwrap();
	assert_eq!(
		option("asset").default.as_string().unwrap().to_string_lossy(),
		"linux.tar.gz"
	);
	assert_eq!(option("asset").help, "release asset");
	assert_eq!(option("count").default.as_integer(), Some(3));
	assert_eq!(option("flag").default.as_boolean(), Some(true));
	assert!(option("flag").is_flag());
	assert!(!option("repo").path);
}

#[test]
fn load_names_bad_fields() {
	fixture("bad_default");
	let err = LoadedHandler::load("bad_default").err().unwrap();
	assert!(matches!(err.root(), Error::Lua(_)));
	assert!(err.to_string().contains("options.x.default"));
	assert!(err.to_string().contains("string, integer, number or boolean"));

	fixture("missing_latest");
	let err = LoadedHandler::load("missing_latest").err().unwrap();
	assert!(matches!(err.root(), Error::Lua(_)));
	assert!(err.to_string().contains("latest: missing"));
}

#[test]
fn lua_errors_keep_their_position() {
	fixture("boom");
	let err = LoadedHandler::load("boom").err().unwrap();
	assert!(matches!(err.root(), Error::Lua(_)));
	assert!(err.to_string().contains("boom.lua:1: boom"));
}

#[test]
fn context_and_install() {
	fixture("context");
	let handler = LoadedHandler::load("context").unwrap();
	in_dir(|| {
		let rc = run_context("pkg", [("word", text("hello"))]);
		let version = handler.latest(&rc).unwrap();
		assert_eq!(
			version,
			format!("pkg|hello|{}|{}", std::env::consts::OS, std::env::consts::ARCH)
		);
		assert_eq!(handler.install(&rc, "2").unwrap(), "2");
	});
}

#[test]
fn api_tables_match_meta() {
	let runtime = Runtime::new().unwrap();
	let lua = &runtime.lua;
	lua.load(
		r#"
		assert(type(http.get_json) == "function")
		assert(type(http.get_text) == "function")
		assert(type(http.redirect) == "function")
		assert(type(http.download) == "function")
		assert(type(fs.find) == "function")
		assert(type(fs.exists) == "function")
		assert(type(fs.sha256) == "function")
		assert(type(fs.copy) == "function")
		assert(type(sh.anything) == "function")
		"#,
	)
	.exec()
	.unwrap();
}

#[test]
fn fs_functions() {
	fixture("fs");
	let handler = LoadedHandler::load("fs").unwrap();
	in_dir(|| {
		fs::write("a.txt", "a").unwrap();
		fs::write("abc.txt", "abc").unwrap();
		fs::create_dir("dir").unwrap();
		fs::write("dir/x.txt", "x").unwrap();
		let rc = run_context("pkg", []);
		assert_eq!(handler.latest(&rc).unwrap(), "ok");
	});
}

#[test]
fn sh_runs_tools() {
	if which::which("echo").is_err() || which::which("false").is_err() {
		return;
	}
	fixture("sh");
	let handler = LoadedHandler::load("sh").unwrap();
	in_dir(|| {
		let rc = run_context("pkg", []);
		assert_eq!(handler.latest(&rc).unwrap(), "ok");
	});
}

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

	fixture("http");
	let handler = LoadedHandler::load("http").unwrap();
	in_dir(|| {
		let rc = run_context("pkg", [("base", text(format!("http://{addr}")))]);
		assert_eq!(handler.latest(&rc).unwrap(), "ok");
	});
}

#[test]
fn no_todo_in_scope() {
	let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
	for path in [root.join("src/engine.rs"), root.join("src/engine")] {
		fn walk(path: &std::path::Path) {
			if path.is_file() {
				let text = fs::read_to_string(path).unwrap();
				assert!(!text.contains(concat!("todo", "!()")), "{}", path.display());
			} else {
				for entry in fs::read_dir(path).unwrap() {
					walk(&entry.unwrap().path());
				}
			}
		}
		walk(&path);
	}
}
