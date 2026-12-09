use macroquad::prelude::*;

use crate::game::{Game, MissionState, ShopKind};
use crate::input;
use crate::weapons::WEAPONS;
use crate::world::{BLOCK, TILE, WORLD_W};

fn star(x: f32, y: f32, r: f32, filled: bool) {
    let col = if filled {
        color_u8!(255, 200, 40, 255)
    } else {
        Color::new(0.15, 0.15, 0.18, 0.8)
    };
    for i in 0..10 {
        let a0 = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
        let a1 = (i + 1) as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
        let rr0 = if i % 2 == 0 { r } else { r * 0.45 };
        let rr1 = if (i + 1) % 2 == 0 { r } else { r * 0.45 };
        let p0 = vec2(x + a0.cos() * rr0, y + a0.sin() * rr0);
        let p1 = vec2(x + a1.cos() * rr1, y + a1.sin() * rr1);
        draw_triangle(vec2(x, y), p0, p1, col);
    }
}

pub fn draw(game: &Game, best: i32) {
    set_default_camera();
    let w = screen_width();
    let h = screen_height();
    let stars = game.stars();

    draw_rectangle(10.0, 10.0, 200.0, 64.0, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_rectangle(14.0, 16.0, 180.0, 14.0, Color::new(0.1, 0.1, 0.1, 0.8));
    let hp_pct = (game.player.hp / 100.0).clamp(0.0, 1.0);
    let hp_col = if hp_pct > 0.5 {
        color_u8!(80, 200, 80, 255)
    } else if hp_pct > 0.25 {
        color_u8!(230, 180, 40, 255)
    } else {
        color_u8!(220, 60, 50, 255)
    };
    draw_rectangle(14.0, 16.0, 180.0 * hp_pct, 14.0, hp_col);
    let ar_pct = (game.player.armor / 100.0).clamp(0.0, 1.0);
    if ar_pct > 0.0 {
        draw_rectangle(14.0, 32.0, 180.0, 10.0, Color::new(0.1, 0.1, 0.1, 0.8));
        draw_rectangle(14.0, 32.0, 180.0 * ar_pct, 10.0, color_u8!(70, 140, 230, 255));
    }
    let wd = &WEAPONS[game.player.weapon];
    draw_text(&format!("{} x{}", wd.name, game.player.ammo[game.player.weapon]), 14.0, 62.0, 22.0, color_u8!(255, 210, 120, 255));
    draw_text(
        &format!("Rekor ${}", best),
        14.0,
        82.0,
        18.0,
        color_u8!(200, 200, 210, 255),
    );

    let money = format!("${}", game.player.money);
    let mw = measure_text(&money, None, 30, 1.0).width;
    draw_text(&money, w - mw - 16.0, 36.0, 30.0, color_u8!(120, 230, 120, 255));
    for i in 0..5 {
        star(w - 16.0 - (4 - i) as f32 * 30.0, 62.0, 12.0, i < stars);
    }

    let flash = (game.time * 3.0) as i32 % 2 == 0;
    if stars > 0 && flash {
        let t = format!("DICARI! {} POLISI", stars);
        let tw = measure_text(&t, None, 24, 1.0).width;
        draw_text(&t, w * 0.5 - tw * 0.5, 36.0, 24.0, color_u8!(255, 70, 70, 255));
    }

    let mission_text = match game.mission.state {
        MissionState::Idle => {
            if game.mission.timer > 0.0 {
                format!("Misi berikutnya dalam {:.0}s", game.mission.timer)
            } else {
                "Misi: tunggu...".to_string()
            }
        }
        MissionState::CourierGo => {
            let d = ((game.mission.pos - game.player.pos).length() / 10.0) as i32;
            format!("KURIR: Ambil paket ({}m)", d)
        }
        MissionState::CourierReturn => {
            let d = ((game.mission.pos - game.player.pos).length() / 10.0) as i32;
            format!("KURIR: Antar paket ({}m)  +${}", d, game.mission.reward)
        }
        MissionState::TaxiGo => {
            let d = ((game.mission.pos - game.player.pos).length() / 10.0) as i32;
            format!("TAXI: Jemput penumpang ({}m) - butuh mobil", d)
        }
        MissionState::TaxiDrop => {
            let d = ((game.mission.pos - game.player.pos).length() / 10.0) as i32;
            format!("TAXI: Antar penumpang ({}m)  +${}", d, game.mission.reward)
        }
        MissionState::Hitman => {
            let d = ((game.mission.pos - game.player.pos).length() / 10.0) as i32;
            format!("HITMAN: Habisi target merah ({}m)  +$800", d)
        }
        MissionState::Rampage => {
            format!(
                "RAMPAGE: {}/{} - {:.0}s lagi  +$1000",
                game.mission.kills, game.mission.need, game.mission.timer
            )
        }
    };
    let tw = measure_text(&mission_text, None, 20, 1.0).width;
    draw_text(&mission_text, w * 0.5 - tw * 0.5, 62.0, 20.0, color_u8!(255, 220, 120, 255));

    if game.shop_open {
        draw_rectangle(
            input::shop_row_rect(w, h, 0).x - 8.0,
            input::shop_row_rect(w, h, 0).y - 8.0,
            276.0,
            6.0 * 38.0 + 8.0,
            Color::new(0.0, 0.0, 0.0, 0.6),
        );
        for (i, wd) in WEAPONS.iter().enumerate() {
            let r = input::shop_row_rect(w, h, i);
            let afford = game.player.money >= wd.price;
            let c = if afford { color_u8!(120, 230, 120, 255) } else { color_u8!(150, 90, 90, 255) };
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.15, 0.15, 0.2, 0.9));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::new(1.0, 0.8, 0.4, 0.7));
            draw_text(
                &format!("{} {}  -  ${}", wd.name, game.player.ammo[i], wd.price),
                r.x + 8.0,
                r.y + 22.0,
                18.0,
                c,
            );
        }
        for (i, (label, price, ok)) in [
            ("Armor penuh", crate::weapons::ARMOR_PRICE, game.player.armor < 99.0),
            ("HP penuh", crate::weapons::HEAL_PRICE, game.player.hp < 99.0),
        ]
        .into_iter()
        .enumerate()
        {
            let r = input::shop_row_rect(w, h, i + 4);
            let afford = ok && game.player.money >= price;
            let c = if afford { color_u8!(120, 230, 120, 255) } else { color_u8!(150, 90, 90, 255) };
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.15, 0.15, 0.2, 0.9));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::new(1.0, 0.8, 0.4, 0.7));
            draw_text(&format!("{}  -  ${}", label, price), r.x + 8.0, r.y + 22.0, 18.0, c);
        }
    }

    let mm = 150.0;
    let mx = 14.0;
    let my = h - mm - 14.0;
    let scale = mm / WORLD_W;
    draw_rectangle(mx - 2.0, my - 2.0, mm + 4.0, mm + 4.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle(mx, my, mm, mm, color_u8!(40, 42, 48, 255));
    let road_w = 2.0 * TILE * scale;
    for i in 0..(WORLD_W as usize / BLOCK + 1) {
        let x = mx + i as f32 * BLOCK as f32 * TILE * scale;
        if x <= mx + mm {
            draw_rectangle(x, my, road_w, mm, color_u8!(75, 75, 85, 255));
        }
        let y = my + i as f32 * BLOCK as f32 * TILE * scale;
        if y <= my + mm {
            draw_rectangle(mx, y, mm, road_w, color_u8!(75, 75, 85, 255));
        }
    }
    for c in &game.cops {
        draw_circle(mx + c.pos.x * scale, my + c.pos.y * scale, 2.0, color_u8!(255, 70, 70, 255));
    }
    for v in &game.vehicles {
        if v.ai == crate::vehicle::Ai::Police {
            draw_circle(mx + v.pos.x * scale, my + v.pos.y * scale, 2.5, color_u8!(60, 100, 255, 255));
        }
    }
    match game.mission.state {
        MissionState::CourierGo | MissionState::TaxiGo => draw_circle(mx + game.mission.pos.x * scale, my + game.mission.pos.y * scale, 3.0, color_u8!(255, 220, 40, 255)),
        MissionState::CourierReturn | MissionState::TaxiDrop => draw_circle(mx + game.mission.pos.x * scale, my + game.mission.pos.y * scale, 3.0, color_u8!(40, 220, 220, 255)),
        MissionState::Hitman => draw_circle(mx + game.mission.pos.x * scale, my + game.mission.pos.y * scale, 3.5, color_u8!(255, 60, 60, 255)),
        MissionState::Rampage => draw_circle(mx + game.mission.pos.x * scale, my + game.mission.pos.y * scale, 3.5, color_u8!(255, 100, 30, 255)),
        _ => {}
    }
    for s in &game.shops {
        let c = match s.kind {
            ShopKind::Gun => color_u8!(255, 150, 30, 255),
            ShopKind::Spray => color_u8!(255, 120, 200, 255),
            ShopKind::Hospital => color_u8!(240, 240, 240, 255),
        };
        draw_rectangle(mx + s.pos.x * scale - 2.0, my + s.pos.y * scale - 2.0, 4.0, 4.0, c);
    }
    draw_circle(mx + game.player.pos.x * scale, my + game.player.pos.y * scale, 3.0, WHITE);

    let fps = format!("{} FPS", get_fps());
    draw_text(&fps, w - 70.0, h - 12.0, 18.0, Color::new(1.0, 1.0, 1.0, 0.5));

    if game.touched_once {
        let fc = input::fire_btn_center(w, h);
        draw_circle(fc.x, fc.y, input::FIRE_BTN_R, Color::new(1.0, 1.0, 1.0, 0.12));
        draw_circle_lines(fc.x, fc.y, input::FIRE_BTN_R, 2.0, Color::new(1.0, 1.0, 1.0, 0.35));
        let ft = "TEMBAK";
        let ftw = measure_text(ft, None, 16, 1.0).width;
        draw_text(ft, fc.x - ftw * 0.5, fc.y + 5.0, 16.0, Color::new(1.0, 1.0, 1.0, 0.7));
        let ac = input::action_btn_center(w, h);
        draw_circle(ac.x, ac.y, input::ACTION_BTN_R, Color::new(1.0, 1.0, 1.0, 0.12));
        draw_circle_lines(ac.x, ac.y, input::ACTION_BTN_R, 2.0, Color::new(1.0, 1.0, 1.0, 0.35));
        let at = if game.player.in_car.is_some() { "TURUN" } else { "MASUK" };
        let atw = measure_text(at, None, 14, 1.0).width;
        draw_text(at, ac.x - atw * 0.5, ac.y + 4.0, 14.0, Color::new(1.0, 1.0, 1.0, 0.7));
        let wc = input::weapon_btn_center(w, h);
        draw_circle(wc.x, wc.y, input::WEAPON_BTN_R, Color::new(1.0, 0.75, 0.3, 0.15));
        draw_circle_lines(wc.x, wc.y, input::WEAPON_BTN_R, 2.0, Color::new(1.0, 0.8, 0.4, 0.5));
        let wname = match game.player.weapon {
            0 => "PISTOL",
            1 => "SMG",
            2 => "SHOTGN",
            _ => "RIFLE",
        };
        let wnw = measure_text(wname, None, 11, 1.0).width;
        draw_text(wname, wc.x - wnw * 0.5, wc.y + 4.0, 11.0, Color::new(1.0, 0.9, 0.7, 0.85));
        let pb = input::pause_btn_rect(w, h);
        draw_rectangle(pb.x, pb.y, pb.w, pb.h, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_text("II", pb.x + 13.0, pb.y + 28.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.8));
        if let Some((_, anchor, cur)) = game.joystick {
            draw_circle(anchor.x, anchor.y, 46.0, Color::new(1.0, 1.0, 1.0, 0.08));
            draw_circle_lines(anchor.x, anchor.y, 46.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.3));
            let d = cur - anchor;
            let d = if d.length() > 46.0 { d.normalize() * 46.0 } else { d };
            draw_circle(anchor.x + d.x, anchor.y + d.y, 20.0, Color::new(1.0, 1.0, 1.0, 0.3));
        }
        if let Some((_, anchor, cur)) = game.aim_stick {
            draw_circle(anchor.x, anchor.y, 46.0, Color::new(1.0, 0.5, 0.3, 0.10));
            draw_circle_lines(anchor.x, anchor.y, 46.0, 2.0, Color::new(1.0, 0.6, 0.4, 0.4));
            let d = cur - anchor;
            let d = if d.length() > 46.0 { d.normalize() * 46.0 } else { d };
            draw_circle(anchor.x + d.x, anchor.y + d.y, 20.0, Color::new(1.0, 0.5, 0.3, 0.45));
        }
    }

    if stars > 0 {
        let t = "Hindari polisi atau lawan!";
        let tw = measure_text(t, None, 16, 1.0).width;
        draw_text(t, w * 0.5 - tw * 0.5, h - 14.0, 16.0, Color::new(1.0, 1.0, 1.0, 0.4));
    }
}

pub fn draw_title(best: i32) {
    set_default_camera();
    let w = screen_width();
    let h = screen_height();
    clear_background(color_u8!(18, 16, 26, 255));
    for i in 0..40 {
        let x = ((i * 97) % 1000) as f32 / 1000.0 * w;
        let y = ((i * 211) % 1000) as f32 / 1000.0 * h;
        draw_rectangle(x, y, 3.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.3));
    }
    let title = "JACKPRO CITY";
    let tw = measure_text(title, None, 72, 1.0).width;
    draw_text(title, w * 0.5 - tw * 0.5 + 3.0, h * 0.28 + 3.0, 72.0, color_u8!(60, 30, 10, 255));
    draw_text(title, w * 0.5 - tw * 0.5, h * 0.28, 72.0, color_u8!(255, 150, 30, 255));
    let sub = "GTA-STYLE OPEN WORLD - FULL RUST 60 FPS";
    let sw = measure_text(sub, None, 24, 1.0).width;
    draw_text(sub, w * 0.5 - sw * 0.5, h * 0.28 + 40.0, 24.0, color_u8!(200, 200, 220, 255));

    let lines = [
        "Kumpulkan uang. 4 misi: Kurir, Taxi, Hitman, Rampage.",
        "Belanjakan di GUN SHOP, PSpray, RS. Jangan WASTED!",
        "",
        "WASD / Panah  -  Gerak (kamera) / Ngemudi",
        "SPASI / J  -  Tembak / Rem tangan    1-4  -  Senjata",
        "E  -  Masuk / Keluar mobil",
        "Sentuh: stick kiri gerak - stick kanan bidik+tembak",
        "SHIFT  -  Lari    P  -  Jeda    R  -  Restart",
        "",
        &format!("Rekor uang: ${}", best),
    ];
    for (i, l) in lines.iter().enumerate() {
        let lw = measure_text(l, None, 24, 1.0).width;
        draw_text(l, w * 0.5 - lw * 0.5, h * 0.45 + i as f32 * 32.0, 24.0, color_u8!(220, 220, 230, 255));
    }
    let blink = (get_time() as i64) % 2 == 0;
    if blink {
        let t = "Tekan ENTER / ketuk layar untuk main";
        let tw = measure_text(t, None, 26, 1.0).width;
        draw_text(t, w * 0.5 - tw * 0.5, h * 0.9, 26.0, color_u8!(255, 220, 120, 255));
    }
}

pub fn draw_paused() {
    set_default_camera();
    let w = screen_width();
    let h = screen_height();
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
    let t = "JEDA";
    let tw = measure_text(t, None, 60, 1.0).width;
    draw_text(t, w * 0.5 - tw * 0.5, h * 0.45, 60.0, WHITE);
    let t2 = "P / ketuk layar untuk lanjut - ESC untuk menu";
    let tw2 = measure_text(t2, None, 22, 1.0).width;
    draw_text(t2, w * 0.5 - tw2 * 0.5, h * 0.55, 22.0, color_u8!(200, 200, 210, 255));
}

pub fn draw_wasted(game: &Game) {
    set_default_camera();
    let w = screen_width();
    let h = screen_height();
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.25, 0.0, 0.0, 0.6));
    let t = "WASTED";
    let tw = measure_text(t, None, 90, 1.0).width;
    draw_text(t, w * 0.5 - tw * 0.5 + 4.0, h * 0.35 + 4.0, 90.0, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_text(t, w * 0.5 - tw * 0.5, h * 0.35, 90.0, color_u8!(220, 40, 40, 255));
    let mins = (game.time / 60.0) as i32;
    let secs = (game.time % 60.0) as i32;
    let lines = [
        format!("Uang: ${}  (-10% biaya rumah sakit)", game.player.money),
        format!("Misi selesai: {}", game.missions_done),
        format!("Waktu bertahan: {}m {}s", mins, secs),
    ];
    for (i, l) in lines.iter().enumerate() {
        let lw = measure_text(l, None, 26, 1.0).width;
        draw_text(l, w * 0.5 - lw * 0.5, h * 0.5 + i as f32 * 36.0, 26.0, color_u8!(240, 240, 240, 255));
    }
    let blink = (get_time() as i64) % 2 == 0;
    if blink {
        let t = "Tekan ENTER / ketuk untuk lanjut dari rumah sakit";
        let tw = measure_text(t, None, 24, 1.0).width;
        draw_text(t, w * 0.5 - tw * 0.5, h * 0.8, 24.0, color_u8!(255, 220, 120, 255));
    }
}
