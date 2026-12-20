// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/branch-hint-map.h

use crate::include::v8_maybe::{Destroy, New};
use crate::lib::unordered_map::{UnorderedMapBranchHint, eq_hash_const_iterator};
use crate::src::common::globals::BranchHint;
use crate::src::heap::memory_pool::ConstructMove;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchHintMap {
    pub map: UnorderedMapBranchHint,
}

impl BranchHintMap {
    #[inline]
    pub unsafe fn new() -> Self { Self { map: UnorderedMapBranchHint::new() } }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        UnorderedMapBranchHint::construct_move(&raw mut (*this).map, &raw mut (*other).map);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapBranchHint::destroy(&raw mut (*this).map); }
}

rt::forward!(BranchHintMap as New: new() -> Self = Self::new);
rt::forward!(BranchHintMap as ConstructMove<*mut BranchHintMap, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(BranchHintMap as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl BranchHintMap {
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut offset: u32, mut hint: BranchHint) {
        UnorderedMapBranchHint::emplace::<*mut u32, *mut BranchHint, *mut u32, *mut BranchHint, u32, BranchHint>(
            &raw mut (*this).map,
            &raw mut offset,
            &raw mut hint,
        );
    }

    #[inline]
    pub unsafe fn get_hint_for(this: *const Self, offset: u32) -> BranchHint {
        let it = UnorderedMapBranchHint::find(&raw const (*this).map, &raw const offset);
        if eq_hash_const_iterator::<u32, BranchHint>(it, UnorderedMapBranchHint::end(&raw const (*this).map)) {
            return BranchHint::None;
        }
        (*it.arrow()).second
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn num_hints_for_testing(this: *const Self) -> usize {
        UnorderedMapBranchHint::size(&raw const (*this).map)
    }
}

impl rt::Destroy for BranchHintMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchHintMap) { BranchHintMap::destroy(this) }
}
