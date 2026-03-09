use shared::components::{Needs, NpcMind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    EatFood,
    DrinkWater,
    Rest,
    Work,
    Explore,
}

impl std::fmt::Display for Goal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Goal::EatFood => write!(f, "EAT"),
            Goal::DrinkWater => write!(f, "DRINK"),
            Goal::Rest => write!(f, "REST"),
            Goal::Work => write!(f, "WORK"),
            Goal::Explore => write!(f, "EXPLORE"),
        }
    }
}

pub fn score_goals(needs: &Needs, mind: &NpcMind) -> Goal {
    let p = &mind.personality;

    let eat_score = needs.hunger * 1.5 + p.gluttony * 20.0;
    let drink_score = needs.thirst * 2.0;
    let rest_score = needs.fatigue * 1.2 + (1.0 - p.industriousness) * 15.0;
    let work_score = (100.0 - needs.fatigue) * 0.8 + p.industriousness * 30.0;
    let explore_score = p.curiosity * 25.0 * ((100.0 - needs.fatigue) * 0.01);

    let goals = [
        (Goal::EatFood, eat_score),
        (Goal::DrinkWater, drink_score),
        (Goal::Rest, rest_score),
        (Goal::Work, work_score),
        (Goal::Explore, explore_score),
    ];

    goals
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(g, _)| *g)
        .unwrap_or(Goal::Rest)
}
