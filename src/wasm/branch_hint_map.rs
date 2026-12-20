// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/branch-hint-map.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::lib::unordered_map::{UnorderedMapBranchHint, eq_hash_const_iterator};
use crate::src::common::globals::BranchHint;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchHintMap {
    pub map: UnorderedMapBranchHint,
}

impl BranchHintMap {
    #[inline]
    pub unsafe fn new() -> Self { Self { map: UnorderedMapBranchHint::new() } }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        UnorderedMapBranchHint::construct_move(&raw mut (*this).map, &raw mut (*p1).map);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapBranchHint::destroy(&raw mut (*this).map); }
}

impl New for BranchHintMap {
    #[inline(always)]
    unsafe fn new() -> Self { BranchHintMap::new() }
}

impl ConstructCopy<*mut BranchHintMap, 0, (), (), (), (), (), (), (), (), (), (), 0> for BranchHintMap {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { BranchHintMap::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BranchHintMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BranchHintMap::destroy(this) }
}

impl BranchHintMap {
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut offset: u32, mut hint: BranchHint) {
        UnorderedMapBranchHint::emplace::<*mut u32, *mut BranchHint, *mut u32, *mut BranchHint>(
            &raw mut (*this).map,
            &raw mut offset,
            &raw mut hint,
        );
    }

    #[inline]
    pub unsafe fn get_hint_for(this: *const Self, offset: u32) -> BranchHint {
        let it = UnorderedMapBranchHint::find_const(&raw const (*this).map, &raw const offset);
        if eq_hash_const_iterator::<u32, BranchHint>(it, UnorderedMapBranchHint::end_const(&raw const (*this).map)) {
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
