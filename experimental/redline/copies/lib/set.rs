// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __tree_const_iterator_string_3d7e, __tree_string_less_allocator_string, __tree_u32_less_u32_allocator_u32,
};
use crate::lib::__utility::pair::pair;
use crate::lib::set::{set_string_less, set_u32};
use crate::lib::string_view::basic_string_view;

impl set_string_less {
    // modifiers:

    #[inline]
    pub unsafe fn emplace_string_view_ref(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> pair<__tree_const_iterator_string_3d7e, bool> {
        pair::<__tree_const_iterator_string_3d7e, bool>::__Cr_new_T_185_989d9(
            __tree_string_less_allocator_string::__emplace_unique_string_view_ref(&raw mut (*this).__tree_, __args),
        )
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn insert___wrap_iter_u32_ptr(
        this: *mut Self,
        __first: __wrap_iter<*mut u32>,
        __last: __wrap_iter<*mut u32>,
    ) {
        __tree_u32_less_u32_allocator_u32::__insert_range_unique_bb9b(&raw mut (*this).__tree_, __first, __last);
    }
}
