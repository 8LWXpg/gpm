use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Mutex;
use std::{fs, thread};

use crate::config::package::{OptionMap, Package};
use crate::engine::Handler;
use crate::error::Kind;
use crate::scopedir::ScopeDir;
use crate::testutil::ctx;

/// The process cwd is global; handler runs take turns.
static CWD: Mutex<()> = Mutex::new(());

fn template() {
	fs::write(
		ctx().handlers_dir.join("local.lua"),
		include_str!("../../assets/handler_template.lua"),
	)
	.unwrap();
}

/// Run `f` in a fresh scoped dir; the scope restores the cwd when dropped.
fn in_dir<T>(f: impl FnOnce() -> T) -> T {
	let _guard = CWD.lock().unwrap_or_else(|e| e.into_inner());
	let _dir = ScopeDir::create(&ctx().home).unwrap();
	f()
}

fn text(value: impl Into<String>) -> toml::Value {
	toml::Value::String(value.into())
}

#[test]
fn template_loads_and_runs() {
	template();
	let source = ctx().home.join("source.txt");
	fs::write(&source, "abc").unwrap();

	in_dir(|| {
		let handler = Handler::load(
			"local",
			"local",
			&["--path".into(), source.to_string_lossy().into_owned()],
			None,
		)
		.unwrap();

		let version = handler.latest().unwrap();
		assert_eq!(version, "ba7816bf8f01");
		let copied = handler.install(&version).unwrap();
		assert_eq!(copied, std::env::current_dir().unwrap().join("source.txt"));
		assert_eq!(fs::read(&copied).unwrap(), b"abc");

		fs::write(&source, "changed").unwrap();
		assert!(handler.install(&version).is_err());
	});
}

#[test]
fn load_reads_declarations_and_defaults() {
	ctx();
	let handler = Handler::load("defaults", "x", &[], None).unwrap();
	let def = &handler.def;
	assert_eq!(def.requires, vec!["tar"]);
	let options = &def.options;
	assert_eq!(options.len(), 5);
	let option = |name: &str| options.iter().find(|o| o.name == name).unwrap();
	assert_eq!(
		option("asset").default.as_string().unwrap().to_string_lossy(),
		"linux.tar.gz"
	);
	assert_eq!(option("asset").help, "release asset");
	assert_eq!(option("count").default.as_integer(), Some(3));
	assert_eq!(option("flag").default.as_boolean(), Some(true));
	assert!(!option("repo").path);
	assert!(option("path").path);
}

#[test]
fn parse_options_from_cli() {
	ctx();
	let handler = Handler::load("defaults", "x", &[], None).unwrap();
	let lua = &handler.runtime.lua;
	let def = &handler.def;

	let parsed = def
		.resolve_options(lua, &["--repo".into(), "owner/name".into(), "--flag".into()], None)
		.unwrap();
	assert_eq!(parsed["repo"].as_string().unwrap().to_string_lossy(), "owner/name");
	assert_eq!(parsed["flag"].as_boolean(), Some(false));
	assert_eq!(parsed["asset"].as_string().unwrap().to_string_lossy(), "linux.tar.gz");
	assert_eq!(parsed["count"].as_integer(), Some(3));

	in_dir(|| {
		let parsed = def
			.resolve_options(lua, &["--path".into(), "source.txt".into()], None)
			.unwrap();
		assert_eq!(
			parsed["path"].as_string().unwrap().to_string_lossy(),
			std::env::current_dir().unwrap().join("source.txt").to_string_lossy()
		);
	});

	for args in [&["--nope"][..], &["--repo"][..], &["--count", "x"][..]] {
		let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
		let err = def.resolve_options(lua, &args, None).unwrap_err();
		assert!(matches!(err.kind, Kind::Invalid(_)));
	}
}

#[test]
fn resolve_options_applies_path_defaults_and_keeps_stored() {
	ctx();
	let handler = Handler::load("stored", "x", &[], None).unwrap();
	let lua = &handler.runtime.lua;
	let def = &handler.def;
	let base = OptionMap::from([("out".into(), text("/stored"))]);

	in_dir(|| {
		let cwd = std::env::current_dir().unwrap();
		let parsed = def.resolve_options(lua, &[], None).unwrap();
		assert_eq!(
			parsed["out"].as_string().unwrap().to_string_lossy(),
			cwd.to_string_lossy()
		);

		let parsed = def.resolve_options(lua, &[], Some(&base)).unwrap();
		assert_eq!(parsed["out"].as_string().unwrap().to_string_lossy(), "/stored");

		let parsed = def
			.resolve_options(lua, &["--out".into(), "sub".into()], Some(&base))
			.unwrap();
		assert_eq!(
			parsed["out"].as_string().unwrap().to_string_lossy(),
			cwd.join("sub").to_string_lossy()
		);
	});

	let err = def.resolve_options(lua, &[], Some(&OptionMap::new())).unwrap_err();
	assert!(matches!(err.kind, Kind::Invalid(_)));
}

#[test]
fn update_installs_only_when_version_changes() {
	let source = ctx().home.join("update-source.txt");
	fs::write(&source, "data").unwrap();

	in_dir(|| {
		let store = ScopeDir::create(&ctx().home).unwrap();
		let args = vec![
			"--source".into(),
			source.to_string_lossy().into_owned(),
			"--version".into(),
			"1".into(),
		];
		let mut package = Package::create("pkg", &store.path, "update".into(), args).unwrap();
		assert_eq!(package.version, "1");
		assert_eq!(
			package.options["source"].as_str(),
			Some(source.to_string_lossy().as_ref())
		);
		assert_eq!(package.options["ratio"].as_float(), Some(1.5));

		package.options.insert("extra".into(), text("keep"));
		let changed = package
			.update("pkg", &store.path, &["--version".into(), "2".into()])
			.unwrap();
		assert!(changed);
		assert_eq!(package.version, "2");
		assert_eq!(package.options["version"].as_str(), Some("2"));
		assert_eq!(package.options["extra"].as_str(), Some("keep"));

		assert_eq!(package.latest("pkg", &store.path).unwrap(), "2");
		assert!(!package.update("pkg", &store.path, &[]).unwrap());
	});
}

#[test]
fn update_requires_stored_declared_options() {
	in_dir(|| {
		let store = ScopeDir::create(&ctx().home).unwrap();
		let mut package = Package {
			handler: "update".into(),
			version: "1".into(),
			options: OptionMap::new(),
		};

		let err = package.update("pkg", &store.path, &[]).unwrap_err();
		assert!(matches!(err.kind, Kind::Invalid(_)), "{err:?}");
	});
}

#[test]
fn load_names_bad_fields() {
	ctx();
	let err = Handler::load("bad_default", "x", &[], None).err().unwrap();
	assert!(matches!(err.kind, Kind::Lua(_)));
	assert!(err.to_string().contains("options.x.default"));
	assert!(err.to_string().contains("string, integer, number or boolean"));

	let err = Handler::load("missing_latest", "x", &[], None).err().unwrap();
	assert!(matches!(err.kind, Kind::Lua(_)));
	assert!(err.to_string().contains("latest: missing"));

	let err = Handler::load("boom", "x", &[], None).err().unwrap();
	assert!(matches!(err.kind, Kind::Lua(_)));
	assert!(err.to_string().contains("boom.lua:1: boom"));
}

#[test]
fn context_and_install() {
	ctx();
	let handler = Handler::load("context", "pkg", &["--word".into(), "hello".into()], None).unwrap();
	in_dir(|| {
		let version = handler.latest().unwrap();
		assert_eq!(
			version,
			format!("pkg|hello|{}|{}", std::env::consts::OS, std::env::consts::ARCH)
		);
		assert_eq!(
			handler.install("2").unwrap(),
			std::env::current_dir().unwrap().join("2")
		);
	});
}

#[test]
fn fs_functions() {
	ctx();
	let handler = Handler::load("fs", "pkg", &[], None).unwrap();
	in_dir(|| {
		fs::write("a.txt", "a").unwrap();
		fs::write("abc.txt", "abc").unwrap();
		fs::create_dir("dir").unwrap();
		fs::write("dir/x.txt", "x").unwrap();
		assert_eq!(handler.latest().unwrap(), "ok");
	});
}

#[test]
fn sh_runs_tools() {
	ctx();
	// Windows has no `false`/`echo` exe outside Git Bash; put Git's usr/bin on PATH.
	#[cfg(windows)]
	unsafe {
		let git = std::path::Path::new(r"C:\Program Files\Git\usr\bin");
		let path = std::env::var_os("PATH").unwrap_or_default();
		let joined = std::env::join_paths(std::iter::once(git.to_path_buf()).chain(std::env::split_paths(&path)))
			.expect("valid PATH");
		std::env::set_var("PATH", joined);
	}
	if which::which("echo").is_err() || which::which("false").is_err() {
		return;
	}
	let handler = Handler::load("sh", "pkg", &[], None).unwrap();
	in_dir(|| {
		assert_eq!(handler.latest().unwrap(), "ok");
	});
}

#[test]
fn confine_rejects_paths_outside_the_dir() {
	in_dir(|| {
		let dir = std::env::current_dir().unwrap();
		fs::write(dir.join("a"), "x").unwrap();
		assert_eq!(super::confine("a").unwrap(), dir.join("a"));
		assert!(super::confine("../a").is_err());
		assert!(super::confine(&dir.join("a").to_string_lossy()).is_err());
		assert!(super::confine("missing").is_err());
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
	ctx();
	let listener = TcpListener::bind("127.0.0.1:0").unwrap();
	let addr = listener.local_addr().unwrap();
	serve(listener);

	let handler = Handler::load("http", "pkg", &["--base".into(), format!("http://{addr}")], None).unwrap();
	in_dir(|| {
		assert_eq!(handler.latest().unwrap(), "ok");
	});
}
