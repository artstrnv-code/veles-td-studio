//! Explicit, checkpointable project data. No Lua VM handles enter the world.
use crate::{api::{GameError, ObjectId}, interactions::validate_key};
use serde_json::Value;
use std::collections::BTreeMap;

/// Zero is reserved for scene scope; all other scopes are public object IDs.
pub type ScriptState = BTreeMap<u64, BTreeMap<String, Value>>;
pub const MAX_STATE_KEYS: usize = 256;
pub const MAX_STATE_DEPTH: usize = 16;
pub const MAX_STATE_BYTES: usize = 65_536;

#[derive(Clone, Debug)]
pub enum ScriptStateCommand {
    Set { scope: Option<ObjectId>, key: String, value: Value },
    Remove { scope: Option<ObjectId>, key: String },
}
impl ScriptStateCommand {
    pub fn target_object(&self) -> Option<ObjectId> {
        match self { Self::Set { scope, .. } | Self::Remove { scope, .. } => *scope }
    }
    pub fn validate(&self) -> Result<(), GameError> {
        if self.target_object() == Some(ObjectId(0)) {
            return Err(GameError::InvalidCommand("use None for scene script state".into()));
        }
        match self {
            Self::Set { key, value, .. } => { validate_key(key)?; validate_value(value) }
            Self::Remove { key, .. } => validate_key(key),
        }
    }
}
/// Bound data size/depth, and reject integers outside Lua's signed integer range.
pub fn validate_value(value: &Value) -> Result<(), GameError> {
    fn walk(v: &Value, depth: usize) -> bool {
        if depth > MAX_STATE_DEPTH { return false; }
        match v {
            Value::Array(a) => a.iter().all(|v| walk(v, depth + 1)),
            Value::Object(m) => m.iter().all(|(k,v)| !k.is_empty() && k.len() <= 128 && walk(v, depth + 1)),
            Value::Number(n) => !n.is_u64() || n.as_i64().is_some(),
            _ => true,
        }
    }
    if !walk(value, 0) || serde_json::to_vec(value).map_or(true, |s| s.len() > MAX_STATE_BYTES) {
        return Err(GameError::InvalidCommand("script state exceeds supported depth, size or value range".into()));
    }
    Ok(())
}
