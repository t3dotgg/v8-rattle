// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/none_of.h

use crate::lib::__functional::identity::__identity;
use crate::src::compiler::backend::instruction::{InstructionSequence_ComputeAssemblyOrder_Lambda, RpoNumber};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::copies::lib::__algorithm::any_of::{__any_of_5d23, __any_of_RpoNumber_ptr_f011};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u8_ptr;

#[inline]
pub unsafe fn none_of___wrap_iter_const_u8_ptr_Lambda(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    mut __pred: GetWindows_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_5d23(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn none_of_RpoNumber_ptr_Lambda(
    __first: *mut RpoNumber,
    __last: *mut RpoNumber,
    mut __pred: InstructionSequence_ComputeAssemblyOrder_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_RpoNumber_ptr_f011(__first, __last, &raw mut __pred, &raw mut proj)
}
