//! Animation core. No Bevy, Lua, or filesystem dependency.
//! Authoring clips are baked into frame snapshots once; playback is read-only.
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Affine2 {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}
impl Default for Affine2 {
    fn default() -> Self {
        Self::IDENTITY
    }
}
impl Affine2 {
    pub const IDENTITY: Self = Self {
        a: 1.,
        b: 0.,
        c: 0.,
        d: 1.,
        tx: 0.,
        ty: 0.,
    };
    pub fn multiply(self, rhs: Self) -> Self {
        Self {
            a: self.a * rhs.a + self.c * rhs.b,
            b: self.b * rhs.a + self.d * rhs.b,
            c: self.a * rhs.c + self.c * rhs.d,
            d: self.b * rhs.c + self.d * rhs.d,
            tx: self.a * rhs.tx + self.c * rhs.ty + self.tx,
            ty: self.b * rhs.tx + self.d * rhs.ty + self.ty,
        }
    }
    pub fn from_pam(values: &[f32]) -> Result<Self, String> {
        let t = match values {
            [x, y] => Self {
                tx: *x,
                ty: *y,
                ..Self::IDENTITY
            },
            // Compact PAM transform: angle (radians), x, y.
            [angle, x, y] => Self {
                a: angle.cos(),
                b: angle.sin(),
                c: -angle.sin(),
                d: angle.cos(),
                tx: *x,
                ty: *y,
            },
            [a, b, c, d, x, y] => Self {
                a: *a,
                b: *b,
                c: *c,
                d: *d,
                tx: *x,
                ty: *y,
            },
            _ => return Err(format!("unsupported PAM affine length {}", values.len())),
        };
        if [t.a, t.b, t.c, t.d, t.tx, t.ty]
            .iter()
            .any(|n| !n.is_finite())
        {
            return Err("non-finite transform".into());
        }
        Ok(t)
    }
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum ResourceRef {
    Image(usize),
    Sprite(usize),
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct LayerState {
    pub resource: ResourceRef,
    pub transform: Affine2,
    pub color: [f32; 4],
    pub additive: bool,
    pub time_scale: f32,
    pub start_frame: usize,
    pub sprite_frame_override: Option<usize>,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FrameEvent {
    pub name: String,
    pub payload: String,
}
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct FrameSnapshot {
    pub layers: Vec<(u32, LayerState)>,
    pub events: Vec<FrameEvent>,
    pub label: Option<String>,
    pub stop: bool,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SpriteTimeline {
    pub name: String,
    pub fps: f32,
    pub frames: Vec<FrameSnapshot>,
    pub labels: HashMap<String, usize>,
}
impl SpriteTimeline {
    pub fn new(
        name: impl Into<String>,
        fps: f32,
        frames: Vec<FrameSnapshot>,
    ) -> Result<Self, String> {
        if !fps.is_finite() || fps <= 0.0 || frames.is_empty() {
            return Err("timeline needs positive fps and frames".into());
        }
        let mut labels = HashMap::new();
        for (index, frame) in frames.iter().enumerate() {
            if let Some(label) = &frame.label {
                labels.insert(label.clone(), index);
            }
        }
        Ok(Self {
            name: name.into(),
            fps,
            frames,
            labels,
        })
    }
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ImageAsset {
    pub resource_id: String,
    pub initial_transform: Affine2,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AnimationAsset {
    pub images: Vec<ImageAsset>,
    pub sprites: Vec<SpriteTimeline>,
    pub main: SpriteTimeline,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DrawSprite {
    pub resource_id: String,
    pub transform: Affine2,
    pub color: [f32; 4],
    pub additive: bool,
    pub layer_order: Vec<u32>,
    /// Nested PAM sprite names that contain this image, from outermost to innermost.
    /// Used for generic animation attachment points and costume selectors.
    pub sprite_path: Vec<String>,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AnimationSignal {
    pub name: String,
    pub payload: String,
    pub frame: usize,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AnimationPlayer {
    pub asset: Arc<AnimationAsset>,
    pub frame: usize,
    pub elapsed: f64,
    pub speed: f32,
    pub looping: bool,
    pub playing: bool,
    pub paused: bool,
    pub end_frame: usize,
    /// First frame of the active clip; independent of overlapping labels.
    pub start_frame: usize,
    pending: Vec<AnimationSignal>,
    /// Disabled named nested sprites. Visibility belongs to the player, not the shared PAM asset.
    hidden_sprites: HashSet<String>,
}
impl AnimationPlayer {
    pub(crate) fn validate_checkpoint(&self) -> Result<(), String> {
        let asset = &self.asset;
        for timeline in std::iter::once(&asset.main).chain(asset.sprites.iter()) {
            if timeline.frames.is_empty() || !timeline.fps.is_finite() || timeline.fps <= 0.
                || timeline.labels.values().any(|&i| i >= timeline.frames.len()) { return Err("invalid checkpoint timeline".into()); }
            for frame in &timeline.frames {
                for (_, layer) in &frame.layers {
                    let valid = match layer.resource { ResourceRef::Image(i) => i < asset.images.len(), ResourceRef::Sprite(i) => i < asset.sprites.len() };
                    if !valid { return Err("invalid checkpoint animation resource".into()); }
                }
            }
        }
        if self.start_frame > self.frame || self.frame > self.end_frame || self.end_frame >= asset.main.frames.len()
            || !self.elapsed.is_finite() || self.elapsed < 0. || !self.speed.is_finite() || self.speed < 0. {
            return Err("invalid checkpoint playback state".into());
        }
        Ok(())
    }
    pub fn new(asset: Arc<AnimationAsset>) -> Self {
        let end_frame = asset.main.frames.len() - 1;
        Self {
            asset,
            frame: 0,
            elapsed: 0.0,
            speed: 1.0,
            looping: true,
            playing: false,
            paused: false,
            end_frame,
            start_frame: 0,
            pending: Vec::new(),
            hidden_sprites: HashSet::new(),
        }
    }
    /// A PAM label marks a named starting frame. Playback ends before the next label.
    /// This is a first-pass segment convention; the final editor can define explicit clips.
    pub fn play(&mut self, label: &str, looping: bool) -> Result<(), String> {
        let start = *self
            .asset
            .main
            .labels
            .get(label)
            .ok_or_else(|| format!("unknown animation label '{label}'"))?;
        let end = self
            .asset
            .main
            .labels
            .values()
            .filter(|&&v| v > start)
            .min()
            .copied()
            .unwrap_or(self.asset.main.frames.len());
        self.frame = start;
        self.start_frame = start;
        // An authored stop marks the end of a segment, not a permanent
        // freeze when the caller explicitly requests repeated playback.
        self.end_frame = (start..end)
            .find(|&i| self.asset.main.frames[i].stop)
            .unwrap_or(end.saturating_sub(1));
        self.elapsed = 0.0;
        self.looping = looping;
        self.playing = true;
        self.paused = false;
        self.pending.clear();
        self.emit_current();
        Ok(())
    }
    pub fn play_all(&mut self, looping: bool) {
        self.frame = 0;
        self.start_frame = 0;
        // Full-timeline playback is distinct from a named loop: its range
        // includes every frame. A one-shot still honors authored stops.
        self.end_frame = self.asset.main.frames.len() - 1;
        self.elapsed = 0.0;
        self.looping = looping;
        self.playing = true;
        self.paused = false;
        self.pending.clear();
        self.emit_current();
    }
    /// A pause does not discard the current frame or scheduled frame events.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// The speed multiplier is applied in simulation time, not render FPS.
    pub fn set_speed(&mut self, speed: f32) -> Result<(), String> {
        if !speed.is_finite() || speed < 0.0 {
            return Err("animation speed must be finite and nonnegative".into());
        }
        self.speed = speed;
        Ok(())
    }

    /// Configure visible PAM slots by their *named nested sprites*, not atlas indices.
    /// A different entity may share the same AnimationAsset with a different visibility profile.
    /// The update is atomic: invalid names do not change the current selection.
    pub fn set_hidden_sprites(&mut self, names: &[String]) -> Result<(), String> {
        let available: HashSet<&str> = self.asset.sprites.iter().map(|s| s.name.as_str()).collect();
        for name in names {
            if !available.contains(name.as_str()) {
                return Err(format!("PAM has no named nested sprite '{name}'"));
            }
        }
        self.hidden_sprites = names.iter().cloned().collect();
        Ok(())
    }

    /// Reveal/hide one slot at runtime (costumes, armor, overlays, etc.).
    pub fn set_sprite_visible(&mut self, name: &str, visible: bool) -> Result<(), String> {
        self.set_sprite_visibility(&[(name, visible)])
    }

    /// Validate all names before changing any layer; leave playback untouched.
    pub fn set_sprite_visibility(&mut self, changes: &[(&str, bool)]) -> Result<(), String> {
        for (name, _) in changes {
            if !self.asset.sprites.iter().any(|s| s.name == *name) {
                return Err(format!("PAM has no named nested sprite '{name}'"));
            }
        }
        for &(name, visible) in changes {
            if visible { self.hidden_sprites.remove(name); }
            else { self.hidden_sprites.insert(name.to_owned()); }
        }
        Ok(())
    }

    fn emit_current(&mut self) {
        let frame = &self.asset.main.frames[self.frame];
        self.pending
            .extend(frame.events.iter().map(|e| AnimationSignal {
                name: e.name.clone(),
                payload: e.payload.clone(),
                frame: self.frame,
            }));
        if frame.stop && !self.looping {
            self.finish_clip();
        }
    }
    /// Reserved synthetic signal, emitted exactly once for a one-shot clip.
    fn finish_clip(&mut self) {
        if !self.playing { return; }
        self.playing = false;
        self.pending.push(AnimationSignal {
            name: "__finished".into(), payload: self.start_frame.to_string(), frame: self.frame,
        });
    }
    /// Executes every crossed frame, including when a 30Hz simulation drives a 60fps clip.
    pub fn advance(&mut self, seconds: f64) -> Result<(), String> {
        if !seconds.is_finite() || seconds < 0.0 || !self.speed.is_finite() || self.speed < 0.0 {
            return Err("invalid animation delta or speed".into());
        }
        if !self.playing || self.paused {
            return Ok(());
        }
        self.elapsed += seconds * self.speed as f64 * self.asset.main.fps as f64;
        // Avoid unbounded execution for a paused debugger or malformed delta.
        let steps = self.elapsed.floor();
        if steps > 100_000.0 {
            return Err("animation advanced more than 100000 frames in one call".into());
        }
        self.elapsed -= steps;
        for _ in 0..steps as usize {
            if !self.playing {
                break;
            }
            if self.frame >= self.end_frame {
                if self.looping {
                    self.frame = self.start_frame;
                } else {
                    self.finish_clip();
                    break;
                }
            } else {
                self.frame += 1;
            }
            self.emit_current();
        }
        Ok(())
    }
    pub fn drain_events(&mut self) -> Vec<AnimationSignal> {
        std::mem::take(&mut self.pending)
    }
    pub fn render_sprites(&self) -> Result<Vec<DrawSprite>, String> {
        let mut out = Vec::new();
        self.asset.collect(
            &self.asset.main,
            self.frame,
            Affine2::IDENTITY,
            [1.; 4],
            &mut Vec::new(),
            &mut Vec::new(),
            &self.hidden_sprites,
            &mut out,
            0,
            false,
        )?;
        Ok(out)
    }
}
impl AnimationAsset {
    fn collect(
        &self,
        timeline: &SpriteTimeline,
        frame_index: usize,
        parent: Affine2,
        tint: [f32; 4],
        path: &mut Vec<u32>,
        sprite_path: &mut Vec<String>,
        hidden_sprites: &HashSet<String>,
        out: &mut Vec<DrawSprite>,
        depth: usize,
        parent_additive: bool,
    ) -> Result<(), String> {
        if depth > 32 {
            return Err("PAM nested sprite nesting exceeds 32".into());
        }
        let frame = &timeline.frames[frame_index % timeline.frames.len()];
        for (order, layer) in &frame.layers {
            path.push(*order);
            let transform = parent.multiply(layer.transform);
            let color = std::array::from_fn(|i| tint[i] * layer.color[i]);
            match layer.resource {
                ResourceRef::Image(id) => {
                    let image = self
                        .images
                        .get(id)
                        .ok_or_else(|| format!("missing PAM image {id}"))?;
                    out.push(DrawSprite {
                        resource_id: image.resource_id.clone(),
                        transform: transform.multiply(image.initial_transform),
                        color,
                        additive: parent_additive || layer.additive,
                        layer_order: path.clone(),
                        sprite_path: sprite_path.clone(),
                    });
                }
                ResourceRef::Sprite(id) => {
                    let nested = self
                        .sprites
                        .get(id)
                        .ok_or_else(|| format!("missing PAM sprite {id}"))?;
                    // The PAM contains alternative sprites (costumes, armor, effects)
                    // in the same timeline. Selection belongs to game data rather
                    // than special-cased rules in the renderer.
                    if hidden_sprites.contains(&nested.name) {
                        path.pop();
                        continue;
                    }
                    let elapsed = frame_index.saturating_sub(layer.start_frame) as f64
                        * nested.fps as f64
                        / timeline.fps as f64
                        * layer.time_scale as f64;
                    let index = layer
                        .sprite_frame_override
                        .unwrap_or(elapsed.max(0.0) as usize);
                    sprite_path.push(nested.name.clone());
                    let result = self.collect(
                        nested, index, transform, color, path, sprite_path, hidden_sprites, out, depth + 1,
                        parent_additive || layer.additive,
                    );
                    sprite_path.pop();
                    result?;
                }
            }
            path.pop();
        }
        Ok(())
    }
}
/// Build a compact snapshot from frame deltas, preserving named layers and events.
/// `BTreeMap` provides stable drawing order across platforms.
#[derive(Clone, Debug, Default)]
pub struct FrameDelta {
    pub remove: Vec<u32>,
    pub append: Vec<(u32, LayerState)>,
    pub change: Vec<(u32, Option<Affine2>, Option<[f32; 4]>, Option<usize>)>,
    pub events: Vec<FrameEvent>,
    pub label: Option<String>,
    pub stop: bool,
}
pub fn bake_timeline(
    name: String,
    fps: f32,
    deltas: Vec<FrameDelta>,
) -> Result<SpriteTimeline, String> {
    let mut active = BTreeMap::<u32, LayerState>::new();
    let mut frames = Vec::with_capacity(deltas.len());
    for delta in deltas {
        for key in delta.remove {
            active.remove(&key);
        }
        for (key, layer) in delta.append {
            active.insert(key, layer);
        }
        for (key, transform, color, override_frame) in delta.change {
            let layer = active
                .get_mut(&key)
                .ok_or_else(|| format!("change references missing layer {key}"))?;
            if let Some(t) = transform {
                layer.transform = t;
            }
            if let Some(c) = color {
                layer.color = c;
            }
            if let Some(f) = override_frame {
                layer.sprite_frame_override = Some(f);
            }
        }
        frames.push(FrameSnapshot {
            layers: active.iter().map(|(k, v)| (*k, v.clone())).collect(),
            events: delta.events,
            label: delta.label,
            stop: delta.stop,
        });
    }
    SpriteTimeline::new(name, fps, frames)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Arc<AnimationAsset> {
        let frames = (0..4)
            .map(|i| FrameSnapshot {
                label: if i == 0 { Some("attack".into()) } else { None },
                events: if i == 2 {
                    vec![FrameEvent {
                        name: "fire".into(),
                        payload: "".into(),
                    }]
                } else {
                    vec![]
                },
                stop: false,
                layers: vec![],
            })
            .collect();
        Arc::new(AnimationAsset {
            images: vec![],
            sprites: vec![],
            main: SpriteTimeline::new("main", 60., frames).unwrap(),
        })
    }
    #[test]
    fn crossed_events() {
        let mut p = AnimationPlayer::new(fixture());
        p.play("attack", false).unwrap();
        p.advance(1. / 30.).unwrap();
        assert_eq!(p.frame, 2);
        assert_eq!(p.drain_events()[0].name, "fire");
    }
    #[test]
    fn looping() {
        let mut p = AnimationPlayer::new(fixture());
        p.play("attack", true).unwrap();
        p.advance(6. / 60.).unwrap();
        assert_eq!(p.frame, 2);
    }
    #[test]
    fn affine_composition() {
        let a = Affine2 {
            tx: 5.,
            ..Affine2::IDENTITY
        };
        let b = Affine2 {
            tx: 2.,
            ..Affine2::IDENTITY
        };
        assert_eq!(a.multiply(b).tx, 7.);
    }
    #[test]
    fn pausing_retains_the_frame() {
        let mut player = AnimationPlayer::new(fixture());
        player.play("attack", false).unwrap();
        player.set_paused(true);
        player.advance(1.0).unwrap();
        assert_eq!(player.frame, 0);
        player.set_paused(false);
        player.advance(1.0 / 60.0).unwrap();
        assert_eq!(player.frame, 1);
    }

    #[test]
    fn speed_is_validated_and_affects_frame_progression() {
        let mut player = AnimationPlayer::new(fixture());
        player.play("attack", false).unwrap();
        assert!(player.set_speed(f32::NAN).is_err());
        assert!(player.set_speed(-1.0).is_err());
        player.set_speed(2.0).unwrap();
        player.advance(1.0 / 60.0).unwrap();
        assert_eq!(player.frame, 2);
    }

    #[test]
    fn stopped_clip() {
        let mut p = AnimationPlayer::new(fixture());
        p.play_all(false);
        p.advance(1.).unwrap();
        assert!(!p.playing);
        assert_eq!(p.frame, 3);
    }
    #[test]
    fn clip_loop_stays_at_its_explicit_start() {
        let frames = (0..6).map(|i| FrameSnapshot {
            label: match i { 0 => Some("idle".into()), 3 => Some("walk".into()), _ => None },
            ..FrameSnapshot::default()
        }).collect();
        let asset = Arc::new(AnimationAsset { images: vec![], sprites: vec![],
            main: SpriteTimeline::new("main", 30., frames).unwrap() });
        let mut player = AnimationPlayer::new(asset);
        player.play("walk", true).unwrap();
        player.advance(5.0 / 30.0).unwrap();
        assert_eq!(player.frame, 5);
        assert_eq!(player.start_frame, 3);
        player.advance(1.0 / 30.0).unwrap();
        assert_eq!(player.frame, 3);
    }

    #[test]
    fn nested_additive_is_inherited() {
        let layer = LayerState { resource: ResourceRef::Image(0),
            transform: Affine2::IDENTITY, color: [1.; 4], additive: false,
            time_scale: 1., start_frame: 0, sprite_frame_override: None };
        let nested = SpriteTimeline::new("child", 30., vec![FrameSnapshot {
            layers: vec![(0, layer)], ..FrameSnapshot::default()
        }]).unwrap();
        let parent_layer = LayerState { resource: ResourceRef::Sprite(0),
            transform: Affine2::IDENTITY, color: [1.; 4], additive: true,
            time_scale: 1., start_frame: 0, sprite_frame_override: None };
        let main = SpriteTimeline::new("main", 30., vec![FrameSnapshot {
            layers: vec![(0, parent_layer)], ..FrameSnapshot::default()
        }]).unwrap();
        let asset = Arc::new(AnimationAsset { images: vec![ImageAsset {
            resource_id: "image".into(), initial_transform: Affine2::IDENTITY
        }], sprites: vec![nested], main });
        assert!(AnimationPlayer::new(asset).render_sprites().unwrap()[0].additive);
    }

}
