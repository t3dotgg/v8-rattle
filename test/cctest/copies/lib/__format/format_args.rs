// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_args.h

use crate::lib::__format::format_arg::__basic_format_arg_value_format_context;
use crate::lib::__format::format_args::basic_format_args_format_context;
use crate::test_::cctest::copies::lib::__format::format_arg_store::{
    __format_arg_store_format_context_de11, __format_arg_store_format_context_f656,
    __format_arg_store_format_context_string_string,
};

impl basic_format_args_format_context {
    #[inline]
    pub unsafe fn new_const_i8_ptr_const_i8_ptr(__store: *const __format_arg_store_format_context_f656) -> Self {
        let mut this =
            Self { __size_: 2, __values_: std::ptr::null::<__basic_format_arg_value_format_context>(), __types_: 0 };
        this.__values_ = &raw const (*__store).__storage.__values_ as *const __basic_format_arg_value_format_context;
        this.__types_ = (*__store).__storage.__types_;
        this
    }

    #[inline]
    pub unsafe fn new_string_string(__store: *const __format_arg_store_format_context_string_string) -> Self {
        let mut this =
            Self { __size_: 2, __values_: std::ptr::null::<__basic_format_arg_value_format_context>(), __types_: 0 };
        this.__values_ = &raw const (*__store).__storage.__values_ as *const __basic_format_arg_value_format_context;
        this.__types_ = (*__store).__storage.__types_;
        this
    }

    #[inline]
    pub unsafe fn new_string_view_string_view(__store: *const __format_arg_store_format_context_de11) -> Self {
        let mut this =
            Self { __size_: 2, __values_: std::ptr::null::<__basic_format_arg_value_format_context>(), __types_: 0 };
        this.__values_ = &raw const (*__store).__storage.__values_ as *const __basic_format_arg_value_format_context;
        this.__types_ = (*__store).__storage.__types_;
        this
    }
}
