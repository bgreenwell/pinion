use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameState {
    Menu,
    Playing,
    GameOver,
}

pub struct GameData {
    pub state: GameState,
    pub score: i32,
    pub high_score: i32,
}

impl GameData {
    pub fn new() -> Self {
        Self {
            state: GameState::Menu,
            score: 0,
            high_score: 0,
        }
    }

    pub fn start_game(&mut self) {
        self.state = GameState::Playing;
        self.score = 0;
    }

    pub fn game_over(&mut self) {
        self.state = GameState::GameOver;
        if self.score > self.high_score {
            self.high_score = self.score;
        }
    }

    pub fn add_score(&mut self, points: i32) {
        self.score += points;
    }

    pub fn draw_ui(&self, screen_width: f32, screen_height: f32) {
        match self.state {
            GameState::Menu => {
                let title = "FLAPPY BIRD";
                let title_size = 60.0;
                let title_width = measure_text(title, None, title_size as u16, 1.0).width;
                draw_text(
                    title,
                    screen_width / 2.0 - title_width / 2.0,
                    screen_height / 3.0,
                    title_size,
                    WHITE,
                );

                let instructions = "Press SPACE to start";
                let inst_size = 30.0;
                let inst_width = measure_text(instructions, None, inst_size as u16, 1.0).width;
                draw_text(
                    instructions,
                    screen_width / 2.0 - inst_width / 2.0,
                    screen_height / 2.0,
                    inst_size,
                    LIGHTGRAY,
                );

                if self.high_score > 0 {
                    let hs_text = format!("High Score: {}", self.high_score);
                    let hs_size = 25.0;
                    let hs_width = measure_text(&hs_text, None, hs_size as u16, 1.0).width;
                    draw_text(
                        &hs_text,
                        screen_width / 2.0 - hs_width / 2.0,
                        screen_height / 2.0 + 50.0,
                        hs_size,
                        YELLOW,
                    );
                }
            }
            GameState::Playing => {
                // Draw current score
                let score_text = format!("{}", self.score);
                let score_size = 60.0;
                let score_width = measure_text(&score_text, None, score_size as u16, 1.0).width;
                draw_text(
                    &score_text,
                    screen_width / 2.0 - score_width / 2.0,
                    80.0,
                    score_size,
                    WHITE,
                );
            }
            GameState::GameOver => {
                // Game Over text
                let game_over = "GAME OVER";
                let go_size = 50.0;
                let go_width = measure_text(game_over, None, go_size as u16, 1.0).width;
                draw_text(
                    game_over,
                    screen_width / 2.0 - go_width / 2.0,
                    screen_height / 3.0,
                    go_size,
                    RED,
                );

                // Score
                let score_text = format!("Score: {}", self.score);
                let score_size = 35.0;
                let score_width = measure_text(&score_text, None, score_size as u16, 1.0).width;
                draw_text(
                    &score_text,
                    screen_width / 2.0 - score_width / 2.0,
                    screen_height / 2.0,
                    score_size,
                    WHITE,
                );

                // High score
                if self.score == self.high_score && self.high_score > 0 {
                    let new_hs = "NEW HIGH SCORE!";
                    let hs_size = 25.0;
                    let hs_width = measure_text(new_hs, None, hs_size as u16, 1.0).width;
                    draw_text(
                        new_hs,
                        screen_width / 2.0 - hs_width / 2.0,
                        screen_height / 2.0 + 40.0,
                        hs_size,
                        YELLOW,
                    );
                } else {
                    let hs_text = format!("High Score: {}", self.high_score);
                    let hs_size = 25.0;
                    let hs_width = measure_text(&hs_text, None, hs_size as u16, 1.0).width;
                    draw_text(
                        &hs_text,
                        screen_width / 2.0 - hs_width / 2.0,
                        screen_height / 2.0 + 40.0,
                        hs_size,
                        LIGHTGRAY,
                    );
                }

                // Restart instructions
                let restart = "Press R to restart";
                let restart_size = 25.0;
                let restart_width = measure_text(restart, None, restart_size as u16, 1.0).width;
                draw_text(
                    restart,
                    screen_width / 2.0 - restart_width / 2.0,
                    screen_height / 2.0 + 100.0,
                    restart_size,
                    LIGHTGRAY,
                );
            }
        }
    }
}
