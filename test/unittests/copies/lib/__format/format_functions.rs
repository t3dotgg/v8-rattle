// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_functions.h

use crate::lib::__format::format_arg_store::__format_arg_store_format_context_ed64;
use crate::lib::__format::format_args::basic_format_args_format_context;
use crate::lib::__format::format_functions::{basic_format_string_i8_string_view_ref_string, vformat_void};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;

pub unsafe fn make_format_args_format_context_0e73(
    __args: *mut basic_string_view<i8, char_traits_i8>,
    __args_2: *mut string,
) -> __format_arg_store_format_context_ed64 {
    rt::local!(v_1, __format_arg_store_format_context_ed64);
    __format_arg_store_format_context_ed64::ctor_string_view_ref_string_ref(v_1, __args, __args_2);
    *v_1
}

#[inline(always)]
pub unsafe fn format_string_view_ref_string(
    ret: *mut string,
    __fmt: basic_format_string_i8_string_view_ref_string,
    __args: *mut basic_string_view<i8, char_traits_i8>,
    __args_3: *mut string,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new::<basic_string_view<i8, char_traits_i8>, string>(
            &make_format_args_format_context_0e73(__args, __args_3),
        ),
    );
}
