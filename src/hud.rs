use macroquad::prelude::*;

use crate::game::Game;

pub fn draw(game: &Game, fps: i32) {
    set_default_camera();

    for i in 0..game.player.max_hp {
        draw_heart(16.0 + i as f32 * 30.0, 16.0, 14.0, i < game.player.hp);
    }

    draw_rectangle(12.0, 44.0, 210.0, 92.0, Color::new(0.0, 0.0, 0.0, 0.45));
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
        120.0,
        20.0,
        Color::new(0.9, 0.9, 0.9, 0.9),
    );

    draw_text(
        &format!("Gelombang {}", game.wave),
        screen_width() - 190.0,
        40.0,
        26.0,
        Color::new(1.0, 0.8, 0.4, 1.0),
    );

    let ready = game.player.dash_cooldown <= 0.0;
    let w = if ready {
        100.0
    } else {
        100.0 * (1.0 - (game.player.dash_cooldown / 0.8).clamp(0.0, 1.0))
    };
    draw_rectangle(screen_width() - 190.0, 54.0, 100.0, 12.0, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle(
        screen_width() - 190.0,
        54.0,
        w,
        12.0,
        if ready {
            Color::new(0.3, 0.9, 1.0, 1.0)
        } else {
            Color::new(0.5, 0.5, 0.6, 1.0)
        },
    );
    draw_text("Dash", screen_width() - 190.0, 84.0, 18.0, Color::new(0.8, 0.8, 0.8, 0.9));

    draw_text(
        &format!("FPS: {}", fps),
        screen_width() - 110.0,
        screen_height() - 16.0,
        20.0,
        Color::new(0.6, 1.0, 0.6, 0.8),
    );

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
        draw_rectangle(ox + c.x * scale - 1.5, oy + c.y * scale - 1.5, 3.0, 3.0, Color::new(1.0, 0.35, 0.3, 1.0));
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
