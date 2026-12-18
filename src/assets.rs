//! Lua files embedded in the binary.

pub const META: &str = include_str!("../assets/meta.lua");
pub const HANDLER_TEMPLATE: &str = include_str!("../assets/handler_template.lua");
pub const LUARC: &str = include_str!("../assets/.luarc.json");
pub const GITIGNORE: &str = include_str!("../assets/.gitignore");
