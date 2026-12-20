// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::functional::{EqualToVoid, not_equal_to};
use crate::lib::string::basic_string;
use crate::lib::variant::__convert_to_bool;

#[inline]
pub unsafe fn __invoke_void_equal_to___convert_to_bool_i32(
    __args: __convert_to_bool<EqualToVoid>,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __args.call_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_void_equal_to___convert_to_bool_string(
    __args: __convert_to_bool<EqualToVoid>,
    __args_2: *const basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> bool {
    __args.call_string(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_void_not_equal_to___convert_to_bool_i32(
    __args: __convert_to_bool<not_equal_to>,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __args.call_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_void_not_equal_to___convert_to_bool_string(
    __args: __convert_to_bool<not_equal_to>,
    __args_2: *const basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> bool {
    __args.call_string(__args_2, __args_3)
}
