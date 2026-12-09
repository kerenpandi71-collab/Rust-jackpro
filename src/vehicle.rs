use macroquad::prelude::*;

use crate::world::World;

#[derive(Clone, Copy, PartialEq)]
pub enum CarKind {
    Sedan,
    Sports,
    Taxi,
    Police,
    Moto,
    Van,
    Truck,
    Ambulance,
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
    pub len: f32,
    pub wid: f32,
    pub radius: f32,
    pub ai: Ai,
    pub fire_timer: f32,
    pub siren: f32,
}

impl Vehicle {
    pub fn new(pos: Vec2, angle: f32, kind: CarKind) -> Vehicle {
        let (color, max_speed, accel, hp, len, wid) = match kind {
            CarKind::Sedan => {
                let c = rand::gen_range(0, 5);
                let col = match c {
                    0 => color_u8!(60, 90, 160, 255),
                    1 => color_u8!(160, 60, 60, 255),
                    2 => color_u8!(70, 140, 90, 255),
                    3 => color_u8!(200, 200, 205, 255),
                    _ => color_u8!(50, 50, 55, 255),
                };
                (col, 260.0, 220.0, 100.0, 36.0, 18.0)
            }
            CarKind::Sports => (color_u8!(230, 60, 40, 255), 330.0, 300.0, 90.0, 38.0, 16.0),
            CarKind::Taxi => (color_u8!(240, 200, 50, 255), 260.0, 220.0, 100.0, 36.0, 18.0),
            CarKind::Police => (color_u8!(235, 235, 240, 255), 300.0, 280.0, 130.0, 38.0, 18.0),
            CarKind::Moto => {
                let c = rand::gen_range(0, 3);
                let col = match c {
                    0 => color_u8!(40, 40, 45, 255),
                    1 => color_u8!(200, 60, 140, 255),
                    _ => color_u8!(60, 160, 220, 255),
                };
                (col, 300.0, 320.0, 55.0, 26.0, 10.0)
            }
            CarKind::Van => (color_u8!(190, 180, 165, 255), 220.0, 180.0, 130.0, 42.0, 20.0),
            CarKind::Truck => (color_u8!(90, 100, 115, 255), 200.0, 160.0, 180.0, 50.0, 22.0),
            CarKind::Ambulance => (color_u8!(245, 245, 250, 255), 260.0, 220.0, 140.0, 44.0, 20.0),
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
            len,
            wid,
            radius: len * 0.55,
            ai: Ai::None,
            fire_timer: 0.0,
            siren: 0.0,
        }
    }

    pub fn forward(&self) -> Vec2 {
        vec2(self.angle.cos(), self.angle.sin())
    }

    pub fn corners(&self) -> [Vec2; 4] {
        let f = self.forward();
        let r = vec2(-f.y, f.x);
        let hl = self.len * 0.5;
        let hw = self.wid * 0.5;
        [
            self.pos + f * hl + r * hw,
            self.pos + f * hl - r * hw,
            self.pos - f * hl + r * hw,
            self.pos - f * hl - r * hw,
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
        let turn_rate = if self.kind == CarKind::Moto { 3.4 } else { 2.8 };
        self.angle += steer * turn_rate * dt * grip * dir_speed;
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

    pub fn draw(&self, night: f32) {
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
        if night > 0.05 && (self.speed.abs() > 1.0 || self.kind == CarKind::Police) {
            let a = self.pos + f * (self.len * 0.5) + r * (self.wid * 0.5 - 3.0);
            let b = self.pos + f * (self.len * 0.5) - r * (self.wid * 0.5 - 3.0);
            let tip = self.pos + f * (self.len * 0.5 + 85.0);
            draw_triangle(a, b, tip, Color::new(1.0, 0.95, 0.6, 0.10 * night));
        }
        draw_rectangle_ex(
            self.pos.x + 3.0,
            self.pos.y + 3.0,
            self.len,
            self.wid,
            DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: self.angle,
                color: Color::new(0.0, 0.0, 0.0, 0.25),
            },
        );
        draw_rot(self.pos, self.len, self.wid, self.color);
        match self.kind {
            CarKind::Truck => {
                draw_rot(self.pos - f * (self.len * 0.22), self.len * 0.5, self.wid - 2.0, color_u8!(70, 80, 95, 255));
                draw_rot(self.pos + f * (self.len * 0.30), self.len * 0.34, self.wid - 3.0, color_u8!(35, 40, 50, 255));
            }
            CarKind::Ambulance => {
                draw_rot(self.pos, self.len * 0.9, self.wid - 4.0, color_u8!(220, 50, 50, 255));
                draw_rot(self.pos, 8.0, 8.0, color_u8!(220, 50, 50, 255));
                draw_rot(self.pos + f * 3.0, 4.0, 14.0, color_u8!(245, 245, 250, 255));
            }
            CarKind::Moto => {
                draw_circle(self.pos.x + f.x * 2.0, self.pos.y + f.y * 2.0, self.wid * 0.6, color_u8!(235, 195, 160, 255));
                draw_circle(self.pos.x + f.x * 2.0, self.pos.y + f.y * 2.0, self.wid * 0.42, self.color);
            }
            _ => {
                if self.kind == CarKind::Police {
                    draw_rot(self.pos, 10.0, self.wid, color_u8!(30, 30, 35, 255));
                }
                draw_rot(self.pos + f * 4.0, 12.0, self.wid - 4.0, color_u8!(25, 35, 50, 255));
                if self.kind == CarKind::Taxi {
                    draw_rot(self.pos, 6.0, 5.0, color_u8!(20, 20, 20, 255));
                }
            }
        }
        if self.kind == CarKind::Police && self.ai == Ai::Police {
            let flip = (self.siren * 5.0) as i32 % 2 == 0;
            let c1 = if flip { color_u8!(255, 40, 40, 255) } else { color_u8!(120, 20, 20, 255) };
            let c2 = if flip { color_u8!(30, 30, 140, 255) } else { color_u8!(60, 60, 255, 255) };
            draw_rot(self.pos + r * 4.0, 5.0, 5.0, c1);
            draw_rot(self.pos - r * 4.0, 5.0, 5.0, c2);
        }
        if self.speed.abs() > 1.0 {
            draw_rot(self.pos + f * (self.len * 0.5) + r * (self.wid * 0.35), 3.0, 3.0, color_u8!(255, 240, 170, 220));
            draw_rot(self.pos + f * (self.len * 0.5) - r * (self.wid * 0.35), 3.0, 3.0, color_u8!(255, 240, 170, 220));
        }
    }
}
