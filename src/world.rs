use bevy::prelude::*;

#[derive(Resource)]
pub struct WorldSeed(pub u64);

#[derive(Resource)]
struct DayCycle {
    elapsed_seconds: f32,
}

#[derive(Component)]
struct SunLight;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_world)
            .add_systems(Update, advance_day_cycle);
    }
}

/// Builds a deterministic greybox forest. Every prop reuses shared meshes and
/// materials to keep this first mobile milestone inexpensive to render.
fn build_world(
    mut commands: Commands,
    seed: Res<WorldSeed>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(DayCycle {
        elapsed_seconds: 95.0,
    });

    let ground_mesh = meshes.add(Plane3d::default().mesh().size(220.0, 220.0));
    let ground_material = materials.add(Color::srgb(0.16, 0.21, 0.16));
    commands.spawn((
        Mesh3d(ground_mesh),
        MeshMaterial3d(ground_material),
        Transform::default(),
    ));

    let trunk_mesh = meshes.add(Cylinder::new(0.28, 2.7));
    let canopy_mesh = meshes.add(Sphere::new(1.45));
    let trunk_material = materials.add(Color::srgb(0.24, 0.17, 0.11));
    let canopy_material = materials.add(Color::srgb(0.12, 0.25, 0.14));

    for index in 0..72_u64 {
        let x = (sample(seed.0, index, 1) * 2.0 - 1.0) * 88.0;
        let z = (sample(seed.0, index, 2) * 2.0 - 1.0) * 88.0;

        if x.abs() < 9.0 && z.abs() < 9.0 {
            continue;
        }

        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_material.clone()),
            Transform::from_xyz(x, 1.35, z),
        ));
        commands.spawn((
            Mesh3d(canopy_mesh.clone()),
            MeshMaterial3d(canopy_material.clone()),
            Transform::from_xyz(x, 3.0, z)
                .with_scale(Vec3::new(1.0, 0.85 + sample(seed.0, index, 3) * 0.35, 1.0)),
        ));
    }

    let rock_mesh = meshes.add(Sphere::new(0.62));
    let rock_material = materials.add(Color::srgb(0.31, 0.32, 0.30));

    for index in 0..34_u64 {
        let x = (sample(seed.0, index, 4) * 2.0 - 1.0) * 95.0;
        let z = (sample(seed.0, index, 5) * 2.0 - 1.0) * 95.0;
        let scale = 0.55 + sample(seed.0, index, 6) * 1.2;

        commands.spawn((
            Mesh3d(rock_mesh.clone()),
            MeshMaterial3d(rock_material.clone()),
            Transform::from_xyz(x, 0.35 * scale, z)
                .with_scale(Vec3::new(scale * 1.2, scale * 0.8, scale)),
        ));
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadows_enabled: false,
            color: Color::srgb(0.96, 0.90, 0.76),
            ..default()
        },
        SunLight,
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -std::f32::consts::FRAC_PI_4,
            std::f32::consts::FRAC_PI_4,
            0.0,
        )),
    ));
}

fn advance_day_cycle(
    time: Res<Time>,
    mut cycle: ResMut<DayCycle>,
    mut sun: Query<&mut DirectionalLight, With<SunLight>>,
) {
    cycle.elapsed_seconds = (cycle.elapsed_seconds + time.delta_secs()).rem_euclid(480.0);
    let phase = cycle.elapsed_seconds / 480.0 * std::f32::consts::TAU;
    let daylight = (phase.sin() * 0.5 + 0.5).clamp(0.08, 1.0);
    let illuminance = 350.0 + daylight * 9_000.0;

    for mut light in &mut sun {
        light.illuminance = illuminance;
    }
}

fn sample(seed: u64, index: u64, channel: u64) -> f32 {
    let mut value = seed
        ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ channel.wrapping_mul(0xD1B5_4A32_D192_ED03);
    value ^= value >> 30;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^= value >> 31;

    ((value >> 40) as u32) as f32 / 16_777_215.0
}
