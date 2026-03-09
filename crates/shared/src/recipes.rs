use crate::items::ItemId;
use crate::skills::SkillType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecipeId(pub u16);

#[derive(Debug, Clone)]
pub struct Recipe {
    pub id: RecipeId,
    pub name: &'static str,
    pub inputs: &'static [(ItemId, u16)],
    pub output: (ItemId, u16),
    pub required_skill: SkillType,
    pub difficulty: u16,
    pub crafting_ticks: u16,
}

pub mod ids {
    use super::RecipeId;

    pub const WOODEN_AXE: RecipeId = RecipeId(1);
    pub const WOODEN_PICKAXE: RecipeId = RecipeId(2);
    pub const COOKED_MEAT: RecipeId = RecipeId(3);
    pub const BERRY_JAM: RecipeId = RecipeId(4);
    pub const CAMPFIRE: RecipeId = RecipeId(5);
    pub const STICK_BUNDLE: RecipeId = RecipeId(6);
}

pub fn get_recipe(id: RecipeId) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.id == id)
}

pub fn all_recipes() -> &'static [Recipe] {
    RECIPES
}

use crate::items::ids as item;

static RECIPES: &[Recipe] = &[
    Recipe {
        id: ids::WOODEN_AXE,
        name: "Wooden Axe",
        inputs: &[(item::WOOD, 3), (item::STICK, 2)],
        output: (item::WOODEN_AXE, 1),
        required_skill: SkillType::Carpentry,
        difficulty: 2,
        crafting_ticks: 20,
    },
    Recipe {
        id: ids::WOODEN_PICKAXE,
        name: "Wooden Pickaxe",
        inputs: &[(item::WOOD, 3), (item::STICK, 2)],
        output: (item::WOODEN_PICKAXE, 1),
        required_skill: SkillType::Carpentry,
        difficulty: 2,
        crafting_ticks: 20,
    },
    Recipe {
        id: ids::COOKED_MEAT,
        name: "Cooked Meat",
        inputs: &[(item::RAW_MEAT, 1)],
        output: (item::COOKED_MEAT, 1),
        required_skill: SkillType::Cooking,
        difficulty: 1,
        crafting_ticks: 15,
    },
    Recipe {
        id: ids::BERRY_JAM,
        name: "Berry Jam",
        inputs: &[(item::BERRIES, 5)],
        output: (item::BERRY_JAM, 2),
        required_skill: SkillType::Cooking,
        difficulty: 3,
        crafting_ticks: 25,
    },
    Recipe {
        id: ids::CAMPFIRE,
        name: "Campfire",
        inputs: &[(item::WOOD, 5), (item::STICK, 3)],
        output: (item::WOOD, 0), // Campfire is placed, not inventory item
        required_skill: SkillType::Carpentry,
        difficulty: 1,
        crafting_ticks: 10,
    },
    Recipe {
        id: ids::STICK_BUNDLE,
        name: "Sticks from Wood",
        inputs: &[(item::WOOD, 1)],
        output: (item::STICK, 4),
        required_skill: SkillType::Carpentry,
        difficulty: 0,
        crafting_ticks: 5,
    },
];
