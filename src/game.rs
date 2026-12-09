use macroquad::prelude::*;

use crate::enemy::{Enemy, Kind};
use crate::input::keyboard_input;
use crate::player::Player;
use crate::world::{World, MAP_H, MAP_W, TILE};

const GEM_COUNT: usize = 12;
const MAX_ENEMIES: usize = 35;
const MAX_LEVEL: u32 = 3;

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
    pub size: f32,
}

pub struct Projectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
}

pub struct Pickup {
    pub pos: Vec2,
    pub life: f32,
}

pub struct Game {
    pub world: World,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub gems: Vec<Vec2>,
    pub gem_total: usize,
    pub particles: Vec<Particle>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub score: i32,
    pub kills: i32,
    pub wave: i32,
    pub level: u32,
    pub spawn_timer: f32,
    pub shake: f32,
    pub transition: f32,
    pub boss_spawned: bool,
    pub joystick: Option<(u64, Vec2, Vec2)>,
    pub pending_attack: bool,
    pub touched_once: bool,
}

fn burst(particles: &mut Vec<Particle>, pos: Vec2, color: Color, n: usize) {
    for _ in 0..n {
        let a = rand::gen_range(0.0, std::f32::consts::TAU);
        let speed = rand::gen_range(40.0, 220.0);
        particles.push(Particle {
            pos,
            vel: vec2(a.cos(), a.sin()) * speed,
            life: rand::gen_range(0.25, 0.6),
            max_life: 0.6,
            color,
            size: rand::gen_range(2.0, 5.0),
        });
    }
}

fn find_spawn_pos(world: &World, player: Vec2) -> Option<Vec2> {
    for _ in 0..60 {
        let tx = rand::gen_range(2, MAP_W as i32 - 2);
        let ty = rand::gen_range(2, MAP_H as i32 - 2);
        let c = vec2(tx as f32 * TILE + TILE * 0.5, ty as f32 * TILE + TILE * 0.5);
        if world.collides(c.x - 13.0, c.y - 13.0, 26.0, 26.0) {
            continue;
        }
        if c.distance(player) < 320.0 {
            continue;
        }
        return Some(c);
    }
    None
}

fn draw_heart_shape(x: f32, y: f32, s: f32) {
    let color = Color::new(1.0, 0.35, 0.45, 1.0);
    draw_circle(x - s * 0.35, y - s * 0.2, s * 0.45, color);
    draw_circle(x + s * 0.35, y - s * 0.2, s * 0.45, color);
    draw_poly(x, y + s * 0.3, 3, s * 0.75, 180.0, color);
}

impl Game {
    fn make_gems(world: &World, center: Vec2) -> Vec<Vec2> {
        let mut gems: Vec<Vec2> = Vec::new();
        let mut attempts = 0;
        while gems.len() < GEM_COUNT && attempts < 600 {
            attempts += 1;
            let x = rand::gen_range(2, MAP_W as i32 - 2) as f32 * TILE + TILE * 0.5;
            let y = rand::gen_range(2, MAP_H as i32 - 2) as f32 * TILE + TILE * 0.5;
            let p = vec2(x, y);
            if world.collides(x - 10.0, y - 10.0, 20.0, 20.0) {
                continue;
            }
            if p.distance(center) < 128.0 {
                continue;
            }
            if gems.iter().any(|g| g.distance(p) < 64.0) {
                continue;
            }
            gems.push(p);
        }
        gems
    }

    pub fn new() -> Self {
        let world = World::new(rand::gen_range(1, 999_999) as u64);
        let center = vec2(world.world_w() * 0.5, world.world_h() * 0.5);
        let gems = Self::make_gems(&world, center);

        let player = Player::new(center);

        let mut enemies = Vec::new();
        for i in 0..5 {
            if let Some(pos) = find_spawn_pos(&world, center) {
                let kind = if i == 4 {
                    Kind::Spitter
                } else if rand::gen_range(0.0, 1.0) < 0.2 {
                    Kind::Elite
                } else {
                    Kind::Grunt
                };
                enemies.push(Enemy::new(pos, kind));
            }
        }

        Self {
            world,
            player,
            enemies,
            gem_total: gems.len(),
            gems,
            particles: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            score: 0,
            kills: 0,
            wave: 0,
            level: 1,
            spawn_timer: 4.0,
            shake: 0.0,
            transition: 0.0,
            boss_spawned: false,
            joystick: None,
            pending_attack: false,
            touched_once: false,
        }
    }

    pub fn handle_touch_frame(&mut self) {
        let touches_list = touches();
        if touches_list.is_empty() {
            return;
        }
        self.touched_once = true;

        if let Some((id, _, _)) = self.joystick {
            if !touches_list.iter().any(|t| t.id == id) {
                self.joystick = None;
            }
        }

        for t in &touches_list {
            if t.phase == TouchPhase::Started {
                if self.joystick.is_none() && t.position.x < screen_width() * 0.65 {
                    self.joystick = Some((t.id, t.position, t.position));
                } else {
                    self.pending_attack = true;
                }
            } else if let Some((id, origin, _)) = self.joystick {
                if t.id == id {
                    self.joystick = Some((id, origin, t.position));
                }
            }
        }
    }

    pub fn boss_alive(&self) -> bool {
        self.enemies.iter().any(|e| e.kind == Kind::Boss)
    }

    pub fn finished(&self) -> bool {
        self.boss_spawned && !self.boss_alive()
    }

    fn advance_level(&mut self) {
        self.level += 1;
        self.transition = 2.6;
        self.world = World::new(rand::gen_range(1, 999_999) as u64);
        let center = vec2(self.world.world_w() * 0.5, self.world.world_h() * 0.5);
        self.player.pos = center - vec2(self.player.size * 0.5, self.player.size * 0.5);
        self.enemies.clear();
        self.projectiles.clear();
        self.pickups.clear();
        self.gems = Self::make_gems(&self.world, center);
        self.gem_total = self.gems.len();
        self.spawn_timer = 6.0;
        self.player.hp = self.player.max_hp;
    }

    fn spawn_boss(&mut self) {
        self.transition = 2.6;
        self.boss_spawned = true;
        if let Some(pos) = find_spawn_pos(&self.world, self.player.center()) {
            self.enemies.push(Enemy::new(pos, Kind::Boss));
        }
        for _ in 0..3 {
            if let Some(pos) = find_spawn_pos(&self.world, self.player.center()) {
                self.enemies.push(Enemy::new(pos, Kind::Elite));
            }
        }
    }

    pub fn update(&mut self, dt: f32) {
        let mut input = keyboard_input();

        if let Some((_, origin, current)) = self.joystick {
            let delta = current - origin;
            if delta.length() > 8.0 {
                input.dir = delta.normalize();
            }
        }
        if self.pending_attack {
            input.attack = true;
            self.pending_attack = false;
        }

        self.transition = (self.transition - dt).max(0.0);
        let player_center = self.player.center();
        self.player.update(dt, &self.world, &input);
        self.shake = (self.shake - dt * 3.0).max(0.0);

        if let Some(rect) = self.player.attack_rect() {
            for enemy in self.enemies.iter_mut() {
                if enemy.hurt_timer <= 0.0 && enemy.rect().intersect(rect).is_some() {
                    enemy.hp -= 1;
                    enemy.hurt_timer = 0.25;
                    let kb = if enemy.kind == Kind::Boss { 40.0 } else { 240.0 };
                    enemy.knockback +=
                        (enemy.center() - self.player.center()).normalize_or_zero() * kb;
                    burst(
                        &mut self.particles,
                        enemy.center(),
                        Color::new(0.5, 1.0, 0.5, 1.0),
                        6,
                    );
                    self.shake = self.shake.max(0.25);
                }
            }
        }

        for enemy in &mut self.enemies {
            for (origin, vel) in enemy.update(dt, &self.world, player_center) {
                self.projectiles.push(Projectile {
                    pos: origin,
                    vel,
                    life: 3.0,
                });
            }
            let dmg = if enemy.kind == Kind::Boss { 2 } else { 1 };
            if self.player.invuln <= 0.0 && enemy.rect().intersect(self.player.rect()).is_some() {
                self.player.hp -= dmg;
                self.player.invuln = 1.0;
                self.shake = 0.5;
                burst(
                    &mut self.particles,
                    self.player.center(),
                    Color::new(1.0, 0.3, 0.3, 1.0),
                    10,
                );
            }
        }

        let dead: Vec<(Vec2, Kind)> = self
            .enemies
            .iter()
            .filter(|e| e.hp <= 0)
            .map(|e| (e.center(), e.kind))
            .collect();
        self.enemies.retain(|e| e.hp > 0);
        for (c, kind) in dead {
            self.kills += 1;
            if kind == Kind::Boss {
                self.score += 250;
                for i in 0..3 {
                    self.pickups.push(Pickup {
                        pos: c + vec2(i as f32 * 20.0 - 20.0, 0.0),
                        life: 15.0,
                    });
                }
                self.shake = 0.8;
            } else {
                self.score += 10;
                if rand::gen_range(0.0, 1.0) < 0.18 {
                    self.pickups.push(Pickup { pos: c, life: 12.0 });
                }
            }
        }

        for p in &mut self.projectiles {
            p.pos += p.vel * dt;
            p.life -= dt;
        }
        self.projectiles.retain(|p| {
            p.life > 0.0 && !self.world.collides(p.pos.x - 5.0, p.pos.y - 5.0, 10.0, 10.0)
        });
        if self.player.invuln <= 0.0 {
            let pr = self.player.rect();
            let hit = self.projectiles.iter().position(|p| {
                Rect::new(p.pos.x - 5.0, p.pos.y - 5.0, 10.0, 10.0)
                    .intersect(pr)
                    .is_some()
            });
            if let Some(i) = hit {
                let pos = self.projectiles[i].pos;
                self.projectiles.remove(i);
                self.player.hp -= 1;
                self.player.invuln = 1.0;
                self.shake = self.shake.max(0.4);
                burst(&mut self.particles, pos, Color::new(1.0, 0.45, 0.2, 1.0), 8);
            }
        }

        let mut i = 0;
        while i < self.gems.len() {
            let g = self.gems[i];
            if g.distance(self.player.center()) < 30.0 {
                self.gems.remove(i);
                self.score += 50;
                self.shake = self.shake.max(0.2);
                self.player.hp = (self.player.hp + 1).min(self.player.max_hp);
                burst(&mut self.particles, g, Color::new(0.3, 1.0, 1.0, 1.0), 16);
            } else {
                i += 1;
            }
        }

        for p in &mut self.pickups {
            p.life -= dt;
        }
        self.pickups.retain(|p| p.life > 0.0);
        let mut i = 0;
        while i < self.pickups.len() {
            let pu = self.pickups[i].pos;
            if pu.distance(self.player.center()) < 26.0 {
                self.pickups.remove(i);
                self.player.hp = (self.player.hp + 1).min(self.player.max_hp);
                self.score += 5;
                burst(&mut self.particles, pu, Color::new(1.0, 0.4, 0.5, 1.0), 10);
            } else {
                i += 1;
            }
        }

        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            let interval = match self.level {
                1 => 9.0,
                2 => 7.5,
                _ => 6.5,
            };
            self.spawn_timer = interval;
            self.wave += 1;
            let count = (2 + self.wave / 2).min(6);
            let spitter_chance = 0.15 + self.level as f32 * 0.05;
            let elite_chance =
                (0.10 + self.wave as f32 * 0.03 + self.level as f32 * 0.02).min(0.5);
            for _ in 0..count {
                if self.enemies.len() >= MAX_ENEMIES {
                    break;
                }
                if let Some(pos) = find_spawn_pos(&self.world, self.player.center()) {
                    let r = rand::gen_range(0.0, 1.0);
                    let kind = if r < spitter_chance {
                        Kind::Spitter
                    } else if r < spitter_chance + elite_chance {
                        Kind::Elite
                    } else {
                        Kind::Grunt
                    };
                    self.enemies.push(Enemy::new(pos, kind));
                }
            }
        }

        if self.gems.is_empty() {
            if self.level < MAX_LEVEL {
                if self.transition <= 0.0 {
                    self.advance_level();
                }
            } else if !self.boss_spawned {
                self.spawn_boss();
            }
        }

        for p in &mut self.particles {
            p.pos += p.vel * dt;
            p.vel *= 0.92;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn camera(&self) -> Camera2D {
        let vw = screen_width();
        let vh = screen_height();
        let mut target = self.player.center();

        if self.shake > 0.0 {
            let s = self.shake * 10.0;
            target += vec2(rand::gen_range(-s, s), rand::gen_range(-s, s));
        }

        let ww = self.world.world_w();
        let wh = self.world.world_h();
        if ww > vw {
            target.x = target.x.clamp(vw * 0.5, ww - vw * 0.5);
        } else {
            target.x = ww * 0.5;
        }
        if wh > vh {
            target.y = target.y.clamp(vh * 0.5, wh - vh * 0.5);
        } else {
            target.y = wh * 0.5;
        }

        Camera2D {
            zoom: vec2(2.0 / vw, -2.0 / vh),
            target,
            ..Default::default()
        }
    }

    pub fn draw(&self) {
        set_camera(&self.camera());
        clear_background(Color::new(0.10, 0.12, 0.18, 1.0));

        self.world.draw();

        let t = get_time() as f32;
        for g in &self.gems {
            let pulse = (t * 3.0 + g.x * 0.01).sin() * 0.5 + 0.5;
            draw_poly(g.x, g.y, 4, 13.0 + pulse * 2.0, 45.0, Color::new(0.25, 0.9, 0.95, 0.25));
            draw_poly(g.x, g.y, 4, 9.0 + pulse * 2.0, 45.0, Color::new(0.25, 0.9, 0.95, 1.0));
            draw_poly(g.x, g.y, 4, 4.5 + pulse, 45.0, Color::new(0.8, 1.0, 1.0, 0.9));
        }

        for pu in &self.pickups {
            let blink = pu.life < 3.0 && ((pu.life * 8.0) as i32 % 2 == 0);
            if !blink {
                let pulse = (t * 4.0).sin() * 0.5 + 0.5;
                draw_heart_shape(pu.pos.x, pu.pos.y, 9.0 + pulse * 2.0);
            }
        }

        for enemy in &self.enemies {
            enemy.draw();
        }
        self.player.draw();

        for p in &self.projectiles {
            draw_circle(p.pos.x, p.pos.y, 7.0, Color::new(1.0, 0.35, 0.15, 0.25));
            draw_circle(p.pos.x, p.pos.y, 4.5, Color::new(1.0, 0.6, 0.2, 1.0));
            draw_circle(p.pos.x, p.pos.y, 2.2, Color::new(1.0, 0.95, 0.8, 1.0));
        }

        for p in &self.particles {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            draw_circle(
                p.pos.x,
                p.pos.y,
                p.size * a,
                Color::new(p.color.r, p.color.g, p.color.b, a),
            );
        }

        set_default_camera();
    }
}
