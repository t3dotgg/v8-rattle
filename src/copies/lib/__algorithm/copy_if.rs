//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_if.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::insert_iterator::insert_iterator_set_HeapObjectHeader_ptr;
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_108,
    InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_108,
    InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_108,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __in_out_result_PageIterator_d919, __in_out_result_c19d, __in_out_result_e726,
};
use crate::src::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_bf2d, back_insert_iterator_vector_NormalPage_ptr,
};
use crate::src::copies::lib::__tree::{__tree_const_iterator_6c4e, op_ne___tree_const_iterator_6c4e_ref};
use crate::src::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_1f66, __invoke_Lambda_ref_34b2, __invoke_Lambda_ref_543d, __invoke_Lambda_ref_7aa2,
    __invoke_Lambda_ref_NormalPage_ptr, __invoke___identity_ref_982f, __invoke___identity_ref_NormalPage_ptr,
    __invoke___identity_ref_e27e,
};
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda;
use crate::src::heap::mark_compact::MarkCompactCollector_EvacuatePrologue_Lambda;
use crate::src::heap::spaces::PageIterator;

#[inline]
pub unsafe fn __copy_if_c286(
    mut __first: __tree_const_iterator_6c4e,
    __last: __tree_const_iterator_6c4e,
    mut __result: insert_iterator_set_HeapObjectHeader_ptr,
    __pred: *mut OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_c19d {
    while op_ne___tree_const_iterator_6c4e_ref(__first, __last) {
        if __invoke_Lambda_ref_7aa2(
            __pred,
            *__invoke___identity_ref_982f(*__proj, __tree_const_iterator_6c4e::op_deref(&raw const __first)),
        ) {
            insert_iterator_set_HeapObjectHeader_ptr::op_assign(
                insert_iterator_set_HeapObjectHeader_ptr::op_deref(&raw mut __result),
                __tree_const_iterator_6c4e::op_deref(&raw const __first),
            );
        }
        __tree_const_iterator_6c4e::op_inc(&raw mut __first);
    }
    __in_out_result_c19d { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_PageIterator_2c70(
    mut __first: PageIterator,
    __last: PageIterator,
    mut __result: back_insert_iterator_vector_NormalPage_ptr,
    __pred: *mut MarkCompactCollector_EvacuatePrologue_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_PageIterator_d919 {
    while __first.op_ne(__last) {
        if __invoke_Lambda_ref_NormalPage_ptr(
            __pred,
            *__invoke___identity_ref_NormalPage_ptr(*__proj, &mut PageIterator::op_deref(&raw mut __first)),
        ) {
            back_insert_iterator_vector_NormalPage_ptr::op_assign(
                back_insert_iterator_vector_NormalPage_ptr::op_deref(&raw mut __result),
                &mut PageIterator::op_deref(&raw mut __first),
            );
        }
        PageIterator::op_inc(&raw mut __first);
    }
    __in_out_result_PageIterator_d919 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_c770(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __result: back_insert_iterator_bf2d,
    __pred: *mut InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_108,
    __proj: *mut __identity,
) -> __in_out_result_e726 {
    while __first != __last {
        if __invoke_Lambda_ref_1f66(__pred, *__invoke___identity_ref_e27e(*__proj, __first)) {
            back_insert_iterator_bf2d::op_assign(back_insert_iterator_bf2d::op_deref(&raw mut __result), *__first);
        }
        __first = __first.add(1);
    }
    __in_out_result_e726 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_197d(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __result: back_insert_iterator_bf2d,
    __pred: *mut InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_108,
    __proj: *mut __identity,
) -> __in_out_result_e726 {
    while __first != __last {
        if __invoke_Lambda_ref_34b2(__pred, *__invoke___identity_ref_e27e(*__proj, __first)) {
            back_insert_iterator_bf2d::op_assign(back_insert_iterator_bf2d::op_deref(&raw mut __result), *__first);
        }
        __first = __first.add(1);
    }
    __in_out_result_e726 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_eab3(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __result: back_insert_iterator_bf2d,
    __pred: *mut InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_108,
    __proj: *mut __identity,
) -> __in_out_result_e726 {
    while __first != __last {
        if __invoke_Lambda_ref_543d(__pred, *__invoke___identity_ref_e27e(*__proj, __first)) {
            back_insert_iterator_bf2d::op_assign(back_insert_iterator_bf2d::op_deref(&raw mut __result), *__first);
        }
        __first = __first.add(1);
    }
    __in_out_result_e726 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn copy_if_e2eb(
    __first: __tree_const_iterator_6c4e,
    __last: __tree_const_iterator_6c4e,
    __result: insert_iterator_set_HeapObjectHeader_ptr,
    mut __pred: OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda,
) -> insert_iterator_set_HeapObjectHeader_ptr {
    let mut proj = rt::room!(__identity);
    __copy_if_c286(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_PageIterator_39a8(
    __first: PageIterator,
    __last: PageIterator,
    __result: back_insert_iterator_vector_NormalPage_ptr,
    mut __pred: MarkCompactCollector_EvacuatePrologue_Lambda,
) -> back_insert_iterator_vector_NormalPage_ptr {
    let mut proj = rt::room!(__identity);
    __copy_if_PageIterator_2c70(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_e9fa(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: back_insert_iterator_bf2d,
    mut __pred: InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_108,
) -> back_insert_iterator_bf2d {
    let mut proj = rt::room!(__identity);
    __copy_if_c770(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_d76a(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: back_insert_iterator_bf2d,
    mut __pred: InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_108,
) -> back_insert_iterator_bf2d {
    let mut proj = rt::room!(__identity);
    __copy_if_197d(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_5725(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: back_insert_iterator_bf2d,
    mut __pred: InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_108,
) -> back_insert_iterator_bf2d {
    let mut proj = rt::room!(__identity);
    __copy_if_eab3(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}
