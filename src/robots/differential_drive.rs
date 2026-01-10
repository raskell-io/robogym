use nalgebra::Vector3;
use robogym_core::{
    ActionSpace, Actuator, DistanceSensor, MotorActuator, NoiseModel, ObservationSpace, Robot,
    RobotConfig, Sensor,
};

/// Differential drive robot with distance sensors
pub struct DifferentialDriveRobot {
    config: RobotConfig,
    sensors: Vec<Box<dyn Sensor>>,
    actuators: Vec<Box<dyn Actuator>>,
}

impl DifferentialDriveRobot {
    pub fn new(config: RobotConfig) -> Self {
        // Create 8 distance sensors in a ring
        let num_sensors = 8;
        let mut sensors: Vec<Box<dyn Sensor>> = Vec::with_capacity(num_sensors);
        let angle_step = std::f32::consts::TAU / num_sensors as f32;

        for i in 0..num_sensors {
            let angle = i as f32 * angle_step;
            let direction = Vector3::new(angle.cos(), 0.0, angle.sin());
            let sensor = DistanceSensor::new(format!("distance_{}", i), 5.0, direction)
                .with_noise(NoiseModel::new(0.05, 0.0));
            sensors.push(Box::new(sensor));
        }

        // Create 2 motor actuators (left and right wheels)
        let actuators: Vec<Box<dyn Actuator>> = vec![
            Box::new(MotorActuator::new("left_wheel", 5.0)),
            Box::new(MotorActuator::new("right_wheel", 5.0)),
        ];

        Self {
            config,
            sensors,
            actuators,
        }
    }
}

impl Robot for DifferentialDriveRobot {
    fn config(&self) -> &RobotConfig {
        &self.config
    }

    fn sensors(&self) -> &[Box<dyn Sensor>] {
        &self.sensors
    }

    fn sensors_mut(&mut self) -> &mut [Box<dyn Sensor>] {
        &mut self.sensors
    }

    fn actuators(&self) -> &[Box<dyn Actuator>] {
        &self.actuators
    }

    fn actuators_mut(&mut self) -> &mut [Box<dyn Actuator>] {
        &mut self.actuators
    }

    fn observation_space(&self) -> ObservationSpace {
        // 8 distance sensors + 4 IMU (quaternion) + 3 angular velocity + 2 goal relative position
        ObservationSpace::new(8 + 4 + 3 + 2)
    }

    fn action_space(&self) -> ActionSpace {
        // 2 wheel velocities, normalized to [-1, 1]
        ActionSpace::new(2)
    }
}
