use macroquad::prelude::*;

use crate::world::World;

#[derive(Clone, Copy, PartialEq)]
pub enum CarKind {
    Sedan,
    Sports,
    Taxi,
    Police,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Ai {
    None,
    Traffic { dir: u8, was_inter: bool, panic: f32 },
    Police,
}

pub struct Vehicle {
    pub pos: Vec2,
    pub angle: f32,
    pub speed: f32,
    pub kind: CarKind,
    pub color: Color,
    pub hp: f32,
    pub max_speed: f32,
    pub accel: f32,
    pub ai: Ai,
    pub fire_timer: f32,
    pub siren: f32,
}

impl Vehicle {
    pub fn new(pos: Vec2, angle: f32, kind: CarKind) -> Vehicle {
        let (color, max_speed, accel, hp) = match kind {
            CarKind::Sedan => {
                let c = rand::gen_range(0, 5);
                let col = match c {
                    0 => color_u8!(60, 90, 160, 255),
                    1 => color_u8!(160, 60, 60, 255),
                    2 => color_u8!(70, 140, 90, 255),
                    3 => color_u8!(200, 200, 205, 255),
                    _ => color_u8!(50, 50, 55, 255),
                };
                (col, 260.0, 220.0, 100.0)
            }
            CarKind::Sports => (color_u8!(230, 60, 40, 255), 330.0, 300.0, 90.0),
            CarKind::Taxi => (color_u8!(240, 200, 50, 255), 260.0, 220.0, 100.0),
            CarKind::Police => (color_u8!(235, 235, 240, 255), 300.0, 280.0, 130.0),
        };
        Vehicle {
            pos,
            angle,
            speed: 0.0,
            kind,
            color,
            hp,
            max_speed,
            accel,
            ai: Ai::None,
            fire_timer: 0.0,
            siren: 0.0,
        }
    }

    pub fn forward(&self) -> Vec2 {
        vec2(self.angle.cos(), self.angle.sin())
    }

    pub fn radius(&self) -> f32 {
        20.0
    }

    pub fn corners(&self) -> [Vec2; 4] {
        let f = self.forward();
        let r = vec2(-f.y, f.x);
        [
            self.pos + f * 17.0 + r * 9.0,
            self.pos + f * 17.0 - r * 9.0,
            self.pos - f * 17.0 + r * 9.0,
            self.pos - f * 17.0 - r * 9.0,
        ]
    }

    pub fn drive(&mut self, dt: f32, world: &World, throttle: f32, steer: f32) -> bool {
        self.speed += throttle * self.accel * dt;
        self.speed -= self.speed * 0.8 * dt;
        if throttle.abs() < 0.05 {
            self.speed -= self.speed * 1.8 * dt;
        }
        self.speed = self.speed.clamp(-self.max_speed * 0.4, self.max_speed);
        let dir_speed = if self.speed >= 0.0 { 1.0 } else { -1.0 };
        let grip = (self.speed.abs() / 60.0).clamp(0.0, 1.0);
        self.angle += steer * 2.8 * dt * grip * dir_speed;
        let f = self.forward();
        let nx = self.pos + f * self.speed * dt;
        let old = self.pos;
        self.pos = nx;
        let hit = self.corners().iter().any(|c| world.solid_px(c.x, c.y));
        if hit {
            self.pos = old;
            let impact = self.speed.abs();
            self.speed *= -0.35;
            self.hp -= 3.0 + impact * 0.02;
            return true;
        }
        false
    }

    pub fn draw(&self) {
        let f = self.forward();
        let r = vec2(-f.y, f.x);
        let draw_rot = |p: Vec2, w: f32, h: f32, col: Color| {
            draw_rectangle_ex(
                p.x,
                p.y,
                w,
                h,
                DrawRectangleParams {
                    offset: vec2(0.5, 0.5),
                    rotation: self.angle,
                    color: col,
                },
            );
        };
        draw_rectangle_ex(
            self.pos.x + 3.0,
            self.pos.y + 3.0,
            36.0,
            18.0,
            DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: self.angle,
                color: Color::new(0.0, 0.0, 0.0, 0.25),
            },
        );
        draw_rot(self.pos, 36.0, 18.0, self.color);
        if self.kind == CarKind::Police {
            draw_rot(self.pos + r * 0.0, 10.0, 18.0, color_u8!(30, 30, 35, 255));
        }
        draw_rot(self.pos + f * 4.0, 12.0, 14.0, color_u8!(25, 35, 50, 255));
        if self.kind == CarKind::Taxi {
            draw_rot(self.pos, 6.0, 5.0, color_u8!(20, 20, 20, 255));
        }
        if self.kind == CarKind::Police && self.ai == Ai::Police {
            let flip = (self.siren * 5.0) as i32 % 2 == 0;
            let c1 = if flip { color_u8!(255, 40, 40, 255) } else { color_u8!(120, 20, 20, 255) };
            let c2 = if flip { color_u8!(30, 30, 140, 255) } else { color_u8!(60, 60, 255, 255) };
            draw_rot(self.pos + r * 4.0, 5.0, 5.0, c1);
            draw_rot(self.pos - r * 4.0, 5.0, 5.0, c2);
        }
        if self.speed.abs() > 1.0 {
            draw_rot(self.pos + f * 17.0 + r * 6.0, 3.0, 3.0, color_u8!(255, 240, 170, 220));
            draw_rot(self.pos + f * 17.0 - r * 6.0, 3.0, 3.0, color_u8!(255, 240, 170, 220));
        }
    }
}
