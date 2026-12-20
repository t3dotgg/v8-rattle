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
use crate::lib::map::MapValueCompareI8CharTraitsCounterString;
use crate::lib::memory::{__static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCounter, TreeDeleterCounter, TreeNodeCounter, __tree_end_node, __tree_node_base, __tree_node_destructor,
};
use crate::lib::type_traits::false_type;
use crate::lib::utility::pair;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;

impl TreeCounter {
    #[inline]
    pub unsafe fn __assign_value(__lhs: *mut pair<string, Counter>, __rhs: *const pair<string, Counter>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        string::assign_str_str_2(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_string_map_value_compare(
        this: *mut Self,
        __src: *mut TreeNodeCounter,
        __construct: impl Fn(
            *const pair<string, Counter>,
        ) -> unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>
        + Copy,
    ) -> *mut TreeNodeCounter {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, new_node = __construct(TreeNodeCounter::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>, left = <unique_ptr_2<TreeNodeCounter, TreeDeleterCounter>>::with_ptr_move(Self::__construct_from_tree_string_map_value_compare(this, __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterCounter::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeCounter>)));
        let right = Self::__construct_from_tree_string_map_value_compare(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeCounter,
        __src: *mut TreeNodeCounter,
        __assign: impl Fn(*mut pair<string, Counter>, *const pair<string, Counter>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeCounter) -> *mut TreeNodeCounter + Copy,
    ) -> *mut TreeNodeCounter {
        if __src.is_null() {
            Self::destroy_with_nd_value_type_2(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeCounter::__get_value(__dest), TreeNodeCounter::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__dest as *mut __tree_end_node)).__left),
                    __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__src as *mut __tree_end_node)).__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeCounter = __construct_subtree(
                __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__src as *mut __tree_end_node)).__left),
            );
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__dest as *mut __tree_node_base)).__right),
                    __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__src as *mut __tree_node_base)).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeCounter = __construct_subtree(
                __static_fancy_pointer_cast::<_, TreeNodeCounter>((*(__src as *mut __tree_node_base)).__right),
            );
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }

    pub unsafe fn __move_assign_string_value_type(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_value_type_2(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeCounter>((*Self::__end_node_mut(this)).__left),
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
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = ptr::null_mut();
            (*__t).__size = 0;
        }
    }
}
