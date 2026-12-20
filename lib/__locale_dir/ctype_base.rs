//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/ctype_base.h

use crate::lib::ctype::{_ISalpha, _ISdigit, _ISspace};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ctype_base {
    pub _empty: u8,
}

impl ctype_base {
    pub const space: u16 = _ISspace as u16;

    pub const alpha: u16 = _ISalpha as u16;

    pub const digit: u16 = _ISdigit as u16;

    pub const alnum: u16 = Self::alpha | Self::digit;
}
