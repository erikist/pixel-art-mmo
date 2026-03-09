use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LodTier {
    Active,
    Warm,
    Cold,
}

impl LodTier {
    pub fn should_run(&self, tick: u64) -> bool {
        match self {
            LodTier::Active => true,
            LodTier::Warm => tick % 5 == 0,
            LodTier::Cold => tick % 30 == 0,
        }
    }
}
