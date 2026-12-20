// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/bit-field.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField_u32_3_3 {
    pub _empty: u8,
}

impl BitField_u32_3_3 {
    // A type U mask of bit field.  To use all bits of a type U of x bits
    // in a bitfield without compiler warnings we have to compute 2^x
    // without using a shift count of x in the computation.
    pub const kShift: i32 = 3;

    pub const kSize: i32 = 3;

    pub const kMask: u32 = (1 << Self::kShift << Self::kSize) - (1 << Self::kShift);
}
