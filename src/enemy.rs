use macroquad::prelude::*;

use crate::world::World;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Grunt,
    Spitter,
    Elite,
    Boss,
}

pub struct Enemy {
    pub pos: Vec2,
    pub size: f32,
    pub kind: Kind,
    pub hp: i32,
    pub max_hp: i32,
    pub speed: f32,
    pub hurt_timer: f32,
    pub knockback: Vec2,
    pub anim: f32,
    pub wander: Vec2,
    pub wander_timer: f32,
    pub shoot_timer: f32,
    pub ring_timer: f32,
}

impl Enemy {
    pub fn new(center: Vec2, kind: Kind) -> Self {
        let (size, hp, speed) = match kind {
            Kind::Grunt => (22.0, 2, 72.0),
            Kind::Spitter => (22.0, 2, 58.0),
            Kind::Elite => (26.0, 3, 100.0),
            Kind::Boss => (64.0, 45, 52.0),
        };
        Self {
            pos: center - vec2(size * 0.5, size * 0.5),
            size,
            kind,
            hp,
            max_hp: hp,
            speed,
            hurt_timer: 0.0,
            knockback: Vec2::ZERO,
            anim: rand::gen_range(0.0, 6.0),
            wander: Vec2::ZERO,
            wander_timer: 0.0,
            shoot_timer: rand::gen_range(0.8, 1.8),
            ring_timer: 5.0,
        }
    }

    pub fn center(&self) -> Vec2 {
        self.pos + vec2(self.size * 0.5, self.size * 0.5)
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size, self.size)
    }

    fn move_axis(&mut self, world: &World, vel: Vec2, dt: f32) {
        let nx = self.pos.x + vel.x * dt;
        if !world.collides(nx, self.pos.y, self.size, self.size) {
            self.pos.x = nx;
        }
        let ny = self.pos.y + vel.y * dt;
        if !world.collides(self.pos.x, ny, self.size, self.size) {
            self.pos.y = ny;
        }
    }

    pub fn update(&mut self, dt: f32, world: &World, player: Vec2) -> Vec<(Vec2, Vec2)> {
        self.anim += dt * 6.0;
        self.hurt_timer = (self.hurt_timer - dt).max(0.0);

        let to_player = player - self.center();
        let dist = to_player.length();
        let mut shots = Vec::new();

        if self.kind == Kind::Boss {
            let vel = if dist > 0.001 {
                to_player / dist * self.speed
            } else {
                Vec2::ZERO
            };
            let vel = vel + self.knockback;
            self.knockback *= 0.88;
            self.move_axis(world, vel, dt);

            self.shoot_timer -= dt;
            if self.shoot_timer <= 0.0 && dist < 480.0 && dist > 0.001 {
                self.shoot_timer = 1.7;
                let base_angle = (to_player / dist).y.atan2((to_player / dist).x);
                for i in -1i32..=1 {
                    let a = base_angle + i as f32 * 0.35;
                    shots.push((self.center(), vec2(a.cos(), a.sin()) * 250.0));
                }
            }
            self.ring_timer -= dt;
            if self.ring_timer <= 0.0 {
                self.ring_timer = 9.0;
                for i in 0..8 {
                    let a = i as f32 / 8.0 * std::f32::consts::TAU + self.anim * 0.15;
                    shots.push((self.center(), vec2(a.cos(), a.sin()) * 170.0));
                }
            }
            return shots;
        }

        if self.kind == Kind::Spitter {
            let vel = if dist < 140.0 && dist > 0.001 {
                -(to_player / dist) * self.speed
            } else if dist > 260.0 && dist > 0.001 {
                to_player / dist * self.speed
            } else {
                Vec2::ZERO
            };
            let vel = vel + self.knockback;
            self.knockback *= 0.88;
            self.move_axis(world, vel, dt);

            self.shoot_timer -= dt;
            if self.shoot_timer <= 0.0 && dist < 400.0 && dist > 0.001 {
                self.shoot_timer = 2.4;
                shots.push((self.center(), (to_player / dist) * 230.0));
            }
            return shots;
        }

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
        self.move_axis(world, vel, dt);
        shots
    }

    pub fn draw(&self) {
        let c = self.center();
        let wobble = (self.anim.sin() * 2.0).abs();
        let (base, accent) = match self.kind {
            Kind::Grunt => (Color::new(0.35, 0.72, 0.35, 1.0), Color::new(0.13, 0.4, 0.15, 1.0)),
            Kind::Spitter => (Color::new(0.62, 0.4, 0.85, 1.0), Color::new(0.34, 0.18, 0.52, 1.0)),
            Kind::Elite => (Color::new(0.90, 0.35, 0.25, 1.0), Color::new(1.0, 0.85, 0.2, 1.0)),
            Kind::Boss => (Color::new(0.55, 0.12, 0.18, 1.0), Color::new(1.0, 0.85, 0.2, 1.0)),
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
        draw_poly_lines(c.x, c.y + wobble * 0.3, 12, self.size * 0.48, 0.0, 1.5, accent);

        let eye_off = self.size * 0.16;
        let eye_y = c.y - self.size * 0.08;
        draw_circle(c.x - eye_off, eye_y, self.size * 0.13, WHITE);
        draw_circle(c.x + eye_off, eye_y, self.size * 0.13, WHITE);
        draw_circle(c.x - eye_off, eye_y, self.size * 0.06, BLACK);
        draw_circle(c.x + eye_off, eye_y, self.size * 0.06, BLACK);

        if self.kind == Kind::Spitter {
            draw_circle(
                c.x,
                c.y + self.size * 0.18,
                self.size * 0.12,
                Color::new(0.2, 0.05, 0.3, 1.0),
            );
        }

        if self.kind == Kind::Elite || self.kind == Kind::Boss {
            let crown_w = if self.kind == Kind::Boss { 26.0 } else { 16.0 };
            draw_rectangle(
                c.x - crown_w * 0.5,
                c.y - self.size * 0.55,
                crown_w,
                4.0,
                accent,
            );
            for i in 0..3 {
                let px = c.x - crown_w * 0.5 + i as f32 * (crown_w / 2.0);
                draw_circle(
                    px,
                    c.y - self.size * 0.55 - 1.0,
                    2.5,
                    accent,
                );
            }
        }

        if self.kind == Kind::Boss {
            let w = self.size * 1.2;
            let frac = (self.hp as f32 / self.max_hp as f32).clamp(0.0, 1.0);
            draw_rectangle(c.x - w * 0.5, c.y - self.size * 0.75, w, 6.0, Color::new(0.0, 0.0, 0.0, 0.5));
            draw_rectangle(c.x - w * 0.5, c.y - self.size * 0.75, w * frac, 6.0, Color::new(1.0, 0.3, 0.35, 1.0));
        } else {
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
}
