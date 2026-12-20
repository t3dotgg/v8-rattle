// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_string.h

use crate::lib::__format::buffer::__output_buffer_i8;
use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::parser_std_format_spec::{__fields_string, __parser_i8, __process_display_type_string};
use crate::lib::__format::parser_std_format_spec_data::{__alignment_, __code_point_i8, __parser_data_i8, __type_};
use crate::lib::__format::write_escaped::__write_string_i8_ec1e;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_string_i8 {
    pub __parser_: __parser_i8,
}

impl __formatter_string_i8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __parser_: __parser_i8::new___parser_data_i8({
                let mut v_1 = rt::room!(__parser_data_i8);
                v_1.bits_0 = 0;
                v_1.set___alignment_(__alignment_::__left);
                v_1.__type_ = __type_::__default;
                v_1.bits_2 = 0;
                v_1.bits_3 = 0;
                v_1.__width_ = 0;
                v_1.__precision_ = -1;
                v_1.__fill_ = __code_point_i8 { __data: [b' ' as i8, 0, 0, 0] };
                v_1
            }),
        }
    }

    #[inline]
    pub unsafe fn parse_format_parse_context(
        this: *mut Self,
        __ctx: *mut format_parse_context,
    ) -> __wrap_iter<*const i8> {
        let result = __parser_i8::__parse_format_parse_context(&raw mut (*this).__parser_, __ctx, __fields_string);
        __process_display_type_string((*this).__parser_.base.__type_);
        result
    }

    #[inline]
    pub unsafe fn format_format_context(
        self,
        __str: basic_string_view<i8, char_traits_i8>,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer_i8> {
        __write_string_i8_ec1e(
            __str,
            format_context::out(__ctx),
            self.__parser_.__get_parsed_std_specifications_format_context(__ctx),
        )
    }
}

/// Formatter const char*.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_const_i8_ptr {
    pub base: __formatter_string_i8,
}

impl formatter_const_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_string_i8::new() } }

    #[inline]
    pub unsafe fn format_format_context(
        self,
        __str: *const i8,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer_i8> {
        // Converting the input to a basic_string_view means the data is looped over twice;
        // - once to determine the length, and
        // - once to process the data.
        //
        // This sounds slower than writing the output directly. However internally
        // the output algorithms have optimizations for "bulk" operations, which
        // makes this faster than a single-pass character-by-character output.
        self.base.format_format_context(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__str), __ctx)
    }
}

/// Formatter std::string_view.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_string_view {
    pub base: __formatter_string_i8,
}

impl formatter_string_view {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_string_i8::new() } }

    #[inline]
    pub unsafe fn format_format_context(
        self,
        __str: basic_string_view<i8, char_traits_i8>,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer_i8> {
        // Drop _Traits to have one std::basic_string_view formatter.
        self.base
            .format_format_context(basic_string_view::<i8, char_traits_i8>::new_T(__str.data(), __str.size()), __ctx)
    }
}
