// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::experimental::redline::copies::lib::string_view::__string_view_hash_i8;
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::__functional::operations::equal_to_string_view;
use crate::lib::__hash_table::{
    __hash_iterator_a5f8, __hash_table_458e, __hash_table_4fd5, __hash_table_6d31, __hash_table_87be,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair_3a57, pair_const_string_view_BindingInfo};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::lib::unordered_map::{
    __hash_map_iterator, __unordered_map_equal_string_view_6a73, __unordered_map_hasher_string_view_de01,
    unordered_map_string_Action, unordered_map_string_view_BindingInfo, unordered_map_u32_i32, unordered_map_u32_u32,
};

impl __unordered_map_hasher_string_view_de01 {
    #[inline]
    pub unsafe fn call_string_view_ref(self, __x: basic_string_view<i8, char_traits_i8>) -> usize {
        __string_view_hash_i8 { _empty: 0 }.call(__x)
    }
}

impl __unordered_map_equal_string_view_6a73 {
    #[inline]
    pub unsafe fn call_pair_const_string_view_BindingInfo_ref(
        self,
        __x: *const pair_const_string_view_BindingInfo,
        __y: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        equal_to_string_view { _empty: 0, _of: std::marker::PhantomData }.call_string_view_ref((*__x).first, __y)
    }
}

impl rt::Destroy for unordered_map_string_Action {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_Action) { unordered_map_string_Action::__Cr_dtor_eeed9(this) }
}

impl unordered_map_string_Action {
    #[inline]
    pub unsafe fn __Cr_dtor_eeed9(this: *mut Self) { __hash_table_458e::__Cr_dtor_1a31c(&raw mut (*this).__table_); }

    pub unsafe fn __Cr_op_index_string_ref_37014(this: *mut Self, __k: *const basic_string<i8>) -> *mut Action {
        &raw mut (*__hash_table_458e::__emplace_unique_58a3(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_view_BindingInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_08618(this: *mut Self) { __hash_table_87be::__Cr_dtor_427a8(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn try_emplace_BindingInfo(
        this: *mut Self,
        __k: *mut basic_string_view<i8, char_traits_i8>,
        __args: *mut BindingInfo,
    ) -> pair_3a57 {
        pair_3a57::__Cr_new_T_185_9f4a5(__hash_table_87be::__emplace_unique_4ef4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string_view<i8, char_traits_i8>>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut BindingInfo>(__args),
        ))
    }

    #[inline]
    pub unsafe fn find_string_view_ref(
        this: *mut Self,
        __k: *const basic_string_view<i8, char_traits_i8>,
    ) -> __hash_map_iterator<__hash_iterator_a5f8> {
        __hash_map_iterator::<__hash_iterator_a5f8>::new_T(__hash_table_87be::find_string_view(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_u32_i32 {
    pub unsafe fn __Cr_op_index_u32_ref_02796(this: *mut Self, __k: *const u32) -> *mut i32 {
        &raw mut (*__hash_table_4fd5::__emplace_unique_689c(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_u32_u32 {
    pub unsafe fn __Cr_op_index_u32_ref_8b1e1(this: *mut Self, __k: *const u32) -> *mut u32 {
        &raw mut (*__hash_table_6d31::__emplace_unique_b220(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
