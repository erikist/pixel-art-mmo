// Re-export personality types from shared crate
pub use shared::components::{LifeGoal, Profession};

use rand::Rng;

static NPC_NAMES: &[&str] = &[
    "Aldric", "Brenna", "Cedric", "Dagny", "Elric", "Freya", "Gareth", "Hilda",
    "Ingvar", "Jorun", "Kael", "Lyra", "Magnus", "Nessa", "Orin", "Petra",
    "Quinn", "Rowan", "Sigrid", "Theron", "Ulf", "Vara", "Wren", "Xander",
    "Yara", "Zephyr", "Astrid", "Bjorn", "Calla", "Dorin", "Eira", "Fenris",
    "Greta", "Harald", "Isolde", "Jareth", "Kira", "Leif", "Mira", "Nils",
    "Olga", "Pyra", "Ragnar", "Sven", "Tova", "Ursa", "Vidar", "Wynne",
    "Tormund", "Elara",
];

pub fn random_name(rng: &mut impl Rng) -> String {
    let idx = rng.gen_range(0..NPC_NAMES.len());
    NPC_NAMES[idx].to_string()
}

pub fn random_profession(rng: &mut impl Rng) -> Profession {
    match rng.gen_range(0..8) {
        0 => Profession::Farmer,
        1 => Profession::Forager,
        2 => Profession::Miner,
        3 => Profession::Woodcutter,
        4 => Profession::Blacksmith,
        5 => Profession::Hunter,
        6 => Profession::Cook,
        7 => Profession::Builder,
        _ => Profession::None,
    }
}

pub fn random_life_goal(rng: &mut impl Rng) -> LifeGoal {
    match rng.gen_range(0..6) {
        0 => LifeGoal::Survive,
        1 => LifeGoal::BuildHome,
        2 => LifeGoal::MasterCraft,
        3 => LifeGoal::Explore,
        4 => LifeGoal::Protect,
        _ => LifeGoal::Lead,
    }
}
