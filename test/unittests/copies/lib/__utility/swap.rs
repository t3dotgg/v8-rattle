//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_State_StateTransition;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;

#[inline]
pub unsafe fn swap_Input(__x: *mut FuzzTestFuzzerImpl_Input, __y: *mut FuzzTestFuzzerImpl_Input) {
    let mut t = FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__x);
    let ___t = rt::guard(&raw mut t);
    FuzzTestFuzzerImpl_Input::internal_op_assign_Input_ref_9045d(__x, __y);
    FuzzTestFuzzerImpl_Input::internal_op_assign_Input_ref_9045d(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_StateTransition(
    __x: *mut RegexpDFA_State_StateTransition,
    __y: *mut RegexpDFA_State_StateTransition,
) {
    let mut t = RegexpDFA_State_StateTransition::new(__x);
    let ___t = rt::guard(&raw mut t);
    RegexpDFA_State_StateTransition::op_assign(__x, __y);
    RegexpDFA_State_StateTransition::op_assign(__y, &raw mut t);
}
