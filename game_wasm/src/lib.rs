
mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// 0 = Rumput, 1 = Pagar, 2 = Lantai Es, 3 = Parit Berarus
const MAPS: [[[u8; 15]; 10]; 3] = [
    [
        [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,2,2,2,2,2,0,0,0,0,0,0,1],
        [1,0,0,2,2,2,2,2,0,0,1,1,0,0,1],
        [1,0,0,2,2,2,2,2,0,0,0,0,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,1,1,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
    ],
    [
        [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,2,2,2,0,0,0,0,0,0,0,0,1],
        [1,0,0,2,2,2,0,0,0,0,1,1,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,1,1,0,0,3,3,3,0,0,0,0,1],
        [1,0,0,0,0,0,0,3,3,3,0,0,0,0,1],
        [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
    ],
    [
        [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,2,2,2,2,2,0,0,0,0,0,0,1],
        [1,0,0,2,2,2,2,2,0,0,1,1,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,3,3,3,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
        [1,0,0,1,1,0,0,2,2,2,0,0,0,0,1],
        [1,0,0,0,0,0,0,2,2,2,0,0,0,0,1],
        [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
    ],
];

// Vektor arus parit
const WIND: Vec2 = Vec2 { x: 0.6, y: 0.0 };

const CARROTS: [&[(u8, u8)]; 3] = [
    &[(4, 1), (12, 2), (13, 8)],
    &[(4, 2), (13, 1), (8, 8), (13, 8), (7, 4)],
    &[(1, 1), (5, 2), (13, 1), (3, 5), (8, 8), (13, 8), (12, 4)],
];

const CARROT: [&str; 16] = [
    "................",
    "......g..g......",
    ".....gg.gg......",
    "......gggg......",
    ".......gg.......",
    ".....oooooo.....",
    ".....oooooo.....",
    "......oooo......",
    "......oOoo......",
    "......oooo......",
    ".......oo.......",
    ".......oO.......",
    ".......oo.......",
    "........o.......",
    "................",
    "................",
];

const RABBIT: [&str; 16] = [
    "....ww....ww....",
    "...wppw..wppw...",
    "...wppw..wppw...",
    "...wppw..wppw...",
    "....wwwwwwww....",
    "...wwwwwwwwww...",
    "..wwkwwwwwwkww..",
    "..wwwwwppwwwww..",
    "...wwwwwwwwww...",
    "....wwwwwwww....",
    "...wwwwwwwwww...",
    "..wwwwwwwwwwww..",
    "..wwwwwwwwwwww..",
    "...wwwwwwwwww...",
    "...www....www...",
    "................",
];

const FARMER: [&str; 16] = [
    "......yyyy......",
    ".....yyyyyy.....",
    "..yyyyyyyyyyyy..",
    "....ssssssss....",
    "....sksssskS....",
    "....ssssssss....",
    ".....ssrrss.....",
    "...bbbbbbbbbb...",
    "..bbbbbbbbbbbb..",
    ".ss.bbbbbbbb.ss.",
    ".ss.bbbbbbbb.ss.",
    "....bbbbbbbb....",
    "....bbb..bbb....",
    "....bbb..bbb....",
    "...nnnn..nnnn...",
    "................",
];

// Patroli dan pengejaran petani
const START: Vec2 = Vec2 { x: 32.0, y: 112.0 };
const PATROL_P1: Vec2 = Vec2 { x: 128.0, y: 96.0 };
const PATROL_P2: Vec2 = Vec2 { x: 192.0, y: 96.0 };
const PATROL_SPEED: f32 = 0.5;
const CHASE_SPEED: f32 = 0.9;
const CHASE_MEMORY: u32 = 90;

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    spotted_count: u32,
    patrol_target: Vec2,
    alert: u32,
    trail: Vec<Vec2>,
    level: usize,
    carrots: Vec<Vec2>,
    won: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: PATROL_P2,
            trainer_dir: Vec2::new(-1.0, 0.0),
            spotted: false,
            spotted_count: 0,
            patrol_target: PATROL_P1,
            alert: 0,
            trail: Vec::new(),
            level: 0,
            carrots: Vec::new(),
            won: false,
            input_mask: 0,
        };

        engine.load_level(0);
        engine.render();
        engine
    }

    pub fn set_level(&mut self, level: u32) {
        self.load_level((level.clamp(1, 3) - 1) as usize);
        self.render();
    }

    pub fn get_level(&self) -> u32 {
        self.level as u32 + 1
    }

    pub fn get_carrots_left(&self) -> u32 {
        self.carrots.len() as u32
    }

    pub fn is_won(&self) -> bool {
        self.won
    }

    fn load_level(&mut self, level: usize) {
        self.level = level;
        self.player_pos = START;
        self.player_vel = Vec2::new(0.0, 0.0);
        self.spotted = false;
        self.won = false;

        self.trainer_pos = PATROL_P2;
        self.trainer_dir = Vec2::new(-1.0, 0.0);
        self.patrol_target = PATROL_P1;
        self.alert = 0;
        self.trail.clear();

        self.carrots = CARROTS[level]
            .iter()
            .map(|&(x, y)| Vec2::new(x as f32 * 16.0, y as f32 * 16.0))
            .collect();
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn set_spotted_count(&mut self, count: u32) {
        self.spotted_count = count;
    }

    pub fn get_spotted_count(&self) -> u32 {
        self.spotted_count
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
        if self.won {
            self.render();
            return;
        }

        let mut input = Vec2::new(0.0, 0.0);

        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(
            self.player_pos.x + 8.0,
            self.player_pos.y + 8.0,
        );

        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(
                    target.sub(self.player_vel).scale(0.1),
                );
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(
                Vec2::new(1.0, 0.0),
            );
            next.x = self.player_pos.x;
        }

        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(
                Vec2::new(0.0, 1.0),
            );
            next.y = self.player_pos.y;
        }

        self.player_pos = next;

        // Mengambil wortel
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));

        self.carrots.retain(|carrot| {
            carrot
                .add(Vec2::new(8.0, 8.0))
                .sub(player_center)
                .norm()
                >= 11.0
        });

        // Perpindahan level setelah semua wortel terkumpul
        if self.carrots.is_empty() {
            if self.level < 2 {
                self.load_level(self.level + 1);
                self.render();
                return;
            } else {
                self.won = true;
            }
        }

        let was_spotted = self.spotted;

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );

        if self.spotted && !was_spotted {
            self.spotted_count += 1;
        }

        self.move_farmer();

        if self.trainer_pos.sub(self.player_pos).norm() < 10.0 {
            self.reset_positions();
        }

        self.render();
    }

    fn move_farmer(&mut self) {
        if self.spotted {
            self.alert = CHASE_MEMORY;
        }

        if self.alert > 0 {
            self.alert -= 1;
            self.chase();
        } else if let Some(back) = self.trail.pop() {
            self.trainer_dir = back.sub(self.trainer_pos).normalize();
            self.trainer_pos = back;
        } else {
            self.patrol();
        }
    }

    fn chase(&mut self) {
        let d = self.player_pos.sub(self.trainer_pos);
        self.trainer_dir = d.normalize();
        let step = self.trainer_dir.scale(CHASE_SPEED);

        self.trail.push(self.trainer_pos);

        if !self.hits_wall(
            self.trainer_pos.x + step.x,
            self.trainer_pos.y,
        ) {
            self.trainer_pos.x += step.x;
        }

        if !self.hits_wall(
            self.trainer_pos.x,
            self.trainer_pos.y + step.y,
        ) {
            self.trainer_pos.y += step.y;
        }
    }

    fn patrol(&mut self) {
        let d = self.patrol_target.sub(self.trainer_pos);

        if d.norm() <= PATROL_SPEED {
            self.trainer_pos = self.patrol_target;
            self.patrol_target = if self.patrol_target == PATROL_P1 {
                PATROL_P2
            } else {
                PATROL_P1
            };
            return;
        }

        self.trainer_dir = d.normalize();
        self.trainer_pos = self.trainer_pos.add(
            self.trainer_dir.scale(PATROL_SPEED),
        );
    }

    fn reset_positions(&mut self) {
        self.player_pos = START;
        self.player_vel = Vec2::new(0.0, 0.0);
        self.trainer_pos = PATROL_P2;
        self.trainer_dir = Vec2::new(-1.0, 0.0);
        self.patrol_target = PATROL_P1;
        self.spotted = false;
        self.alert = 0;
        self.trail.clear();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32)
            .div_euclid(16)
            .clamp(0, 14) as usize;

        let ty = (py.floor() as i32)
            .div_euclid(16)
            .clamp(0, 9) as usize;

        MAPS[self.level][ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;

        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        rgba: [u8; 4],
    ) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);

                if px >= 0
                    && px < WIDTH as i32
                    && py >= 0
                    && py < HEIGHT as i32
                {
                    let idx = (
                        (py as usize) * WIDTH + (px as usize)
                    ) * 4;

                    self.buffer[idx..idx + 4]
                        .copy_from_slice(&rgba);
                }
            }
        }
    }

    fn draw_sprite(&mut self, at: Vec2, sprite: &[&str; 16]) {
        for (dy, row) in sprite.iter().enumerate() {
            for (dx, ch) in row.bytes().enumerate() {
                let c = match ch {
                    b'w' => [250, 250, 250, 255],
                    b'p' => [245, 150, 175, 255],
                    b'k' | b'S' => [30, 30, 40, 255],
                    b'y' => [225, 190, 80, 255],
                    b's' => [240, 195, 150, 255],
                    b'r' => [170, 60, 60, 255],
                    b'b' => [50, 90, 200, 255],
                    b'n' => [100, 65, 40, 255],

                    // Warna wortel
                    b'g' => [40, 160, 50, 255],
                    b'o' => [255, 140, 0, 255],
                    b'O' => [190, 90, 0, 255],

                    _ => continue,
                };

                self.draw_rect(
                    at.x as i32 + dx as i32,
                    at.y as i32 + dy as i32,
                    1,
                    1,
                    c,
                );
            }
        }
    }

    // Menggambar vektor
    fn draw_vector(
        &mut self,
        from: Vec2,
        v: Vec2,
        rgba: [u8; 4],
    ) {
        let n = v.norm() as i32;
        let unit = v.normalize();

        for t in 0..=n {
            let p = from.add(unit.scale(t as f32));
            self.draw_rect(
                p.x as i32,
                p.y as i32,
                1,
                1,
                rgba,
            );
        }
    }

    fn render(&mut self) {
        // Menggambar peta
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAPS[self.level][ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [60, 120, 200, 255],
                    _ => [130, 200, 100, 255],
                };

                self.draw_rect(
                    tx as i32 * 16,
                    ty as i32 * 16,
                    16,
                    16,
                    c,
                );
            }
        }

        // Menggambar wortel
        for carrot in self.carrots.clone() {
            self.draw_sprite(carrot, &CARROT);
        }

        let center = Vec2::new(8.0, 8.0);
        let (tx, ty) = (
            self.trainer_pos.x as i32,
            self.trainer_pos.y as i32,
        );

        self.draw_sprite(self.trainer_pos, &FARMER);

        // Garis arah pandang petani
        self.draw_vector(
            self.trainer_pos.add(center),
            self.trainer_dir.scale(20.0),
            [255, 235, 120, 255],
        );

        if self.spotted {
            self.draw_rect(
                tx + 6,
                ty - 12,
                4,
                8,
                [255, 50, 50, 255],
            );

            self.draw_rect(
                tx + 6,
                ty - 2,
                4,
                2,
                [255, 50, 50, 255],
            );
        }

        self.draw_sprite(self.player_pos, &RABBIT);

        // Garis kecepatan kelinci
        self.draw_vector(
            self.player_pos.add(center),
            self.player_vel.scale(10.0),
            [225, 55, 55, 255],
        );
    }
}


