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
    MapHit, MapI32StringView, MapStringBasicStringConst, MapStringMapUsize, MapUsizeVector,
    MapValueCompareI8CharTraitsStringBasicStringConst, __map_const_iterator,
};
use crate::lib::memory::{AllocatorStringViewValueTypeTreeNode, UniquePtrStringValueTypeTreeNodeStringBasicString};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorStringValueTypeStringBasicStringConst, TreeHit, TreeIteratorStringBasicStringConst,
    TreeNodeUsizeVector, TreeStringBasicStringConst, TreeStringMapUsize, __tree_node,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, tuple_5};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairStringBasicStringConstStringBasicStringConst, piecewise_construct_t,
};
use crate::opaque::ValueTypeStringBasicStringConst;

impl MapValueCompareI8CharTraitsStringBasicStringConst {
    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, p1: *mut Self) -> *mut Self { this }
}

impl MapStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { TreeStringMapUsize::destroy_string(&raw mut (*this).__tree); }
}

impl MapHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) { TreeHit::destroy_hit(&raw mut (*this).__tree); }
}

impl MapStringBasicStringConst {
    #[inline]
    pub unsafe fn begin_const_string(
        this: *const Self,
    ) -> __map_const_iterator<TreeConstIteratorStringValueTypeStringBasicStringConst> {
        __map_const_iterator::<TreeConstIteratorStringValueTypeStringBasicStringConst>::from___value_type(
            TreeStringBasicStringConst::begin_const::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(&raw const (*this).__tree),
        )
    }

    pub unsafe fn index_move_string(this: *mut Self, __k: *mut basic_string<i8>) -> *mut basic_string<i8> {
        &raw mut (*TreeIteratorStringBasicStringConst::arrow(
            &TreeStringBasicStringConst::__emplace_unique_piecewise_construct_t_tuple_3::<
                *const piecewise_construct_t,
                *mut basic_string<i8>,
                *mut tuple_5,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                tuple_5,
                UniquePtrStringValueTypeTreeNodeStringBasicString,
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

impl rt::Destroy for MapHit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapHit) { MapHit::destroy_hit(this) }
}

impl rt::Destroy for MapI32StringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32StringView) {
        MapI32StringView::destroy_4::<AllocatorStringViewValueTypeTreeNode>(this)
    }
}

impl rt::Destroy for MapUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeVector) { MapUsizeVector::destroy::<TreeNodeUsizeVector, ()>(this) }
}
