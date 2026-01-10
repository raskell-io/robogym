use nalgebra::{Quaternion, Vector3};
use serde::{Deserialize, Serialize};

/// Noise model for sensor readings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoiseModel {
    /// Standard deviation of Gaussian noise
    pub std_dev: f32,
    /// Bias offset
    pub bias: f32,
}

impl NoiseModel {
    pub fn new(std_dev: f32, bias: f32) -> Self {
        Self { std_dev, bias }
    }

    /// Apply noise to a value
    pub fn apply(&self, value: f32) -> f32 {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let noise: f32 = rng.gen::<f32>() * self.std_dev * 2.0 - self.std_dev;
        value + noise + self.bias
    }
}

/// Reading from a sensor
#[derive(Debug, Clone)]
pub enum SensorReading {
    /// Distance reading in meters
    Distance(f32),
    /// Multiple distance readings (e.g., from a lidar)
    Distances(Vec<f32>),
    /// IMU reading
    Imu(ImuReading),
    /// Generic float vector
    FloatVec(Vec<f32>),
}

impl SensorReading {
    /// Convert to a flat vector of floats
    pub fn to_vec(&self) -> Vec<f32> {
        match self {
            SensorReading::Distance(d) => vec![*d],
            SensorReading::Distances(ds) => ds.clone(),
            SensorReading::Imu(imu) => imu.to_vec(),
            SensorReading::FloatVec(v) => v.clone(),
        }
    }
}

/// IMU sensor reading
#[derive(Debug, Clone)]
pub struct ImuReading {
    pub orientation: Quaternion<f32>,
    pub angular_velocity: Vector3<f32>,
    pub linear_acceleration: Vector3<f32>,
}

impl ImuReading {
    pub fn to_vec(&self) -> Vec<f32> {
        vec![
            self.orientation.w,
            self.orientation.i,
            self.orientation.j,
            self.orientation.k,
            self.angular_velocity.x,
            self.angular_velocity.y,
            self.angular_velocity.z,
            self.linear_acceleration.x,
            self.linear_acceleration.y,
            self.linear_acceleration.z,
        ]
    }
}

/// Trait for sensors
pub trait Sensor: Send + Sync {
    /// Get the sensor's name
    fn name(&self) -> &str;

    /// Get the dimension of the sensor's output
    fn dimension(&self) -> usize;

    /// Get the noise model for this sensor
    fn noise_model(&self) -> Option<&NoiseModel>;

    /// Get the current reading (implementation needs physics world context)
    fn read_raw(&self) -> SensorReading;
}

/// Distance sensor configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistanceSensor {
    pub name: String,
    pub max_range: f32,
    pub direction: Vector3<f32>,
    pub noise: Option<NoiseModel>,
    #[serde(skip)]
    current_reading: f32,
}

impl DistanceSensor {
    pub fn new(name: impl Into<String>, max_range: f32, direction: Vector3<f32>) -> Self {
        Self {
            name: name.into(),
            max_range,
            direction: direction.normalize(),
            noise: None,
            current_reading: max_range,
        }
    }

    pub fn with_noise(mut self, noise: NoiseModel) -> Self {
        self.noise = Some(noise);
        self
    }

    pub fn set_reading(&mut self, distance: f32) {
        self.current_reading = distance.min(self.max_range);
    }
}

impl Sensor for DistanceSensor {
    fn name(&self) -> &str {
        &self.name
    }

    fn dimension(&self) -> usize {
        1
    }

    fn noise_model(&self) -> Option<&NoiseModel> {
        self.noise.as_ref()
    }

    fn read_raw(&self) -> SensorReading {
        let reading = if let Some(noise) = &self.noise {
            noise.apply(self.current_reading)
        } else {
            self.current_reading
        };
        SensorReading::Distance(reading)
    }
}
