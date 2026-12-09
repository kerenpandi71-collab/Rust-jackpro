use macroquad::prelude::*;

use crate::world::World;

pub struct Enemy {
    pub pos: Vec2,
    pub size: f32,
    pub hp: i32,
    pub speed: f32,
    pub hurt_timer: f32,
    pub knockback: Vec2,
    pub anim: f32,
    pub wander: Vec2,
    pub wander_timer: f32,
    pub elite: bool,
}

impl Enemy {
    pub fn new(center: Vec2, elite: bool) -> Self {
        Self {
            pos: center - vec2(13.0, 13.0),
            size: if elite { 26.0 } else { 22.0 },
            hp: if elite { 3 } else { 2 },
            speed: if elite { 100.0 } else { 72.0 },
            hurt_timer: 0.0,
            knockback: Vec2::ZERO,
            anim: rand::gen_range(0.0, 6.0),
            wander: Vec2::ZERO,
            wander_timer: 0.0,
            elite,
        }
    }

    pub fn center(&self) -> Vec2 {
        self.pos + vec2(self.size * 0.5, self.size * 0.5)
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size, self.size)
    }

    pub fn update(&mut self, dt: f32, world: &World, player: Vec2) {
        self.anim += dt * 6.0;
        self.hurt_timer = (self.hurt_timer - dt).max(0.0);

        let to_player = player - self.center();
        let dist = to_player.length();
        let vel = if dist < 300.0 && dist > 0.001 {
            to_player / dist * self.speed
        } else {
            self.wander_timer -= dt;
            if self.wander_timer <= 0.0 {
                self.wander_timer = rand::gen_range(1.0, 3.0);
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                self.wander = vec2(a.cos(), a.sin()) * self.speed * 0.4;
            }
            self.wander
        };

        let vel = vel + self.knockback;
        self.knockback *= 0.88;

        let nx = self.pos.x + vel.x * dt;
        if !world.collides(nx, self.pos.y, self.size, self.size) {
            self.pos.x = nx;
        }
        let ny = self.pos.y + vel.y * dt;
        if !world.collides(self.pos.x, ny, self.size, self.size) {
            self.pos.y = ny;
        }
    }

    pub fn draw(&self) {
        let c = self.center();
        let wobble = (self.anim.sin() * 2.0).abs();
        let base = if self.elite {
            Color::new(0.90, 0.35, 0.25, 1.0)
        } else {
            Color::new(0.35, 0.72, 0.35, 1.0)
        };
        let body = if self.hurt_timer > 0.0 {
            Color::new(1.0, 1.0, 1.0, 1.0)
        } else {
            base
        };

        draw_circle(
            c.x,
            c.y + self.size * 0.45,
            self.size * 0.42,
            Color::new(0.0, 0.0, 0.0, 0.25),
        );
        draw_poly(c.x, c.y + wobble * 0.3, 12, self.size * 0.48, 0.0, body);

        let eye_off = self.size * 0.16;
        draw_circle(c.x - eye_off, c.y - self.size * 0.08, 3.0, WHITE);
        draw_circle(c.x + eye_off, c.y - self.size * 0.08, 3.0, WHITE);
        draw_circle(c.x - eye_off, c.y - self.size * 0.08, 1.5, BLACK);
        draw_circle(c.x + eye_off, c.y - self.size * 0.08, 1.5, BLACK);

        if self.elite {
            draw_rectangle(
                c.x - 8.0,
                c.y - self.size * 0.55,
                16.0,
                4.0,
                Color::new(1.0, 0.85, 0.2, 1.0),
            );
        }

        for i in 0..self.hp {
            draw_rectangle(
                c.x - self.hp as f32 * 4.0 + i as f32 * 8.0,
                c.y - self.size * 0.75,
                6.0,
                3.0,
                Color::new(1.0, 0.3, 0.3, 0.9),
            );
        }
    }
}
