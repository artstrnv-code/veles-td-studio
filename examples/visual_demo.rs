//! Bevy 0.20 graphics preview.
//! Run: cargo run --features graphics --example visual_demo
//! The bundled pre11 atlas mapping is EXPERIMENTAL (pixel bounds verified,
//! PAM-to-region identity inferred). Press T to compare textured and debug tiles.
//! Esc closes the window. The existing headless `cargo run` is unchanged.
use bevy::prelude::*;
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    animation::AnimationAsset,
    api::ObjectId,
    pam_import::import_pam_json,
    visual::{AtlasResolver, image_center_transform},
};
use std::{collections::HashMap, sync::Arc};

const FIELD_CENTER_X: f32 = 640.0;
const FIELD_CENTER_Y: f32 = 360.0;

fn collect_prefixed_sprite_images(
    asset: &AnimationAsset,
    prefixes: &[&str],
) -> std::collections::HashSet<String> {
    asset
        .sprites
        .iter()
        .filter(|sprite| prefixes.iter().any(|prefix| sprite.name.starts_with(prefix)))
        .flat_map(|sprite| sprite.frames.iter())
        .flat_map(|frame| frame.layers.iter())
        .filter_map(|(_, layer)| match &layer.resource {
            pvz2_engine::animation::ResourceRef::Image(i) => asset.images.get(*i),
            _ => None,
        })
        .map(|image| image.resource_id.clone())
        .collect()
}

fn collect_named_sprite_images(
    asset: &AnimationAsset,
    names: &[&str],
) -> std::collections::HashSet<String> {
    asset
        .sprites
        .iter()
        .filter(|sprite| names.iter().any(|name| sprite.name == *name))
        .flat_map(|sprite| sprite.frames.iter())
        .flat_map(|frame| frame.layers.iter())
        .filter_map(|(_, layer)| match &layer.resource {
            pvz2_engine::animation::ResourceRef::Image(i) => asset.images.get(*i),
            _ => None,
        })
        .map(|image| image.resource_id.clone())
        .collect()
}

struct PreviewScene {
    game: Game,
    plant: ObjectId,
    zombie: ObjectId,
    atlas: AtlasResolver,
    sprites: Vec<Entity>,
    /// Map of gameplay projectile handles to their Bevy-only render entities.
    projectile_visuals: HashMap<ObjectId, Entity>,
    /// Prevent another S press from interrupting a still-running attack.
    attack_active: bool,
    animation_speed: f32,
    textures: HashMap<String, Handle<Image>>,
    printed_missing: bool,
    has_atlas: bool,
    show_textures: bool,
    /// Preview-specific switch; original PAM contains multiple outfit variants
    /// simultaneously, but the original game selects which costumes to show.
    show_costumes: bool,
    /// Compare the corrected PAM image anchors with the pre11 legacy renderer.
    correct_pam_geometry: bool,
    costume_image_ids: std::collections::HashSet<String>,
    hidden_variant_image_ids: std::collections::HashSet<String>,
    spit_image_ids: std::collections::HashSet<String>,
    muzzle_image_ids: std::collections::HashSet<String>,
    missing_resources: std::collections::HashSet<String>,
    previous_parts: Vec<pvz2_engine::animation::DrawSprite>,
    current_parts: Vec<pvz2_engine::animation::DrawSprite>,
}

fn initial_scene() -> Result<PreviewScene, String> {
    let mut game = Game::new(GameTick::Hz30);
    for src in [
        include_str!("../projects/pvz_demo/content/peashooter.toml"),
        include_str!("../projects/pvz_demo/content/browncoat.toml"),
    ] {
        game.definitions
            .add_toml(src)
            .map_err(|err| err.to_string())?;
    }
    let plant = game
        .spawn("base:peashooter", WorldPosition { x: 460.0, y: 350.0 })
        .map_err(|err| err.to_string())?;
    let zombie = game
        .spawn("base:browncoat", WorldPosition { x: 875.0, y: 350.0 })
        .map_err(|err| err.to_string())?;
    // The demo moves the Browncoat using the actual headless simulation.
    game.set_direction(plant, 0.0, 0.0)
        .map_err(|err| err.to_string())?;
    game.set_direction(zombie, -1.0, 0.0)
        .map_err(|err| err.to_string())?;
    let asset: Arc<AnimationAsset> = Arc::new(import_pam_json(include_str!(
        "../projects/pvz_demo/content/animations/peashooter.pam.json"
    ))?);
    // Discover visual-only costume images from *named PAM sub-sprites*, not
    // guessed resource indices. In the native game these are selected by the
    // costume subsystem, which this preview does not implement yet.
    let costume_image_ids = collect_prefixed_sprite_images(&asset, &["custom_"]);
    let hidden_variant_image_ids = collect_prefixed_sprite_images(&asset, &["custom_", "gatlingpea_"]);
    let spit_image_ids = collect_named_sprite_images(&asset, &["peashooter_spit"]);
    let muzzle_image_ids = collect_named_sprite_images(
        &asset,
        &[
            "peashooter_spit",
            "peashooter_mouth",
            "peashooter_lips",
            "peashooter_lips_closed",
            "peashooter_lips_dimple",
        ],
    );
    println!(
        "[PAM] Optional costume sprite images detected: {} (hidden by default)",
        costume_image_ids.len()
    );
    game.attach_animation(plant, asset)
        .map_err(|err| err.to_string())?;
    game.play_animation(plant, "idle", true)
        .map_err(|err| err.to_string())?;

    // This file has no fabricated sprite coordinates. Populate it with verified
    // atlas mappings to replace the colored PAM debug parts with original images.
    let manifest = std::fs::read_to_string("projects/pvz_demo/content/atlas_manifest.toml")
        .map_err(|e| format!("read content/atlas_manifest.toml: {e}"))?;
    let atlas = AtlasResolver::from_toml(&manifest)?;
    let has_atlas = atlas.len() != 0;
    Ok(PreviewScene {
        game,
        plant,
        zombie,
        atlas,
        sprites: Vec::new(),
        projectile_visuals: HashMap::new(),
        attack_active: false,
        animation_speed: 1.0,
        textures: HashMap::new(),
        printed_missing: false,
        has_atlas,
        show_textures: true,
        show_costumes: false,
        correct_pam_geometry: true,
        costume_image_ids,
        hidden_variant_image_ids,
        spit_image_ids,
        muzzle_image_ids,
        missing_resources: std::collections::HashSet::new(),
        previous_parts: Vec::new(),
        current_parts: Vec::new(),
    })
}

fn part_tip_world(
    scene: &PreviewScene,
    plant_pos: WorldPosition,
    part: &pvz2_engine::animation::DrawSprite,
) -> WorldPosition {
    let size = scene
        .atlas
        .resolve(&part.resource_id)
        .map(|region| region.draw_size())
        .unwrap_or([12.0, 12.0]);
    let centered = image_center_transform(part.transform, size);
    let half_w = size[0] * 0.45;
    WorldPosition {
        x: plant_pos.x + centered.tx + centered.a * half_w,
        y: plant_pos.y - (centered.ty + centered.b * half_w),
    }
}

fn projectile_spawn_position(scene: &PreviewScene) -> WorldPosition {
    let plant_pos = scene
        .game
        .position(scene.plant)
        .unwrap_or(WorldPosition { x: 460.0, y: 350.0 });
    if let Some(part) = scene
        .current_parts
        .iter()
        .find(|part| scene.spit_image_ids.contains(&part.resource_id))
    {
        return part_tip_world(scene, plant_pos, part);
    }
    if let Some(part) = scene
        .current_parts
        .iter()
        .find(|part| scene.muzzle_image_ids.contains(&part.resource_id))
    {
        return part_tip_world(scene, plant_pos, part);
    }
    WorldPosition {
        x: plant_pos.x + 46.0,
        y: plant_pos.y - 6.0,
    }
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    // Flat diagnostic lawn: five horizontal lanes and clearly visible grid lines.
    commands.spawn((
        Sprite::from_color(Color::srgb(0.11, 0.18, 0.11), Vec2::new(1100.0, 590.0)),
        Transform::from_xyz(0.0, 0.0, -10.0),
    ));
    for lane in 0..5 {
        let y = (lane as f32 - 2.0) * 110.0;
        let color = if lane % 2 == 0 {
            Color::srgb(0.19, 0.31, 0.19)
        } else {
            Color::srgb(0.22, 0.36, 0.21)
        };
        commands.spawn((
            Sprite::from_color(color, Vec2::new(1080.0, 108.0)),
            Transform::from_xyz(0.0, y, -9.0),
        ));
    }
    for x in 0..10 {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.65, 0.80, 0.60, 0.12), Vec2::new(1.0, 548.0)),
            Transform::from_xyz(-540.0 + x as f32 * 108.0, 0.0, -8.0),
        ));
    }
    // Zombie placeholder: no zombie PAM has been bound in this source release.
    // It follows the actual ECS WorldPosition each rendered frame.
    commands.spawn((
        Sprite::from_color(Color::srgb(0.55, 0.50, 0.68), Vec2::new(35.0, 85.0)),
        Transform::from_xyz(235.0, -10.0, 2.0),
        ZombieVisual,
    ));
    println!(
        "[GRAPHICS] S shoot | P pause | +/- animation speed | R reset idle | T textures | C variants | G geometry | ESC quit"
    );
    println!(
        "[ATLAS] pre11 candidate coordinates: image-to-PAM identities inferred, not independently verified"
    );
}

#[derive(Component)]
struct ZombieVisual;

#[derive(Component)]
struct ProjectileVisual;

fn update_preview(
    mut commands: Commands,
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<bevy::app::AppExit>,
    asset_server: Res<AssetServer>,
    mut scene: NonSendMut<PreviewScene>,
    mut draw_query: Query<
        (&mut Transform, &mut Sprite),
        (Without<ZombieVisual>, Without<ProjectileVisual>),
    >,
    mut zombie_query: Query<&mut Transform, With<ZombieVisual>>,
    mut projectile_query: Query<&mut Transform, (With<ProjectileVisual>, Without<ZombieVisual>)>,
) {
    if input.just_pressed(KeyCode::KeyT) {
        scene.show_textures = !scene.show_textures;
        println!(
            "[ATLAS] Display: {}",
            if scene.show_textures {
                "candidate textures"
            } else {
                "debug layer markers"
            }
        );
    }
    if input.just_pressed(KeyCode::KeyC) {
        scene.show_costumes = !scene.show_costumes;
        println!("[PAM] Costume variants visible: {}", scene.show_costumes);
    }
    if input.just_pressed(KeyCode::KeyG) {
        scene.correct_pam_geometry = !scene.correct_pam_geometry;
        println!(
            "[PAM] Image anchor/size correction: {}",
            scene.correct_pam_geometry
        );
    }
    if input.just_pressed(KeyCode::Escape) {
        exit.write(bevy::app::AppExit::Success);
    }
    // Input is sampled per render frame, but all animation progress and
    // projectile travel are performed by the fixed-rate Game simulation.
    if input.just_pressed(KeyCode::KeyS) {
        if scene.attack_active {
            println!("[ANIMATION] Attack already in progress; S ignored");
        } else {
            let plant = scene.plant;
            if let Err(error) = scene.game.play_animation(plant, "attack", false) {
                eprintln!("[ANIMATION] Could not start attack: {error}");
            } else {
                scene.attack_active = true;
                println!("[ANIMATION] attack started; projectile awaits PAM use_action");
            }
        }
    }
    if input.just_pressed(KeyCode::KeyP) {
        let plant = scene.plant;
        if let Some((_, _, paused, _)) = scene.game.animation_state(plant) {
            if let Err(error) = scene.game.pause_animation(plant, !paused) {
                eprintln!("[ANIMATION] Pause failed: {error}");
            } else {
                println!("[ANIMATION] {}", if paused { "resumed" } else { "paused" });
            }
        }
    }
    if input.just_pressed(KeyCode::Equal) || input.just_pressed(KeyCode::NumpadAdd) {
        scene.animation_speed = (scene.animation_speed + 0.25).min(4.0);
        let plant = scene.plant;
        let speed = scene.animation_speed;
        if let Err(error) = scene.game.set_animation_speed(plant, speed) {
            eprintln!("[ANIMATION] Speed failed: {error}");
        } else {
            println!("[ANIMATION] speed = {speed:.2}x");
        }
    }
    if input.just_pressed(KeyCode::Minus) || input.just_pressed(KeyCode::NumpadSubtract) {
        scene.animation_speed = (scene.animation_speed - 0.25).max(0.25);
        let plant = scene.plant;
        let speed = scene.animation_speed;
        if let Err(error) = scene.game.set_animation_speed(plant, speed) {
            eprintln!("[ANIMATION] Speed failed: {error}");
        } else {
            println!("[ANIMATION] speed = {speed:.2}x");
        }
    }
    if input.just_pressed(KeyCode::KeyR) {
        let plant = scene.plant;
        if let Err(error) = scene.game.play_animation(plant, "idle", true) {
            eprintln!("[ANIMATION] Reset failed: {error}");
        } else {
            scene.attack_active = false;
            println!("[ANIMATION] Reset to idle");
        }
    }
    // Retain the previous image before advancing. These draw lists are compact
    // snapshots, independent of the render command buffers.
    let before_parts = scene.game.draw_sprites(scene.plant).unwrap_or(&[]).to_vec();
    // `advance_seconds` accumulates real time, then runs 30Hz fixed simulation steps.
    // The renderer is never allowed to change the simulation rate.
    let steps = match scene.game.advance_seconds(time.delta_secs_f64(), 8) {
        Ok(steps) => steps,
        Err(error) => {
            eprintln!("[GRAPHICS] Simulation failed: {error}");
            exit.write(bevy::app::AppExit::Error(
                std::num::NonZeroU8::new(1).unwrap(),
            ));
            return;
        }
    };
    if steps > 0 {
        scene.previous_parts = before_parts;
        scene.current_parts = scene.game.draw_sprites(scene.plant).unwrap_or(&[]).to_vec();
    }
    // The shot is triggered by the real PAM command on frame 47, not by the
    // key press itself. A single non-looping attack emits one projectile.
    for event in scene.game.drain_animation_events() {
        if event.object == scene.plant && event.signal.name == "use_action" && scene.attack_active {
            let plant = scene.plant;
            let damage = scene.game.attack_damage(plant).unwrap_or(20.0);
            let spawn = projectile_spawn_position(&scene);
            match scene.game.fire_projectile_from(
                plant,
                spawn,
                (1.0, 0.0),
                damage,
                450.0,
                8.0,
                3.0,
                Some("physical".into()),
            ) {
                Ok(projectile) => {
                    println!(
                        "[COMBAT] PAM frame {} use_action -> projectile {:?}, damage {damage}, spawn=({:.1}, {:.1})",
                        event.signal.frame, projectile, spawn.x, spawn.y
                    );
                    let entity = commands
                        .spawn((
                            Sprite::from_color(Color::srgb(0.42, 0.88, 0.12), Vec2::splat(14.0)),
                            Transform::from_xyz(0.0, 0.0, 4.0),
                            ProjectileVisual,
                        ))
                        .id();
                    scene.projectile_visuals.insert(projectile, entity);
                }
                Err(error) => eprintln!("[COMBAT] Projectile spawn failed: {error}"),
            }
        }
    }
    // Return to idle after the final frame of the non-looping attack.
    if scene.attack_active
        && scene
            .game
            .animation_state(scene.plant)
            .is_some_and(|(_, playing, _, _)| !playing)
    {
        let plant = scene.plant;
        if let Err(error) = scene.game.play_animation(plant, "idle", true) {
            eprintln!("[ANIMATION] Could not return to idle: {error}");
        } else {
            scene.attack_active = false;
            println!("[ANIMATION] attack finished -> idle");
        }
    }
    // Projectile markers follow ECS WorldPosition, not independent Bevy physics.
    // Despawn the visual when the simulation removes the projectile.
    let projectile_ids: Vec<_> = scene.projectile_visuals.keys().copied().collect();
    for projectile in projectile_ids {
        let visual = scene.projectile_visuals[&projectile];
        if let Some(position) = scene.game.position(projectile) {
            if let Ok(mut transform) = projectile_query.get_mut(visual) {
                transform.translation.x = position.x - FIELD_CENTER_X;
                transform.translation.y = FIELD_CENTER_Y - position.y;
            }
        } else {
            commands.entity(visual).despawn();
            scene.projectile_visuals.remove(&projectile);
            println!(
                "[COMBAT] projectile {:?} removed (hit or expired)",
                projectile
            );
        }
    }
    if let Some(position) = scene.game.position(scene.zombie) {
        for mut transform in zombie_query.iter_mut() {
            transform.translation.x = position.x - FIELD_CENTER_X;
            transform.translation.y = FIELD_CENTER_Y - position.y;
        }
    }
    let plant_pos = scene
        .game
        .position(scene.plant)
        .unwrap_or(WorldPosition { x: 460., y: 350. });
    // Interpolate only stable PAM resources/layers. The visual layer lags one
    // simulation tick but never changes deterministic gameplay timing.
    let parts = if scene.previous_parts.is_empty() {
        scene.current_parts.clone()
    } else {
        pvz2_engine::visual::interpolate_draw_lists(
            &scene.previous_parts,
            &scene.current_parts,
            scene.game.interpolation_alpha() as f32,
        )
    };
    if !scene.has_atlas && !scene.printed_missing {
        println!(
            "[ATLAS] No verified UVs in atlas_manifest.toml: rendering colored PAM layer markers"
        );
        scene.printed_missing = true;
    }
    // The original PAM includes all costume options; game-specific selection
    // is a separate system. Do not draw all outfits on top of one another.
    let visible_parts: Vec<_> = parts
        .iter()
        .filter(|part| scene.show_costumes || !scene.hidden_variant_image_ids.contains(&part.resource_id))
        .collect();
    for (i, part) in visible_parts.iter().enumerate() {
        // Clone the small region descriptor before mutating the texture cache.
        // This releases the immutable borrow of `scene.atlas`.
        let mut rendered_size: Option<[f32; 2]> = None;
        let sprite = if let Some(region) = scene
            .atlas
            .resolve(&part.resource_id)
            .filter(|_| scene.show_textures)
            .cloned()
        {
            // AssetServer caches repeated loads. Keep handles in scene for future use.
            let texture = scene
                .textures
                .entry(region.texture.clone())
                .or_insert_with(|| asset_server.load(region.texture.clone()))
                .clone();
            // Atlas crop dimensions describe texture pixels, NOT the size of
            // the original image in PAM coordinates. They differ by density.
            let size = if scene.correct_pam_geometry {
                region.draw_size()
            } else {
                [region.rect[2], region.rect[3]]
            };
            rendered_size = if scene.correct_pam_geometry {
                Some(size)
            } else {
                None
            };
            Sprite {
                image: texture,
                rect: Some(Rect::from_corners(
                    Vec2::new(region.rect[0], region.rect[1]),
                    Vec2::new(
                        region.rect[0] + region.rect[2],
                        region.rect[1] + region.rect[3],
                    ),
                )),
                custom_size: Some(Vec2::new(size[0], size[1])),
                color: Color::srgba(part.color[0], part.color[1], part.color[2], part.color[3]),
                ..default()
            }
        } else {
            if scene.show_textures && scene.missing_resources.insert(part.resource_id.clone()) {
                eprintln!(
                    "[ATLAS] Missing mapping for PAM image: {}",
                    part.resource_id
                );
            }
            // Identifying each layer by stable resource ID makes fallback diagnostic.
            let hash = part
                .resource_id
                .bytes()
                .fold(0_u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
            let tint = Color::srgba(
                0.20 + (hash % 7) as f32 * 0.08,
                0.62,
                0.15 + (hash % 5) as f32 * 0.09,
                part.color[3].clamp(0.0, 1.0),
            );
            Sprite::from_color(tint, Vec2::splat(13.0))
        };
        // A general 2x2 affine can include shear. Sprite Transform only represents
        // translation/rotation/scale; decomposition here is approximate. Full fidelity
        // requires a custom quad/mesh renderer in a later version.
        // Bevy's Sprite origin is centred, but the composed PAM affine places
        // the image's top-left. The correction must be applied through the
        // full 2x2 affine (rotation, scale, shear), not a plain world offset.
        let m = match rendered_size {
            Some(size) => image_center_transform(part.transform, size),
            None => part.transform,
        };
        let sx = (m.a * m.a + m.b * m.b).sqrt();
        let sy = (m.c * m.c + m.d * m.d).sqrt();
        let angle = m.b.atan2(m.a);
        let transform = Transform {
            translation: Vec3::new(
                plant_pos.x - FIELD_CENTER_X + m.tx,
                FIELD_CENTER_Y - plant_pos.y - m.ty,
                3.0 + i as f32 * 0.001,
            ),
            rotation: Quat::from_rotation_z(-angle),
            scale: Vec3::new(sx.max(0.001), sy.max(0.001), 1.0),
        };
        if let Some(&entity) = scene.sprites.get(i) {
            if let Ok((mut current_transform, mut current_sprite)) = draw_query.get_mut(entity) {
                *current_transform = transform;
                *current_sprite = sprite;
            }
        } else {
            let entity = commands.spawn((sprite, transform)).id();
            scene.sprites.push(entity);
        }
    }
    for &entity in scene.sprites.iter().skip(visible_parts.len()) {
        commands.entity(entity).despawn();
    }
    scene.sprites.truncate(visible_parts.len());
}

fn main() {
    let scene = match initial_scene() {
        Ok(scene) => scene,
        Err(error) => {
            eprintln!("[GRAPHICS] Initialization failed: {error}");
            std::process::exit(1);
        }
    };
    println!("PvZ2 Engine 0.1.0-pre13 — animation controls, anchored fire, OBB-ready art path");
    App::new()
        .add_plugins(DefaultPlugins.set(bevy::asset::AssetPlugin { file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo/assets").into(), ..Default::default() }).set(WindowPlugin {
            primary_window: Some(Window {
                title: "PvZ2 Engine — pre13 animation control + anchored S fire".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_non_send(scene)
        .add_systems(Startup, setup)
        .add_systems(Update, update_preview)
        .run();
}
