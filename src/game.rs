use macroquad::prelude::*;

use std::f32::consts::{PI, TAU};

use crate::cop::Cop;
use crate::input::{self, Input};
use crate::ped::Ped;
use crate::player::Player;
use crate::vehicle::{Ai, CarKind, Vehicle};
use crate::weapons::{self, WEAPONS};
use crate::world::{self, World, TILE};

const STEP_CARS: usize = 12;
const STEP_PEDS: usize = 18;
const MAX_COP_CARS: usize = 5;
const MAX_COPS: usize = 4;

#[derive(Clone, Copy)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub ttl: f32,
    pub from_player: bool,
    pub dmg: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum PickupKind {
    Cash(i32),
    Health,
    Ammo,
}

pub struct Pickup {
    pub pos: Vec2,
    pub kind: PickupKind,
    pub ttl: f32,
}

#[derive(Clone, Copy)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Color,
}

#[derive(Clone, Copy, PartialEq)]
pub enum MissionState {
    Idle,
    CourierGo,
    CourierReturn,
    TaxiGo,
    TaxiDrop,
    Hitman,
    Rampage,
}

pub struct Mission {
    pub state: MissionState,
    pub pos: Vec2,
    pub reward: i32,
    pub timer: f32,
    pub kills: i32,
    pub need: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ShopKind {
    Gun,
    Spray,
    Hospital,
}

pub struct Shop {
    pub pos: Vec2,
    pub kind: ShopKind,
}

pub struct Game {
    pub world: World,
    pub player: Player,
    pub vehicles: Vec<Vehicle>,
    pub peds: Vec<Ped>,
    pub cops: Vec<Cop>,
    pub bullets: Vec<Bullet>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub mission: Mission,
    pub shops: Vec<Shop>,
    pub shop_open: bool,
    pub pending_buy: Option<usize>,
    pub pending_switch: bool,
    pub last_buy: f32,
    pub spray_zone: bool,
    pub spray_done: bool,
    pub heal_zone: bool,
    pub heal_done: bool,
    pub heat: f32,
    pub no_crime: f32,
    pub missions_done: i32,
    pub kills: i32,
    pub time: f32,
    pub shake: f32,
    pub joystick: Option<(u64, Vec2, Vec2)>,
    pub aim_stick: Option<(u64, Vec2, Vec2)>,
    pub cam_rot: f32,
    pub pending_action: bool,
    pub touch_fire: bool,
    pub pause_request: bool,
    pub touched_once: bool,
}

fn wrap_angle(a: f32) -> f32 {
    let mut a = a;
    while a > PI {
        a -= TAU;
    }
    while a < -PI {
        a += TAU;
    }
    a
}

fn wrap_deg(a: f32) -> f32 {
    let mut a = a % 360.0;
    if a > 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}

fn screen_to_world_dir(s: Vec2, cam_rot_deg: f32) -> Vec2 {
    if s.length() < 0.001 {
        return s;
    }
    let r = cam_rot_deg.to_radians();
    let c = vec2(s.x, -s.y);
    let e = vec2(c.x * r.cos() + c.y * r.sin(), -c.x * r.sin() + c.y * r.cos());
    vec2(e.x, -e.y)
}

impl Game {
    pub fn new() -> Game {
        let seed = rand::gen_range(1, 999999);
        let world = World::new(seed);
        let spawn = world.spawn_point();
        let mut game = Game {
            world,
            player: Player::new(spawn),
            vehicles: Vec::new(),
            peds: Vec::new(),
            cops: Vec::new(),
            bullets: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            mission: Mission {
                state: MissionState::Idle,
                pos: spawn,
                reward: 0,
                timer: 4.0,
                kills: 0,
                need: 8,
            },
            shops: vec![
                Shop { pos: spawn + vec2(150.0, 0.0), kind: ShopKind::Gun },
                Shop { pos: spawn + vec2(-150.0, 0.0), kind: ShopKind::Spray },
                Shop { pos: spawn + vec2(0.0, 150.0), kind: ShopKind::Hospital },
            ],
            shop_open: false,
            pending_buy: None,
            pending_switch: false,
            last_buy: 0.0,
            spray_zone: false,
            spray_done: false,
            heal_zone: false,
            heal_done: false,
            heat: 0.0,
            no_crime: 0.0,
            missions_done: 0,
            kills: 0,
            time: 0.0,
            shake: 0.0,
            joystick: None,
            aim_stick: None,
            cam_rot: 90.0,
            pending_action: false,
            touch_fire: false,
            pause_request: false,
            touched_once: false,
        };
        let kinds = [CarKind::Sedan, CarKind::Sports, CarKind::Taxi, CarKind::Moto];
        let offs = [vec2(90.0, 0.0), vec2(-90.0, 0.0), vec2(0.0, 90.0), vec2(0.0, -90.0)];
        for (k, o) in kinds.into_iter().zip(offs) {
            let p = spawn + o;
            if !game.world.collides_box(p.x, p.y, 40.0, 40.0) {
                game.vehicles.push(Vehicle::new(p, rand::gen_range(0.0, TAU), k));
            }
        }
        let amb = game.shops[2].pos + vec2(80.0, 50.0);
        if !game.world.collides_box(amb.x, amb.y, 40.0, 40.0) {
            game.vehicles.push(Vehicle::new(amb, 0.0, CarKind::Ambulance));
        }
        for _ in 0..10 {
            game.spawn_traffic();
        }
        for _ in 0..16 {
            game.spawn_ped();
        }
        for _ in 0..12 {
            game.spawn_pickup(game.world.random_walkable(Some(spawn), 300.0, 2000.0));
        }
        game
    }

    pub fn stars(&self) -> i32 {
        let t = [1.0, 3.0, 6.0, 10.0, 15.0];
        let mut s = 0;
        for (i, th) in t.iter().enumerate() {
            if self.heat >= *th {
                s = (i + 1) as i32;
            }
        }
        s
    }

    fn crime(&mut self, points: f32) {
        self.heat = (self.heat + points).min(20.0);
        self.no_crime = 0.0;
    }

    pub fn night(&self) -> f32 {
        let t = (self.time * TAU / 240.0).sin();
        ((t + 1.0) * 0.5).powi(2) * 0.45
    }

    fn damage_player(&mut self, dmg: f32) {
        if self.player.armor > 0.0 {
            let absorb = (dmg * 0.7).min(self.player.armor);
            self.player.armor -= absorb;
            self.player.hp -= dmg - absorb;
        } else {
            self.player.hp -= dmg;
        }
    }

    pub fn take_pause(&mut self) -> bool {
        let p = self.pause_request;
        self.pause_request = false;
        p
    }

    pub fn handle_touch_frame(&mut self) {
        self.touch_fire = false;
        let ts = touches();
        if ts.is_empty() {
            return;
        }
        self.touched_once = true;
        let w = screen_width();
        let h = screen_height();
        let fc = input::fire_btn_center(w, h);
        let ac = input::action_btn_center(w, h);
        let wc = input::weapon_btn_center(w, h);
        let pb = input::pause_btn_rect(w, h);
        if let Some((id, _, _)) = self.joystick {
            if !ts.iter().any(|t| t.id == id) {
                self.joystick = None;
            }
        }
        if let Some((id, _, _)) = self.aim_stick {
            if !ts.iter().any(|t| t.id == id) {
                self.aim_stick = None;
            }
        }
        for t in &ts {
            let in_fire = (t.position - fc).length() < input::FIRE_BTN_R;
            let in_action = (t.position - ac).length() < input::ACTION_BTN_R;
            let in_weapon = (t.position - wc).length() < input::WEAPON_BTN_R;
            let in_pause = pb.intersect(Rect::new(t.position.x - 2.0, t.position.y - 2.0, 4.0, 4.0)).is_some();
            let in_shop_row = self.shop_open
                && (0..6).any(|i| input::shop_row_rect(w, h, i).intersect(Rect::new(t.position.x - 2.0, t.position.y - 2.0, 4.0, 4.0)).is_some());
            match t.phase {
                TouchPhase::Started => {
                    if in_pause {
                        self.pause_request = true;
                    } else if in_shop_row {
                        for i in 0..6 {
                            if input::shop_row_rect(w, h, i).intersect(Rect::new(t.position.x - 2.0, t.position.y - 2.0, 4.0, 4.0)).is_some() {
                                self.pending_buy = Some(i);
                            }
                        }
                    } else if in_action {
                        self.pending_action = true;
                    } else if in_weapon {
                        self.pending_switch = true;
                    } else if t.position.x < w * 0.5 && self.joystick.is_none() {
                        self.joystick = Some((t.id, t.position, t.position));
                    } else if t.position.x >= w * 0.5 && t.position.y < h - 150.0 && self.aim_stick.is_none() {
                        self.aim_stick = Some((t.id, t.position, t.position));
                    }
                }
                TouchPhase::Ended => {
                    if self.joystick.map_or(false, |(id, _, _)| id == t.id) {
                        self.joystick = None;
                    }
                    if self.aim_stick.map_or(false, |(id, _, _)| id == t.id) {
                        self.aim_stick = None;
                    }
                }
                _ => {
                    if let Some((id, _, cur)) = self.joystick.as_mut() {
                        if *id == t.id {
                            *cur = t.position;
                        }
                    }
                    if let Some((id, _, cur)) = self.aim_stick.as_mut() {
                        if *id == t.id {
                            *cur = t.position;
                        }
                    }
                }
            }
            if in_fire && t.phase != TouchPhase::Ended {
                self.touch_fire = true;
            }
        }
    }

    fn build_input(&mut self) -> Input {
        let mut inp = input::keyboard_input();
        if is_key_pressed(KeyCode::Key1) {
            self.player.weapon = 0;
        }
        if is_key_pressed(KeyCode::Key2) {
            self.player.weapon = 1;
        }
        if is_key_pressed(KeyCode::Key3) {
            self.player.weapon = 2;
        }
        if is_key_pressed(KeyCode::Key4) {
            self.player.weapon = 3;
        }
        if self.pending_switch {
            self.player.weapon = (self.player.weapon + 1) % WEAPONS.len();
            self.pending_switch = false;
        }
        let in_car = self.player.in_car.is_some();
        if let Some((_, anchor, cur)) = self.joystick {
            let d = cur - anchor;
            if d.length() > 8.0 {
                let n = d.normalize_or_zero() * (d.length() / 60.0).min(1.0);
                inp.dir = n;
            }
        }
        if !in_car {
            inp.dir = screen_to_world_dir(inp.dir, self.cam_rot);
            if let Some((_, anchor, cur)) = self.aim_stick {
                let d = cur - anchor;
                if d.length() > 14.0 {
                    let n = d.normalize_or_zero();
                    let world = screen_to_world_dir(n, self.cam_rot);
                    self.player.facing = world.y.atan2(world.x);
                    inp.fire = true;
                }
            }
        }
        if self.touch_fire {
            inp.fire = true;
        }
        if self.pending_action {
            inp.action = true;
            self.pending_action = false;
        }
        inp
    }

    fn spawn_traffic(&mut self) {
        if let Some((p, angle)) = self.world.random_road_lane(self.player.pos, 700.0, 1400.0) {
            let kind = match rand::gen_range(0, 12) {
                0..=2 => CarKind::Taxi,
                3..=4 => CarKind::Sports,
                5 => CarKind::Van,
                6 => CarKind::Truck,
                7 => CarKind::Moto,
                8 => CarKind::Ambulance,
                _ => CarKind::Sedan,
            };
            let mut v = Vehicle::new(p, angle, kind);
            let dir = if angle.abs() < 0.1 {
                0
            } else if (angle - PI / 2.0).abs() < 0.1 {
                1
            } else if (angle - PI).abs() < 0.1 {
                2
            } else {
                3
            };
            v.ai = Ai::Traffic {
                dir,
                was_inter: false,
                panic: 0.0,
            };
            v.speed = 90.0;
            self.vehicles.push(v);
        }
    }

    fn spawn_ped(&mut self) {
        let p = self.world.random_walkable(Some(self.player.pos), 400.0, 1200.0);
        let mut ped = Ped::new(p);
        if rand::gen_range(0, 100) < 12 {
            ped.mark_gang();
        }
        self.peds.push(ped);
    }

    fn buy(&mut self, i: usize) {
        match i {
            0..=3 => {
                let wd = WEAPONS[i];
                if self.player.money >= wd.price {
                    self.player.money -= wd.price;
                    self.player.ammo[i] += wd.pack;
                    self.player.weapon = i;
                }
            }
            4 => {
                if self.player.money >= weapons::ARMOR_PRICE && self.player.armor < 99.0 {
                    self.player.money -= weapons::ARMOR_PRICE;
                    self.player.armor = 100.0;
                }
            }
            _ => {
                if self.player.money >= weapons::HEAL_PRICE && self.player.hp < 99.0 {
                    self.player.money -= weapons::HEAL_PRICE;
                    self.player.hp = 100.0;
                }
            }
        }
    }

    fn spawn_pickup(&mut self, p: Vec2) {
        let kind = match rand::gen_range(0, 10) {
            0..=3 => PickupKind::Cash(rand::gen_range(20, 60)),
            4..=6 => PickupKind::Health,
            _ => PickupKind::Ammo,
        };
        self.pickups.push(Pickup { pos: p, kind, ttl: 40.0 });
    }

    fn spawn_police(&mut self) {
        if let Some((p, angle)) = self.world.random_road_lane(self.player.pos, 700.0, 1200.0) {
            let mut v = Vehicle::new(p, angle, CarKind::Police);
            v.ai = Ai::Police;
            self.vehicles.push(v);
        }
    }

    fn spawn_foot_cop(&mut self) {
        let p = self.world.random_walkable(Some(self.player.pos), 450.0, 800.0);
        self.cops.push(Cop::new(p));
    }

    fn scare(&mut self, pos: Vec2, radius: f32) {
        for p in self.peds.iter_mut() {
            if (p.pos - pos).length() < radius {
                p.scare(pos);
            }
        }
        for v in self.vehicles.iter_mut() {
            if let Ai::Traffic { panic, .. } = &mut v.ai {
                if (v.pos - pos).length() < radius {
                    *panic = 3.0;
                }
            }
        }
    }

    fn blood(&mut self, pos: Vec2) {
        for _ in 0..8 {
            let a = rand::gen_range(0.0, TAU);
            let s = rand::gen_range(20.0, 90.0);
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos(), a.sin()) * s,
                life: 0.5,
                max_life: 0.5,
                size: rand::gen_range(2.0, 4.5),
                color: color_u8!(150, 20, 20, 255),
            });
        }
    }

    fn sparks(&mut self, pos: Vec2) {
        for _ in 0..7 {
            let a = rand::gen_range(0.0, TAU);
            let s = rand::gen_range(40.0, 160.0);
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos(), a.sin()) * s,
                life: 0.3,
                max_life: 0.3,
                size: rand::gen_range(1.5, 3.0),
                color: color_u8!(255, 210, 90, 255),
            });
        }
    }

    fn kill_ped(&mut self, i: usize, by_player: bool) {
        let pos = self.peds[i].pos;
        let was_target = self.peds[i].target;
        let was_gang = self.peds[i].gang;
        self.blood(pos);
        if was_gang || rand::gen_range(0.0, 1.0) < 0.6 {
            self.pickups.push(Pickup {
                pos,
                kind: PickupKind::Cash(if was_gang { rand::gen_range(20, 60) } else { rand::gen_range(5, 30) }),
                ttl: 25.0,
            });
        }
        if was_gang && rand::gen_range(0.0, 1.0) < 0.3 {
            self.pickups.push(Pickup { pos: pos + vec2(8.0, 0.0), kind: PickupKind::Ammo, ttl: 25.0 });
        }
        self.peds.remove(i);
        if by_player {
            self.kills += 1;
            self.crime(2.0);
            if self.mission.state == MissionState::Rampage {
                self.mission.kills += 1;
            }
            if was_target && self.mission.state == MissionState::Hitman {
                self.player.money += 800;
                self.missions_done += 1;
                self.mission.state = MissionState::Idle;
                self.mission.timer = 8.0;
            }
        }
        self.scare(pos, 350.0);
    }

    fn eject_player(&mut self, at: Vec2) {
        self.player.in_car = None;
        self.player.pos = at + vec2(0.0, 34.0);
        if self.world.collides_box(self.player.pos.x, self.player.pos.y, 20.0, 20.0) {
            self.player.pos = at - vec2(0.0, 34.0);
        }
        if self.world.collides_box(self.player.pos.x, self.player.pos.y, 20.0, 20.0) {
            self.player.pos = at;
        }
        self.player.invuln = 1.2;
    }

    fn remove_vehicle(&mut self, i: usize) {
        self.vehicles.remove(i);
        if let Some(c) = self.player.in_car {
            if c == i {
                self.player.in_car = None;
            } else if c > i {
                self.player.in_car = Some(c - 1);
            }
        }
    }

    fn explosion(&mut self, pos: Vec2, by_player: bool) {
        for _ in 0..26 {
            let a = rand::gen_range(0.0, TAU);
            let s = rand::gen_range(40.0, 260.0);
            let c = if rand::gen_range(0.0, 1.0) < 0.5 {
                color_u8!(255, 140, 30, 255)
            } else {
                color_u8!(90, 90, 95, 255)
            };
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos(), a.sin()) * s,
                life: rand::gen_range(0.4, 0.9),
                max_life: 0.9,
                size: rand::gen_range(3.0, 7.0),
                color: c,
            });
        }
        self.shake = self.shake.max(1.0);
        self.scare(pos, 600.0);
        let mut dead_peds = Vec::new();
        for (i, p) in self.peds.iter().enumerate() {
            if (p.pos - pos).length() < 130.0 {
                dead_peds.push(i);
            }
        }
        for (n, i) in dead_peds.into_iter().enumerate() {
            self.kill_ped(i - n, by_player);
        }
        let mut dead_cops = Vec::new();
        for (i, c) in self.cops.iter().enumerate() {
            if (c.pos - pos).length() < 130.0 {
                dead_cops.push(i);
            }
        }
        for (n, i) in dead_cops.into_iter().enumerate() {
            self.cops.remove(i - n);
            self.kills += 1;
        }
        if self.player.in_car.is_none() {
            let d = (self.player.pos - pos).length();
            if d < 140.0 && self.player.invuln <= 0.0 {
                self.damage_player((1.0 - d / 140.0) * 75.0);
                self.player.invuln = 0.6;
            }
        }
        for v in self.vehicles.iter_mut() {
            let d = (v.pos - pos).length();
            if d < 140.0 {
                v.hp -= (1.0 - d / 140.0) * 70.0;
            }
        }
        if by_player {
            self.crime(2.0);
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.no_crime += dt;
        if self.no_crime > 6.0 {
            self.heat = (self.heat - dt * 0.35).max(0.0);
        }
        let inp = self.build_input();
        let stars = self.stars();

        if let Some(i) = self.player.in_car {
            let throttle = -inp.dir.y;
            let steer = inp.dir.x;
            let mut handbrake = false;
            if inp.fire {
                handbrake = true;
            }
            if handbrake {
                self.vehicles[i].speed *= (1.0 - 3.0 * dt).max(0.0);
            }
            let bumped = self.vehicles[i].drive(dt, &self.world, if handbrake { 0.0 } else { throttle }, steer);
            if bumped {
                self.shake = self.shake.max(0.4);
                self.sparks(self.vehicles[i].pos);
            }
            if self.vehicles[i].hp < 35.0 && rand::gen_range(0.0, 1.0) < dt * 8.0 {
                self.particles.push(Particle {
                    pos: self.vehicles[i].pos,
                    vel: vec2(0.0, -20.0),
                    life: 0.7,
                    max_life: 0.7,
                    size: 5.0,
                    color: Color::new(0.3, 0.3, 0.3, 0.6),
                });
            }
            self.player.pos = self.vehicles[i].pos;
            self.player.fire_cd = 0.1;
        } else {
            self.player.update_foot(dt, &self.world, inp.dir, inp.sprint);
            if inp.fire && self.player.fire_cd <= 0.0 && self.player.ammo[self.player.weapon] > 0 {
                let m = self.player.muzzle();
                let wd = WEAPONS[self.player.weapon];
                for _ in 0..wd.pellets {
                    let a = self.player.facing + rand::gen_range(-wd.spread, wd.spread);
                    self.bullets.push(Bullet {
                        pos: m,
                        vel: vec2(a.cos(), a.sin()) * 650.0,
                        ttl: 0.8,
                        from_player: true,
                        dmg: wd.dmg,
                    });
                }
                self.player.fire_cd = wd.rate;
                self.player.ammo[self.player.weapon] -= 1;
                self.particles.push(Particle {
                    pos: m,
                    vel: vec2(0.0, 0.0),
                    life: 0.08,
                    max_life: 0.08,
                    size: 5.0,
                    color: color_u8!(255, 230, 120, 255),
                });
                self.shake = self.shake.max(0.15);
                self.crime(0.2);
                self.scare(m, 400.0);
            }
        }

        if inp.action {
            if let Some(i) = self.player.in_car {
                let at = self.vehicles[i].pos;
                let ang = self.vehicles[i].angle;
                let side = vec2(-(ang - PI / 2.0).cos(), -(ang - PI / 2.0).sin()) * 34.0;
                self.eject_player(at);
                if self.world.collides_box(self.player.pos.x, self.player.pos.y, 20.0, 20.0) {
                    self.player.pos = at - side;
                }
                self.vehicles[i].ai = Ai::None;
            } else {
                let mut best: Option<usize> = None;
                let mut bd = 65.0;
                for (i, v) in self.vehicles.iter().enumerate() {
                    if v.ai == Ai::Police {
                        continue;
                    }
                    let d = (v.pos - self.player.pos).length();
                    if d < bd {
                        bd = d;
                        best = Some(i);
                    }
                }
                if let Some(i) = best {
                    let was_traffic = matches!(self.vehicles[i].ai, Ai::Traffic { .. });
                    if was_traffic {
                        let at = self.vehicles[i].pos + vec2(0.0, 34.0);
                        let mut p = Ped::new(at);
                        p.scare(self.player.pos);
                        self.peds.push(p);
                        self.crime(1.0);
                    }
                    self.vehicles[i].ai = Ai::None;
                    self.player.in_car = Some(i);
                }
            }
        }

        let player_pos = self.player.pos;
        let in_car = self.player.in_car.is_some();

        for i in 0..self.vehicles.len() {
            if Some(i) == self.player.in_car {
                continue;
            }
            let ai = self.vehicles[i].ai;
            match ai {
                Ai::Traffic { .. } => {
                    let (mut dir, mut was_inter, mut panic) = match self.vehicles[i].ai {
                        Ai::Traffic { dir, was_inter, panic } => (dir, was_inter, panic),
                        _ => (0, false, 0.0),
                    };
                    let pos = self.vehicles[i].pos;
                    let tx = (pos.x / TILE) as usize;
                    let ty = (pos.y / TILE) as usize;
                    let inter = world::on_road_x(tx) && world::on_road_y(ty);
                    if inter && !was_inter {
                        if rand::gen_range(0.0, 1.0) < 0.4 {
                            let straight = dir;
                            let right = (dir + 1) % 4;
                            let left = (dir + 3) % 4;
                            let r = rand::gen_range(0.0, 1.0);
                            let mut cand = if r < 0.55 {
                                straight
                            } else if r < 0.8 {
                                right
                            } else {
                                left
                            };
                            let ahead = pos + world::dir_vec(cand) * 6.0 * TILE;
                            if ahead.x < 2.0 * TILE
                                || ahead.y < 2.0 * TILE
                                || ahead.x > world::WORLD_W - 2.0 * TILE
                                || ahead.y > world::WORLD_H - 2.0 * TILE
                            {
                                cand = straight;
                                let ahead2 = pos + world::dir_vec(cand) * 6.0 * TILE;
                                if ahead2.x < 2.0 * TILE
                                    || ahead2.y < 2.0 * TILE
                                    || ahead2.x > world::WORLD_W - 2.0 * TILE
                                    || ahead2.y > world::WORLD_H - 2.0 * TILE
                                {
                                    cand = (cand + 2) % 4;
                                }
                            }
                            dir = cand;
                        }
                    }
                    was_inter = inter;
                    panic = (panic - dt).max(0.0);
                    self.vehicles[i].ai = Ai::Traffic { dir, was_inter, panic };

                    let base_x = (tx / world::BLOCK) * world::BLOCK;
                    let base_y = (ty / world::BLOCK) * world::BLOCK;
                    let (target_angle, lane_coord, horiz) = match dir {
                        0 => (0.0, (base_y + 1) as f32 * TILE + TILE * 0.5, true),
                        1 => (PI / 2.0, base_x as f32 * TILE + TILE * 0.5, false),
                        2 => (PI, base_y as f32 * TILE + TILE * 0.5, true),
                        _ => (-PI / 2.0, (base_x + 1) as f32 * TILE + TILE * 0.5, false),
                    };
                    let sign = [1.0, -1.0, -1.0, 1.0][dir as usize];
                    let lat = if horiz {
                        (lane_coord - pos.y) * sign
                    } else {
                        (lane_coord - pos.x) * sign
                    };
                    let heading = wrap_angle(target_angle - self.vehicles[i].angle);
                    let steer = ((heading * 2.0).clamp(-1.2, 1.2) + (lat * 0.04).clamp(-0.7, 0.7)).clamp(-1.5, 1.5);
                    let f = self.vehicles[i].forward();
                    let probe = pos + f * (50.0 + self.vehicles[i].speed.abs() * 0.25);
                    let mut throttle = if panic > 0.0 { 1.0 } else { 0.42 };
                    if self.vehicles[i].speed.abs() > 120.0 {
                        throttle = 0.0;
                    }
                    for (j, ov) in self.vehicles.iter().enumerate() {
                        if j != i && (ov.pos - probe).length() < 42.0 {
                            throttle = -1.0;
                        }
                    }
                    if !in_car && (player_pos - probe).length() < 34.0 {
                        throttle = -1.0;
                    }
                    for p in self.peds.iter() {
                        if (p.pos - probe).length() < 30.0 {
                            throttle = -1.0;
                        }
                    }
                    for c in self.cops.iter() {
                        if (c.pos - probe).length() < 30.0 {
                            throttle = -1.0;
                        }
                    }
                    if self.vehicles[i].drive(dt, &self.world, throttle, steer) {
                        self.sparks(self.vehicles[i].pos);
                    }
                }
                Ai::Police => {
                    let pos = self.vehicles[i].pos;
                    let to = player_pos - pos;
                    let dist = to.length();
                    let desired = to.y.atan2(to.x);
                    let steer = (wrap_angle(desired - self.vehicles[i].angle) * 2.5).clamp(-1.4, 1.4);
                    let throttle = if dist < 90.0 { 0.15 } else { 1.0 };
                    self.vehicles[i].siren += dt;
                    self.vehicles[i].fire_timer -= dt;
                    if dist < 340.0 && self.vehicles[i].fire_timer <= 0.0 {
                        let a = desired + rand::gen_range(-0.15, 0.15);
                        self.bullets.push(Bullet {
                            pos: pos + vec2(a.cos(), a.sin()) * 24.0,
                            vel: vec2(a.cos(), a.sin()) * 650.0,
                            ttl: 0.9,
                            from_player: false,
                            dmg: 8.0,
                        });
                        self.vehicles[i].fire_timer = (1.1 - stars as f32 * 0.12).max(0.45);
                    }
                    if self.vehicles[i].drive(dt, &self.world, throttle, steer) {
                        self.sparks(self.vehicles[i].pos);
                    }
                }
                Ai::None => {
                    if self.vehicles[i].speed.abs() > 1.0 {
                        if self.vehicles[i].drive(dt, &self.world, 0.0, 0.0) {
                            self.sparks(self.vehicles[i].pos);
                        }
                    }
                }
            }
        }

        for i in 0..self.vehicles.len() {
            for j in (i + 1)..self.vehicles.len() {
                let d = self.vehicles[j].pos - self.vehicles[i].pos;
                let dist = d.length();
                if dist < 38.0 && dist > 0.01 {
                    let push = d / dist * (38.0 - dist) * 0.5;
                    self.vehicles[i].pos -= push;
                    self.vehicles[j].pos += push;
                    let rel = (self.vehicles[i].speed - self.vehicles[j].speed).abs();
                    if rel > 60.0 {
                        self.vehicles[i].hp -= rel * 0.03;
                        self.vehicles[j].hp -= rel * 0.03;
                        self.sparks((self.vehicles[i].pos + self.vehicles[j].pos) * 0.5);
                        if Some(i) == self.player.in_car || Some(j) == self.player.in_car {
                            self.shake = self.shake.max(0.5);
                        }
                    }
                    self.vehicles[i].speed *= 0.6;
                    self.vehicles[j].speed *= 0.6;
                }
            }
        }

        let mut i = 0;
        while i < self.peds.len() {
            let gang = self.peds[i].gang;
            if gang {
                let d = (self.peds[i].pos - player_pos).length();
                self.peds[i].fire_timer -= dt;
                if d < 280.0 {
                    self.peds[i].chase(dt, &self.world, player_pos, 100.0);
                    if self.peds[i].fire_timer <= 0.0 && d < 260.0 {
                        let to = player_pos - self.peds[i].pos;
                        let a = to.y.atan2(to.x) + rand::gen_range(-0.16, 0.16);
                        self.bullets.push(Bullet {
                            pos: self.peds[i].pos,
                            vel: vec2(a.cos(), a.sin()) * 650.0,
                            ttl: 0.9,
                            from_player: false,
                            dmg: 5.0,
                        });
                        self.peds[i].fire_timer = 1.4;
                    }
                } else {
                    self.peds[i].update(dt, &self.world);
                }
            } else {
                self.peds[i].update(dt, &self.world);
            }
            let mut killer: Option<usize> = None;
            let veh_r = |vi: usize| self.vehicles[vi].radius + 6.0;
            for (vi, v) in self.vehicles.iter().enumerate() {
                if v.speed.abs() > 70.0 && (v.pos - self.peds[i].pos).length() < veh_r(vi) {
                    killer = Some(vi);
                    break;
                }
            }
            if let Some(vi) = killer {
                let by_player = Some(vi) == self.player.in_car;
                self.kill_ped(i, by_player);
            } else {
                i += 1;
            }
        }

        if !in_car {
            let mut hit: Option<(Vec2, f32)> = None;
            for v in self.vehicles.iter() {
                if v.speed.abs() > 60.0 && (v.pos - self.player.pos).length() < 26.0 && self.player.invuln <= 0.0 {
                    hit = Some((self.player.pos, v.speed.abs() * 0.25));
                    break;
                }
            }
            if let Some((pos, dmg)) = hit {
                self.damage_player(dmg.min(45.0));
                self.player.invuln = 0.7;
                self.player.pos += vec2(0.0, 30.0);
                self.shake = self.shake.max(0.5);
                self.blood(pos);
            }
        }

        let mut i = 0;
        while i < self.bullets.len() {
            let vel = self.bullets[i].vel;
            self.bullets[i].pos += vel * dt;
            self.bullets[i].ttl -= dt;
            let b = self.bullets[i];
            let mut remove = b.ttl <= 0.0 || self.world.solid_px(b.pos.x, b.pos.y);
            if remove {
                self.sparks(b.pos);
            }
            if !remove && b.from_player {
                let mut j = 0;
                while j < self.peds.len() {
                    if (self.peds[j].pos - b.pos).length() < 11.0 {
                        self.kill_ped(j, true);
                        remove = true;
                        break;
                    }
                    j += 1;
                }
            }
            if !remove && b.from_player {
                let mut j = 0;
                while j < self.cops.len() {
                    if (self.cops[j].pos - b.pos).length() < 12.0 {
                        self.cops[j].hp -= 34.0;
                        if self.cops[j].hp <= 0.0 {
                            self.blood(b.pos);
                            if rand::gen_range(0.0, 1.0) < 0.7 {
                                self.pickups.push(Pickup { pos: self.cops[j].pos, kind: PickupKind::Ammo, ttl: 25.0 });
                            }
                            if rand::gen_range(0.0, 1.0) < 0.4 {
                                self.pickups.push(Pickup { pos: self.cops[j].pos + vec2(10.0, 0.0), kind: PickupKind::Cash(40), ttl: 25.0 });
                            }
                            self.cops.remove(j);
                            self.kills += 1;
                            self.crime(3.0);
                        }
                        remove = true;
                        break;
                    }
                    j += 1;
                }
            }
            if !remove && b.from_player {
                for (j, v) in self.vehicles.iter().enumerate() {
                    if Some(j) == self.player.in_car {
                        continue;
                    }
                    if (v.pos - b.pos).length() < 22.0 {
                        remove = true;
                        break;
                    }
                }
                if remove {
                    if let Some(j) = self.vehicles.iter().position(|v| (v.pos - b.pos).length() < 22.0) {
                        let was_police = self.vehicles[j].kind == CarKind::Police;
                        self.vehicles[j].hp -= 8.0;
                        self.sparks(b.pos);
                        if was_police && self.vehicles[j].hp <= 0.0 {
                            self.crime(3.0);
                        }
                    }
                }
            }
            if !remove && !b.from_player && !in_car && self.player.invuln <= 0.0 {
                if (self.player.pos - b.pos).length() < 11.0 {
                    self.damage_player(b.dmg);
                    self.player.invuln = 0.35;
                    self.blood(self.player.pos);
                    self.shake = self.shake.max(0.3);
                    remove = true;
                }
            }
            if remove {
                self.bullets.remove(i);
            } else {
                i += 1;
            }
        }

        let mut i = 0;
        while i < self.cops.len() {
            self.cops[i].update(dt, &self.world, player_pos);
            if self.cops[i].fire_timer <= 0.0 && (self.cops[i].pos - player_pos).length() < 380.0 {
                let to = player_pos - self.cops[i].pos;
                let a = to.y.atan2(to.x) + rand::gen_range(-0.12, 0.12);
                self.bullets.push(Bullet {
                    pos: self.cops[i].pos,
                    vel: vec2(a.cos(), a.sin()) * 650.0,
                    ttl: 0.9,
                    from_player: false,
                    dmg: 8.0,
                });
                self.cops[i].fire_timer = 1.0;
            }
            i += 1;
        }

        let dead_vehicles: Vec<usize> = self
            .vehicles
            .iter()
            .enumerate()
            .filter(|(_, v)| v.hp <= 0.0)
            .map(|(i, _)| i)
            .collect();
        for &i in dead_vehicles.iter().rev() {
            let pos = self.vehicles[i].pos;
            let police = self.vehicles[i].kind == CarKind::Police;
            if Some(i) == self.player.in_car {
                self.eject_player(pos);
                self.player.hp -= 65.0;
            }
            self.explosion(pos, true);
            if police {
                self.crime(2.0);
            }
            self.remove_vehicle(i);
        }

        let mut i = 0;
        while i < self.pickups.len() {
            self.pickups[i].ttl -= dt;
            let kind = self.pickups[i].kind;
            if (self.pickups[i].pos - player_pos).length() < 26.0 {
                match kind {
                    PickupKind::Cash(n) => self.player.money += n,
                    PickupKind::Health => self.player.hp = (self.player.hp + 35.0).min(100.0),
                    PickupKind::Ammo => self.player.ammo[self.player.weapon] += 30,
                }
                self.particles.push(Particle {
                    pos: self.pickups[i].pos,
                    vel: vec2(0.0, -30.0),
                    life: 0.4,
                    max_life: 0.4,
                    size: 4.0,
                    color: color_u8!(255, 255, 180, 255),
                });
                self.pickups.remove(i);
            } else if self.pickups[i].ttl <= 0.0 {
                self.pickups.remove(i);
            } else {
                i += 1;
            }
        }

        match self.mission.state {
            MissionState::Idle => {
                self.mission.timer -= dt;
                if self.mission.timer <= 0.0 {
                    match rand::gen_range(0, 4) {
                        0 => {
                            self.mission.pos = self.world.random_walkable(Some(player_pos), 500.0, 1400.0);
                            self.mission.state = MissionState::CourierGo;
                        }
                        1 => {
                            self.mission.pos = self.world.random_walkable(Some(player_pos), 600.0, 1400.0);
                            self.mission.state = MissionState::TaxiGo;
                        }
                        2 => {
                            let p = self.world.random_walkable(Some(player_pos), 600.0, 1000.0);
                            let mut t = Ped::new(p);
                            t.target = true;
                            self.peds.push(t);
                            self.mission.state = MissionState::Hitman;
                        }
                        _ => {
                            self.mission.pos = self.world.random_walkable(Some(player_pos), 400.0, 900.0);
                            for _ in 0..10 {
                                let g = self.world.random_walkable(Some(self.mission.pos), 60.0, 350.0);
                                let mut ped = Ped::new(g);
                                ped.mark_gang();
                                self.peds.push(ped);
                            }
                            self.mission.kills = 0;
                            self.mission.need = 8;
                            self.mission.timer = 40.0;
                            self.mission.state = MissionState::Rampage;
                        }
                    }
                }
            }
            MissionState::CourierGo => {
                if (self.mission.pos - player_pos).length() < 45.0 {
                    self.mission.pos = self.world.random_walkable(Some(player_pos), 500.0, 1400.0);
                    self.mission.reward = 350 + rand::gen_range(0, 200);
                    self.mission.state = MissionState::CourierReturn;
                }
            }
            MissionState::CourierReturn => {
                if (self.mission.pos - player_pos).length() < 45.0 {
                    self.player.money += self.mission.reward;
                    self.missions_done += 1;
                    self.mission.state = MissionState::Idle;
                    self.mission.timer = 8.0;
                }
            }
            MissionState::TaxiGo => {
                if (self.mission.pos - player_pos).length() < 50.0 && in_car {
                    self.mission.pos = self.world.random_walkable(Some(player_pos), 600.0, 1500.0);
                    self.mission.reward = 250 + ((self.mission.pos - player_pos).length() / 10.0) as i32;
                    self.mission.state = MissionState::TaxiDrop;
                }
            }
            MissionState::TaxiDrop => {
                if (self.mission.pos - player_pos).length() < 50.0 && in_car {
                    self.player.money += self.mission.reward;
                    self.missions_done += 1;
                    self.mission.state = MissionState::Idle;
                    self.mission.timer = 8.0;
                }
            }
            MissionState::Hitman => {
                if let Some(t) = self.peds.iter().find(|p| p.target) {
                    self.mission.pos = t.pos;
                } else {
                    self.mission.state = MissionState::Idle;
                    self.mission.timer = 4.0;
                }
            }
            MissionState::Rampage => {
                self.mission.timer -= dt;
                if self.mission.kills >= self.mission.need {
                    self.player.money += 1000;
                    self.missions_done += 1;
                    self.mission.state = MissionState::Idle;
                    self.mission.timer = 8.0;
                } else if self.mission.timer <= 0.0 {
                    self.mission.state = MissionState::Idle;
                    self.mission.timer = 8.0;
                }
            }
        }

        self.shop_open = !in_car
            && (player_pos - self.shops[0].pos).length() < 85.0;
        if self.shop_open {
            for (k, key) in [
                (0usize, KeyCode::Key1),
                (1, KeyCode::Key2),
                (2, KeyCode::Key3),
                (3, KeyCode::Key4),
                (4, KeyCode::Key5),
                (5, KeyCode::Key6),
            ] {
                if is_key_pressed(key) {
                    self.pending_buy = Some(k);
                }
            }
            if let Some(i) = self.pending_buy.take() {
                if self.time - self.last_buy > 0.2 {
                    self.last_buy = self.time;
                    self.buy(i);
                }
            }
        } else {
            self.pending_buy = None;
        }
        let in_spray = in_car && (player_pos - self.shops[1].pos).length() < 95.0;
        if in_spray && !self.spray_zone && !self.spray_done && self.player.money >= weapons::SPRAY_PRICE {
            let car_hp = self.vehicles[self.player.in_car.unwrap()].hp;
            if self.heat > 0.01 || car_hp < 99.0 {
                self.player.money -= weapons::SPRAY_PRICE;
                self.heat = 0.0;
                self.no_crime = 0.0;
                self.vehicles[self.player.in_car.unwrap()].hp = 999.0;
                self.spray_done = true;
                let mut i = self.vehicles.len();
                while i > 0 {
                    i -= 1;
                    if self.vehicles[i].ai == Ai::Police {
                        self.remove_vehicle(i);
                    }
                }
                self.cops.clear();
                for _ in 0..14 {
                    let a = rand::gen_range(0.0, TAU);
                    self.particles.push(Particle {
                        pos: player_pos,
                        vel: vec2(a.cos(), a.sin()) * rand::gen_range(40.0, 140.0),
                        life: 0.6,
                        max_life: 0.6,
                        size: 4.0,
                        color: color_u8!(255, 120, 200, 255),
                    });
                }
            }
        }
        if !in_spray {
            self.spray_done = false;
        }
        self.spray_zone = in_spray;
        let in_hosp = !in_car && (player_pos - self.shops[2].pos).length() < 80.0;
        if in_hosp && !self.heal_zone && !self.heal_done
            && self.player.hp < 99.0 && self.player.money >= weapons::HOSPITAL_PRICE
        {
            self.player.money -= weapons::HOSPITAL_PRICE;
            self.player.hp = 100.0;
            self.heal_done = true;
        }
        if !in_hosp {
            self.heal_done = false;
        }
        self.heal_zone = in_hosp;

        let stars = self.stars();
        let police_count = self.vehicles.iter().filter(|v| v.ai == Ai::Police).count();
        if police_count < (stars as usize).min(MAX_COP_CARS) {
            self.spawn_police();
        }
        if stars >= 3 && self.cops.len() < ((stars - 2) as usize).min(MAX_COPS) && rand::gen_range(0.0, 1.0) < dt * 0.5 {
            self.spawn_foot_cop();
        }

        let mut i = self.vehicles.len();
        while i > 0 {
            i -= 1;
            if Some(i) == self.player.in_car {
                continue;
            }
            let d = (self.vehicles[i].pos - player_pos).length();
            let is_traffic = matches!(self.vehicles[i].ai, Ai::Traffic { .. });
            if (is_traffic && d > 1800.0) || (self.vehicles[i].ai == Ai::None && d > 2400.0) {
                self.remove_vehicle(i);
            }
        }
        let traffic_count = self.vehicles.iter().filter(|v| matches!(v.ai, Ai::Traffic { .. })).count();
        if traffic_count < STEP_CARS {
            self.spawn_traffic();
        }
        let mut i = self.peds.len();
        while i > 0 {
            i -= 1;
            if !self.peds[i].target && (self.peds[i].pos - player_pos).length() > 1600.0 {
                self.peds.remove(i);
            }
        }
        if self.peds.len() < STEP_PEDS {
            self.spawn_ped();
        }
        let mut i = self.cops.len();
        while i > 0 {
            i -= 1;
            if (self.cops[i].pos - player_pos).length() > 1500.0 {
                self.cops.remove(i);
            }
        }

        for p in self.particles.iter_mut() {
            p.pos += p.vel * dt;
            p.vel *= 1.0 - 2.0 * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        self.shake = (self.shake - dt * 2.5).max(0.0);
        let facing = if let Some(i) = self.player.in_car {
            self.vehicles[i].angle
        } else {
            self.player.facing
        };
        let target_rot = (facing + PI / 2.0).to_degrees();
        self.cam_rot += wrap_deg(target_rot - self.cam_rot) * (4.0 * dt).clamp(0.0, 1.0);
        self.cam_rot = (self.cam_rot + 360.0) % 360.0;
    }

    fn camera(&self) -> Camera2D {
        let vw = screen_width();
        let vh = screen_height();
        let mut z = 2.0;
        let mut lead = vec2(self.player.facing.cos(), self.player.facing.sin()) * 60.0;
        if let Some(i) = self.player.in_car {
            z = 2.0 - (self.vehicles[i].speed.abs() / 330.0 * 0.4).min(0.4);
            lead = self.vehicles[i].forward() * (self.vehicles[i].speed.abs() * 0.4).min(240.0);
        }
        let zoom = vec2(z / vw, -z / vh);
        let half_w = vw / z;
        let half_h = vh / z;
        let margin = (half_w * half_w + half_h * half_h).sqrt();
        let mut target = self.player.pos + lead;
        target.x = target.x.clamp(margin, world::WORLD_W - margin);
        target.y = target.y.clamp(margin, world::WORLD_H - margin);
        let sx = (rand::gen_range(-1.0, 1.0)) * self.shake * 6.0;
        let sy = (rand::gen_range(-1.0, 1.0)) * self.shake * 6.0;
        Camera2D {
            zoom,
            target: target + vec2(sx, sy),
            rotation: self.cam_rot,
            ..Default::default()
        }
    }

    pub fn draw(&self) {
        let cam = self.camera();
        set_camera(&cam);
        clear_background(color_u8!(28, 28, 32, 255));
        let vw = screen_width();
        let vh = screen_height();
        let z = cam.zoom.x * vw;
        let view = Rect::new(
            cam.target.x - 1.5 * vw / z,
            cam.target.y - 1.5 * vh / z,
            3.0 * vw / z,
            3.0 * vh / z,
        );
        let night = self.night();
        self.world.draw(view, night);

        let pulse = (self.time * 4.0).sin() * 0.5 + 0.5;
        for s in &self.shops {
            let col = match s.kind {
                ShopKind::Gun => color_u8!(255, 150, 30, 255),
                ShopKind::Spray => color_u8!(255, 120, 200, 255),
                ShopKind::Hospital => color_u8!(240, 240, 240, 255),
            };
            draw_rectangle(s.pos.x - 32.0, s.pos.y - 22.0, 64.0, 44.0, color_u8!(35, 35, 42, 255));
            draw_rectangle_lines(s.pos.x - 32.0, s.pos.y - 22.0, 64.0, 44.0, 2.0, col);
            draw_circle(s.pos.x, s.pos.y, 40.0 + pulse * 5.0, Color::new(col.r, col.g, col.b, 0.10 + pulse * 0.08));
            let label = match s.kind {
                ShopKind::Gun => "GUN SHOP",
                ShopKind::Spray => "PAY'N'SPRAY",
                ShopKind::Hospital => "HOSPITAL",
            };
            draw_text(label, s.pos.x - 34.0, s.pos.y - 30.0, 15.0, col);
        }
        match self.mission.state {
            MissionState::CourierGo | MissionState::TaxiGo => {
                draw_circle(self.mission.pos.x, self.mission.pos.y, 30.0 + pulse * 6.0, Color::new(1.0, 0.9, 0.2, 0.25));
                draw_circle_lines(self.mission.pos.x, self.mission.pos.y, 30.0 + pulse * 6.0, 3.0, color_u8!(255, 220, 40, 255));
            }
            MissionState::CourierReturn | MissionState::TaxiDrop => {
                draw_circle(self.mission.pos.x, self.mission.pos.y, 30.0 + pulse * 6.0, Color::new(0.2, 0.9, 0.9, 0.25));
                draw_circle_lines(self.mission.pos.x, self.mission.pos.y, 30.0 + pulse * 6.0, 3.0, color_u8!(40, 220, 220, 255));
            }
            MissionState::Hitman => {
                draw_circle(self.mission.pos.x, self.mission.pos.y, 34.0 + pulse * 6.0, Color::new(1.0, 0.2, 0.2, 0.20));
                draw_circle_lines(self.mission.pos.x, self.mission.pos.y, 34.0 + pulse * 6.0, 3.0, color_u8!(255, 60, 60, 255));
            }
            MissionState::Rampage => {
                draw_circle(self.mission.pos.x, self.mission.pos.y, 40.0 + pulse * 8.0, Color::new(1.0, 0.4, 0.1, 0.18));
                draw_circle_lines(self.mission.pos.x, self.mission.pos.y, 40.0 + pulse * 8.0, 3.0, color_u8!(255, 100, 30, 255));
            }
            _ => {}
        }

        for p in &self.pickups {
            match p.kind {
                PickupKind::Cash(n) => {
                    draw_rectangle(p.pos.x - 7.0, p.pos.y - 4.0, 14.0, 8.0, color_u8!(60, 160, 60, 255));
                    draw_text(&format!("${}", n), p.pos.x - 7.0, p.pos.y - 8.0, 12.0, color_u8!(120, 230, 120, 255));
                }
                PickupKind::Health => {
                    draw_rectangle(p.pos.x - 7.0, p.pos.y - 7.0, 14.0, 14.0, color_u8!(240, 240, 240, 255));
                    draw_rectangle(p.pos.x - 2.0, p.pos.y - 5.0, 4.0, 10.0, color_u8!(220, 50, 50, 255));
                    draw_rectangle(p.pos.x - 5.0, p.pos.y - 2.0, 10.0, 4.0, color_u8!(220, 50, 50, 255));
                }
                PickupKind::Ammo => {
                    draw_rectangle(p.pos.x - 7.0, p.pos.y - 5.0, 14.0, 10.0, color_u8!(80, 80, 90, 255));
                    draw_rectangle(p.pos.x - 5.0, p.pos.y - 2.0, 10.0, 3.0, color_u8!(255, 200, 60, 255));
                }
            }
        }

        for p in &self.peds {
            p.draw();
        }
        for c in &self.cops {
            c.draw();
        }
        for v in &self.vehicles {
            v.draw(night);
        }
        self.player.draw();

        for b in &self.bullets {
            let dir = b.vel.normalize_or_zero();
            let c = if b.from_player {
                color_u8!(255, 230, 120, 255)
            } else {
                color_u8!(255, 90, 90, 255)
            };
            draw_line(b.pos.x - dir.x * 4.0, b.pos.y - dir.y * 4.0, b.pos.x + dir.x * 4.0, b.pos.y + dir.y * 4.0, 2.5, c);
        }

        for p in &self.particles {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            draw_circle(p.pos.x, p.pos.y, p.size * a, Color::new(p.color.r, p.color.g, p.color.b, p.color.a * a));
        }

        set_default_camera();
        if night > 0.01 {
            let sw = screen_width();
            let sh = screen_height();
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.02, 0.10, night));
        }
    }
}
