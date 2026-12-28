use bevy::prelude::*;

use crate::player::Player;

#[derive(Component)]
pub struct SurvivalVitals {
    pub health: f32,
    pub hunger: f32,
    pub thirst: f32,
    pub stamina: f32,
    pub exposure: f32,
}

impl Default for SurvivalVitals {
    fn default() -> Self {
        Self {
            health: 100.0,
            hunger: 100.0,
            thirst: 100.0,
            stamina: 100.0,
            exposure: 0.0,
        }
    }
}

pub struct SurvivalPlugin;

impl Plugin for SurvivalPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_survival_needs);
    }
}

/// Baseline survival simulation. Gathering, hydration and treatment interactions
/// will be added as separate systems in later milestones.
fn update_survival_needs(
    time: Res<Time>,
    mut player: Query<&mut SurvivalVitals, With<Player>>,
) {
    let Ok(mut vitals) = player.single_mut() else {
        return;
    };

    let delta = time.delta_secs();
    vitals.hunger = (vitals.hunger - 0.12 * delta).max(0.0);
    vitals.thirst = (vitals.thirst - 0.20 * delta).max(0.0);
    vitals.stamina = (vitals.stamina + 5.0 * delta).min(100.0);
    vitals.exposure = (vitals.exposure - 0.08 * delta).max(0.0);

    if vitals.hunger <= 0.0 || vitals.thirst <= 0.0 {
        vitals.health = (vitals.health - 0.35 * delta).max(0.0);
    }
}
