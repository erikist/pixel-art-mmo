mod ai;
mod game_loop;
mod simulation;
mod world;

use bevy_ecs::prelude::*;
use rand::Rng;
use rand::SeedableRng;

use shared::components::*;
use shared::tiles::TilePos;
use shared::time::GameTime;

use ai::lod::LodTier;
use ai::personality::{random_life_goal, random_name, random_profession};
use game_loop::{CommandQueue, SimStats};
use world::generation::generate_world;

fn main() {
    let num_ticks: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1000);

    let seed: u64 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);

    println!("=== Pixel Art MMO Server - Phase 1 ===");
    println!("Running {} ticks with seed {}", num_ticks, seed);
    println!();

    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);

    // Generate world
    let world_width = 64;
    let world_height = 64;
    let world_map = generate_world(world_width, world_height, seed);

    println!(
        "Generated {}x{} world",
        world_width, world_height
    );

    // Create ECS world
    let mut ecs_world = World::new();
    ecs_world.insert_resource(world_map);
    ecs_world.insert_resource(CommandQueue::default());
    ecs_world.insert_resource(GameTime::new());
    ecs_world.insert_resource(SimStats::default());

    // Spawn NPCs
    let num_npcs = 50;
    let mut spawned_names = Vec::new();

    for i in 0..num_npcs {
        let name = format!("{}-{}", random_name(&mut rng), i);
        let personality = Personality::random(&mut rng);
        let profession = random_profession(&mut rng);
        let life_goal = random_life_goal(&mut rng);

        // Find a walkable spawn position
        let pos = loop {
            let x = rng.gen_range(2..world_width - 2);
            let y = rng.gen_range(2..world_height - 2);
            let p = TilePos::new(x, y);
            let wm = ecs_world.resource::<world::WorldMap>();
            if let Some(tile) = wm.chunks.get_tile(&p) {
                if tile.is_walkable() {
                    break p;
                }
            }
        };

        let mind = NpcMind {
            personality,
            long_term_goal: Some(life_goal),
            home: None,
            profession,
        };

        ecs_world.spawn((
            CharacterName(name.clone()),
            Position(pos),
            Health::new(100),
            Needs::default(),
            Skills::default(),
            Inventory::new(20),
            Controller::Npc(mind),
            LodTier::Active,
        ));

        spawned_names.push((name, profession, pos));
    }

    println!("Spawned {} NPCs:", num_npcs);
    for (name, prof, pos) in &spawned_names {
        println!("  {} ({:?}) at ({}, {})", name, prof, pos.x, pos.y);
    }
    println!();

    // Update spatial index with initial positions
    {
        let mut query = ecs_world.query::<(Entity, &Position)>();
        let positions: Vec<(Entity, TilePos)> = query
            .iter(&ecs_world)
            .map(|(e, p)| (e, p.0))
            .collect();
        let wm = ecs_world.resource_mut::<world::WorldMap>().into_inner();
        for (entity, pos) in positions {
            wm.spatial.insert(entity, pos);
        }
    }

    // Main simulation loop
    println!("--- Simulation Start ---");
    println!();

    let start = std::time::Instant::now();

    for tick in 0..num_ticks {
        // Run AI to generate commands
        ai::run_ai(&mut ecs_world, tick);

        // Run game tick (process commands, movement, needs, world sim)
        game_loop::run_tick(&mut ecs_world);

        // Update spatial index after movement
        {
            let mut query = ecs_world.query::<(Entity, &Position)>();
            let positions: Vec<(Entity, TilePos)> = query
                .iter(&ecs_world)
                .map(|(e, p)| (e, p.0))
                .collect();
            let wm = ecs_world.resource_mut::<world::WorldMap>().into_inner();
            wm.spatial = world::spatial::SpatialGrid::new();
            for (entity, pos) in positions {
                wm.spatial.insert(entity, pos);
            }
        }

        // Periodic status update
        if tick > 0 && tick % 200 == 0 {
            print_status(&mut ecs_world, tick);
        }
    }

    let elapsed = start.elapsed();
    println!();
    println!("--- Simulation Complete ---");
    println!("Ran {} ticks in {:.2}s ({:.1} TPS)", num_ticks, elapsed.as_secs_f64(), num_ticks as f64 / elapsed.as_secs_f64());
    println!();

    // Print final summary
    print_final_summary(&mut ecs_world);
}

fn print_status(world: &mut World, tick: u64) {
    let mut alive = 0;
    let mut dead = 0;
    let mut total_hunger = 0.0f32;
    let mut total_items = 0u32;

    let mut query = world.query::<(&Needs, &Inventory, Option<&Dead>)>();
    for (needs, inv, is_dead) in query.iter(world) {
        if is_dead.is_some() {
            dead += 1;
        } else {
            alive += 1;
            total_hunger += needs.hunger;
            total_items += inv.items.iter().map(|s| s.quantity as u32).sum::<u32>();
        }
    }

    let avg_hunger = if alive > 0 { total_hunger / alive as f32 } else { 0.0 };
    println!(
        "[Tick {}] Alive: {}, Dead: {}, Avg Hunger: {:.1}, Total Items: {}",
        tick, alive, dead, avg_hunger, total_items
    );
}

fn print_final_summary(world: &mut World) {
    let stats = world.resource::<SimStats>();
    println!("=== Final Summary ===");
    println!("Total deaths: {}", stats.total_deaths);

    let mut alive = 0;
    let mut total_skills = 0u32;
    let mut max_skill_level = 0u16;
    let mut total_items = 0u32;
    let mut best_npc: Option<(String, u16)> = None;

    let mut query = world.query::<(&CharacterName, &Skills, &Inventory, &Needs, Option<&Dead>)>();
    for (name, skills, inv, _needs, is_dead) in query.iter(world) {
        if is_dead.is_some() {
            continue;
        }
        alive += 1;
        total_items += inv.items.iter().map(|s| s.quantity as u32).sum::<u32>();

        for (_, level) in &skills.0 {
            total_skills += 1;
            if level.level > max_skill_level {
                max_skill_level = level.level;
                best_npc = Some((name.0.clone(), level.level));
            }
        }
    }

    println!("Alive: {}", alive);
    println!("Total items in inventories: {}", total_items);
    if let Some((name, level)) = best_npc {
        println!("Highest skilled NPC: {} (level {})", name, level);
    }
    println!("Total skill entries: {}", total_skills);
    if max_skill_level > 1 {
        println!("Max skill level reached: {}", max_skill_level);
    }
}
