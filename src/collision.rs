//! Deterministic AABB contact and sensor tracking. No physical response.
use crate::{api::ObjectId, foundation::{Collider, GameEvent, overlaps}};
use bevy_ecs::prelude::Component;
use crate::spatial::{Bounds, SpatialIndex};
use std::collections::BTreeSet;

/// A pair interacts only when both masks accept the other membership.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CollisionFilter {
    pub membership: u32,
    pub mask: u32,
}
impl Default for CollisionFilter {
    fn default() -> Self { Self { membership: u32::MAX, mask: u32::MAX } }
}
impl CollisionFilter {
    pub fn accepts(self, other: Self) -> bool {
        self.membership & other.mask != 0 && other.membership & self.mask != 0
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ColliderSnapshot {
    pub id: ObjectId,
    pub center: (f32, f32),
    pub collider: Collider,
    pub filter: CollisionFilter,
}

#[derive(Default, Debug, serde::Serialize, serde::Deserialize, Clone)]
pub(crate) struct ContactTracker {
    contacts: BTreeSet<(u64, u64)>,
    // Directed pairs: the first object is the sensor. Two sensors produce two pairs.
    triggers: BTreeSet<(u64, u64)>,
}
impl ContactTracker {
    pub(crate) fn valid(&self, exists: impl Fn(ObjectId) -> bool) -> bool {
        self.contacts.iter().all(|&(a,b)| a < b && exists(ObjectId(a)) && exists(ObjectId(b)))
            && self.triggers.iter().all(|&(a,b)| a != b && self.contacts.contains(&(a.min(b),a.max(b))))
    }
    pub fn update(&mut self, mut bodies: Vec<ColliderSnapshot>, events: &mut Vec<GameEvent>) {
        bodies.sort_by_key(|b| b.id.0);
        let mut contacts = BTreeSet::new();
        let mut triggers = BTreeSet::new();
        let bounds: Vec<_> = bodies.iter().map(|b| Bounds::around(b.center, (b.collider.half_width, b.collider.half_height))).collect();
        let index = SpatialIndex::new(bounds.iter().copied());
        for (i, a) in bodies.iter().enumerate() {
            for j in index.query(bounds[i]).into_iter().filter(|&j| j > i) {
                let b = &bodies[j];
                if !a.filter.accepts(b.filter) || !overlaps(a.center, a.collider, b.center, b.collider) { continue; }
                contacts.insert((a.id.0, b.id.0));
                if a.collider.sensor { triggers.insert((a.id.0, b.id.0)); }
                if b.collider.sensor { triggers.insert((b.id.0, a.id.0)); }
            }
        }
        // Preserve legacy collision enter/exit for all colliders, including sensors.
        for &(a, b) in contacts.difference(&self.contacts) {
            events.push(GameEvent::CollisionEnter { first: ObjectId(a), second: ObjectId(b) });
        }
        for &(a, b) in contacts.intersection(&self.contacts) {
            events.push(GameEvent::CollisionStay { first: ObjectId(a), second: ObjectId(b) });
        }
        for &(a, b) in self.contacts.difference(&contacts) {
            events.push(GameEvent::CollisionExit { first: ObjectId(a), second: ObjectId(b) });
        }
        for &(a, b) in triggers.difference(&self.triggers) {
            events.push(GameEvent::TriggerEnter { sensor: ObjectId(a), other: ObjectId(b) });
        }
        for &(a, b) in triggers.intersection(&self.triggers) {
            events.push(GameEvent::TriggerStay { sensor: ObjectId(a), other: ObjectId(b) });
        }
        for &(a, b) in self.triggers.difference(&triggers) {
            events.push(GameEvent::TriggerExit { sensor: ObjectId(a), other: ObjectId(b) });
        }
        self.contacts = contacts;
        self.triggers = triggers;
    }
    /// Return contacts from the last completed simulation step.
    pub fn contacts(&self, id: ObjectId) -> Vec<ObjectId> {
        let mut result: Vec<_> = self.contacts.iter().filter_map(|&(a,b)| {
            if a == id.0 { Some(ObjectId(b)) } else if b == id.0 { Some(ObjectId(a)) } else { None }
        }).collect();
        result.sort_by_key(|id| id.0);
        result
    }
    pub fn occupants(&self, id: ObjectId) -> Vec<ObjectId> {
        self.triggers.iter().filter_map(|&(a,b)| (a == id.0).then_some(ObjectId(b))).collect()
    }
    /// Emit exits before despawn/removal, exactly once, even between steps.
    pub fn remove(&mut self, id: ObjectId, events: &mut Vec<GameEvent>) {
        self.contacts.retain(|&(a,b)| {
            if a == id.0 || b == id.0 {
                events.push(GameEvent::CollisionExit { first: ObjectId(a), second: ObjectId(b) });
                false
            } else { true }
        });
        self.triggers.retain(|&(a,b)| {
            if a == id.0 || b == id.0 {
                events.push(GameEvent::TriggerExit { sensor: ObjectId(a), other: ObjectId(b) });
                false
            } else { true }
        });
    }
}
