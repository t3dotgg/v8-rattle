// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::map::{
    MapConstIteratorStringConst, MapHit, MapI32StringView, MapStringConst, MapStringMapUsize, MapUsizeVector,
    MapValueCompareI8CharTraitsStringConst,
};
use crate::lib::memory::allocator;
use crate::lib::tree::{
    TreeHit, TreeNodeI32StringView, TreeNodeStringConst, TreeStringConst, TreeStringMapUsize, __tree_node,
};
use crate::lib::utility::PairUsizeConstUsize;
use crate::opaque::ValueTypeUsize;

impl MapValueCompareI8CharTraitsStringConst {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { this }
}

impl MapStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { TreeStringMapUsize::destroy_string(&raw mut (*this).__tree); }
}

impl MapHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) { TreeHit::destroy_hit(&raw mut (*this).__tree); }
}

impl MapStringConst {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> MapConstIteratorStringConst {
        MapConstIteratorStringConst::from___value_type(TreeStringConst::begin::<TreeNodeStringConst>(
            &raw const (*this).__tree,
        ))
    }
}

impl rt::Destroy for MapHit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapHit) { MapHit::destroy_hit(this) }
}

impl rt::Destroy for MapI32StringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32StringView) {
        MapI32StringView::destroy_2::<allocator<TreeNodeI32StringView>>(this)
    }
}

impl rt::Destroy for MapUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeVector) {
        MapUsizeVector::destroy::<__tree_node<ValueTypeUsize, PairUsizeConstUsize>, ()>(this)
    }
}
