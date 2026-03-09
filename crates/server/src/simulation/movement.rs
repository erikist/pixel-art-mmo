use bevy_ecs::prelude::*;
use shared::components::{Dead, Position};
use shared::tiles::TilePos;
use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;

use crate::world::WorldMap;

#[derive(Component, Debug)]
pub struct PathState {
    pub path: Vec<TilePos>,
    pub current_index: usize,
}

impl PathState {
    pub fn new(path: Vec<TilePos>) -> Self {
        Self {
            path,
            current_index: 0,
        }
    }

    pub fn next_step(&self) -> Option<&TilePos> {
        self.path.get(self.current_index)
    }

    pub fn advance(&mut self) {
        self.current_index += 1;
    }

    pub fn is_complete(&self) -> bool {
        self.current_index >= self.path.len()
    }
}

pub fn movement_system(
    mut query: Query<(Entity, &mut Position, &mut PathState), Without<Dead>>,
    world_map: Res<WorldMap>,
    mut commands: Commands,
) {
    for (entity, mut position, mut path_state) in &mut query {
        if let Some(&next_pos) = path_state.next_step() {
            if let Some(tile) = world_map.chunks.get_tile(&next_pos) {
                if tile.is_walkable() && world_map.in_bounds(next_pos.x, next_pos.y) {
                    position.0 = next_pos;
                    path_state.advance();
                } else {
                    // Path blocked, cancel movement
                    commands.entity(entity).remove::<PathState>();
                }
            } else {
                commands.entity(entity).remove::<PathState>();
            }
        }
        if path_state.is_complete() {
            commands.entity(entity).remove::<PathState>();
        }
    }
}

// A* pathfinding
#[derive(Debug, Clone, Eq, PartialEq)]
struct AStarNode {
    pos: TilePos,
    g_cost: i32,
    f_cost: i32,
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f_cost.cmp(&self.f_cost)
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn find_path(start: &TilePos, goal: &TilePos, world_map: &WorldMap, max_steps: usize) -> Option<Vec<TilePos>> {
    if start == goal {
        return Some(vec![]);
    }

    let mut open = BinaryHeap::new();
    let mut came_from: HashMap<(i32, i32), TilePos> = HashMap::new();
    let mut g_score: HashMap<(i32, i32), i32> = HashMap::new();

    g_score.insert((start.x, start.y), 0);
    open.push(AStarNode {
        pos: *start,
        g_cost: 0,
        f_cost: start.manhattan_distance(goal),
    });

    let mut iterations = 0;

    while let Some(current) = open.pop() {
        iterations += 1;
        if iterations > max_steps {
            return None;
        }

        if current.pos == *goal {
            // Reconstruct path
            let mut path = vec![*goal];
            let mut pos = *goal;
            while pos != *start {
                if let Some(&prev) = came_from.get(&(pos.x, pos.y)) {
                    path.push(prev);
                    pos = prev;
                } else {
                    break;
                }
            }
            path.reverse();
            // Remove start position from path
            if !path.is_empty() && path[0] == *start {
                path.remove(0);
            }
            return Some(path);
        }

        let current_g = g_score[&(current.pos.x, current.pos.y)];

        for neighbor in current.pos.neighbors() {
            if !world_map.in_bounds(neighbor.x, neighbor.y) {
                continue;
            }

            // Goal tile doesn't need to be walkable (we want to reach adjacent)
            if neighbor != *goal {
                if let Some(tile) = world_map.chunks.get_tile(&neighbor) {
                    if !tile.is_walkable() {
                        continue;
                    }
                } else {
                    continue;
                }
            }

            let tentative_g = current_g + 1;
            let key = (neighbor.x, neighbor.y);

            if tentative_g < *g_score.get(&key).unwrap_or(&i32::MAX) {
                came_from.insert(key, current.pos);
                g_score.insert(key, tentative_g);
                open.push(AStarNode {
                    pos: neighbor,
                    g_cost: tentative_g,
                    f_cost: tentative_g + neighbor.manhattan_distance(goal),
                });
            }
        }
    }

    None
}
