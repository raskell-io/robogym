mod plugins;
mod robots;

use bevy::prelude::*;
use robogym_physics::PhysicsPlugin;
use robogym_ui::UiPlugin;

use plugins::{CameraPlugin, RenderingPlugin, SimulationPlugin};

fn main() {
    // Set up panic hook for WASM
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "RoboGym - Robotics Training Simulator".into(),
                resolution: (1280.0, 720.0).into(),
                canvas: Some("#robogym-canvas".into()),
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(PhysicsPlugin)
        .add_plugins(UiPlugin)
        .add_plugins(RenderingPlugin)
        .add_plugins(CameraPlugin)
        .add_plugins(SimulationPlugin)
        .run();
}
