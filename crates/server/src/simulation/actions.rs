use bevy_ecs::prelude::*;
use shared::commands::Command;
use shared::components::*;
use shared::items::{self, ItemId};
use shared::recipes;
use shared::skills::{SkillCheckResult, SkillType};
use shared::tiles::{TileObject, TilePos};

use crate::simulation::movement::{PathState, find_path};
use crate::simulation::skills::perform_skill_check;
use crate::world::WorldMap;

#[derive(Component, Debug)]
pub struct ActionState {
    pub action: ActionKind,
    pub ticks_remaining: u16,
    pub target_pos: Option<TilePos>,
}

#[derive(Debug, Clone)]
pub enum ActionKind {
    Gathering(TilePos),
    Crafting(shared::recipes::RecipeId),
    Resting,
}

pub fn process_commands(
    commands_queue: &[Command],
    world: &mut World,
) {
    let mut rng = rand::thread_rng();

    for cmd in commands_queue {
        match cmd {
            Command::MoveTo { entity, target } => {
                // Only pathfind if entity doesn't already have a path
                if world.get::<PathState>(*entity).is_some() {
                    continue;
                }
                if world.get::<Dead>(*entity).is_some() {
                    continue;
                }
                let pos = match world.get::<Position>(*entity) {
                    Some(p) => p.0,
                    None => continue,
                };
                let world_map = world.resource::<WorldMap>();
                if let Some(path) = find_path(&pos, target, world_map, 500) {
                    if !path.is_empty() {
                        world.entity_mut(*entity).insert(PathState::new(path));
                    }
                }
            }

            Command::Gather { entity, target } => {
                if world.get::<Dead>(*entity).is_some() {
                    continue;
                }
                if world.get::<ActionState>(*entity).is_some() {
                    continue;
                }

                let pos = match world.get::<Position>(*entity) {
                    Some(p) => p.0,
                    None => continue,
                };

                // Must be adjacent or at the target
                if pos.manhattan_distance(target) > 1 {
                    continue;
                }

                let world_map = world.resource::<WorldMap>();
                let tile = match world_map.chunks.get_tile(target) {
                    Some(t) => t.clone(),
                    None => continue,
                };

                let (skill_type, difficulty, item_id) = match &tile.object {
                    Some(TileObject::Tree) => (SkillType::Woodcutting, 2u16, items::ids::WOOD),
                    Some(TileObject::Rock) => (SkillType::Mining, 3, items::ids::STONE),
                    Some(TileObject::BerryBush { has_berries: true }) => {
                        (SkillType::Foraging, 1, items::ids::BERRIES)
                    }
                    _ => continue,
                };

                let skills = match world.get_mut::<Skills>(*entity) {
                    Some(s) => s,
                    None => continue,
                };
                let mut skills_val = skills.clone();

                let result = perform_skill_check(&mut skills_val, skill_type, difficulty, &mut rng);
                // Write back skills
                if let Some(mut skills) = world.get_mut::<Skills>(*entity) {
                    *skills = skills_val;
                }

                match result {
                    SkillCheckResult::Success => {
                        let quantity = match &tile.object {
                            Some(TileObject::Tree) => 3,
                            Some(TileObject::Rock) => 2,
                            Some(TileObject::BerryBush { .. }) => 4,
                            _ => 1,
                        };

                        if let Some(mut inv) = world.get_mut::<Inventory>(*entity) {
                            inv.add(item_id, quantity);
                        }

                        // Modify world tile
                        let world_map = world.resource_mut::<WorldMap>();
                        if let Some(tile_data) = world_map.into_inner().chunks.get_tile_mut(target) {
                            match &tile_data.object {
                                Some(TileObject::BerryBush { .. }) => {
                                    tile_data.object =
                                        Some(TileObject::BerryBush { has_berries: false });
                                }
                                _ => {
                                    // Trees and rocks are removed on gather
                                    tile_data.object = None;
                                }
                            }
                        }
                    }
                    SkillCheckResult::PartialFailure => {
                        // Get some materials but less
                        if let Some(mut inv) = world.get_mut::<Inventory>(*entity) {
                            inv.add(item_id, 1);
                        }
                    }
                    SkillCheckResult::CatastrophicFailure => {
                        // Take damage
                        if let Some(mut health) = world.get_mut::<Health>(*entity) {
                            health.take_damage(5);
                        }
                    }
                    _ => {} // Full failure: nothing happens
                }

                // Gathering takes fatigue
                if let Some(mut needs) = world.get_mut::<Needs>(*entity) {
                    needs.fatigue = (needs.fatigue + 3.0).min(100.0);
                }
            }

            Command::Craft { entity, recipe } | Command::Cook { entity, recipe } => {
                if world.get::<Dead>(*entity).is_some() {
                    continue;
                }
                let recipe_data = match recipes::get_recipe(*recipe) {
                    Some(r) => r.clone(),
                    None => continue,
                };

                // Check inputs
                let inv = match world.get::<Inventory>(*entity) {
                    Some(i) => i,
                    None => continue,
                };

                let has_inputs = recipe_data
                    .inputs
                    .iter()
                    .all(|(item_id, qty)| inv.count(*item_id) >= *qty);

                if !has_inputs {
                    continue;
                }

                // Remove inputs
                if let Some(mut inv) = world.get_mut::<Inventory>(*entity) {
                    for (item_id, qty) in recipe_data.inputs {
                        inv.remove(*item_id, *qty);
                    }
                }

                // Skill check
                let skills = match world.get_mut::<Skills>(*entity) {
                    Some(s) => s,
                    None => continue,
                };
                let mut skills_val = skills.clone();
                let result = perform_skill_check(
                    &mut skills_val,
                    recipe_data.required_skill,
                    recipe_data.difficulty,
                    &mut rng,
                );
                if let Some(mut skills) = world.get_mut::<Skills>(*entity) {
                    *skills = skills_val;
                }

                match result {
                    SkillCheckResult::Success => {
                        let (output_id, output_qty) = recipe_data.output;
                        if output_qty > 0 {
                            if let Some(mut inv) = world.get_mut::<Inventory>(*entity) {
                                inv.add(output_id, output_qty);
                            }
                        }
                    }
                    SkillCheckResult::PartialFailure => {
                        // Produce half output
                        let (output_id, output_qty) = recipe_data.output;
                        let partial = (output_qty / 2).max(1);
                        if partial > 0 {
                            if let Some(mut inv) = world.get_mut::<Inventory>(*entity) {
                                inv.add(output_id, partial);
                            }
                        }
                    }
                    _ => {
                        // Materials lost on failure
                    }
                }

                if let Some(mut needs) = world.get_mut::<Needs>(*entity) {
                    needs.fatigue = (needs.fatigue + 5.0).min(100.0);
                }
            }

            Command::Eat { entity, item } => {
                eat_or_drink(world, *entity, *item, true);
            }

            Command::Drink { entity, item } => {
                eat_or_drink(world, *entity, *item, false);
            }

            Command::Rest { entity } => {
                if world.get::<Dead>(*entity).is_some() {
                    continue;
                }
                if let Some(mut needs) = world.get_mut::<Needs>(*entity) {
                    needs.fatigue = (needs.fatigue - 5.0).max(0.0);
                }
            }

            Command::PickUp { entity, target } => {
                if world.get::<Dead>(*entity).is_some() {
                    continue;
                }
                // Simplified: picking up ground items not fully implemented
                let _ = (entity, target);
            }

            Command::DropItem { entity, item, pos } => {
                if world.get::<Dead>(*entity).is_some() {
                    continue;
                }
                if let Some(mut inv) = world.get_mut::<Inventory>(*entity) {
                    inv.remove(*item, 1);
                }
                let _ = pos;
            }

            Command::DrinkFromSource { entity, target } => {
                if world.get::<Dead>(*entity).is_some() {
                    continue;
                }
                let pos = match world.get::<Position>(*entity) {
                    Some(p) => p.0,
                    None => continue,
                };
                if pos.manhattan_distance(target) > 1 {
                    continue;
                }
                // Check there's actually a water source at target
                let world_map = world.resource::<WorldMap>();
                let is_water = world_map.chunks.get_tile(target).map_or(false, |t| {
                    matches!(t.object, Some(TileObject::WaterSource))
                        || matches!(t.terrain, shared::tiles::TerrainType::Water)
                });
                if is_water {
                    if let Some(mut needs) = world.get_mut::<Needs>(*entity) {
                        needs.thirst = (needs.thirst - 30.0).max(0.0);
                    }
                }
            }

            Command::Attack { entity, target } => {
                // Stubbed for phase 1
                let _ = (entity, target);
            }
        }
    }
}

fn eat_or_drink(world: &mut World, entity: Entity, item: ItemId, is_eating: bool) {
    if world.get::<Dead>(entity).is_some() {
        return;
    }

    let item_data = match items::get_item(item) {
        Some(i) => i,
        None => return,
    };

    let has_item = world
        .get::<Inventory>(entity)
        .map_or(false, |inv| inv.count(item) > 0);
    if !has_item {
        return;
    }

    if let Some(mut inv) = world.get_mut::<Inventory>(entity) {
        inv.remove(item, 1);
    }

    if let Some(mut needs) = world.get_mut::<Needs>(entity) {
        if is_eating {
            needs.hunger = (needs.hunger - item_data.nutrition).max(0.0);
        }
        needs.thirst = (needs.thirst - item_data.hydration).max(0.0);
    }
}
