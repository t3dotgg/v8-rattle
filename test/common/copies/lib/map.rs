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

use crate::lib::map;
use crate::lib::map::{
    LazySynthThreeWayComparatorMapValueComparePair, LazySynthThreeWayComparatorMockObjectStatePtr, MapContextVector,
    MapDevToolsSession, MapIteratorContextVector, MapMockObjectState, MapValueCompareU16Void,
};
use crate::lib::memory::allocator;
use crate::lib::tree::{
    TreeContext, TreeDevToolsSession, TreeMockObjectState, TreeNodeDevToolsSession, __tree_const_iterator,
};
use crate::lib::utility::{LazySynthThreeWayComparatorU16, PairU16Const, __eager_compare_result};
use crate::lib::vector::vector;

impl
    LazySynthThreeWayComparatorMapValueComparePair<MapValueCompareU16Void, PairU16Const, LazySynthThreeWayComparatorU16>
{
    #[inline]
    pub unsafe fn call_u16(
        this: *const Self,
        __lhs: *const PairU16Const,
        __rhs: *const PairU16Const,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorU16::call_2(&raw const (*__lhs).first, &raw const (*__rhs).first)
    }
}

impl map::LazySynthThreeWayComparatorU16 {
    #[inline]
    pub unsafe fn call_u16(
        this: *const Self,
        __lhs: *const vector<u16, allocator<u16>>,
        __rhs: *const PairU16Const,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorU16::call_2(__lhs, &raw const (*__rhs).first)
    }
}

impl MapContextVector {
    #[inline]
    pub unsafe fn erase_tree_iterator_i32(this: *mut Self, __p: MapIteratorContextVector) -> MapIteratorContextVector {
        MapIteratorContextVector::from___value_type(TreeContext::erase_i32(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }
}

impl MapDevToolsSession {
    #[inline]
    pub unsafe fn clear_i32(this: *mut Self) {
        TreeDevToolsSession::clear_2::<TreeNodeDevToolsSession>(&raw mut (*this).__tree);
    }
}

impl MapMockObjectState {
    #[inline]
    pub unsafe fn count_void(this: *const Self, __k: *const *const rt::c_void) -> usize {
        TreeMockObjectState::__count_unique_ptr::<*const rt::c_void, LazySynthThreeWayComparatorMockObjectStatePtr>(
            &raw const (*this).__tree,
            __k,
        )
    }
}
