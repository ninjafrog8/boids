use macroquad::prelude::{screen_height, screen_width};
use crate::alignment::alignment;
use crate::boids_sim::{BoidSim, SimParams};
use crate::cohesion::cohesion;
use crate::separation::separation;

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

    separation(sim, params);
    alignment(sim, params);
    cohesion(sim, params);

}