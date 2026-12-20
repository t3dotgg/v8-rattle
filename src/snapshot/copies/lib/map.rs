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

use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_5083, __tree_dd3b, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_iterator_d758, __tree_node_base_void_ptr,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_df36d, pair, pair_a98b, pair_const_string_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::list::list_RootIndex;
use crate::lib::map::{map_string_i32, map_u32_list_RootIndex};
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, forward_as_tuple};
use crate::opaque::__value_type_string_i32;

impl map_u32_list_RootIndex {
    #[inline]
    pub unsafe fn __Cr_dtor_74958(this: *mut Self) { __tree_5083::__Cr_dtor_79027(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_u32_ref_b831b(this: *mut Self, __k: *const u32) -> *mut list_RootIndex {
        &raw mut (*__tree_iterator_d758::__Cr_op_arrow_const_e5f95(
            &__tree_5083::__emplace_unique_dc20(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_i32 {
    #[inline]
    pub unsafe fn at_i8_ptr_ref_0(this: *mut Self, __arg: *mut *const i8) -> *mut i32 {
        let mut parts = __tree_dd3b::__find_equal_i8_ptr_ref(&raw mut (*this).__tree_, __arg);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::__get_value(
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
            >(*child),
        ))
        .second
    }

    #[inline]
    pub unsafe fn emplace_i8_ptr_ref_i32(this: *mut Self, __args: *mut *const i8, __args_2: *mut i32) -> pair_a98b {
        pair_a98b::__Cr_new_T_185_7f1c3(__tree_dd3b::__emplace_unique_i8_ptr_ref_i32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_const_i8_ptr_i32_0(this: *mut Self, __p: *mut pair<*const i8, i32>) -> pair_a98b {
        pair_a98b::__Cr_new_T_185_7f1c3(__tree_dd3b::__emplace_unique_pair_const_i8_ptr_i32(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}
