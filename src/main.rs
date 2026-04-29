pub mod boids;
pub mod boids_sim;
pub mod draw;
pub mod process;

mod alignment;
mod cohesion;
mod separation;

use crate::boids_sim::{BoidSim, SimParams};
use crate::draw::draw_sim;
use crate::process::process_sim;
use macroquad::prelude::*;

#[macroquad::main("Boids Simulation")]
async fn main() {
    let params = SimParams {
        num_boids: 700,
        protected_range: 8.0,
        avoid_factor: 0.05,
        visible_range: 60.0,
        matching_factor: 0.05,
        centering_factor: 0.0005,
        min_speed: 3.0,
        max_speed: 6.0,
        turning_factor: 0.2,
        padding: 150.0,
    };

    let mut sim = BoidSim::new(params);

    loop {
        if is_quit_requested() || is_key_down(KeyCode::Escape) {
            break;
        }

        draw_sim(&sim, &params);

        process_sim(&mut sim, params);

        next_frame().await
    }
}
