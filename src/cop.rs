use macroquad::prelude::*;

use crate::world::World;

pub struct Cop {
    pub pos: Vec2,
    pub hp: f32,
    pub fire_timer: f32,
    pub anim: f32,
}

impl Cop {
    pub fn new(pos: Vec2) -> Cop {
        Cop {
            pos,
            hp: 60.0,
            fire_timer: 0.8,
            anim: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, world: &World, target: Vec2) {
        self.anim += dt * 6.0;
        self.fire_timer -= dt;
        let to = target - self.pos;
        let d = to.length();
        if d > 130.0 && d > 0.01 {
            let dir = to / d;
            let speed = 95.0;
            let nx = self.pos + vec2(dir.x, 0.0) * speed * dt;
            if !world.solid_px(nx.x, self.pos.y) {
                self.pos.x = nx.x;
            }
            let ny = self.pos + vec2(0.0, dir.y) * speed * dt;
            if !world.solid_px(self.pos.x, ny.y) {
                self.pos.y = ny.y;
            }
        }
    }

    pub fn draw(&self) {
        draw_circle(self.pos.x + 1.5, self.pos.y + 1.5, 8.0, Color::new(0.0, 0.0, 0.0, 0.25));
        draw_circle(self.pos.x, self.pos.y, 8.0, color_u8!(40, 55, 110, 255));
        draw_circle(self.pos.x, self.pos.y, 5.0, color_u8!(235, 195, 160, 255));
        draw_circle(self.pos.x, self.pos.y, 3.5, color_u8!(25, 35, 70, 255));
    }
}
