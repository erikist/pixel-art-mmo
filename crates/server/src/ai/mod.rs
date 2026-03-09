pub mod behavior;
pub mod lod;
pub mod personality;
pub mod utility;

use bevy_ecs::prelude::*;
use shared::commands::Command;
use shared::components::*;

use crate::game_loop::CommandQueue;
use crate::world::WorldMap;
use lod::LodTier;
use utility::score_goals;
use behavior::execute_goal;

pub fn run_ai(world: &mut World, tick: u64) {
    let mut commands_to_add = Vec::new();
    let mut rng = rand::thread_rng();

    // Collect AI data
    let mut ai_entities: Vec<(Entity, Position, Needs, Inventory, NpcMind, LodTier)> = Vec::new();

    let mut query = world.query::<(
        Entity,
        &Position,
        &Needs,
        &Inventory,
        &Controller,
        &LodTier,
        &CharacterName,
    )>();

    for (entity, pos, needs, inv, controller, lod, _name) in query.iter(world) {
        if world.get::<Dead>(entity).is_some() {
            continue;
        }

        if let Controller::Npc(mind) = controller {
            if !lod.should_run(tick) {
                continue;
            }
            ai_entities.push((entity, pos.clone(), needs.clone(), inv.clone(), mind.clone(), *lod));
        }
    }

    // Process AI decisions (with read-only world access for pathfinding)
    let world_map = world.resource::<WorldMap>();

    for (entity, position, needs, inventory, mind, lod) in &ai_entities {
        let goal = score_goals(needs, mind);

        if let Some(cmd) = execute_goal(
            *entity,
            goal,
            position,
            needs,
            inventory,
            mind,
            world_map,
            &mut rng,
        ) {
            // Log decision for Active tier NPCs
            if *lod == LodTier::Active && tick % 50 == 0 {
                if let Some(name) = world.get::<CharacterName>(*entity) {
                    println!(
                        "[Tick {}] {} (hunger: {:.0}, thirst: {:.0}, fatigue: {:.0}) chose {} → {:?}",
                        tick, name.0, needs.hunger, needs.thirst, needs.fatigue, goal, cmd_summary(&cmd)
                    );
                }
            }
            commands_to_add.push(cmd);
        }
    }

    // Add commands to queue
    let mut queue = world.resource_mut::<CommandQueue>();
    for cmd in commands_to_add {
        queue.push(cmd);
    }
}

fn cmd_summary(cmd: &Command) -> String {
    match cmd {
        Command::MoveTo { target, .. } => format!("moving to ({}, {})", target.x, target.y),
        Command::Gather { target, .. } => format!("gathering at ({}, {})", target.x, target.y),
        Command::Craft { recipe, .. } => format!("crafting recipe #{}", recipe.0),
        Command::Cook { recipe, .. } => format!("cooking recipe #{}", recipe.0),
        Command::Eat { item, .. } => format!("eating item #{}", item.0),
        Command::Drink { .. } => "drinking".to_string(),
        Command::DrinkFromSource { target, .. } => format!("drinking from water at ({}, {})", target.x, target.y),
        Command::Rest { .. } => "resting".to_string(),
        Command::Attack { .. } => "attacking".to_string(),
        Command::PickUp { .. } => "picking up".to_string(),
        Command::DropItem { .. } => "dropping item".to_string(),
    }
}
