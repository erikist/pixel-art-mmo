use shared::tiles::TileObject;
use shared::time::GameTime;

use crate::world::WorldMap;

const BERRY_REGROW_TICKS: u64 = 500;

pub fn world_simulation_system(world_map: &mut WorldMap, game_time: &GameTime) {
    if game_time.tick % BERRY_REGROW_TICKS != 0 {
        return;
    }

    // Regrow berries on bushes
    for cy in 0..(world_map.height / 32 + 1) {
        for cx in 0..(world_map.width / 32 + 1) {
            let chunk_pos = shared::tiles::ChunkPos { x: cx, y: cy };
            if let Some(chunk) = world_map.chunks.get_chunk_mut(&chunk_pos) {
                for row in chunk.tiles.iter_mut() {
                    for tile in row.iter_mut() {
                        if let Some(TileObject::BerryBush { has_berries }) = &mut tile.object {
                            if !*has_berries {
                                *has_berries = true;
                            }
                        }
                    }
                }
            }
        }
    }
}
