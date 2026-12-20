//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/clear_padding.h

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::MaskedPointer;
use crate::third_party::re2::src::re2::dfa::DFA_State;

#[inline]
pub unsafe fn __clear_padding_if_needed_MaskedPointer_0(__obj: *mut MaskedPointer) -> *mut MaskedPointer { __obj }

#[inline]
pub unsafe fn __clear_padding_if_needed_State_ptr_0(__obj: *mut *mut DFA_State) -> *mut *mut DFA_State { __obj }

#[inline]
pub unsafe fn __clear_padding_if_needed_MemoryRange_ptr_0(__obj: *mut *mut MemoryRange) -> *mut *mut MemoryRange {
    __obj
}
