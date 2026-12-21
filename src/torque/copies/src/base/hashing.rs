// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::utility::pair;
use crate::src::base::hashing::{Hasher, hash};
use crate::src::torque::earley_parser::{Rule, Symbol};
use crate::src::torque::types::Type;
use rt::{Place as _, Ptr, Text as _};

impl Hasher {
    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_usize_rule(ts: Ptr<Rule>, ts_2: Ptr<usize>, ts_3: Ptr<usize>, ts_4: Ptr<usize>) -> usize {
        let hasher: Self = Self::new();
        hasher.add_2::<Ptr<Rule>, _, _>(ts);
        hasher.add(*ts_2);
        hasher.add(*ts_3);
        hasher.add(*ts_4);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value(v: Ptr<pair<usize, Ptr<Symbol>>>) -> usize { Hasher::combine_ptr(v.first, v.second.p()) }

impl hash<pair<usize, Ptr<Symbol>>> {
    #[inline(always)]
    pub unsafe fn call_usize(self, v: Ptr<pair<usize, Ptr<Symbol>>>) -> usize { hash_value(v) }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_rule(vs: Ptr<Rule>, vs_2: Ptr<usize>, vs_3: Ptr<usize>, vs_4: Ptr<usize>) -> usize {
    Hasher::combine_usize_rule(vs, vs_2, vs_3, vs_4)
}

#[inline(always)]
pub unsafe fn hash_combine_usize(vs: usize, vs_2: Ptr<Ptr<Type>>) -> usize { Hasher::combine_ptr(vs, vs_2) }
