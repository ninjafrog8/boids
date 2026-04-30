use crate::boids::{Boid, Group};
use crate::cohesion::cohesion;
use crate::separation::separation;
use crate::{
    alignment::alignment,
    boids_sim::{BoidSim, SimParams},
};
use macroquad::math::Vec2;
use macroquad::prelude::{screen_height, screen_width};

fn constrain_boid_to_window(boid: &mut Boid) {
    if boid.pos.x > screen_width() {
        boid.pos.x = screen_width();
    }
    if boid.pos.x < 0.0 {
        boid.pos.x = 0.0;
    }
    if boid.pos.y > screen_height() {
        boid.pos.y = screen_height();
    }
    if boid.pos.y < 0.0 {
        boid.pos.y = 0.0;
    }
}

pub fn process_sim(sim: &mut BoidSim, params: SimParams) {
    let boids_snapshot = sim.boids.clone();

    for (i, boid) in sim.boids.iter_mut().enumerate() {
        // boid.vel = boid.vel.normalize();

        boid.pos += boid.vel;

        constrain_boid_to_window(boid);

        let mut close = Vec2::default();
        let mut visible_vel_sum = Vec2::default();
        let mut visible_pos_sum = Vec2::default();
        let mut visible_boid_count = 0;

        for (j, other) in boids_snapshot.iter().enumerate() {
            if i == j {
                continue;
            }

            let d = (boid.pos - other.pos).length();
            if d < params.protected_range {
                close += boid.pos - other.pos;
            }

            if d < params.visible_range {
                visible_vel_sum += other.vel;
                visible_pos_sum += other.pos;
                visible_boid_count += 1;
            }
        }

        if boid.group == Group::LEFT {
            boid.vel.x = (1.0 - params.bias_val) * boid.vel.x + (params.bias_val)
        }

        if boid.group == Group::RIGHT {
            boid.vel.x = (1.0 - params.bias_val) * boid.vel.x + (params.bias_val * -1.0)
        }

        boid.vel += close * params.avoid_factor;

        if visible_boid_count > 0 {
            let vel_avg = visible_vel_sum / (visible_boid_count as f32);
            boid.vel += (vel_avg - boid.vel) * params.matching_factor;

            let pos_avg = visible_pos_sum / visible_boid_count as f32;
            boid.vel += (pos_avg - boid.pos) * params.centering_factor;
        }

        let padding = params.padding;

        let left_margin = padding;
        let right_margin = screen_width() - padding;
        let top_margin = padding;
        let bottom_margin = screen_height() - padding;

        if boid.pos.x < left_margin {
            boid.vel.x += params.turning_factor;
        }
        if boid.pos.x > right_margin {
            boid.vel.x -= params.turning_factor;
        }
        if boid.pos.y < top_margin {
            boid.vel.y += params.turning_factor;
        }
        if boid.pos.y > bottom_margin {
            boid.vel.y -= params.turning_factor;
        }

        if boid.vel.length() > params.max_speed {
            boid.vel = boid.vel.normalize() * params.max_speed;
        } else if boid.vel.length() < params.min_speed {
            boid.vel = boid.vel.normalize() * params.min_speed;
        }
    }

    separation(sim, params);
    alignment(sim, params);
    cohesion(sim, params);
}
