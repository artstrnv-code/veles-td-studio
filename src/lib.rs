//! VelesTDstudio: project-neutral fixed-tick 2D runtime.
//! Public domain-level commands are intentionally separate from Bevy components.

pub mod abilities;
pub mod campaign;
pub mod build_project;
pub mod project_package;
pub mod ui_list;
pub mod ui_canvas;
pub mod render_layers;
pub mod animation;
pub mod animation_ecs;
pub mod animation_catalog;
pub mod animation_controller;
pub mod api;
pub mod combat;
pub mod equipment;
pub mod toolkits;
// Preserve historical imports while the optional lane toolkit is enabled.
#[cfg(feature = "td-toolkit")]
pub use toolkits::td::animated_combat;
// The legacy board adapter is not part of a neutral runtime build.
#[cfg(feature = "pvz-demo")]
#[path = "../projects/pvz_demo/board_level.rs"]
pub mod board_level;
#[cfg(feature = "pvz-demo")]
#[path = "../projects/pvz_demo/compat.rs"]
mod demo_compat;
pub mod project;
pub mod creator;
pub mod content;
pub mod core;
pub mod diagnostics;
pub mod formula;
pub mod formula_runtime;
pub mod foundation;
pub mod levels;
pub mod movement;
pub mod obb;
pub mod pam_import;
pub mod scripting;
pub mod status;
pub mod targeting;
pub mod visual;

pub use api::{GameApi, GameCommand, GameError};
pub use content::{Definition, DefinitionRegistry};
pub use core::{Game, GameTick, GridPosition, WorldPosition, LifecycleState};

pub mod resources;
pub mod timers;
pub mod placement;
pub mod collision;
mod spatial;
pub mod scenes;

pub mod interactions;
pub mod script_state;

/// Release identifier is distinct from the historical Cargo package version.
pub const ENGINE_RELEASE: &str = "0.1.0-pre92-stage3";
/// Revision of the recommended host-facing API, not the save or manifest format.
pub const HOST_API_VERSION: u32 = 1;
pub mod prelude;
