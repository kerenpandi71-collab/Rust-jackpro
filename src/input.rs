use macroquad::prelude::*;

pub struct Input {
    pub dir: Vec2,
    pub attack: bool,
    pub dash: bool,
}

pub fn keyboard_input() -> Input {
    let mut dir = Vec2::ZERO;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        dir.x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        dir.x += 1.0;
    }
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        dir.y -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        dir.y += 1.0;
    }
    if dir.length_squared() > 0.0 {
        dir = dir.normalize();
    }

    Input {
        dir,
        attack: is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::J),
        dash: is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::E),
    }
}
