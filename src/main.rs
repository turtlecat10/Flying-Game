use macroquad::prelude::*;
use std::f32::consts::*;
use std::fmt;

mod collision;
use collision::GameColliders;

const WORLD_W: f32 = 1280.0;
const WORLD_H: f32 = 720.0;

#[derive(Clone, Copy)]
struct Viewport {
    scale: f32,
    offset: Vec2
}

impl Viewport {
    fn current() -> Self {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let scale = (sw / WORLD_W).min(sh / WORLD_H);
        let offset = vec2((sw - WORLD_W * scale) * 0.5, (sh - WORLD_H * scale) * 0.5,);
        Self { scale, offset }
    }

    fn to_screen_pos(&self, world_pos: Vec2) -> Vec2 {
        self.offset + world_pos * self.scale
    }
    fn to_world_pos(&self, screen_pos: Vec2) -> Vec2 {
        (screen_pos - self.offset) / self.scale
    }
    fn s(&self, v: f32) -> f32 {
        v * self.scale
    }
    fn draw_rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color){
        let p = self.to_screen_pos(vec2(x, y));
        draw_rectangle(p.x, p.y, self.s(w), self.s(h), color);
    }
    fn draw_rect_lines(&self, x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Color) {
        let p = self.to_screen_pos(vec2(x, y));
        draw_rectangle_lines(p.x, p.y, self.s(w), self.s(h), self.s(thickness), color);
    }
    fn draw_rect_rot(&self, center: Vec2, size: Vec2, rotation:  f32, color: Color,){
        let p = self.to_screen_pos(center);
        draw_rectangle_ex(p.x, p.y, self.s(size.x), self.s(size.y), DrawRectangleParams {offset: vec2(0.5, 0.5), rotation, color,},);
    }
    fn draw_circle_at(&self, center: Vec2, radius: f32, color: Color){
        let p = self.to_screen_pos(center);
        draw_circle(p.x, p.y, self.s(radius), color);
    }
    fn draw_text_at(&self, text: &str, x: f32, y: f32, font_size: f32, color: Color) {
        let p = self.to_screen_pos(vec2(x, y));
        draw_text(text, p.x, p.y, self.s(font_size).max(1.0), color);
    }
    fn measure_text_world(&self, text: &str, font_size: f32) -> Vec2 {
        let scaled_size = self.s(font_size).max(1.0) as u16;
        let dims = measure_text(text, None, scaled_size, 1.0);
        vec2(dims.width / self.scale, dims.height / self.scale)
    }
}

use crate::GameState::Shop;

#[derive(Clone, Copy, PartialEq)]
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

#[derive(Clone, Copy, PartialEq, Debug)]
enum WeaponKind {
    ChargedShot,
    DualFire,
    Laser,
    AngledTriShot,
}

impl WeaponKind {
    fn label(self) -> &'static str {
        match self {
            WeaponKind::ChargedShot => "Charged Shot",
            WeaponKind::DualFire => "Dual Fire",
            WeaponKind::Laser => "Laser Beam",
            WeaponKind::AngledTriShot => "Angled Tri Shot",
        }
    }
}

struct LaserBeam {
    start: Vec2,
    end: Vec2,
    damage: f32,
    life: f32,
    max_life: f32,
    width: f32,
    hit_ids: Vec<u64>,
}

struct WeaponItem {
    kind: WeaponKind,
    name: &'static str,
    cost: i32,
    color: Color,
    owned: bool,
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
        window_width: WORLD_W as i32,
        window_height: WORLD_H as i32,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // prevent_quit();

    let mut uuid: u64 = 0;
    let mut player_pos: Vec2 = vec2(WORLD_W / 2.0, WORLD_H - 60.0);
    let mut player_angle: f32 = -PI / 2.0;
    let player_size: Vec2 = vec2(40.0, 40.0);
    let mut stats = PlayerStats::new();

    let obstacle_size: Vec2 = vec2(30.0, 30.0);
    let asteroid_max_hp: f32 = 3.0;
    let mut obstacles: Vec<Asteroid> = Vec::new();
    let mut projectiles: Vec<Projectile> = Vec::new();

    let mut owned_weapons: Vec<WeaponKind> = vec![WeaponKind::ChargedShot];
    let mut active_weapon: WeaponKind = WeaponKind::ChargedShot;
    let mut lasers: Vec<LaserBeam> = Vec::new();

    let mut shop_tab: usize = 0;
    let mut weapon_shop: Vec<WeaponItem> = vec![
        WeaponItem{ kind: WeaponKind::DualFire, name: "Dual Fire (2 parallel shots)", cost: 10, color: SKYBLUE, owned: false },
        WeaponItem{ kind: WeaponKind::Laser, name: "Laser (charge & fire beam)", cost: 14, color: RED, owned: false},
        WeaponItem{ kind: WeaponKind::AngledTriShot, name: "Angled Tri Shot", cost: 12, color: GOLD, owned: false},
    ];

    let cycle_weapon = |owned: &[WeaponKind], current: &mut WeaponKind, dir: isize| {
        if owned.is_empty() { return; }
        let idx = owned.iter().position(|w| w == current).unwrap_or(0) as isize;
        let len = owned.len() as isize;
        let next_idx = ((idx + dir).rem_euclid(len)) as usize;
        *current = owned[next_idx];
    };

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
        if obs.pos.x < 0.0 || obs.pos.x + obstacle_size.x > WORLD_W {
            if obs.pos.x < 0.0 {
                obs.pos.x = obs.pos.x * -1.0;
            } else {
                obs.pos.x = WORLD_W - (obs.pos.x + obstacle_size.x - WORLD_W);
            }
            obs.vel.x = obs.vel.x * -1.0;
        }
        if obs.pos.y < 0.0 || obs.pos.y + obstacle_size.y > WORLD_H {
            if obs.pos.y < 0.0 {
                obs.pos.y = obs.pos.y * -1.0;
            } else {
                obs.pos.y = WORLD_H - (obs.pos.y + obstacle_size.y - WORLD_H);
            }
            obs.vel.y = obs.vel.y * -1.0;
        }
    };

    let bounce_projectile = |proj: &mut Projectile, delta: f32| {
        proj.pos += proj.vel * delta;
        if proj.bouncing <= 0 {return;}
        if proj.pos.x < 0.0 || proj.pos.x + proj.radius > WORLD_W {
            proj.bouncing -= 1;
            if proj.pos.x < 0.0 {
                proj.pos.x = proj.pos.x * -1.0;
            } else {
                proj.pos.x = WORLD_W - (proj.pos.x + proj.radius - WORLD_W);
            }
            proj.vel.x = proj.vel.x * -1.0;
        }
        if proj.bouncing <= 0 {return;}
        if proj.pos.y < 0.0 || proj.pos.y + proj.radius > WORLD_H {
            proj.bouncing -= 1;
            if proj.pos.y < 0.0 {
                proj.pos.y = proj.pos.y * -1.0;
            } else {
                proj.pos.y = WORLD_H - (proj.pos.y + proj.radius - WORLD_H);
            }
            proj.vel.y = proj.vel.y * -1.0;
        }
    };

    let when_bouncing: i32 = 0;
    let distance_bouncing: i32 = 5;

    let spawn_group = |obstacles: &mut Vec<Asteroid>, wave: &mut i32, uuid: &mut u64| {
        let count = rand::gen_range(3, 7);
        for _ in 0..count {
            let random_x = rand::gen_range(40.0, WORLD_W - 40.0 - obstacle_size.x);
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
    // let mut last_screen_size = vec2(WORLD_W, WORLD_H);
    let colliders = GameColliders::new(WORLD_W, WORLD_H, player_size * 0.5);

    loop{
        if is_quit_requested(){
            std::process::exit(0);
        }

        let delta: f32 = get_frame_time();
        let vp = Viewport::current();
        // let current_screen_size = vec2(WORLD_W, WORLD_H);

        // if current_screen_size != last_screen_size {
        //     colliders = GameColliders::new(WORLD_W);
        //     player_pos.x = player_pos.x.clamp(20.0, (current_screen_size.x - 20.0).max(20.0));
        //     player_pos.y = player_pos.y.clamp(20.0, (current_screen_size.y - 20.0).max(20.0));
        //     last_screen_size = current_screen_size;
        // }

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
                    let asteroid: Vec<u64> = Vec::new();

                    match active_weapon {
                        WeaponKind::ChargedShot => {
                            projectiles.push(Projectile {
                                pos: muzzle_pos,
                                vel: forward * speed,
                                damage,
                                piercing,
                                bouncing: bounce,
                                radius,
                                asteroid: Vec::new(),
                            });
                        }
                        WeaponKind::DualFire => {
                            let right = Vec2::new(forward.y, -forward.x);
                            let spread_offset = right * 10.0;
                            for sign in [-1.0_f32, 1.0_f32]{
                                projectiles.push(Projectile {
                                    pos: muzzle_pos + spread_offset * sign,
                                    vel: forward * speed,
                                    damage: damage * 0.75,
                                    piercing,
                                    bouncing: bounce,
                                    radius: (radius * 0.85).max(4.0),
                                    asteroid: Vec::new(),
                                });
                            }
                        }
                        WeaponKind::Laser => {
                            let beam_len = 1600.0;
                            lasers.push(LaserBeam {
                                start:muzzle_pos,
                                end: muzzle_pos + forward * beam_len,
                                damage: (1.5 + charge_ratio * 4.5) + stats.bonus_max_damage,
                                life: 0.22 + charge_ratio * 0.15,
                                max_life: 0.22 + charge_ratio * 0.15,
                                width: 6.0 + charge_ratio * 12.0,
                                hit_ids: Vec::new(),
                            });
                        }
                        WeaponKind::AngledTriShot => {
                            let spread_angle = 20.0_f32.to_radians();
                            for angle_offset in [-spread_angle, 0.0, spread_angle] {
                                let dir = vec2((player_angle + angle_offset).cos(), (player_angle + angle_offset).sin(),);
                                projectiles.push(Projectile{
                                    pos: muzzle_pos,
                                    vel: dir * speed,
                                    damage: damage * 0.7,
                                    piercing,
                                    bouncing: bounce,
                                    radius: (radius * 0.85).max(4.0),
                                    asteroid: Vec::new(),
                                });
                            }
                        }
                    }
                    is_charging = false;
                    charge_time = 0.0;
                }

                // let sw = WORLD_W;
                // let sh = WORLD_H;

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

                for laser in lasers.iter_mut() {
                    laser.life -= delta;
                    for obs in obstacles.iter_mut() {
                        if obs.hp <= 0.0 || laser.hit_ids.contains(&obs.id) { continue; }
                        let obs_center = obs.pos + obstacle_size * 0.5;
                        let obs_radius = (obstacle_size.x.max(obstacle_size.y) * 0.5) + laser.width * 0.5;
                        let seg = laser.end - laser.start;
                        let seg_len_sq = seg.length_squared().max(0.0001);
                        let t  = ((obs_center - laser.start).dot(seg) / seg_len_sq).clamp(0.0, 1.0);
                        let closest = laser.start + seg * t;
                        if closest.distance(obs_center) <= obs_radius {
                            laser.hit_ids.push(obs.id);
                            obs.hp -= laser.damage;
                            if obs.hp <= 0.0 {
                                add_points(&mut score, &mut money, 1);
                            }
                        }
                    }
                }
                lasers.retain(|l| l.life > 0.0);

                projectiles.retain(|p| { p.pos.x > -50.0 && p.pos.x < WORLD_W + 50.0 && p.pos.y > -50.0 && p.pos.y < WORLD_H + 50.0 });
                projectiles.retain(|p| { p.piercing >= 1});
                obstacles.retain(|obs| obs.hp > 0.0);

                for mut obs in obstacles.iter_mut() {
                    if wave % distance_bouncing == when_bouncing {
                        bounce(&mut obs, delta);
                    } else {
                        obs.pos.y += obs.vel.y * delta;
                    }
                }

                obstacles.retain(|obs| obs.pos.y < WORLD_H + 50.0);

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
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let box_w = 560.0;
                let box_h = 360.0;
                let tab_w = box_w / 2.0;
                let tab_h = 38.0;
                let tab_y = cy - box_h / 2.0;
                let left_tab = Rect::new(cx - box_w / 2.0, tab_y, tab_w, tab_h);
                let right_tab = Rect::new(cx, tab_y, tab_w, tab_h);

                if is_mouse_button_pressed(MouseButton::Left){
                    let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));
                    if left_tab.contains(mouse_pos){
                        shop_tab = 0;
                    } else if right_tab.contains(mouse_pos){
                        shop_tab = 1;
                    }
                }
                if is_key_pressed(KeyCode::Q){
                    cycle_weapon(&owned_weapons, &mut active_weapon, -1);
                }
                if is_key_pressed(KeyCode::E){
                    cycle_weapon(&owned_weapons, &mut active_weapon, 1);
                }
                
                if shop_tab == 0 {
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

                    let arrow_y = cy + 100.0;
                    let prev_rect = Rect::new(cx - 215.0, arrow_y - 22.0, 44.0, 32.0);
                    let next_rect = Rect::new(cx + 171.0, arrow_y - 22.0, 44.0, 32.0);

                    if is_mouse_button_pressed(MouseButton::Left) {
                        let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));
                        if prev_rect.contains(mouse_pos) {
                            shop_page = (shop_page + total_pages - 1) % total_pages;
                        } else if next_rect.contains(mouse_pos) {
                            shop_page = (shop_page + 1) % total_pages;
                        }
                    }
                } else if shop_tab == 1 {
                    for (idx, item) in weapon_shop.iter_mut().enumerate() {
                        let key = match idx {
                            0 => Some(KeyCode::Key1),
                            1 => Some(KeyCode::Key2),
                            2 => Some(KeyCode::Key3),
                            _ => None,
                        };
                        if let Some(k) = key {
                            if is_key_pressed(k) {
                                if !item.owned && money >= item.cost {
                                    money -= item.cost;
                                    item.owned = true;
                                    owned_weapons.push(item.kind);
                                    active_weapon = item.kind;
                                } else if item.owned {
                                    active_weapon = item.kind;
                                }
                            }
                        }
                    }
                }

                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::N) {
                    wave += 1;
                    groups_per_wave += 1;
                    groups_spawned = 0;
                    player_pos = vec2(WORLD_W / 2.0, WORLD_H - 60.0);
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
                    player_pos = vec2(WORLD_W / 2.0, WORLD_H - 60.0);
                    player_angle = -PI / 2.0;
                    stats = PlayerStats::new();
                    for upgrade in upgrades.iter_mut() {
                        upgrade.reset();
                    }
                    // for weapon in owned_weapons.iter_mut() {

                    // }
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

        clear_background(BLACK);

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
                vp.draw_circle_at(exhaust_pos, 8.0, ORANGE);
            }
            if pressing_left {
                vp.draw_circle_at(bottom_right_exhaust, 7.0, ORANGE);
            }
            if pressing_right {
                vp.draw_circle_at(bottom_left_exhaust, 7.0, ORANGE);
            }
            if pressing_down {
                vp.draw_circle_at(back_pos, 8.0, ORANGE);
            }
        }

        vp.draw_rect_rot(player_pos, player_size, player_angle, GREEN);

        let front_indicator_pos = player_pos + forward * (half_w + 3.0);
        vp.draw_rect_rot(front_indicator_pos, vec2(8.0, 14.0), player_angle, WHITE);

        if is_charging && state == GameState::Playing {
            let charge_ratio = charge_time / max_charge_time;
            let charge_pos = player_pos + forward * (half_w + 14.0);
            vp.draw_circle_at(charge_pos, 4.0 + charge_ratio * 7.0, YELLOW);
        }

        for laser in &lasers {
            let alpha = (laser.life / laser.max_life).clamp(0.0, 1.0);
            let s = vp.to_screen_pos(laser.start);
            let e = vp.to_screen_pos(laser.end);
            draw_line(s.x, s.y, e.x, e.y, vp.s(laser.width), Color::new(1.0, 0.2, 0.2, alpha));
            draw_line(s.x, s.y, e.x, e.y, vp.s(laser.width * 0.4), Color::new(1.0, 0.9, 0.7, alpha));
        }

        for proj in &projectiles {
            vp.draw_circle_at(proj.pos, proj.radius, YELLOW);
        }

        for obs in &obstacles {
            vp.draw_rect(obs.pos.x, obs.pos.y, obstacle_size.x, obstacle_size.y, BROWN);
        }

        vp.draw_text_at(&format!("Score: {}", score), 20.0, 30.0, 28.0, WHITE);
        vp.draw_text_at(&format!("Money: ${}", money), 20.0, 60.0, 28.0, GOLD);
        vp.draw_text_at(&format!("Weapon {} [Q/E]", active_weapon.label()), 20.0, 90.0, 22.0, SKYBLUE);
        if state != Shop {
            vp.draw_text_at(&format!("Wave: {} (Group {}/{})", wave, groups_spawned, groups_per_wave), 20.0, 120.0, 24.0, LIGHTGRAY,);
        }

        if is_charging && state == GameState::Playing {
            let charge_pct = ((charge_time / max_charge_time) * 100.0) as i32;
            vp.draw_text_at(&format!("Charge: {}%", charge_pct), 20.0, 120.0, 24.0, YELLOW,);
        }

        match state {
            GameState::Shop => {
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let box_w = 560.0;
                let box_h = 360.0;
                let tab_w = box_w / 2.0;
                let tab_h = 38.0;
                let tab_y = cy - box_h / 2.0;
                let left_tab = Rect::new(cx - box_w / 2.0, tab_y, tab_w, tab_h);
                let right_tab = Rect::new(cx, tab_y, tab_w, tab_h);
                let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));

                vp.draw_rect(cx - box_w / 2.0, cy - box_h / 2.0, box_w, box_h, Color::new(0.05, 0.05, 0.15, 0.92),);
                vp.draw_rect_lines(cx - box_w / 2.0, cy - box_h / 2.0, box_w, box_h, 3.0, WHITE,);

                vp.draw_rect(left_tab.x, left_tab.y, left_tab.w, left_tab.h, if shop_tab == 0 { Color::new(0.2, 0.35, 0.9, 0.95) } else { Color::new(0.1, 0.1, 0.2, 0.9)});
                vp.draw_rect(right_tab.x, right_tab.y, right_tab.w, right_tab.h, if shop_tab == 1 { Color::new(0.2, 0.35, 0.6, 0.95) } else { Color::new(0.1, 0.1, 0.2, 0.9) });
                vp.draw_rect_lines(left_tab.x, left_tab.y, left_tab.w, left_tab.h, 2.0, if left_tab.contains(mouse_pos) { GOLD } else { WHITE });
                vp.draw_rect_lines(right_tab.x, right_tab.y, right_tab.w, right_tab.h, 2.0, if right_tab.contains(mouse_pos) { GOLD} else { WHITE });
                vp.draw_text_at("UPGRADES", left_tab.x + 80.0, left_tab.y + 26.0, 22.0, WHITE);
                vp.draw_text_at("WEAPONS", right_tab.x + 88.0, right_tab.y + 26.0, 22.0, WHITE);

                let wave_title = format!("WAVE {} COMPLETE - UPGRADE SHOP", wave);
                let title_dims = vp.measure_text_world(&wave_title, 24.0);
                vp.draw_text_at(&wave_title, cx - title_dims.x / 2.0, tab_y + 72.0, 24.0, GOLD);

                let sub_info = format!("Money: ${} | Active: {} [Q/E]", money, active_weapon.label());
                let sub_dims = vp.measure_text_world(&sub_info, 20.0);
                vp.draw_text_at(&sub_info, cx - sub_dims.x / 2.0, tab_y + 102.0, 20.0, WHITE,);

                if shop_tab == 0 {
                    let total_pages = upgrades.len().div_ceil(upgrades_per_page).max(1);
                    let start_idx = shop_page * upgrades_per_page;
                    let end_idx = (start_idx + upgrades_per_page).min(upgrades.len());
                    let mut y = tab_y + 140.0;
                    for (slot, upgrade) in upgrades[start_idx..end_idx].iter().enumerate() {
                        vp.draw_text_at(&format!("[{}] {} - Cost: ${}", slot + 1, upgrade.name, upgrade.cost), cx - 240.0, y, 22.0, upgrade.color,);
                        y += 36.0;
                    }

                    let arrow_y = cy + 100.0;
                    let prev_rect = Rect::new(cx - 215.0, arrow_y - 22.0, 44.0, 32.0);
                    let next_rect = Rect::new(cx + 171.0, arrow_y - 22.0, 44.0, 32.0);
                    // let mouse_pos = vec2(mouse_position().0, mouse_position().1);

                    vp.draw_rect_lines(prev_rect.x, prev_rect.y, prev_rect.w, prev_rect.h, 2.0, if prev_rect.contains(mouse_pos) { GOLD } else { WHITE },);
                    vp.draw_text_at("<", prev_rect.x + 14.0, prev_rect.y + 24.0, 26.0, WHITE);

                    vp.draw_text_at(&format!("Page {}/{}", shop_page + 1, total_pages), cx - 50.0, arrow_y + 2.0, 22.0, LIGHTGRAY,);
                    vp.draw_rect_lines(next_rect.x, next_rect.y, next_rect.w, next_rect.h, 2.0, if next_rect.contains(mouse_pos) { GOLD } else { WHITE },);
                    vp.draw_text_at(">", next_rect.x + 14.0, next_rect.y + 24.0, 26.0, WHITE);
                } else if shop_tab == 1 {
                    let mut y = tab_y + 140.0;
                    for (idx, item) in weapon_shop.iter().enumerate() {
                        let status = if active_weapon == item.kind {
                            "[EQUIPPED]".to_string()
                        } else if item.owned {
                            "[OWNED - Press to Equip]".to_string()
                        } else {
                            format!("Cost: ${}", item.cost)
                        };
                        vp.draw_text_at(&format!("[{}] {} - {}", idx + 1, item.name, status), cx - 245.0, y, 20.0, item.color);
                        y += 36.0;
                    }
                }

                let next_hint = "Press [ENTER] or [N] for Next Wave";
                let hint_dims = vp.measure_text_world(next_hint, 22.0);

                vp.draw_text_at(next_hint, cx - hint_dims.x / 2.0, cy + box_h - 18.0, 22.0, WHITE);                
            }
            GameState::GameOver => {
                let game_over_text = "GAME OVER - Press SPACE to Restart";
                let text_dims = vp.measure_text_world(game_over_text, 30.0);
                vp.draw_text_at(game_over_text, WORLD_W / 2.0 - text_dims.x / 2.0, WORLD_H / 2.0, 30.0, WHITE,);
            }
            GameState::Playing => {}
            GameState::Paused => {
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                vp.draw_rect(0.0, 0.0, WORLD_W, WORLD_H, Color::new(0.0, 0.0, 0.0, 0.55),);
                let pause_title = "Paused";
                let title_dims = vp.measure_text_world(pause_title, 40.0);
                vp.draw_text_at(pause_title, cx - title_dims.x / 2.0, cy - 20.0, 40.0, WHITE);
                let resume_hint = "Press ESC to Resume";
                let hint_dims = vp.measure_text_world(resume_hint, 26.0);
                vp.draw_text_at(resume_hint, cx - hint_dims.x / 2.0, cy + 25.0, 26.0, LIGHTGRAY,);
            }
        }
        next_frame().await;
    }
}
