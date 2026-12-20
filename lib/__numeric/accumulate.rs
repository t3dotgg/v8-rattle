// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__numeric/accumulate.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::deque::{__Cr_op_eq_T_T_74c59, __deque_iterator_f71c};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{DecideObjectIsSmi_Lambda, IsSmiDecision};
use crate::src::heap::cppgc_internal::compactor::UpdateHeapResidency_Lambda;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_js::cpp_heap::ReportCustomSpaceStatistics_Lambda;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::utils::bit_vector::BitVector_Count_Lambda;
use crate::src::wasm::wasm_deopt_data::WasmDeoptDataProcessor_Serialize_Lambda;

#[inline]
pub unsafe fn accumulate_2636(
    mut __first: *const OpIndex,
    __last: *const OpIndex,
    mut __init: IsSmiDecision,
    __binary_op: DecideObjectIsSmi_Lambda,
) -> IsSmiDecision {
    while __first != __last {
        __init = DecideObjectIsSmi_Lambda::call(&raw const __binary_op, __init, *__first);
        __first = __first.add(1);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_ec20(
    mut __first: __deque_iterator_f71c,
    __last: __deque_iterator_f71c,
    mut __init: usize,
    __binary_op: WasmDeoptDataProcessor_Serialize_Lambda,
) -> usize {
    while !__Cr_op_eq_T_T_74c59::<DeoptimizationLiteral>(__first, __last) {
        __init = WasmDeoptDataProcessor_Serialize_Lambda::call(&raw const __binary_op, __init, __first.op_deref());
        __deque_iterator_f71c::__Cr_op_inc_7c36d::<32>(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_607e(
    mut __first: __wrap_iter<*const *mut BasePage>,
    __last: __wrap_iter<*const *mut BasePage>,
    mut __init: i32,
    __binary_op: ReportCustomSpaceStatistics_Lambda,
) -> i32 {
    while !__Cr_op_eq_T_T_1f82b::<*mut BasePage>(__first, __last) {
        __init = ReportCustomSpaceStatistics_Lambda::call_BasePage(
            &raw const __binary_op,
            __init as usize,
            *__first.op_deref(),
        ) as i32;
        __wrap_iter::<*const *mut BasePage>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_e2c8(
    mut __first: __wrap_iter<*const *mut NormalPageSpace>,
    __last: __wrap_iter<*const *mut NormalPageSpace>,
    mut __init: u32,
    __binary_op: UpdateHeapResidency_Lambda,
) -> u32 {
    while !__Cr_op_eq_T_T_1f82b::<*mut NormalPageSpace>(__first, __last) {
        __init = UpdateHeapResidency_Lambda::call(&raw const __binary_op, __init as usize, *__first.op_deref()) as u32;
        __wrap_iter::<*const *mut NormalPageSpace>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_usize_ptr_i32_Lambda(
    mut __first: *mut usize,
    __last: *mut usize,
    mut __init: i32,
    __binary_op: BitVector_Count_Lambda,
) -> i32 {
    while __first != __last {
        __init = BitVector_Count_Lambda::call(&raw const __binary_op, __init, *__first);
        __first = __first.add(1);
    }
    __init
}
