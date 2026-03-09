use bevy_ecs::prelude::*;
use shared::tiles::TilePos;
use std::collections::HashMap;

pub struct SpatialGrid {
    grid: HashMap<(i32, i32), Vec<Entity>>,
    entity_positions: HashMap<Entity, TilePos>,
}

impl SpatialGrid {
    pub fn new() -> Self {
        Self {
            grid: HashMap::new(),
            entity_positions: HashMap::new(),
        }
    }

    pub fn insert(&mut self, entity: Entity, pos: TilePos) {
        self.grid
            .entry((pos.x, pos.y))
            .or_default()
            .push(entity);
        self.entity_positions.insert(entity, pos);
    }

    pub fn remove(&mut self, entity: Entity) {
        if let Some(pos) = self.entity_positions.remove(&entity) {
            if let Some(entities) = self.grid.get_mut(&(pos.x, pos.y)) {
                entities.retain(|&e| e != entity);
                if entities.is_empty() {
                    self.grid.remove(&(pos.x, pos.y));
                }
            }
        }
    }

    pub fn update(&mut self, entity: Entity, new_pos: TilePos) {
        self.remove(entity);
        self.insert(entity, new_pos);
    }

    pub fn get_position(&self, entity: Entity) -> Option<&TilePos> {
        self.entity_positions.get(&entity)
    }

    pub fn get_entities_at(&self, pos: &TilePos) -> &[Entity] {
        self.grid
            .get(&(pos.x, pos.y))
            .map_or(&[], |v| v.as_slice())
    }

    pub fn query_radius(&self, center: &TilePos, radius: i32) -> Vec<Entity> {
        let r2 = radius * radius;
        let mut result = Vec::new();
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= r2 {
                    let key = (center.x + dx, center.y + dy);
                    if let Some(entities) = self.grid.get(&key) {
                        result.extend_from_slice(entities);
                    }
                }
            }
        }
        result
    }

    pub fn query_rect(&self, min: &TilePos, max: &TilePos) -> Vec<Entity> {
        let mut result = Vec::new();
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                if let Some(entities) = self.grid.get(&(x, y)) {
                    result.extend_from_slice(entities);
                }
            }
        }
        result
    }
}
