//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/max_element.h

use crate::lib::__algorithm::comp::__less;
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_130,
    InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_130,
    InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_130,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreObservability;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_CanonicalTypeIndex_ptr, op_eq___wrap_iter_const_CanonicalTypeIndex_ptr_ref,
};

#[inline]
pub unsafe fn __max_element_Lambda_ref_8048(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __comp: *mut InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_130,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_130::call_aee9(__comp, *__first, *i) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element_Lambda_ref_b394(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __comp: *mut InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_130,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_130::call_cf6f(__comp, *__first, *i) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element_Lambda_ref_ebd2(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __comp: *mut InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_130,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_130::call_868e(__comp, *__first, *i) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element___less_ref_const_u8_ptr(
    mut __first: *const u8,
    __last: *const u8,
    __comp: __less,
) -> *const u8 {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if __comp.call_u8_u8(*__first, *i) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element___less_ref_e350(
    mut __first: *const StoreObservability,
    __last: *const StoreObservability,
    __comp: __less,
) -> *const StoreObservability {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if __comp.call_68fb(*__first, *i) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element___less_ref_f053(
    mut __first: __wrap_iter_const_CanonicalTypeIndex_ptr,
    __last: __wrap_iter_const_CanonicalTypeIndex_ptr,
    __comp: __less,
) -> __wrap_iter_const_CanonicalTypeIndex_ptr {
    if !op_eq___wrap_iter_const_CanonicalTypeIndex_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_const_CanonicalTypeIndex_ptr::op_inc(&raw mut i)
                as *const __wrap_iter_const_CanonicalTypeIndex_ptr;
            op_eq___wrap_iter_const_CanonicalTypeIndex_ptr_ref(*p_1, __last)
        } {
            if __comp.call_6d42(*__first.op_deref(), *i.op_deref()) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn max_element_const_u8_ptr___less(__first: *const u8, __last: *const u8, __comp: __less) -> *const u8 {
    __max_element___less_ref_const_u8_ptr(__first, __last, __comp)
}

#[inline]
pub unsafe fn max_element_0ffd(
    __first: *const StoreObservability,
    __last: *const StoreObservability,
    __comp: __less,
) -> *const StoreObservability {
    __max_element___less_ref_e350(__first, __last, __comp)
}

#[inline]
pub unsafe fn max_element_c5a9(
    __first: __wrap_iter_const_CanonicalTypeIndex_ptr,
    __last: __wrap_iter_const_CanonicalTypeIndex_ptr,
    __comp: __less,
) -> __wrap_iter_const_CanonicalTypeIndex_ptr {
    __max_element___less_ref_f053(__first, __last, __comp)
}

#[inline]
pub unsafe fn __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c0ec0(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __comp: InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_130,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __max_element_Lambda_ref_8048(__first, __last, &raw mut __comp)
}

#[inline]
pub unsafe fn __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_a2e73(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __comp: InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_130,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __max_element_Lambda_ref_b394(__first, __last, &raw mut __comp)
}

#[inline]
pub unsafe fn __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c5c00(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __comp: InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_130,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __max_element_Lambda_ref_ebd2(__first, __last, &raw mut __comp)
}

#[inline]
pub unsafe fn max_element_const_u8_ptr(__first: *const u8, __last: *const u8) -> *const u8 {
    max_element_const_u8_ptr___less(__first, __last, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn max_element_const_StoreObservability_ptr(
    __first: *const StoreObservability,
    __last: *const StoreObservability,
) -> *const StoreObservability {
    max_element_0ffd(__first, __last, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn max_element_b1a6(
    __first: __wrap_iter_const_CanonicalTypeIndex_ptr,
    __last: __wrap_iter_const_CanonicalTypeIndex_ptr,
) -> __wrap_iter_const_CanonicalTypeIndex_ptr {
    max_element_c5a9(__first, __last, rt::zeroed!(__less))
}
