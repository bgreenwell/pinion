use macroquad::prelude::*;
use ::rand::Rng;
use ::rand::thread_rng;
use crate::constants::*;

pub struct Pipe {
    pub x: f32,
    pub gap_y: f32,     // Y position of the gap center
    pub scored: bool,   // Has player scored from this pipe?
}

impl Pipe {
    pub fn new(x: f32, screen_height: f32) -> Self {
        let mut rng = thread_rng();
        
        // Gap should be somewhere in the middle 60% of screen
        let min_y = PIPE_GAP / 2.0 + 50.0;
        let max_y = screen_height - GROUND_HEIGHT - PIPE_GAP / 2.0 - 50.0;
        let gap_y = rng.gen_range(min_y..max_y);

        Self {
            x,
            gap_y,
            scored: false,
        }
    }

    pub fn update(&mut self) {
        self.x -= PIPE_SPEED;
    }

    pub fn draw(&self, screen_height: f32) {
        // Top pipe
        let top_height = self.gap_y - PIPE_GAP / 2.0;
        draw_rectangle(self.x, 0.0, PIPE_WIDTH, top_height, GREEN);
        draw_rectangle_lines(self.x, 0.0, PIPE_WIDTH, top_height, 3.0, DARKGREEN);

        // Bottom pipe
        let bottom_y = self.gap_y + PIPE_GAP / 2.0;
        let bottom_height = screen_height - GROUND_HEIGHT - bottom_y;
        draw_rectangle(self.x, bottom_y, PIPE_WIDTH, bottom_height, GREEN);
        draw_rectangle_lines(self.x, bottom_y, PIPE_WIDTH, bottom_height, 3.0, DARKGREEN);
    }

    pub fn is_off_screen(&self) -> bool {
        self.x + PIPE_WIDTH < 0.0
    }

    pub fn check_collision(&self, bird_x: f32, bird_y: f32, bird_radius: f32) -> bool {
        // Check if bird is horizontally aligned with pipe
        if bird_x + bird_radius > self.x && bird_x - bird_radius < self.x + PIPE_WIDTH {
            // Check if bird hits top pipe
            let top_pipe_bottom = self.gap_y - PIPE_GAP / 2.0;
            if bird_y - bird_radius < top_pipe_bottom {
                return true;
            }

            // Check if bird hits bottom pipe
            let bottom_pipe_top = self.gap_y + PIPE_GAP / 2.0;
            if bird_y + bird_radius > bottom_pipe_top {
                return true;
            }
        }

        false
    }

    pub fn check_score(&mut self, bird_x: f32) -> bool {
        if !self.scored && bird_x > self.x + PIPE_WIDTH {
            self.scored = true;
            return true;
        }
        false
    }
}

pub struct PipeManager {
    pub pipes: Vec<Pipe>,
    last_pipe_x: f32,
}

impl PipeManager {
    pub fn new(screen_width: f32) -> Self {
        Self {
            pipes: Vec::new(),
            last_pipe_x: screen_width,
        }
    }

    pub fn update(&mut self, screen_width: f32, screen_height: f32) {
        // Update existing pipes
        for pipe in &mut self.pipes {
            pipe.update();
        }

        // Remove off-screen pipes
        self.pipes.retain(|pipe| !pipe.is_off_screen());

        // Add new pipes
        if let Some(last_pipe) = self.pipes.last() {
            self.last_pipe_x = last_pipe.x;
        }

        if self.last_pipe_x < screen_width - PIPE_SPACING {
            self.pipes.push(Pipe::new(screen_width, screen_height));
            self.last_pipe_x = screen_width;
        }

        // If no pipes, create first one
        if self.pipes.is_empty() {
            self.pipes.push(Pipe::new(screen_width, screen_height));
            self.last_pipe_x = screen_width;
        }
    }

    pub fn draw(&self, screen_height: f32) {
        for pipe in &self.pipes {
            pipe.draw(screen_height);
        }
    }

    pub fn check_collisions(&self, bird_x: f32, bird_y: f32, bird_radius: f32) -> bool {
        for pipe in &self.pipes {
            if pipe.check_collision(bird_x, bird_y, bird_radius) {
                return true;
            }
        }
        false
    }

    pub fn check_score(&mut self, bird_x: f32) -> i32 {
        let mut score = 0;
        for pipe in &mut self.pipes {
            if pipe.check_score(bird_x) {
                score += 1;
            }
        }
        score
    }

    pub fn reset(&mut self, screen_width: f32) {
        self.pipes.clear();
        self.last_pipe_x = screen_width;
    }
}
