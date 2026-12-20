// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::iterator::{begin_mut, end_mut_2};
use crate::lib::span::span;
use crate::src::base::hashing::Hasher;
use crate::src::base::vector::Vector;

impl Hasher {
    /// Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_span(this: *mut Self, collection: span<u8, *const u8>) -> *mut Self {
        Self::add_range_with_last_str_wrap_iter(this, begin_mut(collection), end_mut_2(collection))
    }

    #[inline]
    pub unsafe fn add_range_span_2(this: *mut Self, collection: span<u8>) -> *mut Self {
        Self::add_range_with_last_u8_wrap_iter(this, begin_mut(collection), end_mut_2(collection))
    }

    #[inline]
    pub unsafe fn add_range_vector_2(this: *mut Self, collection: Vector<u8>) -> *mut Self {
        Self::add_range_with_last_u8(this, begin_mut(collection), end_mut_2(collection))
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_i32_f64(ts: i32, ts_2: *const f64, ts_3: *const f64) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add::<f64, f64, ()>(&raw mut hasher, *ts_2);
        Self::add::<f64, f64, ()>(&raw mut hasher, *ts_3);
        hasher.hash()
    }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine(vs: i32, vs_2: *const f64, vs_3: *const f64) -> usize {
    Hasher::combine_i32_f64(vs, vs_2, vs_3)
}
