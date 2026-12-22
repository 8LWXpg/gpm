//! Lua files embedded in the binary.

pub const META: &str = include_str!("../assets/meta.lua");
pub const HANDLER_TEMPLATE: &str = include_str!("../assets/handler_template.lua");
pub const LUARC: &str = include_str!("../assets/.luarc.json");
pub const COMPLETION_POWERSHELL: &str = include_str!("../assets/completion.ps1");
pub const COMPLETION_BASH: &str = include_str!("../assets/completion.sh");
pub const COMPLETION_ZSH: &str = include_str!("../assets/completion.zsh");
pub const COMPLETION_FISH: &str = include_str!("../assets/completion.fish");
