use macroquad::{shapes::draw_poly, window::clear_background};

use crate::boids_sim::BoidSim;

pub fn draw_sim(sim: &BoidSim) {
    clear_background(sim.background_color);

    for boid in &sim.boids {
        let rot = boid.vel.to_angle().to_degrees();

        draw_poly(
            boid.pos.x,
            boid.pos.y,
            3,
            sim.boid_radius,
            rot,
            sim.boid_color,
        );
    }
}
