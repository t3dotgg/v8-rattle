//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h
// What libv8.so has in another form than src/copies/lib/optional.rs, or alone.

use super::*;
use crate::lib::optional::OptionalFnFunction_18;

impl rt::Destroy for OptionalFnFunction_18 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalFnFunction_18) { OptionalFnFunction_18::destroy(this) }
}
