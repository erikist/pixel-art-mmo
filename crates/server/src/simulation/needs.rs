use bevy_ecs::prelude::*;
use shared::components::{Dead, Health, Needs};

const HUNGER_RATE: f32 = 0.05;
const THIRST_RATE: f32 = 0.08;
const FATIGUE_RATE: f32 = 0.03;
const SOCIAL_RATE: f32 = 0.02;
const STARVATION_THRESHOLD: f32 = 90.0;
const STARVATION_DAMAGE: i32 = 2;
const DEHYDRATION_DAMAGE: i32 = 3;

pub fn decay_needs_system(mut query: Query<(Entity, &mut Needs, &mut Health), Without<Dead>>, mut commands: Commands) {
    for (entity, mut needs, mut health) in &mut query {
        needs.hunger = (needs.hunger + HUNGER_RATE).min(100.0);
        needs.thirst = (needs.thirst + THIRST_RATE).min(100.0);
        needs.fatigue = (needs.fatigue + FATIGUE_RATE).min(100.0);
        needs.social = (needs.social + SOCIAL_RATE).min(100.0);

        if needs.hunger > STARVATION_THRESHOLD {
            health.take_damage(STARVATION_DAMAGE);
        }
        if needs.thirst > STARVATION_THRESHOLD {
            health.take_damage(DEHYDRATION_DAMAGE);
        }

        if health.is_dead() {
            commands.entity(entity).insert(Dead);
        }
    }
}
