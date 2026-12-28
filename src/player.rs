use bevy::prelude::*;
use bevy::input::touch::Touches;
use bevy::window::PrimaryWindow;

use crate::survival::SurvivalVitals;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
struct FollowCamera;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, (move_player, follow_player_camera).chain());
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let body_mesh = meshes.add(Capsule3d::default());
    let body_material = materials.add(Color::srgb(0.42, 0.48, 0.40));

    commands.spawn((
        Player,
        SurvivalVitals::default(),
        Mesh3d(body_mesh),
        MeshMaterial3d(body_material),
        Transform::from_xyz(0.0, 1.0, 0.0),
    ));

    commands.spawn((
        Camera3d::default(),
        FollowCamera,
        Transform::from_xyz(0.0, 7.0, 11.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
}

/// Keyboard controls support desktop testing. A drag that begins on the left side
/// of the screen acts as a virtual joystick on Android touchscreens.
fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut players: Query<(&mut Transform, &mut SurvivalVitals), With<Player>>,
) {
    let Ok((mut transform, mut vitals)) = players.single_mut() else {
        return;
    };

    let mut movement = Vec2::ZERO;

    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        movement.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        movement.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        movement.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        movement.x += 1.0;
    }

    let screen_width = windows.single().map(|window| window.width()).unwrap_or(1280.0);
    for touch in touches.iter() {
        if touch.start_position().x <= screen_width * 0.48 {
            let drag = touch.distance() / 72.0;
            movement += Vec2::new(drag.x, -drag.y).clamp_length_max(1.0);
        }
    }

    if movement.length_squared() <= 0.001 {
        return;
    }

    movement = movement.clamp_length_max(1.0);
    let sprint_requested =
        keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let sprinting = sprint_requested && vitals.stamina > 1.0;
    let speed = if sprinting { 7.0 } else { 4.4 };

    if sprinting {
        vitals.stamina = (vitals.stamina - 18.0 * time.delta_secs()).max(0.0);
    }

    let direction = Vec3::new(movement.x, 0.0, -movement.y);
    transform.translation += direction * speed * time.delta_secs();
    transform.translation.y = 1.0;
}

fn follow_player_camera(
    time: Res<Time>,
    player: Query<&Transform, With<Player>>,
    mut cameras: Query<&mut Transform, (With<FollowCamera>, Without<Player>)>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let Ok(mut camera_transform) = cameras.single_mut() else {
        return;
    };

    let focus = player_transform.translation + Vec3::Y * 0.85;
    let desired = player_transform.translation + Vec3::new(0.0, 6.0, 9.0);
    let blend = 1.0 - (-8.0 * time.delta_secs()).exp();

    camera_transform.translation = camera_transform.translation.lerp(desired, blend);
    camera_transform.look_at(focus, Vec3::Y);
}
