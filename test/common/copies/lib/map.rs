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
    LazySynthThreeWayComparatorMockObjectStateVoidPtrLess, LazySynthThreeWayComparatorU16, MapContextGlobalVector,
    MapDevToolsSession, MapMockObjectState, __map_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::tree::{
    TreeConstIteratorI32ValueTypeContext, TreeContextGlobalVector, TreeDevToolsSession,
    TreeIteratorContextGlobalVector, TreeMockObjectState, __tree_node,
};
use crate::lib::utility::{
    LazySynthThreeWayComparatorU16Vector, PairI32ConstDevToolsSession, PairU16VectorConst, __eager_compare_result,
};
use crate::lib::vector::VectorU16Allocator;
use crate::opaque::ValueTypeDevToolsSession;

impl LazySynthThreeWayComparatorU16 {
    #[inline]
    pub unsafe fn call_u16(
        this: *const Self,
        __lhs: *const VectorU16Allocator,
        __rhs: *const PairU16VectorConst,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorU16Vector::call_3::<*const VectorU16Allocator, u16, allocator<u16>>(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl MapContextGlobalVector {
    #[inline]
    pub unsafe fn erase_tree_iterator_i32(
        this: *mut Self,
        __p: __map_iterator<TreeIteratorContextGlobalVector>,
    ) -> __map_iterator<TreeIteratorContextGlobalVector> {
        __map_iterator::<TreeIteratorContextGlobalVector>::from___value_type(TreeContextGlobalVector::erase_i32(
            &raw mut (*this).__tree,
            TreeConstIteratorI32ValueTypeContext::from___tree_iterator(__p.__i),
        ))
    }
}

impl MapDevToolsSession {
    #[inline]
    pub unsafe fn clear_i32(this: *mut Self) {
        TreeDevToolsSession::clear_2::<__tree_node<ValueTypeDevToolsSession, PairI32ConstDevToolsSession>>(
            &raw mut (*this).__tree,
        );
    }
}

impl MapMockObjectState {
    #[inline]
    pub unsafe fn count_mock_object_state(this: *const Self, __k: *const *const rt::c_void) -> usize {
        TreeMockObjectState::__count_unique_ptr::<
            *const rt::c_void,
            LazySynthThreeWayComparatorMockObjectStateVoidPtrLess,
        >(&raw const (*this).__tree, __k)
    }
}
