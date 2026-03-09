use shared::tiles::{ChunkPos, TileData, TilePos, TerrainType, CHUNK_SIZE};
use std::collections::HashMap;

pub struct Chunk {
    pub tiles: Box<[[TileData; CHUNK_SIZE]; CHUNK_SIZE]>,
}

impl Chunk {
    pub fn new_filled(terrain: TerrainType) -> Self {
        let tile = TileData::new(terrain);
        Self {
            tiles: Box::new(std::array::from_fn(|_| std::array::from_fn(|_| tile.clone()))),
        }
    }

    pub fn get_tile(&self, lx: usize, ly: usize) -> &TileData {
        &self.tiles[ly][lx]
    }

    pub fn get_tile_mut(&mut self, lx: usize, ly: usize) -> &mut TileData {
        &mut self.tiles[ly][lx]
    }
}

pub struct ChunkManager {
    chunks: HashMap<ChunkPos, Chunk>,
}

impl ChunkManager {
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
        }
    }

    pub fn insert_chunk(&mut self, pos: ChunkPos, chunk: Chunk) {
        self.chunks.insert(pos, chunk);
    }

    pub fn get_chunk(&self, pos: &ChunkPos) -> Option<&Chunk> {
        self.chunks.get(pos)
    }

    pub fn get_chunk_mut(&mut self, pos: &ChunkPos) -> Option<&mut Chunk> {
        self.chunks.get_mut(pos)
    }

    pub fn get_tile(&self, pos: &TilePos) -> Option<&TileData> {
        let chunk_pos = pos.chunk_pos();
        let (lx, ly) = pos.local_pos();
        self.chunks.get(&chunk_pos).map(|c| c.get_tile(lx, ly))
    }

    pub fn get_tile_mut(&mut self, pos: &TilePos) -> Option<&mut TileData> {
        let chunk_pos = pos.chunk_pos();
        let (lx, ly) = pos.local_pos();
        self.chunks
            .get_mut(&chunk_pos)
            .map(|c| c.get_tile_mut(lx, ly))
    }

    pub fn chunk_positions(&self) -> impl Iterator<Item = &ChunkPos> {
        self.chunks.keys()
    }
}
