//! Visual integration test, uses a deliberately SYNTHETIC PAM fixture.
//! Run: cargo run --features graphics --example zombie_pam_visual
//! A: attack / D: death / W: walk toggle / R: reset / Esc: exit.
use bevy::prelude::*;
use pvz2_engine::{Game, GameTick, WorldPosition, animation_catalog::AnimationCatalog, api::ObjectId};
use std::{collections::HashMap, path::Path};

struct ZombieScene { game: Game, zombie: ObjectId, figures: Vec<Entity>, walking: bool }
#[derive(Component)] struct PamPart;
fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((Sprite::from_color(Color::srgb(0.17,0.27,0.17), Vec2::new(1100.,520.)), Transform::from_xyz(0.,0.,-10.)));
    for x in 0..9 {
        commands.spawn((Sprite::from_color(Color::srgba(0.8,0.95,0.7,0.10), Vec2::new(1.,500.)), Transform::from_xyz(-500.+x as f32*125.,0.,-9.)));
    }
    println!("Synthetic PAM zombie preview: W walk/stop | A attack | D death | R reset | Esc exit");
}
fn update(mut commands: Commands, input: Res<ButtonInput<KeyCode>>, time: Res<Time>,
    mut exit: MessageWriter<bevy::app::AppExit>, mut scene: NonSendMut<ZombieScene>) {
    if input.just_pressed(KeyCode::Escape) { exit.write(bevy::app::AppExit::Success); }
    if input.just_pressed(KeyCode::KeyW) {
        scene.walking = !scene.walking;
        let id = scene.zombie;
        // Read walking before mutably borrowing the game field.
        let direction_x = if scene.walking { -1.0 } else { 0.0 };
        let _ = scene.game.set_direction(id, direction_x, 0.0);
    }
    if input.just_pressed(KeyCode::KeyA) {
        let id = scene.zombie;
        let _ = scene.game.set_animation_state(id,"attack",false);
    }
    if input.just_pressed(KeyCode::KeyD) {
        let id = scene.zombie;
        let _ = scene.game.set_animation_state(id,"death",false);
    }
    if input.just_pressed(KeyCode::KeyR) {
        let id = scene.zombie;
        scene.walking = false;
        let _ = scene.game.set_direction(id,0.,0.);
        let _ = scene.game.set_animation_state(id,"idle",true);
    }
    if let Err(err) = scene.game.advance_seconds(time.delta_secs_f64(), 8) {
        eprintln!("Simulation error: {err}");
        exit.write(bevy::app::AppExit::Success);
        return;
    }
    // Simple debug visual adapter: renders every part of the PAM draw list.
    // The fixture contains colored rectangles, not copyrighted Zombie sprite art.
    for entity in scene.figures.drain(..) { commands.entity(entity).despawn(); }
    let id = scene.zombie;
    let Some(position) = scene.game.position(id) else {return;};
    let parts = scene.game.draw_sprites(id).unwrap_or(&[]).to_vec();
    let appearance: HashMap<&str, ([f32;2],Color)> = [
        ("head", ([56.,56.], Color::srgb(0.65,0.77,0.48))),
        ("torso", ([48.,75.], Color::srgb(0.42,0.30,0.25))),
        ("left_arm", ([14.,56.], Color::srgb(0.60,0.72,0.46))),
        ("right_arm", ([14.,56.], Color::srgb(0.60,0.72,0.46))),
        ("left_leg", ([19.,65.], Color::srgb(0.28,0.31,0.39))),
        ("right_leg", ([19.,65.], Color::srgb(0.28,0.31,0.39))),
        ("eyes", ([19.,10.], Color::srgb(0.93,0.91,0.76))),
    ].into_iter().collect();
    for (index, part) in parts.iter().enumerate() {
        let Some(name) = part.resource_id.strip_prefix("fixture|") else {continue};
        let Some((size, color)) = appearance.get(name) else {continue};
        let t = part.transform;
        // The fixture uses centered local parts; rotation is derived from PAM matrix.
        let entity = commands.spawn((
            Sprite::from_color(*color, Vec2::new(size[0],size[1])),
            Transform::from_xyz(position.x-640.+t.tx,360.-position.y-t.ty,index as f32*0.05)
                .with_rotation(Quat::from_rotation_z(-t.b.atan2(t.a))),
            PamPart,
        )).id();
        scene.figures.push(entity);
    }
}
fn main() {
    let mut game=Game::new(GameTick::Hz30);
    game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).expect("zombie definition");
    let root=Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo"));
    let catalog=AnimationCatalog::load(root,include_str!("../projects/pvz_demo/content/animations/zombie_fixture_catalog.toml"))
        .expect("synthetic PAM fixture");
    let zombie=catalog.spawn(&mut game,"base:browncoat",WorldPosition{x:720.,y:350.})
        .expect("spawn zombie");
    game.set_direction(zombie,-1.,0.).expect("direction");
    let scene=ZombieScene{game,zombie,figures:Vec::new(),walking:true};
    let mut app=App::new();
    app.add_plugins(DefaultPlugins.set(bevy::asset::AssetPlugin { file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo/assets").into(), ..Default::default() }).set(WindowPlugin{primary_window:Some(Window{
        title:"VelesTDstudio pre23 — Zombie PAM fixture".into(),resolution:(1100,650).into(), ..default()
    }), ..default()}));
    app.insert_non_send(scene);
    app.add_systems(Startup,setup);
    app.add_systems(Update,update);
    app.run();
}
