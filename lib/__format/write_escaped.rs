// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/write_escaped.h

use crate::lib::__format::buffer::__output_buffer_i8;
use crate::lib::__format::formatter_output::{__truncate_i8, __write_cec5, __write_string_no_precision_i8_0db9};
use crate::lib::__format::parser_std_format_spec::__parsed_specifications_i8;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

/// Writes a string using format's width estimation algorithm.
///
/// \note When \c _LIBCPP_HAS_UNICODE is false the function assumes the input is ASCII.
pub unsafe fn __write_string_i8_ec1e(
    mut __str: basic_string_view<i8, char_traits_i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    if !__specs.__has_precision() {
        return __write_string_no_precision_i8_0db9(__str, __out_it, __specs);
    }
    let size = __truncate_i8(&raw mut __str, __specs.__precision_);
    __write_cec5(__str.begin(), __str.end(), __out_it, __specs, size as isize)
}
