use macroquad::prelude::*;
use crate::asteroids::Asteroid;
use crate::collision::GameColliders;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BossKind {
    TopBouncer, 
    Rusher,
}

impl BossKind {
    pub fn title(self) -> &'static str {
        match self {
            BossKind::TopBouncer => "ORBITAL STRIKER",
            BossKind::Rusher => "CHARGER",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum RusherPhase {
    Aiming,
    Rushing,
    Recovering,
}

pub struct Boss {
    pub id: u64,
    pub kind: BossKind,
    pub pos: Vec2,
    pub size: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    volley_timer: f32,
    rusher_phase: RusherPhase,
    phase_timer: f32,
    trail_timer: f32,
}

impl Boss {
    pub fn spawn(kind: BossKind, wave: i32, world_w: f32, id: u64) -> Self {
        let size = match kind {
            BossKind::TopBouncer => vec2(110.0, 56.0),
            BossKind::Rusher => vec2(74.0, 74.0),
        };
        let max_hp = 60.0 + ((wave / 10).max(1) as f32 - 1.0) * 45.0;
        let pos = match kind {
            BossKind::TopBouncer => vec2(world_w * 0.5 - size.x * 0.5, 65.0),
            BossKind::Rusher => vec2(world_w * 0.5 - size.x * 0.5, 95.0),
        };
        let vel = match kind {
            BossKind::TopBouncer => vec2(260.0, 0.0),
            BossKind::Rusher => vec2(0.0, 0.0),
        };

        Self {id, kind, pos, size, vel, hp: max_hp, max_hp, volley_timer: 2.2, rusher_phase: RusherPhase::Aiming, phase_timer: 1.0, trail_timer: 0.0,}
    }

    pub fn update(
        &mut self, 
        delta: f32,
        world_w: f32,
        world_h: f32,
        player_pos: Vec2,
        asteroid_size: Vec2,
        asteroid_hp: f32,
        next_uuid: &mut u64,
        spawned_asteroids: &mut Vec<Asteroid>,
    ){
        match self.kind {
            BossKind::TopBouncer => {
                self.pos.x += self.vel.x * delta;
                if self.pos.x < 20.0 {
                    self.pos.x = 20.0;
                    self.vel.x = self.vel.x.abs();
                } else if self.pos.x + self.size.x > world_w - 20.0 {
                    self.pos.x = world_w - 20.0 - self.size.x;
                    self.vel.x = -self.vel.x.abs();
                }

                self.volley_timer -= delta;
                if self.volley_timer <= 0.0 {
                    self.volley_timer = 2.6;
                    let origin = self.pos + vec2(self.size.x * 0.5, self.size.y);
                    let to_player = (player_pos - origin).normalize_or_zero();
                    let base_angle = to_player.y.atan2(to_player.x);
                    for deg in [-22.0_f32, -11.0, 0.0, 11.0, 22.0]{
                        let rad = base_angle + deg.to_radians();
                        let dir = vec2(rad.cos(), rad.sin());
                        let a_pos = origin - asteroid_size * 0.5 + dir * 14.0;
                        spawned_asteroids.push(Asteroid{
                            id: *next_uuid,
                            pos: a_pos,
                            vel: dir * 310.0,
                            hp: asteroid_hp,
                            max_hp: asteroid_hp,
                        });
                        *next_uuid += 1;
                    }
                }
            }
            BossKind::Rusher => {
                self.phase_timer -= delta;
                match self.rusher_phase {
                    RusherPhase::Aiming => {
                        let center = self.pos + self.size * 0.5;
                        let to_player = (player_pos - center).normalize_or_zero();
                        self.pos += to_player * 110.0 * delta;
                        self.pos.x = self.pos.x.clamp(20.0, world_w - 20.0 - self.size.x);
                        self.pos.y = self.pos.y.clamp(55.0, world_h * 0.55);

                        if self.phase_timer <= 0.0 {
                            let rush_dir = (player_pos - (self.pos + self.size * 0.5)).normalize_or_zero();
                            self.vel = rush_dir * 540.0;
                            self.rusher_phase = RusherPhase::Rushing;
                            self.phase_timer = 0.85;
                            self.trail_timer = 0.0;
                        }
                    }
                    RusherPhase::Rushing => {
                        self.pos += self.vel * delta;
                        if self.pos.x < 20.0 {
                            self.pos.x = 20.0;
                            self.vel.x = self.vel.x.abs();
                        } else if self.pos.x + self.size.x > world_w - 20.0 {
                            self.pos.x = world_w - 20.0 - self.size.x;
                            self.vel.x = -self.vel.x.abs();
                        }
                        if self.pos.y < 55.0 {
                            self.pos.y = 55.0;
                            self.vel.y = self.vel.y.abs();
                        } else if self.pos.y + self.size.y > world_h - 40.0 {
                            self.pos.y = world_h - 20.0 - self.size.y;
                            self.vel.y = - self.vel.y.abs();
                        }

                        self.trail_timer -= delta;
                        if self.trail_timer <= 0.0{
                            self.trail_timer = 0.14;
                            let trail_pos = self.pos + self.size * 0.5 - asteroid_size * 0.5;
                            spawned_asteroids.push(Asteroid {
                                id: *next_uuid,
                                pos: trail_pos,
                                vel: - self.vel.normalize_or_zero() * 45.0,
                                hp: asteroid_hp,
                                max_hp: asteroid_hp,
                            });
                            *next_uuid += 1;
                        }

                        if self.phase_timer <= 0.0 {
                            self.vel = Vec2::ZERO;
                            self.rusher_phase = RusherPhase::Recovering;
                            self.phase_timer = 0.65;
                        }
                    }
                    RusherPhase::Recovering => {
                        if self.phase_timer <= 0.0 {
                            self.rusher_phase = RusherPhase::Aiming;
                            self.phase_timer = 1.0;
                        }
                    }
                }
            }
        }
    }

    pub fn check_player_hit(&self, colliders: &GameColliders, player_pos: Vec2, player_angle: f32) -> bool {
        colliders.check_obstacle(player_pos, player_angle, &[self.pos], self.size)
    }
}

pub struct BossManager {
    pub active: Option<Boss>,
    pub boss_wave_cleared: bool,
}

impl BossManager {
    pub fn new() -> Self {
        Self {
            active: None,
            boss_wave_cleared: false,
        }
    }

    pub fn reset(&mut self) {
        self.active = None;
        self.boss_wave_cleared = false;
    }

    pub fn on_wave_start(&mut self, wave: i32, world_w: f32, next_uuid: &mut u64) -> bool {
        self.active = None;
        self.boss_wave_cleared = false;
        if wave > 0 && wave % 10 == 0 {
            let kind = if rand::gen_range(0, 2) == 0 {
                BossKind::TopBouncer
            } else {
                BossKind::Rusher
            };
            self.active = Some(Boss::spawn(kind, wave, world_w, *next_uuid));
            *next_uuid += 1;
            true
        }else{
            false
        }
    }

    pub fn prune_if_defeated(&mut self) -> bool {
        if let Some(boss) = &self.active {
            if boss.hp <= 0.0 {
                self.active = None;
                self.boss_wave_cleared = true;
                return true;
            }
        }
        false
    }
}