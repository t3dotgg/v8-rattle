// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instructions.h

use crate::src::torque::instructions::{GOTO_INSTRUCTION_KIND, Instruction};

impl Instruction {
    #[inline]
    pub unsafe fn is(this: *const Self) -> bool { (*this).kind == *GOTO_INSTRUCTION_KIND.p() }
}
