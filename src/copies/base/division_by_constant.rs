// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/division-by-constant.h

use crate::src::base::division_by_constant::{SignedDivisionByConstant_u32, SignedDivisionByConstant_usize};

// The magic numbers for division via multiplication, see Warren's "Hacker's
// Delight", chapter 10.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MagicNumbersForDivision_i32 {
    pub multiplier: i32,
    pub shift: u32,
    pub add: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MagicNumbersForDivision_isize {
    pub multiplier: isize,
    pub shift: u32,
    pub add: bool,
}

impl MagicNumbersForDivision_i32 {
    #[inline]
    pub unsafe fn new(m: i32, s: u32, a: bool) -> Self { Self { multiplier: m, shift: s, add: a } }
}

impl MagicNumbersForDivision_isize {
    #[inline]
    pub unsafe fn new(m: isize, s: u32, a: bool) -> Self { Self { multiplier: m, shift: s, add: a } }
}

pub unsafe fn SignedDivisionByConstant_i32(d: i32) -> MagicNumbersForDivision_i32 {
    let magic = SignedDivisionByConstant_u32(d as u32);
    MagicNumbersForDivision_i32::new(magic.multiplier as i32, magic.shift, magic.add)
}

pub unsafe fn SignedDivisionByConstant_isize(d: isize) -> MagicNumbersForDivision_isize {
    let magic = SignedDivisionByConstant_usize(d as usize);
    MagicNumbersForDivision_isize::new(magic.multiplier as isize, magic.shift, magic.add)
}
