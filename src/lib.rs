pub mod cop;
pub mod game;
pub mod hud;
pub mod input;
pub mod ped;
pub mod player;
pub mod vehicle;
pub mod weapons;
pub mod world;

use game::Game;
use macroquad::prelude::*;

const STEP: f32 = 1.0 / 60.0;
const BEST_FILE: &str = "best_money.txt";

fn load_best() -> i32 {
    std::fs::read_to_string(BEST_FILE)
        .ok()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(0)
}

fn save_best(best: i32) {
    let _ = std::fs::write(BEST_FILE, best.to_string());
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Title,
    Playing,
    Paused,
    Wasted,
}

pub fn window_conf() -> Conf {
    Conf {
        window_title: "GTA JackPro City".to_owned(),
        window_width: 900,
        window_height: 600,
        fullscreen: false,
        ..Default::default()
    }
}

pub async fn run() {
    let mut best = load_best();
    let mut state = State::Title;
    let mut game: Option<Game> = None;
    let mut acc = 0.0;
    let mut last = get_time();

    loop {
        let now = get_time();
        let frame = (now - last) as f32;
        last = now;

        match state {
            State::Title => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || (!touches().is_empty())
                {
                    game = Some(Game::new());
                    state = State::Playing;
                    acc = 0.0;
                    last = get_time();
                }
                hud::draw_title(best);
            }
            State::Playing => {
                let g = game.as_mut().unwrap();
                g.handle_touch_frame();
                if is_key_pressed(KeyCode::P) || g.take_pause() {
                    state = State::Paused;
                    last = get_time();
                } else {
                    if is_key_pressed(KeyCode::R) {
                        *g = Game::new();
                    }
                    if is_key_pressed(KeyCode::Escape) {
                        state = State::Title;
                        best = best.max(g.player.money);
                        save_best(best);
                        last = get_time();
                    }
                    acc += frame.min(0.25);
                    let mut steps = 0;
                    while acc >= STEP && state == State::Playing && steps < 5 {
                        g.update(STEP);
                        acc -= STEP;
                        steps += 1;
                        if g.player.hp <= 0.0 {
                            best = best.max(g.player.money);
                            save_best(best);
                            state = State::Wasted;
                            last = get_time();
                        }
                    }
                    g.draw();
                    hud::draw(g, best);
                }
            }
            State::Paused => {
                let g = game.as_mut().unwrap();
                g.handle_touch_frame();
                if is_key_pressed(KeyCode::P)
                    || is_key_pressed(KeyCode::Enter)
                    || g.take_pause()
                {
                    state = State::Playing;
                    last = get_time();
                } else if is_key_pressed(KeyCode::Escape) {
                    state = State::Title;
                    best = best.max(g.player.money);
                    save_best(best);
                    last = get_time();
                } else {
                    g.draw();
                    hud::draw(g, best);
                    hud::draw_paused();
                }
            }
            State::Wasted => {
                let g = game.as_mut().unwrap();
                g.handle_touch_frame();
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::R)
                    || (!touches().is_empty())
                {
                    g.respawn();
                    state = State::Playing;
                    acc = 0.0;
                    last = get_time();
                }
                g.draw();
                hud::draw(g, best);
                hud::draw_wasted(g);
            }
        }

        next_frame().await
    }
}

impl Game {
    pub fn respawn(&mut self) {
        self.player.hp = 100.0;
        self.player.armor = 0.0;
        self.player.weapon = 0;
        self.player.ammo[0] = self.player.ammo[0].max(30);
        self.player.money = self.player.money * 90 / 100;
        self.player.in_car = None;
        self.player.invuln = 2.0;
        self.player.pos = self.world.spawn_point();
        self.heat = 0.0;
        self.no_crime = 0.0;
        self.cops.clear();
        self.bullets.clear();
        self.vehicles.retain(|v| v.kind != crate::vehicle::CarKind::Police);
        self.mission.state = crate::game::MissionState::Idle;
        self.mission.timer = 5.0;
        self.shop_open = false;
        self.shake = 0.0;
    }
}
