use bevy::prelude::*;

mod infected;
mod player;
mod survival;
mod ui;
mod world;

/// Bevy generates the Android NativeActivity entry point from this function.
#[bevy_main]
pub fn main() {
    run();
}

/// Shared application bootstrap for the Android game.
pub fn run() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Zombie Survival".to_string(),
                    resolution: (1280.0, 720.0).into(),
                    resizable: true,
                    ..default()
                }),
                ..default()
            }),
        )
        .insert_resource(world::WorldSeed(0xA17E_2026))
        .add_plugins((
            world::WorldPlugin,
            player::PlayerPlugin,
            survival::SurvivalPlugin,
            infected::InfectedPlugin,
            ui::HudPlugin,
        ))
        .run();
}
