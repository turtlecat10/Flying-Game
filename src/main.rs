use macroquad::prelude::*;
use std::f32::consts::*;

mod collision;
use collision::GameColliders;
mod weapons;
use weapons::{WeaponKind, WeaponSystem};
mod asteroids;
use asteroids::{AsteroidManager, MenuAsteroidSpawner, Starfield};
mod bosses;
use bosses::BossManager;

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
    StartMenu,
    Paused,
    Playing,
    Shop,
    GameOver,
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
    let mut player_pos: Vec2 = vec2(WORLD_W / 2.0, WORLD_H - 60.0);
    let mut player_angle: f32 = -PI / 2.0;
    let player_size: Vec2 = vec2(40.0, 40.0);
    let mut stats = PlayerStats::new();

    let mut asteroid_mgr = AsteroidManager::new(vec2(30.0, 30.0), 3.0, WORLD_W);
    let mut menu_asteroids = MenuAsteroidSpawner::new(vec2(30.0, 30.0));
    let mut starfield = Starfield::new(80, WORLD_W, WORLD_H);
    let mut boss_mgr = BossManager::new();
    let mut weapon_sys = WeaponSystem::new();

    let mut shop_tab: usize = 0;
    let mut upgrades = create_upgrades();
    let upgrades_per_page: usize = 3;
    let mut shop_page: usize = 0;

    let mut score: i32 = 0;
    let mut money: i32 = 0;
    let mut wave_start_score: i32 = 0;
    let mut wave_start_money: i32 = 0;

    let add_points = |score: &mut i32, money: &mut i32, pts: i32| {
        *score += pts;
        *money += pts;
    };

    let mut is_charging: bool = false;
    let mut charge_time: f32 = 0.0;
    let max_charge_time: f32 = 1.5;

    let mut state = GameState::StartMenu;
    let colliders = GameColliders::new(WORLD_W, WORLD_H, player_size * 0.5);

    let reset_run = |player_pos: &mut Vec2,
                                    player_angle: &mut f32,
                                    stats: &mut PlayerStats,
                                    weapon_sys: &mut WeaponSystem,
                                    upgrades: &mut [Upgrade],
                                    shop_page: &mut usize,
                                    shop_tab: &mut usize,
                                    score: &mut i32,
                                    money: &mut i32,
                                    wave_start_score: &mut i32,
                                    wave_start_money: &mut i32,
                                    asteroid_mgr: &mut AsteroidManager,
                                    boss_mgr: &mut BossManager,
                                    is_charging: &mut bool,
                                    charge_time: &mut f32| {
        *player_pos = vec2(WORLD_W / 2.0, WORLD_H - 60.0);
        *player_angle = -PI / 2.0;
        *stats = PlayerStats::new();
        weapon_sys.reset();
        for upgrade in upgrades.iter_mut() {
            upgrade.reset();
        }
        *shop_page = 0;
        *shop_tab = 0;
        *score = 0;
        *money = 0;
        *wave_start_score = 0;
        *wave_start_money = 0;
        *is_charging = false;
        *charge_time = 0.0;
        boss_mgr.reset();
        asteroid_mgr.reset(WORLD_W);
    };

    let restart_wave = |player_pos: &mut Vec2, player_angle: &mut f32, score: &mut i32, money: &mut i32, wave_start_score: i32, wave_start_money: i32, asteroid_mgr: &mut AsteroidManager, boss_mgr: &mut BossManager, weapon_sys: &mut WeaponSystem, is_charging: &mut bool, charge_time: &mut f32|{
        *player_pos = vec2(WORLD_W / 2.0, WORLD_H - 60.0);
        *player_angle = -PI / 2.0;
        *score = wave_start_score;
        *money = wave_start_money;
        *is_charging = false;
        *charge_time = 0.0;
        weapon_sys.clear_active_shots();
        asteroid_mgr.items.clear();
        asteroid_mgr.groups_spawned = 0;
        if boss_mgr.on_wave_start(asteroid_mgr.wave, WORLD_W, &mut asteroid_mgr.uuid) {
            asteroid_mgr.items.clear();
        }else {
            asteroid_mgr.spawn_group(WORLD_W)
        }
    };

    loop{
        if is_quit_requested(){
            std::process::exit(0);
        }

        let delta: f32 = get_frame_time();
        let vp = Viewport::current();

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
            GameState::StartMenu => {
                menu_asteroids.update(delta, WORLD_W, WORLD_H);
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let play_btn = Rect::new(cx - 110.0, cy + 10.0, 220.0, 54.0);
                let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));
                let left_clicked = is_mouse_button_pressed(MouseButton::Left);

                let destroyed_asteroid = left_clicked && menu_asteroids.try_click_destroy(mouse_pos);
                let clicked_play = left_clicked && !destroyed_asteroid && play_btn.contains(mouse_pos);

                if clicked_play || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space){
                    reset_run(&mut player_pos, &mut player_angle, &mut stats, &mut weapon_sys, &mut upgrades, &mut shop_page, &mut shop_tab, &mut score, &mut money, &mut wave_start_score, &mut wave_start_money, &mut asteroid_mgr, &mut boss_mgr, &mut is_charging, &mut charge_time,);
                    menu_asteroids.items.clear();
                    menu_asteroids.particles.clear();
                    state = GameState::Playing;
                }
            }
            GameState::Playing => {
                let prev_pos = player_pos;

                if pressing_left {
                    player_angle -= stats.rotate_speed * delta;
                    player_pos += (vec2(player_angle.cos(), player_angle.sin())) * stats.speed * delta * 0.25;
                }
                if pressing_right {
                    player_angle += stats.rotate_speed * delta;
                    player_pos += (vec2(player_angle.cos(), player_angle.sin())) * stats.speed * delta * 0.25;
                }

                let forward = vec2(player_angle.cos(), player_angle.sin());

                if pressing_up {
                    player_pos += forward * stats.speed * delta;
                }
                if pressing_down {
                    player_pos -= forward * stats.speed * delta * 0.75;
                }

                colliders.resolve_walls(&mut player_pos, prev_pos, player_angle);

                if is_key_down(KeyCode::Space) {
                    is_charging = true;
                    charge_time = (charge_time + delta).min(max_charge_time);
                } else if is_charging {
                    let charge_ratio = charge_time / max_charge_time;
                    weapon_sys.fire(
                        player_pos,
                        player_angle,
                        player_size,
                        charge_ratio,
                        stats.bonus_max_damage,
                        stats.bonus_max_speed,
                        stats.bonus_piercing,
                        stats.bonus_bounce,
                    );
                    is_charging = false;
                    charge_time = 0.0;
                }

                // {
                //     let mut obs_refs: Vec<(u64, Vec2, &mut f32)> = asteroid_mgr.items.iter_mut().map(|o| (o.id, o.pos, &mut o.hp)).collect();
                //     weapon_sys.update(
                //         delta,
                //         WORLD_W,
                //         WORLD_H,
                //         asteroid_mgr.size,
                //         &colliders,
                //         &mut obs_refs,
                //         &mut |pts| add_points(&mut score, &mut money, pts),
                //     );
                // }

                // asteroid_mgr.prune_destroy();
                // asteroid_mgr.update_movement(delta, WORLD_W, WORLD_H);

                // if asteroid_mgr.items.is_empty(){
                //     add_points(&mut score, &mut money, 5);
                //     if asteroid_mgr.groups_spawned < asteroid_mgr.groups_per_wave{
                //         asteroid_mgr.spawn_group(WORLD_W);
                //     }else{
                //         weapon_sys.clear_active_shots();
                //         is_charging = false;
                //         charge_time = 0.0;
                //         shop_page = 0;
                //         shop_tab = 0;
                //         weapon_sys.inspecting_weapon = None;
                //         state = GameState::Shop;
                //     }
                // }

                {
                    let mut spawned_from_boss = Vec::new();
                    let a_size = asteroid_mgr.size;
                    let a_hp = asteroid_mgr.max_hp + ((asteroid_mgr.wave - 1).max(0) as f32);
                    if let Some(boss) = boss_mgr.active.as_mut() {
                        boss.update(delta, WORLD_W, WORLD_H, player_pos, a_size, a_hp, &mut asteroid_mgr.uuid, &mut spawned_from_boss,);
                    }
                    asteroid_mgr.items.extend(spawned_from_boss);

                    let mut obs_refs: Vec<(u64, Vec2, &mut f32)> = asteroid_mgr.items.iter_mut().map(|o| (o.id, o.pos, &mut o.hp)).collect();
                    if let Some(boss) = boss_mgr.active.as_mut() {
                        obs_refs.push((boss.id, boss.pos, &mut boss.hp));
                    }
                    weapon_sys.update(delta, WORLD_W, WORLD_H, asteroid_mgr.size, &colliders, &mut obs_refs, &mut |pts| add_points(&mut score, &mut money, pts),);                    
                }
                if boss_mgr.prune_if_defeated() {
                    add_points(&mut score, &mut money, 25);
                }
                asteroid_mgr.prune_destroy();
                asteroid_mgr.update_movement(delta, WORLD_W, WORLD_H);

                let boss_alive = boss_mgr.active.is_some();
                if asteroid_mgr.items.is_empty() && !boss_alive {
                    add_points(&mut score, &mut money, 5);
                    if !boss_mgr.boss_wave_cleared && asteroid_mgr.groups_spawned < asteroid_mgr.groups_per_wave {
                        asteroid_mgr.spawn_group(WORLD_W);
                    }else{
                        weapon_sys.clear_active_shots();
                        is_charging = false;
                        charge_time = 0.0;
                        shop_page = 0;
                        shop_tab = 0;
                        weapon_sys.inspecting_weapon = None;
                        state = GameState::Shop;
                    }
                }

                let obs_positions = asteroid_mgr.positions();
                let hit_obs = colliders.check_obstacle(player_pos, player_angle, &obs_positions, asteroid_mgr.size);
                let hit_boss = boss_mgr.active.as_ref().map_or(false, |b| b.check_player_hit(&colliders, player_pos, player_angle));
                if hit_obs || hit_boss {
                    weapon_sys.clear_active_shots();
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
                        weapon_sys.inspecting_weapon = None;
                    } else if right_tab.contains(mouse_pos){
                        shop_tab = 1;
                    }
                }
                if is_key_pressed(KeyCode::Q){
                    weapon_sys.cycle_owned(-1);
                }
                if is_key_pressed(KeyCode::E){
                    weapon_sys.cycle_owned(1);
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
                    if let Some(inspected_kind) = weapon_sys.inspecting_weapon {
                        if is_mouse_button_pressed(MouseButton::Left){
                            let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));
                            if let Some(entry) = weapon_sys.entries.iter().find(|e| e.kind == inspected_kind){
                                let row_step = 28.0;
                                let mut uy =  tab_y + 142.0;
                                let mut to_buy: Option<usize> = None;
                                for (u_idx, upg) in entry.upgrades.iter().enumerate() {
                                    let btn = Rect::new(cx + 150.0, uy - 16.0, 95.0, 22.0);
                                    if !upg.is_maxed() && btn.contains(mouse_pos){
                                        to_buy = Some(u_idx);
                                    }
                                    uy += row_step;
                                }
                                let back_y = (uy + 4.0).min(tab_y + box_h - 36.0);
                                let back_rect = Rect::new(cx - 245.0, back_y, 110.0, 28.0);
                                if back_rect.contains(mouse_pos){
                                    weapon_sys.inspecting_weapon = None;
                                }
                                if let Some(u_idx) = to_buy{
                                    weapon_sys.buy_weapon_upgrade(inspected_kind, u_idx, &mut money);
                                }
                            }
                            
                        }
                    } else {
                        if is_mouse_button_pressed(MouseButton::Left){
                            let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));
                            let mut wy = tab_y + 135.0;
                            for entry in &weapon_sys.entries {
                                let upg_btn = Rect::new(cx + 175.0, wy - 20.0, 72.0, 26.0);
                                if upg_btn.contains(mouse_pos){
                                    weapon_sys.inspecting_weapon = Some(entry.kind);
                                }
                                wy += 38.0;
                            }
                        }
                        let mut to_equip: Option<WeaponKind> = None;
                        for (idx, item) in weapon_sys.entries.iter().enumerate() {
                            let key = match idx {
                                0 => Some(KeyCode::Key1),
                                1 => Some(KeyCode::Key2),
                                2 => Some(KeyCode::Key3),
                                3 => Some(KeyCode::Key4),
                                4 => Some(KeyCode::Key5),
                                _ => None,
                            };
                            if let Some(k) = key {
                                if is_key_pressed(k) {
                                    to_equip = Some(item.kind);
                                }
                            }
                        }
                        if let Some(kind) = to_equip {
                            weapon_sys.buy_or_equip(kind, &mut money);
                        }
                    }
                }

                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::N) {
                    player_pos = vec2(WORLD_W / 2.0, WORLD_H - 60.0);
                    player_angle = -PI / 2.0;
                    asteroid_mgr.start_next_wave(WORLD_W);
                    if boss_mgr.on_wave_start(asteroid_mgr.wave, WORLD_W, &mut asteroid_mgr.uuid){
                        asteroid_mgr.items.clear();
                    }
                    wave_start_score = score;
                    wave_start_money = money;
                    state = GameState::Playing;
                }
            }
            
            GameState::GameOver => {
                is_charging = false;
                charge_time = 0.0;
                weapon_sys.clear_active_shots();

                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let menu_btn = Rect::new(cx - 110.0, cy + 45.0, 220.0, 42.0);

                if is_mouse_button_pressed(MouseButton::Left) && menu_btn.contains(vp.to_world_pos(vec2(mouse_position().0, mouse_position().1))){
                    reset_run(&mut player_pos, &mut player_angle, &mut stats, &mut weapon_sys, &mut upgrades, &mut shop_page, &mut shop_tab, &mut score, &mut money, &mut wave_start_score, &mut wave_start_money, &mut asteroid_mgr, &mut boss_mgr, &mut is_charging, &mut charge_time,);
                    state = GameState::StartMenu;
                }else if is_key_pressed(KeyCode::Space){
                    restart_wave(&mut player_pos, &mut player_angle, &mut score, &mut money, wave_start_score, wave_start_money, &mut asteroid_mgr, &mut boss_mgr, &mut weapon_sys, &mut is_charging, &mut charge_time,);
                    state = GameState::Playing;
                }
            }
            
            GameState::Paused => {
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let menu_btn = Rect::new(cx - 110.0, cy + 65.0, 220.0, 42.0);
                if is_mouse_button_pressed(MouseButton::Left) && menu_btn.contains(vp.to_world_pos(vec2(mouse_position().0, mouse_position().1))){
                    reset_run(&mut player_pos, &mut player_angle, &mut stats, &mut weapon_sys, &mut upgrades, &mut shop_page, &mut shop_tab, &mut score, &mut money, &mut wave_start_score, &mut wave_start_money, &mut asteroid_mgr, &mut boss_mgr, &mut is_charging, &mut charge_time,);
                    state = GameState::StartMenu;
                }
            }
        }

        clear_background(BLACK);
        starfield.update(delta);
        for star in &starfield.stars {
            vp.draw_rect(star.pos.x, star.pos.y, star.size, star.size, WHITE);
        }
        for flash in &starfield.flashes {
            vp.draw_circle_at(flash.pos, flash.radius, Color::new(1.0, 0.95, 0.75, flash.alpha * 0.55));
            vp.draw_circle_at(flash.pos, flash.radius * 0.45, Color::new(1.0, 1.0, 1.0, flash.alpha));
        }

        if state!= GameState::StartMenu{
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

            for laser in &weapon_sys.lasers {
                let alpha = (laser.life / laser.max_life).clamp(0.0, 1.0);
                for seg_pts in laser.points.windows(2){
                    let s = vp.to_screen_pos(seg_pts[0]);
                    let e = vp.to_screen_pos(seg_pts[1]);
                    draw_line(s.x, s.y, e.x, e.y, vp.s(laser.width), Color::new(1.0, 0.2, 0.2, alpha));
                    draw_line(s.x, s.y, e.x, e.y, vp.s(laser.width * 0.4), Color::new(1.0, 0.9, 0.7, alpha));
                }
            }

            for proj in &weapon_sys.projectiles {
                vp.draw_circle_at(proj.pos, proj.radius, YELLOW);
            }

            for obs in &asteroid_mgr.items {
                vp.draw_rect(obs.pos.x, obs.pos.y, asteroid_mgr.size.x, asteroid_mgr.size.y, BROWN);
            }

            if let Some(boss) = &boss_mgr.active {
                let boss_color = match boss.kind {
                    bosses::BossKind::TopBouncer => MAROON,
                    bosses::BossKind::Rusher => ORANGE,
                };
                vp.draw_rect(boss.pos.x, boss.pos.y, boss.size.x, boss.size.y, boss_color);
                vp.draw_rect_lines(boss.pos.x, boss.pos.y, boss.size.x, boss.size.y, 3.0, WHITE);

                let bar_w = WORLD_W * (2.0 / 3.0);
                let bar_h = 20.0;
                let bar_x = (WORLD_W - bar_w) * 0.5;
                let bar_y = 18.0;
                let hp_ratio = (boss.hp / boss.max_hp).clamp(0.0, 1.0);

                vp.draw_rect(bar_x, bar_y, bar_w, bar_h, Color::new(0.2, 0.05, 0.05, 0.9));
                vp.draw_rect(bar_x, bar_y, bar_w * hp_ratio, bar_h, RED);
                vp.draw_rect_lines(bar_x, bar_y, bar_w, bar_h, 2.5, WHITE);
                let boss_label = format!("{} ({:.0}/{:.0})", boss.kind.title(), boss.hp.max(0.0), boss.max_hp);
                let label_dims = vp.measure_text_world(&boss_label, 16.0);
                vp.draw_text_at(&boss_label, bar_x + (bar_w - label_dims.x) * 0.5, bar_y + 15.0, 16.0, WHITE);
            }

            vp.draw_text_at(&format!("Score: {}", score), 20.0, 30.0, 28.0, WHITE);
            vp.draw_text_at(&format!("Money: ${}", money), 20.0, 60.0, 28.0, GOLD);
            vp.draw_text_at(&format!("Weapon {} [Q/E]", weapon_sys.active.label()), 20.0, 90.0, 22.0, SKYBLUE);
            if state != Shop {
                vp.draw_text_at(&format!("Wave: {} (Group {}/{})", asteroid_mgr.wave, asteroid_mgr.groups_spawned, asteroid_mgr.groups_per_wave), 20.0, 120.0, 24.0, LIGHTGRAY,);
            }

            if is_charging && state == GameState::Playing {
                let charge_pct = ((charge_time / max_charge_time) * 100.0) as i32;
                vp.draw_text_at(&format!("Charge: {}%", charge_pct), 20.0, 160.0, 24.0, YELLOW,);
            }
        }

        match state {
            GameState::StartMenu => {
                for a in &menu_asteroids.items {
                    vp.draw_rect(a.pos.x, a.pos.y, a.size.x, a.size.y, BROWN);
                }
                for p in &menu_asteroids.particles {
                    let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
                    let c = Color::new(p.color.r, p.color.g, p.color.b, alpha);
                    vp.draw_rect(p.pos.x - p.size * 0.5, p.pos.y - p.size * 0.5, p.size, p.size, c);
                }
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));

                let title = "SPACE GAME";
                let title_dims = vp.measure_text_world(title, 56.0);
                vp.draw_text_at(title, cx - title_dims.x / 2.0, cy - 80.0, 56.0, SKYBLUE);

                let play_btn = Rect::new(cx - 110.0, cy + 10.0, 220.0, 54.0);
                vp.draw_rect(play_btn.x, play_btn.y, play_btn.w, play_btn.h, if play_btn.contains(mouse_pos){Color::new(0.15, 0.55, 0.25, 0.95)} else { Color::new(0.1, 0.35, 0.18, 0.9)},);
                vp.draw_rect_lines(play_btn.x, play_btn.y, play_btn.w, play_btn.h, 3.0, if play_btn.contains(mouse_pos) { GOLD } else { WHITE },);

                let play_txt = "PLAY";
                let play_dims = vp.measure_text_world(play_txt, 30.0);
                vp.draw_text_at(play_txt, play_btn.x + (play_btn.w - play_dims.x) * 0.5, play_btn.y + 37.0, 30.0, WHITE);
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
                let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));

                vp.draw_rect(cx - box_w / 2.0, cy - box_h / 2.0, box_w, box_h, Color::new(0.05, 0.05, 0.15, 0.92),);
                vp.draw_rect_lines(cx - box_w / 2.0, cy - box_h / 2.0, box_w, box_h, 3.0, WHITE,);

                vp.draw_rect(left_tab.x, left_tab.y, left_tab.w, left_tab.h, if shop_tab == 0 { Color::new(0.2, 0.35, 0.9, 0.95) } else { Color::new(0.1, 0.1, 0.2, 0.9)});
                vp.draw_rect(right_tab.x, right_tab.y, right_tab.w, right_tab.h, if shop_tab == 1 { Color::new(0.2, 0.35, 0.6, 0.95) } else { Color::new(0.1, 0.1, 0.2, 0.9) });
                vp.draw_rect_lines(left_tab.x, left_tab.y, left_tab.w, left_tab.h, 2.0, if left_tab.contains(mouse_pos) { GOLD } else { WHITE });
                vp.draw_rect_lines(right_tab.x, right_tab.y, right_tab.w, right_tab.h, 2.0, if right_tab.contains(mouse_pos) { GOLD} else { WHITE });
                
                vp.draw_text_at("UPGRADES", left_tab.x + 80.0, left_tab.y + 26.0, 22.0, WHITE);
                vp.draw_text_at("WEAPONS", right_tab.x + 88.0, right_tab.y + 26.0, 22.0, WHITE);

                let wave_title = format!("WAVE {} COMPLETE - UPGRADE SHOP", asteroid_mgr.wave);
                let title_dims = vp.measure_text_world(&wave_title, 24.0);
                vp.draw_text_at(&wave_title, cx - title_dims.x / 2.0, tab_y + 72.0, 24.0, GOLD);

                let sub_info = format!("Money: ${} | Active: {} [Q/E]", money, weapon_sys.active.label());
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

                    vp.draw_rect_lines(prev_rect.x, prev_rect.y, prev_rect.w, prev_rect.h, 2.0, if prev_rect.contains(mouse_pos) { GOLD } else { WHITE },);
                    vp.draw_text_at("<", prev_rect.x + 14.0, prev_rect.y + 24.0, 26.0, WHITE);

                    vp.draw_text_at(&format!("Page {}/{}", shop_page + 1, total_pages), cx - 50.0, arrow_y + 2.0, 22.0, LIGHTGRAY,);
                    vp.draw_rect_lines(next_rect.x, next_rect.y, next_rect.w, next_rect.h, 2.0, if next_rect.contains(mouse_pos) { GOLD } else { WHITE },);
                    vp.draw_text_at(">", next_rect.x + 14.0, next_rect.y + 24.0, 26.0, WHITE);
                } else if shop_tab == 1 {
                    if let Some(inspected_kind) = weapon_sys.inspecting_weapon {
                        if let Some(entry) = weapon_sys.entries.iter().find(|e| e.kind == inspected_kind){
                            vp.draw_text_at(&format!("{} UPGRADES", entry.name), cx - 245.0, tab_y + 120.0, 20.0, entry.color,);
                            let row_step = 28.0;
                            let mut uy = tab_y + 142.0;
                            for upg in &entry.upgrades{
                                let lvl_text = match upg.max_level {
                                    Some(max) => format!("Lv.{}/{}", upg.level, max),
                                    None => format!("Lv.{}", upg.level),
                                };
                                vp.draw_text_at(&format!("{} ({})", upg.name, lvl_text), cx - 245.0, uy, 17.0, upg.color,);
                                let btn = Rect::new(cx + 150.0, uy - 16.0, 95.0, 22.0);
                                let label = if upg.is_maxed() {
                                    "MAX".to_string()
                                } else {
                                    format!("${}", upg.cost)
                                };
                                vp.draw_rect_lines(btn.x, btn.y, btn.w, btn.h, 2.0, if upg.is_maxed(){GRAY} else if btn.contains(mouse_pos){GOLD}else{WHITE},);
                                vp.draw_text_at(&label, btn.x + 12.0, btn.y + 18.0, 18.0, if upg.is_maxed() { GRAY} else {GOLD},);
                                uy += row_step;
                            }
                            let back_y = (uy + 4.0).min(tab_y + box_h - 36.0);
                            let back_rect = Rect::new(cx - 245.0, back_y, 110.0, 28.0);
                            vp.draw_rect_lines(back_rect.x, back_rect.y, back_rect.w, back_rect.h, 2.0, if back_rect.contains(mouse_pos) {GOLD} else {WHITE},);
                            vp.draw_text_at("< BACK", back_rect.x + 14.0, back_rect.y + 19.0, 17.0, WHITE,);
                        }
                    }else{
                        let mut y = tab_y + 135.0;
                        for (idx, item) in weapon_sys.entries.iter().enumerate() {
                            let status = if weapon_sys.active == item.kind {
                                "[EQUIPPED]".to_string()
                            }else if item.owned {
                                "[OWNED]".to_string()
                            }else{
                                format!("${}", item.cost)
                            };
                            vp.draw_text_at(&format!("[{}] {} - {}", idx + 1, item.name, status), cx - 255.0, y, 18.0, item.color,);
                            let upg_btn = Rect::new(cx + 175.0, y - 20.0, 72.0, 26.0);
                            vp.draw_rect_lines(upg_btn.x, upg_btn.y, upg_btn.w, upg_btn.h, 2.0, if upg_btn.contains(mouse_pos) { GOLD} else {SKYBLUE},);
                            vp.draw_text_at("UPG >", upg_btn.x + 8.0, upg_btn.y + 18.0, 18.0, SKYBLUE);
                            y += 38.0;
                        }
                    }
                }

                let next_hint = "Press [ENTER] or [N] for Next Wave";
                let hint_dims = vp.measure_text_world(next_hint, 22.0);
                vp.draw_text_at(next_hint, cx - hint_dims.x / 2.0, cy + box_h - 18.0, 22.0, WHITE);                
            }
            GameState::GameOver => {
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));
                let game_over_text = "GAME OVER - Press SPACE to Retry Wave";
                let text_dims = vp.measure_text_world(game_over_text, 30.0);
                vp.draw_text_at(game_over_text, WORLD_W / 2.0 - text_dims.x / 2.0, WORLD_H / 2.0, 30.0, WHITE,);

                let menu_btn = Rect::new(cx - 110.0, cy + 45.0, 220.0, 42.0);
                vp.draw_rect(menu_btn.x, menu_btn.y, menu_btn.w, menu_btn.h, if menu_btn.contains(mouse_pos) { Color::new(0.2, 0.35, 0.6, 0.95) } else { Color::new(0.1, 0.1, 0.2, 0.9)},);
                vp.draw_rect_lines(menu_btn.x, menu_btn.y, menu_btn.w, menu_btn.h, 2.0, if menu_btn.contains(mouse_pos) { GOLD } else { WHITE },);
                let menu_text = "MAIN MENU";
                let menu_dims = vp.measure_text_world(menu_text, 22.0);
                vp.draw_text_at(menu_text, menu_btn.x + (menu_btn.w - menu_dims.x) * 0.5, menu_btn.y + 28.0, 22.0, WHITE,);
            }
            GameState::Playing => {}
            GameState::Paused => {
                let cx = WORLD_W / 2.0;
                let cy = WORLD_H / 2.0;
                let mouse_pos = vp.to_world_pos(vec2(mouse_position().0, mouse_position().1));
                vp.draw_rect(0.0, 0.0, WORLD_W, WORLD_H, Color::new(0.0, 0.0, 0.0, 0.55),);
                let pause_title = "Paused";
                let title_dims = vp.measure_text_world(pause_title, 40.0);
                vp.draw_text_at(pause_title, cx - title_dims.x / 2.0, cy - 20.0, 40.0, WHITE);
                let resume_hint = "Press ESC to Resume";
                let hint_dims = vp.measure_text_world(resume_hint, 26.0);
                vp.draw_text_at(resume_hint, cx - hint_dims.x / 2.0, cy + 25.0, 26.0, LIGHTGRAY,);

                let menu_btn = Rect::new(cx - 110.0, cy + 65.0, 220.0, 42.0);
                vp.draw_rect(menu_btn.x, menu_btn.y, menu_btn.w, menu_btn.h, if menu_btn.contains(mouse_pos){Color::new(0.2, 0.35, 0.6, 0.95)} else { Color::new(0.1, 0.1, 0.2, 0.9)},);
                vp.draw_rect_lines(menu_btn.x, menu_btn.y, menu_btn.w, menu_btn.h, 2.0, if menu_btn.contains(mouse_pos) { GOLD } else { WHITE },);
                let menu_text = "MAIN MENU";
                let menu_dims = vp.measure_text_world(menu_text, 22.0);
                vp.draw_text_at(menu_text, menu_btn.x + (menu_btn.w - menu_dims.x) * 0.5, menu_btn.y + 28.0, 22.0, WHITE,);
            }
        }
        next_frame().await;
    }
}
