use crate::boids;
use macroquad::color::{Color, BLACK, BLUE, WHITE};
use macroquad::math::Vec2;
use macroquad::rand;
use macroquad::rand::rand;
use macroquad::window::{screen_height, screen_width};
use crate::boids::Boid;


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

        for _ in 0..boid_count {
            boids.push(Boid {
                pos: random_cord(),
                vel: Vec2::new(rand::gen_range(-1.0, 1.0), rand::gen_range(-1.0, 1.0)),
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


