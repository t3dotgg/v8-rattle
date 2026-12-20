// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use std::ptr;
use crate::lib::memory::{__static_fancy_pointer_cast, allocator, allocator_traits, unique_ptr_2};
use crate::lib::tree::{
    TreeContext, TreeDeleterU32U32Pair, TreeNodeContext, TreeNodeDevToolsSession, TreeNodeU32U32, TreeU32U32Pair,
    __tree_const_iterator, __tree_end_node, __tree_iterator, __tree_node, __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{PairU16Const, pair, piecewise_construct_t};
use crate::lib::vector::{VectorContextGlobal, vector};
use crate::opaque::{ValueTypeModuleU16, __value_type};

impl TreeNodeDevToolsSession {
    #[inline]
    pub unsafe fn construct_i32_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut i32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_i32_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node<ValueTypeModuleU16, PairU16Const> {
    #[inline]
    pub unsafe fn construct_u16(
        this: *mut Self,
        __na: allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const vector<u16, allocator<u16>>>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>>::construct_u16(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeU32U32Pair {
    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_u32(
        this: *mut Self,
        __src: *mut TreeNodeU32U32,
        __construct: impl Fn(
            pair<u32, u32>,
        ) -> unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>
        + Copy,
    ) -> *mut TreeNodeU32U32 {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>, new_node = __construct(*TreeNodeU32U32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>, left = <unique_ptr_2<TreeNodeU32U32, TreeDeleterU32U32Pair>>::with_ptr_move(Self::__construct_from_tree_u32(this, __static_fancy_pointer_cast::<_, TreeNodeU32U32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterU32U32Pair::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeU32U32>)));
        let right = Self::__construct_from_tree_u32(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeU32U32>((*__src).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeContext {
    pub unsafe fn erase_i32(
        this: *mut Self,
        __p: __tree_const_iterator<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>,
    ) -> __tree_iterator<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext> {
        let np = __tree_const_iterator::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na = Self::__node_alloc_mut::<allocator<TreeNodeContext>>(this);
        allocator_traits::destroy_pair_4(
            *na,
            __tree_const_iterator::deref::<pair<i32, VectorContextGlobal>>(&raw const __p)
                as *mut pair<i32, VectorContextGlobal>,
        );
        allocator_traits::deallocate(na, np, 1);
        r
    }
}
