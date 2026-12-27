//! The deep rumble. It is made on the fly, so there are no sound files.

use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

const RATE: u32 = 48_000;

/// What the rumble should sound like right now. Written by the window, read by the sound thread.
#[derive(Default)]
struct Goal {
    volume: AtomicU32,
    /// Rumble above this many Hz is cut off, so higher sounds harsher.
    cutoff: AtomicU32,
    hum: AtomicU32,
}

pub struct Sound {
    goal: Arc<Goal>,
    player: rodio::Player,
    _device: rodio::MixerDeviceSink,
}

impl Sound {
    /// `None` if this computer has no working sound output.
    pub fn new() -> Option<Self> {
        let mut device = rodio::DeviceSinkBuilder::open_default_sink().ok()?;
        device.log_on_drop(false);
        let goal = Arc::new(Goal::default());
        let player = rodio::Player::connect_new(device.mixer());
        player.append(Rumble::new(goal.clone()));
        Some(Self {
            goal,
            player,
            _device: device,
        })
    }

    /// `fall` and `boom` go from 0 to 1.
    pub fn set(&self, on: bool, fall: f32, boom: f32) {
        let volume = if on {
            0.22 + fall * 0.5 + boom * 0.75
        } else {
            0.0
        };
        self.goal.volume.store(volume.to_bits(), Relaxed);
        self.goal
            .cutoff
            .store((110.0 + fall * 340.0 + boom * 260.0).to_bits(), Relaxed);
        self.goal
            .hum
            .store((36.0 + fall * 26.0 + boom * 30.0).to_bits(), Relaxed);
    }

    pub fn pause(&self, paused: bool) {
        if paused {
            self.player.pause()
        } else {
            self.player.play()
        }
    }
}

struct Rumble {
    goal: Arc<Goal>,
    random: u32,
    brown: f32,
    low: [f32; 2],
    phase: f32,
    volume: f32,
    cutoff: f32,
    hum: f32,
}

impl Rumble {
    fn new(goal: Arc<Goal>) -> Self {
        Self {
            goal,
            random: 0x9E37_79B9,
            brown: 0.0,
            low: [0.0; 2],
            phase: 0.0,
            volume: 0.0,
            cutoff: 110.0,
            hum: 36.0,
        }
    }
}

impl Iterator for Rumble {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        // Quick to get loud for a boom, slow to fade away
        let volume = f32::from_bits(self.goal.volume.load(Relaxed));
        self.volume += (volume - self.volume)
            * if volume > self.volume {
                0.0003
            } else {
                0.00004
            };
        self.cutoff += (f32::from_bits(self.goal.cutoff.load(Relaxed)) - self.cutoff) * 0.0002;
        self.hum += (f32::from_bits(self.goal.hum.load(Relaxed)) - self.hum) * 0.0002;

        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        let white = self.random as f32 / u32::MAX as f32 * 2.0 - 1.0;
        self.brown = (self.brown + white * 0.02) / 1.02;
        let keep = 1.0 - (-std::f32::consts::TAU * self.cutoff / RATE as f32).exp();
        self.low[0] += (self.brown * 5.0 - self.low[0]) * keep;
        self.low[1] += (self.low[0] - self.low[1]) * keep;
        self.phase = (self.phase + self.hum / RATE as f32).fract();
        let hum = (self.phase * std::f32::consts::TAU).sin() * 0.22;
        // tanh keeps loud moments from crackling
        Some(((self.low[1] + hum) * self.volume).tanh())
    }
}

impl rodio::Source for Rumble {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> NonZero<u16> {
        NonZero::<u16>::MIN
    }
    fn sample_rate(&self) -> NonZero<u32> {
        const { NonZero::new(RATE).unwrap() }
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loudest(goal_volume: f32, boom: f32) -> f32 {
        let goal = Arc::new(Goal::default());
        goal.volume.store(goal_volume.to_bits(), Relaxed);
        goal.cutoff
            .store((110.0f32 + boom * 260.0).to_bits(), Relaxed);
        goal.hum.store(40.0f32.to_bits(), Relaxed);
        let mut rumble = Rumble::new(goal);
        (0..RATE * 2)
            .filter_map(|_| rumble.next())
            .fold(0.0, |most, s| {
                if s.is_finite() {
                    most.max(s.abs())
                } else {
                    f32::MAX
                }
            })
    }

    #[test]
    fn it_makes_noise_when_on_and_silence_when_off() {
        assert_eq!(loudest(0.0, 0.0), 0.0);
        let (quiet, loud) = (loudest(0.22, 0.0), loudest(1.4, 1.0));
        assert!(quiet > 0.02 && quiet < 0.5, "quiet was {quiet}");
        assert!(loud > quiet * 2.0 && loud <= 1.0, "loud was {loud}");
    }
}
