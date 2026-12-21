// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_arg.h, third_party/libc++/src/include/__format/format_arg_store.h

use crate::lib::format::{PACKED_ARG_T_BITS, __arg_t_};
use crate::lib::string::string;
use crate::test_::shared::copies::lib::format::{__basic_format_arg_value, __create_format_arg_string, basic_format_arg};
use rt::{Place as _, Ptr, Text as _};

impl __basic_format_arg_value {
    #[inline]
    pub unsafe fn from_str(__value: Ptr<i8>) -> Self {
        let this = Self { __i128: 0 };
        *this.__const_char_type_ptr().m() = __value;
        this
    }
}

/// Pseudo constuctor for basic_format_arg
///
/// Modeled after template<class T> explicit basic_format_arg(T& v) noexcept;
/// [format.arg]/4-6
pub unsafe fn __create_format_arg(__value: Ptr<i8>) -> basic_format_arg {
    let arg = __arg_t_::CONST_CHAR_TYPE_PTR;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    basic_format_arg::with_type(arg, __basic_format_arg_value::from_str(__value))
}

pub unsafe fn __create_packed_storage(
    __types: Ptr<usize>,
    mut __values: Ptr<__basic_format_arg_value>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) {
    let mut shift: i32 = 0;
    let arg = __create_format_arg_string(__args);
    if shift != 0 {
        *__types.m() |= (arg.__type as usize).wrapping_shl(shift as u32);
    } else {
        // Assigns the initial value.
        *__types.m() = arg.__type as usize;
    }
    shift = shift.wrapping_add(PACKED_ARG_T_BITS as i32);
    *__values.m() = arg.__value;
    __values = __values.add(1);
    let arg_2 = __create_format_arg_string(__args_2);
    if shift != 0 {
        *__types.m() |= (arg_2.__type as usize).wrapping_shl(shift as u32);
    } else {
        *__types.m() = arg_2.__type as usize;
    }
    shift = shift.wrapping_add(PACKED_ARG_T_BITS as i32);
    *__values.m() = arg_2.__value;
    __values = __values.add(1);
}
