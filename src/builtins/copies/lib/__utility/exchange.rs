//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::src::codegen::machine_type::MachineRepresentation;

#[inline(always)]
pub unsafe fn __exchange_e769(
    __obj: *mut *mut MachineRepresentation,
    __new_value: *mut *mut rt::c_void,
) -> *mut MachineRepresentation {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<MachineRepresentation>();
    old_value
}
