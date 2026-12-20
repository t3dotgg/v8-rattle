//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_if.h

use crate::lib::__algorithm::in_out_result::{
    __in_out_result_PageIterator_d919, __in_out_result_c19d, __in_out_result_e726,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::insert_iterator::insert_iterator;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_6c4e};
use crate::lib::__type_traits::invoke::{__invoke_Lambda_ref_ScheduleGraphNode_ptr_ref_88, __invoke___identity_ref};
use crate::lib::__vector::vector::__Cr_vector_NormalPage_ptr_f8e8a;
use crate::lib::set::set_HeapObjectHeader_ptr;
use crate::src::base::small_vector::SmallVector_ScheduleGraphNode_ptr_8;
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108,
};
use crate::src::copies::lib::__type_traits::invoke::{__invoke_Lambda_ref_7aa2, __invoke_Lambda_ref_NormalPage_ptr};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda;
use crate::src::heap::mark_compact::MarkCompactCollector_EvacuatePrologue_Lambda;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::PageIteratorImpl;

#[inline]
pub unsafe fn __copy_if_c286(
    mut __first: __tree_const_iterator_6c4e,
    __last: __tree_const_iterator_6c4e,
    mut __result: insert_iterator<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e>,
    __pred: *mut OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_c19d {
    while __Cr_op_ne_T_T_76893::<
        *mut HeapObjectHeader,
        __Cr___tree_node_c55ed<*mut HeapObjectHeader, *mut HeapObjectHeader>,
    >(__first, __last)
    {
        if __invoke_Lambda_ref_7aa2(
            __pred,
            *__invoke___identity_ref::<*const *mut HeapObjectHeader>(
                *__proj,
                __tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(&raw const __first),
            ),
        ) {
            insert_iterator::<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e>::op_assign_HeapObjectHeader_ptr_ref(
                insert_iterator::<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e>::op_deref(&raw mut __result),
                __tree_const_iterator_6c4e::__Cr_op_deref_const_5e1ef(&raw const __first),
            );
        }
        __tree_const_iterator_6c4e::op_inc(&raw mut __first);
    }
    __in_out_result_c19d { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_PageIterator_2c70(
    mut __first: PageIteratorImpl<NormalPage, *mut NormalPage>,
    __last: PageIteratorImpl<NormalPage, *mut NormalPage>,
    mut __result: back_insert_iterator<__Cr_vector_NormalPage_ptr_f8e8a>,
    __pred: *mut MarkCompactCollector_EvacuatePrologue_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_PageIterator_d919 {
    while __first.internal_op_ne_T_const_55b61(__last) {
        if __invoke_Lambda_ref_NormalPage_ptr(
            __pred,
            *__invoke___identity_ref::<*mut *mut NormalPage>(
                *__proj,
                &mut PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut __first),
            ),
        ) {
            back_insert_iterator::<__Cr_vector_NormalPage_ptr_f8e8a>::op_assign_NormalPage_ptr_ref(
                back_insert_iterator::<__Cr_vector_NormalPage_ptr_f8e8a>::op_deref(&raw mut __result),
                PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut __first),
            );
        }
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut __first);
    }
    __in_out_result_PageIterator_d919 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if<const N: u8, const M: u8>(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __result: back_insert_iterator<SmallVector_ScheduleGraphNode_ptr_8>,
    __pred: *mut InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108<N, M>,
    __proj: *mut __identity,
) -> __in_out_result_e726 {
    while __first != __last {
        if __invoke_Lambda_ref_ScheduleGraphNode_ptr_ref_88::<N, M>(
            __pred,
            *__invoke___identity_ref::<*mut *mut InstructionScheduler_ScheduleGraphNode>(*__proj, __first),
        ) {
            back_insert_iterator::<SmallVector_ScheduleGraphNode_ptr_8>::op_assign_ScheduleGraphNode_ptr_ref(
                back_insert_iterator::<SmallVector_ScheduleGraphNode_ptr_8>::op_deref(&raw mut __result),
                *__first,
            );
        }
        __first = __first.add(1);
    }
    __in_out_result_e726 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn copy_if_e2eb(
    __first: __tree_const_iterator_6c4e,
    __last: __tree_const_iterator_6c4e,
    __result: insert_iterator<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e>,
    mut __pred: OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda,
) -> insert_iterator<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e> {
    let mut proj = rt::room!(__identity);
    __copy_if_c286(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_PageIterator_39a8(
    __first: PageIteratorImpl<NormalPage, *mut NormalPage>,
    __last: PageIteratorImpl<NormalPage, *mut NormalPage>,
    __result: back_insert_iterator<__Cr_vector_NormalPage_ptr_f8e8a>,
    mut __pred: MarkCompactCollector_EvacuatePrologue_Lambda,
) -> back_insert_iterator<__Cr_vector_NormalPage_ptr_f8e8a> {
    let mut proj = rt::room!(__identity);
    __copy_if_PageIterator_2c70(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if<const N: u8, const M: u8>(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: back_insert_iterator<SmallVector_ScheduleGraphNode_ptr_8>,
    mut __pred: InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108<N, M>,
) -> back_insert_iterator<SmallVector_ScheduleGraphNode_ptr_8> {
    let mut proj = rt::room!(__identity);
    __copy_if::<N, M>(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}
