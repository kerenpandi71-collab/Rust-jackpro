use macroquad::prelude::*;

use crate::weapons::WEAPONS;
use crate::world::World;

pub struct Player {
    pub pos: Vec2,
    pub facing: f32,
    pub hp: f32,
    pub armor: f32,
    pub ammo: [i32; 4],
    pub weapon: usize,
    pub money: i32,
    pub in_car: Option<usize>,
    pub anim: f32,
    pub moving: bool,
    pub fire_cd: f32,
    pub invuln: f32,
}

impl Player {
    pub fn new(pos: Vec2) -> Player {
        Player {
            pos,
            facing: 0.0,
            hp: 100.0,
            armor: 0.0,
            ammo: [60, 0, 0, 0],
            weapon: 0,
            money: 0,
            in_car: None,
            anim: 0.0,
            moving: false,
            fire_cd: 0.0,
            invuln: 0.0,
        }
    }

    pub fn update_foot(&mut self, dt: f32, world: &World, dir: Vec2, sprint: bool) {
        self.fire_cd -= dt;
        self.invuln -= dt;
        let speed = if sprint { 235.0 } else { 165.0 };
        self.moving = dir.length() > 0.15;
        if self.moving {
            let d = dir.normalize_or_zero();
            self.facing = d.y.atan2(d.x);
            let nx = self.pos + vec2(d.x, 0.0) * speed * dt;
            if !world.collides_box(nx.x, self.pos.y, 20.0, 20.0) {
                self.pos.x = nx.x;
            }
            let ny = self.pos + vec2(0.0, d.y) * speed * dt;
            if !world.collides_box(self.pos.x, ny.y, 20.0, 20.0) {
                self.pos.y = ny.y;
            }
            self.anim += dt * (if sprint { 12.0 } else { 8.0 });
        }
    }

    pub fn muzzle(&self) -> Vec2 {
        self.pos + vec2(self.facing.cos(), self.facing.sin()) * 18.0
    }

    pub fn draw(&self) {
        if self.in_car.is_some() {
            return;
        }
        if self.invuln > 0.0 && (self.invuln * 12.0) as i32 % 2 == 0 {
            return;
        }
        let bob = (self.anim * 6.0).sin() * 1.0;
        draw_circle(self.pos.x + 1.5, self.pos.y + 2.0, 9.0, Color::new(0.0, 0.0, 0.0, 0.3));
        draw_rectangle_ex(
            self.pos.x,
            self.pos.y,
            16.0,
            14.0,
            DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: self.facing,
                color: color_u8!(40, 70, 160, 255),
            },
        );
        draw_circle(self.pos.x + bob * 0.15, self.pos.y + bob * 0.1, 5.5, color_u8!(235, 195, 160, 255));
        let g0 = self.pos + vec2(self.facing.cos(), self.facing.sin()) * 8.0;
        let glen = match WEAPONS[self.weapon].name {
            "Rifle" => 24.0,
            "Shotgun" | "SMG" => 21.0,
            _ => 19.0,
        };
        let g1 = self.pos + vec2(self.facing.cos(), self.facing.sin()) * glen;
        draw_line(g0.x, g0.y, g1.x, g1.y, 3.0, color_u8!(45, 45, 50, 255));
    }
}
