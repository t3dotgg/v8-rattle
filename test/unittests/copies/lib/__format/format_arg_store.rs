// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_arg_store.h

use crate::lib::__format::format_arg::__basic_format_arg_value_format_context;
use crate::lib::__format::format_arg_store::{
    __format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8,
    __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2, __format_arg_store_format_context_ed64,
    __packed_format_arg_store,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

pub unsafe fn __create_packed_storage_format_context_5c4f(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut basic_string_view<i8, char_traits_i8>,
    __args_4: *mut basic_string<i8>,
) {
    let mut shift: i32 = 0;
    let t_1 = __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2 {
        __args,
        __shift: &raw mut shift,
        __types,
        __values: &raw mut __values,
        _of: std::marker::PhantomData,
    };
    __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2::__format_call_const_691d9(&raw const t_1);
    __format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8::__format_call_const_c2739(
        &__format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8 {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
            _of: std::marker::PhantomData,
        },
    );
}

impl __format_arg_store_format_context_ed64 {
    #[inline]
    pub unsafe fn ctor_string_view_ref_string_ref(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
        __args_2: *mut basic_string<i8>,
    ) {
        (*this).__storage = __packed_format_arg_store::<2>::new();
        __create_packed_storage_format_context_5c4f(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
            __args_2,
        );
    }
}
