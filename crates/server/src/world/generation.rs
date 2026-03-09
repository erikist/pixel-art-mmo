use rand::Rng;
use shared::tiles::{ChunkPos, TerrainType, TileObject, TilePos, CHUNK_SIZE};

use super::WorldMap;
use super::chunk::Chunk;

pub fn generate_world(width: i32, height: i32, seed: u64) -> WorldMap {
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let mut world = WorldMap::new(width, height);

    let chunks_x = (width as usize + CHUNK_SIZE - 1) / CHUNK_SIZE;
    let chunks_y = (height as usize + CHUNK_SIZE - 1) / CHUNK_SIZE;

    // Create all chunks filled with grass
    for cy in 0..chunks_y as i32 {
        for cx in 0..chunks_x as i32 {
            let chunk = Chunk::new_filled(TerrainType::Grass);
            world.chunks.insert_chunk(ChunkPos { x: cx, y: cy }, chunk);
        }
    }

    // Scatter trees in forest clusters
    let num_forests = (width * height) as usize / 200;
    for _ in 0..num_forests {
        let cx = rng.gen_range(2..width - 2);
        let cy = rng.gen_range(2..height - 2);
        let cluster_size = rng.gen_range(3..8);

        for _ in 0..cluster_size {
            let tx = cx + rng.gen_range(-2..=2);
            let ty = cy + rng.gen_range(-2..=2);
            let pos = TilePos::new(tx, ty);
            if world.in_bounds(tx, ty) {
                if let Some(tile) = world.chunks.get_tile_mut(&pos) {
                    if tile.object.is_none() {
                        tile.terrain = TerrainType::ForestFloor;
                        tile.object = Some(TileObject::Tree);
                    }
                }
            }
        }
    }

    // Place rock formations
    let num_rocks = (width * height) as usize / 400;
    for _ in 0..num_rocks {
        let cx = rng.gen_range(0..width);
        let cy = rng.gen_range(0..height);
        let cluster_size = rng.gen_range(1..4);

        for _ in 0..cluster_size {
            let tx = cx + rng.gen_range(-1..=1);
            let ty = cy + rng.gen_range(-1..=1);
            let pos = TilePos::new(tx, ty);
            if world.in_bounds(tx, ty) {
                if let Some(tile) = world.chunks.get_tile_mut(&pos) {
                    if tile.object.is_none() {
                        tile.terrain = TerrainType::Dirt;
                        tile.object = Some(TileObject::Rock);
                    }
                }
            }
        }
    }

    // Add water sources (small ponds)
    let num_ponds = (width * height) as usize / 600;
    for _ in 0..num_ponds {
        let cx = rng.gen_range(2..width - 2);
        let cy = rng.gen_range(2..height - 2);
        let pond_size = rng.gen_range(2..5);

        for dy in -pond_size..=pond_size {
            for dx in -pond_size..=pond_size {
                if dx * dx + dy * dy <= pond_size * pond_size {
                    let tx = cx + dx;
                    let ty = cy + dy;
                    let pos = TilePos::new(tx, ty);
                    if world.in_bounds(tx, ty) {
                        if let Some(tile) = world.chunks.get_tile_mut(&pos) {
                            tile.terrain = TerrainType::Water;
                            tile.object = None;
                        }
                    }
                }
            }
        }

        // Place water source objects on the edges
        for d in &[(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let tx = cx + d.0 * pond_size;
            let ty = cy + d.1 * pond_size;
            let pos = TilePos::new(tx, ty);
            if world.in_bounds(tx, ty) {
                if let Some(tile) = world.chunks.get_tile_mut(&pos) {
                    if tile.terrain != TerrainType::Water && tile.object.is_none() {
                        tile.object = Some(TileObject::WaterSource);
                    }
                }
            }
        }
    }

    // Scatter berry bushes
    let num_bushes = (width * height) as usize / 100;
    for _ in 0..num_bushes {
        let tx = rng.gen_range(0..width);
        let ty = rng.gen_range(0..height);
        let pos = TilePos::new(tx, ty);
        if let Some(tile) = world.chunks.get_tile_mut(&pos) {
            if tile.object.is_none() && tile.terrain.is_walkable() {
                tile.object = Some(TileObject::BerryBush { has_berries: true });
            }
        }
    }

    // Create some dirt paths
    let num_paths = (width + height) as usize / 32;
    for _ in 0..num_paths {
        let mut px = rng.gen_range(0..width);
        let mut py = rng.gen_range(0..height);
        let horizontal = rng.gen_bool(0.5);
        let length = rng.gen_range(8..20);

        for _ in 0..length {
            let pos = TilePos::new(px, py);
            if world.in_bounds(px, py) {
                if let Some(tile) = world.chunks.get_tile_mut(&pos) {
                    if tile.object.is_none() && tile.terrain != TerrainType::Water {
                        tile.terrain = TerrainType::Road;
                    }
                }
            }
            if horizontal {
                px += 1;
            } else {
                py += 1;
            }
        }
    }

    world
}

use rand::SeedableRng;
