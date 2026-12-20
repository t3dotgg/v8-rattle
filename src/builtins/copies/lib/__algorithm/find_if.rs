// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::lib::__functional::identity::__identity;
use crate::src::builtins::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_EffectHandler_ref;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670_SplitEdge_Lambda;
use crate::src::compiler::turboshaft::operations::EffectHandler;
use crate::src::copies::lib::__memory::valid_range::__assume_valid_range_6bdf;
use crate::src::copies::lib::__type_traits::invoke::__invoke___identity_ref_EffectHandler_ref;

#[inline]
pub unsafe fn __find_if_3d67(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_e670_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_EffectHandler_ref(__pred, __invoke___identity_ref_EffectHandler_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn find_if_EffectHandler_ptr_Lambda(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_e670_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_3d67(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}
