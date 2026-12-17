use std::path::Path;

use serde::Deserialize;

use crate::player_state::{PlayerDataKind, PlayerIconType, PlayerObjectData, PlayerState, Point};

#[derive(Deserialize)]
pub struct FakePlayerPoint {
    pub x: f32,
    pub y: f32,
    pub rot: f32,
    pub mode: u8,
    pub death: bool,
    pub percentage: f32,
}

#[derive(Deserialize)]
pub struct FakePlayerConfiguration {
    pub account_id: i32,
    pub username: String,
    pub level_id: i32,

    pub points: Option<Vec<FakePlayerPoint>>,
}

#[derive(Deserialize)]
struct DefaultConfiguration {
    pub level_id: i32,
    pub count: usize,
}

pub struct FakePlayerState {
    config: FakePlayerConfiguration,
    state: PlayerState,
    cycle_pos: usize,
}

impl FakePlayerState {
    pub fn new(config: FakePlayerConfiguration) -> FakePlayerState {
        let state = Self::first_state_for_config(&config);

        Self { config, state, cycle_pos: 0 }
    }

    fn first_state_for_config(config: &FakePlayerConfiguration) -> PlayerState {
        PlayerState {
            account_id: config.account_id,
            ..Default::default()
        }
    }

    pub fn config(&self) -> &FakePlayerConfiguration {
        &self.config
    }

    pub fn advance(&mut self, dt: f32) -> PlayerState {
        self.state.timestamp += dt;
        self.state.frame_number = self.state.frame_number.wrapping_add(1);
        self.state.is_dead = false;

        let percentage;

        if let Some(points) = &self.config.points {
            // loop
            let point = &points[self.cycle_pos];
            let data = Self::data_from_point(point);
            self.cycle_pos += 1;
            if self.cycle_pos >= points.len() {
                self.cycle_pos = 0;
            }

            self.state.data_kind = PlayerDataKind::Single { player: data };

            if point.death {
                self.state.death_count += 1;
                self.state.is_dead = true;
            }

            percentage = point.percentage;
        } else {
            // rng
            let died = rand::random_ratio(1, 500);

            let prev = *self.state.player1();
            let mut pos = prev.position;
            let mut rot = prev.rotation;

            if died {
                self.state.is_dead = true;
                self.state.death_count = self.state.death_count.wrapping_add(1);
                pos.x = rand::random_range(0.0..100.0);
                pos.y = rand::random_range(100.0..200.0);
            } else {
                let target_height = rand::random_range(100.0..200.0);
                let x_delta = rand::random_range(6.0..8.0);

                pos.x += x_delta;

                // hedge lightly towards the target height
                let y_delta = target_height - pos.y;

                if pos.y < 100.0 || pos.y > 200.0 {
                    pos.y += y_delta.abs().sqrt() * y_delta.signum();
                } else {
                    // even more lightly
                    pos.y += y_delta.abs().cbrt() * y_delta.signum();
                }

                rot += rand::random_range(18.0..22.0);
                if rot >= 360.0 {
                    rot -= 360.0;
                }
            }

            percentage = pos.x / 40_000.0;

            let data = PlayerObjectData {
                position: pos,
                rotation: rot,
                ..prev
            };

            self.state.data_kind = PlayerDataKind::Single { player: data };
        }

        let p1 = self.state.player1_mut();
        p1.is_visible = true;
        self.state.percentage = (percentage.clamp(0.0, 1.0) * 65535.0) as u16;

        self.state
    }

    fn data_from_point(point: &FakePlayerPoint) -> PlayerObjectData {
        PlayerObjectData {
            position: Point::new(point.x, point.y),
            rotation: point.rot,
            icon_type: PlayerIconType::try_from(point.mode).expect("invalid mode passed"),
            ..Default::default()
        }
    }
}

pub fn parse_players(dir: &Path) -> anyhow::Result<Vec<FakePlayerConfiguration>> {
    let mut out = Vec::new();
    let default_path = dir.join("default.toml");

    for entry in dir.read_dir()? {
        let e = entry?;
        if !e.file_type()?.is_file() {
            continue;
        }

        if e.path() == default_path {
            continue;
        }

        let data = std::fs::read_to_string(e.path())?;
        let config = toml::from_str(&data)?;

        out.push(config);
    }

    if default_path.exists() {
        let data = std::fs::read_to_string(default_path)?;
        let config: DefaultConfiguration = toml::from_str(&data)?;

        for i in 0..config.count {
            out.push(FakePlayerConfiguration {
                account_id: 2_000_000_000 + i as i32,
                username: format!("Player{}", i + 1),
                level_id: config.level_id,
                points: None,
            });
        }
    }

    Ok(out)
}
