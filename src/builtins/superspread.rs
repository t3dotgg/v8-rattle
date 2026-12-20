// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/superspread.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperSpreadArgs {
    pub _empty: u8,
}

impl SuperSpreadArgs {
    pub const kNumExtraArgs: i32 = 4;

    pub const kReceiverOffsetFromEnd: i32 = Self::kNumExtraArgs;

    pub const kTargetOffsetFromEnd: i32 = Self::kNumExtraArgs - 1;

    pub const kArglistOffsetFromEnd: i32 = Self::kNumExtraArgs - 2;

    pub const kArglistLengthOffsetFromEnd: i32 = 1;
}
