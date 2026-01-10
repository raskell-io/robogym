use bevy::prelude::*;
use robogym_core::{EnvironmentConfig, RobotConfig};
use robogym_physics::{bodies::spawn_differential_drive, Goal, Obstacle};

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SimulationState::default())
            .add_systems(Startup, setup_simulation)
            .add_systems(Update, simulation_step);
    }
}

#[derive(Resource)]
pub struct SimulationState {
    pub env_config: EnvironmentConfig,
    pub robot_config: RobotConfig,
    pub current_step: usize,
    pub is_running: bool,
    pub goal_position: Vec3,
}

impl Default for SimulationState {
    fn default() -> Self {
        Self {
            env_config: EnvironmentConfig::default(),
            robot_config: RobotConfig::default(),
            current_step: 0,
            is_running: true,
            goal_position: Vec3::new(5.0, 0.0, 5.0),
        }
    }
}

fn setup_simulation(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    state: Res<SimulationState>,
) {
    // Spawn the robot
    spawn_differential_drive(
        &mut commands,
        &mut meshes,
        &mut materials,
        state.robot_config.clone(),
        Vec3::new(0.0, 0.5, 0.0),
    );

    // Spawn goal marker
    let goal_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.9, 0.3),
        emissive: bevy::color::LinearRgba::rgb(0.2, 0.9, 0.3),
        ..default()
    });

    commands.spawn((
        Goal,
        Mesh3d(meshes.add(Cylinder::new(0.3, 0.1))),
        MeshMaterial3d(goal_material),
        Transform::from_translation(state.goal_position),
    ));

    // Spawn some obstacles
    let obstacle_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.3, 0.3),
        ..default()
    });

    let obstacle_positions = [
        Vec3::new(2.0, 0.25, 1.0),
        Vec3::new(-1.0, 0.25, 3.0),
        Vec3::new(3.0, 0.25, 4.0),
        Vec3::new(1.0, 0.25, -2.0),
        Vec3::new(-2.0, 0.25, -1.0),
    ];

    for pos in obstacle_positions.iter().take(state.env_config.num_obstacles) {
        commands.spawn((
            Obstacle,
            Mesh3d(meshes.add(Cuboid::new(0.5, 0.5, 0.5))),
            MeshMaterial3d(obstacle_material.clone()),
            Transform::from_translation(*pos),
            bevy_rapier3d::prelude::Collider::cuboid(0.25, 0.25, 0.25),
        ));
    }
}

fn simulation_step(mut state: ResMut<SimulationState>, keyboard: Res<ButtonInput<KeyCode>>) {
    // Toggle simulation with Space
    if keyboard.just_pressed(KeyCode::Space) {
        state.is_running = !state.is_running;
    }

    // Reset with R
    if keyboard.just_pressed(KeyCode::KeyR) {
        state.current_step = 0;
        // TODO: Full reset logic
    }

    if state.is_running {
        state.current_step += 1;
    }
}
