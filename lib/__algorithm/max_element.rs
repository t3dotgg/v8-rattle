//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/max_element.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreObservability;
use crate::src::wasm::value_type::CanonicalTypeIndex;

#[inline]
pub unsafe fn __max_element_Lambda_ref_8048(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __comp: *mut InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<0, 1>,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130::<0, 1>::call_aee9(__comp, *__first, *i)
            {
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
    __comp: *mut InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<0, 0>,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130::<0, 0>::call_cf6f(__comp, *__first, *i)
            {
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
    __comp: *mut InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<1, 1>,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130::<1, 1>::call_868e(__comp, *__first, *i)
            {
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
    __comp: __Cr___less_9257e,
) -> *const u8 {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if __comp.__Cr_call_T_T_const_42_177b5(*__first, *i) {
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
    __comp: __Cr___less_9257e,
) -> *const StoreObservability {
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if __comp.__Cr_call_T_T_const_42_33d6d(*__first, *i) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __max_element___less_ref_f053(
    mut __first: __wrap_iter<*const CanonicalTypeIndex>,
    __last: __wrap_iter<*const CanonicalTypeIndex>,
    __comp: __Cr___less_9257e,
) -> __wrap_iter<*const CanonicalTypeIndex> {
    if !__Cr_op_eq_T_T_1f82b::<CanonicalTypeIndex>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*const CanonicalTypeIndex>::__Cr_op_inc_9f5ff(&raw mut i)
                as *const __wrap_iter<*const CanonicalTypeIndex>;
            __Cr_op_eq_T_T_1f82b::<CanonicalTypeIndex>(*p_1, __last)
        } {
            if __comp.call_6d42(*__first.op_deref(), *i.op_deref()) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn max_element_const_u8_ptr___less(
    __first: *const u8,
    __last: *const u8,
    __comp: __Cr___less_9257e,
) -> *const u8 {
    __max_element___less_ref_const_u8_ptr(__first, __last, __comp)
}

#[inline]
pub unsafe fn max_element_0ffd(
    __first: *const StoreObservability,
    __last: *const StoreObservability,
    __comp: __Cr___less_9257e,
) -> *const StoreObservability {
    __max_element___less_ref_e350(__first, __last, __comp)
}

#[inline]
pub unsafe fn max_element_c5a9(
    __first: __wrap_iter<*const CanonicalTypeIndex>,
    __last: __wrap_iter<*const CanonicalTypeIndex>,
    __comp: __Cr___less_9257e,
) -> __wrap_iter<*const CanonicalTypeIndex> {
    __max_element___less_ref_f053(__first, __last, __comp)
}

#[inline]
pub unsafe fn __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c0ec0(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __comp: InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<0, 1>,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __max_element_Lambda_ref_8048(__first, __last, &raw mut __comp)
}

#[inline]
pub unsafe fn __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_a2e73(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __comp: InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<0, 0>,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __max_element_Lambda_ref_b394(__first, __last, &raw mut __comp)
}

#[inline]
pub unsafe fn __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c5c00(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __comp: InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<1, 1>,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __max_element_Lambda_ref_ebd2(__first, __last, &raw mut __comp)
}

#[inline]
pub unsafe fn max_element_const_u8_ptr(__first: *const u8, __last: *const u8) -> *const u8 {
    max_element_const_u8_ptr___less(__first, __last, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn max_element_const_StoreObservability_ptr(
    __first: *const StoreObservability,
    __last: *const StoreObservability,
) -> *const StoreObservability {
    max_element_0ffd(__first, __last, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn max_element_b1a6(
    __first: __wrap_iter<*const CanonicalTypeIndex>,
    __last: __wrap_iter<*const CanonicalTypeIndex>,
) -> __wrap_iter<*const CanonicalTypeIndex> {
    max_element_c5a9(__first, __last, rt::zeroed!(__Cr___less_9257e))
}
