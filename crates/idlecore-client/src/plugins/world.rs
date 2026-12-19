use bevy::prelude::*;
use idlecore_core::world_gen::{ChunkManager, WorldGenConfig};

#[derive(Debug, Clone)]
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.add_systems(Startup, setup_world);
        app.add_systems(
            Update,
            (update_minimap, run_next_action).run_if(in_state(GameState::Playing)),
        );
        app.add_systems(OnEnter(GameState::Playing), start_playing);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, States)]
pub enum GameState {
    #[default]
    NotPlaying,
    Playing,
}

#[derive(Resource)]
pub struct StreamingWorldResource {
    pub config: WorldGenConfig,
    pub chunks: ChunkManager,
}

impl Default for StreamingWorldResource {
    fn default() -> Self {
        let config = WorldGenConfig {
            seed: 42,
            world_radius: 100,
            flat: true,
        };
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

fn setup_world(_streaming_world: ResMut<StreamingWorldResource>) {
}

fn start_playing(_resource: ResMut<StreamingWorldResource>) {
}

fn run_next_action(_resource: Res<StreamingWorldResource>) {
}

fn update_minimap(mut resource: ResMut<StreamingWorldResource>) {
    let player_q = 0i32;
    let player_r = 0i32;
    let config = resource.config;
    resource.chunks.stream_around(&config, player_q, player_r);
}
