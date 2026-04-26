use macroquad::math::Vec2;
use macroquad::prelude::{screen_height, screen_width};
use crate::alignment::alignment;
use crate::boids_sim::{BoidSim, SimParams};
use crate::cohesion::cohesion;
use crate::separation::separation;

pub fn process_sim(sim: &mut BoidSim, params: SimParams) {
    let border: f32 = sim.boid_radius;

    let boids_snapshot = sim.boids.clone();


    for (i, boid) in sim.boids.iter_mut().enumerate() {

        // boid.vel = boid.vel.normalize();

        boid.pos += boid.vel;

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

        let mut close = Vec2::default();

        for (j, other) in boids_snapshot.iter().enumerate() {
            if i == j {
                continue;
            }

            let d = (boid.pos - other.pos).length();
            
            if d < params.protected_range {
                close += other.pos;
            }

        }

        boid.vel += close * params.avoid_factor;


    }

    separation(sim, params);
    alignment(sim, params);
    cohesion(sim, params);

}