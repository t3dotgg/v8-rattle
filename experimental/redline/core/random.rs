// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/random.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;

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
        let mut this = Self { state: rt::room!([usize; 4]) };
        Self::seed(&raw mut this, seed);
        this
    }

    #[inline]
    pub unsafe fn seed(this: *mut Self, mut seed: usize) {
        // splitmix64 to spread the seed over the state.
        for word in rt::each_in(&raw mut (*this).state) {
            seed = seed.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            *word = z ^ (z >> 31);
        }
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> usize {
        let result = Self::rotl((*this).state[1].wrapping_mul(5), 7).wrapping_mul(9);
        let t = (*this).state[1] << 17;
        (*this).state[2] ^= (*this).state[0];
        (*this).state[3] ^= (*this).state[1];
        (*this).state[1] ^= (*this).state[2];
        (*this).state[0] ^= (*this).state[3];
        (*this).state[2] ^= t;
        (*this).state[3] = Self::rotl((*this).state[3], 45);
        result
    }

    /// Uniform in [0, n). n == 0 returns 0.
    #[inline]
    pub unsafe fn uniform(this: *mut Self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        // Lemire's nearly divisionless method.
        let mut l: usize = 0;
        let mut h = Self::mul_high(Self::next(this), n, &raw mut l);
        if l < n {
            let t: usize = 0usize.wrapping_sub(n) % n;
            while l < t {
                h = Self::mul_high(Self::next(this), n, &raw mut l);
            }
        }
        h
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, n: usize) -> usize { Self::uniform(this, n) }

    /// Uniform in [lo, hi] (inclusive).
    #[inline]
    pub unsafe fn range(this: *mut Self, lo: isize, hi: isize) -> isize {
        if hi <= lo {
            return lo;
        }
        let span = (hi as usize).wrapping_sub(lo as usize);
        if span == usize::MAX {
            return Self::next(this) as isize;
        }
        lo.wrapping_add(Self::uniform(this, span + 1) as isize)
    }

    /// Uniform in [0, 1).
    #[inline]
    pub unsafe fn double(this: *mut Self) -> f64 { (Self::next(this) >> 11) as f64 * 1.1102230246251565e-16 }

    #[inline]
    pub unsafe fn chance(this: *mut Self, probability: f64) -> bool { Self::double(this) < probability }

    #[inline]
    pub unsafe fn coin(this: *mut Self) -> bool { (Self::next(this) & 1) != 0 }

    #[inline]
    pub unsafe fn pick<T: Copy>(this: *mut Self, items: *const vector<T, allocator<T>>) -> *const T {
        vector::<T, allocator<T>>::index(items, Self::index(this, vector::<T, allocator<T>>::size(items)))
    }

    #[inline]
    pub unsafe fn pick_mut<T: Copy>(this: *mut Self, items: *mut vector<T, allocator<T>>) -> *mut T {
        vector::<T, allocator<T>>::index_mut(items, Self::index(this, vector::<T, allocator<T>>::size(items)))
    }

    #[inline]
    pub unsafe fn pick_initializer_list<T: Copy>(this: *mut Self, items: initializer_list<T>) -> T {
        *items.begin().add(Self::index(this, items.size()))
    }

    /// Index drawn with the given (non-negative) weights.
    #[inline]
    pub unsafe fn weighted(this: *mut Self, weights: *const vector<f64, allocator<f64>>) -> usize {
        let mut total: f64 = 0.0;
        let mut last_positive: usize = 0;
        for i in 0..vector::<f64, allocator<f64>>::size(weights) {
            total += *vector::<f64, allocator<f64>>::index(weights, i);
            if *vector::<f64, allocator<f64>>::index(weights, i) > 0.0 {
                last_positive = i;
            }
        }
        if total <= 0.0 {
            return Self::index(this, vector::<f64, allocator<f64>>::size(weights));
        }
        let mut r = Self::double(this) * total;
        for i in 0..vector::<f64, allocator<f64>>::size(weights) {
            if r < *vector::<f64, allocator<f64>>::index(weights, i) {
                return i;
            }
            r -= *vector::<f64, allocator<f64>>::index(weights, i);
        }
        last_positive
    }

    /// Geometric-ish small count: 0 with probability 1-p, else 1 + ...
    #[inline]
    pub unsafe fn small_count(this: *mut Self, max: i32, continue_probability: f64) -> i32 {
        let mut n: i32 = 0;
        while n < max && Self::chance(this, continue_probability) {
            n += 1;
        }
        n
    }

    /// A fresh generator derived from this one (for sub-tasks that must not
    /// disturb the main stream).
    #[inline]
    pub unsafe fn fork(this: *mut Self) -> Self { Self::new(Self::next(this)) }

    #[inline]
    pub unsafe fn rotl(x: usize, k: i32) -> usize {
        x.wrapping_shl(k as u32) | x.wrapping_shr(64i32.wrapping_sub(k) as u32)
    }

    /// Full 64 x 64 -> 128 bit product: returns the high 64 bits and writes
    /// the low 64 bits to *lo. The portable branch is for 32-bit targets
    /// (ia32, arm), which have no __uint128_t. Both branches give the same
    /// result, so a seed gives the same run on every target.
    #[inline]
    pub unsafe fn mul_high(a: usize, b: usize, lo: *mut usize) -> usize {
        let m = (a as u128).wrapping_mul(b as u128);
        *lo = m as usize;
        (m >> 64) as usize
    }
}
