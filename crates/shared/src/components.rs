use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::items::{ItemId, ItemStack};
use crate::skills::{SkillLevel, SkillType};
use crate::tiles::TilePos;

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CharacterName(pub String);

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Appearance {
    pub sprite_id: u16,
    pub color: [u8; 3],
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Position(pub TilePos);

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Health {
    pub current: i32,
    pub max: i32,
}

impl Health {
    pub fn new(max: i32) -> Self {
        Self { current: max, max }
    }

    pub fn take_damage(&mut self, amount: i32) {
        self.current = (self.current - amount).max(0);
    }

    pub fn heal(&mut self, amount: i32) {
        self.current = (self.current + amount).min(self.max);
    }

    pub fn is_dead(&self) -> bool {
        self.current <= 0
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Needs {
    pub hunger: f32,
    pub thirst: f32,
    pub fatigue: f32,
    pub social: f32,
}

impl Default for Needs {
    fn default() -> Self {
        Self {
            hunger: 0.0,
            thirst: 0.0,
            fatigue: 0.0,
            social: 0.0,
        }
    }
}

impl Needs {
    pub fn most_urgent(&self) -> (&str, f32) {
        let mut worst = ("hunger", self.hunger);
        if self.thirst > worst.1 {
            worst = ("thirst", self.thirst);
        }
        if self.fatigue > worst.1 {
            worst = ("fatigue", self.fatigue);
        }
        worst
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Skills(pub HashMap<SkillType, SkillLevel>);

impl Default for Skills {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl Skills {
    pub fn get_level(&self, skill: SkillType) -> u16 {
        self.0.get(&skill).map_or(1, |s| s.level)
    }

    pub fn add_xp(&mut self, skill: SkillType, amount: f32) {
        self.0.entry(skill).or_default().add_xp(amount);
    }
}

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub items: Vec<ItemStack>,
    pub capacity: u16,
}

impl Inventory {
    pub fn new(capacity: u16) -> Self {
        Self {
            items: Vec::new(),
            capacity,
        }
    }

    pub fn count(&self, item_id: ItemId) -> u16 {
        self.items
            .iter()
            .filter(|s| s.item_id == item_id)
            .map(|s| s.quantity)
            .sum()
    }

    pub fn add(&mut self, item_id: ItemId, quantity: u16) -> bool {
        if let Some(stack) = self.items.iter_mut().find(|s| s.item_id == item_id) {
            stack.quantity += quantity;
            true
        } else if self.items.len() < self.capacity as usize {
            self.items.push(ItemStack { item_id, quantity });
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, item_id: ItemId, quantity: u16) -> bool {
        if self.count(item_id) < quantity {
            return false;
        }
        let mut remaining = quantity;
        self.items.retain_mut(|stack| {
            if stack.item_id == item_id && remaining > 0 {
                if stack.quantity <= remaining {
                    remaining -= stack.quantity;
                    return false;
                } else {
                    stack.quantity -= remaining;
                    remaining = 0;
                }
            }
            true
        });
        true
    }

    pub fn has_food(&self) -> Option<ItemId> {
        use crate::items::get_item;
        use crate::items::ItemType;
        self.items.iter().find_map(|stack| {
            get_item(stack.item_id).and_then(|item| {
                if item.item_type == ItemType::Food && item.nutrition > 0.0 {
                    Some(stack.item_id)
                } else {
                    None
                }
            })
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub u64);

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub enum Controller {
    Npc(NpcMind),
    Player(PlayerId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Profession {
    Farmer,
    Forager,
    Miner,
    Woodcutter,
    Blacksmith,
    Hunter,
    Cook,
    Builder,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LifeGoal {
    Survive,
    BuildHome,
    MasterCraft,
    Explore,
    Protect,
    Lead,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personality {
    pub industriousness: f32,
    pub curiosity: f32,
    pub extroversion: f32,
    pub courage: f32,
    pub gluttony: f32,
    pub patience: f32,
    pub aggression: f32,
}

impl Personality {
    pub fn random(rng: &mut impl rand::Rng) -> Self {
        Self {
            industriousness: rng.gen(),
            curiosity: rng.gen(),
            extroversion: rng.gen(),
            courage: rng.gen(),
            gluttony: rng.gen(),
            patience: rng.gen(),
            aggression: rng.gen(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpcMind {
    pub personality: Personality,
    pub long_term_goal: Option<LifeGoal>,
    pub home: Option<TilePos>,
    pub profession: Profession,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reputation {
    pub trust: f32,
    pub fear: f32,
}

#[derive(Component, Debug, Clone)]
pub struct Relationships(pub HashMap<Entity, Reputation>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FactionId(pub u32);

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct FactionMembership(pub Option<FactionId>);

/// Marker for dead entities pending cleanup
#[derive(Component, Debug)]
pub struct Dead;
