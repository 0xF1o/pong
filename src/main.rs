mod game;
mod log;
mod render;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Pong".to_owned(),
        window_width: game::WIDTH as i32,
        window_height: game::HEIGHT as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_log_path() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--log" { return args.next(); }
        if let Some(p) = a.strip_prefix("--log=") { return Some(p.to_string()); }
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn parse_log_path() -> Option<String> {
    None // the web build doesn't take command-line args
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = game::Game::new();
    if let Some(path) = parse_log_path() {
        game.set_demo_log(Some(path.as_str()));
        let ok = game.logger.is_some();
        eprintln!("logging demo → {} (ok: {})", path, ok);
    }
    loop {
        game.update();
        render::draw(&game);
        next_frame().await
    }
}
