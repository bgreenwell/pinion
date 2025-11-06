use macroquad::prelude::*;

mod bird;
mod pipe;
mod game_state;
mod constants;

use bird::Bird;
use pipe::PipeManager;
use game_state::{GameData, GameState};
use constants::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Flappy Bird".to_owned(),
        window_width: 800,
        window_height: 600,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut bird = Bird::new(screen_height());
    let mut pipes = PipeManager::new(screen_width());
    let mut game = GameData::new();

    loop {
        let screen_width = screen_width();
        let screen_height = screen_height();

        // === INPUT HANDLING ===
        match game.state {
            GameState::Menu => {
                if is_key_pressed(KeyCode::Space) {
                    game.start_game();
                    bird.reset(screen_height);
                    pipes.reset(screen_width);
                }
            }
            GameState::Playing => {
                if is_key_pressed(KeyCode::Space) {
                    bird.jump();
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::R) {
                    game.start_game();
                    bird.reset(screen_height);
                    pipes.reset(screen_width);
                }
            }
        }

        // === UPDATE GAME LOGIC ===
        if game.state == GameState::Playing {
            // Update bird
            bird.update(screen_height);

            // Update pipes
            pipes.update(screen_width, screen_height);

            // Check for scoring
            let points = pipes.check_score(bird.x);
            if points > 0 {
                game.add_score(points);
            }

            // Check collisions
            let (bird_x, bird_y, bird_radius) = bird.get_bounds();
            
            // Check pipe collisions
            if pipes.check_collisions(bird_x, bird_y, bird_radius) {
                game.game_over();
            }

            // Check ground and ceiling collisions
            if bird_y - bird_radius <= 0.0 || bird_y + bird_radius >= screen_height - GROUND_HEIGHT {
                game.game_over();
            }
        }

        // === DRAWING ===
        clear_background(Color::from_rgba(135, 206, 235, 255)); // Sky blue

        // Draw ground
        draw_rectangle(
            0.0,
            screen_height - GROUND_HEIGHT,
            screen_width,
            GROUND_HEIGHT,
            Color::from_rgba(222, 184, 135, 255), // Burlywood
        );

        // Draw game elements if playing or game over
        if game.state == GameState::Playing || game.state == GameState::GameOver {
            pipes.draw(screen_height);
            bird.draw();
        }

        // Draw UI overlay
        game.draw_ui(screen_width, screen_height);

        // Draw FPS counter (debug)
        draw_text(
            &format!("FPS: {}", get_fps()),
            10.0,
            20.0,
            20.0,
            WHITE,
        );

        next_frame().await
    }
}

