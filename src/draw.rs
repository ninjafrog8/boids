use macroquad::{
    color::WHITE,
    shapes::{draw_poly, draw_rectangle, draw_rectangle_lines},
    window::{clear_background, screen_height, screen_width},
};

use crate::boids_sim::{BoidSim, SimParams};

pub fn draw_sim(sim: &BoidSim, params: &SimParams) {
    clear_background(sim.background_color);

    draw_rectangle_lines(
        params.padding,
        params.padding,
        screen_width() - (params.padding * 2.0),
        screen_height() - (params.padding * 2.0),
        1.0,
        WHITE,
    );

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
