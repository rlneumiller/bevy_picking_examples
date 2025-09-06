use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PickingMode {
    Custom,
    BuiltIn,
}

#[derive(Resource)]
pub struct UiState {
    pub show_debug_ray: bool,
    pub checkbox_checked: bool,
    pub marker_duration_seconds: f32,
    pub picking_mode: PickingMode,
}
