use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SkillType {
    // Gathering
    Farming,
    Foraging,
    Mining,
    Woodcutting,
    Hunting,
    Fishing,
    // Crafting
    Cooking,
    Brewing,
    Smithing,
    Carpentry,
    Masonry,
    Tailoring,
    Leatherworking,
    // Combat
    Swordplay,
    Archery,
    ShieldUse,
    Unarmed,
    // Knowledge
    Medicine,
    Herbalism,
    AnimalHusbandry,
    // Social
    Persuasion,
    Intimidation,
    Bartering,
    // Leadership
    Leadership,
    Stewardship,
}

impl SkillType {
    pub fn all() -> &'static [SkillType] {
        &[
            SkillType::Farming,
            SkillType::Foraging,
            SkillType::Mining,
            SkillType::Woodcutting,
            SkillType::Hunting,
            SkillType::Fishing,
            SkillType::Cooking,
            SkillType::Brewing,
            SkillType::Smithing,
            SkillType::Carpentry,
            SkillType::Masonry,
            SkillType::Tailoring,
            SkillType::Leatherworking,
            SkillType::Swordplay,
            SkillType::Archery,
            SkillType::ShieldUse,
            SkillType::Unarmed,
            SkillType::Medicine,
            SkillType::Herbalism,
            SkillType::AnimalHusbandry,
            SkillType::Persuasion,
            SkillType::Intimidation,
            SkillType::Bartering,
            SkillType::Leadership,
            SkillType::Stewardship,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillLevel {
    pub level: u16,
    pub xp: f32,
}

impl Default for SkillLevel {
    fn default() -> Self {
        Self { level: 1, xp: 0.0 }
    }
}

impl SkillLevel {
    pub fn xp_for_next_level(&self) -> f32 {
        100.0 * (1.5_f32).powi(self.level as i32)
    }

    pub fn add_xp(&mut self, amount: f32) {
        self.xp += amount;
        while self.xp >= self.xp_for_next_level() {
            self.xp -= self.xp_for_next_level();
            self.level += 1;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillCheckResult {
    Success,
    PartialFailure,
    FullFailure,
    CatastrophicFailure,
}

const BASE_CHANCE: f32 = 30.0;
const SCALING_FACTOR: f32 = 5.0;

pub fn skill_check(skill_level: u16, difficulty: u16, rng: &mut impl Rng) -> SkillCheckResult {
    let chance = BASE_CHANCE + (skill_level as f32 * SCALING_FACTOR) - (difficulty as f32 * 3.0);
    let chance = chance.clamp(5.0, 95.0);
    let roll: f32 = rng.gen_range(0.0..100.0);

    if roll < chance {
        SkillCheckResult::Success
    } else if roll < chance + 30.0 {
        SkillCheckResult::PartialFailure
    } else if roll < chance + 55.0 {
        SkillCheckResult::FullFailure
    } else {
        SkillCheckResult::CatastrophicFailure
    }
}

pub fn xp_for_attempt(success: bool, difficulty: u16) -> f32 {
    let base = 10.0 + difficulty as f32 * 2.0;
    if success { base } else { base * 0.5 }
}
