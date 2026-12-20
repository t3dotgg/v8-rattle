// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/register.h

use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, argument_padding_slots};

#[inline]
pub unsafe fn add_argument_padding_slots(argument_count: i32) -> i32 {
    argument_count.wrapping_add(argument_padding_slots(argument_count))
}

#[inline]
pub unsafe fn should_pad_arguments(argument_count: i32) -> bool { argument_padding_slots(argument_count) != 0 }

#[inline]
pub unsafe fn are_aliased(regs: Register, regs_2: Register, regs_3: Register) -> bool {
    let num_different_regs = RegListBase::<Register>::from_initializer_list(initializer_list::<Register> {
        __begin: &[regs, regs_2, regs_3] as *const [Register; 3] as *const Register,
        __size: 3,
    })
    .count() as i32;
    let num_given_regs: i32 = if regs.base.is_valid() { 1 } else { 0 }
        + if regs_2.base.is_valid() { 1 } else { 0 }
        + if regs_3.base.is_valid() { 1 } else { 0 };
    num_different_regs < num_given_regs
}
