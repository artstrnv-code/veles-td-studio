//! Detached Lua reads and deferred writes for project data and interactions.
use super::*;
use crate::{interactions::{InteractionCommand, InteractionSpec}, script_state::{ScriptState, ScriptStateCommand, MAX_STATE_DEPTH, MAX_STATE_BYTES}};
use mlua::Value as LuaValue;
use serde_json::Value;
use std::collections::BTreeMap;

type Snapshot = Arc<Mutex<ScriptState>>;
fn fault() -> mlua::Error { mlua::Error::runtime("project state mutex poisoned") }
fn scope(id: u64) -> Option<ObjectId> { (id != 0).then_some(ObjectId(id)) }

// Tables are either dense 1-based arrays or string-keyed maps. Depth and a
// traversal budget also bound cyclic tables and repeated nested references.
fn encode(value: LuaValue, depth: usize, budget: &mut usize) -> LuaResult<Value> {
    if depth > MAX_STATE_DEPTH || *budget < 8 { return Err(mlua::Error::runtime("script state table too deep or large")); }
    *budget -= 8;
    Ok(match value {
        LuaValue::Nil => Value::Null,
        LuaValue::Boolean(v) => Value::Bool(v),
        LuaValue::Integer(v) => Value::from(v),
        LuaValue::Number(v) => Value::Number(serde_json::Number::from_f64(v).ok_or_else(|| mlua::Error::runtime("non-finite script state number"))?),
        LuaValue::String(v) => {
            let v = v.to_str()?;
            if v.len() > *budget { return Err(mlua::Error::runtime("script state string too large")); }
            *budget -= v.len();
            Value::String(v.to_string())
        }
        LuaValue::Table(table) => {
            let mut array = BTreeMap::new();
            let mut object = serde_json::Map::new();
            for pair in table.pairs::<LuaValue, LuaValue>() {
                let (key, value) = pair?;
                let value = encode(value, depth + 1, budget)?;
                match key {
                    LuaValue::Integer(i) if i > 0 => { array.insert(i, value); }
                    LuaValue::String(s) => {
                        let s = s.to_str()?;
                        if s.is_empty() || s.len() > 128 || s.len() > *budget { return Err(mlua::Error::runtime("invalid script state table key")); }
                        *budget -= s.len();
                        object.insert(s.to_string(), value);
                    }
                    _ => return Err(mlua::Error::runtime("script state table requires string or positive integer keys")),
                }
            }
            if array.is_empty() { Value::Object(object) }
            else {
                if !object.is_empty() || array.keys().copied().ne(1..=array.len() as i64) { return Err(mlua::Error::runtime("mixed or sparse script state table")); }
                Value::Array(array.into_values().collect())
            }
        }
        _ => return Err(mlua::Error::runtime("unsupported script state value")),
    })
}
fn decode(lua: &Lua, value: &Value) -> LuaResult<LuaValue> {
    Ok(match value {
        Value::Null => LuaValue::Nil,
        Value::Bool(v) => LuaValue::Boolean(*v),
        Value::Number(v) => if let Some(i) = v.as_i64() { LuaValue::Integer(i) } else { LuaValue::Number(v.as_f64().ok_or_else(|| mlua::Error::runtime("invalid state number"))?) },
        Value::String(v) => LuaValue::String(lua.create_string(v.as_bytes())?),
        Value::Array(v) => {
            let t = lua.create_table()?;
            for (i, v) in v.iter().enumerate() { t.raw_set(i + 1, decode(lua, v)?)?; }
            LuaValue::Table(t)
        }
        Value::Object(v) => {
            let t = lua.create_table()?;
            for (k, v) in v { t.raw_set(k.as_str(), decode(lua, v)?)?; }
            LuaValue::Table(t)
        }
    })
}

pub(super) fn install(lua: &Lua, engine: &Table, queue: &Arc<Mutex<GameApi>>, snapshot: &Snapshot) -> LuaResult<()> {
    let q = Arc::clone(queue);
    engine.set("interaction_configure", lua.create_function(move |_, (id, key, max_distance, enabled): (u64, String, Option<f32>, Option<bool>)| {
        q.lock().map_err(|_| fault())?.interaction(InteractionCommand::Configure { target: ObjectId(id), key, spec: InteractionSpec { max_distance, enabled: enabled.unwrap_or(true) } }).map_err(mlua::Error::external)
    })?)?;
    let q = Arc::clone(queue);
    engine.set("interaction_remove", lua.create_function(move |_, (id, key): (u64, String)| {
        q.lock().map_err(|_| fault())?.interaction(InteractionCommand::Remove { target: ObjectId(id), key }).map_err(mlua::Error::external)
    })?)?;
    let q = Arc::clone(queue);
    engine.set("interact", lua.create_function(move |_, (source, target, key): (u64, u64, String)| {
        q.lock().map_err(|_| fault())?.interaction(InteractionCommand::Request { source: ObjectId(source), target: ObjectId(target), key }).map_err(mlua::Error::external)
    })?)?;
    let q = Arc::clone(queue);
    engine.set("state_set", lua.create_function(move |_, (id, key, value): (u64, String, LuaValue)| {
        let command = if matches!(&value, LuaValue::Nil) { ScriptStateCommand::Remove { scope: scope(id), key } }
        else { let mut budget = MAX_STATE_BYTES; ScriptStateCommand::Set { scope: scope(id), key, value: encode(value, 0, &mut budget)? } };
        q.lock().map_err(|_| fault())?.script_state(command).map_err(mlua::Error::external)
    })?)?;
    let q = Arc::clone(queue);
    engine.set("state_set_json", lua.create_function(move |_, (id, key, json): (u64, String, String)| {
        if json.len() > MAX_STATE_BYTES { return Err(mlua::Error::runtime("script state JSON too large")); }
        let value = serde_json::from_str(&json).map_err(mlua::Error::external)?;
        q.lock().map_err(|_| fault())?.script_state(ScriptStateCommand::Set { scope: scope(id), key, value }).map_err(mlua::Error::external)
    })?)?;
    let s = Arc::clone(snapshot);
    engine.set("state_get", lua.create_function(move |lua, (id, key): (u64, String)| {
        let value = s.lock().map_err(|_| fault())?.get(&id).and_then(|m| m.get(&key)).cloned();
        match value { Some(value) => decode(lua, &value), None => Ok(LuaValue::Nil) }
    })?)?;
    let s = Arc::clone(snapshot);
    engine.set("state_get_json", lua.create_function(move |_, (id, key): (u64, String)| {
        let value = s.lock().map_err(|_| fault())?.get(&id).and_then(|m| m.get(&key)).cloned();
        value.map(|v| serde_json::to_string(&v).map_err(mlua::Error::external)).transpose()
    })?)?;
    Ok(())
}
