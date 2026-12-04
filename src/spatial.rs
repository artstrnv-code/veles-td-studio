//! Transient broad-phase index. Exact collision/targeting math stays with its caller.
//! Entries are in caller order; queries return indices in that same order.
use crate::targeting::Detection;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    min: [f64; 2],
    max: [f64; 2],
}

// The narrow phase uses f32. Keep a conservative margin for its rounding and
// subnormal squared distances; fall back to exhaustive candidates outside the
// bounded numeric domain instead of risking a false negative.
fn safe(v: f32) -> bool { v.is_finite() && v.abs() <= 1.0e15 }
fn padding(scale: f64) -> f64 { scale * f64::from(f32::EPSILON) * 32.0 + 1.0e-18 }

impl Bounds {
    pub(crate) fn around(center: (f32, f32), half: (f32, f32)) -> Option<Self> {
        if ![center.0, center.1, half.0, half.1].into_iter().all(safe)
            || half.0 < 0.0 || half.1 < 0.0 { return None; }
        let c = [f64::from(center.0), f64::from(center.1)];
        let h = [f64::from(half.0), f64::from(half.1)];
        let pad = [padding(c[0].abs()+h[0]), padding(c[1].abs()+h[1])];
        Some(Self { min: [c[0]-h[0]-pad[0], c[1]-h[1]-pad[1]],
            max: [c[0]+h[0]+pad[0], c[1]+h[1]+pad[1]] })
    }
    pub(crate) fn swept(from: (f32, f32), to: (f32, f32), radius: f32) -> Option<Self> {
        if ![from.0, from.1, to.0, to.1, radius].into_iter().all(safe) || radius < 0.0 { return None; }
        let a = [f64::from(from.0), f64::from(from.1)];
        let b = [f64::from(to.0), f64::from(to.1)];
        let r = f64::from(radius);
        // Include rounding of the swept delta as well as endpoints.
        let p = [padding(a[0].abs()+b[0].abs()+r), padding(a[1].abs()+b[1].abs()+r)];
        Some(Self { min: [a[0].min(b[0])-r-p[0], a[1].min(b[1])-r-p[1]],
            max: [a[0].max(b[0])+r+p[0], a[1].max(b[1])+r+p[1]] })
    }
    pub(crate) fn detection(origin: (f32, f32), detection: Detection) -> Option<Self> {
        let half = match detection {
            Detection::All => return None,
            Detection::Circle { radius } | Detection::Sector { radius, .. } => (radius, radius),
            Detection::Rectangle { half_width, half_height } => (half_width, half_height),
            // Keep the legacy f32 line projection (including extreme direction
            // vectors) unchanged. A full scan is the conservative fallback.
            Detection::Line { .. } => return None,
        };
        Self::around(origin, half)
    }
}

/// Sorted X intervals with prefix maximum right edge, then Y rejection.
/// None means unbounded/unsafe: the entry is always a candidate.
#[derive(Debug)]
pub(crate) struct SpatialIndex {
    entries: Vec<(usize, Bounds)>,
    prefix_max: Vec<f64>,
    fallback: Vec<usize>,
    len: usize,
}
impl SpatialIndex {
    pub(crate) fn new(bounds: impl IntoIterator<Item = Option<Bounds>>) -> Self {
        let mut result = Self { entries: Vec::new(), prefix_max: Vec::new(), fallback: Vec::new(), len: 0 };
        for (i, bounds) in bounds.into_iter().enumerate() {
            result.len += 1;
            if let Some(b) = bounds { result.entries.push((i,b)); }
            else { result.fallback.push(i); }
        }
        result.entries.sort_unstable_by(|a,b| a.1.min[0].total_cmp(&b.1.min[0]).then(a.0.cmp(&b.0)));
        let mut right = f64::NEG_INFINITY;
        for (_,b) in &result.entries {
            right = right.max(b.max[0]);
            result.prefix_max.push(right);
        }
        result
    }
    pub(crate) fn query(&self, bounds: Option<Bounds>) -> Vec<usize> {
        let Some(b) = bounds else { return (0..self.len).collect(); };
        let start = self.prefix_max.partition_point(|&right| right < b.min[0]);
        let end = self.entries.partition_point(|(_,entry)| entry.min[0] <= b.max[0]);
        let mut result = self.fallback.clone();
        for &(i, entry) in &self.entries[start.min(end)..end] {
            if entry.max[0] >= b.min[0] && entry.max[1] >= b.min[1] && entry.min[1] <= b.max[1] {
                result.push(i);
            }
        }
        result.sort_unstable();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{combat::segment_aabb_t, foundation::{Collider, overlaps}};
    #[test]
    fn sparse_candidates_keep_touching_and_fallback() {
        let bounds: Vec<_> = (0..1000).map(|i| Bounds::around((i as f32 * 20., 0.), (2.,2.))).chain([None]).collect();
        let index = SpatialIndex::new(bounds);
        assert_eq!(index.query(Bounds::around((1004.,0.), (2.,2.))), vec![50,1000]);
        assert_eq!(index.query(None).len(), 1001);
    }
    #[test]
    fn target_bounds_keep_reference_matches() {
        let points: Vec<_> = (-50..=50).flat_map(|x| (-50..=50).map(move |y| (x as f32,y as f32))).collect();
        let index = SpatialIndex::new(points.iter().map(|&p| Bounds::around(p,(0.,0.))));
        let origin = (-2.,3.);
        for detection in [Detection::Circle { radius: 10. }, Detection::Rectangle { half_width: 3., half_height: 8. },
            Detection::Sector { dx: 1., dy: 1., radius: 10., half_angle: 0.5 }, Detection::Line { dx: -1., dy: 0., length: 10., half_width: 1. }, Detection::All] {
            let candidates = index.query(Bounds::detection(origin,detection));
            for (i,&p) in points.iter().enumerate() {
                if detection.contains(origin,p) { assert!(candidates.binary_search(&i).is_ok()); }
            }
        }
    }
    #[test]
    fn broad_phase_contains_reference_hits() {
        let mut seed = 17_u32;
        let mut sample = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed % 2001) as f32 - 1000. };
        let mut bodies = Vec::new();
        for _ in 0..300 { bodies.push(((sample(),sample()), (sample().abs()/10.,sample().abs()/10.))); }
        bodies.extend([((0.,0.), (0.,0.)), ((1.0e30,0.), (1.0e30,0.)), ((-0.00001,0.), (0.,0.))]);
        let index = SpatialIndex::new(bodies.iter().map(|&(c,h)| Bounds::around(c,h)));
        let hitbox = |h: (f32,f32)| Collider { half_width: h.0, half_height: h.1, sensor: false };
        for &(c,h) in &bodies {
            let candidates = index.query(Bounds::around(c,h));
            for (j,&(d,k)) in bodies.iter().enumerate() {
                if overlaps(c,hitbox(h),d,hitbox(k)) { assert!(candidates.contains(&j)); }
            }
        }
        for _ in 0..200 {
            let from = (sample(),sample()); let to = (sample(),sample()); let radius = sample().abs()/100.;
            let candidates = index.query(Bounds::swept(from,to,radius));
            for (j,&(c,h)) in bodies.iter().enumerate() {
                if segment_aabb_t(from,to,c,h,radius).is_some() { assert!(candidates.contains(&j)); }
            }
        }
    }
}
