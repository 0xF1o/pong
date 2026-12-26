use macroquad::prelude::*;

pub const WIDTH: f32 = 800.0;
pub const HEIGHT: f32 = 600.0;
pub const PADDLE_W: f32 = 16.0;
pub const PADDLE_H: f32 = 100.0;
pub const PADDLE_SPEED: f32 = 560.0;
pub const BALL_R: f32 = 8.0;
pub const INITIAL_BALL_SPEED: f32 = 400.0;
pub const HIT_SPEED_UP: f32 = 1.08;
pub const MAX_BALL_SPEED: f32 = 950.0;
pub const WIN_SCORE: u32 = 5;
pub const MAX_BOUNCE_ANGLE: f32 = 1.05;
pub const AI_BASE_SPEED: f32 = 640.0;
pub const DEMO_AI_BASE_SPEED: f32 = 690.0;
pub const SERVE_DELAY: f32 = 0.7;
pub const TRICKSHOT_CHANCE: f32 = 0.12;
pub const POWERUP_AIM_CHANCE: f32 = 0.6;

const ZONE_TOP: f32 = 60.0;
const ZONE_BOTTOM: f32 = 540.0;

pub const GATE_X: f32 = WIDTH / 2.0;
pub const GATE_THICK: f32 = 22.0;
pub const GATE_GAP_H: f32 = 150.0;
const GATE_GAP_SPEED: f32 = 90.0;

pub const POWERUP_RADIUS: f32 = 36.0;
const POWERUP_LIFE: f32 = 10.0;
pub const GROW_BONUS: f32 = 60.0;
pub const GROW_DURATION: f32 = 12.0;
const MAX_ACTIVE_POWERUPS: usize = 5;
const MAX_BALLS: usize = 16;
const MIN_BALL_SPEED: f32 = 160.0;
pub const BLOCK_R: f32 = 34.0;
const BLOCK_LIFE: f32 = 16.0;
const BLOCK_SPAWN_MIN: f32 = 4.0;
const BLOCK_SPAWN_MAX: f32 = 7.0;
const MAX_ACTIVE_BLOCKS: usize = 3;
const GATE_RESPAWN_TIME: f32 = 2.5;
pub const SEG_H: f32 = 18.0;
pub const SEG_COUNT: usize = 34;

pub const LEFT_X: f32 = 28.0;
pub const RIGHT_X: f32 = WIDTH - 28.0 - PADDLE_W;

#[derive(Clone)]
pub struct Ball {
    pub pos: Vec2,
    pub vel: Vec2,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PowerupType {
    Split2,
    Split3,
    Split4,
    Split6,
    Nova,
    SpeedUp,
    SlowDown,
    GrowPaddle,
}

#[derive(Clone)]
pub struct Powerup {
    pub x: f32,
    pub y: f32,
    pub kind: PowerupType,
    pub life: f32,
}

#[derive(Clone)]
pub struct Block {
    pub x: f32,
    pub y: f32,
    pub kind: PowerupType,
    pub life: f32,
}

pub struct Game {
    pub balls: Vec<Ball>,
    pub left_y: f32,
    pub right_y: f32,
    pub score: [u32; 2], // 0 = left (P1), 1 = right (P2)
    pub demo: bool,
    pub ai_right: bool,
    pub paused: bool,
    pub winner: Option<usize>,
    serve_timer: f32,
    serve_toward_right: bool,
    pub logger: Option<crate::log::LogRecorder>,
    pub gap_y: f32,
    gap_vy: f32,
    pub powerups: Vec<Powerup>,
    pub blocks: Vec<Block>,
    block_timer: f32,
    pub broken_gate_segments: Vec<(usize, f32)>,
    pub grow_timer: f32,
    elapsed: f32,
    touch_start: Option<(u64, Vec2, f64)>,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Game {
            balls: Vec::new(),
            left_y: 0.0,
            right_y: 0.0,
            score: [0, 0],
            demo: true,
            ai_right: true,
            paused: false,
            winner: None,
            serve_timer: 0.0,
            serve_toward_right: false,
            logger: None,
            gap_y: HEIGHT / 2.0,
            gap_vy: GATE_GAP_SPEED,
            powerups: Vec::new(),
            blocks: Vec::new(),
            block_timer: 1.5,
            broken_gate_segments: Vec::new(),
            grow_timer: 0.0,
            elapsed: 0.0,
            touch_start: None,
        };
        game.reset();
        game
    }

    pub fn set_demo_log(&mut self, path: Option<&str>) {
        self.logger = path.and_then(crate::log::LogRecorder::new);
    }

    pub fn update(&mut self) {
        if touches().iter().any(|t| t.phase == TouchPhase::Started) {
            if self.demo {
                self.demo = false;
                self.reset();
                return;
            }
        }
        self.handle_touch_tap();
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            self.demo = false;
            self.reset();
            return;
        }
        if self.winner.is_some() { return; }
        if !self.demo {
            #[cfg(not(target_arch = "wasm32"))]
            if is_key_pressed(KeyCode::A) { self.ai_right = !self.ai_right; }
            if is_key_pressed(KeyCode::P) { self.paused = !self.paused; }
            if self.paused { return; }
        }
        let dt = get_frame_time().clamp(0.0, 0.05);
        self.step(dt);
    }

    fn reset(&mut self) {
        self.score = [0, 0];
        self.winner = None;
        self.paused = false;
        self.left_y = HEIGHT / 2.0 - PADDLE_H / 2.0;
        self.right_y = HEIGHT / 2.0 - PADDLE_H / 2.0;
        self.serve_timer = 1.0;
        self.serve_toward_right = rand::gen_range(0.0, 1.0) > 0.5;
        self.balls = Vec::new();
        self.powerups = Vec::new();
        self.blocks = Vec::new();
        self.block_timer = 2.0;
        self.broken_gate_segments = Vec::new();
        self.grow_timer = 0.0;
        self.elapsed = 0.0;
        self.touch_start = None;
        self.gap_y = HEIGHT / 2.0;
        self.gap_vy = GATE_GAP_SPEED;
    }

    fn serve(&mut self) {
        let angle: f32 = rand::gen_range(-0.65, 0.65);
        let dir = if self.serve_toward_right { 1.0 } else { -1.0 };
        self.balls = vec![Ball {
            pos: vec2(WIDTH / 2.0, HEIGHT / 2.0),
            vel: vec2(dir * angle.cos(), angle.sin()) * INITIAL_BALL_SPEED,
        }];
    }

    pub fn paddle_h(&self) -> f32 {
        if self.grow_timer > 0.0 { PADDLE_H + GROW_BONUS } else { PADDLE_H }
    }

    fn step(&mut self, dt: f32) {
        self.elapsed += dt;
        self.grow_timer = (self.grow_timer - dt).max(0.0);
        self.update_paddles(dt);
        self.update_gate(dt);
        self.update_blocks(dt);
        self.update_powerups(dt);
        if self.serve_timer > 0.0 {
            self.serve_timer -= dt;
            if self.serve_timer <= 0.0 { self.serve(); }
            return;
        }
        if self.winner.is_some() { return; }
        self.move_balls(dt);
        self.check_field_clear();

        if let Some(log) = self.logger.as_mut() {
            let (bx, by, vx, vy) = self.balls.first().map(|b| (b.pos.x, b.pos.y, b.vel.x, b.vel.y)).unwrap_or((0.0, 0.0, 0.0, 0.0));
            log.frame(&crate::log::FrameData {
                dt,
                left_y: self.left_y,
                right_y: self.right_y,
                ball_x: bx,
                ball_y: by,
                vel_x: vx,
                vel_y: vy,
                score: self.score,
                balls: self.balls.len(),
            });
        }
    }

    fn handle_touch_tap(&mut self) {
        for t in touches() {
            if t.phase == TouchPhase::Started {
                self.touch_start = Some((t.id, t.position, get_time()));
            }
            if t.phase == TouchPhase::Ended || t.phase == TouchPhase::Cancelled {
                if let Some((id, start_pos, start_time)) = self.touch_start.take() {
                    if id == t.id && get_time() - start_time < 0.35 && (t.position - start_pos).length() < 40.0 {
                        if self.demo || self.winner.is_some() {
                            self.demo = false;
                            self.reset();
                        }
                    }
                }
            }
        }
    }

    fn paddle_y_from_screen_y(&self, screen_y: f32) -> f32 {
        let scale = f32::min(screen_width() / WIDTH, screen_height() / HEIGHT);
        let origin_y = (screen_height() - HEIGHT * scale) * 0.5;
        let gy = ((screen_y - origin_y) / scale).clamp(0.0, HEIGHT);
        let h = self.paddle_h();
        (gy - h / 2.0).clamp(0.0, HEIGHT - h)
    }

    fn touch_paddle_targets(&self) -> [Option<f32>; 2] {
        let mut targets = [None, None];
        for t in touches() {
            if t.phase == TouchPhase::Ended || t.phase == TouchPhase::Cancelled { continue; }
            #[cfg(target_arch = "wasm32")]
            let side = 0; // single player: any touch steers the left paddle, fingers stay off it
            #[cfg(not(target_arch = "wasm32"))]
            let side = {
                let scale = f32::min(screen_width() / WIDTH, screen_height() / HEIGHT);
                let gx = (t.position.x - (screen_width() - WIDTH * scale) * 0.5) / scale;
                if !(0.0..=WIDTH).contains(&gx) { continue; }
                if gx < WIDTH / 2.0 { 0 } else { 1 }
            };
            targets[side] = Some(self.paddle_y_from_screen_y(t.position.y));
        }
        targets
    }

    fn update_paddles(&mut self, dt: f32) {
        if self.demo {
            self.update_ai(0, dt, 1.0);
            self.update_ai(1, dt, 1.0);
        } else {
            let touch = self.touch_paddle_targets();
            if let Some(y) = touch[0] { self.left_y = y; }
            else if mouse_delta_position().length_squared() > 0.0 || is_mouse_button_down(MouseButton::Left) {
                self.left_y = self.paddle_y_from_screen_y(mouse_position().1);
            } else {
                if is_key_down(KeyCode::W) { self.left_y -= PADDLE_SPEED * dt; }
                if is_key_down(KeyCode::S) { self.left_y += PADDLE_SPEED * dt; }
            }
            if let Some(y) = touch[1] { self.right_y = y; }
            else if self.ai_right {
                self.update_ai(1, dt, 5.0);
            } else {
                if is_key_down(KeyCode::Up) { self.right_y -= PADDLE_SPEED * dt; }
                if is_key_down(KeyCode::Down) { self.right_y += PADDLE_SPEED * dt; }
            }
        }
        let max_y = HEIGHT - self.paddle_h();
        self.left_y = self.left_y.clamp(0.0, max_y);
        self.right_y = self.right_y.clamp(0.0, max_y);
    }

    fn update_ai(&mut self, side: usize, dt: f32, deadzone: f32) {
        let left = side == 0;
        let paddle_x = if left { LEFT_X + PADDLE_W } else { RIGHT_X };
        let mut best: Option<(f32, f32)> = None;
        let mut max_vy: f32 = 0.0;
        for b in &self.balls {
            max_vy = max_vy.max(b.vel.y.abs());
            let approaching = if left { b.vel.x < 0.0 } else { b.vel.x > 0.0 };
            if !approaching { continue; }
            let dx = (paddle_x - b.pos.x).abs();
            let t = dx / b.vel.x.abs().max(0.001);
            let pred = reflect_y(b.pos.y + b.vel.y * t, BALL_R);
            if best.is_none_or(|(bt, _)| t < bt) { best = Some((t, pred)); }
        }
        let approaching = best.is_some();
        let speed = if self.demo { DEMO_AI_BASE_SPEED } else { AI_BASE_SPEED }.max(max_vy * 1.05);

        let h = self.paddle_h();
        let desired = if approaching {
            let (_, pred) = best.unwrap();
            pred - h / 2.0
        } else {
            HEIGHT / 2.0 - h / 2.0
        };

        let max_y = HEIGHT - h;
        let desired = desired.clamp(0.0, max_y);
        let y = if left { self.left_y } else { self.right_y };
        let diff = desired - y;
        if diff.abs() > deadzone {
            let delta = diff.signum() * (speed * dt).min(diff.abs());
            if left { self.left_y += delta; } else { self.right_y += delta; }
        }
    }

    fn update_gate(&mut self, dt: f32) {
        self.gap_y += self.gap_vy * dt;
        let half = GATE_GAP_H / 2.0;
        let min = half + 40.0;
        let max = HEIGHT - half - 40.0;
        if self.gap_y < min { self.gap_y = min; self.gap_vy = self.gap_vy.abs(); }
        else if self.gap_y > max { self.gap_y = max; self.gap_vy = -self.gap_vy.abs(); }
    }

    fn resolve_gate(&mut self, pos: &mut Vec2, vel: &mut Vec2) {
        let now = self.elapsed;
        self.broken_gate_segments.retain(|&(_, respawn)| respawn > now);
        let half = GATE_GAP_H / 2.0;
        let gap_top = self.gap_y - half;
        let gap_bottom = self.gap_y + half;
        let gx0 = GATE_X - GATE_THICK / 2.0;
        let gx1 = GATE_X + GATE_THICK / 2.0;
        for i in 0..SEG_COUNT {
            let y0 = i as f32 * SEG_H;
            let y1 = y0 + SEG_H;
            if y1 <= gap_top || y0 >= gap_bottom {
                // solid segment (not in the gap)
            } else {
                continue; // open gap
            }
            if self.broken_gate_segments.iter().any(|&(j, _)| j == i) { continue; }
            let cx = pos.x.clamp(gx0, gx1);
            let cy = pos.y.clamp(y0, y1);
            let dx = pos.x - cx;
            let dy = pos.y - cy;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= BALL_R * BALL_R { continue; }
            let dist = dist_sq.sqrt();
            if dist > 0.0001 {
                let nx = dx / dist;
                let ny = dy / dist;
                let dot = vel.x * nx + vel.y * ny;
                if dot < 0.0 {
                    vel.x -= 2.0 * dot * nx;
                    vel.y -= 2.0 * dot * ny;
                }
                let overlap = BALL_R - dist;
                pos.x += nx * overlap;
                pos.y += ny * overlap;
            } else {
                let pen_left = pos.x - gx0;
                let pen_right = gx1 - pos.x;
                let pen_top = pos.y - y0;
                let pen_bottom = y1 - pos.y;
                let min_pen = pen_left.min(pen_right).min(pen_top).min(pen_bottom);
                if min_pen == pen_left { pos.x = gx0 - BALL_R; vel.x = -vel.x.abs(); }
                else if min_pen == pen_right { pos.x = gx1 + BALL_R; vel.x = vel.x.abs(); }
                else if min_pen == pen_top { pos.y = y0 - BALL_R; vel.y = -vel.y.abs(); }
                else { pos.y = y1 + BALL_R; vel.y = vel.y.abs(); }
            }
            // break the segment — the ball bounces back off the wreckage
            self.broken_gate_segments.push((i, now + GATE_RESPAWN_TIME));
        }
    }

    fn move_balls(&mut self, dt: f32) {
        if self.balls.is_empty() { return; }
        let max_speed = self.balls.iter().map(|b| b.vel.length()).fold(0.0, f32::max);
        let substeps = ((max_speed * dt) / (BALL_R * 2.0)).ceil().max(1.0) as usize;
        let sub_dt = dt / substeps as f32;
        for _ in 0..substeps {
            if self.balls.is_empty() { break; }
            self.move_all_balls_once(sub_dt);
        }
        self.check_blocks();
        self.check_powerups();
    }

    fn move_all_balls_once(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.balls.len() {
            let pos = self.balls[i].pos;
            let vel = self.balls[i].vel;
            let (new_pos, new_vel) = self.step_one_ball(pos, vel, dt);
            self.balls[i].pos = new_pos;
            self.balls[i].vel = new_vel;
            if new_pos.x < -BALL_R {
                self.score_goal(1);
                self.balls.remove(i);
                continue;
            } else if new_pos.x > WIDTH + BALL_R {
                self.score_goal(0);
                self.balls.remove(i);
                continue;
            }
            i += 1;
        }
    }

    fn step_one_ball(&mut self, pos: Vec2, vel: Vec2, dt: f32) -> (Vec2, Vec2) {
        let mut pos = pos + vel * dt;
        let mut vel = vel;

        if pos.y < BALL_R { pos.y = BALL_R; vel.y = vel.y.abs(); }
        if pos.y > HEIGHT - BALL_R { pos.y = HEIGHT - BALL_R; vel.y = -vel.y.abs(); }

        let speed = vel.length();
        if vel.x < 0.0
            && pos.x - BALL_R <= LEFT_X + PADDLE_W
            && pos.x + BALL_R >= LEFT_X
            && pos.y + BALL_R >= self.left_y
            && pos.y - BALL_R <= self.left_y + self.paddle_h()
        {
            let h = self.paddle_h();
            let hit = ((pos.y - (self.left_y + h / 2.0)) / (h / 2.0)).clamp(-1.0, 1.0);
            if let Some(log) = self.logger.as_mut() { log.hit(0, pos.x, pos.y, speed, hit); }
            let dir = self.paddle_return_dir(0, hit, pos);
            vel = dir * (speed * HIT_SPEED_UP).min(MAX_BALL_SPEED);
            pos.x = LEFT_X + PADDLE_W + BALL_R;
        } else if vel.x > 0.0
            && pos.x + BALL_R >= RIGHT_X
            && pos.x - BALL_R <= RIGHT_X + PADDLE_W
            && pos.y + BALL_R >= self.right_y
            && pos.y - BALL_R <= self.right_y + self.paddle_h()
        {
            let h = self.paddle_h();
            let hit = ((pos.y - (self.right_y + h / 2.0)) / (h / 2.0)).clamp(-1.0, 1.0);
            if let Some(log) = self.logger.as_mut() { log.hit(1, pos.x, pos.y, speed, hit); }
            let dir = self.paddle_return_dir(1, hit, pos);
            vel = dir * (speed * HIT_SPEED_UP).min(MAX_BALL_SPEED);
            pos.x = RIGHT_X - BALL_R;
        }

        self.resolve_gate(&mut pos, &mut vel);
        (pos, vel)
    }

    fn ai_active(&self, side: usize) -> bool {
        self.demo || (side == 1 && self.ai_right)
    }

    fn paddle_return_dir(&self, side: usize, hit: f32, pos: Vec2) -> Vec2 {
        if self.ai_active(side) {
            // hunt the ball multipliers: aim the return shot at an active powerup
            if let Some(target) = self.nearest_aim_target(pos).filter(|_| rand::gen_range(0.0, 1.0) < POWERUP_AIM_CHANCE) {
                let delta = target - pos;
                let ang = delta.y.atan2(delta.x);
                return vec2(ang.cos(), ang.sin());
            }
            if rand::gen_range(0.0, 1.0) < TRICKSHOT_CHANCE {
                let corner_top = rand::gen_range(0.0, 1.0) < 0.5;
                let target = if side == 0 {
                    // left paddle hit: back toward the right player's edge
                    vec2(RIGHT_X, if corner_top { 2.0 } else { HEIGHT - 2.0 })
                } else {
                    // right paddle hit: back toward the left player's edge
                    vec2(LEFT_X + PADDLE_W, if corner_top { 2.0 } else { HEIGHT - 2.0 })
                };
                let delta = target - pos;
                let ang = delta.y.atan2(delta.x);
                return vec2(ang.cos(), ang.sin());
            }
        }
        let ang = if side == 0 { hit * MAX_BOUNCE_ANGLE } else { std::f32::consts::PI - hit * MAX_BOUNCE_ANGLE };
        vec2(ang.cos(), ang.sin())
    }

    fn nearest_aim_target(&self, pos: Vec2) -> Option<Vec2> {
        let mut best: Option<(f32, Vec2)> = None;
        let multiplier_bias = |kind: PowerupType| {
            if matches!(kind, PowerupType::Split2 | PowerupType::Split3 | PowerupType::Split4 | PowerupType::Split6 | PowerupType::Nova) { 0.0 } else { 1.0e6 }
        };
        for b in &self.blocks {
            let d = (vec2(b.x, b.y) - pos).length_squared();
            let score = d + multiplier_bias(b.kind);
            if best.as_ref().is_none_or(|(s, _)| score < *s) {
                best = Some((score, vec2(b.x, b.y)));
            }
        }
        for p in &self.powerups {
            let d = (vec2(p.x, p.y) - pos).length_squared();
            let score = d + multiplier_bias(p.kind);
            if best.as_ref().is_none_or(|(s, _)| score < *s) {
                best = Some((score, vec2(p.x, p.y)));
            }
        }
        best.map(|(_, v)| v)
    }

    fn score_goal(&mut self, winner_idx: usize) {
        self.score[winner_idx] += 1;
        if let Some(log) = self.logger.as_mut() { log.goal(winner_idx, self.score[0], self.score[1]); }
    }

    fn check_field_clear(&mut self) {
        if !self.balls.is_empty() { return; }
        if self.score[0] >= WIN_SCORE || self.score[1] >= WIN_SCORE {
            if self.demo {
                self.score = [0, 0];
                self.serve_timer = SERVE_DELAY;
                self.serve_toward_right = rand::gen_range(0.0, 1.0) > 0.5;
            } else {
                self.winner = Some(if self.score[0] >= self.score[1] { 0 } else { 1 });
            }
        } else {
            self.serve_timer = SERVE_DELAY;
            self.serve_toward_right = rand::gen_range(0.0, 1.0) > 0.5;
        }
    }

    fn update_powerups(&mut self, dt: f32) {
        for p in &mut self.powerups { p.life -= dt; }
        self.powerups.retain(|p| p.life > 0.0);
    }

    fn update_blocks(&mut self, dt: f32) {
        for b in &mut self.blocks { b.life -= dt; }
        self.blocks.retain(|b| b.life > 0.0);
        self.block_timer -= dt;
        if self.block_timer <= 0.0 {
            if self.blocks.len() < MAX_ACTIVE_BLOCKS
                && self.balls.iter().any(|b| b.vel.length() > 0.0)
            {
                self.blocks.push(Self::spawn_block());
            }
            self.block_timer = rand::gen_range(BLOCK_SPAWN_MIN, BLOCK_SPAWN_MAX);
        }
    }

    fn spawn_block() -> Block {
        let x = if rand::gen_range(0.0, 1.0) < 0.5 {
            rand::gen_range(90.0, GATE_X - 90.0)
        } else {
            rand::gen_range(GATE_X + 90.0, WIDTH - 90.0)
        };
        Block {
            x,
            y: rand::gen_range(ZONE_TOP, ZONE_BOTTOM),
            kind: Self::random_block_kind(),
            life: BLOCK_LIFE,
        }
    }

    fn random_block_kind() -> PowerupType {
        let kinds = [
            (PowerupType::Split2, 3usize),
            (PowerupType::Split3, 3),
            (PowerupType::Split4, 2),
            (PowerupType::Split6, 2),
            (PowerupType::Nova, 1),
            (PowerupType::SpeedUp, 1),
            (PowerupType::SlowDown, 1),
            (PowerupType::GrowPaddle, 2),
        ];
        let total: usize = kinds.iter().map(|(_, w)| w).sum();
        let mut r = rand::gen_range(0, total);
        let mut kind = kinds[0].0;
        for (k, w) in &kinds {
            if r < *w { kind = *k; break; }
            r -= *w;
        }
        kind
    }

    fn check_blocks(&mut self) {
        if self.blocks.is_empty() || self.balls.is_empty() { return; }
        let mut i = 0;
        while i < self.blocks.len() {
            let b = self.blocks[i].clone();
            let mut hit = false;
            for ball in &self.balls {
                let d = (ball.pos - vec2(b.x, b.y)).length();
                if d < BALL_R + BLOCK_R { hit = true; break; }
            }
            if hit {
                self.blocks.remove(i);
                self.powerups.push(Powerup { x: b.x, y: b.y, kind: b.kind, life: POWERUP_LIFE });
                if self.powerups.len() > MAX_ACTIVE_POWERUPS { self.powerups.remove(0); }
                continue;
            }
            i += 1;
        }
    }

    fn check_powerups(&mut self) {
        while !self.powerups.is_empty() && !self.balls.is_empty() {
            let mut hit: Option<(usize, usize)> = None;
            for (i, p) in self.powerups.iter().enumerate() {
                if p.life <= 0.0 { continue; }
                for (j, b) in self.balls.iter().enumerate() {
                    let d = (b.pos - vec2(p.x, p.y)).length();
                    if d < BALL_R + POWERUP_RADIUS { hit = Some((i, j)); break; }
                }
                if hit.is_some() { break; }
            }
            let Some((pi, bi)) = hit else { break; };
            let kind = self.powerups[pi].kind;
            if kind == PowerupType::Nova {
                let mut new_balls = Vec::new();
                for b in &self.balls {
                    if new_balls.len() + 2 <= MAX_BALLS {
                        new_balls.extend(Self::split_ball(b, 2));
                    } else {
                        new_balls.push(b.clone());
                    }
                }
                self.balls = new_balls;
            } else {
                let ball = self.balls[bi].clone();
                self.balls.remove(bi);
                match kind {
                    PowerupType::Split2 => {
                        if self.balls.len() + 2 <= MAX_BALLS { self.balls.extend(Self::split_ball(&ball, 2)); } else { self.balls.push(ball); }
                    }
                    PowerupType::Split3 => {
                        if self.balls.len() + 3 <= MAX_BALLS { self.balls.extend(Self::split_ball(&ball, 3)); } else { self.balls.push(ball); }
                    }
                    PowerupType::Split4 => {
                        if self.balls.len() + 4 <= MAX_BALLS { self.balls.extend(Self::split_ball(&ball, 4)); } else { self.balls.push(ball); }
                    }
                    PowerupType::Split6 => {
                        if self.balls.len() + 6 <= MAX_BALLS { self.balls.extend(Self::split_ball(&ball, 6)); } else { self.balls.push(ball); }
                    }
                    PowerupType::SpeedUp => {
                        let speed = (ball.vel.length() * 1.3).min(MAX_BALL_SPEED);
                        let v = ball.vel.normalize_or_zero();
                        if v.length() > 0.001 { self.balls.push(Ball { pos: ball.pos, vel: v * speed }); } else { self.balls.push(ball); }
                    }
                    PowerupType::SlowDown => {
                        let speed = (ball.vel.length() * 0.6).max(MIN_BALL_SPEED);
                        let v = ball.vel.normalize_or_zero();
                        if v.length() > 0.001 { self.balls.push(Ball { pos: ball.pos, vel: v * speed }); } else { self.balls.push(ball); }
                    }
                    PowerupType::GrowPaddle => {
                        self.grow_timer = GROW_DURATION;
                        self.balls.push(ball);
                    }
                    PowerupType::Nova => unreachable!(),
                }
            }
            self.powerups.remove(pi);
        }
    }

    fn split_ball(ball: &Ball, count: usize) -> Vec<Ball> {
        let speed = ball.vel.length();
        let ang = ball.vel.y.atan2(ball.vel.x);
        let fan = 0.6;
        let spread = if count > 1 { fan / (count - 1) as f32 } else { 0.0 };
        let mut out = Vec::new();
        for i in 0..count {
            let offset = (i as f32 - (count as f32 - 1.0) / 2.0) * spread;
            let a = ang + offset;
            out.push(Ball { pos: ball.pos, vel: vec2(a.cos(), a.sin()) * speed });
        }
        out
    }
}

fn reflect_y(y: f32, r: f32) -> f32 {
    let min = r;
    let max = HEIGHT - r;
    let period = 2.0 * (max - min);
    let mut rel = (y - min) % period;
    if rel < 0.0 { rel += period; }
    if rel > max - min { rel = period - rel; }
    min + rel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflect_y_folds_into_bounds() {
        for y in [-500.0, -100.0, 0.0, BALL_R, 100.0, 300.0, 500.0, HEIGHT - BALL_R, HEIGHT, 800.0] {
            let r = reflect_y(y, BALL_R);
            assert!((BALL_R..=HEIGHT - BALL_R).contains(&r), "y={y} folded to {r}");
        }
    }

    #[test]
    fn reflect_y_mirrors_across_top_wall() {
        // 100px above the top wall should fold back to 100px below it
        let y = BALL_R - 100.0;
        assert!((reflect_y(y, BALL_R) - (BALL_R + 100.0)).abs() < 0.001);
    }

    #[test]
    fn reflect_y_leaves_interior_unchanged() {
        assert!((reflect_y(300.0, BALL_R) - 300.0).abs() < 0.001);
    }

    #[test]
    fn split_ball_creates_valid_parts() {
        let ball = Ball { pos: vec2(100.0, 100.0), vel: vec2(400.0, 0.0) };
        for count in [2, 3] {
            let parts = Game::split_ball(&ball, count);
            assert_eq!(parts.len(), count);
            for p in &parts {
                assert!((p.vel.length() - 400.0).abs() < 0.01, "speed preserved");
                assert!((p.pos - ball.pos).length() < 0.01, "same position");
            }
        }
    }

    #[test]
    fn check_field_clear_ends_game_when_past_win_score() {
        let mut game = Game::new();
        game.demo = false;
        game.balls = vec![];
        game.score = [5, 2];
        game.check_field_clear();
        assert!(game.winner.is_some(), "game should end when the field clears past win score");
    }

    #[test]
    fn check_field_clear_serves_new_rally_when_under_win_score() {
        let mut game = Game::new();
        game.demo = false;
        game.balls = vec![];
        game.score = [2, 2];
        game.serve_timer = 0.0;
        game.check_field_clear();
        assert!(game.winner.is_none(), "should not end below win score");
        assert!(game.serve_timer > 0.0, "should schedule a new rally");
    }

    #[test]
    fn spawn_block_stays_in_a_half_and_carries_a_kind() {
        for _ in 0..50 {
            let b = Game::spawn_block();
            assert!((90.0..GATE_X - 90.0).contains(&b.x) || (GATE_X + 90.0..WIDTH - 90.0).contains(&b.x), "x={}", b.x);
            assert!(b.y >= ZONE_TOP && b.y <= ZONE_BOTTOM, "y={}", b.y);
            assert!(b.life > 0.0);
        }
    }

    #[test]
    fn check_blocks_breaks_block_and_reveals_powerup() {
        let mut game = Game::new();
        game.blocks = vec![Block { x: 200.0, y: 300.0, kind: PowerupType::Split3, life: 5.0 }];
        game.balls = vec![Ball { pos: vec2(200.0, 300.0), vel: vec2(100.0, 0.0) }];
        game.check_blocks();
        assert!(game.blocks.is_empty(), "block should break");
        assert_eq!(game.powerups.len(), 1, "powerup should be revealed");
        assert_eq!(game.powerups[0].kind, PowerupType::Split3);
    }

    #[test]
    fn check_powerups_splits_ball_on_hit() {
        let mut game = Game::new();
        game.demo = false;
        game.balls = vec![Ball { pos: vec2(400.0, 300.0), vel: vec2(400.0, 0.0) }];
        game.powerups = vec![Powerup { x: 400.0, y: 300.0, kind: PowerupType::Split2, life: 5.0 }];
        game.check_powerups();
        assert_eq!(game.balls.len(), 2, "ball should split into 2");
        assert!(game.powerups.is_empty(), "powerup should be consumed");
    }

    #[test]
    fn check_powerups_grow_paddle_keeps_ball_and_grows_both_paddles() {
        let mut game = Game::new();
        game.demo = false;
        game.balls = vec![Ball { pos: vec2(400.0, 300.0), vel: vec2(400.0, 0.0) }];
        game.powerups = vec![Powerup { x: 400.0, y: 300.0, kind: PowerupType::GrowPaddle, life: 5.0 }];
        assert_eq!(game.paddle_h(), PADDLE_H);
        game.check_powerups();
        assert_eq!(game.balls.len(), 1, "ball should be kept");
        assert!(game.powerups.is_empty(), "powerup should be consumed");
        assert_eq!(game.grow_timer, GROW_DURATION);
        assert_eq!(game.paddle_h(), PADDLE_H + GROW_BONUS);
    }

    #[test]
    fn check_powerups_nova_splits_every_ball() {
        let mut game = Game::new();
        game.demo = false;
        game.balls = vec![
            Ball { pos: vec2(400.0, 300.0), vel: vec2(400.0, 0.0) },
            Ball { pos: vec2(500.0, 300.0), vel: vec2(400.0, 0.0) },
        ];
        game.powerups = vec![Powerup { x: 400.0, y: 300.0, kind: PowerupType::Nova, life: 5.0 }];
        game.check_powerups();
        assert_eq!(game.balls.len(), 4, "Nova should split every ball into 2");
        assert!(game.powerups.is_empty(), "Nova consumed");
    }

    #[test]
    fn nearest_aim_target_prefers_multiplier_over_closer_speedup() {
        let mut game = Game::new();
        game.powerups = vec![
            Powerup { x: 120.0, y: 300.0, kind: PowerupType::SpeedUp, life: 5.0 },
            Powerup { x: 500.0, y: 300.0, kind: PowerupType::Split4, life: 5.0 },
            Powerup { x: 700.0, y: 300.0, kind: PowerupType::Split6, life: 5.0 },
        ];
        let found = game.nearest_aim_target(vec2(40.0, 300.0)).unwrap();
        assert!((found - vec2(500.0, 300.0)).length() < 0.01, "nearest multiplier wins even though a speedup is closer");
    }

    #[test]
    fn nearest_aim_target_prefers_multiplier_block_over_closer_speedup() {
        let mut game = Game::new();
        game.blocks = vec![Block { x: 500.0, y: 300.0, kind: PowerupType::Split4, life: 5.0 }];
        game.powerups = vec![Powerup { x: 100.0, y: 300.0, kind: PowerupType::SpeedUp, life: 5.0 }];
        let found = game.nearest_aim_target(vec2(40.0, 300.0)).unwrap();
        assert!((found - vec2(500.0, 300.0)).length() < 0.01, "multiplier block beats closer speedup powerup");
    }

    #[test]
    fn gate_gap_bounces_at_bounds() {
        let mut game = Game::new();
        game.gap_y = 50.0;
        game.gap_vy = -100.0;
        game.update_gate(1.0);
        assert!(game.gap_vy > 0.0, "gap should reflect off the top bound");
        assert!(game.gap_y >= GATE_GAP_H / 2.0 + 40.0 - 0.01);
    }

    #[test]
    fn gate_bounces_and_breaks_segment_on_hit() {
        let mut game = Game::new();
        game.gap_y = 300.0; // gap spans [225, 375]
        let mut pos = vec2(GATE_X - 14.0, 100.0); // left of gate, top segment
        let mut vel = vec2(100.0, 0.0);
        game.resolve_gate(&mut pos, &mut vel);
        assert!(vel.x < 0.0, "ball should bounce back off the broken segment");
        assert!(!game.broken_gate_segments.is_empty(), "segment should be broken");
    }

    #[test]
    fn broken_segment_respawns_after_delay() {
        let mut game = Game::new();
        game.gap_y = 300.0;
        let mut pos = vec2(GATE_X - 14.0, 100.0);
        let mut vel = vec2(100.0, 0.0);
        game.resolve_gate(&mut pos, &mut vel);
        assert_eq!(game.broken_gate_segments.len(), 1);
        // ball moved past the gate; gap is unchanged; expired segment must solidify
        game.elapsed = GATE_RESPAWN_TIME + 0.1;
        let mut pos2 = vec2(GATE_X, 300.0);
        let mut vel2 = vec2(100.0, 0.0);
        game.resolve_gate(&mut pos2, &mut vel2);
        assert!(game.broken_gate_segments.is_empty(), "expired segments should re-solidify");
    }

    #[test]
    fn gate_passes_through_gap() {
        let mut game = Game::new();
        game.gap_y = 300.0; // gap spans [225, 375]
        let mut pos = vec2(GATE_X, 300.0); // inside the gap
        let mut vel = vec2(100.0, 0.0);
        game.resolve_gate(&mut pos, &mut vel);
        assert!(vel.x > 0.0, "ball should pass through the gap");
    }
}
