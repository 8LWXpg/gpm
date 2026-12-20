//! `gpm.json.decode` and `gpm.json.encode`: JSON strings to Lua values and back.

use std::collections::HashSet;
use std::ffi::c_void;

use mlua::{Lua, LuaSerdeExt, Table, Value};

use super::api_error_no_args;

pub fn register(lua: &Lua, gpm: &Table) -> mlua::Result<()> {
	let json = lua.create_table()?;
	json.set("decode", lua.create_function(|lua, text: String| decode(lua, &text))?)?;
	json.set("encode", lua.create_function(encode)?)?;
	gpm.set("json", json)
}

fn encode(lua: &Lua, value: Value) -> mlua::Result<String> {
	encode_value(lua, value).map_err(|e| api_error_no_args("json.encode", e))
}

fn encode_value(lua: &Lua, value: Value) -> mlua::Result<String> {
	// mlua's mixed-table detection also encodes empty tables as arrays, so reject mixed
	// tables explicitly and keep the default options.
	check_mixed(&value, &mut HashSet::new())?;
	let json: serde_json::Value = lua.from_value(value)?;
	serde_json::to_string(&json).map_err(|e| mlua::Error::runtime(e.to_string()))
}

/// Reject tables that mix the sequence part with other keys; mlua's default serializer
/// would encode only the sequence part and silently drop the rest.
fn check_mixed(value: &Value, ancestors: &mut HashSet<*const c_void>) -> mlua::Result<()> {
	let Value::Table(table) = value else {
		return Ok(());
	};
	let pointer = table.to_pointer();
	if !ancestors.insert(pointer) {
		return Err(mlua::Error::runtime("recursive table"));
	}
	let pairs = table.pairs::<Value, Value>().collect::<mlua::Result<Vec<_>>>()?;
	let len = table.raw_len();
	if len > 0 && pairs.len() > len {
		return Err(mlua::Error::runtime("table mixes array and non-array keys"));
	}
	for (_, child) in &pairs {
		check_mixed(child, ancestors)?;
	}
	ancestors.remove(&pointer);
	Ok(())
}

fn decode(lua: &Lua, text: &str) -> mlua::Result<Value> {
	parse(lua, text).map_err(|e| api_error_no_args("json.decode", e))
}

/// Parse JSON into a Lua value; the error carries no API name.
pub fn parse(lua: &Lua, text: &str) -> mlua::Result<Value> {
	let value: serde_json::Value = serde_json::from_str(text).map_err(|e| mlua::Error::runtime(e.to_string()))?;
	let options = mlua::serde::SerializeOptions::new()
		.serialize_none_to_null(false)
		.serialize_unit_to_null(false);
	lua.to_value_with(&value, options)
}

#[cfg(test)]
mod tests {
	use mlua::Lua;

	#[test]
	fn json_functions() {
		let lua = Lua::new();
		super::super::register(&lua).unwrap();
		lua.load(include_str!("test/json.lua"))
			.set_name("test/json.lua")
			.exec()
			.unwrap();
	}
}
