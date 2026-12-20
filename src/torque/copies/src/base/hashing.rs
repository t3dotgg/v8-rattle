// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::utility::pair;
use crate::src::base::hashing::{HashUsizeSymbol, Hasher};
use crate::src::torque::earley_parser::{Rule, Symbol};
use crate::src::torque::types::Type;

impl Hasher {
    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_usize_rule(
        ts: *const Rule,
        ts_2: *const usize,
        ts_3: *const usize,
        ts_4: *const usize,
    ) -> usize {
        let mut hasher: Self = Self::new();
        Self::add_2::<*const Rule, Rule>(&raw mut hasher, ts);
        Self::add::<usize>(&raw mut hasher, *ts_2);
        Self::add::<usize>(&raw mut hasher, *ts_3);
        Self::add::<usize>(&raw mut hasher, *ts_4);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value(v: *const pair<usize, *mut Symbol>) -> usize {
    Hasher::combine_ptr_2::<*mut Symbol, Symbol>((*v).first, &raw const (*v).second)
}

impl HashUsizeSymbol {
    #[inline(always)]
    pub unsafe fn call_usize(self, v: *const pair<usize, *mut Symbol>) -> usize { hash_value(v) }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_rule(vs: *const Rule, vs_2: *const usize, vs_3: *const usize, vs_4: *const usize) -> usize {
    Hasher::combine_usize_rule(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize(vs: usize, vs_2: *const *const Type) -> usize {
    Hasher::combine_ptr_2::<*const Type, Type>(vs, vs_2)
}
