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

    pub fn next_boolean(&mut self) -> bool {
        self.next(1) != 0
    }

    pub fn next_double(&mut self) -> f64 {
        let hi = (self.next(26) as i64) << 27;
        let lo = self.next(27) as i64;
        (hi + lo) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

/// Hour (0..23) and minute of the local time, like java.time.LocalTime.now().
pub fn local_hour_minute() -> (i32, i32) {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime { year: u16, month: u16, dow: u16, day: u16, hour: u16, minute: u16, second: u16, ms: u16 }
        unsafe extern "system" {
            fn GetLocalTime(t: *mut SystemTime);
        }
        let mut t = SystemTime { year: 0, month: 0, dow: 0, day: 0, hour: 0, minute: 0, second: 0, ms: 0 };
        unsafe { GetLocalTime(&mut t) };
        (t.hour as i32, t.minute as i32)
    }
    #[cfg(not(windows))]
    {
        #[repr(C)]
        struct Tm { sec: i32, min: i32, hour: i32, mday: i32, mon: i32, year: i32, wday: i32, yday: i32, isdst: i32, gmtoff: i64, zone: *const i8 }
        unsafe extern "C" {
            fn time(t: *mut i64) -> i64;
            fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
        }
        let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
        unsafe {
            let now = time(std::ptr::null_mut());
            localtime_r(&now, &mut tm);
        }
        (tm.hour, tm.min)
    }
}
