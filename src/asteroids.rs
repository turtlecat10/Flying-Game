use macroquad::prelude::*;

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
            if bouncing || obs.vel.x.abs() > 0.1 {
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

pub struct MenuAsteroid {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
}

pub struct MenuParticle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
}

pub struct MenuAsteroidSpawner {
    pub items: Vec<MenuAsteroid>,
    pub particles: Vec<MenuParticle>,
    pub timer: f32,
    pub interval: f32,
    pub obs_size: Vec2,
}

impl MenuAsteroidSpawner {
    pub fn new(obs_size: Vec2) -> Self {
        Self {
            items: Vec::new(),
            particles: Vec::new(),
            timer: 0.5,
            interval: 3.0,
            obs_size,
        }
    }

    pub fn try_click_destroy(&mut self, world_click: Vec2) -> bool {
        if let Some(idx) = self.items.iter().position(|a| {
            Rect::new(a.pos.x, a.pos.y, a.size.x, a.size.y).contains(world_click)
        }) {
            let hit = self.items.swap_remove(idx);
            let center = hit.pos + hit.size * 0.5;
            let count = rand::gen_range(10, 17);
            for _ in 0..count {
                let angle = rand::gen_range(0.0, std::f32::consts::TAU);
                let speed = rand::gen_range(70.0, 260.0);
                let max_life = rand::gen_range(0.25, 0.55);
                let color = match rand::gen_range(0,4){
                    0 => BROWN,
                    1 => ORANGE,
                    2 => RED,
                    _ => GOLD,
                };
                self.particles.push(MenuParticle {
                    pos: center,
                    vel: vec2(angle.cos(), angle.sin()) * speed,
                    size: rand::gen_range(3.0, 7.0),
                    life: max_life,
                    max_life,
                    color,
                });
            }
            true
        }else{
            false
        }
    }

    pub fn update(&mut self, delta: f32, world_w: f32, world_h: f32){
        self.timer -= delta;
        if self.timer <= 0.0 {
            self.timer = self.interval;
            let count = rand::gen_range(2, 4);
            for _ in 0..count {
                let from_left = rand::gen_range(0, 2) == 0;
                let speed = rand::gen_range(160.0, 280.0);
                let y = rand::gen_range(40.0, (world_h - 40.0 - self.obs_size.y).max(60.0));
                let vy = rand::gen_range(-35.0, 35.0);
                let (x, vx) = if from_left {
                    (-self.obs_size.x - 10.0, speed)
                } else {
                    (world_w + 10.0, -speed)
                };
                self.items.push(MenuAsteroid {
                    pos: vec2(x, y),
                    vel: vec2(vx, vy),
                    size: self.obs_size,
                });
            }
        }

        for a in self.items.iter_mut() {
            a.pos += a.vel * delta;
        }

        self.items.retain(|a| {
            if a.vel.x >= 0.0 {
                a.pos.x < world_w + 60.0
            } else {
                a.pos.x + a.size.x > -60.0
            }
        });

        for p in self.particles.iter_mut() {
            p.pos += p.vel * delta;
            p.vel *= (1.0 - 3.5 * delta).max(0.0);
            p.life -= delta;
        }
        self.particles.retain(|p| p.life > 0.0);
    }
}

pub struct Star {
    pub pos: Vec2,
    pub speed_y: f32,
    pub size: f32,
    pub flash_timer: f32,
}

pub struct StarFlash {
    pub pos: Vec2,
    pub radius: f32,
    pub max_radius: f32,
    pub alpha: f32,
    pub life: f32,
    pub max_life: f32,
}

pub struct Starfield {
    pub stars: Vec<Star>,
    pub flashes: Vec<StarFlash>,
    pub world_w: f32,
    pub world_h: f32,
}

impl Starfield {
    pub fn new(count: usize, world_w: f32, world_h: f32) -> Self {
        let mut stars = Vec::with_capacity(count);
        for _ in 0..count {
            stars.push(Star {
                pos: vec2(rand::gen_range(0.0, world_w), rand::gen_range(0.0, world_h),),
                speed_y: rand::gen_range(45.0, 175.0),
                size: rand::gen_range(1.5, 3.2),
                flash_timer: rand::gen_range(0.0, 1.0),
            });
        }
        Self {
            stars,
            flashes: Vec::new(),
            world_w,
            world_h,
        }
    }

    pub fn update(&mut self, delta: f32){
        let min_x = self.world_w * 0.25;
        let max_x = self.world_w * 0.75;
        let min_y = self.world_h * 0.25;
        let max_y = self.world_h * 0.75;

        for star in self.stars.iter_mut() {
            star.pos.y += star.speed_y * delta;
            if star.pos.y > self.world_h {
                star.pos.x = rand::gen_range(0.0, self.world_w);
                star.pos.y = rand::gen_range(-20.0, -2.0);
                star.speed_y = rand::gen_range(45.0, 17.0);
            }

            star.flash_timer -= delta;

            if star.flash_timer <= 0.0 {
                star.flash_timer += 1.0;
                if star.flash_timer < 0.0 {
                    star.flash_timer = rand::gen_range(0.0, 1.0);
                }

                let in_middle_half = star.pos.x >= min_x && star.pos.x <= max_x && star.pos.y >= min_y && star.pos.y <= max_y;

                if in_middle_half && rand::gen_range(0, 1000) == 0 {
                    let max_life = 1.5;
                    let max_radius = 30.0;
                    self.flashes.push(StarFlash {
                        pos: star.pos,
                        radius: 2.0,
                        max_radius,
                        alpha: 0.08,
                        life: max_life,
                        max_life,
                    });
                    star.pos.x = rand::gen_range(0.0, self.world_w);
                    star.pos.y = rand::gen_range(-20.0, -20.0);
                    star.speed_y = rand::gen_range(45.0, 17.0);
                }
            }
        }

        for flash in self.flashes.iter_mut() {
            flash.life -= delta;
            let progress = (1.0 - (flash.life / flash.max_life)).clamp(0.0, 1.0);
            let envelope = 1.0 - (2.0 * progress - 1.0).powi(2);
            flash.radius = 2.0 + (flash.max_radius - 2.0) * envelope;
            flash.alpha = 0.08 + 0.87 * envelope;
        }
        self.flashes.retain(|flash| flash.life > 0.0);
    }
}