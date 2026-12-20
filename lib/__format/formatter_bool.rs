// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_bool.h

use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::formatter_bool_impl::{
    __formatter_bool_format_i8_format_context, __formatter_bool_parse_i8_format_parse_context,
};
use crate::lib::__format::parser_std_format_spec_data::__parser_data_i8;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::test_::shared::copies::lib::__iterator::back_insert_iterator::back_insert_iterator___output_buffer_i8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_bool {
    pub __parser_: __parser_data_i8,
}

impl formatter_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser_: __parser_data_i8::new() } }

    #[inline]
    pub unsafe fn parse_format_parse_context(
        this: *mut Self,
        __ctx: *mut format_parse_context,
    ) -> __wrap_iter_const_i8_ptr {
        __formatter_bool_parse_i8_format_parse_context(&raw mut (*this).__parser_, __ctx)
    }

    #[inline]
    pub unsafe fn format_format_context(
        self,
        __value: bool,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        __formatter_bool_format_i8_format_context(__value, self.__parser_, __ctx)
    }
}
