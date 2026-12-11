use macroquad::prelude::*;
use std::f32::consts::*;
use std::fmt;

mod collision;
use collision::GameColliders;

use crate::GameState::Shop;

#[derive(PartialEq)]
enum GameState {
    Paused,
    Playing,
    Shop,
    GameOver,
}

#[derive(Clone, PartialEq)]
struct Asteroid {
    id: u64,
    pos: Vec2,
    vel: Vec2,
    hp: f32,
    max_hp: f32,
}
impl fmt::Display for Asteroid{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Asteroid [Pos: {}, Vel: {}, HP: {:.1}/{:.1}]", self.pos, self.vel, self.hp, self.max_hp)
    }
}

struct Projectile {
    pos: Vec2,
    vel: Vec2,
    damage: f32,
    piercing: i32,
    bouncing: i32,
    radius: f32,
    asteroid: Vec<u64>,
}

struct PlayerStats {
    speed: f32,
    rotate_speed:f32,
    bonus_max_damage: f32,
    bonus_max_speed: f32,
    bonus_piercing: i32,
    bonus_bounce: i32,
}

impl PlayerStats {
    fn new() -> Self {
        Self{
            speed: 400.0,
            rotate_speed: 3.0,
            bonus_max_damage: 0.0,
            bonus_max_speed: 0.0,
            bonus_piercing: 0,
            bonus_bounce: 0,
        }
    }
}

struct Upgrade {
    name: &'static str,
    cost: i32,
    base_cost: i32,
    cost_step: i32,
    color: Color,
    apply: fn(&mut PlayerStats),
}

impl Upgrade {
    fn new(
        name: &'static str,
        base_cost: i32,
        cost_step: i32,
        color: Color,
        apply: fn(&mut PlayerStats),
    ) -> Self {
        Self {
            name,
            cost: base_cost,
            base_cost,
            cost_step,
            color,
            apply,
        }
    }
    fn reset(&mut self){
        self.cost = self.base_cost;
    }
}

fn create_upgrades() -> Vec<Upgrade> {
    vec![
        Upgrade::new("Thruster Speed (+60)", 5, 3, GREEN, |stats| {stats.speed += 60.0;}),
        Upgrade::new("Shot Power", 6, 4, YELLOW, |stats| {stats.bonus_max_damage += 0.75; stats.bonus_max_speed += 120.0;}),
        Upgrade::new("Rotation Speed (+0.5)", 4, 2, RED, |stats| {stats.rotate_speed += 0.5;}),
        Upgrade::new("Piercing (+1)", 10, 6, SKYBLUE, |stats| {stats.bonus_piercing += 1;}),
        Upgrade::new("Bounce (+1)", 8, 5, GREEN, |stats| {stats.bonus_bounce += 1;}),
    ]
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Space".to_owned(),
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // prevent_quit();
    let mut uuid: u64 = 0;
    let mut player_pos: Vec2 = vec2(screen_width() / 2.0, screen_height() - 60.0);
    let mut player_angle: f32 = -PI / 2.0;
    let player_size: Vec2 = vec2(40.0, 40.0);
    let mut stats = PlayerStats::new();

    let obstacle_size: Vec2 = vec2(30.0, 30.0);
    let asteroid_max_hp: f32 = 3.0;
    let mut obstacles: Vec<Asteroid> = Vec::new();
    let mut projectiles: Vec<Projectile> = Vec::new();

    let mut upgrades = create_upgrades();
    let upgrades_per_page: usize = 3;
    let mut shop_page: usize = 0;

    let mut wave: i32 = 1;
    let mut groups_per_wave: i32 = 3;
    let mut groups_spawned: i32 = 0;

    let mut score: i32 = 0;
    let mut money: i32 = 0;

    let add_points = |score: &mut i32, money: &mut i32, pts: i32| {
        *score += pts;
        *money += pts;
    };

    let bounce = |obs: &mut Asteroid, delta: f32| {
        obs.pos += obs.vel * delta;
        if obs.pos.x < 0.0 || obs.pos.x + obstacle_size.x > screen_width() {
            if obs.pos.x < 0.0 {
                obs.pos.x = obs.pos.x * -1.0;
            } else {
                obs.pos.x = screen_width() - (obs.pos.x + obstacle_size.x - screen_width());
            }
            obs.vel.x = obs.vel.x * -1.0;
        }
        if obs.pos.y < 0.0 || obs.pos.y + obstacle_size.y > screen_height() {
            if obs.pos.y < 0.0 {
                obs.pos.y = obs.pos.y * -1.0;
            } else {
                obs.pos.y = screen_height() - (obs.pos.y + obstacle_size.y - screen_height());
            }
            obs.vel.y = obs.vel.y * -1.0;
        }
    };

    let bounce_projectile = |proj: &mut Projectile, delta: f32| {
        proj.pos += proj.vel * delta;
        if proj.bouncing <= 0 {return;}
        if proj.pos.x < 0.0 || proj.pos.x + proj.radius > screen_width() {
            proj.bouncing -= 1;
            if proj.pos.x < 0.0 {
                proj.pos.x = proj.pos.x * -1.0;
            } else {
                proj.pos.x = screen_width() - (proj.pos.x + proj.radius - screen_width());
            }
            proj.vel.x = proj.vel.x * -1.0;
        }
        if proj.bouncing <= 0 {return;}
        if proj.pos.y < 0.0 || proj.pos.y + proj.radius > screen_height() {
            proj.bouncing -= 1;
            if proj.pos.y < 0.0 {
                proj.pos.y = proj.pos.y * -1.0;
            } else {
                proj.pos.y = screen_height() - (proj.pos.y + proj.radius - screen_height());
            }
            proj.vel.y = proj.vel.y * -1.0;
        }
    };

    let when_bouncing: i32 = 0;
    let distance_bouncing: i32 = 5;

    let spawn_group = |obstacles: &mut Vec<Asteroid>, wave: &mut i32, uuid: &mut u64| {
        let count = rand::gen_range(3, 7);
        for _ in 0..count {
            let random_x = rand::gen_range(40.0, screen_width() - 40.0 - obstacle_size.x);
            let mut random_y = rand::gen_range(-180.0, -40.0);
            let mut random_speed_y: f32 = rand::gen_range(250.0, 350.0);
            let mut random_speed_x: f32 = 0.0;
            if *wave % distance_bouncing == when_bouncing {
                random_y = rand::gen_range(0.0, 100.0);
                random_speed_x = rand::gen_range(-350.0, 350.0);
                random_speed_y = rand::gen_range(-350.0, 350.0);
            }
            obstacles.push(Asteroid {
                id: *uuid,
                pos: vec2(random_x, random_y),
                vel: vec2(random_speed_x, random_speed_y),
                hp: asteroid_max_hp,
                max_hp:asteroid_max_hp,
            });
            *uuid += 1;
        }
    };

    spawn_group(&mut obstacles, &mut wave, &mut uuid);
    groups_spawned += 1;

    let mut is_charging: bool = false;
    let mut charge_time: f32 = 0.0;
    let max_charge_time: f32 = 1.5;

    let mut state = GameState::Playing;
    let mut last_screen_size = vec2(screen_width(), screen_height());
    let mut colliders = GameColliders::new();

    loop{
        if is_quit_requested(){
            std::process::exit(0);
        }

        let delta: f32 = get_frame_time();
        let current_screen_size = vec2(screen_width(), screen_height());

        if current_screen_size != last_screen_size {
            colliders = GameColliders::new();
            player_pos.x = player_pos.x.clamp(20.0, (current_screen_size.x - 20.0).max(20.0));
            player_pos.y = player_pos.y.clamp(20.0, (current_screen_size.y - 20.0).max(20.0));
            last_screen_size = current_screen_size;
        }

        if is_key_pressed(KeyCode::Escape) {
            match state { 
                GameState::Playing => {
                    is_charging = false;
                    charge_time = 0.0;
                    state = GameState::Paused;
                }
                GameState::Paused => {
                    state = GameState::Playing;
                }
                _ => {}
            }
        }


        let pressing_up = is_key_down(KeyCode::Up)|| is_key_down(KeyCode::W);
        let pressing_down = is_key_down(KeyCode::Down) || is_key_down(KeyCode::S);
        let pressing_left = is_key_down(KeyCode::Left) || is_key_down(KeyCode::A);
        let pressing_right = is_key_down(KeyCode::Right) || is_key_down(KeyCode::D);

        match state{
            GameState::Playing => {
                let prev_pos = player_pos;

                if pressing_left {
                    player_angle -= stats.rotate_speed * delta;
                }
                if pressing_right {
                    player_angle += stats.rotate_speed * delta;
                }

                let forward = vec2(player_angle.cos(), player_angle.sin());

                if pressing_up {
                    player_pos += forward * stats.speed * delta;
                }
                if pressing_down {
                    player_pos -= forward * stats.speed * delta;
                }

                colliders.resolve_walls(&mut player_pos, prev_pos, player_angle);

                if is_key_down(KeyCode::Space) {
                    is_charging = true;
                    charge_time = (charge_time + delta).min(max_charge_time);
                } else if is_charging {
                    let charge_ratio = charge_time / max_charge_time;
                    let speed = 450.0 + charge_ratio * (650.0 + stats.bonus_max_speed);
                    let damage = 1.0 + charge_ratio * (3.0 + stats.bonus_max_damage);
                    let piercing = 1 + stats.bonus_piercing;
                    let bounce = 0 + stats.bonus_bounce;
                    let radius = 5.0 + charge_ratio * 6.0;
                    let muzzle_pos = player_pos + forward * (player_size.x / 2.0 + 10.0);

                    projectiles.push(Projectile {
                        pos: muzzle_pos,
                        vel: forward * speed,
                        damage,
                        piercing,
                        bouncing: bounce,
                        radius,
                        asteroid: Vec::new(),
                    });

                    is_charging = false;
                    charge_time = 0.0;
                }

                let sw = screen_width();
                let sh = screen_height();

                for mut proj in projectiles.iter_mut() {
                    // proj.pos += proj.vel * delta;
                    bounce_projectile(&mut proj, delta);

                    for obs in obstacles.iter_mut() {
                        let is_hitting = colliders.check_projectile_hit(proj.pos, proj.radius, obs.pos, obstacle_size);
                        let already_hit = proj.asteroid.contains(&obs.id);
                        if obs.hp > 0.0 && is_hitting && !already_hit {
                            proj.asteroid.push(obs.id);
                            obs.hp -= proj.damage;
                            proj.piercing -= 1;
                            if obs.hp <= 0.0 {
                                add_points(&mut score, &mut money, 1);
                            }
                            break;
                        } else if already_hit && !is_hitting {
                            if let Some(index) = proj.asteroid.iter().position(|&id| id == obs.id){
                                proj.asteroid.swap_remove(index);
                            }
                        }
                    }
                }

                projectiles.retain(|p| { p.pos.x > -50.0 && p.pos.x < sw + 50.0 && p.pos.y > -50.0 && p.pos.y < sh + 50.0 });
                projectiles.retain(|p| { p.piercing >= 1});
                obstacles.retain(|obs| obs.hp > 0.0);

                for mut obs in obstacles.iter_mut() {
                    if wave % distance_bouncing == when_bouncing {
                        bounce(&mut obs, delta);
                    } else {
                        obs.pos.y += obs.vel.y * delta;
                    }
                }

                obstacles.retain(|obs| obs.pos.y < sh + 50.0);

                if obstacles.is_empty() {
                    add_points(&mut score, &mut money, 5);
                    if groups_spawned < groups_per_wave {
                        spawn_group (&mut obstacles, &mut wave, &mut uuid);
                        groups_spawned += 1;
                    }else {
                        projectiles.clear();
                        is_charging = false;
                        charge_time = 0.0;
                        shop_page = 0;
                        state = GameState::Shop;
                    }
                }

                let obs_positions: Vec<Vec2> = obstacles.iter().map(|o| o.pos).collect();
                if colliders.check_obstacle(player_pos, player_angle, &obs_positions, obstacle_size){
                    projectiles.clear();
                    is_charging = false;
                    charge_time = 0.0;
                    state = GameState::GameOver;
                }
            }

            GameState::Shop => {
                let total_pages = upgrades.len().div_ceil(upgrades_per_page).max(1);
                let start_idx = shop_page * upgrades_per_page;
                let end_idx = (start_idx + upgrades_per_page).min(upgrades.len());
                let page_upgrades = &mut upgrades[start_idx..end_idx];

                for (slot, upgrade) in page_upgrades.iter_mut().enumerate() {
                    let key = match slot {
                        0 => Some(KeyCode::Key1),
                        1 => Some(KeyCode::Key2),
                        2 => Some(KeyCode::Key3),
                        _=> None,
                    };
                    if let Some(k) = key {
                        if is_key_pressed(k) && money >= upgrade.cost {
                            money -= upgrade.cost;
                            (upgrade.apply)(&mut stats);
                            upgrade.cost += upgrade.cost_step;
                        }
                    }
                }

                let cx = screen_width() / 2.0;
                let cy = screen_height() / 2.0;
                let arrow_y = cy + 100.0;
                let prev_rect = Rect::new(cx - 215.0, arrow_y - 22.0, 44.0, 32.0);
                let next_rect = Rect::new(cx + 171.0, arrow_y - 22.0, 44.0, 32.0);

                if is_mouse_button_pressed(MouseButton::Left) {
                    let mouse_pos = vec2(mouse_position().0, mouse_position().1);
                    if prev_rect.contains(mouse_pos) {
                        shop_page = (shop_page + total_pages - 1) % total_pages;
                    } else if next_rect.contains(mouse_pos) {
                        shop_page = (shop_page + 1) % total_pages;
                    }
                }

                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::N) {
                    wave += 1;
                    groups_per_wave += 1;
                    groups_spawned = 0;
                    player_pos = vec2(screen_width() / 2.0, screen_height() - 60.0);
                    player_angle = -PI / 2.0;
                    spawn_group(&mut obstacles, &mut wave, &mut uuid);
                    groups_spawned += 1;
                    state = GameState::Playing;
                }
            }
            
            GameState::GameOver => {
                is_charging = false;
                charge_time = 0.0;
                projectiles.clear();

                if is_key_pressed(KeyCode::Space){
                    obstacles.clear();
                    player_pos = vec2(screen_width() / 2.0, screen_height() - 60.0);
                    player_angle = -PI / 2.0;
                    stats = PlayerStats::new();
                    for upgrade in upgrades.iter_mut() {
                        upgrade.reset();
                    }
                    shop_page = 0;
                    score = 0;
                    money = 0;
                    wave = 1;
                    groups_per_wave = 3;
                    groups_spawned = 0;
                    spawn_group(&mut obstacles, &mut wave, &mut uuid);
                    groups_spawned += 1;
                    state = GameState::Playing;
                }
            }
            
            GameState::Paused => {}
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

        if state == GameState::Playing {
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

        if is_charging && state == GameState::Playing {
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

        draw_text(&format!("Score: {}", score), 20.0, 30.0, 28.0, WHITE);
        draw_text(&format!("Money: ${}", money), 20.0, 60.0, 28.0, GOLD);
        if state != Shop {
            draw_text(&format!("Wave: {} (Group {}/{})", wave, groups_spawned, groups_per_wave), 20.0, 90.0, 24.0, LIGHTGRAY,);
        }

        if is_charging && state == GameState::Playing {
            let charge_pct = ((charge_time / max_charge_time) * 100.0) as i32;
            draw_text(&format!("Charge: {}%", charge_pct), 20.0, 120.0, 24.0, YELLOW,);
        }

        match state {
            GameState::Shop => {
                let cx = screen_width() / 2.0;
                let cy = screen_height() / 2.0;
                let box_w = 540.0;
                let box_h = 340.0;
                let total_pages = upgrades.len().div_ceil(upgrades_per_page).max(1);
                let start_idx = shop_page * upgrades_per_page;
                let end_idx = (start_idx + upgrades_per_page).min(upgrades.len());

                draw_rectangle(cx - box_w / 2.0, cy - box_h / 2.0, box_w, box_h, Color::new(0.05, 0.05, 0.15, 0.92),);
                draw_rectangle_lines(cx - box_w / 2.0, cy - box_h / 2.0, box_w, box_h, 3.0, WHITE,);
                draw_text(&format!("WAVE {} COMPLETE -UPGRADE SHOP", wave), cx - 220.0, cy - 125.0, 28.0, GOLD,);
                draw_text(&format!("Money: ${} (Score: {})", money, score), cx - 140.0, cy - 90.0, 24.0, WHITE,);

                let mut y = -45.0;
                for (slot, upgrade) in upgrades[start_idx..end_idx].iter().enumerate() {
                    draw_text(&format!("[{}] {} - Cost: ${}", slot + 1, upgrade.name, upgrade.cost), cx - 225.0, cy + y, 24.0, upgrade.color,);
                    y += 40.0;
                }

                let arrow_y = cy + 100.0;
                let prev_rect = Rect::new(cx - 215.0, arrow_y - 22.0, 44.0, 32.0);
                let next_rect = Rect::new(cx + 171.0, arrow_y - 22.0, 44.0, 32.0);
                let mouse_pos = vec2(mouse_position().0, mouse_position().1);

                draw_rectangle_lines(prev_rect.x, prev_rect.y, prev_rect.w, prev_rect.h, 2.0, if prev_rect.contains(mouse_pos) { GOLD } else { WHITE },);
                draw_text("<", prev_rect.x + 14.0, prev_rect.y + 24.0, 26.0, WHITE);

                draw_text(&format!("Page {}/{}", shop_page + 1, total_pages), cx - 50.0, arrow_y + 2.0, 24.0, LIGHTGRAY,);
                draw_rectangle_lines(next_rect.x, next_rect.y, next_rect.w, next_rect.h, 2.0, if next_rect.contains(mouse_pos) { GOLD } else { WHITE },);
                draw_text(">", next_rect.x + 14.0, next_rect.y + 24.0, 26.0, WHITE);

                draw_text("Press [ENTER] or [N] for Next Wave", cx - 190.0, cy + 145.0, 24.0, WHITE);                
            }
            GameState::GameOver => {
                let game_over_text = "GAME OVER - Press SPACE to Restart";
                let text_dims = measure_text(game_over_text, None, 30, 1.0);
                draw_text(game_over_text, screen_width() / 2.0 - text_dims.width / 2.0, screen_height() / 2.0, 30.0, WHITE,);
            }
            GameState::Playing => {}
            GameState::Paused => {
                let cx = screen_width() / 2.0;
                let cy = screen_height() / 2.0;
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.55),);
                let pause_title = "Paused";
                let title_dims = measure_text(pause_title, None, 40, 1.0);
                draw_text(pause_title, cx - title_dims.width / 2.0, cy - 20.0, 40.0, WHITE);
                let resume_hint = "Press ESC to Resume";
                let hint_dims = measure_text(resume_hint, None, 26, 1.0);
                draw_text(resume_hint, cx - hint_dims.width / 2.0, cy + 25.0, 26.0, LIGHTGRAY,);
            }
        }
        next_frame().await;
    }
}
