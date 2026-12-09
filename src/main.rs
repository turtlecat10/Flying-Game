use macroquad::prelude::*;
use std::f32::consts::*;

mod collision;
use collision::GameColliders;

struct Asteroid {
    pos: Vec2,
    hp: f32,
}

struct Projectile {
    pos: Vec2,
    vel: Vec2,
    damage: f32,
    radius: f32,
}

#[macroquad::main("Space")]
async fn main() {
    let mut player_pos: Vec2 = vec2(screen_width() / 2.0, screen_height() - 60.0);
    let mut player_angle: f32 = -PI / 2.0;
    let player_size: Vec2 = vec2(40.0, 40.0);
    let mut player_speed: f32 = 400.0;
    let mut rotate_speed: f32 = 3.0;

    let obstacle_size: Vec2 = vec2(30.0, 30.0);
    let obstacle_speed: f32 = 300.0;
    let asteroid_max_hp: f32 = 3.0;

    let mut obstacles: Vec<Asteroid> = Vec::new();
    let mut projectiles: Vec<Projectile> = Vec::new();

    let mut is_charging: bool = false;
    let mut charge_time: f32 = 0.0;
    let max_charge_time: f32 = 1.5;

    // let mut projectiles: Vec<Vec2> = Vec::new();

    fn spawn_wave(obstacles: &mut Vec<Asteroid>, obstacle_size: Vec2, max_hp: f32) {
        obstacles.clear();
        let count = rand::gen_range(3, 7);
        for _ in 0..count {
            let random_x = rand::gen_range(40.0, screen_width() - 40.0 - obstacle_size.x);
            let random_y = rand::gen_range(-200.0, -50.0);
            obstacles.push(Asteroid {
                pos: vec2(random_x, random_y),
                hp: max_hp,
            });
        }
    }

    spawn_wave(&mut obstacles, obstacle_size, asteroid_max_hp);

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

            if is_key_down(KeyCode::Space) {
                is_charging = true;
                charge_time = (charge_time + delta).min(max_charge_time);
            } else if is_charging {
                let charge_ratio = charge_time / max_charge_time;
                let speed = 450.0 + charge_ratio * 650.0;
                let damage = 1.0 + charge_ratio * 3.0;
                let radius = 5.0 + charge_ratio * 6.0;
                let muzzle_pos = player_pos + forward * (player_size.x / 2.0 + 10.0);

                projectiles.push(Projectile {
                    pos: muzzle_pos,
                    vel: forward * speed,
                    damage,
                    radius,
                });

                is_charging = false;
                charge_time = 0.0;
            }

            let sw = screen_width();
            let sh = screen_height();
            for proj in projectiles.iter_mut() {
                proj.pos += proj.vel * delta;

                for obs in obstacles.iter_mut() {
                    if obs.hp > 0.0 && colliders.check_projectile_hit(proj.pos, proj.radius, obs.pos, obstacle_size,){
                        obs.hp -= proj.damage;
                        proj.pos = vec2(-9999.0, -9999.0);
                        if obs.hp <= 0.0 {
                            score += 1;
                        }
                        break;
                    }
                }
            }

            projectiles.retain(|p| { p.pos.x > -50.0 && p.pos.x < sw + 50.0 && p.pos.y > -50.0 && p.pos.y < sh + 50.0 });
            obstacles.retain(|obs| obs.hp > 0.0);

            for obs in obstacles.iter_mut() {
                obs.pos.y += obstacle_speed * delta;
            }

            obstacles.retain(|obs| obs.pos.y < sh + 50.0);

            if obstacles.is_empty() {
                score += 5;
                spawn_wave(&mut obstacles, obstacle_size, asteroid_max_hp);
            }

            let obs_positions: Vec<Vec2> = obstacles.iter().map(|o| o.pos).collect();
            if colliders.check_obstacle(player_pos, player_angle, &obs_positions, obstacle_size){
                game_over = true;
            }
        }else{
            is_charging = false;
            charge_time = 0.0;
            projectiles.clear();

            if is_key_pressed(KeyCode::Space){
                player_pos = vec2(screen_width() / 2.0, screen_height() - 60.0);
                player_angle = -PI / 2.0;
                score = 0;
                spawn_wave(&mut obstacles, obstacle_size, asteroid_max_hp);
                game_over = false;
            }
        }

        clear_background(DARKBLUE);

        let forward = vec2(player_angle.cos(), player_angle.sin());
        let right = Vec2::new(forward.y, -forward.x);

        let half_w = player_size.x / 2.0;
        let half_h = player_size.y / 2.0;
        let rear_offset = half_w + 5.0;
        let corner_side_offset = half_h + 4.0;

        let exhaust_pos = player_pos - forward * rear_offset;
        let back_pos = player_pos + forward * rear_offset;
        let bottom_left_exhaust = player_pos - forward * rear_offset - right * corner_side_offset;
        let bottom_right_exhaust = player_pos - forward * rear_offset + right * corner_side_offset;

        if !game_over{
            if pressing_up {
                draw_circle(exhaust_pos.x, exhaust_pos.y, 8.0, ORANGE);
            }
            if pressing_left {
                draw_circle(bottom_right_exhaust.x, bottom_right_exhaust.y, 7.0, ORANGE);
            }
            if pressing_right {
                draw_circle(bottom_left_exhaust.x,bottom_left_exhaust.y, 7.0, ORANGE);
            }
            if pressing_down {
                draw_circle(back_pos.x, back_pos.y, 8.0, ORANGE);
            }
        }

        draw_rectangle_ex(player_pos.x, player_pos.y, player_size.x, player_size.y, DrawRectangleParams {offset: vec2(0.5, 0.5), rotation: player_angle, color:GREEN});

        let front_indicator_pos = player_pos + forward * (half_w + 3.0);
        draw_rectangle_ex(front_indicator_pos.x, front_indicator_pos.y, 8.0, 14.0, DrawRectangleParams {offset: vec2(0.5, 0.5), rotation: player_angle, color: WHITE,},);

        if is_charging && !game_over {
            let charge_ratio = charge_time / max_charge_time;
            let charge_pos = player_pos + forward * (half_w + 14.0);
            draw_circle(charge_pos.x, charge_pos.y, 4.0 + charge_ratio * 7.0, YELLOW);
        }

        for proj in &projectiles {
            draw_circle(proj.pos.x, proj.pos.y, proj.radius, YELLOW);
        }

        for obs in &obstacles {
            draw_rectangle(obs.pos.x, obs.pos.y, obstacle_size.x, obstacle_size.y, BROWN);
        }

        let score_text = format!("Score: {}", score);
        draw_text(&score_text, 20.0, 30.0, 30.0, WHITE);

        if is_charging && !game_over {
            let charge_pct = ((charge_time / max_charge_time) * 100.0) as i32;
            draw_text(&format!("Charge: {}%", charge_pct), 20.0, 60.0, 24.0, YELLOW,);
        }

        if game_over {
            let game_over_text = "GAME OVER - Press SPACE to Restart";
            let text_dims = measure_text(game_over_text, None, 30, 1.0);
            draw_text(game_over_text, screen_width() / 2.0 - text_dims.width / 2.0, screen_height() / 2.0, 30.0, WHITE);
        }

        next_frame().await;
    }
}
