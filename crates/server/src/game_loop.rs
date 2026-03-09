use bevy_ecs::prelude::*;
use shared::commands::Command;
use shared::time::GameTime;

#[derive(Component)]
struct Corpse;

use crate::simulation::movement::movement_system;
use crate::simulation::needs::decay_needs_system;
use crate::simulation::actions::process_commands;
use crate::simulation::world::world_simulation_system;
use crate::world::WorldMap;

#[derive(Resource, Default)]
pub struct CommandQueue {
    pub commands: Vec<Command>,
}

impl CommandQueue {
    pub fn push(&mut self, cmd: Command) {
        self.commands.push(cmd);
    }

    pub fn drain(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.commands)
    }
}

#[derive(Resource)]
pub struct SimStats {
    pub total_deaths: u32,
    pub total_items_crafted: u32,
    pub total_items_gathered: u32,
}

impl Default for SimStats {
    fn default() -> Self {
        Self {
            total_deaths: 0,
            total_items_crafted: 0,
            total_items_gathered: 0,
        }
    }
}

pub fn run_tick(world: &mut World) {
    // 1. Drain command queue and process actions
    let commands = world.resource_mut::<CommandQueue>().drain();
    process_commands(&commands, world);

    // 2. Movement system
    let mut schedule = Schedule::default();
    schedule.add_systems(movement_system);
    schedule.run(world);

    // 3. Needs decay
    let mut needs_schedule = Schedule::default();
    needs_schedule.add_systems(decay_needs_system);
    needs_schedule.run(world);

    // 4. World simulation
    let game_time = world.resource::<GameTime>().clone();
    let world_map = world.resource_mut::<WorldMap>();
    world_simulation_system(world_map.into_inner(), &game_time);

    // 5. Count new deaths and mark as processed
    let mut newly_dead = Vec::new();
    {
        let mut query = world.query_filtered::<(Entity, &shared::components::CharacterName), (With<shared::components::Dead>, Without<Corpse>)>();
        for (entity, name) in query.iter(world) {
            let tick = world.resource::<GameTime>().tick;
            println!("[Tick {}] {} has died!", tick, name.0);
            newly_dead.push(entity);
        }
    }
    if !newly_dead.is_empty() {
        let count = newly_dead.len() as u32;
        for entity in newly_dead {
            world.entity_mut(entity).insert(Corpse);
        }
        world.resource_mut::<SimStats>().total_deaths += count;
    }

    // 6. Advance game time
    world.resource_mut::<GameTime>().advance();
}
