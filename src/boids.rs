use macroquad::math::Vec2;

#[derive(Copy, Clone, PartialEq)]
pub enum Group {
    NONE,
    LEFT,
    RIGHT,
}

#[derive(Copy, Clone)]
pub struct Boid {
    pub pos: Vec2,
    pub vel: Vec2,
    pub group: Group,
}

