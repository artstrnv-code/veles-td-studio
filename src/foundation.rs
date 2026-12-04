//! Fundamental game-domain components and algorithms.
//!
//! These types are deliberately independent of plant/zombie categories.
//! Public handles remain `ObjectId`; Bevy `Entity` is an implementation detail.
use crate::api::ObjectId;
use bevy_ecs::prelude::*;
use std::collections::BTreeMap;

/// Local coordinates relative to a parent, or world coordinates for a root.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocalTransform {
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}
impl LocalTransform {
    pub fn translation(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            rotation: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
        }
    }
    /// Affine composition: parent translation/rotation/scale followed by local transform.
    pub fn compose(self, child: Self) -> Self {
        let (sin, cos) = self.rotation.sin_cos();
        let dx = child.x * self.scale_x;
        let dy = child.y * self.scale_y;
        Self {
            x: self.x + dx * cos - dy * sin,
            y: self.y + dx * sin + dy * cos,
            rotation: self.rotation + child.rotation,
            scale_x: self.scale_x * child.scale_x,
            scale_y: self.scale_y * child.scale_y,
        }
    }
}

/// Public parent ID, deliberately not a `bevy_ecs::Entity`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ParentId(pub ObjectId);

/// Policy applied to children when their parent is removed.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OnParentRemoved {
    /// Recursively remove the whole subtree.
    Despawn,
    /// Preserve each child's world transform and make it a root.
    Detach,
}
impl Default for OnParentRemoved {
    fn default() -> Self {
        Self::Despawn
    }
}

/// Any entity can move in any direction; direction is normalized by the movement pass.
#[derive(Component, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct MoveDirection {
    pub x: f32,
    pub y: f32,
}
impl Default for MoveDirection {
    fn default() -> Self {
        Self { x: -1.0, y: 0.0 }
    }
}

#[derive(Component, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Acceleration {
    pub x: f32,
    pub y: f32,
}

/// Optional axis-aligned collider in world-space units, centered at the entity transform.
/// Collision detection does not itself move or damage either participant.
#[derive(Component, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Collider {
    pub half_width: f32,
    pub half_height: f32,
    pub sensor: bool,
}
impl Collider {
    pub fn valid(self) -> bool {
        self.half_width.is_finite()
            && self.half_height.is_finite()
            && self.half_width >= 0.0
            && self.half_height >= 0.0
    }
}

/// Optional world-axis displacement of an AABB from its entity origin.
#[derive(Component, Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ColliderOffset {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Faction(pub String);

/// Directed interaction rules: attacker -> victim. Absent relation denies damage.
#[derive(Clone, Debug, Default)]
pub struct FactionRelations {
    allowed: BTreeMap<String, BTreeMap<String, bool>>,
}
impl FactionRelations {
    pub(crate) fn snapshot(&self) -> Vec<(String, String, bool)> {
        self.allowed.iter().flat_map(|(a,targets)| targets.iter().map(move |(b,v)| (a.clone(), b.clone(), *v))).collect()
    }
    /// Legacy demonstration relations; omitted in neutral builds.
    #[cfg(feature = "pvz-demo")]
    pub fn pvz_defaults() -> Self { crate::demo_compat::relations() }
    pub fn set(&mut self, attacker: &str, target: &str, allowed: bool) {
        self.allowed.entry(attacker.to_owned()).or_default().insert(target.to_owned(), allowed);
    }
    pub fn can_damage(&self, attacker: &str, target: &str) -> bool {
        self.allowed
            .get(attacker).and_then(|targets| targets.get(target))
            .copied()
            .unwrap_or(false)
    }
}

/// Snapshot of gameplay events, drained by higher-level systems or scripts.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum GameEvent {
    /// A PAM marker or a one-shot completion delivered at the script boundary.
    AnimationSignal { object: ObjectId, name: String, payload: String, frame: usize },
    Interaction { source: ObjectId, target: ObjectId, key: String, outcome: crate::interactions::InteractionOutcome },
    SceneLoaded { scene: String },
    SceneStatusChanged { scene: String, status: crate::scenes::SceneStatus },
    SceneTimerElapsed { scene: String, key: String },
    Spawned(ObjectId),
    Despawned(ObjectId),
    ParentChanged {
        child: ObjectId,
        parent: Option<ObjectId>,
    },
    Moved {
        object: ObjectId,
        x: f32,
        y: f32,
    },
    CollisionEnter {
        first: ObjectId,
        second: ObjectId,
    },
    CollisionStay { first: ObjectId, second: ObjectId },
    TriggerEnter { sensor: ObjectId, other: ObjectId },
    TriggerStay { sensor: ObjectId, other: ObjectId },
    TriggerExit { sensor: ObjectId, other: ObjectId },
    CollisionExit {
        first: ObjectId,
        second: ObjectId,
    },
    Damage {
        source: Option<ObjectId>,
        target: ObjectId,
        amount: f32,
    },
    ArmorDamaged { source: Option<ObjectId>, target: ObjectId, key: String, amount: f32, remaining: f32, max: f32 },
    ArmorBroken { source: Option<ObjectId>, target: ObjectId, key: String },
    Died(ObjectId),
    /// A scheduled attack took place (before damage or projectile resolution).
    AttackFired {
        source: ObjectId,
        target: ObjectId,
    },
    /// A projectile struck a target and was consumed.
    ProjectileHit {
        projectile: ObjectId,
        target: ObjectId,
    },
    /// Lifetime elapsed without a hit.
    ProjectileExpired(ObjectId),
    /// An ability has passed readiness and payment checks; scripted effects run on dispatch.
    AbilityActivated {
        object: ObjectId,
        key: String,
    },
    /// A named DoT was applied/refreshed; source can be absent for environment.
    StatusApplied {
        target: ObjectId,
        source: Option<ObjectId>,
        key: String,
    },
    StatusTick {
        target: ObjectId,
        source: Option<ObjectId>,
        key: String,
        amount: f32,
    },
    StatusExpired {
        target: ObjectId,
        key: String,
    },
    StatusRemoved {
        target: ObjectId,
        key: String,
    },
}

/// Squared-distance targeting for center-point queries.
pub fn distance_squared(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)
}

/// AABB overlap, inclusive of touching edges.
pub fn overlaps(a: (f32, f32), ac: Collider, b: (f32, f32), bc: Collider) -> bool {
    (a.0 - b.0).abs() <= ac.half_width + bc.half_width
        && (a.1 - b.1).abs() <= ac.half_height + bc.half_height
}
