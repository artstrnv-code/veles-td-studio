//! Recommended import surface for project hosts and the future Creator Tool.
//! Existing module paths remain available; this is a pre-release API, not a
//! promise of semver stability for all existing ECS implementation types.
pub use crate::{Game, GameApi, GameCommand, GameError, GameTick, GridPosition,
    LifecycleState, WorldPosition, Definition, DefinitionRegistry, ENGINE_RELEASE, HOST_API_VERSION};
pub use crate::api::ObjectId;
pub use crate::core::{ObjectSnapshot, RuntimeSnapshot};
pub use crate::diagnostics::{ProfileReport, StageStats, TickStage};
pub use crate::foundation::{GameEvent, FactionRelations};
pub use crate::project::{ProjectManifest, ProjectRuntime, PROJECT_FORMAT};
pub use crate::scripting::{LuaRuntime, ScriptDispatchReport};
pub use crate::scenes::{SceneCommand, SceneSource, SceneStatus};
pub use crate::resources::{ResourceBank, ResourceBalance};
pub use crate::timers::{TimerBank, TimerMode};
pub use crate::placement::{GridLayout, Footprint, PlacementCommand, PlacementGrid};
pub use crate::collision::CollisionFilter;
pub use crate::abilities::{AbilitySpec, AbilityReadiness};
pub use crate::interactions::{InteractionSpec, InteractionOutcome};
pub use crate::targeting::{Detection, TargetingProfile, TargetSelection};
pub use crate::combat::WeaponSpec;
