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

use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::unique_ptr::unique_ptr_fa8e;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_4a9c, __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078,
    __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_iterator_8f1b, __tree_node_base_void_ptr,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_pair_usize_usize_bool};
use crate::opaque::__value_type_pair_usize_usize_bool;
use crate::src::builtins::copies::lib::__utility::try_key_extraction::__try_key_extraction_pair_usize_usize_8d9b;

impl __tree_4a9c {
    #[inline]
    pub unsafe fn __emplace_unique_pair_pair_usize_usize_bool(
        this: *mut Self,
        __args: *mut pair_const_pair_usize_usize_bool,
    ) -> pair<__tree_iterator_8f1b, bool> {
        __try_key_extraction_pair_usize_usize_8d9b(
            __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078 {
    #[inline]
    pub unsafe fn call_pair_usize_usize_ref(
        this: *const Self,
        __key: *const pair<usize, usize>,
        __args2: *mut pair_const_pair_usize_usize_bool,
    ) -> pair<__tree_iterator_8f1b, bool> {
        let mut parts = __tree_4a9c::__find_equal_pair_usize_usize_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_4a9c::__Cr___construct_node_T_2042_5c5b1((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_4a9c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_fa8e::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_fa8e::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_8f1b, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_8f1b::new_T(r), inserted)
    }
}
