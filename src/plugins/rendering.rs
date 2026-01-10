use bevy::prelude::*;

pub struct RenderingPlugin;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.15)))
            .add_systems(Startup, setup_lighting)
            .add_systems(Startup, setup_ground_visual);
    }
}

fn setup_lighting(mut commands: Commands) {
    // Directional light (sun)
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 20.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Ambient light
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 200.0,
    });
}

fn setup_ground_visual(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Ground plane visual
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(100.0, 100.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.35, 0.3),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Grid lines for reference
    let grid_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.5, 0.5, 0.5, 0.3),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    for i in -10..=10 {
        let pos = i as f32 * 1.0;
        // X-axis lines
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.02, 0.001, 20.0))),
            MeshMaterial3d(grid_material.clone()),
            Transform::from_xyz(pos, 0.001, 0.0),
        ));
        // Z-axis lines
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(20.0, 0.001, 0.02))),
            MeshMaterial3d(grid_material.clone()),
            Transform::from_xyz(0.0, 0.001, pos),
        ));
    }
}
