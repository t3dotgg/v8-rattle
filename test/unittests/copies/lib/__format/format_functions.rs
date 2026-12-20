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

use crate::lib::__format::format_args::basic_format_args_format_context;
use crate::lib::__format::format_functions::vformat_void;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::lib::__format::format_arg_store::__format_arg_store_format_context_ed64;

pub unsafe fn make_format_args_format_context_0e73(
    __args: *mut string_view,
    __args_2: *mut string,
) -> __format_arg_store_format_context_ed64 {
    let mut v_1 = rt::room!(__format_arg_store_format_context_ed64);
    __format_arg_store_format_context_ed64::ctor(&raw mut v_1, __args, __args_2);
    v_1
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string_i8_string_view_ref_string {
    pub __str_: string_view,
}

impl basic_format_string_i8_string_view_ref_string {
    #[inline]
    pub unsafe fn get(self) -> string_view { self.__str_ }
}

#[inline(always)]
pub unsafe fn format_string_view_ref_string(
    ret: *mut string,
    __fmt: basic_format_string_i8_string_view_ref_string,
    __args: *mut string_view,
    __args_3: *mut string,
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new_string_view_string(&make_format_args_format_context_0e73(
            __args, __args_3,
        )),
    );
}
