# Pixel Art MMO

## Build & Run

```bash
cargo build              # Build all crates
cargo run -p server      # Run the headless server
cargo test               # Run all tests
cargo clippy             # Lint
```

## Architecture

- **shared crate**: Types shared between server and (future) client — ECS components, commands, items, skills, tiles, time
- **server crate**: Headless game server — simulation, AI, world generation

### Core Pattern

Everything flows through `Command` enum. NPC AI and player input both produce `Vec<Command>` each tick. The simulation processes commands source-agnostically.

### ECS

Using `bevy_ecs` standalone (no renderer). Players and NPCs share identical components — only `Controller` differs.

### Game Loop

Fixed 10 TPS. Each tick: collect commands → validate → execute → decay needs → world sim → update LOD.

## Project Structure

```
crates/
  shared/src/     — components, commands, items, recipes, skills, tiles, time
  server/src/     — main, game_loop, simulation/, ai/, world/
```
