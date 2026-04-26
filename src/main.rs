pub mod boids;
pub mod boids_sim;
pub mod process;
mod separation;
mod alignment;
mod cohesion;

use macroquad::prelude::*;
use crate::boids_sim::{BoidSim, SimParams};
use crate::process::process_sim;

#[macroquad::main("Boids Simulation")]
async fn main() {

    let params = SimParams {
        num_boids: 700,
        protected_range: 12.0,
        avoid_factor: 0.1,
        visible_range: 100.0,
        matching_factor: 0.05,
        centering_factor: 0.005,
        min_speed: 3.0,
        max_speed: 6.0,
        turning_factor: 0.8,
    };

    let mut sim = BoidSim::new(params);
    
    loop {
        clear_background(sim.background_color);

        if is_quit_requested() || is_key_down(KeyCode::Escape) {
            break;
        }
        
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
        
        process_sim(&mut sim, params);
        
        next_frame().await
    }
}
