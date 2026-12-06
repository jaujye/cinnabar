/// Three looking-up jetpack ticks from tick 100, returned with their samples.
fn jetpack_ascent(speed: f32) -> (LocalPhysicsController, Vec<PhysicsMovementSample>) {
    let mut physics = LocalPhysicsController::default();
    physics.reanchor_network_position([0.0, 2.620_01, 0.0], 100, true);
    physics.set_jetpack(Some(speed));
    let frame = physics.advance_with_context(
        Duration::from_millis(150),
        MovementInput::default(),
        PhysicsSampleContext {
            pitch: -90.0,
            ..PhysicsSampleContext::default()
        },
        &VersionedFloor(1),
    );
    assert!(frame.blocked.is_none(), "blocked: {:?}", frame.blocked);
    assert_eq!(frame.samples.len(), 3);
    (physics, frame.samples)
}

/// The controller hands its jetpack to every tick, and the samples it sends rise with it.
#[test]
fn jetpack_ticks_rise_along_the_look_direction() {
    let (_, samples) = jetpack_ascent(0.5);
    for pair in samples.windows(2) {
        let rise = pair[1].position[1] - pair[0].position[1];
        assert!((rise - 0.5).abs() < 1.0e-3, "rose {rise} in one tick");
        assert!(pair[1].position[0].abs() < 1.0e-3 && pair[1].position[2].abs() < 1.0e-3);
    }
}

/// Clearing the jetpack restores ordinary falling on the next ticks.
#[test]
fn clearing_the_jetpack_returns_to_vanilla_physics() {
    let (mut physics, samples) = jetpack_ascent(0.5);
    physics.set_jetpack(None);
    assert_eq!(physics.jetpack(), None);
    let mut last = samples.last().unwrap().position[1];
    let mut fell = false;
    for _ in 0..20 {
        let frame = physics.advance_with_context(
            Duration::from_millis(50),
            MovementInput::default(),
            PhysicsSampleContext::default(),
            &VersionedFloor(1),
        );
        for sample in frame.samples {
            fell |= sample.position[1] < last;
            last = sample.position[1];
        }
    }
    assert!(fell, "the player never fell after the jetpack stopped");
}

/// A server correction replays retained ticks with the jetpack they were predicted with.
#[test]
fn correction_replay_keeps_retained_jetpack_ticks() {
    let (mut physics, samples) = jetpack_ascent(0.5);
    let mut ticker = MovementTicker::default();
    ticker.reset(7, 100, [0.0, 2.620_01, 0.0]);
    ticker.set_source(MovementSource::Physics);
    for sample in samples.iter().cloned() {
        ticker.enqueue_completed_physics(sample).unwrap();
    }
    let first = samples[0].position;
    let corrected = [first[0] + 0.25, first[1], first[2]];
    reconcile_candidate_physics_correction(
        &mut ticker,
        &mut physics,
        corrected,
        samples[0].tick,
        true,
        PhysicsCorrectionMode::ReplayIfRetained,
        &VersionedFloor(1),
    )
    .unwrap();
    let predicted = samples.last().unwrap().position;
    let replayed = physics.network_position().unwrap();
    assert!(
        (replayed[0] - (predicted[0] + 0.25)).abs() < 1.0e-3,
        "x {replayed:?}"
    );
    assert!(
        (replayed[1] - predicted[1]).abs() < 1.0e-3,
        "replay lost the jetpack: predicted y {}, replayed {replayed:?}",
        predicted[1]
    );
}

/// Speeds are clamped to the simulator's limit, and non-finite speeds clear the jetpack.
#[test]
fn jetpack_speed_is_bounded() {
    let mut physics = LocalPhysicsController::default();
    physics.set_jetpack(Some(100.0));
    assert_eq!(physics.jetpack(), Some(sim::MAX_JETPACK_SPEED as f32));
    physics.set_jetpack(Some(-1.0));
    assert_eq!(physics.jetpack(), Some(0.0));
    physics.set_jetpack(Some(f32::NAN));
    assert_eq!(physics.jetpack(), None);
}
