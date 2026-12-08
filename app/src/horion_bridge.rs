//! Reads the HorionRS mod's cues and applies the two things its mod API cannot: the jetpack and
//! the local render switches. Without the mod, no cue arrives and nothing here changes.
//!
//! - `horionrs.jetpack` `[enabled, speed]`, every frame: the mod owns the jetpack and its key.
//! - `horionrs.render` `[particles, entities, block entities, items, markers, markers always]`,
//!   each 1 shown and 0 hidden, every frame while the mod's Render module is on.
//! - `horionrs.use` `[x high, x low, y, z high, z low, face]`, every frame it applies: block use
//!   aims at that block face instead of the crosshair (a coordinate is `high * 65536 + low`).
//!   Vanilla placement, reach and server validation still apply.
//! - `horionrs.slot` `[slot]`: selects hotbar slot 0..8, as a number key would.

use std::sync::Arc;

use bevy::{prelude::*, time::Real};
use client_interaction::movement::LocalPhysicsController;
use client_presentation::render_filter::RenderFilter;
use client_state::ClientFrameSet;

use crate::modding::ModCueFeed;

const JETPACK_CUE: &str = "horionrs.jetpack";
const RENDER_CUE: &str = "horionrs.render";
const USE_CUE: &str = "horionrs.use";
const SLOT_CUE: &str = "horionrs.slot";
/// The mod keeps owning the jetpack key this long after its last cue, so a deferred mod frame
/// does not hand F back to the client for a frame.
const OWNERSHIP_SECONDS: f32 = 2.0;

/// How the barrier and light marker layers show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum MarkerOverride {
    /// Vanilla: shown in Creative while holding a marker block.
    #[default]
    Native,
    Hidden,
    /// Barriers and light blocks always show.
    Always,
}

#[derive(Resource, Default)]
pub(crate) struct HorionBridge {
    jetpack_owner_seconds: f32,
    jetpack_on: bool,
    pub(crate) markers: MarkerOverride,
    /// The block and face this frame's block use aims at instead of the crosshair.
    pub(crate) use_target: Option<([i32; 3], u8)>,
}

impl HorionBridge {
    /// Whether the mod currently owns the jetpack, so the client's own F toggle stands down.
    pub(crate) fn owns_jetpack(&self) -> bool {
        self.jetpack_owner_seconds > 0.0
    }
}

pub(crate) fn configure(app: &mut App) {
    app.init_resource::<HorionBridge>()
        .init_resource::<RenderFilter>()
        .add_systems(Update, apply_cues.before(ClientFrameSet::RawInput));
}

fn apply_cues(
    time: Res<Time<Real>>,
    cues: Option<Res<ModCueFeed>>,
    mut bridge: ResMut<HorionBridge>,
    mut filter: ResMut<RenderFilter>,
    physics: Option<ResMut<LocalPhysicsController>>,
    ui: Option<ResMut<client_shell::ui_resources::UiRuntimeResource>>,
    player: Option<ResMut<client_state::PlayerRuntime>>,
    item_use: Option<ResMut<client_interaction::item_use::ItemUseRuntime>>,
) {
    let cues = cues.as_deref().map_or(&[][..], |feed| feed.0.as_slice());
    let find = |name: &str| cues.iter().find(|cue| cue.name == name);

    bridge.use_target = find(USE_CUE).and_then(|cue| use_target(&cue.values));
    if let Some(slot) = find(SLOT_CUE).and_then(|cue| hotbar_slot(&cue.values))
        && let (Some(mut player), Some(mut item_use)) = (player, item_use)
        && player.selected_hotbar_slot() != Some(slot)
    {
        let game_mode = player.facts.player_game_mode();
        player.inventory.queue_local_hotbar_selection(slot, game_mode);
        item_use.retire_reselected_use(slot);
    }

    let (next_filter, markers) = render_state(find(RENDER_CUE).map(|cue| cue.values.as_slice()));
    if *filter != next_filter {
        *filter = next_filter;
    }
    bridge.markers = markers;

    match find(JETPACK_CUE).map(|cue| cue.values.as_slice()) {
        Some(values) => {
            bridge.jetpack_owner_seconds = OWNERSHIP_SECONDS;
            let target = jetpack_target(values);
            if let Some(mut physics) = physics
                && physics.jetpack() != target
            {
                physics.set_jetpack(target);
            }
            if bridge.jetpack_on != target.is_some() {
                bridge.jetpack_on = target.is_some();
                if let Some(mut ui) = ui {
                    let now = u64::try_from(time.elapsed().as_millis()).unwrap_or(u64::MAX);
                    let line = if bridge.jetpack_on {
                        "[HorionRS] 噴射背包：開啟"
                    } else {
                        "[HorionRS] 噴射背包：關閉"
                    };
                    ui.push_local_chat_line(Arc::from(line), now);
                }
            }
        }
        None => {
            bridge.jetpack_owner_seconds =
                (bridge.jetpack_owner_seconds - time.delta_secs()).max(0.0);
        }
    }
}

/// A whole coordinate sent as two exactly representable halves.
fn coordinate(high: f32, low: f32) -> Option<i32> {
    let value = f64::from(high) * 65536.0 + f64::from(low);
    (high.fract() == 0.0 && low.fract() == 0.0 && value.abs() < 1.0e8).then_some(value as i32)
}

/// The block and face a use cue aims at.
fn use_target(values: &[f32]) -> Option<([i32; 3], u8)> {
    let [xh, xl, y, zh, zl, face] = *values.get(..6)? else {
        return None;
    };
    let y = (y.fract() == 0.0 && y.abs() < 4096.0).then_some(y as i32)?;
    let face = (face.fract() == 0.0 && (0.0..6.0).contains(&face)).then_some(face as u8)?;
    Some(([coordinate(xh, xl)?, y, coordinate(zh, zl)?], face))
}

/// A hotbar slot cue's slot.
fn hotbar_slot(values: &[f32]) -> Option<u8> {
    let slot = *values.first()?;
    (slot.fract() == 0.0 && (0.0..9.0).contains(&slot)).then_some(slot as u8)
}

/// The jetpack speed a `[enabled, speed]` cue asks for, clamped to the simulator's range the
/// way `set_jetpack` stores it, so an unchanged request compares equal.
fn jetpack_target(values: &[f32]) -> Option<f32> {
    let enabled = values.first().is_some_and(|on| *on > 0.5);
    let speed = values.get(1).copied().filter(|speed| speed.is_finite())?;
    enabled.then(|| speed.clamp(0.0, sim::MAX_JETPACK_SPEED as f32))
}

/// The render switches a render cue asks for; no cue shows everything natively.
fn render_state(values: Option<&[f32]>) -> (RenderFilter, MarkerOverride) {
    let Some(values) = values else {
        return (RenderFilter::default(), MarkerOverride::Native);
    };
    let hidden = |index: usize| values.get(index).is_some_and(|value| *value < 0.5);
    let shown = |index: usize| values.get(index).is_some_and(|value| *value > 0.5);
    let filter = RenderFilter {
        hide_particles: hidden(0),
        hide_actors: hidden(1),
        hide_block_entities: hidden(2),
        hide_dropped_items: hidden(3),
    };
    let markers = if hidden(4) {
        MarkerOverride::Hidden
    } else if shown(5) {
        MarkerOverride::Always
    } else {
        MarkerOverride::Native
    };
    (filter, markers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jetpack_cue_clamps_and_turns_off() {
        assert_eq!(jetpack_target(&[1.0, 1.5]), Some(1.5));
        assert_eq!(
            jetpack_target(&[1.0, 9.0]),
            Some(sim::MAX_JETPACK_SPEED as f32)
        );
        assert_eq!(jetpack_target(&[0.0, 1.0]), None);
        assert_eq!(jetpack_target(&[1.0, f32::NAN]), None);
        assert_eq!(jetpack_target(&[]), None);
    }

    #[test]
    fn use_and_slot_cues_decode_whole_values() {
        let x: i32 = -1_234_567;
        let (xh, xl) = (x.div_euclid(65536) as f32, x.rem_euclid(65536) as f32);
        assert_eq!(
            use_target(&[xh, xl, 64.0, 0.0, 5.0, 1.0]),
            Some(([x, 64, 5], 1))
        );
        assert_eq!(use_target(&[0.0, 0.5, 64.0, 0.0, 5.0, 1.0]), None);
        assert_eq!(use_target(&[0.0, 0.0, 64.0, 0.0, 5.0, 6.0]), None);
        assert_eq!(use_target(&[0.0, 0.0]), None);
        assert_eq!(hotbar_slot(&[8.0]), Some(8));
        assert_eq!(hotbar_slot(&[9.0]), None);
    }

    #[test]
    fn render_cue_maps_to_switches() {
        assert_eq!(
            render_state(None),
            (RenderFilter::default(), MarkerOverride::Native)
        );
        let (filter, markers) = render_state(Some(&[0.0, 1.0, 0.0, 1.0, 1.0, 1.0]));
        assert!(filter.hide_particles && filter.hide_block_entities);
        assert!(!filter.hide_actors && !filter.hide_dropped_items);
        assert_eq!(markers, MarkerOverride::Always);
        let (_, markers) = render_state(Some(&[1.0, 1.0, 1.0, 1.0, 0.0, 1.0]));
        assert_eq!(markers, MarkerOverride::Hidden);
    }
}
