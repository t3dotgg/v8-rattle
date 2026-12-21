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

use crate::lib::functional::{__policy_storage, function};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_i8(__args: impl Fn(i8, i8) -> bool + Copy, __args_2: i8, __args_3: i8) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn(__args: Ptr<function<*const __policy_storage, i32>>, __args_2: i32) { __args.call(__args_2); }
