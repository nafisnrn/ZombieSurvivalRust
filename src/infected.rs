use bevy::prelude::*;

use crate::{player::Player, survival::SurvivalVitals};

#[derive(Component)]
struct Infected;

pub struct InfectedPlugin;

impl Plugin for InfectedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_infected)
            .add_systems(Update, infected_awareness);
    }
}

fn spawn_infected(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let body_mesh = meshes.add(Capsule3d::default());
    let body_material = materials.add(Color::srgb(0.25, 0.31, 0.27));

    for position in [
        Vec3::new(-24.0, 1.0, -13.0),
        Vec3::new(28.0, 1.0, -25.0),
        Vec3::new(18.0, 1.0, 31.0),
        Vec3::new(-36.0, 1.0, 28.0),
    ] {
        commands.spawn((
            Infected,
            Mesh3d(body_mesh.clone()),
            MeshMaterial3d(body_material.clone()),
            Transform::from_translation(position),
        ));
    }
}

/// Simple proximity-based awareness for the current milestone. The infected
/// approach the player; remaining close increases the exposure meter.
fn infected_awareness(
    time: Res<Time>,
    mut player: Query<(&Transform, &mut SurvivalVitals), With<Player>>,
    mut infected: Query<&mut Transform, With<Infected>>,
) {
    let Ok((player_transform, mut vitals)) = player.single_mut() else {
        return;
    };

    let player_position = player_transform.translation;
    let mut nearby = false;

    for mut infected_transform in &mut infected {
        let offset = player_position - infected_transform.translation;
        let distance = offset.length();

        if distance < 28.0 {
            nearby = true;
            if distance > 2.8 {
                let direction = offset / distance;
                infected_transform.translation += direction * 1.35 * time.delta_secs();
                let look_target = Vec3::new(
                    player_position.x,
                    infected_transform.translation.y,
                    player_position.z,
                );
                infected_transform.look_at(look_target, Vec3::Y);
            }
        }
    }

    if nearby {
        vitals.exposure = (vitals.exposure + 0.7 * time.delta_secs()).min(100.0);
    }
}
