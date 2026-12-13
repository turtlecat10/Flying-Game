use macroquad::prelude::*;
use crate::collision::GameColliders;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WeaponKind {
    ChargedShot,
    DualFire,
    Laser,
    AngledTriShot,
}

impl WeaponKind {
    pub fn label(self) -> &'static str {
        match self {
            WeaponKind::ChargedShot => "Charged Shot",
            WeaponKind::DualFire => "Dual Fire",
            WeaponKind::Laser => "Laser Beam",
            WeaponKind::AngledTriShot => "Angled Tri Shot",
        }
    }
}

pub struct Projectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub piercing: i32,
    pub bouncing: i32,
    pub radius: f32,
    pub hit_asteroids: Vec<u64>,
}

pub struct LaserBeam {
    pub start: Vec2,
    pub end: Vec2,
    pub dps: f32,
    pub life: f32,
    pub max_life: f32,
    pub width: f32,
}

pub struct WeaponUpgrade {
    pub name: &'static str,
    pub level: usize,
    pub max_level: Option<usize>,
    pub cost: i32,
    pub base_cost: i32,
    pub cost_step: i32,
    pub color: Color,
}

impl WeaponUpgrade {
    pub fn is_maxed(&self) ->  bool {
        self.max_level.map_or(false, |max| self.level >= max)
    }

    pub fn reset(&mut self){
        self.level = 0;
        self.cost = self.base_cost;
    }
}

pub struct WeaponEntry {
    pub kind: WeaponKind,
    pub name: &'static str,
    pub cost: i32,
    pub color: Color,
    pub owned: bool,
    pub upgrades: Vec<WeaponUpgrade>,
}

impl WeaponEntry {
    pub fn reset(&mut self, starts_owned: bool){
        self.owned = starts_owned;
        for upg in &mut self.upgrades {
            upg.reset();
        }
    }
}

pub struct WeaponSystem {
    pub entries: Vec<WeaponEntry>,
    pub active: WeaponKind,
    pub projectiles: Vec<Projectile>,
    pub lasers: Vec<LaserBeam>,
    pub inspecting_weapon: Option<WeaponKind>,
}

impl WeaponSystem {
    pub fn new() -> Self {
        Self {
            entries: Self::build_entries(),
            active: WeaponKind::ChargedShot,
            projectiles: Vec::new(),
            lasers: Vec::new(),
            inspecting_weapon: None,
        }
    }

    fn build_entries() -> Vec<WeaponEntry> {
        vec![
            WeaponEntry{
                kind: WeaponKind::ChargedShot,
                name: "Charged Shot",
                cost: 0,
                color: WHITE,
                owned: true,
                upgrades: vec![
                    WeaponUpgrade{
                        name: "Core Focus (+0.5 dmg)",
                        level: 0,
                        max_level: Some(5),
                        cost: 5,
                        base_cost: 5,
                        cost_step: 3,
                        color: YELLOW,
                    },
                ],
            },
            WeaponEntry{
                kind: WeaponKind::DualFire,
                name: "Dual Fire (2 parallel shots)",
                cost: 10,
                color: SKYBLUE,
                owned: false,
                upgrades: vec![
                    WeaponUpgrade {
                        name: "Stream Count (2 -> 3 -> 4)",
                        level: 0,
                        max_level: Some(2),
                        cost: 10,
                        base_cost: 10,
                        cost_step: 6,
                        color: GREEN,
                    },
                    WeaponUpgrade {
                        name: "Twin Velocity (+80 spd)",
                        level: 0,
                        max_level: Some(4),
                        cost: 6,
                        base_cost: 6,
                        cost_step: 4,
                        color: SKYBLUE,
                    },
                ],
            },
            WeaponEntry{
                kind: WeaponKind::Laser,
                name: "Laser",
                cost: 14,
                color: RED,
                owned: false,
                upgrades: vec![
                    WeaponUpgrade {
                        name: "Beam Duration (+0.14s)",
                        level: 0,
                        max_level: Some(4),
                        cost: 7,
                        base_cost: 7,
                        cost_step: 4,
                        color: GOLD,
                    },
                    WeaponUpgrade{
                        name: "Beam Thickness (+5px)",
                        level: 0,
                        max_level: Some(4),
                        cost: 7,
                        base_cost: 7,
                        cost_step: 4,
                        color: RED,
                    },
                    WeaponUpgrade {
                        name: "Continuous Damage (+1.2 DPS)",
                        level: 0,
                        max_level: None,
                        cost: 6,
                        base_cost: 6,
                        cost_step: 3,
                        color: SKYBLUE,
                    },
                ],
            },
            WeaponEntry {
                kind: WeaponKind::AngledTriShot,
                name: "Angled Tri Shot",
                cost: 12,
                color: GOLD,
                owned: false,
                upgrades:vec![
                    WeaponUpgrade {
                        name: "Volley Spread (3 -> 4 -> 5)",
                        level: 0,
                        max_level: Some(2),
                        cost: 11,
                        base_cost: 11,
                        cost_step: 6,
                        color:GOLD,
                    },
                    WeaponUpgrade {
                        name: "Damage (+0.4 dmg)",
                        level: 0,
                        max_level: Some(5),
                        cost: 6,
                        base_cost: 6,
                        cost_step: 3,
                        color: GREEN,
                    },
                ],
            },
        ]
    }

    pub fn reset(&mut self){
        self.entries = Self::build_entries();
        self.active = WeaponKind::ChargedShot;
        self.projectiles.clear();
        self.lasers.clear();
        self.inspecting_weapon = None;
    }

    pub fn clear_active_shots(&mut self){
        self.projectiles.clear();
        self.lasers.clear();
    }

    pub fn cycle_owned(&mut self, dir: isize){
        let owned: Vec<WeaponKind> = self.entries.iter().filter(|e| e.owned).map(|e| e.kind).collect();
        if owned.is_empty() { return; }
        let idx = owned.iter().position(|w| *w == self.active).unwrap_or(0) as isize;
        let len = owned.len() as isize;
        let next_idx = ((idx + dir).rem_euclid(len)) as usize;
        self.active = owned[next_idx];
    }

    pub fn buy_or_equip(&mut self, kind: WeaponKind, money: &mut i32){
        if let Some(entry) = self.entries.iter_mut().find(|e| e.kind == kind) {
            if entry.owned {
                self.active = kind;
            } else if *money >= entry.cost {
                *money -= entry.cost;
                entry.owned = true;
                self.active = kind;
            }
        }
    }

    pub fn buy_weapon_upgrade(&mut self, kind: WeaponKind, upgrade_idx: usize, money: &mut i32){
        if let Some(entry) = self.entries.iter_mut().find(|e| e.kind == kind){
            if let Some(upg) = entry.upgrades.get_mut(upgrade_idx){
                if !upg.is_maxed() && *money >= upg.cost {
                    *money -= upg.cost;
                    upg.level += 1;
                    upg.cost += upg.cost_step;
                }
            }
        }
    }

    fn upgrade_level(&self, kind: WeaponKind, upg_idx: usize) -> usize {
        self.entries.iter().find(|e| e.kind == kind).and_then(|e| e.upgrades.get(upg_idx)).map_or(0, |u| u.level)
    }

    pub fn fire(& mut self, player_pos: Vec2, player_angle: f32, player_size: Vec2, charge_ratio: f32, bonus_max_damage: f32, bonus_max_speed: f32, bonus_piercing: i32, bonus_bounce: i32,){
        let forward = vec2(player_angle.cos(), player_angle.sin());
        let right = vec2(forward.y, - forward.x);
        let muzzle_pos = player_pos + forward * (player_size.x / 2.0 + 10.0);

        let base_speed = 450.0 + charge_ratio * (650.0 + bonus_max_speed);
        let base_damage = 1.0 + charge_ratio * (3.0 + bonus_max_damage);
        let piercing = 1 + bonus_piercing;
        let bounce = bonus_bounce;
        let radius = 5.0 + charge_ratio * 6.0;

        match self.active {
            WeaponKind::ChargedShot => {
                let focus_bonus = self.upgrade_level(WeaponKind::ChargedShot, 0) as f32 * 0.5;
                self.projectiles.push(Projectile {
                    pos: muzzle_pos,
                    vel: forward * base_speed,
                    damage: base_damage + focus_bonus,
                    piercing,
                    bouncing: bounce,
                    radius,
                    hit_asteroids: Vec::new(),
                });
            }
            WeaponKind::DualFire => {
                let stream_lvl = self.upgrade_level(WeaponKind::DualFire, 0);
                let speed_lvl = self.upgrade_level(WeaponKind::DualFire, 1);
                let count = match stream_lvl {
                    0 => 2,
                    1 => 3,
                    _ => 4,
                };
                let speed = base_speed + (speed_lvl as f32) * 80.0;
                let spacing = 11.0;
                let start_offset = -((count - 1) as f32) * 0.5 * spacing;
                for i in 0..count {
                    let lateral = start_offset + i as f32 * spacing;
                    self.projectiles.push(Projectile {
                        pos: muzzle_pos + right * lateral,
                        vel: forward * speed,
                        damage: base_damage * 0.72,
                        piercing,
                        bouncing: bounce,
                        radius: (radius * 0.85).max(4.0),
                        hit_asteroids: Vec::new(),
                    });
                }
            }
            WeaponKind::Laser => {
                let dur_lvl = self.upgrade_level(WeaponKind::Laser, 0) as f32;
                let thick_lvl = self.upgrade_level(WeaponKind::Laser, 1) as f32;
                let flux_lvl = self.upgrade_level(WeaponKind::Laser, 2) as f32;

                let max_life = 0.35 + dur_lvl * 0.14;
                let width = 7.0 + charge_ratio * 6.0 + thick_lvl * 5.0;
                let dps = 2.2 + charge_ratio * 3.5 + flux_lvl * 1.2 + bonus_max_damage * 0.3;

                self.lasers.push(LaserBeam {
                    start: muzzle_pos,
                    end: muzzle_pos + forward * 1800.0,
                    dps,
                    life: max_life,
                    max_life,
                    width,
                });
            }
            WeaponKind::AngledTriShot => {
                let spread_lvl = self.upgrade_level(WeaponKind::AngledTriShot, 0);
                let dmg_lvl  =self.upgrade_level(WeaponKind::AngledTriShot, 1) as f32;
                let step_deg = 18.0_f32;

                let angles_deg: Vec<f32> = match spread_lvl {
                    0 => vec![-step_deg, 0.0, step_deg],
                    1 => vec![-1.5 * step_deg, -0.5 * step_deg, 0.5 * step_deg, 1.5 * step_deg],
                    _ => vec![-2.0 * step_deg, -step_deg, 0.0, step_deg, 2.0 * step_deg],
                };

                for deg in angles_deg {
                    let rad = player_angle + deg.to_radians();
                    let dir = vec2(rad.cos(), rad.sin());
                    self.projectiles.push(Projectile {
                        pos: muzzle_pos,
                        vel: dir * base_speed,
                        damage: base_damage * 0.68 + dmg_lvl * 0.4,
                        piercing,
                        bouncing: bounce,
                        radius: (radius * 0.85).max(4.0),
                        hit_asteroids: Vec::new(),
                    });
                }
            }
        }
    }

    pub fn update<F>(& mut self, delta: f32, world_w: f32, world_h: f32, obstacle_size: Vec2, colliders: &GameColliders, asteroids: &mut Vec<(u64, Vec2, &mut f32)>, on_destroy: &mut F,) where F: FnMut(i32),{
        for proj in self.projectiles.iter_mut() {
            proj.pos += proj.vel * delta;
            if proj.bouncing > 0 {
                if proj.pos.x < 0.0 || proj.pos.x + proj.radius > world_w {
                    proj.bouncing -= 1;
                    proj.pos.x = proj.pos.x.clamp(0.0, world_w - proj.radius);
                    proj.vel.x *= -1.0;
                }
                if proj.bouncing > 0 && (proj.pos.y < 0.0 || proj.pos.y + proj.radius > world_h){
                    proj.bouncing -= 1;
                    proj.pos.y = proj.pos.y.clamp(0.0, world_h - proj.radius);
                    proj.vel.y *= -1.0;
                }
            }
            for (id, obs_pos, obs_hp) in asteroids.iter_mut() {
                if **obs_hp <= 0.0 { continue;}
                let is_hitting = colliders.check_projectile_hit(proj.pos, proj.radius, *obs_pos, obstacle_size);
                let already_hit = proj.hit_asteroids.contains(id);
                if is_hitting && !already_hit {
                    proj.hit_asteroids.push(*id);
                    **obs_hp -= proj.damage;
                    proj.piercing -= 1;
                    if **obs_hp <= 0.0 {
                        on_destroy(1);
                    }
                    if proj.piercing <= 0 {break;}
                } else if already_hit && !is_hitting {
                    if let Some(idx) = proj.hit_asteroids.iter().position(|h| h == id){
                        proj.hit_asteroids.swap_remove(idx);
                    }
                }
            }
        }
        
        self.projectiles.retain(|p| {p.piercing >= 1 && p.pos.x > -50.0 && p.pos.x < world_w + 50.0 && p.pos.y > -50.0 && p.pos.y < world_h + 50.0});

        for laser in self.lasers.iter_mut() {
            laser.life -= delta;
            let tick_damage = laser.dps * delta;
            let seg = laser.end - laser.start;
            let seg_len_sq = seg.length_squared().max(0.0001);

            for(_id, obs_pos, obs_hp) in asteroids.iter_mut() {
                if **obs_hp <= 0.0 {continue;}
                let obs_center = *obs_pos + obstacle_size * 0.5;
                let obs_radius = (obstacle_size.x.max(obstacle_size.y) * 0.5) + laser.width * 0.5;
                let t = ((obs_center - laser.start).dot(seg) / seg_len_sq).clamp(0.0, 1.0);
                let closest = laser.start + seg * t;
                if closest.distance(obs_center) <= obs_radius {
                    **obs_hp -= tick_damage;
                    if **obs_hp <= 0.0 {
                        on_destroy(1);
                    }
                }
            }
        }
        self.lasers.retain(|l| l.life > 0.0);
    }
}