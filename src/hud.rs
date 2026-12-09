use macroquad::prelude::*;

use crate::enemy::Kind;
use crate::game::Game;

pub fn draw(game: &Game, fps: i32, best: i32) {
    set_default_camera();

    for i in 0..game.player.max_hp {
        draw_heart(16.0 + i as f32 * 30.0, 16.0, 14.0, i < game.player.hp);
    }

    draw_rectangle(12.0, 44.0, 210.0, 112.0, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_text(&format!("Skor: {}", game.score), 24.0, 68.0, 24.0, WHITE);
    draw_text(
        &format!("Permata: {}/{}", game.gem_total - game.gems.len(), game.gem_total),
        24.0,
        94.0,
        22.0,
        Color::new(0.4, 0.95, 1.0, 1.0),
    );
    draw_text(
        &format!("Musuh dikalahkan: {}", game.kills),
        24.0,
        118.0,
        20.0,
        Color::new(0.9, 0.9, 0.9, 0.9),
    );
    draw_text(
        &format!("Rekor: {}", best),
        24.0,
        142.0,
        20.0,
        Color::new(1.0, 0.85, 0.35, 0.95),
    );

    draw_text(
        &format!("Level {}/3", game.level),
        screen_width() - 190.0,
        40.0,
        26.0,
        Color::new(0.55, 0.95, 0.6, 1.0),
    );
    draw_text(
        &format!("Gelombang {}", game.wave),
        screen_width() - 190.0,
        68.0,
        22.0,
        Color::new(1.0, 0.8, 0.4, 1.0),
    );

    let ready = game.player.dash_cooldown <= 0.0;
    let w = if ready {
        100.0
    } else {
        100.0 * (1.0 - (game.player.dash_cooldown / 0.8).clamp(0.0, 1.0))
    };
    draw_rectangle(screen_width() - 190.0, 80.0, 100.0, 12.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle(
        screen_width() - 190.0,
        80.0,
        w,
        12.0,
        if ready {
            Color::new(0.3, 0.9, 1.0, 1.0)
        } else {
            Color::new(0.5, 0.5, 0.6, 1.0)
        },
    );
    draw_text("Dash", screen_width() - 190.0, 110.0, 18.0, Color::new(0.8, 0.8, 0.8, 0.9));

    draw_text(
        &format!("FPS: {}", fps),
        screen_width() - 110.0,
        screen_height() - 16.0,
        20.0,
        Color::new(0.6, 1.0, 0.6, 0.8),
    );

    draw_boss_bar(game);
    draw_minimap(game);

    if let Some((_, origin, current)) = game.joystick {
        draw_circle(origin.x, origin.y, 56.0, Color::new(1.0, 1.0, 1.0, 0.12));
        draw_circle_lines(origin.x, origin.y, 56.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.35));
        let mut delta = current - origin;
        if delta.length() > 56.0 {
            delta = delta.normalize() * 56.0;
        }
        draw_circle(origin.x + delta.x, origin.y + delta.y, 24.0, Color::new(1.0, 1.0, 1.0, 0.35));
    }

    if game.touched_once {
        let hint = "Kiri layar: joystick gerak  |  Ketuk kanan: serang";
        let d = measure_text(hint, None, 18, 1.0);
        draw_text(
            hint,
            screen_width() / 2.0 - d.width / 2.0,
            screen_height() - 12.0,
            18.0,
            Color::new(1.0, 1.0, 1.0, 0.45),
        );
    }

    draw_banner(game);
}

fn draw_boss_bar(game: &Game) {
    let Some(boss) = game.enemies.iter().find(|e| e.kind == Kind::Boss) else {
        return;
    };

    let bw = 320.0;
    let bx = screen_width() / 2.0 - bw / 2.0;
    let by = 18.0;
    draw_rectangle(bx - 3.0, by - 3.0, bw + 6.0, 20.0, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle(
        bx,
        by,
        bw * (boss.hp as f32 / boss.max_hp as f32).clamp(0.0, 1.0),
        14.0,
        Color::new(0.9, 0.25, 0.3, 1.0),
    );
    draw_rectangle_lines(bx - 3.0, by - 3.0, bw + 6.0, 20.0, 2.0, Color::new(1.0, 0.85, 0.2, 0.8));
    let label = "RAJA SLIME";
    let d = measure_text(label, None, 16, 1.0);
    draw_text(
        label,
        screen_width() / 2.0 - d.width / 2.0,
        by + 34.0,
        16.0,
        Color::new(1.0, 0.85, 0.35, 0.9),
    );
}

fn draw_banner(game: &Game) {
    if game.transition <= 0.0 {
        return;
    }
    let (title, sub) = if game.boss_spawned {
        ("RAJA SLIME MUNCUL!", "Kalahkan dia untuk menang!")
    } else {
        ("LEVEL NAIK!", "Peta baru - kumpulkan semua permata!")
    };

    let cx = screen_width() / 2.0;
    let cy = screen_height() * 0.28;
    let alpha = game.transition.min(1.0);

    let d1 = measure_text(title, None, 56, 1.0);
    draw_text(
        title,
        cx - d1.width / 2.0 + 3.0,
        cy + 3.0,
        56.0,
        Color::new(0.0, 0.0, 0.0, 0.6 * alpha),
    );
    draw_text(
        title,
        cx - d1.width / 2.0,
        cy,
        56.0,
        Color::new(1.0, 0.85, 0.35, alpha),
    );

    let d2 = measure_text(sub, None, 24, 1.0);
    draw_text(
        sub,
        cx - d2.width / 2.0,
        cy + 40.0,
        24.0,
        Color::new(1.0, 1.0, 1.0, 0.9 * alpha),
    );
}

fn draw_heart(x: f32, y: f32, s: f32, filled: bool) {
    let color = if filled {
        Color::new(0.95, 0.2, 0.3, 1.0)
    } else {
        Color::new(0.3, 0.3, 0.35, 0.8)
    };
    draw_circle(x + s * 0.35, y + s * 0.35, s * 0.45, color);
    draw_circle(x + s * 0.95, y + s * 0.35, s * 0.45, color);
    draw_poly(x + s * 0.65, y + s * 0.85, 3, s * 0.7, 180.0, color);
}

fn draw_minimap(game: &Game) {
    let mw = 160.0;
    let scale = mw / game.world.world_w();
    let mh = game.world.world_h() * scale;
    let ox = screen_width() - mw - 16.0;
    let oy = screen_height() - mh - 28.0;

    draw_rectangle(ox - 4.0, oy - 4.0, mw + 8.0, mh + 8.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle_lines(ox - 4.0, oy - 4.0, mw + 8.0, mh + 8.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.3));

    for g in &game.gems {
        draw_rectangle(ox + g.x * scale - 1.5, oy + g.y * scale - 1.5, 3.0, 3.0, Color::new(0.3, 1.0, 1.0, 1.0));
    }
    for e in &game.enemies {
        let c = e.center();
        let color = if e.kind == Kind::Boss {
            Color::new(1.0, 0.85, 0.2, 1.0)
        } else {
            Color::new(1.0, 0.35, 0.3, 1.0)
        };
        let size = if e.kind == Kind::Boss { 5.0 } else { 3.0 };
        draw_rectangle(ox + c.x * scale - size * 0.5, oy + c.y * scale - size * 0.5, size, size, color);
    }
    let pc = game.player.center();
    draw_rectangle(ox + pc.x * scale - 2.0, oy + pc.y * scale - 2.0, 4.0, 4.0, WHITE);
}

pub fn draw_center_message(title: &str, subtitle: &str) {
    set_default_camera();
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.55));

    let t = get_time() as f32;
    let scale = 64.0 + (t * 2.0).sin() * 3.0;
    let d1 = measure_text(title, None, 64, 1.0);
    draw_text(
        title,
        screen_width() / 2.0 - d1.width / 2.0 + 3.0,
        screen_height() * 0.42 + 3.0,
        scale,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );
    draw_text(
        title,
        screen_width() / 2.0 - d1.width / 2.0,
        screen_height() * 0.42,
        scale,
        Color::new(1.0, 0.85, 0.35, 1.0),
    );

    let d2 = measure_text(subtitle, None, 26, 1.0);
    draw_text(
        subtitle,
        screen_width() / 2.0 - d2.width / 2.0,
        screen_height() * 0.55,
        26.0,
        WHITE,
    );
}
