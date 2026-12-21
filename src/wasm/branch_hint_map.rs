// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/branch-hint-map.h

use crate::include::v8_maybe::New;
use crate::lib::unordered_map::{UnorderedMapBranchHint, eq_hash_const_iterator};
use crate::src::common::globals::BranchHint;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchHintMap {
    pub map: UnorderedMapBranchHint,
}

impl BranchHintMap {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.map.construct_move(other.map.p()); }

    #[inline]
    pub unsafe fn new() -> Self { Self { map: UnorderedMapBranchHint::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy_2(); }
}

rt::forward!(BranchHintMap as New: new() -> Self = Self::new);

impl BranchHintMap {
    #[inline]
    pub unsafe fn insert(&self, mut offset: u32, mut hint: BranchHint) {
        self.map.emplace::<Ptr<u32>, Ptr<BranchHint>, BranchHint>(offset.p(), hint.p());
    }

    #[inline]
    pub unsafe fn get_hint_for(&self, offset: u32) -> BranchHint {
        let it = self.map.find(offset.p());
        if eq_hash_const_iterator(it, self.map.end()) {
            return BranchHint::None;
        }
        it.second
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn num_hints_for_testing(&self) -> usize { self.map.size() }
}

impl rt::Destroy for BranchHintMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchHintMap) { BranchHintMap::destroy(&*this) }
}
