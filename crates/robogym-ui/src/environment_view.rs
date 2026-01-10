use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use robogym_core::EnvironmentConfig;

/// Resource for environment view state
#[derive(Resource)]
pub struct EnvironmentViewState {
    pub config: EnvironmentConfig,
    pub is_open: bool,
    pub show_debug: bool,
}

impl Default for EnvironmentViewState {
    fn default() -> Self {
        Self {
            config: EnvironmentConfig::default(),
            is_open: false,
            show_debug: false,
        }
    }
}

/// System for environment configuration UI
pub fn environment_view_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<EnvironmentViewState>,
) {
    if !state.is_open {
        return;
    }

    egui::Window::new("Environment")
        .default_pos([280.0, 10.0])
        .default_width(300.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Environment Configuration");

            ui.add(
                egui::Slider::new(&mut state.config.max_steps, 100..=10000)
                    .text("Max Steps"),
            );
            ui.add(
                egui::Slider::new(&mut state.config.arena_size, 5.0..=50.0)
                    .text("Arena Size (m)"),
            );
            ui.add(
                egui::Slider::new(&mut state.config.num_obstacles, 0..=20)
                    .text("Num Obstacles"),
            );

            ui.separator();

            ui.checkbox(&mut state.show_debug, "Show Debug Info");

            ui.separator();

            if ui.button("Reset Environment").clicked() {
                // TODO: Trigger environment reset
            }

            if ui.button("Close").clicked() {
                state.is_open = false;
            }
        });
}
