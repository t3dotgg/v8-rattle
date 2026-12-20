// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_bool_impl.h

use crate::lib::__format::buffer::__output_buffer_i8;
use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::formatter_integral::{__format_bool_i8_format_context, __format_integer_u32_i8_format_context};
use crate::lib::__format::parser_std_format_spec::{__fields_integral, __parser_i8, __process_parsed_bool_i8};
use crate::lib::__format::parser_std_format_spec_data::{__parser_data_i8, __type_};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__utility::unreachable::__libcpp_unreachable;

// These functions are separated from formatter<bool> to avoid pulling in a bunch of code from <format> that we aren't
// required to provide in other headers where we need formatter<bool> itself to be complete.

#[inline]
pub unsafe fn __formatter_bool_parse_i8_format_parse_context(
    __parser_data: *mut __parser_data_i8,
    __ctx: *mut format_parse_context,
) -> __wrap_iter<*const i8> {
    let mut parser = __parser_i8::new___parser_data_i8(*__parser_data);
    let result = __parser_i8::__parse_format_parse_context(&raw mut parser, __ctx, __fields_integral);
    __process_parsed_bool_i8(&raw mut parser, c"a bool".as_ptr());
    *__parser_data = parser.base;
    result
}

pub unsafe fn __formatter_bool_format_i8_format_context(
    __value: bool,
    __parser_data: __parser_data_i8,
    __ctx: *mut format_context,
) -> back_insert_iterator<__output_buffer_i8> {
    let parser = __parser_i8::new___parser_data_i8(__parser_data);
    match parser.base.__type_ {
        __type_::__default | __type_::__string => __format_bool_i8_format_context(
            __value,
            __ctx,
            parser.__get_parsed_std_specifications_format_context(__ctx),
        ),
        __type_::__binary_lower_case
        | __type_::__binary_upper_case
        | __type_::__octal
        | __type_::__decimal
        | __type_::__hexadecimal_lower_case
        | __type_::__hexadecimal_upper_case => {
            // Promotes bool to an integral type. This reduces the number of
            // instantiations of __format_integer reducing code size.
            __format_integer_u32_i8_format_context(
                __value as u32,
                __ctx,
                parser.__get_parsed_std_specifications_format_context(__ctx),
                false,
            )
        }
        _ => __libcpp_unreachable(),
    }
}
