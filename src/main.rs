//! Bevy Picking Examples Binary
//!
//! A Bevy application demonstrating both custom ray-triangle intersection/picking and bevy's built-in picking systems.

use bevy::prelude::*;
use bevy::prelude::MeshPickingPlugin;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};
use bevy_picking_examples::*;

fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, EguiPlugin::default(), MeshPickingPlugin))
        .add_systems(EguiPrimaryContextPass, ui_system)
        .insert_resource(UiState {
            show_debug_ray: false,
            checkbox_checked: false,
            marker_duration_seconds: 60.0,
            picking_mode: PickingMode::Custom,
        })
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (custom_raycast_system, despawn_markers_system, builtin_picking_system))
        .run()
}
