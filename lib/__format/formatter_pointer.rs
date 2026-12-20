// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_pointer.h

use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::formatter_integral::__format_integer_usize_i8_format_context;
use crate::lib::__format::parser_std_format_spec::{
    __fields_pointer, __parsed_specifications_i8, __parser_i8, __process_display_type_pointer,
};
use crate::lib::__format::parser_std_format_spec_data::__type_;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::test_::shared::copies::lib::__iterator::back_insert_iterator::back_insert_iterator___output_buffer_i8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_pointer_i8 {
    pub __parser_: __parser_i8,
}

impl __formatter_pointer_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser_: __parser_i8::new() } }

    #[inline]
    pub unsafe fn parse_format_parse_context(
        this: *mut Self,
        __ctx: *mut format_parse_context,
    ) -> __wrap_iter_const_i8_ptr {
        let result = __parser_i8::__parse_format_parse_context(&raw mut (*this).__parser_, __ctx, __fields_pointer);
        __process_display_type_pointer((*this).__parser_.base.__type_, c"a pointer".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format_format_context(
        self,
        __ptr: *const rt::c_void,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        let mut specs: __parsed_specifications_i8 =
            self.__parser_.__get_parsed_std_specifications_format_context(__ctx);
        specs.__std_.set___alternate_form_(true);
        specs.__std_.__type_ = if specs.__std_.__type_ == __type_::__pointer_upper_case {
            __type_::__hexadecimal_upper_case
        } else {
            __type_::__hexadecimal_lower_case
        };
        __format_integer_usize_i8_format_context(__ptr as usize, __ctx, specs, false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_const_void_ptr {
    pub base: __formatter_pointer_i8,
}

impl formatter_const_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_pointer_i8::new() } }
}
