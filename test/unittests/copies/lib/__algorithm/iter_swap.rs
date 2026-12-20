//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::test_::unittests::copies::lib::__utility::swap::{swap_Input, swap_StateTransition};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_State_StateTransition;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;

#[inline]
pub unsafe fn iter_swap_4a73(__a: *mut RegexpDFA_State_StateTransition, __b: *mut RegexpDFA_State_StateTransition) {
    swap_StateTransition(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_4447(
    __a: __wrap_iter<*mut FuzzTestFuzzerImpl_Input>,
    __b: __wrap_iter<*mut FuzzTestFuzzerImpl_Input>,
) {
    swap_Input(__a.op_deref(), __b.op_deref());
}
