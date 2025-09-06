use bevy::prelude::*;
use bevy_egui::egui;
use bevy_egui::egui::ScrollArea;
use bevy_egui::{EguiContext, PrimaryEguiContext};
use crate::resources::{UiState, PickingMode};

/// The system responsible for creating and managing the Egui debug window.
/// Provides controls for toggling raycast visualization and other debug features.
pub fn ui_system(
    mut egui_ctx: Query<&mut EguiContext, With<PrimaryEguiContext>>,
    mut ui_state: ResMut<UiState>,
) {
    let Ok(mut egui_ctx) = egui_ctx.single_mut() else {
        return;
    };

    egui::Window::new("Debug")
        .collapsible(true)
        .resizable(false)
        .anchor(egui::Align2::RIGHT_TOP, [10.0, 10.0])
        .show(egui_ctx.get_mut(), |ui| {
            ui.label(format!("This is a label"));
            ui.separator();
            ScrollArea::vertical().show(ui, |ui| {
                ui.separator();
                ui.label("Another label");

                if ui
                    .checkbox(&mut ui_state.show_debug_ray, "Show Raycast Hits")
                    .changed()
                {
                        debug!("Show Raycast Hits toggled: {}", ui_state.show_debug_ray);
                }

                ui.label(format!("Debug ray enabled: {}", ui_state.show_debug_ray));

                ui.separator();
                ui.label("Picking Mode:");
                ui.radio_value(&mut ui_state.picking_mode, PickingMode::Custom, "Custom Raycasting");
                ui.radio_value(&mut ui_state.picking_mode, PickingMode::BuiltIn, "Built-in Picking");

                if ui
                    .checkbox(&mut ui_state.checkbox_checked, "A checkbox")
                    .changed()
                {
                        info!("Checkbox toggled");
                    if ui_state.checkbox_checked {
                            info!("Checkbox is now checked");
                    } else {
                            info!("Checkbox is now unchecked");
                    }
                }

                ui.separator();

                if ui.button("A button").clicked() {
                        info!("Button clicked");
                }

                ui.separator();
                ui.label("Marker Settings:");

                ui.add(
                    egui::Slider::new(&mut ui_state.marker_duration_seconds, 1.0..=300.0)
                        .text("Duration (seconds)"),
                );

                ui.label(format!(
                    "Current duration: {:.1}s",
                    ui_state.marker_duration_seconds
                ));
            });
        });
}
