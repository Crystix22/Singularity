//! Small helpers for timing and random numbers.

pub type Vec3 = [f32; 3];

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// How far `t` is from `a` to `b`, from 0 to 1.
pub fn seg(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// Eases in and out, for `x` from 0 to 1.
pub fn ease(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

/// Moves `now` towards `goal`. A higher `rate` gets there faster.
pub fn approach(now: &mut f32, goal: f32, rate: f32, dt: f32) {
    *now += (goal - *now) * (dt * rate).min(1.0);
}

/// Small, fast random numbers (xorshift). Not for anything secret.
#[derive(Clone, Debug)]
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// From 0 up to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        mix(a, b, self.unit())
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seg_stays_between_zero_and_one() {
        assert_eq!(seg(0.0, 1.0, 2.0), 0.0);
        assert_eq!(seg(1.5, 1.0, 2.0), 0.5);
        assert_eq!(seg(9.0, 1.0, 2.0), 1.0);
    }

    #[test]
    fn random_numbers_are_in_range_and_spread_out() {
        let mut r = Random::new(7);
        let all: Vec<f32> = (0..2000).map(|_| r.unit()).collect();
        assert!(all.iter().all(|x| (0.0..1.0).contains(x)));
        let mean = all.iter().sum::<f32>() / 2000.0;
        assert!((mean - 0.5).abs() < 0.03, "mean {mean}");
        assert!((0..500).all(|_| r.below(3) < 3));
    }
}
