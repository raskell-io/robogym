pub mod environment_view;
pub mod robot_builder;
pub mod training_panel;

use bevy::prelude::*;
use bevy_egui::EguiPlugin;

pub use training_panel::TrainingPanelPlugin;

/// Main UI plugin
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin)
            .add_plugins(TrainingPanelPlugin);
    }
}
