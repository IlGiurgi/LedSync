// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Java semantics the effects rely on, so the Windows version lights the LEDs exactly like the phone.

/// Java's Math.round(double): floor(x + 0.5).
#[inline]
pub fn round(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}

/// Java's Math.round(float).
#[inline]
pub fn roundf(x: f32) -> i32 {
    (x + 0.5).floor() as i32
}

/// java.util.Random: the same 48-bit generator, so tests can compare frames with the Java version.
pub struct JRandom {
    seed: u64,
}

const MULT: u64 = 0x5DEECE66D;
const MASK: u64 = (1 << 48) - 1;

impl JRandom {
    pub fn new(seed: i64) -> Self {
        JRandom { seed: (seed as u64 ^ MULT) & MASK }
    }

    pub fn from_time() -> Self {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as i64).unwrap_or(42);
        Self::new(t ^ 0x2545F4914F6CDD1D)
    }

    fn next(&mut self, bits: u32) -> i32 {
        self.seed = (self.seed.wrapping_mul(MULT).wrapping_add(0xB)) & MASK;
        (self.seed >> (48 - bits)) as i64 as i32
    }

    pub fn next_int(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            return 0;
        }
        if bound & -bound == bound {
            return ((bound as i64 * self.next(31) as i64) >> 31) as i32;
        }
        let mut bits = self.next(31);
        let mut val = bits % bound;
        while bits.wrapping_sub(val).wrapping_add(bound - 1) < 0 {
            bits = self.next(31);
            val = bits % bound;
        }
        val
    }

    pub fn next_double(&mut self) -> f64 {
        let hi = (self.next(26) as i64) << 27;
        let lo = self.next(27) as i64;
        (hi + lo) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}
