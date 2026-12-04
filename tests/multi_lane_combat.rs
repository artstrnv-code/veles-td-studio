//! Real PAM combat regression fixtures. No graphics or real-time clock required.
use pvz2_engine::{
    Game, GameTick, WorldPosition,
    api::ObjectId,
    animated_combat::{AnimatedBattle, DuelConfig},
    animation_catalog::AnimationCatalog,
    foundation::GameEvent,
    visual::{AtlasResolver, AttachmentRegistry},
};
use std::path::Path;

struct Fixture {
    game: Game,
    battle: AnimatedBattle,
    catalog: AnimationCatalog,
    atlas: AtlasResolver,
    sockets: AttachmentRegistry,
}
impl Fixture {
    fn new() -> Self {
        let mut game = Game::new(GameTick::Hz30);
        game.definitions.add_toml(include_str!("../projects/pvz_demo/content/peashooter.toml")).unwrap();
        game.definitions.add_toml(include_str!("../projects/pvz_demo/content/browncoat.toml")).unwrap();
        let catalog = AnimationCatalog::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/projects/pvz_demo")),
            include_str!("../projects/pvz_demo/content/animations/original_combat.toml")).unwrap();
        let config = DuelConfig::from_toml(include_str!("../projects/pvz_demo/content/animated_duel.toml")).unwrap();
        let battle = AnimatedBattle::new(config).unwrap();
        let atlas = AtlasResolver::from_toml(include_str!("../projects/pvz_demo/content/atlas_manifest_exact.toml")).unwrap();
        let sockets = AttachmentRegistry::from_toml(include_str!("../projects/pvz_demo/content/animations/original_attachments.toml")).unwrap();
        Self { game, battle, catalog, atlas, sockets }
    }
    fn plant(&mut self, x: f32, y: f32, lane: i32) -> ObjectId {
        let id = self.catalog.spawn(&mut self.game, "base:peashooter", WorldPosition { x, y }).unwrap();
        self.battle.add_ranged(&mut self.game, id, lane).unwrap();
        id
    }
    fn zombie(&mut self, x: f32, y: f32, lane: i32) -> ObjectId {
        let id = self.catalog.spawn(&mut self.game, "base:browncoat", WorldPosition { x, y }).unwrap();
        self.battle.add_melee(&mut self.game, id, lane).unwrap();
        id
    }
    fn step(&mut self) -> usize {
        let report = self.battle.step(&mut self.game, &self.atlas, &self.sockets).unwrap();
        assert_eq!(report.missing_sockets, 0);
        report.projectiles.len()
    }
}

#[test]
fn shot_ignores_nearer_wrong_lane_even_with_overlapping_hitboxes() {
    let mut f = Fixture::new();
    let p = f.plant(320., 340., 0);
    // Same physical Y on purpose: isolate logical lane rather than geometry.
    let wrong_lane = f.zombie(660., 340., 1);
    let right_lane = f.zombie(825., 340., 0);
    f.battle.auto_shoot = false;
    f.battle.walking = false;
    f.battle.request_shot(p).unwrap();
    let shots: usize = (0..75).map(|_| f.step()).sum();
    assert_eq!(shots, 1);
    assert_eq!(f.game.health(wrong_lane), Some(190.));
    assert_eq!(f.game.health(right_lane), Some(170.));
}

#[test]
fn two_plants_fire_independently_but_ecs_advances_only_once() {
    let mut f = Fixture::new();
    let a = f.plant(320., 100., 0);
    let b = f.plant(320., 212., 1);
    let za = f.zombie(825., 100., 0);
    let zb = f.zombie(825., 212., 1);
    f.battle.auto_shoot = false;
    f.battle.walking = false;
    f.battle.request_shot(a).unwrap();
    f.battle.request_shot(b).unwrap();
    let start = f.game.tick_index();
    let shots: usize = (0..75).map(|_| f.step()).sum();
    assert_eq!(f.game.tick_index() - start, 75);
    assert_eq!(shots, 2);
    assert_eq!(f.game.health(za), Some(170.));
    assert_eq!(f.game.health(zb), Some(170.));
}

#[test]
fn two_zombies_eat_independently_and_ignore_other_lane() {
    let mut f = Fixture::new();
    let a = f.plant(320., 100., 0);
    let b = f.plant(320., 100., 1);
    let za = f.zombie(438., 100., 0);
    let zb = f.zombie(438., 100., 1);
    f.battle.auto_shoot = false;
    for _ in 0..90 { f.step(); }
    assert_eq!(f.battle.melee_target(za), Some(a));
    assert_eq!(f.battle.melee_target(zb), Some(b));
    assert_eq!(f.game.health(a), f.game.health(b));
    assert!(f.game.health(a).unwrap() < 300.);
    assert_eq!(f.game.position(za).unwrap().x, 438.);
    assert_eq!(f.game.position(zb).unwrap().x, 438.);
}

#[test]
fn melee_selects_nearest_and_retargets_after_plant_dies() {
    let mut f = Fixture::new();
    let far = f.plant(315., 340., 0);
    let near = f.plant(320., 340., 0);
    let z = f.zombie(430., 340., 0);
    f.battle.auto_shoot = false;
    f.step();
    assert_eq!(f.battle.melee_target(z), Some(near));
    f.game.damage_from(z, near, 300., None).unwrap();
    f.step();
    assert!(!f.game.contains(near));
    assert_eq!(f.battle.melee_target(z), Some(far));
    assert_eq!(f.game.logical_animation_state(z), Some("attack"));
}

#[test]
fn same_lane_shot_hits_front_zombie_before_back_zombie() {
    let mut f = Fixture::new();
    let p = f.plant(320., 340., 0);
    let back = f.zombie(825., 340., 0);
    let front = f.zombie(660., 340., 0);
    f.battle.auto_shoot = false;
    f.battle.walking = false;
    f.battle.request_shot(p).unwrap();
    for _ in 0..75 { f.step(); }
    assert_eq!(f.game.health(front), Some(170.));
    assert_eq!(f.game.health(back), Some(190.));
}

#[test]
fn projectile_snapshots_lane_even_if_owner_changes_lane_and_despawns() {
    let mut f = Fixture::new();
    let p = f.plant(320., 340., 0);
    let wrong = f.zombie(660., 340., 1);
    let right = f.zombie(825., 340., 0);
    f.battle.auto_shoot = false;
    f.battle.walking = false;
    f.battle.request_shot(p).unwrap();
    let mut shot = None;
    for _ in 0..40 {
        let report = f.battle.step(&mut f.game, &f.atlas, &f.sockets).unwrap();
        if let Some(id) = report.projectiles.first() { shot = Some(*id); break; }
    }
    let shot = shot.expect("original use_action creates projectile");
    assert_eq!(f.game.combat_lane(shot), Some(0));
    f.game.set_combat_lane(p, Some(1)).unwrap();
    f.game.despawn(p).unwrap();
    for _ in 0..75 { f.step(); }
    assert_eq!(f.game.health(wrong), Some(190.));
    assert_eq!(f.game.health(right), Some(170.));
    assert!(f.game.drain_events().iter().any(|event| matches!(event,
        GameEvent::ProjectileHit { projectile, target } if *projectile == shot && *target == right)));
}

#[test]
fn duplicate_registration_and_unknown_shot_are_rejected() {
    let mut f = Fixture::new();
    let p = f.plant(320., 340., 0);
    assert!(f.battle.add_ranged(&mut f.game, p, 1).is_err());
    assert!(f.battle.add_melee(&mut f.game, p, 1).is_err());
    assert!(f.battle.request_shot(ObjectId(9999)).is_err());
    assert_eq!(f.game.combat_lane(p), Some(0));
}
