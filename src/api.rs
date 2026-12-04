//! Public domain commands. Rust and Lua both produce this vocabulary.
use crate::{abilities::AbilitySpec, collision::CollisionFilter};
use crate::combat::{SineTrajectory, WeaponSpec};
use crate::movement::{Waypoint, WaypointPath};
use crate::targeting::TargetingProfile;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GameError {
    #[error("invalid content: {0}")]
    InvalidContent(String),
    #[error("unknown definition: {0}")]
    UnknownDefinition(String),
    #[error("invalid entity id: {0}")]
    UnknownEntity(u64),
    #[error("invalid command: {0}")]
    InvalidCommand(String),
    #[error("script error: {0}")]
    Script(String),
}

/// Not a Bevy Entity; no ECS storage details are exposed to modders.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ObjectId(pub u64);

#[derive(Clone, Debug)]
pub enum GameCommand {
    Scene(crate::scenes::SceneCommand),
    /// Deferred creation of an authored definition at world coordinates.
    Spawn { definition: String, x: f32, y: f32 },
    Interaction(crate::interactions::InteractionCommand),
    ScriptState(crate::script_state::ScriptStateCommand),
    Placement(crate::placement::PlacementCommand),
    EquipArmor { object: ObjectId, key: String, durability: f32 },
    RemoveArmor { object: ObjectId },
    SetSpriteVisible { object: ObjectId, name: String, visible: bool },
    ApplyPeriodicDamage {
        object: ObjectId,
        source: Option<ObjectId>,
        key: String,
        damage: f32,
        duration_seconds: f32,
        interval_seconds: f32,
        kind: Option<String>,
    },
    RemovePeriodicDamage {
        object: ObjectId,
        key: String,
    },
    ConfigureWeapon {
        object: ObjectId,
        spec: WeaponSpec,
    },
    RemoveWeapon {
        object: ObjectId,
    },
    ConfigureTargeting {
        object: ObjectId,
        profile: TargetingProfile,
    },
    RemoveTargeting {
        object: ObjectId,
    },
    /// Bind a named Lua function to the automatic target-filtering stage.
    SetLuaTargetPredicate {
        object: ObjectId,
        function_name: String,
    },
    ClearLuaTargetPredicate {
        object: ObjectId,
    },
    FireProjectile {
        object: ObjectId,
        direction_x: f32,
        direction_y: f32,
        damage: f32,
        speed: f32,
        radius: f32,
        lifetime: f32,
        kind: Option<String>,
    },
    ConfigureAbilitySpec { object: ObjectId, key: String, spec: AbilitySpec },
    SetAbilityEnabled { object: ObjectId, key: String, enabled: bool },
    RemoveAbility { object: ObjectId, key: String },
    DefineEntityResource { object: ObjectId, key: String, initial: u64, capacity: u64 },
    CreditEntityResource { object: ObjectId, key: String, amount: u64 },
    SetCollisionFilter { object: ObjectId, filter: CollisionFilter },
    RemoveCollider { object: ObjectId },
    ConfigureAbility {
        object: ObjectId,
        key: String,
        cooldown_seconds: f32,
    },
    ActivateAbility {
        object: ObjectId,
        key: String,
    },
    SetDamage {
        object: ObjectId,
        value: f32,
    },
    SetAnimationState { object: ObjectId, state: String, looping: bool },
    PlayAnimation {
        object: ObjectId,
        label: String,
        looping: bool,
    },
    /// Adjust body health directly, without armor or damage resistance.
    AdjustHealth { object: ObjectId, delta: f32 },
    DealDamage {
        target: ObjectId,
        amount: f32,
    },
    DealTypedDamage {
        target: ObjectId,
        amount: f32,
        kind: String,
    },
    SetLevel {
        object: ObjectId,
        level: u32,
    },
    SetMint {
        object: ObjectId,
        active: bool,
    },
    SetResistance {
        object: ObjectId,
        kind: String,
        percent: f32,
    },
    ApplySpeedEffect {
        object: ObjectId,
        key: String,
        multiplier: f32,
        seconds: f32,
    },
    RemoveSpeedEffect {
        object: ObjectId,
        key: String,
    },
    SetFaction {
        object: ObjectId,
        faction: String,
    },
    SetPath {
        object: ObjectId,
        points: Vec<Waypoint>,
        looped: bool,
    },
    ClearPath {
        object: ObjectId,
    },
    SetProjectileSine {
        object: ObjectId,
        amplitude: f32,
        angular_frequency: f32,
        phase: f32,
    },
    ClearProjectileTrajectory {
        object: ObjectId,
    },
    SetPosition { object: ObjectId, x: f32, y: f32 },
    SetDirection {
        object: ObjectId,
        x: f32,
        y: f32,
    },
    SetCollider {
        object: ObjectId,
        half_width: f32,
        half_height: f32,
        sensor: bool,
    },
    SetParent {
        object: ObjectId,
        parent: Option<ObjectId>,
    },
    Despawn {
        object: ObjectId,
    },
    DealDamageFrom {
        object: ObjectId,
        target: ObjectId,
        amount: f32,
        kind: Option<String>,
    },
}
impl GameCommand {
    /// Scene-scoped commands and interaction requests have no preflight target;
    /// legacy object() returns the reserved zero ID for them.
    pub fn target_object(&self) -> Option<ObjectId> {
        match self {
            Self::Scene(_) | Self::Spawn { .. } => None,
            Self::Interaction(command) => command.target_object(),
            Self::ScriptState(command) => command.target_object(),
            Self::Placement(command) => command.target_object(),
            _ => Some(self.object()),
        }
    }
    pub fn object(&self) -> ObjectId {
        match self {
            Self::Scene(_) | Self::Spawn { .. } => ObjectId(0),
            Self::Interaction(command) => command.target_object().unwrap_or(ObjectId(0)),
            Self::ScriptState(command) => command.target_object().unwrap_or(ObjectId(0)),
            Self::Placement(command) => command.target_object().unwrap_or(ObjectId(0)),
            Self::EquipArmor { object, .. } | Self::RemoveArmor { object } | Self::SetSpriteVisible { object, .. }
            | Self::ApplyPeriodicDamage { object, .. }
            | Self::RemovePeriodicDamage { object, .. }
            | Self::ConfigureAbilitySpec { object, .. }
            | Self::SetAbilityEnabled { object, .. }
            | Self::RemoveAbility { object, .. }
            | Self::DefineEntityResource { object, .. }
            | Self::CreditEntityResource { object, .. }
            | Self::SetCollisionFilter { object, .. }
            | Self::RemoveCollider { object }
            | Self::ConfigureAbility { object, .. }
            | Self::ActivateAbility { object, .. }
            | Self::ConfigureWeapon { object, .. }
            | Self::RemoveWeapon { object }
            | Self::ConfigureTargeting { object, .. }
            | Self::RemoveTargeting { object }
            | Self::SetLuaTargetPredicate { object, .. }
            | Self::ClearLuaTargetPredicate { object }
            | Self::FireProjectile { object, .. }
            | Self::SetAnimationState { object, .. }
            | Self::PlayAnimation { object, .. }
            | Self::AdjustHealth { object, .. }
            | Self::SetDamage { object, .. }
            | Self::SetLevel { object, .. }
            | Self::SetMint { object, .. }
            | Self::SetResistance { object, .. }
            | Self::ApplySpeedEffect { object, .. }
            | Self::RemoveSpeedEffect { object, .. }
            | Self::SetFaction { object, .. }
            | Self::SetPath { object, .. }
            | Self::ClearPath { object }
            | Self::SetProjectileSine { object, .. }
            | Self::ClearProjectileTrajectory { object }
            | Self::SetPosition { object, .. }
            | Self::SetDirection { object, .. }
            | Self::SetCollider { object, .. }
            | Self::SetParent { object, .. }
            | Self::Despawn { object, .. }
            | Self::DealDamageFrom { object, .. } => *object,
            Self::DealDamage { target, .. } | Self::DealTypedDamage { target, .. } => *target,
        }
    }
}

#[derive(Default)]
pub struct GameApi {
    queued: Vec<GameCommand>,
}
impl GameApi {
    /// The public ID is emitted via Spawned after the command is applied.
    pub fn spawn(&mut self, definition: impl Into<String>, x: f32, y: f32) -> Result<(), GameError> {
        let definition = definition.into();
        identifier(&definition)?;
        if !x.is_finite() || !y.is_finite() { return Err(GameError::InvalidCommand("invalid spawn position".into())); }
        self.queued.push(GameCommand::Spawn { definition, x, y });
        Ok(())
    }

    pub fn interaction(&mut self, command: crate::interactions::InteractionCommand) -> Result<(), GameError> {
        command.validate()?;
        self.queued.push(GameCommand::Interaction(command));
        Ok(())
    }
    pub fn script_state(&mut self, command: crate::script_state::ScriptStateCommand) -> Result<(), GameError> {
        command.validate()?;
        self.queued.push(GameCommand::ScriptState(command));
        Ok(())
    }

    /// Enqueue an operation on the current world's logical placement grid.
    pub fn placement(&mut self, command: crate::placement::PlacementCommand) {
        self.queued.push(GameCommand::Placement(command));
    }
    pub fn scene(&mut self, command: crate::scenes::SceneCommand) -> Result<(), GameError> {
        command.validate()?;
        self.queued.push(GameCommand::Scene(command));
        Ok(())
    }
    pub fn equip_armor(&mut self, object: ObjectId, key: String, durability: f32) -> Result<(), GameError> {
        crate::equipment::Armor::new(key.clone(), durability)?;
        self.queued.push(GameCommand::EquipArmor { object, key, durability });
        Ok(())
    }
    pub fn remove_armor(&mut self, object: ObjectId) {
        self.queued.push(GameCommand::RemoveArmor { object });
    }
    pub fn set_sprite_visible(&mut self, object: ObjectId, name: String, visible: bool) -> Result<(), GameError> {
        identifier(&name)?;
        self.queued.push(GameCommand::SetSpriteVisible { object, name, visible });
        Ok(())
    }

    /// Apply/refresh named damage over time; optional source checks faction at application.
    pub fn apply_periodic_damage(
        &mut self,
        object: ObjectId,
        source: Option<ObjectId>,
        key: impl Into<String>,
        damage: f32,
        duration_seconds: f32,
        interval_seconds: f32,
        kind: Option<String>,
    ) -> Result<(), GameError> {
        let key = key.into();
        identifier(&key)?;
        nonnegative(damage)?;
        if !duration_seconds.is_finite()
            || duration_seconds <= 0.0
            || !interval_seconds.is_finite()
            || interval_seconds <= 0.0
        {
            return Err(GameError::InvalidCommand(
                "status duration/interval must be positive".into(),
            ));
        }
        if let Some(ref kind) = kind {
            identifier(kind)?;
        }
        self.queued.push(GameCommand::ApplyPeriodicDamage {
            object,
            source,
            key,
            damage,
            duration_seconds,
            interval_seconds,
            kind,
        });
        Ok(())
    }
    pub fn remove_periodic_damage(
        &mut self,
        object: ObjectId,
        key: impl Into<String>,
    ) -> Result<(), GameError> {
        let key = key.into();
        identifier(&key)?;
        self.queued
            .push(GameCommand::RemovePeriodicDamage { object, key });
        Ok(())
    }

    pub fn configure_ability_spec(&mut self, object: ObjectId, key: String, spec: AbilitySpec) -> Result<(), GameError> {
        spec.validate(&key)?;
        self.queued.push(GameCommand::ConfigureAbilitySpec { object, key, spec });
        Ok(())
    }
    pub fn set_ability_enabled(&mut self, object: ObjectId, key: String, enabled: bool) -> Result<(), GameError> {
        identifier(&key)?;
        self.queued.push(GameCommand::SetAbilityEnabled { object, key, enabled });
        Ok(())
    }
    pub fn remove_ability(&mut self, object: ObjectId, key: String) -> Result<(), GameError> {
        identifier(&key)?;
        self.queued.push(GameCommand::RemoveAbility { object, key });
        Ok(())
    }
    pub fn define_entity_resource(&mut self, object: ObjectId, key: String, initial: u64, capacity: u64) -> Result<(), GameError> {
        identifier(&key)?;
        if initial > capacity { return Err(GameError::InvalidCommand("initial resource exceeds capacity".into())); }
        self.queued.push(GameCommand::DefineEntityResource { object, key, initial, capacity });
        Ok(())
    }
    pub fn credit_entity_resource(&mut self, object: ObjectId, key: String, amount: u64) -> Result<(), GameError> {
        identifier(&key)?;
        self.queued.push(GameCommand::CreditEntityResource { object, key, amount });
        Ok(())
    }
    pub fn set_collision_filter(&mut self, object: ObjectId, filter: CollisionFilter) {
        self.queued.push(GameCommand::SetCollisionFilter { object, filter });
    }
    pub fn remove_collider(&mut self, object: ObjectId) {
        self.queued.push(GameCommand::RemoveCollider { object });
    }

    /// Configure a named action for an entity. Its effect is supplied by an event subscriber.
    pub fn configure_ability(
        &mut self,
        object: ObjectId,
        key: impl Into<String>,
        cooldown_seconds: f32,
    ) -> Result<(), GameError> {
        let key = key.into();
        identifier(&key)?;
        nonnegative(cooldown_seconds)?;
        self.queued.push(GameCommand::ConfigureAbility {
            object,
            key,
            cooldown_seconds,
        });
        Ok(())
    }
    pub fn activate_ability(
        &mut self,
        object: ObjectId,
        key: impl Into<String>,
    ) -> Result<(), GameError> {
        let key = key.into();
        identifier(&key)?;
        self.queued
            .push(GameCommand::ActivateAbility { object, key });
        Ok(())
    }
    pub fn configure_weapon(
        &mut self,
        object: ObjectId,
        spec: WeaponSpec,
    ) -> Result<(), GameError> {
        spec.validate()?;
        self.queued
            .push(GameCommand::ConfigureWeapon { object, spec });
        Ok(())
    }
    pub fn configure_targeting(
        &mut self,
        object: ObjectId,
        profile: TargetingProfile,
    ) -> Result<(), GameError> {
        profile.validate()?;
        self.queued
            .push(GameCommand::ConfigureTargeting { object, profile });
        Ok(())
    }
    pub fn remove_targeting(&mut self, object: ObjectId) {
        self.queued.push(GameCommand::RemoveTargeting { object });
    }

    pub fn set_lua_target_predicate(
        &mut self,
        object: ObjectId,
        function_name: impl Into<String>,
    ) -> Result<(), GameError> {
        let function_name = function_name.into();
        if function_name.is_empty()
            || function_name.len() > 128
            || !function_name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || function_name.as_bytes()[0].is_ascii_digit()
        {
            return Err(GameError::InvalidCommand(
                "invalid Lua predicate identifier".into(),
            ));
        }
        self.queued.push(GameCommand::SetLuaTargetPredicate {
            object,
            function_name,
        });
        Ok(())
    }

    pub fn clear_lua_target_predicate(&mut self, object: ObjectId) {
        self.queued
            .push(GameCommand::ClearLuaTargetPredicate { object });
    }
    pub fn remove_weapon(&mut self, object: ObjectId) {
        self.queued.push(GameCommand::RemoveWeapon { object });
    }
    pub fn fire_projectile(
        &mut self,
        object: ObjectId,
        direction_x: f32,
        direction_y: f32,
        damage: f32,
        speed: f32,
        radius: f32,
        lifetime: f32,
        kind: Option<String>,
    ) -> Result<(), GameError> {
        nonnegative(damage)?;
        nonnegative(speed)?;
        nonnegative(radius)?;
        nonnegative(lifetime)?;
        if speed <= 0.0
            || lifetime <= 0.0
            || !direction_x.is_finite()
            || !direction_y.is_finite()
            || direction_x.hypot(direction_y) <= 0.0
        {
            return Err(GameError::InvalidCommand(
                "invalid projectile parameters".into(),
            ));
        }
        if let Some(ref value) = kind {
            identifier(value)?;
        }
        self.queued.push(GameCommand::FireProjectile {
            object,
            direction_x,
            direction_y,
            damage,
            speed,
            radius,
            lifetime,
            kind,
        });
        Ok(())
    }
    pub fn set_animation_state(&mut self, object: ObjectId, state: impl Into<String>, looping: bool) -> Result<(), GameError> {
        let state = state.into();
        identifier(&state)?;
        self.queued.push(GameCommand::SetAnimationState { object, state, looping });
        Ok(())
    }
    pub fn play_animation(
        &mut self,
        object: ObjectId,
        label: impl Into<String>,
        looping: bool,
    ) -> Result<(), GameError> {
        let label = label.into();
        identifier(&label)?;
        self.queued.push(GameCommand::PlayAnimation {
            object,
            label,
            looping,
        });
        Ok(())
    }
    pub fn set_damage(&mut self, object: ObjectId, value: f32) -> Result<(), GameError> {
        nonnegative(value)?;
        self.queued.push(GameCommand::SetDamage { object, value });
        Ok(())
    }
    pub fn adjust_health(&mut self, object: ObjectId, delta: f32) -> Result<(), GameError> {
        if !delta.is_finite() { return Err(GameError::InvalidCommand("invalid health delta".into())); }
        self.queued.push(GameCommand::AdjustHealth { object, delta });
        Ok(())
    }
    pub fn deal_damage(&mut self, target: ObjectId, amount: f32) -> Result<(), GameError> {
        nonnegative(amount)?;
        self.queued.push(GameCommand::DealDamage { target, amount });
        Ok(())
    }
    pub fn deal_typed_damage(
        &mut self,
        target: ObjectId,
        amount: f32,
        kind: impl Into<String>,
    ) -> Result<(), GameError> {
        nonnegative(amount)?;
        let kind = kind.into();
        identifier(&kind)?;
        self.queued.push(GameCommand::DealTypedDamage {
            target,
            amount,
            kind,
        });
        Ok(())
    }
    pub fn set_level(&mut self, object: ObjectId, level: u32) -> Result<(), GameError> {
        if level == 0 {
            return Err(GameError::InvalidCommand("level must be >= 1".into()));
        }
        self.queued.push(GameCommand::SetLevel { object, level });
        Ok(())
    }
    pub fn set_mint(&mut self, object: ObjectId, active: bool) {
        self.queued.push(GameCommand::SetMint { object, active });
    }
    pub fn set_resistance(
        &mut self,
        object: ObjectId,
        kind: impl Into<String>,
        percent: f32,
    ) -> Result<(), GameError> {
        let kind = kind.into();
        identifier(&kind)?;
        if !percent.is_finite() || percent > 100.0 {
            return Err(GameError::InvalidCommand(
                "resistance must be finite and <= 100; negative vulnerability is unlimited".into(),
            ));
        }
        self.queued.push(GameCommand::SetResistance {
            object,
            kind,
            percent,
        });
        Ok(())
    }
    pub fn apply_speed_effect(
        &mut self,
        object: ObjectId,
        key: impl Into<String>,
        multiplier: f32,
        seconds: f32,
    ) -> Result<(), GameError> {
        let key = key.into();
        identifier(&key)?;
        nonnegative(multiplier)?;
        nonnegative(seconds)?;
        self.queued.push(GameCommand::ApplySpeedEffect {
            object,
            key,
            multiplier,
            seconds,
        });
        Ok(())
    }
    pub fn remove_speed_effect(
        &mut self,
        object: ObjectId,
        key: impl Into<String>,
    ) -> Result<(), GameError> {
        let key = key.into();
        identifier(&key)?;
        self.queued
            .push(GameCommand::RemoveSpeedEffect { object, key });
        Ok(())
    }
    pub fn set_faction(
        &mut self,
        object: ObjectId,
        faction: impl Into<String>,
    ) -> Result<(), GameError> {
        let faction = faction.into();
        identifier(&faction)?;
        self.queued
            .push(GameCommand::SetFaction { object, faction });
        Ok(())
    }
    pub fn set_path(
        &mut self,
        object: ObjectId,
        points: Vec<Waypoint>,
        looped: bool,
    ) -> Result<(), GameError> {
        // Validate before queueing, so invalid paths never enter command batches.
        WaypointPath::new(points.clone(), looped)?;
        self.queued.push(GameCommand::SetPath {
            object,
            points,
            looped,
        });
        Ok(())
    }
    pub fn clear_path(&mut self, object: ObjectId) {
        self.queued.push(GameCommand::ClearPath { object });
    }

    /// Queue a trajectory change for an existing projectile ID.
    /// Gameplay validation (the ID must refer to a projectile) occurs on apply.
    pub fn set_projectile_sine(
        &mut self,
        object: ObjectId,
        amplitude: f32,
        angular_frequency: f32,
        phase: f32,
    ) -> Result<(), GameError> {
        SineTrajectory::new(amplitude, angular_frequency, phase)?;
        self.queued.push(GameCommand::SetProjectileSine {
            object,
            amplitude,
            angular_frequency,
            phase,
        });
        Ok(())
    }

    pub fn clear_projectile_trajectory(&mut self, object: ObjectId) {
        self.queued.push(GameCommand::ClearProjectileTrajectory { object });
    }
    pub fn set_position(&mut self, object: ObjectId, x: f32, y: f32) -> Result<(), GameError> {
        if !x.is_finite() || !y.is_finite() { return Err(GameError::InvalidCommand("position must be finite".into())); }
        self.queued.push(GameCommand::SetPosition { object, x, y });
        Ok(())
    }
    pub fn set_direction(&mut self, object: ObjectId, x: f32, y: f32) -> Result<(), GameError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(GameError::InvalidCommand("direction must be finite".into()));
        }
        self.queued.push(GameCommand::SetDirection { object, x, y });
        Ok(())
    }
    pub fn set_collider(
        &mut self,
        object: ObjectId,
        half_width: f32,
        half_height: f32,
        sensor: bool,
    ) -> Result<(), GameError> {
        if !half_width.is_finite()
            || !half_height.is_finite()
            || half_width < 0.0
            || half_height < 0.0
        {
            return Err(GameError::InvalidCommand("invalid collider".into()));
        }
        self.queued.push(GameCommand::SetCollider {
            object,
            half_width,
            half_height,
            sensor,
        });
        Ok(())
    }
    pub fn set_parent(
        &mut self,
        object: ObjectId,
        parent: Option<ObjectId>,
    ) -> Result<(), GameError> {
        if parent == Some(object) {
            return Err(GameError::InvalidCommand("parent cycle".into()));
        }
        self.queued.push(GameCommand::SetParent { object, parent });
        Ok(())
    }
    pub fn despawn(&mut self, object: ObjectId) {
        self.queued.push(GameCommand::Despawn { object });
    }
    pub fn deal_damage_from(
        &mut self,
        object: ObjectId,
        target: ObjectId,
        amount: f32,
        kind: Option<String>,
    ) -> Result<(), GameError> {
        nonnegative(amount)?;
        if let Some(ref kind) = kind {
            identifier(kind)?;
        }
        self.queued.push(GameCommand::DealDamageFrom {
            object,
            target,
            amount,
            kind,
        });
        Ok(())
    }
    pub fn push(&mut self, command: GameCommand) {
        self.queued.push(command);
    }
    pub fn take_commands(&mut self) -> Vec<GameCommand> {
        std::mem::take(&mut self.queued)
    }
}
fn nonnegative(value: f32) -> Result<(), GameError> {
    if !value.is_finite() || value < 0.0 {
        return Err(GameError::InvalidCommand(
            "value must be finite and >= 0".into(),
        ));
    }
    Ok(())
}
fn identifier(s: &str) -> Result<(), GameError> {
    if s.is_empty() || s.len() > 128 {
        return Err(GameError::InvalidCommand(
            "identifier must contain 1..=128 characters".into(),
        ));
    }
    Ok(())
}
