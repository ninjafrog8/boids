use crate::boids;
use macroquad::color::{Color, BLACK, WHITE};
use macroquad::math::Vec2;
use macroquad::rand;
use macroquad::rand::rand;
use macroquad::window::{screen_height, screen_width};
use crate::boids::Boid;


#[derive(Debug, Copy, Clone)]
pub struct SimParams {
    pub(crate) num_boids: usize,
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
                vel: Vec2::new(1.0, 0.0),
            });
        }

        BoidSim {
            boids,

            boid_radius: 10.0,
            boid_color: WHITE,
            background_color: BLACK,
        }

    }
}
pub fn process_sim(sim: &mut BoidSim, params: SimParams) {
    let border: f32 = sim.boid_radius;

    for boid in &mut sim.boids {

        boid.vel = boid.vel.normalize();

        boid.pos.x += boid.vel.x;
        boid.pos.y += boid.vel.y;

        if boid.pos.x > screen_width() + border {
            boid.pos.x = -border;
        }
        if boid.pos.x + border < 0.0 {
            boid.pos.x = screen_width() + border;
        }
        if boid.pos.y > screen_height() + border {
            boid.pos.y = -border;
        }
        if boid.pos.y + border < 0.0 {
            boid.pos.y = screen_height() + border;
        }

    }

}

