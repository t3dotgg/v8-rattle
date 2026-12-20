// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_integer.h

use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::formatter_integral::{
    __format_char_i8_i128_dbb0, __format_char_i8_i32_8d47, __format_char_i8_i64_0e89, __format_char_i8_u128_7b56,
    __format_char_i8_u32_3e71, __format_char_i8_u64_17dd, __format_integer_i128_i8_format_context,
    __format_integer_i32_i8_format_context, __format_integer_isize_i8_format_context,
    __format_integer_u128_i8_format_context, __format_integer_u32_i8_format_context,
    __format_integer_usize_i8_format_context,
};
use crate::lib::__format::parser_std_format_spec::{
    __fields_integral, __parsed_specifications_i8, __parser_i8, __process_parsed_integer_i8,
};
use crate::lib::__format::parser_std_format_spec_data::__type_;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::test_::shared::copies::lib::__iterator::back_insert_iterator::back_insert_iterator___output_buffer_i8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_integer_i8 {
    pub __parser_: __parser_i8,
}

impl __formatter_integer_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser_: __parser_i8::new() } }

    #[inline]
    pub unsafe fn parse_format_parse_context(
        this: *mut Self,
        __ctx: *mut format_parse_context,
    ) -> __wrap_iter_const_i8_ptr {
        let result = __parser_i8::__parse_format_parse_context(&raw mut (*this).__parser_, __ctx, __fields_integral);
        __process_parsed_integer_i8(&raw mut (*this).__parser_, c"an integer".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format_i128_format_context(
        self,
        __value: i128,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        let specs: __parsed_specifications_i8 = self.__parser_.__get_parsed_std_specifications_format_context(__ctx);
        if specs.__std_.__type_ == __type_::__char {
            return __format_char_i8_i128_dbb0(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_i128_i8_format_context(__value, __ctx, specs)
    }

    #[inline]
    pub unsafe fn format_i32_format_context(
        self,
        __value: i32,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        let specs: __parsed_specifications_i8 = self.__parser_.__get_parsed_std_specifications_format_context(__ctx);
        if specs.__std_.__type_ == __type_::__char {
            return __format_char_i8_i32_8d47(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_i32_i8_format_context(__value, __ctx, specs)
    }

    #[inline]
    pub unsafe fn format_i64_format_context(
        self,
        __value: i64,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        let specs: __parsed_specifications_i8 = self.__parser_.__get_parsed_std_specifications_format_context(__ctx);
        if specs.__std_.__type_ == __type_::__char {
            return __format_char_i8_i64_0e89(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_isize_i8_format_context(__value as isize, __ctx, specs)
    }

    #[inline]
    pub unsafe fn format_u128_format_context(
        self,
        __value: u128,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        let specs: __parsed_specifications_i8 = self.__parser_.__get_parsed_std_specifications_format_context(__ctx);
        if specs.__std_.__type_ == __type_::__char {
            return __format_char_i8_u128_7b56(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_u128_i8_format_context(__value, __ctx, specs, false)
    }

    #[inline]
    pub unsafe fn format_u32_format_context(
        self,
        __value: u32,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        let specs: __parsed_specifications_i8 = self.__parser_.__get_parsed_std_specifications_format_context(__ctx);
        if specs.__std_.__type_ == __type_::__char {
            return __format_char_i8_u32_3e71(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_u32_i8_format_context(__value, __ctx, specs, false)
    }

    #[inline]
    pub unsafe fn format_u64_format_context(
        self,
        __value: u64,
        __ctx: *mut format_context,
    ) -> back_insert_iterator___output_buffer_i8 {
        let specs: __parsed_specifications_i8 = self.__parser_.__get_parsed_std_specifications_format_context(__ctx);
        if specs.__std_.__type_ == __type_::__char {
            return __format_char_i8_u64_17dd(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_usize_i8_format_context(__value as usize, __ctx, specs, false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_i32 {
    pub base: __formatter_integer_i8,
}

impl formatter_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer_i8::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_i64 {
    pub base: __formatter_integer_i8,
}

impl formatter_i64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer_i8::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_i128 {
    pub base: __formatter_integer_i8,
}

impl formatter_i128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer_i8::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_u32 {
    pub base: __formatter_integer_i8,
}

impl formatter_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer_i8::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_u64 {
    pub base: __formatter_integer_i8,
}

impl formatter_u64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer_i8::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct formatter_u128 {
    pub base: __formatter_integer_i8,
}

impl formatter_u128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer_i8::new() } }
}
