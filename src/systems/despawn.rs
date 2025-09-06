use bevy::prelude::*;
use crate::components::EphemeralMarker;

/// A system that despawns an ephemeral marker entity when its lifetime timer expires.
/// This keeps the scene clean by removing temporary visual indicators after a set duration.
pub fn despawn_markers_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut EphemeralMarker)>,
) {
    for (entity, mut marker) in query.iter_mut() {
        marker.timer.tick(time.delta());

        if marker.timer.finished() {
            commands.entity(entity).despawn();
        }
    }
}
