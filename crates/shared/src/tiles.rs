use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn chunk_pos(&self) -> ChunkPos {
        ChunkPos {
            x: self.x.div_euclid(CHUNK_SIZE as i32),
            y: self.y.div_euclid(CHUNK_SIZE as i32),
        }
    }

    pub fn local_pos(&self) -> (usize, usize) {
        (
            self.x.rem_euclid(CHUNK_SIZE as i32) as usize,
            self.y.rem_euclid(CHUNK_SIZE as i32) as usize,
        )
    }

    pub fn distance_squared(&self, other: &TilePos) -> i32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    pub fn manhattan_distance(&self, other: &TilePos) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn neighbors(&self) -> [TilePos; 4] {
        [
            TilePos::new(self.x, self.y - 1),
            TilePos::new(self.x + 1, self.y),
            TilePos::new(self.x, self.y + 1),
            TilePos::new(self.x - 1, self.y),
        ]
    }
}

pub const CHUNK_SIZE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkPos {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TerrainType {
    Grass,
    Dirt,
    Stone,
    Water,
    Sand,
    ForestFloor,
    Farmland,
    Road,
}

impl TerrainType {
    pub fn is_walkable(&self) -> bool {
        !matches!(self, TerrainType::Water | TerrainType::Stone)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TileObject {
    Tree,
    Rock,
    BerryBush { has_berries: bool },
    WaterSource,
    Campfire,
    StoneWall,
}

impl TileObject {
    pub fn is_walkable(&self) -> bool {
        match self {
            TileObject::Tree | TileObject::Rock | TileObject::StoneWall => false,
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileData {
    pub terrain: TerrainType,
    pub object: Option<TileObject>,
}

impl TileData {
    pub fn new(terrain: TerrainType) -> Self {
        Self {
            terrain,
            object: None,
        }
    }

    pub fn with_object(terrain: TerrainType, object: TileObject) -> Self {
        Self {
            terrain,
            object: Some(object),
        }
    }

    pub fn is_walkable(&self) -> bool {
        self.terrain.is_walkable() && self.object.as_ref().map_or(true, |o| o.is_walkable())
    }
}
