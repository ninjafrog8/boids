use crate::boids::{Boid, Group};
use macroquad::color::{BLACK, BLUE, Color, WHITE};
use macroquad::math::Vec2;
use macroquad::rand;
use macroquad::window::{screen_height, screen_width};

#[derive(Debug, Copy, Clone)]
pub struct SimParams {
    pub(crate) num_boids: usize,
    pub protected_range: f32,
    pub avoid_factor: f32,
    pub visible_range: f32,
    pub matching_factor: f32,
    pub centering_factor: f32,
    pub min_speed: f32,
    pub max_speed: f32,
    pub turning_factor: f32,
    pub padding: f32,
    pub max_bias: f32,
    pub bias_increment: f32,
    pub bias_val: f32,
    pub left_group_proportion: f32,
    pub right_group_proportion: f32,
}

pub struct BoidSim {
    pub boids: Vec<Boid>,
    pub boid_radius: f32,
    pub boid_color: Color,
    pub background_color: Color,
}

// random screen coordinate
fn random_cord() -> Vec2 {
    Vec2::new(
        rand::gen_range(0.0, screen_width()),
        rand::gen_range(0.0, screen_height()),
    )
}

impl BoidSim {
    pub(crate) fn new(params: SimParams) -> Self {
        let boid_count: usize = params.num_boids;

        let mut boids = Vec::with_capacity(boid_count);

        let get_group = || {
            let val = rand::gen_range(0.0, 100.0);

            if val < params.left_group_proportion {
                return Group::LEFT;
            } else if val > 100.0 - params.right_group_proportion {
                return Group::RIGHT;
            } else {
                return Group::NONE;
            }
        };

        for _ in 0..boid_count {
            boids.push(Boid {
                pos: random_cord(),
                vel: Vec2::new(rand::gen_range(-1.0, 1.0), rand::gen_range(-1.0, 1.0)),
                group: get_group(),
            });
        }

        BoidSim {
            boids,

            boid_radius: 5.0,
            boid_color: BLUE,
            background_color: BLACK,
        }
    }
}
