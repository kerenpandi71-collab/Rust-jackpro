use macroquad::prelude::*;

pub const TILE: f32 = 32.0;
pub const MAP_W: usize = 48;
pub const MAP_H: usize = 32;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Grass,
    Path,
    Tree,
    Water,
    Rock,
}

pub struct World {
    pub tiles: Vec<Tile>,
    pub seed: u64,
}

fn hash2(x: i64, y: i64, seed: u64) -> f32 {
    let mut h = x
        .wrapping_mul(374761393)
        ^ y.wrapping_mul(668265263)
        ^ (seed as i64).wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    ((h & 0xffff) as f32) / 65535.0
}

impl World {
    pub fn new(seed: u64) -> Self {
        let mut tiles = vec![Tile::Grass; MAP_W * MAP_H];

        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let n = hash2(x as i64, y as i64, seed);
                let t = if n > 0.87 {
                    Tile::Tree
                } else if n > 0.79 {
                    Tile::Rock
                } else if n < 0.07 {
                    Tile::Water
                } else if n > 0.46 && n < 0.50 {
                    Tile::Path
                } else {
                    Tile::Grass
                };
                tiles[y * MAP_W + x] = t;
            }
        }

        for x in 0..MAP_W {
            tiles[x] = Tile::Tree;
            tiles[(MAP_H - 1) * MAP_W + x] = Tile::Tree;
        }
        for y in 0..MAP_H {
            tiles[y * MAP_W] = Tile::Tree;
            tiles[y * MAP_W + MAP_W - 1] = Tile::Tree;
        }

        let (cx, cy) = (MAP_W / 2, MAP_H / 2);
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                let x = (cx as i64 + dx) as usize;
                let y = (cy as i64 + dy) as usize;
                tiles[y * MAP_W + x] = Tile::Path;
            }
        }

        Self { tiles, seed }
    }

    pub fn tile_at(&self, x: usize, y: usize) -> Tile {
        self.tiles[y * MAP_W + x]
    }

    pub fn solid(&self, tx: usize, ty: usize) -> bool {
        matches!(
            self.tile_at(tx, ty),
            Tile::Tree | Tile::Water | Tile::Rock
        )
    }

    pub fn collides(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let x0 = (x / TILE).floor() as i64;
        let y0 = (y / TILE).floor() as i64;
        let x1 = ((x + w - 0.01) / TILE).floor() as i64;
        let y1 = ((y + h - 0.01) / TILE).floor() as i64;

        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if tx < 0 || ty < 0 || tx >= MAP_W as i64 || ty >= MAP_H as i64 {
                    return true;
                }
                if self.solid(tx as usize, ty as usize) {
                    return true;
                }
            }
        }
        false
    }

    pub fn world_w(&self) -> f32 {
        MAP_W as f32 * TILE
    }

    pub fn world_h(&self) -> f32 {
        MAP_H as f32 * TILE
    }

    pub fn draw(&self) {
        let t = get_time() as f32;
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let tile = self.tile_at(x, y);
                let px = x as f32 * TILE;
                let py = y as f32 * TILE;
                let n = hash2(x as i64, y as i64, self.seed ^ 0x5f5f);

                match tile {
                    Tile::Grass => {
                        draw_rectangle(
                            px,
                            py,
                            TILE,
                            TILE,
                            Color::new(0.20, 0.28 + n * 0.10, 0.22, 1.0),
                        );
                        if n > 0.72 {
                            draw_rectangle(
                                px + 8.0,
                                py + 12.0,
                                3.0,
                                7.0,
                                Color::new(0.13, 0.38, 0.17, 1.0),
                            );
                        }
                    }
                    Tile::Path => {
                        draw_rectangle(
                            px,
                            py,
                            TILE,
                            TILE,
                            Color::new(0.68 + n * 0.08, 0.58 + n * 0.06, 0.42, 1.0),
                        );
                    }
                    Tile::Water => {
                        let wave = (t * 1.5 + (x + y) as f32 * 0.6).sin() * 0.05;
                        draw_rectangle(
                            px,
                            py,
                            TILE,
                            TILE,
                            Color::new(0.12, 0.32 + wave, 0.62 + wave, 1.0),
                        );
                        if (t * 2.0 + (x * 3 + y * 7) as f32).sin() > 0.85 {
                            draw_rectangle(
                                px + 10.0,
                                py + 14.0,
                                12.0,
                                2.0,
                                Color::new(0.8, 0.9, 1.0, 0.35),
                            );
                        }
                    }
                    Tile::Tree => {
                        draw_rectangle(px, py, TILE, TILE, Color::new(0.18, 0.38, 0.21, 1.0));
                        draw_rectangle(
                            px + 13.0,
                            py + 18.0,
                            6.0,
                            12.0,
                            Color::new(0.34, 0.21, 0.11, 1.0),
                        );
                        draw_circle(px + 16.0, py + 13.0, 13.0, Color::new(0.09, 0.27, 0.13, 1.0));
                        draw_circle(px + 12.0, py + 10.0, 8.0, Color::new(0.12, 0.34, 0.16, 1.0));
                        draw_circle(px + 20.0, py + 12.0, 7.0, Color::new(0.12, 0.32, 0.15, 1.0));
                    }
                    Tile::Rock => {
                        draw_rectangle(px, py, TILE, TILE, Color::new(0.20, 0.40, 0.22, 1.0));
                        draw_circle(px + 16.0, py + 18.0, 11.0, Color::new(0.42, 0.42, 0.46, 1.0));
                        draw_circle(px + 13.0, py + 15.0, 5.0, Color::new(0.56, 0.56, 0.60, 1.0));
                    }
                }
            }
        }
    }
}
