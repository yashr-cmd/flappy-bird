use std::io::pipe;

use macroquad::input::KeyCode::P;
use macroquad::prelude::*;
use macroquad::miniquad::window::set_window_position;

//Constants
const GAP_SIZE: f32 = 150.0;
const PIPE_WIDTH:f32 = 60.0;
const PIPE_SPACING: f32 = 250.0;
const PIPE_COUNT: usize = 5;
const GAP_MARGIN: f32 = 50.0;
const PIPE_SPEED: f32 = 150.0;
const BIRD_X: f32 = 100.0;
const BIRD_RADIUS: f32 = 15.0;

#[macroquad::main(window_conf)]//Required so fn main can be async
async fn main() {
    //Variables
    let mut pipes: Vec<Pipe> = generate_pipes();
    let mut game_has_started: bool = false;
    let mut txt_disappear: bool = false;
    let mut bird: Bird = Bird{y: 300.0, velocity: 0.0};
    let mut game_over: bool = false;
    let mut score: u32 = 1;

    set_window_position(760, 240);
    //Main game loop
    loop {
        //BIRD
        if !game_over == true {
            if game_has_started == true {bird.velocity += 800.0 * get_frame_time();}
            bird.y += bird.velocity * get_frame_time();

            if bird.y - BIRD_RADIUS <= 0.0 || bird.y + BIRD_RADIUS >= 600.0 {
                game_over = true;
            }

            for pipe in &pipes {
                let bird_left = BIRD_X - BIRD_RADIUS;
                let bird_right = BIRD_X + BIRD_RADIUS;
                let bird_top = bird.y - BIRD_RADIUS;
                let bird_bottom = bird.y + BIRD_RADIUS;

                let pipe_left = pipe.x;
                let pipe_right = pipe.x + PIPE_WIDTH;
                let top_pipe_bottom = pipe.gap_y - GAP_SIZE / 2.0;
                let bottom_pipe_top = pipe.gap_y + GAP_SIZE / 2.0;

                let overlapping_x = bird_right > pipe_left && bird_left < pipe_right;
                let hit_top_pipe = overlapping_x && bird_top < top_pipe_bottom;
                let hit_bottom_pipe = overlapping_x && bird_bottom > bottom_pipe_top;

                if hit_top_pipe == true || hit_bottom_pipe == true {
                    game_over = true;
                }
            }

            if game_has_started == true {
                for pipe in &mut pipes {
                    pipe.x -= PIPE_SPEED*get_frame_time();

                    if !pipe.passed && pipe.x + PIPE_WIDTH < BIRD_X - BIRD_RADIUS {
                        pipe.passed = true;
                        score += 1
                    }
                }

                pipes.retain(|pipe| pipe.x + PIPE_WIDTH > 0.0);

                while pipes.len() < PIPE_COUNT {
                    let last_x = pipes.iter().map(|p| p.x).fold(300.0 - PIPE_SPACING, f32::max);
                    let gap_y = rand::gen_range(GAP_SIZE/2.0 + GAP_MARGIN, 600.0 - GAP_SIZE/2.0 - GAP_MARGIN);
                    pipes.push(Pipe { x: last_x + PIPE_SPACING, gap_y, passed: false });
                }
            }
        }

        if is_key_pressed(KeyCode::Space) {
            if game_over == true {
                bird.y = 300.0;
                bird.velocity = 0.0;
                game_has_started = false;
                txt_disappear = false;
                game_over = false;
                pipes = generate_pipes();
                score = 0;
            } else {
                bird.velocity = -300.0;
                game_has_started = true;
                //Text disappears after game starts
                txt_disappear = true;
            }
        }

        //BG
        clear_background(SKYBLUE);
        draw_circle(100.0, bird.y, BIRD_RADIUS, YELLOW);                                                                       /*Draw The Flappy bird*/
        for pipe in &pipes {
            draw_rectangle(pipe.x, 0.0, PIPE_WIDTH, pipe.gap_y - GAP_SIZE / 2.0, GREEN);
            draw_rectangle(pipe.x, pipe.gap_y + GAP_SIZE / 2.0, PIPE_WIDTH, 600.0 - (pipe.gap_y + GAP_SIZE / 2.0), GREEN);
        }
        if txt_disappear == false{draw_text("Flappy Bird - press SPACE to start", 20.0, 300.0, 24.0, WHITE);}
        let mut text: String = format!("Score: {}", score);
        if txt_disappear == true{draw_text(&text, 20.0, 50.0, 24.0, BLACK);}
        if game_over == true {
            draw_text("GAME OVER", 120.0, 280.0, 40.0, RED);
            draw_text("Press SPACE to restart", 90.0, 320.0, 24.0, WHITE);
        }
        next_frame().await;
    }
}

//Flappy Bird
struct Bird{
    y: f32,
    velocity: f32,
}

//Green Pipe
struct Pipe{
    x: f32,
    gap_y: f32,
    passed: bool,
}

//Generate Pipes
fn generate_pipes() -> Vec<Pipe> {
    let mut pipes: Vec<Pipe> = Vec::new();
    for i in 0..PIPE_COUNT {
        let x = 300.0 + (i as f32) * PIPE_SPACING;
        let gap_y = if i == 0 {
            300.0
        } else {
            rand::gen_range(GAP_SIZE/2.0 + GAP_MARGIN, 600.0 - GAP_SIZE/2.0 - GAP_MARGIN)
        };
        pipes.push(Pipe {x, gap_y, passed: false});
    }
    pipes
}

//The Flappy Bird Window
fn window_conf() -> Conf {
    Conf {
        window_title: String::from("Flappy Bird").to_owned(),
        window_width: 400,
        window_height: 600,
        window_resizable: false,/*Disable fullscreen*/
        ..Default::default()
    }
}