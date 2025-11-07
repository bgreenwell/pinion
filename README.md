# Flappy Bird - Rust Edition

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Build Status](https://github.com/bgreenwell/pinion/actions/workflows/rust.yml/badge.svg)](https://github.com/bgreenwell/pinion/actions/workflows/rust.yml)

A classic Flappy Bird clone built with Rust and Macroquad.

## Gameplay

![Gameplay Screenshot](assets/screenshot.png)

## How to Play

- **SPACE**: Jump (in menu and during gameplay)
- **R**: Restart after game over
- Navigate through the green pipes without hitting them!
- Try to beat your high score!

## Quick Start

```bash
# Build and run (debug mode)
cargo run

# Build and run (release mode - better performance)
cargo run --release
```

## Game Features

✅ **Implemented (Phase 1-3)**:
- Smooth gravity physics
- Jump mechanics
- Procedurally generated pipes
- Collision detection
- Score tracking
- High score system
- Game states (Menu, Playing, Game Over)
- FPS counter

## Project Structure

```
src/
├── main.rs          - Game loop and window setup
├── bird.rs          - Bird physics and rendering
├── pipe.rs          - Pipe generation and collision
├── game_state.rs    - State management (Menu/Playing/GameOver)
└── constants.rs     - Game constants
```

## Next Steps for Polishing

### Quick Wins:
1. **Better bird sprite** - Replace circle with a simple polygon/shape
2. **Pipe caps** - Add rectangular caps on top/bottom of pipes
3. **Parallax background** - Add moving clouds
4. **Particle effects** - Add feathers on flap, dust on collision

### Medium Effort:
5. **Sound effects** - Add jump, score, and collision sounds
6. **Difficulty curve** - Gradually increase pipe speed
7. **Power-ups** - Add temporary invincibility or slow-mo
8. **Better animations** - Bird rotation based on velocity

### Advanced:
9. **Save high scores** - Persist to file
10. **Sprite sheets** - Load actual graphics
11. **Mobile controls** - Touch/click to jump
12. **Leaderboard** - Online high scores

## Tuning the Game

All game constants are in `src/constants.rs`. Try adjusting:

- `GRAVITY` - Make the game easier (lower) or harder (higher)
- `JUMP_STRENGTH` - Change how high the bird jumps
- `PIPE_GAP` - Make gaps bigger (easier) or smaller (harder)
- `PIPE_SPEED` - Control game speed
- `PIPE_SPACING` - Distance between pipes

## Building for Distribution

```bash
# Create optimized binary
cargo build --release

# Binary will be at: target/release/flappy_bird
# This is a single executable you can share!
```

## Dependencies

- `macroquad 0.4` - Game framework
- `rand 0.8` - Random number generation

## License

MIT - Feel free to use this for teaching or personal projects!

<!-- beefed up by Gemini -->