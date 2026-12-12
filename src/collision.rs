use macroquad::prelude::*;
use parry2d::math::Isometry;
use parry2d::query::intersection_test;
use parry2d::shape::Cuboid;
use parry2d::na::Vector2;

pub struct GameColliders {
    pub player_shape: Cuboid,
    pub left_wall: Cuboid,
    pub right_wall: Cuboid,
    pub top_wall: Cuboid,
    pub bottom_wall: Cuboid,
    pub left_wall_pos: Isometry<f32>,
    pub right_wall_pos: Isometry<f32>,
    pub top_wall_pos: Isometry<f32>,
    pub bottom_wall_pos: Isometry<f32>,
}

impl GameColliders {
    pub fn new(world_width: f32, world_height: f32, player_half_size: Vec2) -> Self {
        let wall_thickness = 20.0;
        Self {
            player_shape: Cuboid::new(Vector2::new(player_half_size.x, player_half_size.y)),
            left_wall: Cuboid::new(Vector2::new(wall_thickness / 2.0, world_height / 2.0)),
            right_wall: Cuboid::new(Vector2::new(wall_thickness / 2.0, world_height / 2.0)),
            top_wall: Cuboid::new(Vector2::new(world_width / 2.0, wall_thickness / 2.0)),
            bottom_wall: Cuboid::new(Vector2::new(world_width / 2.0, wall_thickness / 2.0)),
            left_wall_pos: Isometry::new(Vector2::new(-wall_thickness / 2.0, world_height / 2.0), 0.0),
            right_wall_pos: Isometry::new(Vector2::new(world_width + wall_thickness / 2.0, world_height / 2.0), 0.0),
            top_wall_pos: Isometry::new(Vector2::new(world_width / 2.0, -wall_thickness / 2.0), 0.0),
            bottom_wall_pos: Isometry::new(Vector2::new(world_width / 2.0, world_height + wall_thickness / 2.0), 0.0),
        }
    }

    pub fn check_obstacle(&self, player_pos: Vec2, player_angle: f32, obstacles: &[Vec2], obstacle_size: Vec2) -> bool {
        let player_pose = Isometry::new(Vector2::new(player_pos.x, player_pos.y), player_angle);
        let obstacle_shape = Cuboid::new(Vector2::new(obstacle_size.x / 2.0, obstacle_size.y / 2.0));

        for obs_pos in obstacles {
            let obstacle_center = *obs_pos + obstacle_size / 2.0;
            let obstacle_pose = Isometry::new(Vector2::new(obstacle_center.x, obstacle_center.y), 0.0);

            if intersection_test(&player_pose, &self.player_shape, &obstacle_pose, &obstacle_shape).unwrap(){
                return true;
            }
        }
        return false;
    }

    pub fn check_projectile_hit(&self, proj_pos: Vec2, proj_radius: f32, obs_pos: Vec2, obstacle_size: Vec2,) -> bool {
        let proj_pose = parry2d::math::Isometry::new(Vector2::new(proj_pos.x, proj_pos.y), 0.0);
        let proj_shape = Cuboid::new(Vector2::new(proj_radius, proj_radius));

        let obstacle_center = obs_pos + obstacle_size / 2.0;
        let obstacle_pose = parry2d::math::Isometry::new(Vector2::new(obstacle_center.x, obstacle_center.y), 0.0);
        let obstacle_shape = Cuboid::new(Vector2::new(obstacle_size.x / 2.0, obstacle_size.y / 2.0));
        intersection_test(&proj_pose, &proj_shape, &obstacle_pose, &obstacle_shape).unwrap()
    }

    pub fn resolve_walls(&self, player_pos: &mut Vec2, prev_pos: Vec2, player_angle: f32){
        let player_pose = Isometry::new(Vector2::new(player_pos.x, player_pos.y), player_angle);

        if(intersection_test(&player_pose, &self.player_shape, &self.left_wall_pos, &self.left_wall)).unwrap(){
            if(player_pos.x - prev_pos.x) < 0.0 {
                player_pos.x = prev_pos.x;
            }
        }
        if(intersection_test(&player_pose, &self.player_shape, &self.right_wall_pos, &self.right_wall)).unwrap(){
            if(player_pos.x - prev_pos.x) > 0.0 {
                player_pos.x = prev_pos.x;
            }
        }
        if(intersection_test(&player_pose, &self.player_shape, &self.top_wall_pos, &self.top_wall)).unwrap(){
            if(player_pos.y - prev_pos.y) < 0.0{
                player_pos.y = prev_pos.y;
            }
        }
        if(intersection_test(&player_pose, &self.player_shape, &self.bottom_wall_pos, &self.bottom_wall)).unwrap(){
            if(player_pos.y - prev_pos.y) > 0.0{
                player_pos.y = prev_pos.y;
            }
        }
    }
}