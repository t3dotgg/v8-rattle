// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::src::base::hashing::Hasher;
use crate::src::base::vector::Vector_u8;
use crate::src::copies::lib::span::{span_const_u8, span_u8};
use crate::src::d8::copies::lib::__iterator::access::{
    begin_Vector_u8, begin_span_const_u8, begin_span_u8, end_Vector_u8, end_span_const_u8, end_span_u8,
};

impl Hasher {
    // Hash a collection of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn AddRange_span_const_u8(this: *mut Self, collection: span_const_u8) -> *mut Self {
        Self::AddRange___wrap_iter_const_u8_ptr(this, begin_span_const_u8(collection), end_span_const_u8(collection))
    }

    #[inline]
    pub unsafe fn AddRange_span_u8(this: *mut Self, collection: span_u8) -> *mut Self {
        Self::AddRange___wrap_iter_u8_ptr(this, begin_span_u8(collection), end_span_u8(collection))
    }

    #[inline]
    pub unsafe fn AddRange_Vector_u8(this: *mut Self, collection: Vector_u8) -> *mut Self {
        Self::AddRange_u8_ptr(this, begin_Vector_u8(collection), end_Vector_u8(collection))
    }

    // Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn Combine_i32_f64_f64(ts: i32, ts_2: *const f64, ts_3: *const f64) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_f64(&raw mut hasher, *ts_2);
        Self::Add_f64(&raw mut hasher, *ts_3);
        hasher.hash()
    }
}

// TODO(clemensb): Depending on the types in this template the compiler might
// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_i32_f64_f64(vs: i32, vs_2: *const f64, vs_3: *const f64) -> usize {
    Hasher::Combine_i32_f64_f64(vs, vs_2, vs_3)
}
