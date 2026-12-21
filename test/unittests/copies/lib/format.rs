// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_arg_store.h

use crate::lib::format::PACKED_ARG_T_BITS;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::shared::copies::lib::format::{
    __basic_format_arg_value, __create_format_arg_string, __create_format_arg_string_view,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __create_packed_storage(
    __types: Ptr<usize>,
    mut __values: Ptr<__basic_format_arg_value>,
    __args: Ptr<string_view>,
    __args_2: Ptr<string>,
) {
    let mut shift: i32 = 0;
    let arg = __create_format_arg_string_view(*__args);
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
