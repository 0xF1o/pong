use std::fs::File;
use std::io::{BufWriter, Write};

pub struct FrameData {
    pub dt: f32,
    pub left_y: f32,
    pub right_y: f32,
    pub ball_x: f32,
    pub ball_y: f32,
    pub vel_x: f32,
    pub vel_y: f32,
    pub score: [u32; 2],
    pub balls: usize,
}

pub struct LogRecorder {
    file: BufWriter<File>,
    pub elapsed: f32,
}

impl LogRecorder {
    pub fn new(path: &str) -> Option<Self> {
        let file = File::create(path).ok()?;
        Some(LogRecorder { file: BufWriter::new(file), elapsed: 0.0 })
    }

    pub fn frame(&mut self, d: &FrameData) {
        self.elapsed += d.dt;
        let speed = (d.vel_x * d.vel_x + d.vel_y * d.vel_y).sqrt();
        let line = format!("F,{:.3},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{},{},{}\n",
            self.elapsed, d.left_y, d.right_y, d.ball_x, d.ball_y, d.vel_x, d.vel_y, speed, d.score[0], d.score[1], d.balls);
        let _ = self.file.write_all(line.as_bytes());
        let _ = self.file.flush();
    }

    pub fn hit(&mut self, side: usize, x: f32, y: f32, speed: f32, hit: f32) {
        let line = format!("H,{:.3},{},{:.1},{:.1},{:.1},{:.2}\n", self.elapsed, side, x, y, speed, hit);
        let _ = self.file.write_all(line.as_bytes());
        let _ = self.file.flush();
    }

    pub fn goal(&mut self, winner: usize, score_l: u32, score_r: u32) {
        let line = format!("G,{:.3},{},{},{}\n", self.elapsed, winner, score_l, score_r);
        let _ = self.file.write_all(line.as_bytes());
        let _ = self.file.flush();
    }
}
