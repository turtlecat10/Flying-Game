use macroquad::prelude::*;
use std::fmt;

#[derive(Clone, PartialEq)]
pub struct Asteroid {
    pub id: u64,
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub max_hp: f32,
}

pub struct AsteroidManager {
    pub items: Vec<Asteroid>,
    pub size: Vec2,
    pub max_hp: f32,
    pub uuid: u64,
    pub wave: i32,
    pub groups_per_wave: i32,
    pub groups_spawned: i32,
    pub when_bouncing: i32,
    pub distance_bouncing: i32,
}

impl AsteroidManager {
    pub fn new(size: Vec2, max_hp: f32, world_w: f32) -> Self {
        let mut mgr = Self{
            items: Vec::new(),
            size,
            max_hp,
            uuid: 0,
            wave: 1,
            groups_per_wave: 3,
            groups_spawned: 0,
            when_bouncing: 0,
            distance_bouncing: 5,
        };
        mgr.spawn_group(world_w);
        mgr
    }

    pub fn reset(&mut self, world_w: f32){
        self.items.clear();
        self.uuid = 0;
        self.wave = 1;
        self.groups_per_wave = 3;
        self.groups_spawned = 0;
        self.spawn_group(world_w);
    }

    pub fn start_next_wave(&mut self, world_w: f32){
        self.wave += 1;
        self.groups_per_wave = (self.groups_per_wave + 1).min(10);
        self.groups_spawned = 0;
        self.spawn_group(world_w);
    }

    pub fn is_bouncing_wave(&self) -> bool {
        self.wave % self.distance_bouncing == self.when_bouncing
    }

    pub fn spawn_group(&mut self, world_w: f32){
        let wave_bonus = (self.wave - 1).max(0);
        let min_count = (3 + wave_bonus / 2).min(10);
        let max_count = (7 + wave_bonus).min(16);
        let count = rand::gen_range(min_count, max_count + 1);
        let current_hp = self.max_hp + (wave_bonus as f32) * 1.0;

        for _ in 0..count{
            let random_x = rand::gen_range(40.0, (world_w - 40.0 - self.size.x).max(41.0));
            let mut random_y = rand::gen_range(-180.0, -40.0);
            let mut random_speed_y: f32 = rand::gen_range(250.0, 350.0);
            let mut random_speed_x: f32 = 0.0;
            if self.is_bouncing_wave() {
                random_y = rand::gen_range(0.0, 100.0);
                random_speed_x = rand::gen_range(-350.0, 350.0);
                random_speed_y = rand::gen_range(-350.0, 350.0);
            }
            self.items.push(Asteroid{
                id: self.uuid,
                pos: vec2(random_x, random_y),
                vel: vec2(random_speed_x, random_speed_y),
                hp: current_hp,
                max_hp: current_hp,
            });
            self.uuid += 1;
        }
        self.groups_spawned += 1;
    }

    fn bounce_one(obs: &mut Asteroid, obs_size: Vec2, world_w: f32, world_h: f32, delta: f32){
        obs.pos += obs.vel * delta;
        if obs.pos.x < 0.0 || obs.pos.x + obs_size.x > world_w {
            if obs.pos.x < 0.0 {
                obs.pos.x = obs.pos.x * -1.0;
            } else {
                obs.pos.x = world_w - (obs.pos.x + obs_size.x - world_w);
            }
            obs.vel.x = obs.vel.x * -1.0;
        }
        if obs.pos.y < 0.0 || obs.pos.y + obs_size.y > world_h {
            if obs.pos.y < 0.0 {
                obs.pos.y = obs.pos.y * -1.0;
            } else {
                obs.pos.y = world_h - (obs.pos.y + obs_size.y - world_h);
            }
            obs.vel.y = obs.vel.y * -1.0;
        }
    }

    pub fn update_movement(&mut self, delta: f32, world_w: f32, world_h: f32){
        let bouncing = self.is_bouncing_wave();
        let obs_size = self.size;
        for obs in self.items.iter_mut() {
            if bouncing {
                Self::bounce_one(obs, obs_size, world_w, world_h, delta);
            }else{
                obs.pos.y += obs.vel.y * delta;
            }
        }
        self.items.retain(|obs| obs.pos.y < world_h + 50.0);
    }

    pub fn prune_destroy(&mut self){
        self.items.retain(|obs| obs.hp > 0.0);
    }

    pub fn positions(&self) -> Vec<Vec2> {
        self.items.iter().map(|o| o.pos).collect()
    }
}