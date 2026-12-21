// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::src::base::hashing::Hasher;
use rt::{Place as _, Ptr, Text as _};

impl Hasher {
    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_f64(ts: i32, ts_2: Ptr<f64>, ts_3: Ptr<f64>) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add(*ts_2);
        hasher.add(*ts_3);
        hasher.hash()
    }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine(vs: i32, vs_2: Ptr<f64>, vs_3: Ptr<f64>) -> usize { Hasher::combine_f64(vs, vs_2, vs_3) }
