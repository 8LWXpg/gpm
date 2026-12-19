//! Shared test setup: one temp `GPM_HOME` for the whole test binary.

use std::fs;
use std::path::Path;
use std::sync::{LazyLock, Mutex};

use crate::context::{CTX, Context};
use crate::scopedir::ScopeDir;

/// One shared `GPM_HOME` for the whole test binary; `CTX` reads it once.
static HOME: LazyLock<()> = LazyLock::new(|| {
	let dir = std::env::temp_dir().join(format!("gpm-test-{}", std::process::id()));
	let _ = fs::remove_dir_all(&dir);
	fs::create_dir_all(&dir).unwrap();
	// SAFETY: set before `CTX` is first read; all tests share the same home.
	unsafe { std::env::set_var("GPM_HOME", &dir) };
	let _ = &*CTX;
	fs::create_dir_all(&CTX.handlers_dir).unwrap();
	let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/engine/test");
	for entry in fs::read_dir(fixtures).unwrap() {
		let entry = entry.unwrap();
		fs::copy(entry.path(), CTX.handlers_dir.join(entry.file_name())).unwrap();
	}
});

/// The shared test context; forces `HOME` first.
pub fn ctx() -> &'static Context {
	LazyLock::force(&HOME);
	&CTX
}

/// The process cwd is global; tests that change it take turns.
static CWD: Mutex<()> = Mutex::new(());

/// Run `f` in a fresh scoped dir; the scope restores the cwd when dropped.
pub fn in_dir<T>(f: impl FnOnce() -> T) -> T {
	let _guard = CWD.lock().unwrap_or_else(|e| e.into_inner());
	let _dir = ScopeDir::create(&ctx().home).unwrap();
	f()
}
