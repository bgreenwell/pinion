use macroquad::prelude::*;
use crate::constants::*;

pub struct Bird {
    pub x: f32,
    pub y: f32,
    pub velocity: f32,
}

impl Bird {
    pub fn new(screen_height: f32) -> Self {
        Self {
            x: BIRD_START_X,
            y: screen_height / 2.0,
            velocity: 0.0,
        }
    }

    pub fn jump(&mut self) {
        self.velocity = JUMP_STRENGTH;
    }

    pub fn update(&mut self, screen_height: f32) {
        // Apply gravity
        self.velocity += GRAVITY;
        self.y += self.velocity;

        // Keep bird on screen (for now - will add collision later)
        if self.y < BIRD_RADIUS {
            self.y = BIRD_RADIUS;
            self.velocity = 0.0;
        }
        if self.y > screen_height - GROUND_HEIGHT - BIRD_RADIUS {
            self.y = screen_height - GROUND_HEIGHT - BIRD_RADIUS;
            self.velocity = 0.0;
        }
    }

    pub fn draw(&self) {
        // Draw bird as yellow circle
        draw_circle(self.x, self.y, BIRD_RADIUS, YELLOW);
        
        // Draw a simple "eye"
        draw_circle(self.x + 5.0, self.y - 3.0, 3.0, BLACK);
        
        // Optional: Draw a beak (triangle-ish using circle)
        draw_circle(self.x + BIRD_RADIUS - 5.0, self.y, 5.0, ORANGE);
    }

    pub fn get_bounds(&self) -> (f32, f32, f32) {
        // Return (x, y, radius) for collision detection
        (self.x, self.y, BIRD_RADIUS)
    }

    pub fn reset(&mut self, screen_height: f32) {
        self.x = BIRD_START_X;
        self.y = screen_height / 2.0;
        self.velocity = 0.0;
    }
}
