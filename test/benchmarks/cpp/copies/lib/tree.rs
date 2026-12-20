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

use crate::lib::map::MapValueCompareI8CharTraitsCounterString;
use crate::lib::memory::{
    UniquePtrStringValueTypeTreeNodeCounter, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2,
};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeCopyAssignTreeClosureCounter, TreeCopyAssignTreeClosureCounter_2, TreeCounter, __tree_end_node, __tree_node,
    __tree_node_base,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::PairStringBasicStringConstCounter;
use crate::opaque::ValueTypeCounter;

impl TreeCounter {
    #[inline]
    pub unsafe fn __assign_value_counter(
        __lhs: *mut PairStringBasicStringConstCounter,
        __rhs: *const PairStringBasicStringConstCounter,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        <basic_string<i8>>::assign_str_str_2(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }

    #[inline]
    pub unsafe fn __assign_from_tree_counter(
        this: *mut Self,
        __dest: *mut __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        __src: *mut __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        __assign: TreeCopyAssignTreeClosureCounter,
        __construct_subtree: TreeCopyAssignTreeClosureCounter_2,
    ) -> *mut __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter> {
        if __src.is_null() {
            Self::destroy_with_nd_value_type___tree_node_ptr_5(this, __dest);
            return std::ptr::null_mut::<__tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>>();
        }
        TreeCopyAssignTreeClosureCounter::call::<Self>(
            &raw const __assign,
            __tree_node::<ValueTypeCounter, PairStringBasicStringConstCounter>::__get_value(__dest),
            __tree_node::<ValueTypeCounter, PairStringBasicStringConstCounter>::__get_value(__src),
        );
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                __tree_node_base,
            >(Self::__assign_from_tree_counter(
                this,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >((*(__dest as *mut __tree_end_node)).__left),
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >((*(__src as *mut __tree_end_node)).__left),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left = TreeCopyAssignTreeClosureCounter_2::call::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                UniquePtrStringValueTypeTreeNodeCounter,
            >(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >((*(__src as *mut __tree_end_node)).__left),
            );
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                __tree_node_base,
            >(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                __tree_end_node,
            >(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                __tree_node_base,
            >(Self::__assign_from_tree_counter(
                this,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >((*(__dest as *mut __tree_node_base)).__right),
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >((*(__src as *mut __tree_node_base)).__right),
                __assign,
                __construct_subtree,
            ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right = TreeCopyAssignTreeClosureCounter_2::call::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                UniquePtrStringValueTypeTreeNodeCounter,
            >(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >((*(__src as *mut __tree_node_base)).__right),
            );
            (*(__dest as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                __tree_node_base,
            >(new_right);
            (*(new_right as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                __tree_end_node,
            >(__dest);
        }
        __dest
    }

    pub unsafe fn __move_assign_string___value_type(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::destroy_with_nd_value_type___tree_node_ptr_5(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
            >((*Self::__end_node(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        MapValueCompareI8CharTraitsCounterString::assign_move(
            &raw mut (*this).__begin_node as *mut MapValueCompareI8CharTraitsCounterString,
            &raw mut (*__t).__begin_node as *mut MapValueCompareI8CharTraitsCounterString,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node(this));
            (*__t).__begin_node = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }
}
