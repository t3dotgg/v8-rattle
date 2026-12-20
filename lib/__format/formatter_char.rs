// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_char.h

use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::formatter_integral::{__format_char_i8_i8_d8cc, __format_integer_u32_i8_format_context};
use crate::lib::__format::parser_std_format_spec::{__fields_integral, __parser_i8, __process_parsed_char_i8};
use crate::lib::__format::parser_std_format_spec_data::__type_;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::test_::shared::copies::lib::__iterator::back_insert_iterator::back_insert_iterator___output_buffer_i8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_char_i8 {
    pub __parser_: __parser_i8,
}

impl __formatter_char_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser_: __parser_i8::new() } }

    #[inline]
    pub unsafe fn parse_format_parse_context(
        this: *mut Self,
        __ctx: *mut format_parse_context,
    ) -> __wrap_iter_const_i8_ptr {
        let result = __parser_i8::__parse_format_parse_context(&raw mut (*this).__parser_, __ctx, __fields_integral);
        __process_parsed_char_i8(&raw mut (*this).__parser_, c"a character".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format_format_context(
        self,
        __value: i8,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        if self.__parser_.base.__type_ == __type_::__default || self.__parser_.base.__type_ == __type_::__char {
            return __format_char_i8_i8_d8cc(
                __value,
                format_context::out(__ctx),
                self.__parser_.__get_parsed_std_specifications_format_context(__ctx),
            );
        }
        __format_integer_u32_i8_format_context(
            __value as u8 as u32,
            __ctx,
            self.__parser_.__get_parsed_std_specifications_format_context(__ctx),
            false,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_i8 {
    pub base: __formatter_char_i8,
}

impl formatter_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_char_i8::new() } }
}
