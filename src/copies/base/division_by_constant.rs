// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/division-by-constant.h

use crate::src::base::division_by_constant::{
    MagicNumbersForDivision, signed_division_by_constant_u32, signed_division_by_constant_usize,
};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn signed_division_by_constant_i32(d: i32) -> MagicNumbersForDivision<i32> {
    let magic = signed_division_by_constant_u32(d as u32);
    MagicNumbersForDivision::new(magic.multiplier as i32, magic.shift, magic.add)
}

pub unsafe fn signed_division_by_constant_isize(d: isize) -> MagicNumbersForDivision<isize> {
    let magic = signed_division_by_constant_usize(d as usize);
    MagicNumbersForDivision::new(magic.multiplier as isize, magic.shift, magic.add)
}
