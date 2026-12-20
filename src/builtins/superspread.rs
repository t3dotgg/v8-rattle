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
    pub const NUM_EXTRA_ARGS: i32 = 4;

    pub const RECEIVER_OFFSET_FROM_END: i32 = Self::NUM_EXTRA_ARGS;

    pub const TARGET_OFFSET_FROM_END: i32 = Self::NUM_EXTRA_ARGS - 1;

    pub const ARGLIST_OFFSET_FROM_END: i32 = Self::NUM_EXTRA_ARGS - 2;

    pub const ARGLIST_LENGTH_OFFSET_FROM_END: i32 = 1;
}
