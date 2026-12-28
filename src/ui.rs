use bevy::prelude::*;

use crate::{player::Player, survival::SurvivalVitals};

#[derive(Component)]
struct HudStatus;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud)
            .add_systems(Update, refresh_hud);
    }
}

fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Text::new("HEALTH 100   HUNGER 100   THIRST 100"),
        TextFont {
            font_size: 22.0,
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.91, 0.84)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(22.0),
            top: Val::Px(18.0),
            ..default()
        },
        HudStatus,
    ));

    commands.spawn((
        Text::new("MOVE: drag on left side  |  DESKTOP: WASD / arrows  |  SPRINT: Shift"),
        TextFont {
            font_size: 15.0,
            ..default()
        },
        TextColor(Color::srgb(0.82, 0.82, 0.75)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(22.0),
            bottom: Val::Px(18.0),
            ..default()
        },
    ));
}

fn refresh_hud(
    player: Query<&SurvivalVitals, With<Player>>,
    mut hud: Query<&mut Text, With<HudStatus>>,
) {
    let Ok(vitals) = player.single() else {
        return;
    };
    let Ok(mut text) = hud.single_mut() else {
        return;
    };

    text.0 = format!(
        "HEALTH {:03.0}   HUNGER {:03.0}   THIRST {:03.0}\nSTAMINA {:03.0}   EXPOSURE {:03.0}",
        vitals.health,
        vitals.hunger,
        vitals.thirst,
        vitals.stamina,
        vitals.exposure,
    );
}
