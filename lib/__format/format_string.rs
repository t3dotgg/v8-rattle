// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_string.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__format::format_error::__throw_format_error;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::src::copies::lib::__iterator::wrap_iter::op_sub_const_i8_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parse_number_result___wrap_iter_const_i8_ptr {
    pub __last: __wrap_iter_const_i8_ptr,
    pub __value: u32,
}

// *
// The maximum value of a numeric argument.
//
// This is used for:
// * arg-id
// * width as value or arg-id.
// * precision as value or arg-id.
//
// The value is compatible with the maximum formatting width and precision
// using the `%*` syntax on a 32-bit system.
pub const __number_max: u32 = 2147483647;

#[inline]
pub unsafe fn __parse_zero_db92(
    mut __begin: __wrap_iter_const_i8_ptr,
    p2: __wrap_iter_const_i8_ptr,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result___wrap_iter_const_i8_ptr {
    format_parse_context::check_arg_id(__parse_ctx, 0);
    __parse_number_result___wrap_iter_const_i8_ptr {
        __last: *__wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __begin),
        __value: 0,
    }
}

#[inline]
pub unsafe fn __parse_automatic_4b41(
    __begin: __wrap_iter_const_i8_ptr,
    p2: __wrap_iter_const_i8_ptr,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result___wrap_iter_const_i8_ptr {
    let value = format_parse_context::next_arg_id(__parse_ctx);
    rt::check!(value <= __number_max as usize, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"format_string.h:68: libc++ Hardening assertion __value <= __number_max failed: Compilers don't support this number of arguments\n".as_ptr()));
    __parse_number_result___wrap_iter_const_i8_ptr { __last: __begin, __value: value as u32 }
}

#[inline]
pub unsafe fn __parse_manual_dc49(
    __begin: __wrap_iter_const_i8_ptr,
    __end: __wrap_iter_const_i8_ptr,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result___wrap_iter_const_i8_ptr {
    let r = __parse_number___wrap_iter_const_i8_ptr(__begin, __end);
    format_parse_context::check_arg_id(__parse_ctx, r.__value as usize);
    r
}

// *
// Parses a number.
//
// The number is used for the 31-bit values @em width and @em precision. This
// allows a maximum value of 2147483647.
#[inline]
pub unsafe fn __parse_number___wrap_iter_const_i8_ptr(
    mut __begin: __wrap_iter_const_i8_ptr,
    __end_input: __wrap_iter_const_i8_ptr,
) -> __parse_number_result___wrap_iter_const_i8_ptr {
    // Limit the input to 9 digits, otherwise we need two checks during every
    // iteration:
    // - Are we at the end of the input?
    // - Does the value exceed width of an uint32_t? (Switching to uint64_t would
    //  have the same issue, but with a higher maximum.)
    let end: __wrap_iter_const_i8_ptr =
        if op_sub_const_i8_ptr(__end_input, __begin) > 9 { __begin.op_add(9) } else { __end_input };
    let mut value = (*__begin.__Cr_op_deref_const_ec9da() as i32).wrapping_sub(b'0' as i32) as u32;
    while !{
        let p_1 = __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __begin) as *const __wrap_iter_const_i8_ptr;
        op_eq___wrap_iter_const_i8_ptr_ref(*p_1, end)
    } {
        if *__begin.__Cr_op_deref_const_ec9da() < b'0' as i8 || *__begin.__Cr_op_deref_const_ec9da() > b'9' as i8 {
            return __parse_number_result___wrap_iter_const_i8_ptr { __last: __begin, __value: value };
        }
        value =
            value.wrapping_mul(10).wrapping_add(*__begin.__Cr_op_deref_const_ec9da() as u32).wrapping_sub(b'0' as u32);
    }
    if !op_eq___wrap_iter_const_i8_ptr_ref(__begin, __end_input)
        && *__begin.__Cr_op_deref_const_ec9da() >= b'0' as i8
        && *__begin.__Cr_op_deref_const_ec9da() <= b'9' as i8
    {
        // There are more than 9 digits, do additional validations:
        // - Does the 10th digit exceed the maximum allowed value?
        // - Are there more than 10 digits?
        // (More than 10 digits always overflows the maximum.)
        let v: usize = (value as usize)
            .wrapping_mul(10)
            .wrapping_add(
                *__wrap_iter_const_i8_ptr::op_post_inc(&raw mut __begin, 0).__Cr_op_deref_const_ec9da() as usize
            )
            .wrapping_sub(b'0' as usize);
        if v > __number_max as usize
            || (!op_eq___wrap_iter_const_i8_ptr_ref(__begin, __end_input)
                && *__begin.__Cr_op_deref_const_ec9da() >= b'0' as i8
                && *__begin.__Cr_op_deref_const_ec9da() <= b'9' as i8)
        {
            __throw_format_error(c"The numeric value of the format specifier is too large".as_ptr());
        }
        value = v as u32;
    }
    __parse_number_result___wrap_iter_const_i8_ptr { __last: __begin, __value: value }
}

// *
// Multiplexer for all parse functions.
//
// The parser will return a pointer beyond the last consumed character. This
// should be the closing '}' of the arg-id.
#[inline]
pub unsafe fn __parse_arg_id_044b(
    __begin: __wrap_iter_const_i8_ptr,
    __end: __wrap_iter_const_i8_ptr,
    __parse_ctx: *mut format_parse_context,
) -> __parse_number_result___wrap_iter_const_i8_ptr {
    match *__begin.__Cr_op_deref_const_ec9da() {
        48 => return __parse_zero_db92(__begin, __end, __parse_ctx),
        58 | 125 => return __parse_automatic_4b41(__begin, __end, __parse_ctx),
        _ => {}
    }
    if *__begin.__Cr_op_deref_const_ec9da() < b'0' as i8 || *__begin.__Cr_op_deref_const_ec9da() > b'9' as i8 {
        __throw_format_error(c"The argument index starts with an invalid character".as_ptr());
    }
    __parse_manual_dc49(__begin, __end, __parse_ctx)
}
