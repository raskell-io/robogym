use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use robogym_core::RobotConfig;

/// Resource for robot builder state
#[derive(Resource, Default)]
pub struct RobotBuilderState {
    pub config: RobotConfig,
    pub is_open: bool,
}

/// System for robot builder UI (placeholder for future expansion)
pub fn robot_builder_ui(mut contexts: EguiContexts, mut state: ResMut<RobotBuilderState>) {
    if !state.is_open {
        return;
    }

    egui::Window::new("Robot Builder")
        .default_pos([280.0, 10.0])
        .default_width(300.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Robot Configuration");

            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut state.config.name);
            });

            ui.add(egui::Slider::new(&mut state.config.mass, 0.1..=10.0).text("Mass (kg)"));
            ui.add(egui::Slider::new(&mut state.config.radius, 0.05..=1.0).text("Radius (m)"));
            ui.add(egui::Slider::new(&mut state.config.height, 0.05..=0.5).text("Height (m)"));

            ui.separator();

            if ui.button("Apply Changes").clicked() {
                // TODO: Respawn robot with new config
            }

            if ui.button("Close").clicked() {
                state.is_open = false;
            }
        });
}
