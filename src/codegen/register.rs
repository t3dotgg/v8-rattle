// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/register.h

use crate::src::codegen::reglist_base::RegListBase_Register;
use crate::src::codegen::x64::register_x64::{ArgumentPaddingSlots, Register};
use crate::src::copies::lib::initializer_list::initializer_list_Register;

#[inline]
pub unsafe fn AddArgumentPaddingSlots(argument_count: i32) -> i32 {
    argument_count.wrapping_add(ArgumentPaddingSlots(argument_count))
}

#[inline]
pub unsafe fn ShouldPadArguments(argument_count: i32) -> bool { ArgumentPaddingSlots(argument_count) != 0 }

#[inline]
pub unsafe fn AreAliased_Register_Register_Register(regs: Register, regs_2: Register, regs_3: Register) -> bool {
    let num_different_regs = RegListBase_Register::new_initializer_list_Register(initializer_list_Register {
        __begin_: &[regs, regs_2, regs_3] as *const [Register; 3] as *const Register,
        __size_: 3,
    })
    .Count() as i32;
    let num_given_regs: i32 = (if regs.base.is_valid() { 1i32 } else { 0i32 })
        .wrapping_add(if regs_2.base.is_valid() { 1 } else { 0 })
        .wrapping_add(if regs_3.base.is_valid() { 1 } else { 0 });
    num_different_regs < num_given_regs
}
