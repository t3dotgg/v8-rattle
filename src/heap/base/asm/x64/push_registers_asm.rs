// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/asm/x64/push_registers_asm.cc

use crate::src::heap::base::stack::Stack;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Push all callee-saved registers to get them on the stack for conservative stack scanning.
pub unsafe fn push_all_registers_and_iterate_stack(
    stack: *mut Stack,
    argument: *mut rt::c_void,
    callback: Option<unsafe fn(*mut Stack, *mut rt::c_void, *const rt::c_void)>,
) {
    rt::push_registers(stack, argument, callback)
}
