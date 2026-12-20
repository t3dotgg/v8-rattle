//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::lib::__optional::optional::__Cr_optional_PendingSplice_15152;
use crate::lib::__utility::exchange::__exchange_usize_ref;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_Register_1_GapMoveTargets;

#[inline(always)]
pub unsafe fn __exchange_13b9(
    ret: *mut __Cr_optional_PendingSplice_15152,
    __obj: *mut __Cr_optional_PendingSplice_15152,
    __new_value: *mut __Cr_optional_PendingSplice_15152,
) {
    __Cr_optional_PendingSplice_15152::ctor_optional_PendingSplice_ref(ret, __obj);
    let ___old_value = rt::guard(ret);
    __Cr_optional_PendingSplice_15152::op_assign_optional_PendingSplice_ref(__obj, __new_value);
    core::mem::forget(___old_value);
}

#[inline(always)]
pub unsafe fn __exchange_u32_i32(__obj: *mut u32, __new_value: i32) -> u32 {
    let old_value = *__obj;
    *__obj = __new_value as u32;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_LoopInfo_LoopInfo(ret: *mut LoopInfo, __obj: *mut LoopInfo, __new_value: *mut LoopInfo) {
    LoopInfo::ctor(ret, __obj);
    LoopInfo::op_assign(__obj, __new_value);
}

#[inline(always)]
pub unsafe fn __exchange_GapMoveTargets_GapMoveTargets(
    ret: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
) {
    ParallelMoveResolver_Register_1_GapMoveTargets::ctor_GapMoveTargets_ref(ret, __obj);
    let ___old_value = rt::guard(ret);
    ParallelMoveResolver_Register_1_GapMoveTargets::op_assign(__obj, __new_value);
    core::mem::forget(___old_value);
}

#[inline]
pub unsafe fn exchange_4076(
    ret: *mut __Cr_optional_PendingSplice_15152,
    __obj: *mut __Cr_optional_PendingSplice_15152,
    __new_value: *mut __Cr_optional_PendingSplice_15152,
) {
    __exchange_13b9(ret, __obj, __new_value);
}

#[inline]
pub unsafe fn exchange_u32_i32(__obj: *mut u32, __new_value: i32) -> u32 { __exchange_u32_i32(__obj, __new_value) }

#[inline]
pub unsafe fn exchange_usize_i32(__obj: *mut usize, __new_value: i32) -> usize {
    __exchange_usize_ref(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_LoopInfo_LoopInfo(ret: *mut LoopInfo, __obj: *mut LoopInfo, __new_value: *mut LoopInfo) {
    __exchange_LoopInfo_LoopInfo(ret, __obj, __new_value);
}

#[inline]
pub unsafe fn exchange_GapMoveTargets_GapMoveTargets(
    ret: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
) {
    __exchange_GapMoveTargets_GapMoveTargets(ret, __obj, __new_value);
}
