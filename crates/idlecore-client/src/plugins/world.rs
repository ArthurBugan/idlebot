use bevy::prelude::*;
use idlecore_core::world_gen::{ChunkManager, WorldGenConfig};

#[derive(Resource)]
pub struct StreamingWorldResource {
    pub config: WorldGenConfig,
    pub chunks: ChunkManager,
}

impl Default for StreamingWorldResource {
    fn default() -> Self {
        let config = WorldGenConfig;
        let chunks = ChunkManager::new(
            WorldGenConfig::CHUNK_SIZE,
            4,
            6,
        );
        Self {
            config,
            chunks,
        }
    }
}
