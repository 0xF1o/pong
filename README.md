# Pong

A classic Pong in Rust, built with [macroquad](https://github.com/not-fl3/macroquad).

## Run

```sh
cargo run
```

The game boots into a **demo mode** (AI vs AI). Press `SPACE` or `ENTER` to start a real match.

## Controls

| Key | Action |
| --- | --- |
| `W` / `S` | Player 1 paddle (left) |
| `Up` / `Down` | Player 2 paddle (right) |
| `A` | Toggle AI mode for the right paddle |
| `P` | Pause / resume |
| `Space` / `Enter` | Start (demo) / restart match |

## Touch / phone controls (web build)

The web build is single player (the right paddle is always AI), so your finger never covers your own paddle:

- **Tap or press `SPACE`** to start (demo) / restart.
- **Drag anywhere on the screen** (e.g. with your right thumb on the right side) to move the left (player) paddle.
- **Move the mouse** to steer the left paddle on desktop, too.

The demo exits on any tap. The game letterboxes to fit the screen and is meant for landscape play.

First to 5 points wins. The ball speeds up 8% on every paddle hit (capped at 950 px/s) — and the AI
(enabled by default) sometimes throws a trickshot at the top/bottom wall to catch you off guard.

A prediction beam shows where each ball is going (including one wall bounce and the paddle reflection). Break shield blocks to reveal powerups: `2x`/`3x`/`4x`/`6x` and `ALL` split the ball(s), `+`/`-` change speed, and `BIG` grows both paddles for 12 seconds. Restart with `Space` any time.

## Analyzing the demo

To log the demo game's movements (paddle positions, ball velocity, hits and goals) instead of watching it:

```sh
cargo run -- --log demo_log.csv
```

This writes a CSV (`F` = per-frame, `H` = paddle hit, `G` = goal). Analyze it with:

```sh
python scripts/analyze_log.py demo_log.csv
```

## Web (WebAssembly)

The game also builds to WebAssembly. The files live in `web/`:

```sh
rustup target add wasm32-unknown-unknown   # once
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/pong.wasm web/pong.wasm
```

Serve the `web/` folder with any static file server, e.g.:

```sh
python -m http.server 8623 --directory web
```

then open <http://127.0.0.1:8623/> and press `SPACE` to start.
Keyboard events require the canvas to be focused (it focuses itself on load).
