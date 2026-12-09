use macroquad::prelude::*;

use crate::world::World;

pub struct Ped {
    pub pos: Vec2,
    pub dir: Vec2,
    pub timer: f32,
    pub flee: f32,
    pub flee_from: Vec2,
    pub color: Color,
    pub anim: f32,
    pub gang: bool,
    pub target: bool,
    pub fire_timer: f32,
}

const PED_COLORS: [Color; 8] = [
    color_u8!(200, 120, 110, 255),
    color_u8!(110, 140, 200, 255),
    color_u8!(120, 180, 120, 255),
    color_u8!(220, 200, 120, 255),
    color_u8!(180, 120, 200, 255),
    color_u8!(150, 150, 160, 255),
    color_u8!(90, 160, 170, 255),
    color_u8!(230, 150, 80, 255),
];

impl Ped {
    pub fn new(pos: Vec2) -> Ped {
        let a = rand::gen_range(0.0, std::f32::consts::TAU);
        Ped {
            pos,
            dir: vec2(a.cos(), a.sin()),
            timer: rand::gen_range(1.0, 4.0),
            flee: 0.0,
            flee_from: pos,
            color: PED_COLORS[rand::gen_range(0, PED_COLORS.len())],
            anim: rand::gen_range(0.0, 10.0),
            gang: false,
            target: false,
            fire_timer: rand::gen_range(0.5, 1.5),
        }
    }

    pub fn mark_gang(&mut self) {
        self.gang = true;
        self.color = match rand::gen_range(0, 3) {
            0 => color_u8!(170, 30, 30, 255),
            1 => color_u8!(120, 20, 60, 255),
            _ => color_u8!(200, 80, 20, 255),
        };
    }

    pub fn chase(&mut self, dt: f32, world: &World, target: Vec2, speed: f32) {
        self.anim += dt * 7.0;
        let to = target - self.pos;
        let d = to.length();
        if d > 1.0 {
            let dir = to / d;
            let nx = self.pos + vec2(dir.x, 0.0) * speed * dt;
            if !world.solid_px(nx.x, self.pos.y) {
                self.pos.x = nx.x;
            }
            let ny = self.pos + vec2(0.0, dir.y) * speed * dt;
            if !world.solid_px(self.pos.x, ny.y) {
                self.pos.y = ny.y;
            }
            self.dir = dir;
        }
    }

    fn step(&mut self, dt: f32, world: &World, speed: f32, dir: Vec2) {
        let nx = self.pos + dir * speed * dt;
        if !world.solid_px(nx.x, self.pos.y) {
            self.pos.x = nx.x;
        } else {
            self.timer = 0.0;
        }
        let ny = self.pos + vec2(0.0, dir.y) * speed * dt;
        if !world.solid_px(self.pos.x, ny.y) {
            self.pos.y = ny.y;
        } else {
            self.timer = 0.0;
        }
    }

    pub fn update(&mut self, dt: f32, world: &World) {
        self.anim += dt * (if self.flee > 0.0 { 9.0 } else { 5.0 });
        if self.flee > 0.0 {
            self.flee -= dt;
            let away = self.pos - self.flee_from;
            let d = away.length();
            if d > 0.01 {
                self.dir = away / d;
            }
            self.step(dt, world, 130.0, self.dir);
            return;
        }
        self.timer -= dt;
        if self.timer <= 0.0 {
            self.timer = rand::gen_range(1.5, 5.0);
            let a = rand::gen_range(0.0, std::f32::consts::TAU);
            self.dir = vec2(a.cos(), a.sin());
        }
        self.step(dt, world, 55.0, self.dir);
    }

    pub fn scare(&mut self, from: Vec2) {
        self.flee = 2.8;
        self.flee_from = from;
    }

    pub fn draw(&self) {
        let bob = (self.anim * 6.0).sin() * 1.5;
        draw_circle(self.pos.x + 1.5, self.pos.y + 1.5, 8.0, Color::new(0.0, 0.0, 0.0, 0.25));
        draw_circle(self.pos.x, self.pos.y, 8.0, self.color);
        if self.gang {
            draw_circle(self.pos.x, self.pos.y, 5.5, Color::new(self.color.r, self.color.g, self.color.b, 1.0));
        }
        draw_circle(self.pos.x + self.dir.x * 2.0, self.pos.y + self.dir.y * 2.0 + bob * 0.1, 4.5, color_u8!(235, 195, 160, 255));
        if self.target {
            draw_circle_lines(self.pos.x, self.pos.y, 13.0 + (self.anim * 2.0).sin() * 2.0, 2.0, color_u8!(255, 60, 60, 255));
        }
    }
}
