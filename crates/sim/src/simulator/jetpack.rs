//! Jetpack travel: the look direction at a fixed speed replaces this tick's travel velocity.
//!
//! This is a deliberate non-vanilla extension. It only changes the velocity requested
//! before collision, so terrain still stops the player and the predicted position the
//! client reports is whatever collision allowed.

use super::MovementInput;
use crate::{Vec3, view_direction};

/// Fastest accepted speed in blocks per tick (40 blocks per second).
pub const MAX_SPEED: f64 = 2.0;

/// Replaces `velocity` with the look direction at the input's jetpack speed.
/// Returns whether a jetpack owned this tick's velocity.
pub(super) fn apply(velocity: &mut Vec3, fall_distance: &mut f32, input: &MovementInput) -> bool {
    let Some(speed) = input.jetpack else {
        return false;
    };
    let look = view_direction(input.pitch_degrees as f32, input.yaw_degrees as f32);
    let speed = speed as f32;
    *velocity = Vec3::new(
        f64::from(look.x as f32 * speed),
        f64::from(look.y as f32 * speed),
        f64::from(look.z as f32 * speed),
    );
    // A jetpack descent is controlled, not a fall.
    *fall_distance = 0.0;
    true
}

#[cfg(test)]
mod tests {
    use crate::{
        Aabb, CollisionQuery, CollisionWorld, MovementInput, MovementMode, PlayerState, Simulator,
        Vec3, WorldQueryError,
    };

    /// Open air, optionally with a solid wall filling x >= `wall_x`.
    struct World {
        wall_x: Option<f64>,
    }

    impl CollisionWorld for World {
        fn collision_boxes(
            &self,
            query: Aabb,
        ) -> Result<CollisionQuery<Vec<Aabb>>, WorldQueryError> {
            let boxes = self
                .wall_x
                .map(|x| Aabb::new(Vec3::new(x, 0.0, -8.0), Vec3::new(x + 4.0, 16.0, 8.0)))
                .filter(|wall| wall.intersects(query))
                .into_iter()
                .collect();
            Ok(CollisionQuery::synthetic(boxes))
        }
    }

    const OPEN: World = World { wall_x: None };

    fn jetpack(yaw: f64, pitch: f64, speed: f64) -> MovementInput {
        MovementInput {
            yaw_degrees: yaw,
            pitch_degrees: pitch,
            jetpack: Some(speed),
            ..Default::default()
        }
    }

    fn state() -> PlayerState {
        PlayerState::new(Vec3::new(0.5, 4.0, 0.5))
    }

    fn close(actual: f64, expected: f64) -> bool {
        (actual - expected).abs() < 1e-3
    }

    /// Yaw 0 faces +Z, yaw 90 faces -X, as ordinary steering does; pitch is positive downward.
    #[test]
    fn moves_along_the_look_direction_at_the_requested_speed() {
        for (yaw, pitch, expected) in [
            (0.0, 0.0, [0.0, 0.0, 1.0]),
            (90.0, 0.0, [-1.0, 0.0, 0.0]),
            (0.0, -90.0, [0.0, 1.0, 0.0]),
            (0.0, 90.0, [0.0, -1.0, 0.0]),
        ] {
            let mut state = state();
            let start = state.position;
            let result = Simulator::default()
                .tick(&mut state, jetpack(yaw, pitch, 1.0), &OPEN)
                .unwrap();
            let moved = [
                result.position.x - start.x,
                result.position.y - start.y,
                result.position.z - start.z,
            ];
            for axis in 0..3 {
                assert!(
                    close(moved[axis], expected[axis]),
                    "yaw {yaw} pitch {pitch}: moved {moved:?}, expected {expected:?}"
                );
            }
        }
    }

    #[test]
    fn hovering_against_gravity_does_not_sink() {
        let mut state = state();
        for _ in 0..40 {
            Simulator::default()
                .tick(&mut state, jetpack(0.0, 0.0, 0.5), &OPEN)
                .unwrap();
        }
        assert!(
            close(state.position.y, 4.0),
            "drifted to {}",
            state.position.y
        );
        assert!(close(state.position.z, 0.5 + 40.0 * 0.5));
        assert_eq!(state.fall_distance, 0.0);
    }

    #[test]
    fn terrain_still_stops_the_player() {
        let world = World { wall_x: Some(2.0) };
        let mut state = state();
        for _ in 0..10 {
            Simulator::default()
                .tick(&mut state, jetpack(-90.0, 0.0, 1.0), &world)
                .unwrap();
        }
        let half_width = f64::from(crate::PLAYER_WIDTH) / 2.0;
        assert!(
            state.position.x <= 2.0 - half_width + 1e-6,
            "entered the wall at {}",
            state.position.x
        );
        assert!(state.collisions.x);
    }

    #[test]
    fn overrides_flight_and_keeps_momentum_when_released() {
        let mut state = state();
        let mut input = jetpack(0.0, 0.0, 1.0);
        input.mode = MovementMode::Flying;
        Simulator::default().tick(&mut state, input, &OPEN).unwrap();
        assert!(
            close(state.position.z, 1.5),
            "flight physics ran instead: {}",
            state.position.z
        );

        let before = state.position.z;
        Simulator::default()
            .tick(&mut state, MovementInput::default(), &OPEN)
            .unwrap();
        assert!(state.position.z - before > 0.5, "momentum was lost");
    }

    #[test]
    fn rejects_out_of_range_speeds() {
        for speed in [-0.1, super::MAX_SPEED + 0.1, f64::NAN, f64::INFINITY] {
            let mut state = state();
            assert!(
                Simulator::default()
                    .tick(&mut state, jetpack(0.0, 0.0, speed), &OPEN)
                    .is_err(),
                "accepted {speed}"
            );
        }
    }

    #[test]
    fn absent_jetpack_leaves_vanilla_motion_untouched() {
        let mut vanilla = state();
        let mut explicit = state();
        // Gravity enters velocity after the first move, so the second tick is the first to fall.
        for _ in 0..2 {
            Simulator::default()
                .tick(&mut vanilla, MovementInput::default(), &OPEN)
                .unwrap();
            Simulator::default()
                .tick(
                    &mut explicit,
                    MovementInput {
                        jetpack: None,
                        ..Default::default()
                    },
                    &OPEN,
                )
                .unwrap();
        }
        assert_eq!(vanilla, explicit);
        assert!(vanilla.position.y < 4.0, "vanilla gravity did not apply");
    }
}
