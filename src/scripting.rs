//! Lua frontend: public operations enqueue the exact same commands as Rust callers.
//! The Lua VM never borrows or mutates the Bevy World.
use crate::api::{GameApi, GameCommand, GameError, ObjectId};
use crate::combat::WeaponSpec;
use crate::{abilities::AbilitySpec, collision::CollisionFilter};
use crate::core::{Game, GridPosition};
use crate::placement::{GridLayout, Footprint, PlacementCommand};
use crate::scenes::SceneCommand;
use crate::foundation::GameEvent;
use crate::movement::Waypoint;
use crate::targeting::{TargetCandidate, TargetingProfile};
use mlua::{Function, Lua, Result as LuaResult, Table};
use std::{fs, path::{Path, PathBuf}, sync::{Arc, Mutex}};

/// Failure of an individual entity lifecycle callback in resilient mode.
/// The offending behavior is detached; the entity remains alive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptFault {
    pub object: ObjectId,
    pub hook: String,
    pub message: String,
}

/// A fault from project factories or global event subscriptions.
/// The failing callback's queued ECS commands are discarded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeFault {
    pub scope: String,
    pub object: Option<ObjectId>,
    pub callback: String,
    pub message: String,
}

/// Diagnostics produced by one isolated script-dispatch boundary.
#[derive(Debug, Default, Clone)]
pub struct ScriptDispatchReport {
    pub runtime_faults: Vec<RuntimeFault>,
    pub entity_faults: Vec<ScriptFault>,
}

impl ScriptDispatchReport {
    pub fn is_empty(&self) -> bool {
        self.runtime_faults.is_empty() && self.entity_faults.is_empty()
    }
}

mod project_api;

pub struct LuaRuntime {
    lua: Lua,
    queue: Arc<Mutex<GameApi>>,
    project_snapshot: Arc<Mutex<crate::script_state::ScriptState>>,
}
impl LuaRuntime {
    pub fn new() -> LuaResult<Self> {
        let lua = Lua::new();
        let queue = Arc::new(Mutex::new(GameApi::default()));
        let project_snapshot = Arc::new(Mutex::new(crate::script_state::ScriptState::new()));
        {
            let engine = lua.create_table()?;
            let handlers = lua.create_table()?;
            engine.set("_handlers", handlers.clone())?;
            // Entity behaviors live inside the Lua VM, not as Bevy components.
            // The runtime calls them only at an explicit tick boundary.
            let behaviors = lua.create_table()?;
            engine.set("_behaviors", behaviors.clone())?;
            // Factories are registered by authored definition ID at project load.
            engine.set("_script_factories", lua.create_table()?)?;
            let bindings = behaviors.clone();
            engine.set(
                "bind_behavior",
                lua.create_function(move |_, (id, callbacks): (u64, Table)| {
                    if id == 0 {
                        return Err(mlua::Error::runtime("object ID must be nonzero"));
                    }
                    let mut count = 0;
                    for name in ["on_spawn", "on_update", "on_death", "on_despawn", "on_animation", "on_interaction"] {
                        if callbacks.get::<Option<Function>>(name)?.is_some() {
                            count += 1;
                        }
                    }
                    if count == 0 {
                        return Err(mlua::Error::runtime(
                            "behavior must define a lifecycle, animation or interaction hook",
                        ));
                    }
                    bindings.set(id, callbacks)?;
                    Ok(())
                })?,
            )?;
            let bindings = behaviors.clone();
            engine.set(
                "unbind_behavior",
                lua.create_function(move |_, id: u64| bindings.set(id, mlua::Value::Nil))?,
            )?;
            // Event names are explicit; callbacks execute only at safe dispatch boundaries.
            engine.set(
                "on",
                lua.create_function(move |lua, (name, callback): (String, Function)| {
                    if !is_known_event(&name) {
                        return Err(mlua::Error::runtime(format!("unknown event: {name}")));
                    }
                    let list: Table = match handlers.get::<Option<Table>>(name.as_str())? {
                        Some(list) => list,
                        None => {
                            let list = lua.create_table()?;
                            handlers.set(name.as_str(), list.clone())?;
                            list
                        }
                    };
                    list.push(callback)?;
                    Ok(())
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "apply_periodic_damage",
                lua.create_function(
                    move |_,
                          (target, source, key, damage, duration, interval, kind): (
                        u64,
                        Option<u64>,
                        String,
                        f32,
                        f32,
                        f32,
                        Option<String>,
                    )| {
                        commands
                            .lock()
                            .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                            .apply_periodic_damage(
                                ObjectId(target),
                                source.map(ObjectId),
                                key,
                                damage,
                                duration,
                                interval,
                                kind,
                            )
                            .map_err(mlua::Error::external)
                    },
                )?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "remove_periodic_damage",
                lua.create_function(move |_, (target, key): (u64, String)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .remove_periodic_damage(ObjectId(target), key)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            // Routes are supplied as plain Lua arrays of {x, y} pairs.
            // Convert/validate before queueing, not during an ECS update.
            let commands = Arc::clone(&queue);
            engine.set(
                "set_path",
                lua.create_function(move |_, (id, points, looped): (u64, Table, bool)| {
                    let mut waypoints = Vec::new();
                    for point in points.sequence_values::<Table>() {
                        let point = point?;
                        let x: f32 = point.get(1)?;
                        let y: f32 = point.get(2)?;
                        waypoints.push(Waypoint { x, y });
                    }
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .set_path(ObjectId(id), waypoints, looped)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "clear_path",
                lua.create_function(move |_, id: u64| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .clear_path(ObjectId(id));
                    Ok(())
                })?,
            )?;
            // Projectile IDs can be retrieved from `spawned` event payloads.
            let commands = Arc::clone(&queue);
            engine.set(
                "set_projectile_sine",
                lua.create_function(
                    move |_, (id, amplitude, frequency, phase): (u64, f32, f32, f32)| {
                        commands
                            .lock()
                            .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                            .set_projectile_sine(ObjectId(id), amplitude, frequency, phase)
                            .map_err(mlua::Error::external)
                    },
                )?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "clear_projectile_trajectory",
                lua.create_function(move |_, id: u64| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .clear_projectile_trajectory(ObjectId(id));
                    Ok(())
                })?,
            )?;
            // Targeting profiles are data, not embedded gameplay classes.
            // Accepting JSON permits every current and future geometry variant
            // without adding bespoke function arguments for each shape.
            let commands = Arc::clone(&queue);
            engine.set(
                "configure_targeting",
                lua.create_function(move |_, (id, json): (u64, String)| {
                    let profile: TargetingProfile =
                        serde_json::from_str(&json).map_err(mlua::Error::external)?;
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .configure_targeting(ObjectId(id), profile)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "remove_targeting",
                lua.create_function(move |_, id: u64| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .remove_targeting(ObjectId(id));
                    Ok(())
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_target_predicate",
                lua.create_function(move |_, (id, function_name): (u64, String)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .set_lua_target_predicate(ObjectId(id), function_name)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "clear_target_predicate",
                lua.create_function(move |_, id: u64| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .clear_lua_target_predicate(ObjectId(id));
                    Ok(())
                })?,
            )?;
            // New commands use the same deferred queue as existing Lua operations.
            let commands = Arc::clone(&queue);
            engine.set("configure_paid_ability", lua.create_function(move |_, (id, key, cooldown, costs): (u64, String, f32, Table)| {
                let mut entries = Vec::new();
                for pair in costs.pairs::<String, u64>() { entries.push(pair?); }
                entries.sort_by(|a, b| a.0.cmp(&b.0));
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .configure_ability_spec(ObjectId(id), key, AbilitySpec { cooldown_seconds: cooldown, costs: entries })
                    .map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("define_entity_resource", lua.create_function(move |_, (id, key, initial, capacity): (u64, String, u64, u64)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .define_entity_resource(ObjectId(id), key, initial, capacity).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("credit_entity_resource", lua.create_function(move |_, (id, key, amount): (u64, String, u64)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .credit_entity_resource(ObjectId(id), key, amount).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("set_ability_enabled", lua.create_function(move |_, (id, key, enabled): (u64, String, bool)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .set_ability_enabled(ObjectId(id), key, enabled).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("remove_ability", lua.create_function(move |_, (id, key): (u64, String)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .remove_ability(ObjectId(id), key).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("set_collision_filter", lua.create_function(move |_, (id, membership, mask): (u64, u32, u32)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .set_collision_filter(ObjectId(id), CollisionFilter { membership, mask });
                Ok(())
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("remove_collider", lua.create_function(move |_, id: u64| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?.remove_collider(ObjectId(id));
                Ok(())
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set(
                "configure_ability",
                lua.create_function(move |_, (id, key, cooldown): (u64, String, f32)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .configure_ability(ObjectId(id), key, cooldown)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "activate_ability",
                lua.create_function(move |_, (id, key): (u64, String)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .activate_ability(ObjectId(id), key)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "play_animation",
                lua.create_function(move |_, (id, label, looping): (u64, String, bool)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .play_animation(ObjectId(id), label, looping)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set("set_animation_state", lua.create_function(move |_, (id, state, looping): (u64, String, bool)| {
                commands.lock().map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                    .set_animation_state(ObjectId(id), state, looping).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_damage",
                lua.create_function(move |_, (id, value): (u64, f32)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .set_damage(ObjectId(id), value)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set("adjust_health", lua.create_function(move |_, (id, delta): (u64, f32)| {
                commands.lock().map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                    .adjust_health(ObjectId(id), delta).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set(
                "deal_damage",
                lua.create_function(move |_, (id, value): (u64, f32)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .deal_damage(ObjectId(id), value)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "deal_typed_damage",
                lua.create_function(move |_, (id, amount, kind): (u64, f32, String)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .deal_typed_damage(ObjectId(id), amount, kind)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_level",
                lua.create_function(move |_, (id, level): (u64, u32)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .set_level(ObjectId(id), level)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_mint",
                lua.create_function(move |_, (id, active): (u64, bool)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .set_mint(ObjectId(id), active);
                    Ok(())
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_resistance",
                lua.create_function(move |_, (id, kind, percent): (u64, String, f32)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .set_resistance(ObjectId(id), kind, percent)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "apply_speed_effect",
                lua.create_function(
                    move |_, (id, key, multiplier, seconds): (u64, String, f32, f32)| {
                        commands
                            .lock()
                            .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                            .apply_speed_effect(ObjectId(id), key, multiplier, seconds)
                            .map_err(mlua::Error::external)
                    },
                )?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "remove_speed_effect",
                lua.create_function(move |_, (id, key): (u64, String)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("command queue mutex poisoned"))?
                        .remove_speed_effect(ObjectId(id), key)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            // Commands go through the same queued, validated Rust API.
            let commands = Arc::clone(&queue);
            engine.set("spawn", lua.create_function(move |_, (definition, x, y): (String, f32, f32)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .spawn(definition, x, y).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_faction",
                lua.create_function(move |_, (id, faction): (u64, String)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .set_faction(ObjectId(id), faction)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set("set_position", lua.create_function(move |_, (id, x, y): (u64, f32, f32)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .set_position(ObjectId(id), x, y).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("placement_shift", lua.create_function(move |_, (id, dc, dr): (u64, i32, i32)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .placement(PlacementCommand::Shift { object: ObjectId(id), dc, dr });
                Ok(())
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_direction",
                lua.create_function(move |_, (id, x, y): (u64, f32, f32)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .set_direction(ObjectId(id), x, y)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_collider",
                lua.create_function(move |_, (id, w, h, sensor): (u64, f32, f32, bool)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .set_collider(ObjectId(id), w, h, sensor)
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "set_parent",
                lua.create_function(move |_, (id, parent): (u64, Option<u64>)| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .set_parent(ObjectId(id), parent.map(ObjectId))
                        .map_err(mlua::Error::external)
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "despawn",
                lua.create_function(move |_, id: u64| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .despawn(ObjectId(id));
                    Ok(())
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "deal_damage_from",
                lua.create_function(
                    move |_, (source, target, amount, kind): (u64, u64, f32, Option<String>)| {
                        commands
                            .lock()
                            .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                            .deal_damage_from(ObjectId(source), ObjectId(target), amount, kind)
                            .map_err(mlua::Error::external)
                    },
                )?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set("equip_armor", lua.create_function(move |_, (id, key, durability): (u64, String, f32)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .equip_armor(ObjectId(id), key, durability).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("remove_armor", lua.create_function(move |_, id: u64| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?.remove_armor(ObjectId(id));
                Ok(())
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("set_sprite_visible", lua.create_function(move |_, (id, name, visible): (u64, String, bool)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .set_sprite_visible(ObjectId(id), name, visible).map_err(mlua::Error::external)
            })?)?;
            // Auto-attacks and projectile spawning share the same validated command API.
            let commands = Arc::clone(&queue);
            engine.set(
                "configure_weapon",
                lua.create_function(
                    move |_,
                          (id, range, interval, speed, radius, lifetime, kind): (
                        u64,
                        f32,
                        f32,
                        f32,
                        f32,
                        f32,
                        Option<String>,
                    )| {
                        commands
                            .lock()
                            .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                            .configure_weapon(
                                ObjectId(id),
                                WeaponSpec {
                                    range,
                                    interval_seconds: interval,
                                    projectile_speed: speed,
                                    projectile_radius: radius,
                                    projectile_lifetime: lifetime,
                                    damage_kind: kind,
                                },
                            )
                            .map_err(mlua::Error::external)
                    },
                )?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "remove_weapon",
                lua.create_function(move |_, id: u64| {
                    commands
                        .lock()
                        .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                        .remove_weapon(ObjectId(id));
                    Ok(())
                })?,
            )?;
            let commands = Arc::clone(&queue);
            engine.set(
                "fire_projectile",
                lua.create_function(
                    move |_,
                          (id, dx, dy, damage, speed, radius, lifetime, kind): (
                        u64,
                        f32,
                        f32,
                        f32,
                        f32,
                        f32,
                        f32,
                        Option<String>,
                    )| {
                        commands
                            .lock()
                            .map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                            .fire_projectile(
                                ObjectId(id),
                                dx,
                                dy,
                                damage,
                                speed,
                                radius,
                                lifetime,
                                kind,
                            )
                            .map_err(mlua::Error::external)
                    },
                )?,
            )?;
            // Scene commands use the same ordered queue and callback rollback as entity commands.
            let commands = Arc::clone(&queue);
            engine.set("scene_pause", lua.create_function(move |_, paused: bool| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::Pause(paused)).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_finish", lua.create_function(move |_, victory: bool| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::Finish { victory }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_set_flag", lua.create_function(move |_, (key, value): (String, bool)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::SetFlag { key, value }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_define_resource", lua.create_function(move |_, (key, initial, capacity): (String, u64, u64)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::DefineResource { key, initial, capacity }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_credit", lua.create_function(move |_, (key, amount): (String, u64)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::CreditResource { key, amount }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_spend", lua.create_function(move |_, (key, amount): (String, u64)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::SpendResource { key, amount }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_start_timer", lua.create_function(move |_, (key, seconds, repeat): (String, f64, bool)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::StartTimer { key, seconds, repeat }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_cancel_timer", lua.create_function(move |_, key: String| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::CancelTimer { key }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_pause_timer", lua.create_function(move |_, (key, paused): (String, bool)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::PauseTimer { key, paused }).map_err(mlua::Error::external)
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("scene_restart_timer", lua.create_function(move |_, key: String| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?
                    .scene(SceneCommand::RestartTimer { key }).map_err(mlua::Error::external)
            })?)?;
            // Placement commands use the same deferred queue as scene commands.
            let commands = Arc::clone(&queue);
            engine.set("placement_configure", lua.create_function(move |_, (cols, rows, left, top, w, h): (i32, i32, f32, f32, f32, f32)| {
                let layout = GridLayout::new(cols, rows, left, top, w, h).map_err(mlua::Error::external)?;
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?.placement(PlacementCommand::Configure(layout));
                Ok(())
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("placement_add_layer", lua.create_function(move |_, layer: String| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?.placement(PlacementCommand::AddLayer(layer));
                Ok(())
            })?)?;
            let commands = Arc::clone(&queue);
            engine.set("placement_block", lua.create_function(move |_, (layer, column, row, blocked): (String, i32, i32, bool)| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?.placement(PlacementCommand::Block { layer, cell: GridPosition { column, row }, blocked });
                Ok(())
            })?)?;
            for (name, relocate) in [("placement_place", false), ("placement_relocate", true)] {
                let commands = Arc::clone(&queue);
                engine.set(name, lua.create_function(move |_, (id, layer, column, row, width, height): (u64, String, i32, i32, i32, i32)| {
                    let object = ObjectId(id);
                    let footprint = Footprint { anchor: GridPosition { column, row }, width, height };
                    let command = if relocate { PlacementCommand::Relocate { object, layer, footprint } }
                        else { PlacementCommand::Place { object, layer, footprint } };
                    commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?.placement(command);
                    Ok(())
                })?)?;
            }
            let commands = Arc::clone(&queue);
            engine.set("placement_remove", lua.create_function(move |_, id: u64| {
                commands.lock().map_err(|_| mlua::Error::runtime("mutex poisoned"))?.placement(PlacementCommand::Remove { object: ObjectId(id) });
                Ok(())
            })?)?;
            project_api::install(&lua, &engine, &queue, &project_snapshot)?;
            lua.globals().set("engine", engine)?;
        }
        Ok(Self { lua, queue, project_snapshot })
    }
    /// Load an object TOML and its optional Lua behavior from one project root.
    /// Files are resolved inside the canonical root, preventing path traversal.
    /// The Lua file must `return function(object_id) ... end` and that factory
    /// must produce a callbacks table for each newly spawned object.
    ///
    /// The definition is registered only after the Lua factory compiled.
    /// A duplicate definition ID is an error, just like `add_toml`.
    pub fn load_project_definition(
        &self,
        game: &mut Game,
        project_root: &Path,
        definition_path: &Path,
    ) -> Result<usize, GameError> {
        let root = project_root.canonicalize().map_err(|e| {
            GameError::InvalidContent(format!("project root {}: {e}", project_root.display()))
        })?;
        let definition_file = project_file(&root, definition_path)?;
        let definition_source = read_project_text(&definition_file)?;
        let definition: crate::content::Definition = toml::from_str(&definition_source)
            .map_err(|e| GameError::InvalidContent(format!("{}: {e}", definition_file.display())))?;

        // Stage compilation and Lua evaluation before mutating the registry.
        let factory = if let Some(path) = definition.script.as_deref() {
            let script_file = project_file(&root, Path::new(path))?;
            let script_source = read_project_script(&script_file)?;
            let factory: Function = self.lua.load(script_source.as_slice())
                .set_name(script_file.to_string_lossy().as_ref())
                .eval().map_err(|e| GameError::Script(format!("{}: {e}", script_file.display())))?;
            Some(factory)
        } else {
            None
        };
        let index = game.definitions.add_toml(&definition_source)?;
        if let Some(factory) = factory {
            self.register_factory(&definition.id, factory)?;
        }
        Ok(index)
    }

    /// Compose reusable components into one lifecycle factory. Each factory is
    /// called with a fresh parameter table for each spawned object.
    pub(crate) fn register_components(&self, id: &str, root: &Path,
        specs: &[crate::creator::ComponentSpec]) -> Result<(), GameError> {
        fn value(lua: &Lua, v: &toml::Value) -> LuaResult<mlua::Value> {
            use toml::Value as T;
            Ok(match v {
                T::String(s) => mlua::Value::String(lua.create_string(s.as_bytes())?),
                T::Integer(n) => mlua::Value::Integer(*n), T::Float(n) => mlua::Value::Number(*n),
                T::Boolean(b) => mlua::Value::Boolean(*b),
                T::Array(a) => { let t = lua.create_table()?; for (i, v) in a.iter().enumerate() { t.set(i+1, value(lua, v)?)?; } mlua::Value::Table(t) },
                T::Table(m) => { let t = lua.create_table()?; for (k, v) in m { t.set(k.as_str(), value(lua, v)?)?; } mlua::Value::Table(t) },
                T::Datetime(d) => mlua::Value::String(lua.create_string(d.to_string().as_bytes())?),
            })
        }
        let convert = |e: mlua::Error| GameError::Script(e.to_string());
        let mut factories = Vec::new();
        for spec in specs {
            let file = project_file(root, &spec.path)?;
            let source = read_project_script(&file)?;
            let factory: Function = self.lua.load(source.as_slice()).set_name(file.to_string_lossy().as_ref()).eval().map_err(convert)?;
            factories.push((factory, toml::Value::Table(spec.params.clone())));
        }
        if factories.is_empty() { return Ok(()); }
        let factory = self.lua.create_function(move |lua, id: u64| {
            let mut instances = Vec::new();
            for (factory, params) in &factories {
                let callbacks: Table = factory.call((id, value(lua, params)?))?;
                instances.push(callbacks);
            }
            let result = lua.create_table()?;
            let mut has_hooks = false;
            for name in ["on_spawn", "on_update", "on_death", "on_despawn", "on_animation", "on_interaction"] {
                let mut hooks = Vec::<Function>::new();
                for instance in &instances {
                    if let Some(hook) = instance.get::<Option<Function>>(name)? { hooks.push(hook); }
                }
                if !hooks.is_empty() {
                    has_hooks = true;
                    result.set(name, lua.create_function(move |_, ctx: Table| {
                        for hook in &hooks { hook.call::<()>(ctx.clone())?; } Ok(())
                    })?)?;
                }
            }
            // Permit data-only/no-op Lua modules without changing the old binding API.
            if !has_hooks { result.set("on_update", lua.create_function(|_, _: Table| Ok(()))?)?; }
            Ok(result)
        }).map_err(convert)?;
        self.register_factory(id, factory)
    }

    /// Attach a project-local Lua factory to an already registered definition.
    /// Useful when the host loads definitions through its existing registry.
    pub fn register_project_script(
        &self,
        definition_id: &str,
        project_root: &Path,
        script_path: &Path,
    ) -> Result<(), GameError> {
        if definition_id.is_empty() {
            return Err(GameError::InvalidContent("empty definition ID".into()));
        }
        let root = project_root.canonicalize().map_err(|e| {
            GameError::InvalidContent(format!("project root {}: {e}", project_root.display()))
        })?;
        let file = project_file(&root, script_path)?;
        let source = read_project_script(&file)?;
        let factory: Function = self.lua.load(source.as_slice())
            .set_name(file.to_string_lossy().as_ref())
            .eval().map_err(|e| GameError::Script(format!("{}: {e}", file.display())))?;
        self.register_factory(definition_id, factory)
    }

    fn register_factory(&self, definition_id: &str, factory: Function) -> Result<(), GameError> {
        let engine: Table = self.lua.globals().get("engine")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let factories: Table = engine.get("_script_factories")
            .map_err(|e| GameError::Script(e.to_string()))?;
        factories.set(definition_id, factory)
            .map_err(|e| GameError::Script(e.to_string()))
    }

    /// Auto-attach a fresh behavior instance for each Spawned event.
    /// Manually bound behaviors take priority over project defaults.
    pub fn auto_bind_spawned(&self, spawned: &[(ObjectId, String)]) -> Result<(), GameError> {
        let engine: Table = self.lua.globals().get("engine")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let factories: Table = engine.get("_script_factories")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let behaviors: Table = engine.get("_behaviors")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let bind: Function = engine.get("bind_behavior")
            .map_err(|e| GameError::Script(e.to_string()))?;
        for (id, definition_id) in spawned {
            if behaviors.get::<Option<Table>>(id.0)
                .map_err(|e| GameError::Script(e.to_string()))?.is_some() {
                continue;
            }
            let Some(factory) = factories.get::<Option<Function>>(definition_id.as_str())
                .map_err(|e| GameError::Script(e.to_string()))? else {
                continue;
            };
            let callbacks: Table = factory.call(id.0).map_err(|e| {
                GameError::Script(format!("script factory {definition_id} (object {}): {e}", id.0))
            })?;
            bind.call::<()>((id.0, callbacks)).map_err(|e| {
                GameError::Script(format!("script bind {definition_id} (object {}): {e}", id.0))
            })?;
        }
        Ok(())
    }

    /// Recover from a failed Lua callback without discarding commands enqueued
    /// by earlier successful callbacks. This is an ECS-command rollback only:
    /// arbitrary Lua-side mutations are not transactional.
    fn isolated_call<F>(&self, call: F) -> Result<Result<(), String>, GameError>
    where
        F: FnOnce() -> LuaResult<()>,
    {
        let preceding = self.take_commands()?;
        let result = call().map_err(|error| error.to_string());
        let issued = self.take_commands()?;
        let mut queue = self.queue.lock()
            .map_err(|_| GameError::Script("Lua command queue poisoned".into()))?;
        for command in preceding {
            queue.push(command);
        }
        if result.is_ok() {
            for command in issued {
                queue.push(command);
            }
        }
        Ok(result)
    }

    /// Bind scripted entities independently. A broken factory cannot prevent
    /// other objects in the same event batch from initializing.
    pub fn auto_bind_spawned_diagnostic(
        &self,
        spawned: &[(ObjectId, String)],
    ) -> Result<Vec<RuntimeFault>, GameError> {
        let engine: Table = self.lua.globals().get("engine")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let factories: Table = engine.get("_script_factories")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let behaviors: Table = engine.get("_behaviors")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let bind: Function = engine.get("bind_behavior")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let mut faults = Vec::new();
        for (object, definition_id) in spawned {
            if behaviors.get::<Option<Table>>(object.0)
                .map_err(|e| GameError::Script(e.to_string()))?.is_some() {
                continue;
            }
            let Some(factory) = factories.get::<Option<Function>>(definition_id.as_str())
                .map_err(|e| GameError::Script(e.to_string()))? else {
                continue;
            };
            let result = self.isolated_call(|| {
                let callbacks: Table = factory.call(object.0)?;
                bind.call::<()>((object.0, callbacks))
            })?;
            if let Err(message) = result {
                // Do not retain a partial behavior if bind failed.
                behaviors.set(object.0, mlua::Value::Nil)
                    .map_err(|e| GameError::Script(e.to_string()))?;
                faults.push(RuntimeFault {
                    scope: "factory".into(),
                    object: Some(*object),
                    callback: definition_id.clone(),
                    message,
                });
            }
        }
        Ok(faults)
    }

    /// Dispatch global listeners in registration order. A listener throwing
    /// an error is removed, not retried on the next tick. Remaining listeners
    /// and later events still run. Each callback has its own command checkpoint.
    pub fn dispatch_events_diagnostic(
        &self,
        events: &[GameEvent],
        tick: u64,
    ) -> Result<Vec<RuntimeFault>, GameError> {
        let engine: Table = self.lua.globals().get("engine")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let handlers: Table = engine.get("_handlers")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let mut faults = Vec::new();
        for event in events {
            let event_label = event_name(event);
            let Some(callbacks) = handlers.get::<Option<Table>>(event_label)
                .map_err(|e| GameError::Script(e.to_string()))? else {
                continue;
            };
            let payload = event_payload(&self.lua, event, tick)
                .map_err(|e| GameError::Script(e.to_string()))?;
            let mut index = 1;
            while index <= callbacks.raw_len() {
                let callback: Function = callbacks.raw_get(index)
                    .map_err(|e| GameError::Script(e.to_string()))?;
                let result = self.isolated_call(|| callback.call::<()>(payload.clone()))?;
                if let Err(message) = result {
                    // Preserve dense callback indices: replace the failing
                    // listener with an inert function, avoiding Lua array holes.
                    let disabled = self.lua.create_function(|_, ()| Ok(()))
                        .map_err(|e| GameError::Script(e.to_string()))?;
                    callbacks.raw_set(index, disabled)
                        .map_err(|e| GameError::Script(e.to_string()))?;
                    faults.push(RuntimeFault {
                        scope: "global_event".into(),
                        object: None,
                        callback: format!("{event_label}[{index}]"),
                        message,
                    });
                }
                index += 1;
            }
        }
        Ok(faults)
    }

    /// Publish a detached scene snapshot for Lua. Mutating the table never changes Rust state.
    /// The Game dispatch paths refresh it before callbacks; hosts may refresh before run().
    pub fn sync_scene(&self, game: &Game) -> Result<(), GameError> {
        *self.project_snapshot.lock().map_err(|_| GameError::Script("project state mutex poisoned".into()))? = game.script_state().clone();
        let result = (|| -> LuaResult<()> {
            let scene = game.scene();
            let snapshot = self.lua.create_table()?;
            snapshot.set("id", scene.id())?;
            snapshot.set("status", scene.status().as_str())?;
            snapshot.set("ticks", scene.ticks())?;
            snapshot.set("tick_hz", scene.tick_hz())?;
            snapshot.set("elapsed_seconds", scene.elapsed_seconds())?;
            snapshot.set("pending_spawns", game.level_pending_spawns())?;
            let flags = self.lua.create_table()?;
            for (key, value) in scene.flags() { flags.set(key.as_str(), *value)?; }
            snapshot.set("flags", flags)?;
            let resources = self.lua.create_table()?;
            for (key, value) in scene.resources().iter() {
                let entry = self.lua.create_table()?;
                entry.set("amount", value.amount)?;
                entry.set("capacity", value.capacity)?;
                resources.set(key, entry)?;
            }
            snapshot.set("resources", resources)?;
            let timers = self.lua.create_table()?;
            for (key, value) in scene.timers().iter() {
                let entry = self.lua.create_table()?;
                entry.set("remaining", value.remaining)?;
                entry.set("period", value.period)?;
                entry.set("paused", value.paused)?;
                entry.set("repeat", value.mode == crate::timers::TimerMode::Repeat)?;
                timers.set(key, entry)?;
            }
            snapshot.set("timers", timers)?;
            // The placement snapshot is detached, just like resources and timers.
            if let Some(grid) = game.placement_grid() {
                let view = self.lua.create_table()?;
                let layout = grid.layout();
                view.set("columns", layout.columns())?; view.set("rows", layout.rows())?;
                view.set("left", layout.left())?; view.set("top", layout.top())?;
                view.set("cell_width", layout.cell_width())?; view.set("cell_height", layout.cell_height())?;
                let layers = self.lua.create_table()?;
                for layer in grid.layers() {
                    let blocked = self.lua.create_table()?;
                    for (index, cell) in grid.blocked_cells(layer).map_err(mlua::Error::external)?.enumerate() {
                        let entry = self.lua.create_table()?;
                        entry.set("column", cell.column)?; entry.set("row", cell.row)?;
                        blocked.set(index+1, entry)?;
                    }
                    let entry = self.lua.create_table()?;
                    entry.set("blocked", blocked)?;
                    layers.set(layer, entry)?;
                }
                view.set("layers", layers)?;
                let placements = self.lua.create_table()?;
                for p in grid.iter() {
                    let entry = self.lua.create_table()?;
                    entry.set("layer", p.layer.as_str())?;
                    entry.set("column", p.footprint.anchor.column)?; entry.set("row", p.footprint.anchor.row)?;
                    entry.set("width", p.footprint.width)?; entry.set("height", p.footprint.height)?;
                    placements.set(p.object.0, entry)?;
                }
                view.set("objects", placements)?;
                snapshot.set("placement", view)?;
            }
            let engine: Table = self.lua.globals().get("engine")?;
            engine.set("scene_state", snapshot)?;
            // Read-only object view for reusable combat scripts. Only actors with
            // an explicitly configured targeting profile perform a target query.
            let objects = self.lua.create_table()?;
            for object in game.object_snapshots() {
                if object.projectile { continue; }
                let id = object.id;
                let entry = self.lua.create_table()?;
                let alive = object.lifecycle == crate::LifecycleState::Active;
                entry.set("alive", alive)?;
                entry.set("definition", game.definition_id_of(id))?;
                entry.set("faction", object.faction.as_deref())?;
                entry.set("health", object.health)?;
                entry.set("max_health", object.max_health)?;
                if let Some(p) = object.position { entry.set("x", p.x)?; entry.set("y", p.y)?; }
                entry.set("damage", game.attack_damage(id))?;
                // Detached protective equipment data for reusable appearance components.
                if let Some(armor) = game.armor(id) {
                    let view = self.lua.create_table()?;
                    view.set("key", armor.key.as_str())?;
                    view.set("current", armor.current)?;
                    view.set("max", armor.max)?;
                    entry.set("armor", view)?;
                }
                entry.set("animation_state", game.logical_animation_state(id))?;
                if let Some((frame, playing, _, _)) = game.animation_state(id) {
                    entry.set("frame", frame)?; entry.set("playing", playing)?;
                }
                if alive {
                    if let Some(profile) = game.targeting_profile(id) {
                        let targets = game.query_targets(id, profile).map_err(mlua::Error::external)?;
                        entry.set("target", targets.first().map(|id| id.0))?;
                    }
                }
                objects.set(id.0, entry)?;
            }
            engine.set("object_state", objects)?;
            Ok(())
        })();
        result.map_err(|e| GameError::Script(e.to_string()))
    }

    /// Host-controlled scene transition: discard old object bindings and queued commands.
    /// Global listeners and definition factories are retained; use a fresh VM for a full reset.
    pub fn reset_scene_bindings(&self) -> Result<(), GameError> {
        self.clear_commands()?;
        self.project_snapshot.lock().map_err(|_| GameError::Script("project state mutex poisoned".into()))?.clear();
        let result = (|| -> LuaResult<()> {
            let engine: Table = self.lua.globals().get("engine")?;
            // bind_behavior/unbind_behavior closures retain the original table; clear in place.
            let behaviors: Table = engine.get("_behaviors")?;
            behaviors.clear()?;
            engine.set("scene_state", mlua::Value::Nil)?;
            engine.set("object_state", mlua::Value::Nil)?;
            Ok(())
        })();
        result.map_err(|e| GameError::Script(e.to_string()))
    }

    /// Recreate factory bindings for an already restored world, without dispatching
    /// synthetic spawn events. Factories must only construct callbacks, not issue commands.
    /// Use a fresh VM with the project's scripts registered for a clean restore.
    pub fn rebind_restored_behaviors(&self, game: &Game) -> Result<(), GameError> {
        self.reset_scene_bindings()?;
        self.sync_scene(game)?;
        let result = self.auto_bind_spawned(&game.authored_objects());
        let queued = self.take_commands()?;
        if result.is_err() || !queued.is_empty() {
            self.reset_scene_bindings()?;
            result?;
            return Err(GameError::Script("restore factory must not enqueue commands".into()));
        }
        Ok(())
    }

    pub fn run(&self, source: &str) -> Result<(), GameError> {
        self.lua
            .load(source)
            .exec()
            .map_err(|e| GameError::Script(e.to_string()))
    }
    /// Take one immutable event snapshot and invoke subscriptions in registration order.
    /// Evaluate a named Lua predicate against read-only target snapshots.
    /// The Lua callback receives a table: id, x, y, health, distance_squared,
    /// forward. A failed callback aborts the query and reports a script error.
    /// No world mutation or Lua callback occurs inside an ECS iteration.
    pub fn query_targets_with_lua(
        &self,
        game: &Game,
        source: ObjectId,
        profile: &TargetingProfile,
        predicate_name: &str,
    ) -> Result<Vec<ObjectId>, GameError> {
        let candidates = game.query_target_candidates_with(source, profile, |_| true)?;
        self.filter_target_candidates(&candidates, predicate_name)
    }

    // Reuse the already ranked, built-in filtered candidates in automatic combat.
    pub(crate) fn filter_target_candidates(&self, candidates: &[TargetCandidate], predicate_name: &str)
        -> Result<Vec<ObjectId>, GameError> {
        let callback: Function = self.lua.globals().get(predicate_name)
            .map_err(|e| GameError::Script(e.to_string()))?;
        let mut result = Vec::new();
        for candidate in candidates {
            let entry = self
                .lua
                .create_table()
                .map_err(|e| GameError::Script(e.to_string()))?;
            entry
                .set("id", candidate.id.0)
                .map_err(|e| GameError::Script(e.to_string()))?;
            for (field, value) in [
                ("x", candidate.position.0 as f64),
                ("y", candidate.position.1 as f64),
                ("health", candidate.health as f64),
                ("distance_squared", candidate.distance_squared as f64),
                ("forward", candidate.forward as f64),
            ] {
                entry
                    .set(field, value)
                    .map_err(|e| GameError::Script(e.to_string()))?;
            }
            let accepted: bool = callback.call(entry).map_err(|e| {
                GameError::Script(format!("target predicate {predicate_name}: {e}"))
            })?;
            if accepted {
                result.push(candidate.id);
            }
        }
        Ok(result)
    }

    /// Callbacks enqueue commands and cannot mutate Bevy World directly.
    pub fn dispatch_events(&self, events: &[GameEvent], tick: u64) -> Result<(), GameError> {
        let engine: Table = self
            .lua
            .globals()
            .get("engine")
            .map_err(|err| GameError::Script(err.to_string()))?;
        let handlers: Table = engine
            .get("_handlers")
            .map_err(|err| GameError::Script(err.to_string()))?;
        for event in events {
            let name = event_name(event);
            let callbacks: Option<Table> = handlers
                .get(name)
                .map_err(|err| GameError::Script(err.to_string()))?;
            let Some(callbacks) = callbacks else {
                continue;
            };
            let payload = event_payload(&self.lua, event, tick)
                .map_err(|err| GameError::Script(err.to_string()))?;
            for function in callbacks.sequence_values::<Function>() {
                let function = function.map_err(|err| GameError::Script(err.to_string()))?;
                function
                    .call::<()>(payload.clone())
                    .map_err(|err| GameError::Script(format!("{name}: {err}")))?;
            }
        }
        Ok(())
    }

    /// Invoke per-object Lua lifecycle hooks at a safe, deterministic boundary.
    /// Events are delivered in their original order, then on_update is called in
    /// ascending ObjectId order for active objects supplied by Game (not dead actors).
    /// Callbacks only enqueue commands; ECS mutation happens after dispatch.
    pub fn dispatch_entity_behaviors(
        &self,
        events: &[GameEvent],
        active_objects: &[ObjectId],
        tick: u64,
        dt: f32,
    ) -> Result<(), GameError> {
        let engine: Table = self
            .lua
            .globals()
            .get("engine")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let behaviors: Table = engine
            .get("_behaviors")
            .map_err(|e| GameError::Script(e.to_string()))?;

        for event in events {
            let (id, callback_name) = match event {
                GameEvent::Spawned(id) => (*id, "on_spawn"),
                GameEvent::Died(id) => (*id, "on_death"),
                GameEvent::Despawned(id) => (*id, "on_despawn"),
                GameEvent::AnimationSignal { object, .. } => (*object, "on_animation"),
                GameEvent::Interaction { target, .. } => (*target, "on_interaction"),
                _ => continue,
            };
            self.call_entity_hook(&behaviors, id, callback_name, tick, dt, Some(event))?;
            if callback_name == "on_despawn" {
                behaviors
                    .set(id.0, mlua::Value::Nil)
                    .map_err(|e| GameError::Script(e.to_string()))?;
            }
        }

        let mut objects = active_objects.to_vec();
        objects.sort_by_key(|id| id.0);
        objects.dedup();
        for id in objects {
            self.call_entity_hook(&behaviors, id, "on_update", tick, dt, None)?;
        }
        Ok(())
    }

    fn call_entity_hook(
        &self,
        behaviors: &Table,
        object: ObjectId,
        callback_name: &str,
        tick: u64,
        dt: f32,
        event: Option<&GameEvent>,
    ) -> Result<(), GameError> {
        let behavior: Option<Table> = behaviors
            .get(object.0)
            .map_err(|e| GameError::Script(e.to_string()))?;
        let Some(behavior) = behavior else {
            return Ok(());
        };
        let callback: Option<Function> = behavior
            .get(callback_name)
            .map_err(|e| GameError::Script(e.to_string()))?;
        let Some(callback) = callback else {
            return Ok(());
        };
        let context = match event {
            Some(event) => event_payload(&self.lua, event, tick),
            None => self.lua.create_table(),
        }.map_err(|e| GameError::Script(e.to_string()))?;
        context
            .set("id", object.0)
            .and_then(|()| context.set("tick", tick))
            .and_then(|()| context.set("dt", dt))
            .map_err(|e| GameError::Script(e.to_string()))?;
        callback
            .call::<()>(context)
            .map_err(|e| GameError::Script(format!("behavior {}.{}: {e}", object.0, callback_name)))
    }

    /// Resilient lifecycle dispatch: one failing entity behavior does not stop
    /// callbacks for other entities. The failing behavior is quarantined by
    /// detaching it, while its Lua-issued commands are rolled back.
    ///
    /// Global event subscriptions and factory initialization remain strict;
    /// they are handled by the caller before entering this method.
    pub fn dispatch_entity_behaviors_resilient(
        &self,
        events: &[GameEvent],
        active_objects: &[ObjectId],
        tick: u64,
        dt: f32,
    ) -> Result<Vec<ScriptFault>, GameError> {
        let engine: Table = self.lua.globals().get("engine")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let behaviors: Table = engine.get("_behaviors")
            .map_err(|e| GameError::Script(e.to_string()))?;
        let mut faults = Vec::new();

        for event in events {
            let (id, hook) = match event {
                GameEvent::Spawned(id) => (*id, "on_spawn"),
                GameEvent::Died(id) => (*id, "on_death"),
                GameEvent::Despawned(id) => (*id, "on_despawn"),
                GameEvent::AnimationSignal { object, .. } => (*object, "on_animation"),
                GameEvent::Interaction { target, .. } => (*target, "on_interaction"),
                _ => continue,
            };
            self.call_entity_hook_resilient(&behaviors, id, hook, tick, dt, Some(event), &mut faults)?;
            if hook == "on_despawn" {
                behaviors.set(id.0, mlua::Value::Nil)
                    .map_err(|e| GameError::Script(e.to_string()))?;
            }
        }

        let mut objects = active_objects.to_vec();
        objects.sort_by_key(|id| id.0);
        objects.dedup();
        for id in objects {
            self.call_entity_hook_resilient(&behaviors, id, "on_update", tick, dt, None, &mut faults)?;
        }
        Ok(faults)
    }

    fn call_entity_hook_resilient(
        &self,
        behaviors: &Table,
        object: ObjectId,
        hook: &str,
        tick: u64,
        dt: f32,
        event: Option<&GameEvent>,
        faults: &mut Vec<ScriptFault>,
    ) -> Result<(), GameError> {
        // Preserve commands from successful earlier callbacks before invoking
        // the next hook. On failure discard only that hook's commands.
        let preceding = self.take_commands()?;
        let result = self.call_entity_hook(behaviors, object, hook, tick, dt, event);
        let newly_queued = self.take_commands()?;
        let failed = result.err();
        let mut commands = self.queue.lock()
            .map_err(|_| GameError::Script("Lua command queue poisoned".into()))?;
        for command in preceding {
            commands.push(command);
        }
        if let Some(error) = failed {
            // A faulty behavior cannot run again on later ticks.
            behaviors.set(object.0, mlua::Value::Nil)
                .map_err(|e| GameError::Script(e.to_string()))?;
            faults.push(ScriptFault {
                object,
                hook: hook.to_owned(),
                message: error.to_string(),
            });
        } else {
            for command in newly_queued {
                commands.push(command);
            }
        }
        Ok(())
    }

    /// Drop queued effects when a callback fails (no partial apply to ECS).
    pub fn clear_commands(&self) -> Result<(), GameError> {
        self.take_commands().map(|_| ())
    }

    pub fn take_commands(&self) -> Result<Vec<GameCommand>, GameError> {
        self.queue
            .lock()
            .map(|mut api| api.take_commands())
            .map_err(|_| GameError::Script("Lua command queue poisoned".into()))
    }
}

/// Resolve only paths internal to the configured project directory.
pub(crate) fn project_file(root: &Path, relative: &Path) -> Result<PathBuf, GameError> {
    if relative.is_absolute() || relative.as_os_str().is_empty()
        || relative.components().any(|part| !matches!(part, std::path::Component::Normal(_))) {
        return Err(GameError::InvalidContent(format!(
            "project path must be relative and contain no traversal: {}", relative.display()
        )));
    }
    let file = root.join(relative).canonicalize().map_err(|e| {
        GameError::InvalidContent(format!("project file {}: {e}", relative.display()))
    })?;
    if !file.starts_with(root) || !file.is_file() {
        return Err(GameError::InvalidContent(format!(
            "project file outside root or not a regular file: {}", relative.display()
        )));
    }
    Ok(file)
}

/// Source and compiler-produced Lua 5.4 chunks share the same registration path.
fn read_project_script(path: &Path) -> Result<Vec<u8>, GameError> {
    let size = fs::metadata(path).map_err(|e| GameError::InvalidContent(e.to_string()))?.len();
    if size > 1024 * 1024 { return Err(GameError::InvalidContent("script exceeds 1 MiB".into())); }
    fs::read(path).map_err(|e| GameError::InvalidContent(format!("{}: {e}", path.display())))
}

/// Keep project scripts bounded; oversized files are rejected before loading.
pub(crate) fn read_project_text(path: &Path) -> Result<String, GameError> {
    const LIMIT: u64 = 1024 * 1024;
    let size = fs::metadata(path)
        .map_err(|e| GameError::InvalidContent(format!("{}: {e}", path.display())))?.len();
    if size > LIMIT {
        return Err(GameError::InvalidContent(format!("{} exceeds 1 MiB", path.display())));
    }
    fs::read_to_string(path)
        .map_err(|e| GameError::InvalidContent(format!("{}: {e}", path.display())))
}

/// Explicit event schema, shared by all callback dispatches.
fn event_name(event: &GameEvent) -> &'static str {
    match event {
        GameEvent::AnimationSignal { .. } => "animation_signal",
        GameEvent::Interaction { .. } => "interaction",
        GameEvent::SceneLoaded { .. } => "scene_loaded",
        GameEvent::SceneStatusChanged { .. } => "scene_status_changed",
        GameEvent::SceneTimerElapsed { .. } => "scene_timer_elapsed",
        GameEvent::Spawned(_) => "spawned",
        GameEvent::Despawned(_) => "despawned",
        GameEvent::ParentChanged { .. } => "parent_changed",
        GameEvent::Moved { .. } => "moved",
        GameEvent::CollisionEnter { .. } => "collision_enter",
        GameEvent::CollisionExit { .. } => "collision_exit",
        GameEvent::CollisionStay { .. } => "collision_stay",
        GameEvent::TriggerEnter { .. } => "trigger_enter",
        GameEvent::TriggerStay { .. } => "trigger_stay",
        GameEvent::TriggerExit { .. } => "trigger_exit",
        GameEvent::Damage { .. } => "damage",
        GameEvent::ArmorDamaged { .. } => "armor_damaged",
        GameEvent::ArmorBroken { .. } => "armor_broken",
        GameEvent::Died(_) => "died",
        GameEvent::AttackFired { .. } => "attack_fired",
        GameEvent::ProjectileHit { .. } => "projectile_hit",
        GameEvent::ProjectileExpired(_) => "projectile_expired",
        GameEvent::AbilityActivated { .. } => "ability_activated",
        GameEvent::StatusApplied { .. } => "status_applied",
        GameEvent::StatusTick { .. } => "status_tick",
        GameEvent::StatusExpired { .. } => "status_expired",
        GameEvent::StatusRemoved { .. } => "status_removed",
    }
}

fn is_known_event(name: &str) -> bool {
    matches!(
        name,
        "spawned"
            | "animation_signal"
            | "interaction"
            | "scene_loaded"
            | "scene_status_changed"
            | "scene_timer_elapsed"
            | "despawned"
            | "parent_changed"
            | "moved"
            | "collision_enter"
            | "collision_exit"
            | "collision_stay"
            | "trigger_enter"
            | "trigger_stay"
            | "trigger_exit"
            | "damage"
            | "armor_damaged"
            | "armor_broken"
            | "died"
            | "attack_fired"
            | "projectile_hit"
            | "projectile_expired"
            | "ability_activated"
            | "status_applied"
            | "status_tick"
            | "status_expired"
            | "status_removed"
    )
}

fn event_payload(lua: &Lua, event: &GameEvent, tick: u64) -> LuaResult<Table> {
    let table = lua.create_table()?;
    table.set("type", event_name(event))?;
    table.set("tick", tick)?;
    match event {
        GameEvent::AnimationSignal { object, name, payload, frame } => {
            table.set("object", object.0)?;
            table.set("name", name.as_str())?;
            table.set("payload", payload.as_str())?;
            table.set("frame", *frame)?;
        }
        GameEvent::Interaction { source, target, key, outcome } => {
            table.set("source", source.0)?;
            table.set("target", target.0)?;
            table.set("key", key.as_str())?;
            table.set("outcome", outcome.as_str())?;
            table.set("accepted", *outcome == crate::interactions::InteractionOutcome::Accepted)?;
        }
        GameEvent::SceneLoaded { scene } => table.set("scene", scene.as_str())?,
        GameEvent::SceneStatusChanged { scene, status } => {
            table.set("scene", scene.as_str())?;
            table.set("status", status.as_str())?;
        }
        GameEvent::SceneTimerElapsed { scene, key } => {
            table.set("scene", scene.as_str())?;
            table.set("key", key.as_str())?;
        }
        GameEvent::Spawned(id)
        | GameEvent::Despawned(id)
        | GameEvent::Died(id)
        | GameEvent::ProjectileExpired(id) => table.set("object", id.0)?,
        GameEvent::ParentChanged { child, parent } => {
            table.set("child", child.0)?;
            table.set("parent", parent.map(|id| id.0))?;
        }
        GameEvent::Moved { object, x, y } => {
            table.set("object", object.0)?;
            table.set("x", *x)?;
            table.set("y", *y)?;
        }
        GameEvent::CollisionEnter { first, second }
        | GameEvent::CollisionStay { first, second }
        | GameEvent::CollisionExit { first, second } => {
            table.set("first", first.0)?;
            table.set("second", second.0)?;
        }
        GameEvent::TriggerEnter { sensor, other }
        | GameEvent::TriggerStay { sensor, other }
        | GameEvent::TriggerExit { sensor, other } => {
            table.set("sensor", sensor.0)?;
            table.set("other", other.0)?;
        }
        GameEvent::Damage {
            source,
            target,
            amount,
        } => {
            table.set("source", source.map(|id| id.0))?;
            table.set("target", target.0)?;
            table.set("amount", *amount)?;
        }
        GameEvent::ArmorDamaged { source, target, key, amount, remaining, max } => {
            table.set("source", source.map(|id| id.0))?;
            table.set("target", target.0)?;
            table.set("key", key.as_str())?;
            table.set("amount", *amount)?;
            table.set("remaining", *remaining)?;
            table.set("max", *max)?;
        }
        GameEvent::ArmorBroken { source, target, key } => {
            table.set("source", source.map(|id| id.0))?;
            table.set("target", target.0)?;
            table.set("key", key.as_str())?;
        }
        GameEvent::AttackFired { source, target } => {
            table.set("source", source.0)?;
            table.set("target", target.0)?;
        }
        GameEvent::ProjectileHit { projectile, target } => {
            table.set("projectile", projectile.0)?;
            table.set("target", target.0)?;
        }
        GameEvent::AbilityActivated { object, key } => {
            table.set("object", object.0)?;
            table.set("key", key.as_str())?;
        }
        GameEvent::StatusApplied {
            target,
            source,
            key,
        } => {
            table.set("target", target.0)?;
            table.set("source", source.map(|id| id.0))?;
            table.set("key", key.as_str())?;
        }
        GameEvent::StatusTick {
            target,
            source,
            key,
            amount,
        } => {
            table.set("target", target.0)?;
            table.set("source", source.map(|id| id.0))?;
            table.set("key", key.as_str())?;
            table.set("amount", *amount)?;
        }
        GameEvent::StatusExpired { target, key } | GameEvent::StatusRemoved { target, key } => {
            table.set("target", target.0)?;
            table.set("key", key.as_str())?;
        }
    }
    Ok(table)
}
