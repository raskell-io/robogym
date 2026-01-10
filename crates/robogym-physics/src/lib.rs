pub mod bodies;
pub mod sensors;
pub mod world;

use bevy::prelude::*;

pub use bodies::{DifferentialDriveBundle, RobotBody};
pub use sensors::RaycastSensor;
pub use world::PhysicsPlugin;

/// Component marking an entity as a robot
#[derive(Component)]
pub struct RobotMarker;

/// Component for robot wheel motors
#[derive(Component)]
pub struct WheelMotor {
    pub side: WheelSide,
    pub target_velocity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WheelSide {
    Left,
    Right,
}

/// Component for the robot's goal
#[derive(Component)]
pub struct Goal;

/// Component for obstacles
#[derive(Component)]
pub struct Obstacle;
