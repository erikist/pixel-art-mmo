use shared::skills::{SkillCheckResult, SkillType, skill_check, xp_for_attempt};
use shared::components::Skills;

pub fn perform_skill_check(
    skills: &mut Skills,
    skill_type: SkillType,
    difficulty: u16,
    rng: &mut impl rand::Rng,
) -> SkillCheckResult {
    let level = skills.get_level(skill_type);
    let result = skill_check(level, difficulty, rng);

    let success = result == SkillCheckResult::Success;
    let xp = xp_for_attempt(success, difficulty);
    skills.add_xp(skill_type, xp);

    result
}
