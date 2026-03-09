use bevy_ecs::prelude::Entity;
use rand::Rng;
use shared::commands::Command;
use shared::components::*;
use shared::items;
use shared::recipes;
use shared::tiles::{TileObject, TilePos};

use crate::world::WorldMap;
use super::utility::Goal;

pub fn execute_goal(
    entity: Entity,
    goal: Goal,
    position: &Position,
    _needs: &Needs,
    inventory: &Inventory,
    mind: &NpcMind,
    world_map: &WorldMap,
    rng: &mut impl Rng,
) -> Option<Command> {
    match goal {
        Goal::EatFood => execute_eat(entity, inventory),
        Goal::DrinkWater => execute_drink(entity, position, inventory, world_map, rng),
        Goal::Rest => Some(Command::Rest { entity }),
        Goal::Work => execute_work(entity, position, mind, inventory, world_map, rng),
        Goal::Explore => execute_explore(entity, position, world_map, rng),
    }
}

fn execute_eat(entity: Entity, inventory: &Inventory) -> Option<Command> {
    // Try to eat food from inventory
    if let Some(food_id) = inventory.has_food() {
        return Some(Command::Eat {
            entity,
            item: food_id,
        });
    }

    // No food — we'll return None and the AI will re-evaluate
    // (utility scores will keep hunger high, triggering Work→Forage)
    None
}

fn execute_drink(
    entity: Entity,
    position: &Position,
    _inventory: &Inventory,
    world_map: &WorldMap,
    rng: &mut impl Rng,
) -> Option<Command> {
    // Find nearest water source or water tile to drink from
    if let Some(water_pos) = find_nearest_water(position.0, world_map, 16) {
        if position.0.manhattan_distance(&water_pos) <= 1 {
            return Some(Command::DrinkFromSource {
                entity,
                target: water_pos,
            });
        }
        // Move toward water
        return Some(Command::MoveTo {
            entity,
            target: water_pos,
        });
    }

    // No water nearby — explore to find some
    execute_explore(entity, position, world_map, rng)
}

fn execute_work(
    entity: Entity,
    position: &Position,
    mind: &NpcMind,
    inventory: &Inventory,
    world_map: &WorldMap,
    rng: &mut impl Rng,
) -> Option<Command> {
    match mind.profession {
        Profession::Forager | Profession::Cook => {
            // Look for berry bushes
            if let Some(bush_pos) = find_nearest_object(position.0, world_map, |obj| {
                matches!(obj, TileObject::BerryBush { has_berries: true })
            }, 16) {
                if position.0.manhattan_distance(&bush_pos) <= 1 {
                    return Some(Command::Gather {
                        entity,
                        target: bush_pos,
                    });
                }
                return Some(Command::MoveTo {
                    entity,
                    target: bush_pos,
                });
            }
        }
        Profession::Woodcutter | Profession::Builder => {
            if let Some(tree_pos) = find_nearest_object(position.0, world_map, |obj| {
                matches!(obj, TileObject::Tree)
            }, 16) {
                if position.0.manhattan_distance(&tree_pos) <= 1 {
                    return Some(Command::Gather {
                        entity,
                        target: tree_pos,
                    });
                }
                return Some(Command::MoveTo {
                    entity,
                    target: tree_pos,
                });
            }
        }
        Profession::Miner => {
            if let Some(rock_pos) = find_nearest_object(position.0, world_map, |obj| {
                matches!(obj, TileObject::Rock)
            }, 16) {
                if position.0.manhattan_distance(&rock_pos) <= 1 {
                    return Some(Command::Gather {
                        entity,
                        target: rock_pos,
                    });
                }
                return Some(Command::MoveTo {
                    entity,
                    target: rock_pos,
                });
            }
        }
        Profession::Blacksmith => {
            // Try to craft if we have materials
            if inventory.count(items::ids::WOOD) >= 3 && inventory.count(items::ids::STICK) >= 2 {
                return Some(Command::Craft {
                    entity,
                    recipe: recipes::ids::WOODEN_AXE,
                });
            }
            // Otherwise gather wood
            if let Some(tree_pos) = find_nearest_object(position.0, world_map, |obj| {
                matches!(obj, TileObject::Tree)
            }, 16) {
                if position.0.manhattan_distance(&tree_pos) <= 1 {
                    return Some(Command::Gather {
                        entity,
                        target: tree_pos,
                    });
                }
                return Some(Command::MoveTo {
                    entity,
                    target: tree_pos,
                });
            }
        }
        _ => {
            // Default: forage for food
            if let Some(bush_pos) = find_nearest_object(position.0, world_map, |obj| {
                matches!(obj, TileObject::BerryBush { has_berries: true })
            }, 16) {
                if position.0.manhattan_distance(&bush_pos) <= 1 {
                    return Some(Command::Gather {
                        entity,
                        target: bush_pos,
                    });
                }
                return Some(Command::MoveTo {
                    entity,
                    target: bush_pos,
                });
            }
            // Try trees if no bushes
            if let Some(tree_pos) = find_nearest_object(position.0, world_map, |obj| {
                matches!(obj, TileObject::Tree)
            }, 16) {
                if position.0.manhattan_distance(&tree_pos) <= 1 {
                    return Some(Command::Gather {
                        entity,
                        target: tree_pos,
                    });
                }
                return Some(Command::MoveTo {
                    entity,
                    target: tree_pos,
                });
            }
        }
    }

    // Can't find work, explore
    execute_explore(entity, position, world_map, rng)
}

fn execute_explore(
    entity: Entity,
    position: &Position,
    world_map: &WorldMap,
    rng: &mut impl Rng,
) -> Option<Command> {
    // Pick a random nearby walkable tile
    for _ in 0..10 {
        let dx = rng.gen_range(-8..=8);
        let dy = rng.gen_range(-8..=8);
        let target = TilePos::new(position.0.x + dx, position.0.y + dy);
        if world_map.in_bounds(target.x, target.y) {
            if let Some(tile) = world_map.chunks.get_tile(&target) {
                if tile.is_walkable() {
                    return Some(Command::MoveTo {
                        entity,
                        target,
                    });
                }
            }
        }
    }
    Some(Command::Rest { entity })
}

fn find_nearest_object(
    center: TilePos,
    world_map: &WorldMap,
    predicate: impl Fn(&TileObject) -> bool,
    search_radius: i32,
) -> Option<TilePos> {
    let mut best: Option<(TilePos, i32)> = None;

    for dy in -search_radius..=search_radius {
        for dx in -search_radius..=search_radius {
            let pos = TilePos::new(center.x + dx, center.y + dy);
            if !world_map.in_bounds(pos.x, pos.y) {
                continue;
            }
            if let Some(tile) = world_map.chunks.get_tile(&pos) {
                if let Some(obj) = &tile.object {
                    if predicate(obj) {
                        let dist = center.distance_squared(&pos);
                        if best.is_none() || dist < best.unwrap().1 {
                            best = Some((pos, dist));
                        }
                    }
                }
            }
        }
    }

    best.map(|(pos, _)| pos)
}

fn find_nearest_water(
    center: TilePos,
    world_map: &WorldMap,
    search_radius: i32,
) -> Option<TilePos> {
    let mut best: Option<(TilePos, i32)> = None;

    for dy in -search_radius..=search_radius {
        for dx in -search_radius..=search_radius {
            let pos = TilePos::new(center.x + dx, center.y + dy);
            if !world_map.in_bounds(pos.x, pos.y) {
                continue;
            }
            if let Some(tile) = world_map.chunks.get_tile(&pos) {
                let is_water = matches!(tile.object, Some(TileObject::WaterSource))
                    || matches!(tile.terrain, shared::tiles::TerrainType::Water);
                if is_water {
                    let dist = center.distance_squared(&pos);
                    if best.is_none() || dist < best.unwrap().1 {
                        best = Some((pos, dist));
                    }
                }
            }
        }
    }

    best.map(|(pos, _)| pos)
}
