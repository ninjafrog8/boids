pub mod boids;
pub mod boids_sim;

use macroquad::prelude::*;
use crate::boids_sim::{process_sim, BoidSim};

#[macroquad::main("Boids Simulation")]
async fn main() {
    let mut sim = BoidSim::new();
    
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
        
        process_sim(&mut sim);
        
        next_frame().await
    }
}
