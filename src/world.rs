use macroquad::prelude::*;

pub const TILE: f32 = 40.0;
pub const MAP_W: usize = 96;
pub const MAP_H: usize = 96;
pub const BLOCK: usize = 12;
pub const WORLD_W: f32 = MAP_W as f32 * TILE;
pub const WORLD_H: f32 = MAP_H as f32 * TILE;

use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Road,
    Sidewalk,
    Building,
    Grass,
    Tree,
}

pub struct World {
    pub tiles: Vec<Tile>,
    pub seed: u64,
}

fn hash2(x: i64, y: i64, seed: u64) -> f32 {
    let mut h = (x as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (y as u64).wrapping_mul(0xC2B2AE3D27D4EB4F)
        ^ seed.wrapping_mul(0x165667B19E3779F9);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51AFD7ED558CCD);
    h ^= h >> 33;
    (h % 100000) as f32 / 100000.0
}

pub fn on_road_x(x: usize) -> bool {
    x % BLOCK < 2
}

pub fn on_road_y(y: usize) -> bool {
    y % BLOCK < 2
}

pub fn dir_angle(dir: u8) -> f32 {
    match dir {
        0 => 0.0,
        1 => PI / 2.0,
        2 => PI,
        _ => -PI / 2.0,
    }
}

pub fn dir_vec(dir: u8) -> Vec2 {
    let a = dir_angle(dir);
    vec2(a.cos(), a.sin())
}

impl World {
    pub fn new(seed: u64) -> World {
        let mut tiles = vec![Tile::Road; MAP_W * MAP_H];
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let t = if on_road_x(x) || on_road_y(y) {
                    Tile::Road
                } else if x % BLOCK == 2
                    || x % BLOCK == BLOCK - 1
                    || y % BLOCK == 2
                    || y % BLOCK == BLOCK - 1
                {
                    Tile::Sidewalk
                } else {
                    let bx = (x / BLOCK) as i64;
                    let by = (y / BLOCK) as i64;
                    let center_blocks = (3..=4).contains(&(x / BLOCK)) && (3..=4).contains(&(y / BLOCK));
                    let lx = (x % BLOCK - 3) as i64;
                    let ly = (y % BLOCK - 3) as i64;
                    let qx = lx / 4;
                    let qy = ly / 4;
                    let h = hash2(bx * 2 + qx, by * 2 + qy, seed ^ 0x99);
                    if center_blocks {
                        Tile::Sidewalk
                    } else if hash2(bx, by, seed) < 0.15 {
                        if hash2(x as i64, y as i64, seed ^ 0x11) > 0.72 {
                            Tile::Tree
                        } else {
                            Tile::Grass
                        }
                    } else if h < 0.75 {
                        let inset = (hash2(bx * 4 + qx, by * 4 + qy, seed ^ 0xAA) * 2.0) as i64;
                        let w = 4 - 2 * inset;
                        if w < 2 || (lx % 4) >= inset && (lx % 4) < 4 - inset && (ly % 4) >= inset && (ly % 4) < 4 - inset {
                            Tile::Building
                        } else {
                            Tile::Sidewalk
                        }
                    } else {
                        Tile::Sidewalk
                    }
                };
                tiles[y * MAP_W + x] = t;
            }
        }
        World { tiles, seed }
    }

    pub fn tile(&self, tx: i64, ty: i64) -> Tile {
        if tx < 0 || ty < 0 || tx >= MAP_W as i64 || ty >= MAP_H as i64 {
            return Tile::Building;
        }
        self.tiles[ty as usize * MAP_W + tx as usize]
    }

    pub fn solid(&self, tx: i64, ty: i64) -> bool {
        matches!(self.tile(tx, ty), Tile::Building | Tile::Tree)
    }

    pub fn solid_px(&self, x: f32, y: f32) -> bool {
        self.solid((x / TILE) as i64, (y / TILE) as i64)
    }

    pub fn collides_box(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let x0 = (x - w / 2.0) as i64;
        let x1 = (x + w / 2.0) as i64;
        let y0 = (y - h / 2.0) as i64;
        let y1 = (y + h / 2.0) as i64;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if self.solid(tx, ty) {
                    return true;
                }
            }
        }
        false
    }

    pub fn spawn_point(&self) -> Vec2 {
        let c = (BLOCK * 4 + 6) as f32;
        vec2(c * TILE + TILE * 0.5, c * TILE + TILE * 0.5)
    }

    pub fn random_walkable(&self, from: Option<Vec2>, min_d: f32, max_d: f32) -> Vec2 {
        for _ in 0..300 {
            let tx = rand::gen_range(2, MAP_W as i32 - 2) as i64;
            let ty = rand::gen_range(2, MAP_H as i32 - 2) as i64;
            if self.solid(tx, ty) {
                continue;
            }
            let p = vec2(tx as f32 * TILE + TILE * 0.5, ty as f32 * TILE + TILE * 0.5);
            match from {
                Some(f) => {
                    let d = (p - f).length();
                    if d >= min_d && d <= max_d {
                        return p;
                    }
                }
                None => return p,
            }
        }
        self.spawn_point()
    }

    pub fn random_road_lane(&self, from: Vec2, min_d: f32, max_d: f32) -> Option<(Vec2, f32)> {
        for _ in 0..400 {
            let tx = rand::gen_range(2, MAP_W as i32 - 2) as i64;
            let ty = rand::gen_range(2, MAP_H as i32 - 2) as i64;
            let rx = on_road_x(tx as usize);
            let ry = on_road_y(ty as usize);
            let p;
            let angle;
            if rx && !ry {
                let col = tx as usize % BLOCK;
                if col == 0 {
                    angle = PI / 2.0;
                } else {
                    angle = -PI / 2.0;
                }
                p = vec2(tx as f32 * TILE + TILE * 0.5, ty as f32 * TILE + TILE * 0.5);
            } else if ry && !rx {
                let row = ty as usize % BLOCK;
                if row == 1 {
                    angle = 0.0;
                } else {
                    angle = PI;
                }
                p = vec2(tx as f32 * TILE + TILE * 0.5, ty as f32 * TILE + TILE * 0.5);
            } else {
                continue;
            }
            let d = (p - from).length();
            if d >= min_d && d <= max_d {
                return Some((p, angle));
            }
        }
        None
    }

    pub fn draw(&self, view: Rect, night: f32) {
        let tx0 = ((view.x / TILE).floor() as i64).max(0);
        let ty0 = ((view.y / TILE).floor() as i64).max(0);
        let tx1 = (((view.x + view.w) / TILE).ceil() as i64).min(MAP_W as i64 - 1);
        let ty1 = (((view.y + view.h) / TILE).ceil() as i64).min(MAP_H as i64 - 1);
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                let t = self.tile(tx, ty);
                let px = tx as f32 * TILE;
                let py = ty as f32 * TILE;
                match t {
                    Tile::Road => {
                        draw_rectangle(px, py, TILE, TILE, color_u8!(58, 58, 64, 255));
                        let hx = on_road_x(tx as usize);
                        let hy = on_road_y(ty as usize);
                        if hy && !hx {
                            if tx as usize % 2 == 0 {
                                draw_rectangle(px + 8.0, py + TILE - 2.0, 18.0, 3.0, color_u8!(220, 210, 120, 130));
                            }
                        } else if hx && !hy {
                            if ty as usize % 2 == 0 {
                                draw_rectangle(px + TILE - 2.0, py + 8.0, 3.0, 18.0, color_u8!(220, 210, 120, 130));
                            }
                        }
                    }
                    Tile::Sidewalk => {
                        let v = 0.60 + hash2(tx, ty, self.seed) * 0.06;
                        draw_rectangle(px, py, TILE, TILE, Color::new(v, v, v * 1.02, 1.0));
                        draw_rectangle_lines(px, py, TILE, TILE, 1.0, Color::new(0.0, 0.0, 0.0, 0.08));
                    }
                    Tile::Grass => {
                        let g = 0.28 + hash2(tx, ty, self.seed ^ 0x5) * 0.08;
                        draw_rectangle(px, py, TILE, TILE, Color::new(g * 0.7, g + 0.12, g * 0.6, 1.0));
                    }
                    Tile::Tree => {
                        let g = 0.28 + hash2(tx, ty, self.seed ^ 0x5) * 0.08;
                        draw_rectangle(px, py, TILE, TILE, Color::new(g * 0.7, g + 0.12, g * 0.6, 1.0));
                        draw_circle(px + TILE * 0.5, py + TILE * 0.5, 15.0, Color::new(0.12, 0.36, 0.10, 1.0));
                        draw_circle(px + TILE * 0.5 - 3.0, py + TILE * 0.5 - 4.0, 9.0, Color::new(0.20, 0.48, 0.16, 1.0));
                    }
                    Tile::Building => {
                        let cx = tx / 5;
                        let cy = ty / 5;
                        let base = hash2(cx as i64, cy as i64, self.seed ^ 0x77);
                        let b = 0.30 + base * 0.22;
                        let col = if base < 0.33 {
                            Color::new(b * 0.95, b * 0.85, b * 0.75, 1.0)
                        } else if base < 0.66 {
                            Color::new(b * 0.85, b * 0.88, b * 0.95, 1.0)
                        } else {
                            Color::new(b, b * 0.92, b * 0.80, 1.0)
                        };
                        draw_rectangle(px, py, TILE, TILE, col);
                        let wx = hash2(tx, ty, self.seed ^ 0x88);
                        if wx > 0.35 {
                            let lit = wx > 0.86 - night * 0.45;
                            let wcol = if lit {
                                color_u8!(255, 220, 130, 200)
                            } else {
                                color_u8!(35, 40, 55, 160)
                            };
                            draw_rectangle(px + 12.0, py + 10.0, 8.0, 10.0, wcol);
                            draw_rectangle(px + 26.0, py + 10.0, 8.0, 10.0, wcol);
                            draw_rectangle(px + 12.0, py + 26.0, 8.0, 10.0, wcol);
                            draw_rectangle(px + 26.0, py + 26.0, 8.0, 10.0, wcol);
                        }
                    }
                }
            }
        }
        let c0 = (BLOCK * 4 + 5) as f32 * TILE;
        let cs = 2.0 * TILE;
        draw_rectangle(c0 + cs * 0.5 - 5.0, c0 + cs * 0.5 - 18.0, 10.0, 36.0, color_u8!(230, 60, 60, 90));
        draw_rectangle(c0 + cs * 0.5 - 18.0, c0 + cs * 0.5 - 5.0, 36.0, 10.0, color_u8!(230, 60, 60, 90));
    }
}
