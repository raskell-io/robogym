use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

/// Plugin for physics world setup
pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
            .add_plugins(RapierDebugRenderPlugin::default().disabled())
            .add_systems(Startup, setup_ground)
            .add_systems(Update, apply_motor_forces);
    }
}

fn setup_ground(mut commands: Commands) {
    // Ground plane
    commands.spawn((
        Collider::cuboid(50.0, 0.1, 50.0),
        Transform::from_xyz(0.0, -0.1, 0.0),
        Friction::coefficient(0.8),
        Restitution::coefficient(0.0),
    ));
}

fn apply_motor_forces(
    mut query: Query<(&mut ExternalForce, &Transform, &crate::WheelMotor)>,
) {
    for (mut force, transform, motor) in query.iter_mut() {
        let forward = transform.forward();
        let target_force = *forward * motor.target_velocity * 10.0;
        force.force = target_force;
    }
}
