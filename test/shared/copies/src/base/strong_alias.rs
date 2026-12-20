// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2024 the V8 project authors. All rights reserved.
//
// From src/base/strong-alias.h

use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::opaque::GCEpochTag;
use crate::src::base::strong_alias::StrongAlias;

/// Comparison operators that default to the behavior of `UnderlyingType`.
/// Note that if you wish to compare `StrongAlias<UnderlyingType>`, e.g.,
/// by using `operator<` in a `std::set`, then `UnderlyingType` must
/// implement `operator<=>`. If you cannot modify `UnderlyingType` (e.g.,
/// because it is from an external library), then a work-around is to create a
/// thin wrapper `W` around it, define `operator<=>` for the wrapper and create
/// a `StrongAlias<W>`.
#[inline]
pub unsafe fn cmp(lhs: StrongAlias<GCEpochTag, u32>, rhs: StrongAlias<GCEpochTag, u32>) -> strong_ordering {
    let cmp: strong_ordering = if lhs.value < rhs.value {
        strong_ordering::LESS
    } else if lhs.value > rhs.value {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    };
    if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
        return cmp;
    }
    strong_ordering::EQUAL
}
