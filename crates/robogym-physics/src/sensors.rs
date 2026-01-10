use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use nalgebra::Vector3;

/// Component for raycast-based distance sensors
#[derive(Component)]
pub struct RaycastSensor {
    pub direction: Vector3<f32>,
    pub max_range: f32,
    pub current_reading: f32,
}

impl RaycastSensor {
    pub fn new(direction: Vector3<f32>, max_range: f32) -> Self {
        Self {
            direction: direction.normalize(),
            max_range,
            current_reading: max_range,
        }
    }
}

/// System to update raycast sensors
pub fn update_raycast_sensors(
    rapier_context: Single<&RapierContext>,
    mut sensors: Query<(&mut RaycastSensor, &GlobalTransform)>,
) {
    for (mut sensor, transform) in sensors.iter_mut() {
        let origin = transform.translation();
        let direction = transform
            .to_scale_rotation_translation()
            .1
            .mul_vec3(Vec3::new(
                sensor.direction.x,
                sensor.direction.y,
                sensor.direction.z,
            ));

        let ray = Ray3d::new(origin, Dir3::new(direction).unwrap_or(Dir3::Z));

        if let Some((_, distance)) = rapier_context.cast_ray(
            ray.origin,
            ray.direction.as_vec3(),
            sensor.max_range,
            true,
            QueryFilter::default(),
        ) {
            sensor.current_reading = distance;
        } else {
            sensor.current_reading = sensor.max_range;
        }
    }
}

/// Create a ring of distance sensors around a robot
pub fn create_sensor_ring(num_sensors: usize, max_range: f32) -> Vec<RaycastSensor> {
    let mut sensors = Vec::with_capacity(num_sensors);
    let angle_step = std::f32::consts::TAU / num_sensors as f32;

    for i in 0..num_sensors {
        let angle = i as f32 * angle_step;
        let direction = Vector3::new(angle.cos(), 0.0, angle.sin());
        sensors.push(RaycastSensor::new(direction, max_range));
    }

    sensors
}
