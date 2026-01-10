use crate::{ActionSpace, Actuator, ObservationSpace, Sensor};
use serde::{Deserialize, Serialize};

/// Configuration for a robot's physical properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotConfig {
    pub name: String,
    pub mass: f32,
    pub radius: f32,
    pub height: f32,
}

impl Default for RobotConfig {
    fn default() -> Self {
        Self {
            name: "robot".to_string(),
            mass: 1.0,
            radius: 0.2,
            height: 0.1,
        }
    }
}

/// Trait defining a robot's interface
pub trait Robot: Send + Sync {
    /// Get the robot's configuration
    fn config(&self) -> &RobotConfig;

    /// Get all sensors on this robot
    fn sensors(&self) -> &[Box<dyn Sensor>];

    /// Get mutable access to sensors
    fn sensors_mut(&mut self) -> &mut [Box<dyn Sensor>];

    /// Get all actuators on this robot
    fn actuators(&self) -> &[Box<dyn Actuator>];

    /// Get mutable access to actuators
    fn actuators_mut(&mut self) -> &mut [Box<dyn Actuator>];

    /// Get the observation space for this robot
    fn observation_space(&self) -> ObservationSpace;

    /// Get the action space for this robot
    fn action_space(&self) -> ActionSpace;
}
