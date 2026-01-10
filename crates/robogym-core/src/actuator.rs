use serde::{Deserialize, Serialize};

/// Limits for an actuator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActuatorLimits {
    pub min: f32,
    pub max: f32,
}

impl ActuatorLimits {
    pub fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }

    /// Clamp a value to these limits
    pub fn clamp(&self, value: f32) -> f32 {
        value.clamp(self.min, self.max)
    }

    /// Normalize a value from [-1, 1] to [min, max]
    pub fn denormalize(&self, normalized: f32) -> f32 {
        let clamped = normalized.clamp(-1.0, 1.0);
        let range = self.max - self.min;
        self.min + (clamped + 1.0) * 0.5 * range
    }
}

/// Command to an actuator
#[derive(Debug, Clone)]
pub enum ActuatorCommand {
    /// Velocity command (e.g., for motors)
    Velocity(f32),
    /// Position command (e.g., for servos)
    Position(f32),
    /// Torque/force command
    Torque(f32),
}

impl Default for ActuatorCommand {
    fn default() -> Self {
        ActuatorCommand::Velocity(0.0)
    }
}

/// Trait for actuators
pub trait Actuator: Send + Sync {
    /// Get the actuator's name
    fn name(&self) -> &str;

    /// Get the actuator's limits
    fn limits(&self) -> &ActuatorLimits;

    /// Set the command for this actuator
    fn set_command(&mut self, command: ActuatorCommand);

    /// Get the current command
    fn current_command(&self) -> &ActuatorCommand;
}

/// Motor actuator (velocity controlled)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotorActuator {
    pub name: String,
    pub limits: ActuatorLimits,
    #[serde(skip)]
    current_command: ActuatorCommand,
}

impl MotorActuator {
    pub fn new(name: impl Into<String>, max_velocity: f32) -> Self {
        Self {
            name: name.into(),
            limits: ActuatorLimits::new(-max_velocity, max_velocity),
            current_command: ActuatorCommand::Velocity(0.0),
        }
    }

    pub fn velocity(&self) -> f32 {
        match &self.current_command {
            ActuatorCommand::Velocity(v) => *v,
            _ => 0.0,
        }
    }
}

impl Actuator for MotorActuator {
    fn name(&self) -> &str {
        &self.name
    }

    fn limits(&self) -> &ActuatorLimits {
        &self.limits
    }

    fn set_command(&mut self, command: ActuatorCommand) {
        if let ActuatorCommand::Velocity(v) = command {
            let clamped = self.limits.clamp(v);
            self.current_command = ActuatorCommand::Velocity(clamped);
        }
    }

    fn current_command(&self) -> &ActuatorCommand {
        &self.current_command
    }
}
