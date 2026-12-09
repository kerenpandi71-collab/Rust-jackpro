use macroquad::prelude::*;

pub struct Input {
    pub dir: Vec2,
    pub fire: bool,
    pub action: bool,
    pub sprint: bool,
}

pub fn keyboard_input() -> Input {
    let mut dir = vec2(0.0, 0.0);
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        dir.y -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        dir.y += 1.0;
    }
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        dir.x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        dir.x += 1.0;
    }
    if dir.length() > 1.0 {
        dir = dir.normalize();
    }
    Input {
        dir,
        fire: is_key_down(KeyCode::Space) || is_key_down(KeyCode::J),
        action: is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Enter),
        sprint: is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
    }
}

pub fn fire_btn_center(w: f32, h: f32) -> Vec2 {
    vec2(w - 80.0, h - 84.0)
}

pub const FIRE_BTN_R: f32 = 50.0;

pub fn action_btn_center(w: f32, h: f32) -> Vec2 {
    vec2(w - 196.0, h - 64.0)
}

pub const ACTION_BTN_R: f32 = 42.0;

pub fn weapon_btn_center(w: f32, h: f32) -> Vec2 {
    vec2(w - 80.0, h - 200.0)
}

pub const WEAPON_BTN_R: f32 = 36.0;

pub fn pause_btn_rect(w: f32, _h: f32) -> Rect {
    Rect::new(w - 52.0, 10.0, 42.0, 42.0)
}

pub fn shop_row_rect(w: f32, h: f32, i: usize) -> Rect {
    Rect::new(w * 0.5 - 130.0, h * 0.30 + i as f32 * 38.0, 260.0, 34.0)
}
