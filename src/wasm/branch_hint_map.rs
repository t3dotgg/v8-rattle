// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/branch-hint-map.h

use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::copies::lib::unordered_map::{op_eq___hash_map_const_iterator_1441_ref, unordered_map_u32_BranchHint};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchHintMap {
    pub map_: unordered_map_u32_BranchHint,
}

impl rt::Destroy for BranchHintMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchHintMap) { BranchHintMap::dtor(this) }
}

impl BranchHintMap {
    #[inline]
    pub unsafe fn new() -> Self { Self { map_: unordered_map_u32_BranchHint::new() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        unordered_map_u32_BranchHint::ctor(&raw mut (*this).map_, &raw mut (*p1).map_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_u32_BranchHint::dtor(&raw mut (*this).map_); }

    #[inline]
    pub unsafe fn insert(this: *mut Self, mut offset: u32, mut hint: BranchHint) {
        unordered_map_u32_BranchHint::emplace_u32_ref_BranchHint_ref(
            &raw mut (*this).map_,
            &raw mut offset,
            &raw mut hint,
        );
    }

    #[inline]
    pub unsafe fn GetHintFor(this: *const Self, offset: u32) -> BranchHint {
        let it = unordered_map_u32_BranchHint::find(&raw const (*this).map_, &raw const offset);
        if op_eq___hash_map_const_iterator_1441_ref(it, unordered_map_u32_BranchHint::end(&raw const (*this).map_)) {
            return branch_hint::kNone;
        }
        (*it.op_arrow()).second
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn NumHintsForTesting(this: *const Self) -> usize {
        unordered_map_u32_BranchHint::size(&raw const (*this).map_)
    }
}
