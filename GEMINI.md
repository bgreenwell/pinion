# AGENTS.md

## Project Overview

Flappy Bird clone built with Rust and Macroquad. A simple 2D game demonstrating game loop patterns, entity management, collision detection, and state machines. The project is structured as a learning resource with clear module separation and extensive documentation.

**Tech Stack:**
- Rust 1.75+
- Macroquad 0.4 (game framework)
- Rand 0.8 (RNG for pipe generation)

**Project Structure:**
```
src/
├── main.rs          # Game loop, window config, state orchestration
├── bird.rs          # Bird entity: physics, rendering, collision bounds
├── pipe.rs          # Pipe entity + PipeManager: generation, movement, collision
├── game_state.rs    # State machine (Menu/Playing/GameOver) and UI
└── constants.rs     # Game parameters (gravity, speeds, dimensions)
```

## Setup Commands

```bash
# Install Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build and run (debug mode)
cargo run

# Build and run (release mode - better performance)
cargo run --release

# Build optimized binary for distribution
cargo build --release
# Output: target/release/flappy_bird
```

## Code Style & Best Practices

### Always run before committing:
```bash
# Format code (fixes automatically)
cargo fmt

# Lint with Clippy (catches common mistakes)
cargo clippy -- -D warnings

# Check compilation without building
cargo check
```

### Rust Conventions:
- **Naming**: `snake_case` for functions/variables, `PascalCase` for types/structs
- **Imports**: Group by std, external crates, then local modules
- **Error Handling**: Use `Result<T, E>` where appropriate (game doesn't need much)
- **Mutability**: Prefer immutable by default, explicit `mut` when needed
- **Ownership**: Leverage Rust's ownership system - avoid unnecessary clones
- **Comments**: Use `//` for code comments, `///` for doc comments on public APIs

### Game-Specific Patterns:
- **Entity Updates**: All entity `update()` methods should be framerate-independent where possible
- **Drawing**: Separate update logic from drawing - never mutate state in `draw()` methods
- **Constants**: Put magic numbers in `constants.rs` for easy tuning
- **State Management**: Use the `GameState` enum pattern - don't scatter state checks

## Development Workflow

### Making Changes:

1. **Modify code** in relevant module
2. **Test immediately**: `cargo run` to see changes
3. **Format**: `cargo fmt`
4. **Lint**: `cargo clippy`
5. **Iterate**: Adjust constants for game feel

### Adding New Features:

1. **Plan**: Decide which module owns the feature
2. **Add to constants**: If it needs tuning parameters
3. **Implement**: Write the logic
4. **Integrate**: Hook into game loop in `main.rs`
5. **Test**: Play the game, verify it works
6. **Polish**: Adjust timing, visuals, feel

### Common Tasks:

```bash
# Change game difficulty
# Edit src/constants.rs, adjust GRAVITY, PIPE_GAP, PIPE_SPEED

# Add new game state
# Edit src/game_state.rs, add to GameState enum, handle in main.rs

# Modify bird appearance
# Edit src/bird.rs draw() method

# Change collision detection
# Edit src/pipe.rs check_collision() or src/bird.rs get_bounds()

# Add sound effects (future)
# Add macroquad::audio to Cargo.toml, load sounds in main.rs
```

## Testing

Currently the project uses manual playtesting. When adding unit tests:

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture
```

### Test Guidelines:
- Test collision detection logic in `pipe.rs`
- Test scoring logic in `pipe.rs` and `game_state.rs`
- Test bird physics boundaries in `bird.rs`
- Keep game loop tests integration-focused

## Performance Tips

- **Release builds**: Always use `--release` for performance testing
- **Frame timing**: Game targets 60 FPS - if dropping frames, check update logic
- **Allocations**: Avoid allocations in the game loop (use pre-allocated Vecs where possible)
- **Profiling**: Use `cargo flamegraph` for performance analysis if needed

## Debugging

```bash
# Enable more verbose logging
RUST_LOG=debug cargo run

# Check for undefined behavior (slower)
cargo build --release && RUST_BACKTRACE=1 ./target/release/flappy_bird

# Memory checks (if available)
cargo valgrind run
```

## Documentation

When adding new features:

```bash
# Generate and view docs
cargo doc --open

# Check doc examples compile
cargo test --doc
```

Use `///` for public API documentation:
```rust
/// Checks collision between bird and this pipe.
///
/// Returns `true` if the bird's circular hitbox intersects
/// with either the top or bottom pipe rectangle.
pub fn check_collision(&self, bird_x: f32, bird_y: f32, bird_radius: f32) -> bool {
    // ...
}
```

## Architecture Notes

### Game Loop Pattern:
```rust
loop {
    // 1. Input handling (based on current state)
    // 2. Update game logic (physics, spawning, scoring)
    // 3. Check collisions and state transitions
    // 4. Draw everything (background, entities, UI)
    // 5. Wait for next frame
}
```

### State Transitions:
- **Menu → Playing**: On Space press, reset bird and pipes
- **Playing → GameOver**: On collision detected
- **GameOver → Playing**: On R press, reset and restart

### Adding New States:
1. Add variant to `GameState` enum in `game_state.rs`
2. Handle in `match game.state` blocks in `main.rs`
3. Add UI drawing in `game_state.rs::draw_ui()`

## Extending the Game

### High-Priority Polish:
- **Sound Effects**: Add macroquad audio, play on jump/score/crash
- **Particle Effects**: Spawn feathers on jump, dust on collision
- **Better Graphics**: Replace shapes with sprites/textures
- **Background**: Add parallax scrolling clouds

### Medium Features:
- **Power-ups**: Shield, slow-motion, extra life
- **Difficulty Curve**: Increase speed based on score
- **High Score Persistence**: Save/load from file
- **Multiple Bird Types**: Different physics/abilities

### Advanced:
- **Level System**: Different themes, obstacles
- **Multiplayer**: Two birds racing
- **Mobile Controls**: Touch input
- **WASM Build**: Browser deployment

## Common Issues

**Game feels floaty**: Increase `GRAVITY` in `constants.rs`

**Too hard**: Increase `PIPE_GAP` or decrease `PIPE_SPEED`

**Bird gets stuck**: Check boundary logic in `bird.rs::update()`

**Pipes overlap**: Verify `PIPE_SPACING` logic in `pipe.rs::PipeManager`

**Compilation slow**: Use `cargo check` for quick feedback during development

## Commit Guidelines

Before committing:
```bash
cargo fmt && cargo clippy -- -D warnings && cargo run --release
```

Commit message format:
```
<module>: <short description>

<optional detailed explanation>

Examples:
- bird: Add rotation based on velocity
- pipe: Fix collision detection edge case
- main: Refactor game loop for clarity
- constants: Adjust difficulty parameters
```

## Resources

- [Macroquad Documentation](https://docs.rs/macroquad/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Game Programming Patterns](https://gameprogrammingpatterns.com/)
