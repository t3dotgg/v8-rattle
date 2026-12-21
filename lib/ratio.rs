// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/ratio

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ratio<const NUM: isize, const DEN: isize = 1> {
    pub _empty: u8,
}

pub type nano = ratio<1, 1000000000>;

pub type micro = ratio<1, 1000000>;

pub type milli = ratio<1, 1000>;

pub type kilo = ratio<1000>;

pub type mega = ratio<1000000>;

pub type giga = ratio<1000000000>;
