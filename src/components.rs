use bevy::prelude::*;

/// A component that marks an entity for temporary existence.
#[derive(Component)]
pub struct EphemeralMarker {
    pub timer: Timer,
}

/// A component that marks an entity as a hittable target for raycasting when using the custom picking system.
#[derive(Component)]
pub struct HittableTarget;
