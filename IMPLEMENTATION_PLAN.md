# Flappy Bird Implementation Plan

## Project Structure
```
flappy-bird/
├── Cargo.toml
├── src/
│   ├── main.rs           # Game loop & window setup
│   ├── bird.rs           # Bird physics & rendering
│   ├── pipe.rs           # Pipe generation & collision
│   ├── game_state.rs     # State management (Menu, Playing, GameOver)
│   └── constants.rs      # Game constants (gravity, colors, etc)
└── assets/              # (Future: sprites, sounds)
```

## Core Components

### 1. Bird
- Position (x, y)
- Velocity (vertical only)
- Rotation based on velocity
- Collision hitbox (circular)
- Jump mechanic (impulse on spacebar)

### 2. Pipes
- X position (moves left)
- Gap Y position (random)
- Gap height (fixed)
- Width
- Scoring zone

### 3. Game State
- **Menu**: Show title, "Press SPACE to start"
- **Playing**: Active gameplay
- **GameOver**: Show score, "Press R to restart"

### 4. Physics
- Gravity constant: ~0.5
- Jump velocity: -8 to -10
- Bird rotation: based on velocity
- Pipe speed: 3-4 pixels per frame

## Implementation Phases

### Phase 1: Basic Window & Bird (30 min)
- [x] Project setup with Macroquad
- [ ] Game loop with clear color
- [ ] Draw bird as circle
- [ ] Implement gravity
- [ ] Implement jump on spacebar
- [ ] Basic FPS counter

### Phase 2: Pipes & Collision (45 min)
- [ ] Pipe struct with position and gap
- [ ] Draw pipes (rectangles)
- [ ] Move pipes from right to left
- [ ] Generate new pipes when old ones pass
- [ ] Collision detection (bird vs pipes, bird vs ground/ceiling)

### Phase 3: Game States & Scoring (30 min)
- [ ] State enum (Menu, Playing, GameOver)
- [ ] Score counter (increment when passing pipe)
- [ ] Display score
- [ ] Game over on collision
- [ ] Restart functionality

### Phase 4: Polish (30-60 min)
- [ ] Better bird sprite/shape
- [ ] Pipe colors
- [ ] Background color gradient
- [ ] Smooth camera motion
- [ ] High score tracking
- [ ] Sound effects (optional)

## Quick Start Code Skeleton

The main.rs will follow this pattern:
```rust
use macroquad::prelude::*;

#[macroquad::main("Flappy Bird")]
async fn main() {
    loop {
        // 1. Handle input
        // 2. Update game logic
        // 3. Draw everything
        // 4. next_frame().await
    }
}
```

## Key Macroquad Functions
- `screen_width()`, `screen_height()` - Get window dimensions
- `is_key_pressed(KeyCode::Space)` - Input detection
- `draw_circle(x, y, radius, color)` - Draw bird
- `draw_rectangle(x, y, w, h, color)` - Draw pipes
- `draw_text(text, x, y, size, color)` - Display score
- `get_frame_time()` - Delta time for smooth physics

## Constants to Define
```rust
const GRAVITY: f32 = 0.5;
const JUMP_STRENGTH: f32 = -9.0;
const BIRD_RADIUS: f32 = 15.0;
const PIPE_WIDTH: f32 = 60.0;
const PIPE_GAP: f32 = 150.0;
const PIPE_SPEED: f32 = 3.0;
```

## Next Steps
1. Start with Phase 1: Get a bird bouncing with gravity
2. Test jump mechanics feel good
3. Add pipes and see them scroll
4. Implement collision and score
5. Polish and iterate!
