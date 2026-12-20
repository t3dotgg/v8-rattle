// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/random.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_f64};
use crate::lib::initializer_list::initializer_list;

/// Deterministic pseudo random generator (xoshiro256**). Every worker and
/// every command owns one, seeded from the run seed, so that a run can be
/// replayed from its event log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Random {
    pub state_: [usize; 4],
}

impl Random {
    #[inline]
    pub unsafe fn new(seed: usize) -> Self {
        let mut this = Self { state_: rt::room!([usize; 4]) };
        Self::Seed(&raw mut this, seed);
        this
    }

    #[inline]
    pub unsafe fn Seed(this: *mut Self, mut seed: usize) {
        // splitmix64 to spread the seed over the state.
        for word in rt::each_in(&raw mut (*this).state_) {
            seed = seed.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            *word = z ^ (z >> 31);
        }
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> usize {
        let result = Self::Rotl((*this).state_[1].wrapping_mul(5), 7).wrapping_mul(9);
        let t = (*this).state_[1] << 17;
        (*this).state_[2] ^= (*this).state_[0];
        (*this).state_[3] ^= (*this).state_[1];
        (*this).state_[1] ^= (*this).state_[2];
        (*this).state_[0] ^= (*this).state_[3];
        (*this).state_[2] ^= t;
        (*this).state_[3] = Self::Rotl((*this).state_[3], 45);
        result
    }

    /// Uniform in [0, n). n == 0 returns 0.
    #[inline]
    pub unsafe fn Uniform(this: *mut Self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        // Lemire's nearly divisionless method.
        let mut l: usize = 0;
        let mut h = Self::MulHigh(Self::Next(this), n, &raw mut l);
        if l < n {
            let t: usize = rt::rem(0usize.wrapping_sub(n), n);
            while l < t {
                h = Self::MulHigh(Self::Next(this), n, &raw mut l);
            }
        }
        h
    }

    #[inline]
    pub unsafe fn Index(this: *mut Self, n: usize) -> usize { Self::Uniform(this, n) }

    /// Uniform in [lo, hi] (inclusive).
    #[inline]
    pub unsafe fn Range(this: *mut Self, lo: isize, hi: isize) -> isize {
        if hi <= lo {
            return lo;
        }
        let span = (hi as usize).wrapping_sub(lo as usize);
        if span == usize::MAX {
            return Self::Next(this) as isize;
        }
        lo.wrapping_add(Self::Uniform(this, span.wrapping_add(1)) as isize)
    }

    /// Uniform in [0, 1).
    #[inline]
    pub unsafe fn Double(this: *mut Self) -> f64 { (Self::Next(this) >> 11) as f64 * 1.1102230246251565e-16 }

    #[inline]
    pub unsafe fn Chance(this: *mut Self, probability: f64) -> bool { Self::Double(this) < probability }

    #[inline]
    pub unsafe fn Coin(this: *mut Self) -> bool { (Self::Next(this) & 1) != 0 }

    #[inline]
    pub unsafe fn Pick<T: Copy>(this: *mut Self, items: *const __Cr_vector_a38e9<T, allocator<T>>) -> *const T {
        __Cr_vector_a38e9::<T, allocator<T>>::op_index_const(
            items,
            Self::Index(this, __Cr_vector_a38e9::<T, allocator<T>>::size(items)),
        )
    }

    #[inline]
    pub unsafe fn Pick_83<T: Copy>(this: *mut Self, items: *mut __Cr_vector_a38e9<T, allocator<T>>) -> *mut T {
        __Cr_vector_a38e9::<T, allocator<T>>::op_index(
            items,
            Self::Index(this, __Cr_vector_a38e9::<T, allocator<T>>::size(items)),
        )
    }

    #[inline]
    pub unsafe fn Pick_87<T: Copy>(this: *mut Self, items: initializer_list<T>) -> T {
        *items.begin().add(Self::Index(this, items.size()))
    }

    /// Index drawn with the given (non-negative) weights.
    #[inline]
    pub unsafe fn Weighted(this: *mut Self, weights: *const vector_f64) -> usize {
        let mut total: f64 = 0.0;
        let mut last_positive: usize = 0;
        for i in 0..vector_f64::size(weights) {
            total += *vector_f64::op_index_const(weights, i);
            if *vector_f64::op_index_const(weights, i) > 0.0 {
                last_positive = i;
            }
        }
        if total <= 0.0 {
            return Self::Index(this, vector_f64::size(weights));
        }
        let mut r = Self::Double(this) * total;
        for i in 0..vector_f64::size(weights) {
            if r < *vector_f64::op_index_const(weights, i) {
                return i;
            }
            r -= *vector_f64::op_index_const(weights, i);
        }
        last_positive
    }

    /// Geometric-ish small count: 0 with probability 1-p, else 1 + ...
    #[inline]
    pub unsafe fn SmallCount(this: *mut Self, max: i32, continue_probability: f64) -> i32 {
        let mut n: i32 = 0;
        while n < max && Self::Chance(this, continue_probability) {
            n = n.wrapping_add(1);
        }
        n
    }

    /// A fresh generator derived from this one (for sub-tasks that must not
    /// disturb the main stream).
    #[inline]
    pub unsafe fn Fork(this: *mut Self) -> Self { Self::new(Self::Next(this)) }

    #[inline]
    pub unsafe fn Rotl(x: usize, k: i32) -> usize {
        x.wrapping_shl(k as u32) | x.wrapping_shr(64i32.wrapping_sub(k) as u32)
    }

    /// Full 64 x 64 -> 128 bit product: returns the high 64 bits and writes
    /// the low 64 bits to *lo. The portable branch is for 32-bit targets
    /// (ia32, arm), which have no __uint128_t. Both branches give the same
    /// result, so a seed gives the same run on every target.
    #[inline]
    pub unsafe fn MulHigh(a: usize, b: usize, lo: *mut usize) -> usize {
        let m = (a as u128).wrapping_mul(b as u128);
        *lo = m as usize;
        (m >> 64) as usize
    }
}
