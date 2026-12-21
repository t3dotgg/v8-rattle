//===-- in_place utility ----------------------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/utility/in_place.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// in_place
#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_t {
    pub _empty: u8,
}

pub const IN_PLACE: in_place_t = in_place_t { _empty: 0 };
