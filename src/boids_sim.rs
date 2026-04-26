use crate::boids;
use macroquad::color::{Color, BLACK, WHITE};
use macroquad::math::Vec2;
use macroquad::window::{screen_height, screen_width};
use crate::boids::Boid;

pub struct BoidSim {
    pub boids: Vec<boids::Boid>,
    pub boid_radius: f32,
    pub boid_color: Color,
    pub background_color: Color,
    pub boid_speed: f32,

}

impl BoidSim {
    pub(crate) fn new() -> Self {

        BoidSim {
            boids: [Boid {
                pos: Vec2::new(screen_width() / 2.0, screen_height() / 2.0),
                dir: Vec2::new(1.0, 0.0),
            }].to_vec(),

            boid_radius: 10.0,
            boid_color: WHITE,
            background_color: BLACK,
            boid_speed: 2.0,
        }

    }
}
pub fn process_sim(sim: &mut BoidSim) {

    for boid in &mut sim.boids {

        boid.pos.x += boid.dir.x * sim.boid_speed;

        if boid.pos.x > screen_width() {
            boid.pos.x = 0.0;
        }

    }

}

