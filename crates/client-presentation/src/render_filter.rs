//! Local switches that hide whole categories of world drawing. Each one empties a frame's input
//! list (submissions, dropped items) rather than any cache, so drawing resumes on the next frame
//! after it is turned off. Nothing here changes what the server observes.

use bevy::prelude::Resource;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderFilter {
    pub hide_particles: bool,
    /// Hides every actor body except the local player's own.
    pub hide_actors: bool,
    pub hide_block_entities: bool,
    /// Hides floating item entities; falling blocks, TNT and leads stay.
    pub hide_dropped_items: bool,
}

/// Keeps only the submissions of the local player's own body.
pub fn retain_local_actor(
    submissions: &mut Vec<render_model::ActorRigSubmission>,
    session_id: Option<u64>,
    local_runtime_id: u64,
) {
    submissions.retain(|submission| {
        let identity = &submission.input.identity;
        Some(identity.session_id) == session_id && identity.runtime_id == local_runtime_id
    });
}
