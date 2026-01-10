use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use robogym_core::RobotConfig;

use crate::{RobotMarker, WheelMotor, WheelSide};

/// Robot body component
#[derive(Component)]
pub struct RobotBody {
    pub config: RobotConfig,
}

/// Bundle for spawning a differential drive robot
#[derive(Bundle)]
pub struct DifferentialDriveBundle {
    pub body: RobotBody,
    pub marker: RobotMarker,
    pub rigid_body: RigidBody,
    pub collider: Collider,
    pub velocity: Velocity,
    pub external_force: ExternalForce,
    pub damping: Damping,
    pub friction: Friction,
    pub transform: Transform,
}

impl DifferentialDriveBundle {
    pub fn new(config: RobotConfig, position: Vec3) -> Self {
        Self {
            body: RobotBody {
                config: config.clone(),
            },
            marker: RobotMarker,
            rigid_body: RigidBody::Dynamic,
            collider: Collider::cylinder(config.height / 2.0, config.radius),
            velocity: Velocity::zero(),
            external_force: ExternalForce::default(),
            damping: Damping {
                linear_damping: 2.0,
                angular_damping: 2.0,
            },
            friction: Friction::coefficient(0.5),
            transform: Transform::from_translation(position),
        }
    }
}

/// Spawn a differential drive robot with wheels
pub fn spawn_differential_drive(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    config: RobotConfig,
    position: Vec3,
) -> Entity {
    let robot_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.5, 0.9),
        ..default()
    });

    let wheel_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.2, 0.2),
        ..default()
    });

    // Spawn main body
    let robot = commands
        .spawn((
            DifferentialDriveBundle::new(config.clone(), position),
            Mesh3d(meshes.add(Cylinder::new(config.radius, config.height))),
            MeshMaterial3d(robot_material.clone()),
        ))
        .id();

    // Spawn wheels as visual indicators (physics uses single body for simplicity)
    let wheel_offset = config.radius * 0.8;
    let wheel_radius = config.height * 0.4;

    // Left wheel visual
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(wheel_radius, 0.05))),
        MeshMaterial3d(wheel_material.clone()),
        Transform::from_translation(Vec3::new(-wheel_offset, 0.0, 0.0))
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        WheelMotor {
            side: WheelSide::Left,
            target_velocity: 0.0,
        },
    ));

    // Right wheel visual
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(wheel_radius, 0.05))),
        MeshMaterial3d(wheel_material),
        Transform::from_translation(Vec3::new(wheel_offset, 0.0, 0.0))
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        WheelMotor {
            side: WheelSide::Right,
            target_velocity: 0.0,
        },
    ));

    robot
}
