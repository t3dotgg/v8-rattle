// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__numeric/accumulate.h, third_party/libc++/src/include/__numeric/iota.h

use crate::lib::deque::{DequeIteratorDeoptimizationLiteral, eq_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{DecideObjectIsSmiClosure, IsSmiDecision};
use crate::src::heap::cppgc_internal::compactor::UpdateHeapResidencyClosure;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_js::cpp_heap::ReportCustomSpaceStatisticsClosure;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::utils::bit_vector::CountClosure;
use crate::src::wasm::wasm_deopt_data::SerializeClosure;

#[inline]
pub unsafe fn accumulate_op_index(
    mut __first: *const OpIndex,
    __last: *const OpIndex,
    mut __init: IsSmiDecision,
    __binary_op: DecideObjectIsSmiClosure,
) -> IsSmiDecision {
    while __first != __last {
        __init = DecideObjectIsSmiClosure::call(&raw const __binary_op, __init, *__first);
        __first = __first.add(1);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_deoptimization_literal(
    mut __first: DequeIteratorDeoptimizationLiteral,
    __last: DequeIteratorDeoptimizationLiteral,
    mut __init: usize,
    __binary_op: SerializeClosure,
) -> usize {
    while !eq_2::<DeoptimizationLiteral>(__first, __last) {
        __init = SerializeClosure::call(&raw const __binary_op, __init, __first.deref());
        DequeIteratorDeoptimizationLiteral::inc_2::<32>(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_base_page(
    mut __first: __wrap_iter<*const *mut BasePage>,
    __last: __wrap_iter<*const *mut BasePage>,
    mut __init: i32,
    __binary_op: ReportCustomSpaceStatisticsClosure,
) -> i32 {
    while !eq_wrap_iter_wrap_iter::<*mut BasePage>(__first, __last) {
        __init =
            ReportCustomSpaceStatisticsClosure::call(&raw const __binary_op, __init as usize, *__first.deref()) as i32;
        __wrap_iter::<*const *mut BasePage>::inc(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_normal_page_space(
    mut __first: __wrap_iter<*const *mut NormalPageSpace>,
    __last: __wrap_iter<*const *mut NormalPageSpace>,
    mut __init: u32,
    __binary_op: UpdateHeapResidencyClosure,
) -> u32 {
    while !eq_wrap_iter_wrap_iter::<*mut NormalPageSpace>(__first, __last) {
        __init = UpdateHeapResidencyClosure::call(&raw const __binary_op, __init as usize, *__first.deref()) as u32;
        __wrap_iter::<*const *mut NormalPageSpace>::inc(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_usize(
    mut __first: *mut usize,
    __last: *mut usize,
    mut __init: i32,
    __binary_op: CountClosure,
) -> i32 {
    while __first != __last {
        __init = CountClosure::call(&raw const __binary_op, __init, *__first);
        __first = __first.add(1);
    }
    __init
}

#[inline]
pub unsafe fn iota(mut __first: *mut i32, __last: *mut i32, mut __value: i32) {
    while __first != __last {
        *__first = __value;
        __first = __first.add(1);
        __value = __value.wrapping_add(1);
    }
}
