pub mod chunk;
pub mod generation;
pub mod spatial;

use bevy_ecs::prelude::*;

use self::chunk::ChunkManager;
use self::spatial::SpatialGrid;

#[derive(Resource)]
pub struct WorldMap {
    pub chunks: ChunkManager,
    pub spatial: SpatialGrid,
    pub width: i32,
    pub height: i32,
}

impl WorldMap {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            chunks: ChunkManager::new(),
            spatial: SpatialGrid::new(),
            width,
            height,
        }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width && y >= 0 && y < self.height
    }
}
