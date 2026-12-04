//! A deterministic waypoint follower, independent of game genre and assets.
//! Coordinates are in the object's local transform space (world space for roots).
use crate::api::GameError;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Waypoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct WaypointPath {
    pub points: Vec<Waypoint>,
    pub next: usize,
    pub looped: bool,
    pub finished: bool,
}

impl WaypointPath {
    pub fn new(points: Vec<Waypoint>, looped: bool) -> Result<Self, GameError> {
        if points.is_empty()
            || points.len() > 100_000
            || points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
        {
            return Err(GameError::InvalidCommand(
                "waypoint path needs 1..=100000 finite points".into(),
            ));
        }
        Ok(Self {
            points,
            next: 0,
            looped,
            finished: false,
        })
    }

    /// Consume a travel budget without overshooting corners. A large tick can
    /// cross several waypoints; a non-looping path stops at its last point.
    pub fn advance(&mut self, x: &mut f32, y: &mut f32, distance: f32) {
        if self.finished || !distance.is_finite() || distance <= 0.0 {
            return;
        }
        let mut left = distance;
        // A full zero-length loop must never spin forever.
        let mut zero_hops = 0;
        while left > 0.0 && !self.finished {
            let p = self.points[self.next];
            let dx = p.x - *x;
            let dy = p.y - *y;
            let len = dx.hypot(dy);
            if len <= 1e-5 {
                *x = p.x;
                *y = p.y;
                self.next += 1;
                if self.next == self.points.len() {
                    if self.looped {
                        self.next = 0;
                    } else {
                        self.finished = true;
                    }
                }
                zero_hops += 1;
                if zero_hops >= self.points.len() {
                    break;
                }
            } else if len <= left {
                *x = p.x;
                *y = p.y;
                left -= len;
                zero_hops = 0;
                self.next += 1;
                if self.next == self.points.len() {
                    if self.looped {
                        self.next = 0;
                    } else {
                        self.finished = true;
                    }
                }
            } else {
                *x += dx / len * left;
                *y += dy / len * left;
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crosses_multiple_corners_without_overshoot() {
        let mut path = WaypointPath::new(
            vec![
                Waypoint { x: 10., y: 0. },
                Waypoint { x: 10., y: 10. },
                Waypoint { x: 20., y: 10. },
            ],
            false,
        )
        .unwrap();
        let (mut x, mut y) = (0., 0.);
        path.advance(&mut x, &mut y, 25.);
        assert_eq!((x, y), (15., 10.));
        assert!(!path.finished);
        path.advance(&mut x, &mut y, 100.);
        assert_eq!((x, y), (20., 10.));
        assert!(path.finished);
    }
    #[test]
    fn loop_with_coincident_points_does_not_hang() {
        let mut path = WaypointPath::new(
            vec![Waypoint { x: 0., y: 0. }, Waypoint { x: 0., y: 0. }],
            true,
        )
        .unwrap();
        let (mut x, mut y) = (0., 0.);
        path.advance(&mut x, &mut y, 100.);
        assert_eq!((x, y), (0., 0.));
    }
    #[test]
    fn rejects_nonfinite() {
        assert!(WaypointPath::new(vec![Waypoint { x: f32::NAN, y: 0. }], false).is_err());
    }
}
