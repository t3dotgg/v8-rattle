// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/division-by-constant.h

use crate::src::base::division_by_constant::{
    MagicNumbersForDivision, SignedDivisionByConstant_u32, SignedDivisionByConstant_usize,
};

pub unsafe fn SignedDivisionByConstant_i32(d: i32) -> MagicNumbersForDivision<i32> {
    let magic = SignedDivisionByConstant_u32(d as u32);
    MagicNumbersForDivision::<i32>::new(magic.multiplier as i32, magic.shift, magic.add)
}

pub unsafe fn SignedDivisionByConstant_isize(d: isize) -> MagicNumbersForDivision<isize> {
    let magic = SignedDivisionByConstant_usize(d as usize);
    MagicNumbersForDivision::<isize>::new(magic.multiplier as isize, magic.shift, magic.add)
}
