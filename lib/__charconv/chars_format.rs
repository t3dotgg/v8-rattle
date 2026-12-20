// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/chars_format.h

pub type chars_format = i32;
pub mod chars_format_ {
    pub const scientific: i32 = 1;
    pub const fixed: i32 = 2;
    pub const hex: i32 = 4;
    pub const general: i32 = fixed | scientific;
}
