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

use crate::lib::algorithm::LessVoid;

#[inline]
pub unsafe fn __invoke(__args: LessVoid, __args_2: f64, __args_3: f64) -> bool {
    __args.call_f64_f64(__args_2, __args_3)
}
