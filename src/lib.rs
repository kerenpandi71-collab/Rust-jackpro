#![cfg_attr(not(target_os = "android"), allow(dead_code))]

pub mod enemy;
pub mod game;
pub mod hud;
pub mod input;
pub mod player;
pub mod world;

use game::Game;
use macroquad::prelude::*;

const STEP: f32 = 1.0 / 60.0;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Title,
    Playing,
    GameOver,
    Win,
}

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Rust JackPro - Petualangan".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
#[allow(dead_code)]
async fn main() {
    run().await;
}

pub async fn run() {
    let mut state = State::Title;
    let mut game = Game::new();
    let mut acc = 0.0_f32;

    loop {
        acc += get_frame_time().min(0.25);

        match state {
            State::Title => {
                acc = 0.0;
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || touches().iter().any(|t| t.phase == TouchPhase::Started)
                {
                    game = Game::new();
                    state = State::Playing;
                }
            }
            State::Playing => {
                game.handle_touch_frame();
                while acc >= STEP {
                    game.update(STEP);
                    if game.player.hp <= 0 {
                        state = State::GameOver;
                    } else if game.gems.is_empty() {
                        state = State::Win;
                    }
                    acc -= STEP;
                }
                if is_key_pressed(KeyCode::R) {
                    game = Game::new();
                }
                if is_key_pressed(KeyCode::Escape) {
                    state = State::Title;
                }
            }
            State::GameOver | State::Win => {
                acc = 0.0;
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::R)
                    || touches().iter().any(|t| t.phase == TouchPhase::Started)
                {
                    game = Game::new();
                    state = State::Playing;
                }
            }
        }

        match state {
            State::Title => draw_title(),
            State::Playing => {
                game.draw();
                hud::draw(&game, get_fps());
            }
            State::GameOver => {
                game.draw();
                hud::draw_center_message(
                    "GAME OVER",
                    &format!(
                        "Skor: {}  |  Musuh dikalahkan: {}  |  Tekan ENTER untuk main lagi",
                        game.score, game.kills
                    ),
                );
            }
            State::Win => {
                game.draw();
                hud::draw_center_message(
                    "MENANG!",
                    &format!(
                        "Semua permata terkumpul!  Skor: {}  |  Tekan ENTER untuk main lagi",
                        game.score
                    ),
                );
            }
        }

        next_frame().await;
    }
}

fn draw_title() {
    clear_background(Color::new(0.07, 0.09, 0.16, 1.0));
    let t = get_time() as f32;

    for i in 0..70 {
        let x = ((i * 977) % 1280) as f32 / 1280.0 * screen_width();
        let y = ((i * 733) % 720) as f32 / 720.0 * screen_height();
        let s = 0.5 + 0.5 * (t * 2.0 + i as f32).sin();
        draw_rectangle(x, y, 2.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.25 + 0.45 * s));
    }

    let title = "RUST JACKPRO";
    let pulse = 0.5 + 0.5 * (t * 2.0).sin();
    let dims = measure_text(title, None, 84, 1.0);
    let tx = screen_width() / 2.0 - dims.width / 2.0;
    let ty = screen_height() * 0.30;
    draw_text(title, tx + 4.0, ty + 4.0, 84.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_text(
        title,
        tx,
        ty,
        84.0,
        Color::new(1.0, 0.84 - 0.15 * pulse, 0.35, 1.0),
    );

    let sub = "PETUALANGAN 60 FPS - FULL RUST";
    let d2 = measure_text(sub, None, 28, 1.0);
    draw_text(
        sub,
        screen_width() / 2.0 - d2.width / 2.0,
        ty + 44.0,
        28.0,
        Color::new(0.7, 0.85, 1.0, 1.0),
    );

    let controls = [
        "WASD / Panah  -  Bergerak",
        "SPASI / J  -  Serang",
        "SHIFT / E  -  Dash",
        "R  -  Restart  |  ESC  -  Menu",
    ];
    for (i, line) in controls.iter().enumerate() {
        let d = measure_text(line, None, 24, 1.0);
        draw_text(
            line,
            screen_width() / 2.0 - d.width / 2.0,
            screen_height() * 0.52 + i as f32 * 34.0,
            24.0,
            Color::new(0.85, 0.85, 0.9, 0.9),
        );
    }

    let goal = "Kumpulkan 12 permata, kalahkan slime, dan bertahan hidup!";
    let d3 = measure_text(goal, None, 22, 1.0);
    draw_text(
        goal,
        screen_width() / 2.0 - d3.width / 2.0,
        screen_height() * 0.76,
        22.0,
        Color::new(0.5, 0.95, 0.7, 0.9),
    );

    if (t * 2.0).sin() > -0.2 {
        let start = "Tekan ENTER / Ketuk layar untuk memulai";
        let d4 = measure_text(start, None, 30, 1.0);
        draw_text(
            start,
            screen_width() / 2.0 - d4.width / 2.0,
            screen_height() * 0.86,
            30.0,
            WHITE,
        );
    }
}
