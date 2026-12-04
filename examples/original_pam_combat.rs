//! Visual combat integration: real PvZ2 Peashooter & gameplay ZombieTutorial PAMs.
//! Run from the project root:
//!   cargo run --features graphics --example original_pam_combat
//! S = shoot, Space = auto fire, W = move zombie; eating is automatic.
//! P = plant under cursor, L = playable level, R = restart, C/B = duel, M = multi-lane.
//! S/Space/W/D are debug controls outside the playable level; Esc = quit.
use bevy::{prelude::*, asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology}, sprite_render::AlphaMode2d,
    text::FontSize, window::PrimaryWindow, ui::Pressed, ui_widgets::Button as UiButton};
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    board_level::{BoardConfig, BoardLevel, PlantResult, LevelStatus},
    animation_catalog::AnimationCatalog,
    animated_combat::{AnimatedBattle, DuelConfig},
    foundation::GameEvent,
    equipment::DamageAppearance,
    api::ObjectId,
    visual::{AtlasResolver, AttachmentRegistry, PamQuad, pam_affine_quad},
};
use std::{collections::{HashMap, HashSet}, path::Path};

const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 720.0;

type PartKey = (ObjectId, Vec<u32>, String);

/// A persistent rendering slot. Mesh and material assets are updated in place
/// when PAM frames advance, rather than allocating new GPU assets each frame.
struct RenderPart {
    entity: Entity,
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

#[derive(Component)]
struct RestartConeButton;
#[derive(Component)]
struct BoardOverlay;
#[derive(Component)]
struct BoardCursor;
#[derive(Component)]
struct BoardHud;

struct Scene {
    game: Game,
    catalog: AnimationCatalog,
    level: Option<BoardLevel>,
    actors: Vec<ObjectId>,
    zombies: Vec<ObjectId>,
    multi_mode: bool,
    atlas: AtlasResolver,
    textures: HashMap<String, Handle<Image>>,
    parts: HashMap<PartKey, RenderPart>,
    projectile_sprites: Vec<Entity>,
    attachments: AttachmentRegistry,
    cone_mode: bool,
    appearance: DamageAppearance,
    hit_flash: HashMap<ObjectId, f32>,
    combat: AnimatedBattle,
    missing: std::collections::HashSet<String>,
    geometry_warnings: std::collections::HashSet<String>,
    projectiles: Vec<ObjectId>,
}

#[derive(serde::Deserialize)]
struct DemoLayout { actors: Vec<DemoActor> }
#[derive(serde::Deserialize)]
struct DemoActor {
    role: DemoRole,
    definition: String,
    lane: i32,
    position: [f32; 2],
    #[serde(default)]
    cone: bool,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum DemoRole { Ranged, Melee }

fn build_scene(cone_mode: bool, multi_mode: bool, level_mode: bool) -> Result<Scene, String> {
    let project = pvz2_engine::project::ProjectRuntime::load(
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
    ).map_err(|e| e.to_string())?;
    let mut game = project.game;
    let mut catalog = AnimationCatalog::load(
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
        include_str!("../projects/pvz_demo/content/animations/original_combat.toml"),
    )?;
    catalog.alias("base:conehead", "base:browncoat").map_err(|e| e.to_string())?;
    let appearance = DamageAppearance::from_toml(include_str!("../projects/pvz_demo/content/cone_damage.toml"))
        .map_err(|e| e.to_string())?;
    let attachments = AttachmentRegistry::from_toml(
        include_str!("../projects/pvz_demo/content/animations/original_attachments.toml"))?;
    let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest_exact.toml"))?;
    let config = DuelConfig::from_toml(include_str!("../projects/pvz_demo/content/animated_duel.toml"))
        .map_err(|e| e.to_string())?;
    let mut combat = AnimatedBattle::new(config).map_err(|e| e.to_string())?;
    let level = if level_mode {
        let config = BoardConfig::from_toml(include_str!("../projects/pvz_demo/content/board_level_demo.toml"))
            .map_err(|e| e.to_string())?;
        Some(BoardLevel::new(config, &mut game, &catalog, GameTick::Hz30).map_err(|e| e.to_string())?)
    } else { None };
    let layout = if level_mode {
        DemoLayout { actors: Vec::new() }
    } else if multi_mode {
        toml::from_str::<DemoLayout>(include_str!("../projects/pvz_demo/content/multi_lane_demo.toml"))
            .map_err(|e| e.to_string())?
    } else {
        DemoLayout { actors: vec![
            DemoActor { role: DemoRole::Ranged, definition: "base:peashooter".into(),
                lane: 0, position: [320., 340.], cone: false },
            DemoActor { role: DemoRole::Melee, definition: "base:browncoat".into(),
                lane: 0, position: [825., 340.], cone: false },
        ] }
    };
    let mut actors = Vec::new();
    let mut zombies = Vec::new();
    for actor in layout.actors {
        let [x, y] = actor.position;
        let id = catalog.spawn(&mut game, &actor.definition, WorldPosition { x, y })
            .map_err(|e| e.to_string())?;
        actors.push(id);
        match actor.role {
            DemoRole::Ranged => combat.add_ranged(&mut game, id, actor.lane)
                .map_err(|e| e.to_string())?,
            DemoRole::Melee => {
                combat.add_melee(&mut game, id, actor.lane).map_err(|e| e.to_string())?;
                game.set_direction(id, -1., 0.).map_err(|e| e.to_string())?;
                if cone_mode || actor.cone { appearance.equip(&mut game, id).map_err(|e| e.to_string())?; }
                appearance.sync(&mut game, id).map_err(|e| e.to_string())?;
                zombies.push(id);
            }
        }
    }
    Ok(Scene {
        game, catalog, level, actors, zombies, multi_mode, atlas,
        textures: HashMap::new(), parts: HashMap::new(),
        projectile_sprites: Vec::new(), attachments, cone_mode, appearance, hit_flash: HashMap::new(),
        combat, missing: Default::default(),
        geometry_warnings: Default::default(), projectiles: Vec::new(),
    })
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_color(Color::srgb(0.10, 0.16, 0.10), Vec2::new(1200., 620.)),
        Transform::from_xyz(0., 0., -10.),
    ));
    for lane in 0..5 {
        commands.spawn((
            Sprite::from_color(
                if lane % 2 == 0 { Color::srgb(0.22, 0.36, 0.20) }
                else { Color::srgb(0.17, 0.30, 0.18) },
                Vec2::new(1170., 111.),
            ),
            Transform::from_xyz(0., (lane as f32 - 2.) * 112., -9.),
        ));
    }
    let config = BoardConfig::from_toml(include_str!("../projects/pvz_demo/content/board_level_demo.toml"))
        .expect("board layout must be valid");
    let g = &config.board;
    for row in 0..g.rows {
        commands.spawn((BoardOverlay,
            Sprite::from_color(if row % 2 == 0 { Color::srgb(0.22, 0.36, 0.20) }
                else { Color::srgb(0.17, 0.30, 0.18) },
                Vec2::new(g.right()-g.left, g.cell_height)),
            Transform::from_xyz((g.left+g.right())*0.5-WIDTH*0.5,
                HEIGHT*0.5-g.top-(row as f32+0.5)*g.cell_height, -8.)));
    }
    for column in 0..=g.columns {
        commands.spawn((BoardOverlay, Sprite::from_color(Color::srgba(0.85, 0.95, 0.80, 0.24),
            Vec2::new(1., g.bottom()-g.top)),
            Transform::from_xyz(g.left+column as f32*g.cell_width-WIDTH*0.5,
                HEIGHT*0.5-(g.top+g.bottom())*0.5, -7.)));
    }
    for row in 0..=g.rows {
        commands.spawn((BoardOverlay, Sprite::from_color(Color::srgba(0.85, 0.95, 0.80, 0.24),
            Vec2::new(g.right()-g.left, 1.)),
            Transform::from_xyz((g.left+g.right())*0.5-WIDTH*0.5,
                HEIGHT*0.5-g.top-row as f32*g.cell_height, -7.)));
    }
    commands.spawn((BoardCursor, Sprite::from_color(Color::srgba(0.85, 1., 0.6, 0.18),
        Vec2::new(g.cell_width-2., g.cell_height-2.)), Transform::from_xyz(0., 0., -6.), Visibility::Hidden));
    commands.spawn((BoardHud, Text::new(""), TextFont { font_size: FontSize::Px(19.), ..default() },
        TextColor(Color::WHITE), Node { position_type: PositionType::Absolute,
            top: Val::Px(14.), left: Val::Px(300.), ..default() }));
    // An actual clickable Bevy UI button, not just a keyboard shortcut.
    commands.spawn((
        UiButton,
        RestartConeButton,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(14.),
            left: Val::Px(14.),
            padding: UiRect::all(Val::Px(12.)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.12, 0.20, 0.13, 0.92)),
    )).with_children(|parent| {
        parent.spawn((
            Text::new("Restart: Conehead [C]"),
            TextFont { font_size: FontSize::Px(18.), ..default() },
            TextColor(Color::WHITE),
        ));
    });
    println!("Playable board: P plant under cursor | L level | R restart | B/C/M debug scenes");
    println!("Real PvZ2 PAM combat: S fire | Space auto | W walking | automatic bite | D debug defeat all | R restart | C Conehead duel | B normal duel | M multi-lane | Esc exit");
    println!("Asset mapping: 41 gameplay zombie + 37 peashooter images from original RSB RTON metadata");
}

/// Destroy dynamic rendering assets as well as ECS entities on reset.
fn cleanup_visuals(scene: &mut Scene, commands: &mut Commands,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<ColorMaterial>) {
    for (_, part) in scene.parts.drain() {
        commands.entity(part.entity).despawn();
        meshes.remove(part.mesh.id());
        materials.remove(part.material.id());
    }
    for entity in scene.projectile_sprites.drain(..) { commands.entity(entity).despawn(); }
}

/// Rebuild simulation state, clearing projectiles and all old PAM part meshes.
fn restart(scene: &mut Scene, commands: &mut Commands,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<ColorMaterial>,
    cone_mode: bool, multi_mode: bool, level_mode: bool) {
    match build_scene(cone_mode, multi_mode, level_mode) {
        Ok(fresh) => {
            cleanup_visuals(scene, commands, meshes, materials);
            *scene = fresh;
            println!("[RESET] {}", if level_mode { "Board level" } else if multi_mode { "Multi-lane" } else if cone_mode { "Conehead" } else { "Browncoat" });
        }
        Err(e) => eprintln!("[RESET] {e}"),
    }
}

/// The same command is reachable from a Bevy UI button and the C hotkey.
fn cone_button(
    buttons: Query<(), (Added<Pressed>, With<RestartConeButton>)>,
    mut commands: Commands,
    mut scene: NonSendMut<Scene>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Pressed is inserted when a button is pressed, and removed on release.
    // Added runs this action once per press, rather than once per held frame.
    if !buttons.is_empty() {
        restart(&mut scene, &mut commands, &mut meshes, &mut materials, true, false, false);
    }
}

fn mesh_from_quad(quad: &PamQuad) -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, quad.positions.to_vec());
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, quad.uv.to_vec());
    mesh.insert_indices(Indices::U32(quad.indices.to_vec()));
    mesh
}

fn update(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    assets: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut exit: MessageWriter<bevy::app::AppExit>,
    mut scene: NonSendMut<Scene>,
) {
    // Split fields through a plain Rust reference, not Bevy NonSendMut.
    let scene = &mut *scene;
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(bevy::app::AppExit::Success);
        return;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        restart(scene, &mut commands, &mut meshes, &mut materials, true, false, false);
    } else if keys.just_pressed(KeyCode::KeyB) {
        restart(scene, &mut commands, &mut meshes, &mut materials, false, false, false);
    } else if keys.just_pressed(KeyCode::KeyM) {
        restart(scene, &mut commands, &mut meshes, &mut materials, false, true, false);
    } else if keys.just_pressed(KeyCode::KeyL) {
        restart(scene, &mut commands, &mut meshes, &mut materials, false, false, true);
    } else if keys.just_pressed(KeyCode::KeyR) {
        let (cone_mode, multi_mode, level_mode) = (scene.cone_mode, scene.multi_mode, scene.level.is_some());
        restart(scene, &mut commands, &mut meshes, &mut materials, cone_mode, multi_mode, level_mode);
    }
    if let Some(level) = &mut scene.level {
        if keys.just_pressed(KeyCode::Space) {
            let paused = level.status(&scene.game) != LevelStatus::Paused;
            if let Err(error) = level.set_paused(&mut scene.game, paused) { eprintln!("[PAUSE] {error}"); }
        }
        if keys.just_pressed(KeyCode::KeyP) {
            if let Some([x,y]) = cursor_game_position(&windows) {
                if let Some(cell) = level.geometry().cell_at(x,y) {
                    match level.plant(&mut scene.game, &mut scene.combat, &scene.catalog, cell) {
                        Ok(PlantResult::Planted(id)) => {
                            scene.actors.push(id);
                            println!("[PLANT] {:?} row={} column={} sun={}", id, cell.row, cell.column, level.sun(&scene.game));
                        }
                        Ok(other) => println!("[PLANT] {:?}", other),
                        Err(error) => eprintln!("[PLANT] {error}"),
                    }
                }
            }
        }
    } else {
        if keys.just_pressed(KeyCode::Space) {
            scene.combat.auto_shoot = !scene.combat.auto_shoot;
            println!("[SHOOT] auto={}", scene.combat.auto_shoot);
        }
        if keys.just_pressed(KeyCode::KeyS) { scene.combat.request_all_shots(); }
        if keys.just_pressed(KeyCode::KeyW) {
            scene.combat.walking = !scene.combat.walking;
        }
        if keys.just_pressed(KeyCode::KeyD) {
            for id in scene.zombies.iter().copied() {
                if let Err(error) = scene.combat.defeat_melee(&mut scene.game, id) {
                    eprintln!("[COMBAT] {error}");
                }
            }
        }
    }
    let result = if let Some(level) = &mut scene.level {
        level.advance(&mut scene.game, &mut scene.combat, &scene.catalog, &scene.appearance,
            &scene.atlas, &scene.attachments, time.delta_secs() as f64, 8)
            .map(|report| (report.zombies, report.projectiles, report.missing_sockets))
    } else {
        scene.combat.advance(&mut scene.game, time.delta_secs() as f64, 8, &scene.atlas, &scene.attachments)
            .map(|report| (Vec::new(), report.projectiles, report.missing_sockets))
    };
    let (spawned, projectiles, missing_sockets) = match result {
        Ok(report) => report,
        Err(error) => {
            eprintln!("[COMBAT] {error}");
            exit.write(bevy::app::AppExit::Success);
            return;
        }
    };
    if missing_sockets > 0 { eprintln!("[SHOT] muzzle socket absent"); }
    scene.actors.extend(spawned.iter().copied());
    scene.zombies.extend(spawned);
    scene.projectiles.extend(projectiles);
    // Report actual domain events (not render-based approximations). Drain to
    // prevent an unbounded queue during a long-running visual test.
    // Hit feedback is presentation-only; the simulation never depends on render FPS.
    scene.hit_flash.retain(|_, remaining| {
        *remaining -= time.delta_secs();
        *remaining > 0.
    });
    let mut appearance_dirty = HashSet::new();
    for event in scene.game.drain_events() {
        match event {
            GameEvent::Damage { source, target, amount } => {
                if amount > 0. {
                    scene.hit_flash.insert(target, 0.12);
                    if scene.zombies.contains(&target) { appearance_dirty.insert(target); }
                }
                if amount <= 0. { continue; }
                let name = if scene.zombies.contains(&target) { "Zombie" } else { "Peashooter" };
                println!("[DAMAGE] {:?} -> {} {:?}: {:.1}, HP {:.1}", source, name, target,
                    amount, scene.game.health(target).unwrap_or(0.));
            }
            GameEvent::ArmorDamaged { target, key, amount, remaining, max, .. } => {
                println!("[ARMOR] {:?} {}: -{:.1}, {:.1}/{:.1}", target, key, amount, remaining, max);
                scene.hit_flash.insert(target, 0.12);
                if scene.zombies.contains(&target) { appearance_dirty.insert(target); }
            }
            GameEvent::ArmorBroken { target, key, .. } => println!("[ARMOR BROKEN] {:?} {}", target, key),
            GameEvent::Died(id) => println!("[DIED] {:?}", id),
            GameEvent::ProjectileHit { projectile, target } =>
                println!("[HIT] {:?} -> {:?}", projectile, target),
            _ => {}
        }
    }
    for id in appearance_dirty {
        if let Err(e) = scene.appearance.sync(&mut scene.game, id) {
            eprintln!("[APPEARANCE] {e}");
        }
    }
    let game = &scene.game;
    scene.actors.retain(|id| game.contains(*id));
    scene.zombies.retain(|id| game.contains(*id));
    // Update stable meshes for every visible PAM layer. Mesh2d vertices contain
    // exact affine positions; Bevy Transform sets only draw-order depth.
    let mut seen: HashSet<PartKey> = HashSet::new();
    // Draw rows back-to-front, then by stable ID within a row.
    let mut ordered: Vec<_> = scene.actors.iter().copied()
        .filter_map(|id| scene.game.position(id).map(|pos| (pos.y, id)))
        .collect();
    ordered.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.0.cmp(&b.1.0)));
    for (actor_index, (_, id)) in ordered.into_iter().enumerate() {
        let Some(position) = scene.game.position(id) else { continue };
        let draw_list = scene.game.draw_sprites(id).unwrap_or(&[]).to_vec();
        for (layer_index, part) in draw_list.iter().enumerate() {
            let Some(region) = scene.atlas.resolve(&part.resource_id).cloned() else {
                if scene.missing.insert(part.resource_id.clone()) {
                    eprintln!("[ATLAS] Unmapped image: {}", part.resource_id);
                }
                continue;
            };
            let handle = scene.textures.entry(region.texture.clone())
                .or_insert_with(|| assets.load(region.texture.clone())).clone();
            // Atlas UVs are measured in actual PNG pixels, not PAM logical units.
            // The texture is loaded asynchronously and may not be available yet.
            let Some(texture) = images.get(&handle) else { continue };
            let size = [texture.texture_descriptor.size.width as f32, texture.texture_descriptor.size.height as f32];
            let quad = match pam_affine_quad(part, &region, size,
                    [position.x, position.y], [WIDTH, HEIGHT]) {
                Ok(value) => value,
                Err(e) => {
                    if scene.geometry_warnings.insert(part.resource_id.clone()) {
                        eprintln!("[PAM GEOMETRY] {e}");
                    }
                    continue;
                }
            };
            let key = (id, part.layer_order.clone(), part.resource_id.clone());
            seen.insert(key.clone());
            // Preserve authored color and alpha, briefly tinting the hit actor red.
            let flash = if scene.hit_flash.contains_key(&id) { 0.45 } else { 1. };
            let color = Color::srgba(part.color[0], part.color[1] * flash,
                part.color[2] * flash, part.color[3]);
            let depth = 4. * (actor_index as f32 / scene.actors.len().max(1) as f32) + layer_index as f32 * 0.00001;
            if let Some(visual) = scene.parts.get(&key) {
                if let Some(mut mesh) = meshes.get_mut(&visual.mesh) {
                    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, quad.positions.to_vec());
                    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, quad.uv.to_vec());
                    mesh.insert_indices(Indices::U32(quad.indices.to_vec()));
                }
                if let Some(mut material) = materials.get_mut(&visual.material) {
                    material.color = color;
                    material.texture = Some(handle);
                }
                commands.entity(visual.entity).insert(Transform::from_xyz(0., 0., depth));
            } else {
                let mesh = meshes.add(mesh_from_quad(&quad));
                let material = materials.add(ColorMaterial {
                    color, texture: Some(handle), alpha_mode: AlphaMode2d::Blend, ..default()
                });
                let entity = commands.spawn((
                    Mesh2d(mesh.clone()),
                    MeshMaterial2d(material.clone()),
                    Transform::from_xyz(0., 0., depth),
                )).id();
                scene.parts.insert(key, RenderPart { entity, mesh, material });
            }
        }
    }
    // Frames can remove parts or switch costumes; reclaim those assets immediately.
    scene.parts.retain(|key, visual| {
        if seen.contains(key) { return true; }
        commands.entity(visual.entity).despawn();
        meshes.remove(visual.mesh.id());
        materials.remove(visual.material.id());
        false
    });
    for entity in scene.projectile_sprites.drain(..) { commands.entity(entity).despawn(); }
    // Each real projectile advances and collides in Game (not Bevy physics).
    let surviving: Vec<_> = scene.projectiles.iter().copied()
        .filter(|id| scene.game.position(*id).is_some()).collect();
    scene.projectiles = surviving;
    let projectile_ids = scene.projectiles.clone();
    for id in projectile_ids {
        if let Some(pos) = scene.game.position(id) {
            let entity = commands.spawn((
                Sprite {
                    image: assets.load("projectiles/pea.png"),
                    // Native atlas crop is 50x46; scale to fit the 12-unit hit radius.
                    custom_size: Some(Vec2::new(26., 24.)),
                    ..default()
                },
                Transform::from_xyz(pos.x - WIDTH * 0.5, HEIGHT * 0.5 - pos.y, 5.),
            )).id();
            scene.projectile_sprites.push(entity);
        }
    }
}

/// Map the fixed camera viewport into top-down game coordinates.
fn cursor_game_position(windows: &Query<&Window, With<PrimaryWindow>>) -> Option<[f32; 2]> {
    let window = windows.iter().next()?;
    let point = window.cursor_position()?;
    if window.width() <= 0. || window.height() <= 0. { return None; }
    Some([point.x * WIDTH / window.width(), point.y * HEIGHT / window.height()])
}

fn level_ui(scene: NonSend<Scene>, windows: Query<&Window, With<PrimaryWindow>>,
    mut overlays: Query<&mut Visibility, (With<BoardOverlay>, Without<BoardCursor>)>,
    mut cursor: Query<(&mut Transform, &mut Visibility), (With<BoardCursor>, Without<BoardOverlay>)>,
    mut hud: Query<&mut Text, With<BoardHud>>) {
    let active = scene.level.is_some();
    for mut visible in &mut overlays { *visible = if active { Visibility::Visible } else { Visibility::Hidden }; }
    for mut text in &mut hud {
        text.0 = if let Some(level) = &scene.level {
            let status = match level.status(&scene.game) {
                LevelStatus::Running => "P: plant | Space: pause",
                LevelStatus::Paused => "PAUSED | Space: resume",
                LevelStatus::Victory => "VICTORY! R: restart",
                LevelStatus::Defeat => "DEFEAT! R: restart",
            };
            format!("Sun: {} | Cost: {} | Pending: {} | {:.1}s | {}",
                level.sun(&scene.game), level.plant_cost(), level.pending(&scene.game), level.elapsed_seconds(&scene.game), status)
        } else { "L: playable level | B/C: duel | M: multi-lane".into() };
    }
    for (mut transform, mut visible) in &mut cursor {
        *visible = Visibility::Hidden;
        if let (Some(level), Some([x,y])) = (&scene.level, cursor_game_position(&windows)) {
            if level.status(&scene.game) != LevelStatus::Running { continue; }
            if let Some(cell) = level.geometry().cell_at(x,y) {
                if level.occupant(cell, &scene.game).is_none() && level.sun(&scene.game) >= level.plant_cost() {
                    if let Some(center) = level.geometry().center(cell) {
                        transform.translation.x = center.x-WIDTH*0.5;
                        transform.translation.y = HEIGHT*0.5-center.y;
                        *visible = Visibility::Visible;
                    }
                }
            }
        }
    }
}

fn main() {
    let scene = build_scene(false, false, true).expect("original PAM combat resources must load");
    App::new()
        .add_plugins(DefaultPlugins.set(bevy::asset::AssetPlugin { file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo/assets").into(), ..Default::default() }).set(WindowPlugin {
            primary_window: Some(Window {
                title: "VelesTDstudio pre46 - Playable board [P]".into(),
                resolution: (1280, 720).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_non_send(scene)
        .add_systems(Startup, setup)
        .add_systems(Update, (cone_button, update, level_ui).chain())
        .run();
}
