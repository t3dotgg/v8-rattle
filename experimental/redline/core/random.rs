// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/random.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// Deterministic pseudo random generator (xoshiro256**). Every worker and
/// every command owns one, seeded from the run seed, so that a run can be
/// replayed from its event log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Random {
    pub state: [usize; 4],
}

impl Random {
    #[inline]
    pub unsafe fn new(seed: usize) -> Self {
        let this = Self { state: rt::room!([usize; 4]) };
        this.seed(seed);
        this
    }

    #[inline]
    pub unsafe fn seed(&self, mut seed: usize) {
        // splitmix64 to spread the seed over the state.
        for word in rt::each_in(self.state.p()) {
            seed = seed.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            *word.m() = z ^ (z >> 31);
        }
    }

    #[inline]
    pub unsafe fn next(&self) -> usize {
        let result = Self::rotl(self.state[1].wrapping_mul(5), 7).wrapping_mul(9);
        let t = self.state[1] << 17;
        self.m().state[2] ^= self.state[0];
        self.m().state[3] ^= self.state[1];
        self.m().state[1] ^= self.state[2];
        self.m().state[0] ^= self.state[3];
        self.m().state[2] ^= t;
        self.m().state[3] = Self::rotl(self.state[3], 45);
        result
    }

    /// Uniform in [0, n). n == 0 returns 0.
    #[inline]
    pub unsafe fn uniform(&self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        // Lemire's nearly divisionless method.
        let mut l: usize = 0;
        let mut h = Self::mul_high(self.next(), n, l.p());
        if l < n {
            let t: usize = 0usize.wrapping_sub(n) % n;
            while l < t {
                h = Self::mul_high(self.next(), n, l.p());
            }
        }
        h
    }

    #[inline]
    pub unsafe fn index(&self, n: usize) -> usize { self.uniform(n) }

    /// Uniform in [lo, hi] (inclusive).
    #[inline]
    pub unsafe fn range(&self, lo: isize, hi: isize) -> isize {
        if hi <= lo {
            return lo;
        }
        let span = (hi as usize).wrapping_sub(lo as usize);
        if span == usize::MAX {
            return self.next() as isize;
        }
        lo.wrapping_add(self.uniform(span + 1) as isize)
    }

    /// Uniform in [0, 1).
    #[inline]
    pub unsafe fn double(&self) -> f64 { (self.next() >> 11) as f64 * 1.1102230246251565e-16 }

    #[inline]
    pub unsafe fn chance(&self, probability: f64) -> bool { self.double() < probability }

    #[inline]
    pub unsafe fn coin(&self) -> bool { (self.next() & 1) != 0 }

    #[inline]
    pub unsafe fn pick<T: Copy>(&self, items: Ptr<vector<T, allocator<T>>>) -> Ptr<T> {
        items.index(self.index(items.size()))
    }

    #[inline]
    pub unsafe fn pick_mut<T: Copy>(&self, items: Ptr<vector<T, allocator<T>>>) -> Ptr<T> {
        items.index_mut(self.index(items.size()))
    }

    #[inline]
    pub unsafe fn pick_initializer_list<T: Copy>(&self, items: initializer_list<T>) -> T {
        *items.begin().add(self.index(items.size()))
    }

    /// Index drawn with the given (non-negative) weights.
    #[inline]
    pub unsafe fn weighted(&self, weights: Ptr<vector<f64, allocator<f64>>>) -> usize {
        let mut total: f64 = 0.0;
        let mut last_positive: usize = 0;
        for i in 0..weights.size() {
            total += *weights.index(i);
            if *weights.index(i) > 0.0 {
                last_positive = i;
            }
        }
        if total <= 0.0 {
            return self.index(weights.size());
        }
        let mut r = self.double() * total;
        for i in 0..weights.size() {
            if r < *weights.index(i) {
                return i;
            }
            r -= *weights.index(i);
        }
        last_positive
    }

    /// Geometric-ish small count: 0 with probability 1-p, else 1 + ...
    #[inline]
    pub unsafe fn small_count(&self, max: i32, continue_probability: f64) -> i32 {
        let mut n: i32 = 0;
        while n < max && self.chance(continue_probability) {
            n += 1;
        }
        n
    }

    /// A fresh generator derived from this one (for sub-tasks that must not
    /// disturb the main stream).
    #[inline]
    pub unsafe fn fork(&self) -> Self { Self::new(self.next()) }

    #[inline]
    pub unsafe fn rotl(x: usize, k: i32) -> usize {
        x.wrapping_shl(k as u32) | x.wrapping_shr(64i32.wrapping_sub(k) as u32)
    }

    /// Full 64 x 64 -> 128 bit product: returns the high 64 bits and writes
    /// the low 64 bits to *lo. The portable branch is for 32-bit targets
    /// (ia32, arm), which have no __uint128_t. Both branches give the same
    /// result, so a seed gives the same run on every target.
    #[inline]
    pub unsafe fn mul_high(a: usize, b: usize, lo: Ptr<usize>) -> usize {
        let m = (a as u128).wrapping_mul(b as u128);
        *lo.m() = m as usize;
        (m >> 64) as usize
    }
}
