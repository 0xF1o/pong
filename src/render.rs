use crate::game::{Ball, Game, PowerupType, BALL_R, HEIGHT, LEFT_X, MAX_BOUNCE_ANGLE, PADDLE_W, POWERUP_RADIUS, RIGHT_X, WIDTH, WIN_SCORE, GATE_X, GATE_THICK, GATE_GAP_H, SEG_H, SEG_COUNT, BLOCK_R};
use macroquad::prelude::*;
use std::sync::OnceLock;

const NAVY: Color = Color::new(0.06, 0.08, 0.18, 1.0);
const DIM_LINE: Color = Color::new(0.35, 0.4, 0.55, 0.8);
const P1_COLOR: Color = Color::new(0.40, 0.75, 1.00, 1.0);
const P2_COLOR: Color = Color::new(1.00, 0.63, 0.00, 1.0);
const GATE_COLOR: Color = Color::new(0.30, 0.80, 0.85, 1.0);
const TEXT_COLOR: Color = Color::new(0.90, 0.94, 1.0, 1.0);
const HINT_COLOR: Color = Color::new(0.78, 0.95, 0.78, 1.0);

fn virtual_surface() -> &'static RenderTarget {
    static SURFACE: OnceLock<RenderTarget> = OnceLock::new();
    SURFACE.get_or_init(|| {
        let t = render_target(WIDTH as u32, HEIGHT as u32);
        t.texture.set_filter(FilterMode::Linear);
        t
    })
}

pub fn draw(game: &Game) {
    let surface = virtual_surface().clone();
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, WIDTH, HEIGHT));
    cam.render_target = Some(surface.clone());
    set_camera(&cam);
    draw_world(game);

    set_default_camera();
    clear_background(BLACK);
    let scale = f32::min(screen_width() / WIDTH, screen_height() / HEIGHT);
    let dest_w = WIDTH * scale;
    let dest_h = HEIGHT * scale;
    draw_texture_ex(
        &surface.texture,
        (screen_width() - dest_w) * 0.5,
        (screen_height() - dest_h) * 0.5,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(dest_w, dest_h)),
            flip_y: true,
            ..Default::default()
        },
    );
    draw_texts(game);
}

fn draw_world(game: &Game) {
    clear_background(NAVY);
    draw_center_line();
    draw_prediction_beam(game);
    draw_paddles(game);
    draw_gate(game);
    draw_blocks(game);
    draw_powerups(game);
    draw_balls(game);
    if game.demo {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.0, 0.0, 0.35));
    } else {
        if game.winner.is_some() {
            draw_rectangle(0.0, HEIGHT / 2.0 - 95.0, WIDTH, 190.0, Color::new(0.0, 0.0, 0.0, 0.72));
        }
    }
}

fn draw_prediction_beam(game: &Game) {
    for ball in &game.balls { draw_ball_beam(game, ball); }
}

fn draw_ball_beam(game: &Game, ball: &Ball) {
    let vx = ball.vel.x;
    let vy = ball.vel.y;
    if vx.abs() < 0.01 && vy.abs() < 0.01 { return; }

    let mut wall_bounces_left = 1usize;
    let mut paddle_bounces_left = 1usize;
    let mut x = ball.pos.x;
    let mut y = ball.pos.y;
    let mut dx = vx;
    let mut dy = vy;

    for _ in 0..4 {
        let top_d = if dy < 0.0 { (y - BALL_R) / -dy } else { f32::INFINITY };
        let bottom_d = if dy > 0.0 { (HEIGHT - BALL_R - y) / dy } else { f32::INFINITY };
        let wall_d = if wall_bounces_left > 0 { top_d.min(bottom_d) } else { f32::INFINITY };

        let paddle_d = if dx.abs() > 0.001 {
            let plane = if dx < 0.0 { LEFT_X + PADDLE_W } else { RIGHT_X };
            let d = (plane - x).abs() / dx.abs();
            let hit_y = y + dy * d;
            let paddle_y = if dx < 0.0 { game.left_y } else { game.right_y };
            let would_hit = hit_y + BALL_R >= paddle_y && hit_y - BALL_R <= paddle_y + game.paddle_h();
            if paddle_bounces_left > 0 && would_hit { d } else { f32::INFINITY }
        } else { f32::INFINITY };

        let edge_d = if dx < 0.0 { x / -dx } else if dx > 0.0 { (WIDTH - x) / dx } else { f32::INFINITY };

        // pick the nearest event explicitly instead of comparing floats for equality
        let hit_wall = wall_d <= paddle_d && wall_d <= edge_d;
        let hit_paddle = !hit_wall && paddle_d <= edge_d;
        let next_d = if hit_wall { wall_d } else if hit_paddle { paddle_d } else { edge_d };
        if !next_d.is_finite() || next_d < 0.0 { break; }

        let end_x = x + dx * next_d;
        let end_y = y + dy * next_d;
        draw_line(x, y, end_x, end_y, 3.0, Color::new(1.0, 1.0, 1.0, 0.18));

        if hit_wall {
            wall_bounces_left -= 1;
            x = end_x;
            y = if dy < 0.0 { BALL_R } else { HEIGHT - BALL_R };
            dy = -dy;
            continue;
        } else if hit_paddle {
            paddle_bounces_left -= 1;
            let paddle_y = if dx < 0.0 { game.left_y } else { game.right_y };
            let h = game.paddle_h();
            let hit = ((end_y - (paddle_y + h / 2.0)) / (h / 2.0)).clamp(-1.0, 1.0);
            if dx < 0.0 {
                let ang = hit * MAX_BOUNCE_ANGLE;
                dx = ang.cos();
                dy = ang.sin();
            } else {
                let ang = std::f32::consts::PI - hit * MAX_BOUNCE_ANGLE;
                dx = ang.cos();
                dy = ang.sin();
            }
            x = end_x;
            y = end_y;
            continue;
        }
        break;
    }
}

fn draw_center_line() {
    for y in (20..HEIGHT as i32 - 20).step_by(34) {
        draw_line(WIDTH / 2.0, y as f32, WIDTH / 2.0, (y + 18) as f32, 3.0, DIM_LINE);
    }
}

fn draw_paddles(game: &Game) {
    let h = game.paddle_h();
    draw_rectangle(LEFT_X, game.left_y, PADDLE_W, h, P1_COLOR);
    draw_rectangle(RIGHT_X, game.right_y, PADDLE_W, h, P2_COLOR);
}

fn draw_gate(game: &Game) {
    let half = GATE_GAP_H / 2.0;
    let gap_top = game.gap_y - half;
    let gap_bottom = game.gap_y + half;
    let gx0 = GATE_X - GATE_THICK / 2.0;
    let amber = Color::new(1.0, 0.85, 0.3, 0.9);
    for i in 0..SEG_COUNT {
        let y0 = i as f32 * SEG_H;
        let y1 = y0 + SEG_H;
        if y1 <= gap_top || y0 >= gap_bottom {
            // solid segment (not in the gap)
        } else {
            continue; // open gap
        }
        let broken = game.broken_gate_segments.iter().any(|(j, _)| *j == i);
        if broken {
            draw_rectangle_lines(gx0, y0, GATE_THICK, SEG_H - 3.0, 2.0, Color::new(0.3, 0.8, 0.85, 0.25));
            continue;
        }
        draw_rectangle(gx0, y0, GATE_THICK, SEG_H - 3.0, GATE_COLOR);
    }
    // gap edge markers
    draw_rectangle(gx0 - 5.0, gap_top, 3.0, gap_bottom - gap_top, amber);
    draw_rectangle(gx0 + GATE_THICK + 2.0, gap_top, 3.0, gap_bottom - gap_top, amber);
}

fn draw_blocks(game: &Game) {
    for b in &game.blocks {
        draw_circle(b.x, b.y, BLOCK_R, Color::new(0.35, 0.28, 0.55, 0.9));
        draw_circle_lines(b.x, b.y, BLOCK_R, 4.0, Color::new(0.95, 0.75, 0.30, 1.0));
    }
}

fn powerup_label(kind: PowerupType) -> &'static str {
    match kind {
        PowerupType::Split2 => "2x",
        PowerupType::Split3 => "3x",
        PowerupType::Split4 => "4x",
        PowerupType::Split6 => "6x",
        PowerupType::Nova => "ALL",
        PowerupType::SpeedUp => "+",
        PowerupType::SlowDown => "-",
        PowerupType::GrowPaddle => "BIG",
    }
}

fn draw_balls(game: &Game) {
    for ball in &game.balls {
        draw_circle(ball.pos.x, ball.pos.y, BALL_R, WHITE);
    }
}

fn draw_powerups(game: &Game) {
    for p in &game.powerups {
        let color = match p.kind {
            PowerupType::Split2 => Color::new(0.2, 0.9, 0.5, 1.0),
            PowerupType::Split3 => Color::new(1.0, 0.8, 0.2, 1.0),
            PowerupType::Split4 => Color::new(0.95, 0.4, 0.9, 1.0),
            PowerupType::Split6 => Color::new(0.95, 0.25, 0.25, 1.0),
            PowerupType::Nova => Color::new(0.55, 0.55, 1.0, 1.0),
            PowerupType::SpeedUp => Color::new(1.0, 0.55, 0.1, 1.0),
            PowerupType::SlowDown => Color::new(0.4, 0.75, 1.0, 1.0),
            PowerupType::GrowPaddle => Color::new(0.15, 0.95, 0.85, 1.0),
        };
        draw_circle(p.x, p.y, POWERUP_RADIUS, color);
        draw_circle_lines(p.x, p.y, POWERUP_RADIUS, 4.0, WHITE);
    }
}

// Text is drawn on the default camera after the letterboxed world blit so it stays
// crisp and at a legible pixel size even when the game is scaled down on a phone.
fn draw_game_text(text: &str, gx: f32, gy: f32, size: u16, min_px: f32, color: Color) {
    let scale = f32::min(screen_width() / WIDTH, screen_height() / HEIGHT);
    let ox = (screen_width() - WIDTH * scale) * 0.5;
    let oy = (screen_height() - HEIGHT * scale) * 0.5;
    let mut px = (size as f32 * scale).max(min_px);
    let max_w = WIDTH * scale * 0.96;
    let mut dims = measure_text(text, None, px as u16, 1.0);
    if dims.width > max_w { px *= max_w / dims.width; dims = measure_text(text, None, px as u16, 1.0); }
    px = px as u16 as f32;
    draw_text(text, ox + gx * scale - dims.width * 0.5, oy + gy * scale, px, color);
}

fn draw_centered(text: &str, y: f32, size: u16, min_px: f32, color: Color) {
    draw_game_text(text, WIDTH / 2.0, y, size, min_px, color);
}

fn draw_texts(game: &Game) {
    let left = game.score[0].to_string();
    let right = game.score[1].to_string();
    draw_game_text(&left, WIDTH / 2.0 - 110.0, 62.0, 48, 36.0, TEXT_COLOR);
    draw_game_text(&right, WIDTH / 2.0 + 110.0, 62.0, 48, 36.0, TEXT_COLOR);
    for b in &game.blocks {
        draw_game_text(powerup_label(b.kind), b.x, b.y + 9.0, 28, 22.0, WHITE);
    }
    for p in &game.powerups {
        draw_game_text(powerup_label(p.kind), p.x, p.y + 9.0, 30, 24.0, WHITE);
    }
    if !game.demo && game.winner.is_none() && (game.score[0] >= WIN_SCORE || game.score[1] >= WIN_SCORE) {
        draw_centered("OVERTIME", 92.0, 26, 20.0, YELLOW);
    }
    if game.demo {
        draw_centered("DEMO", HEIGHT / 2.0 - 20.0, 64, 48.0, YELLOW);
        #[cfg(target_arch = "wasm32")]
        draw_centered("Tap to start", HEIGHT / 2.0 + 42.0, 28, 22.0, WHITE);
        #[cfg(not(target_arch = "wasm32"))]
        draw_centered("Tap or SPACE to start", HEIGHT / 2.0 + 42.0, 28, 22.0, WHITE);
    } else {
        #[cfg(target_arch = "wasm32")]
        let (controls, legend) = (
            "Drag anywhere to steer P1      P2: AI",
            "Break blocks: 2x 3x 4x 6x   NOVA   +spd   -slow",
        );
        #[cfg(not(target_arch = "wasm32"))]
        let (controls, legend) = (
            "P1: drag left half or mouse (or W/S)      P2: drag right half (or UP/DOWN)      [A] AI      [P] pause      [SPACE] restart",
            "Break blocks to reveal powerups   2x 3x 4x 6x split   NOVA   + speed   - slow   gate breaks",
        );
        draw_centered(controls, HEIGHT - 16.0, 20, 18.0, TEXT_COLOR);
        draw_centered(legend, HEIGHT - 44.0, 16, 16.0, HINT_COLOR);
        if game.ai_right { draw_game_text("AI", WIDTH / 2.0 + 180.0, 62.0, 22, 18.0, P2_COLOR); }
        if game.grow_timer > 0.0 { draw_game_text("BIG PADDLES", WIDTH / 2.0 - 180.0, 62.0, 20, 16.0, Color::new(0.15, 0.95, 0.85, 1.0)); }
        if let Some(winner) = game.winner {
            let text = if winner == 0 { "PLAYER 1 WINS!" } else { "PLAYER 2 WINS!" };
            draw_centered(text, HEIGHT / 2.0 - 12.0, 42, 32.0, YELLOW);
            #[cfg(target_arch = "wasm32")]
            draw_centered("Tap to play again", HEIGHT / 2.0 + 40.0, 26, 22.0, WHITE);
            #[cfg(not(target_arch = "wasm32"))]
            draw_centered("Tap or SPACE to play again", HEIGHT / 2.0 + 40.0, 26, 22.0, WHITE);
        }
        if game.paused { draw_centered("PAUSED", HEIGHT / 2.0 - 8.0, 46, 34.0, YELLOW); }
    }
}
