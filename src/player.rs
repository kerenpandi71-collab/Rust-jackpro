use macroquad::prelude::*;

use crate::world::World;

pub struct Player {
    pub pos: Vec2,
    pub size: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub facing: Vec2,
    pub attack_timer: f32,
    pub attack_cooldown: f32,
    pub invuln: f32,
    pub anim: f32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub moving: bool,
}

const ATTACK_DURATION: f32 = 0.18;
const ATTACK_COOLDOWN: f32 = 0.32;
const DASH_DURATION: f32 = 0.14;
const DASH_COOLDOWN: f32 = 0.8;

impl Player {
    pub fn new(center: Vec2) -> Self {
        Self {
            pos: center - vec2(11.0, 11.0),
            size: 22.0,
            hp: 6,
            max_hp: 6,
            facing: vec2(0.0, 1.0),
            attack_timer: 0.0,
            attack_cooldown: 0.0,
            invuln: 0.0,
            anim: 0.0,
            dash_timer: 0.0,
            dash_cooldown: 0.0,
            moving: false,
        }
    }

    pub fn center(&self) -> Vec2 {
        self.pos + vec2(self.size * 0.5, self.size * 0.5)
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size, self.size)
    }

    pub fn update(&mut self, dt: f32, world: &World) {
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

        self.moving = dir.length_squared() > 0.0;
        if self.moving {
            dir = dir.normalize();
            self.facing = dir;
        }
        self.anim += dt * if self.moving { 9.0 } else { 2.5 };

        self.invuln = (self.invuln - dt).max(0.0);
        self.attack_timer -= dt;
        self.attack_cooldown -= dt;
        self.dash_timer -= dt;
        self.dash_cooldown -= dt;

        if (is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::E))
            && self.dash_cooldown <= 0.0
        {
            self.dash_timer = DASH_DURATION;
            self.dash_cooldown = DASH_COOLDOWN;
            self.invuln = self.invuln.max(0.18);
        }

        if (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::J))
            && self.attack_cooldown <= 0.0
        {
            self.attack_timer = ATTACK_DURATION;
            self.attack_cooldown = ATTACK_COOLDOWN;
        }

        let speed = if self.dash_timer > 0.0 { 520.0 } else { 190.0 };
        let vel = if self.dash_timer > 0.0 {
            self.facing * speed
        } else {
            dir * speed
        };

        let nx = self.pos.x + vel.x * dt;
        if !world.collides(nx, self.pos.y, self.size, self.size) {
            self.pos.x = nx;
        }
        let ny = self.pos.y + vel.y * dt;
        if !world.collides(self.pos.x, ny, self.size, self.size) {
            self.pos.y = ny;
        }
    }

    pub fn attack_rect(&self) -> Option<Rect> {
        if self.attack_timer <= 0.0 {
            return None;
        }
        let s = 46.0;
        let c = self.center() + self.facing * 22.0;
        Some(Rect::new(c.x - s * 0.5, c.y - s * 0.5, s, s))
    }

    pub fn draw(&self) {
        let c = self.center();
        let bob = self.anim.sin() * if self.moving { 2.0 } else { 0.8 };
        let alpha = if self.invuln > 0.0 && (self.invuln * 15.0) as i32 % 2 == 0 {
            0.4
        } else {
            1.0
        };

        draw_circle(
            c.x,
            c.y + self.size * 0.55,
            self.size * 0.42,
            Color::new(0.0, 0.0, 0.0, 0.25 * alpha),
        );

        let body = Color::new(0.30, 0.52, 0.95, alpha);
        let dark = Color::new(0.18, 0.30, 0.62, alpha);
        let skin = Color::new(0.95, 0.78, 0.55, alpha);
        let steel = Color::new(0.75, 0.78, 0.85, alpha);

        let leg_swing = if self.moving { self.anim * 1.2 } else { 0.0 };
        draw_rectangle(
            c.x - 7.0,
            c.y + self.size * 0.28 + leg_swing.sin() * 2.0,
            5.0,
            8.0,
            dark,
        );
        draw_rectangle(
            c.x + 2.0,
            c.y + self.size * 0.28 - leg_swing.sin() * 2.0,
            5.0,
            8.0,
            dark,
        );

        draw_rectangle(c.x - 9.0, c.y - 4.0 + bob * 0.3, 18.0, 14.0, body);
        draw_rectangle(c.x - 9.0, c.y + 6.0 + bob * 0.3, 18.0, 4.0, dark);
        draw_rectangle(c.x - 7.0, c.y - 15.0 + bob, 14.0, 12.0, skin);
        draw_rectangle(c.x - 8.0, c.y - 17.0 + bob, 16.0, 6.0, steel);

        let ex = self.facing.x * 2.0;
        let ey = self.facing.y * 1.5;
        draw_circle(c.x - 3.5 + ex, c.y - 8.5 + ey + bob, 1.6, Color::new(0.05, 0.05, 0.1, alpha));
        draw_circle(c.x + 3.5 + ex, c.y - 8.5 + ey + bob, 1.6, Color::new(0.05, 0.05, 0.1, alpha));

        let base_angle = self.facing.y.atan2(self.facing.x);
        let angle = if self.attack_timer > 0.0 {
            let t = 1.0 - (self.attack_timer / ATTACK_DURATION).max(0.0);
            base_angle - 1.3 + t * 2.6
        } else {
            base_angle + 0.9
        };

        let hand = c + vec2(angle.cos(), angle.sin()) * 14.0 + vec2(0.0, bob * 0.3);
        let tip = hand + vec2(angle.cos(), angle.sin()) * 20.0;
        draw_line(hand.x, hand.y, tip.x, tip.y, 3.5, Color::new(0.85, 0.88, 0.95, alpha));

        if self.attack_timer > 0.0 {
            for i in 0..5 {
                let a2 = angle - 0.5 + i as f32 * 0.25;
                let p1 = c + vec2(a2.cos(), a2.sin()) * 26.0;
                draw_circle(p1.x, p1.y, 3.0, Color::new(1.0, 1.0, 1.0, 0.12 + 0.08 * i as f32));
            }
        }
    }
}
