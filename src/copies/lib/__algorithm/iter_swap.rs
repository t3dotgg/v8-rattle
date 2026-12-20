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
use crate::lib::__memory::unique_ptr::{swap, unique_ptr_WasmCode};
use crate::lib::__utility::pair::pair_span_const_u8_f2cd;
use crate::src::copies::lib::__utility::pair::swap_span_const_u8_3808;
use crate::src::copies::lib::__utility::swap::{
    swap_BreakLocation, swap_CachedDebuggingCode, swap_FrameSummary, swap_SharedFunctionInfoAndCount,
};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
use crate::src::execution::frames::FrameSummary;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;

#[inline]
pub unsafe fn iter_swap_65e0(
    __a: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __b: __wrap_iter<*mut pair_span_const_u8_f2cd>,
) {
    swap_span_const_u8_3808(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_0cf2(
    __a: __wrap_iter<*mut DebugInfoImpl_CachedDebuggingCode>,
    __b: __wrap_iter<*mut DebugInfoImpl_CachedDebuggingCode>,
) {
    swap_CachedDebuggingCode(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_3e40(__a: *mut unique_ptr_WasmCode, __b: *mut unique_ptr_WasmCode) {
    swap::<WasmCode>(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_aba3(__a: *mut SharedFunctionInfoAndCount, __b: *mut SharedFunctionInfoAndCount) {
    swap_SharedFunctionInfoAndCount(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_AtomicSlot_AtomicSlot(__a: AtomicSlot, __b: AtomicSlot) {
    crate::src::objects::slots_atomic::swap(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_43df(__a: *mut BreakLocation, __b: *mut BreakLocation) { swap_BreakLocation(__a, __b); }

#[inline]
pub unsafe fn iter_swap_FrameSummary_ptr_fe9c(__a: *mut FrameSummary, __b: *mut FrameSummary) {
    swap_FrameSummary(__a, __b);
}
