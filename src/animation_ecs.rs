//! Bevy ECS adapter for the animation core. The reusable core does not depend on ECS.
use crate::animation::{AnimationPlayer, AnimationSignal, DrawSprite};
use crate::api::ObjectId;
use bevy_ecs::prelude::*;

#[derive(Component, Clone, Debug)]
pub struct AnimationComponent(pub AnimationPlayer);

/// Renderer-neutral draw list produced from a baked PAM asset.
/// Future Bevy renderer converts IDs via an atlas/UV registry and batches draw calls.
#[derive(Component, Default, Clone, Debug)]
pub struct AnimationDrawList(pub Vec<DrawSprite>);

/// Game code can route these into Lua events after animation processing.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AnimationDomainEvent {
    pub object: ObjectId,
    pub signal: AnimationSignal,
}

/// Bevy system advances all attached animation players by one fixed simulation tick.
/// It intentionally does not execute Lua or mutate gameplay components.
pub fn animation_tick(
    world: &mut World,
    seconds: f64,
) -> Result<Vec<AnimationDomainEvent>, String> {
    let mut emitted = Vec::new();
    let mut query = world.query::<(
        &crate::core::Identity,
        &mut AnimationComponent,
        &mut AnimationDrawList,
    )>();
    for (identity, mut player, mut draw_list) in query.iter_mut(world) {
        player.0.advance(seconds)?;
        draw_list.0 = player.0.render_sprites()?;
        emitted.extend(
            player
                .0
                .drain_events()
                .into_iter()
                .map(|signal| AnimationDomainEvent {
                    object: identity.public_id,
                    signal,
                }),
        );
    }
    // ECS storage order can change after restoring a checkpoint.
    emitted.sort_by_key(|event| event.object.0);
    Ok(emitted)
}
