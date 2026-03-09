use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

pub const TICKS_PER_SECOND: u64 = 10;
pub const TICKS_PER_MINUTE: u64 = TICKS_PER_SECOND * 60;
pub const TICKS_PER_HOUR: u64 = TICKS_PER_MINUTE * 60;
pub const TICKS_PER_DAY: u64 = TICKS_PER_HOUR * 24;
pub const TICKS_PER_SEASON: u64 = TICKS_PER_DAY * 30;
pub const TICKS_PER_YEAR: u64 = TICKS_PER_SEASON * 4;

/// In-game time scales: 1 real second = 1 game minute (10 ticks = 1 game minute)
pub const GAME_MINUTES_PER_TICK: f32 = 1.0 / TICKS_PER_SECOND as f32 * 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DayPhase {
    Dawn,
    Day,
    Dusk,
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct GameTime {
    pub tick: u64,
}

impl Default for GameTime {
    fn default() -> Self {
        Self { tick: 0 }
    }
}

impl GameTime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn advance(&mut self) {
        self.tick += 1;
    }

    pub fn day(&self) -> u64 {
        self.tick / TICKS_PER_DAY
    }

    pub fn hour(&self) -> u64 {
        (self.tick % TICKS_PER_DAY) / TICKS_PER_HOUR
    }

    pub fn day_phase(&self) -> DayPhase {
        match self.hour() {
            5..=7 => DayPhase::Dawn,
            8..=17 => DayPhase::Day,
            18..=20 => DayPhase::Dusk,
            _ => DayPhase::Night,
        }
    }

    pub fn season(&self) -> Season {
        let season_index = (self.tick / TICKS_PER_SEASON) % 4;
        match season_index {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            _ => Season::Winter,
        }
    }
}
