use macroquad::prelude::*;
use std::f32::consts::*;
mod collision;
use collision::GameColliders;

#[macroquad::main("Space")]
async fn main() {
    let mut player_pos: Vec2 = vec2(screen_width() / 2.0, screen_height() - 60.0);
    let mut player_angle: f32 = -PI / 2.0;
    let player_size: Vec2 = vec2(40.0, 40.0);
    let mut player_speed: f32 = 400.0;
    let mut rotate_speed: f32 = 3.0;

    // let mut obstacle_pos: Vec2 = vec2(rand::gen_range(0.0, screen_width() - 30.0), -50.0);
    let obstacle_size: Vec2 = vec2(30.0, 30.0);
    let obstacle_speed: f32 = 300.0;

    let mut obstacles: Vec<Vec2> = Vec::new();

    fn spawn_wave(obstacles: &mut Vec<Vec2>, obstacle_size: Vec2) {
        obstacles.clear();
        let count = rand::gen_range(3, 7);
        for _ in 0..count {
            let random_x = rand::gen_range(40.0, screen_width() - 40.0 - obstacle_size.x);
            let random_y = rand::gen_range(-200.0, -50.0);
            obstacles.push(vec2(random_x, random_y));
        }
    }

    spawn_wave(&mut obstacles, obstacle_size);

    let mut score: i32 = 0;
    let mut game_over: bool = false;

    let colliders = GameColliders::new();

    let mut pressing_up;
    let mut pressing_down;
    let mut pressing_left;
    let mut pressing_right;

    loop{
        let delta: f32 = get_frame_time();

        pressing_up = is_key_down(KeyCode::Up)|| is_key_down(KeyCode::W);
        pressing_down = is_key_down(KeyCode::Down) || is_key_down(KeyCode::S);
        pressing_left = is_key_down(KeyCode::Left) || is_key_down(KeyCode::A);
        pressing_right = is_key_down(KeyCode::Right) || is_key_down(KeyCode::D);

        if !game_over {
            let prev_pos = player_pos;

            if pressing_left {
                player_angle -= rotate_speed * delta;
            }
            if pressing_right {
                player_angle += rotate_speed * delta;
            }

            let forward = vec2(player_angle.cos(), player_angle.sin());

            if pressing_up {
                player_pos += forward * player_speed * delta;
            }
            if pressing_down {
                player_pos -= forward * player_speed * delta;
            }

            colliders.resolve_walls(&mut player_pos, prev_pos, player_angle);

            for obs in obstacles.iter_mut() {
                obs.y += obstacle_speed * delta;
            }

            let screen_h = screen_height();
            obstacles.retain(|obs| obs.y < screen_h + 50.0);

            if obstacles.is_empty() {
                score += 5;
                spawn_wave(&mut obstacles, obstacle_size);
            }

            if colliders.check_obstacle(player_pos, player_angle, &obstacles, obstacle_size){
                game_over = true;
            }

        }else{
            if is_key_pressed(KeyCode::Space){
                player_pos = vec2(screen_width() / 2.0, screen_height() - 60.0);
                player_angle = -PI / 2.0;
                score = 0;
                spawn_wave(&mut obstacles, obstacle_size);
                game_over = false;
            }
        }

        clear_background(DARKBLUE);

        let forward = vec2(player_angle.cos(), player_angle.sin());
        let exhaust_pos = player_pos - forward * (player_size.x / 2.0 + 5.0);

        if pressing_up && !game_over {
            draw_circle(exhaust_pos.x, exhaust_pos.y, 8.0, ORANGE);
        }

        draw_rectangle_ex(player_pos.x, player_pos.y, player_size.x, player_size.y, DrawRectangleParams {offset: vec2(0.5, 0.5), rotation: player_angle, color:GREEN});

        for obs in &obstacles {
            draw_rectangle(obs.x, obs.y, obstacle_size.x, obstacle_size.y, BROWN);
        }

        let score_text = format!("Score: {}", score);
        draw_text(&score_text, 20.0, 30.0, 30.0, WHITE);

        if game_over {
            let game_over_text = "GAME OVER - Press SPACE to Restart";
            let text_dims = measure_text(game_over_text, None, 30, 1.0);
            draw_text(game_over_text, screen_width() / 2.0 - text_dims.width / 2.0, screen_height() / 2.0, 30.0, WHITE);
        }

        next_frame().await;


    }
}
