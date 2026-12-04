//! Composable target detection, filtering, and selection.
//! No gameplay categories or special classes: spatial tests operate on coordinates.
//! The Game layer supplies snapshots, faction relations, and user predicates.
use crate::api::{GameError, ObjectId};
use bevy_ecs::prelude::Component;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Detection {
    /// All entities. Usually combined with a user predicate.
    All,
    Circle {
        radius: f32,
    },
    /// Local forward direction (dx, dy); half_width is perpendicular tolerance.
    Line {
        dx: f32,
        dy: f32,
        length: f32,
        half_width: f32,
    },
    /// Axis-aligned rectangle centered on the source.
    Rectangle {
        half_width: f32,
        half_height: f32,
    },
    /// Cone from source: half_angle in radians, range in world units.
    Sector {
        dx: f32,
        dy: f32,
        radius: f32,
        half_angle: f32,
    },
}

impl Detection {
    pub fn validate(&self) -> Result<(), GameError> {
        let invalid = match *self {
            Self::All => false,
            Self::Circle { radius } => !valid_positive_or_zero(radius),
            Self::Line {
                dx,
                dy,
                length,
                half_width,
            } => {
                !direction_valid(dx, dy)
                    || !valid_positive_or_zero(length)
                    || !valid_positive_or_zero(half_width)
            }
            Self::Rectangle {
                half_width,
                half_height,
            } => !valid_positive_or_zero(half_width) || !valid_positive_or_zero(half_height),
            Self::Sector {
                dx,
                dy,
                radius,
                half_angle,
            } => {
                !direction_valid(dx, dy)
                    || !valid_positive_or_zero(radius)
                    || !half_angle.is_finite()
                    || !(0.0..=std::f32::consts::PI).contains(&half_angle)
            }
        };
        if invalid {
            Err(GameError::InvalidCommand(
                "invalid detection geometry".into(),
            ))
        } else {
            Ok(())
        }
    }

    pub fn contains(&self, origin: (f32, f32), point: (f32, f32)) -> bool {
        let (x, y) = (point.0 - origin.0, point.1 - origin.1);
        match *self {
            Self::All => true,
            Self::Circle { radius } => x * x + y * y <= radius * radius,
            Self::Rectangle {
                half_width,
                half_height,
            } => x.abs() <= half_width && y.abs() <= half_height,
            Self::Line {
                dx,
                dy,
                length,
                half_width,
            } => {
                let norm = dx.hypot(dy);
                let forward = (x * dx + y * dy) / norm;
                let lateral = (x * dy - y * dx).abs() / norm;
                (0.0..=length).contains(&forward) && lateral <= half_width
            }
            Self::Sector {
                dx,
                dy,
                radius,
                half_angle,
            } => {
                let distance = x.hypot(y);
                if distance > radius {
                    return false;
                }
                if distance == 0.0 {
                    return true;
                }
                let dot = (x * dx + y * dy) / (distance * dx.hypot(dy));
                dot >= half_angle.cos() - 1e-6
            }
        }
    }
}

fn valid_positive_or_zero(x: f32) -> bool {
    x.is_finite() && x >= 0.0
}
fn direction_valid(x: f32, y: f32) -> bool {
    x.is_finite() && y.is_finite() && x.hypot(y) > 0.0
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TargetSelection {
    #[default]
    Nearest,
    Farthest,
    LowestHealth,
    HighestHealth,
    /// Largest forward projection along configured line or sector direction.
    FarthestForward,
}

#[derive(Component, Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct TargetingProfile {
    pub detection: Detection,
    #[serde(default)]
    pub selection: TargetSelection,
    /// When true, exclude targets forbidden by the directed faction relation.
    #[serde(default = "yes")]
    pub require_hostile: bool,
    #[serde(default)]
    pub faction: Option<String>,
    #[serde(default)]
    pub min_health: Option<f32>,
    #[serde(default)]
    pub max_health: Option<f32>,
}
fn yes() -> bool {
    true
}

impl TargetingProfile {
    pub fn circle(radius: f32) -> Self {
        Self {
            detection: Detection::Circle { radius },
            selection: TargetSelection::Nearest,
            require_hostile: true,
            faction: None,
            min_health: None,
            max_health: None,
        }
    }
    pub fn validate(&self) -> Result<(), GameError> {
        self.detection.validate()?;
        if self
            .faction
            .as_ref()
            .is_some_and(|f| f.is_empty() || f.len() > 128)
            || self.min_health.is_some_and(|v| !valid_positive_or_zero(v))
            || self.max_health.is_some_and(|v| !valid_positive_or_zero(v))
            || self
                .min_health
                .zip(self.max_health)
                .is_some_and(|(a, b)| a > b)
        {
            return Err(GameError::InvalidCommand("invalid target filter".into()));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TargetCandidate {
    pub id: ObjectId,
    pub position: (f32, f32),
    pub health: f32,
    pub distance_squared: f32,
    pub forward: f32,
}

pub fn forward_projection(detection: Detection, origin: (f32, f32), point: (f32, f32)) -> f32 {
    let (x, y) = (point.0 - origin.0, point.1 - origin.1);
    match detection {
        Detection::Line { dx, dy, .. } | Detection::Sector { dx, dy, .. } => {
            (x * dx + y * dy) / dx.hypot(dy)
        }
        _ => x,
    }
}

pub fn sort_candidates(candidates: &mut [TargetCandidate], selection: TargetSelection) {
    candidates.sort_by(|a, b| {
        let order = match selection {
            TargetSelection::Nearest => a.distance_squared.total_cmp(&b.distance_squared),
            TargetSelection::Farthest => b.distance_squared.total_cmp(&a.distance_squared),
            TargetSelection::LowestHealth => a.health.total_cmp(&b.health),
            TargetSelection::HighestHealth => b.health.total_cmp(&a.health),
            TargetSelection::FarthestForward => b.forward.total_cmp(&a.forward),
        };
        order.then_with(|| a.id.0.cmp(&b.id.0))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_is_directional() {
        let d = Detection::Line {
            dx: 1.,
            dy: 0.,
            length: 100.,
            half_width: 5.,
        };
        assert!(d.contains((0., 0.), (50., 4.)));
        assert!(!d.contains((0., 0.), (-1., 0.)));
        assert!(!d.contains((0., 0.), (50., 6.)));
        assert!(!d.contains((0., 0.), (101., 0.)));
    }
    #[test]
    fn circle_rect_sector_and_boundaries() {
        assert!(Detection::Circle { radius: 10. }.contains((0., 0.), (6., 8.)));
        assert!(!Detection::Circle { radius: 10. }.contains((0., 0.), (11., 0.)));
        assert!(
            Detection::Rectangle {
                half_width: 3.,
                half_height: 2.
            }
            .contains((0., 0.), (3., 2.))
        );
        let s = Detection::Sector {
            dx: 0.,
            dy: 1.,
            radius: 20.,
            half_angle: std::f32::consts::FRAC_PI_4,
        };
        assert!(s.contains((0., 0.), (0., 10.)));
        assert!(!s.contains((0., 0.), (0., -10.)));
    }
    #[test]
    fn invalid_geometry_rejected() {
        assert!(
            Detection::Line {
                dx: 0.,
                dy: 0.,
                length: 10.,
                half_width: 2.
            }
            .validate()
            .is_err()
        );
        assert!(Detection::Circle { radius: f32::NAN }.validate().is_err());
        assert!(
            Detection::Sector {
                dx: 1.,
                dy: 0.,
                radius: 10.,
                half_angle: 4.
            }
            .validate()
            .is_err()
        );
    }
}
