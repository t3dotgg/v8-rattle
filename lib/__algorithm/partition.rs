//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partition.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::{bidirectional_iterator_tag, random_access_iterator_tag};
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_SchedulingQueue_0_Advance_Lambda,
    InstructionScheduler_SchedulingQueue_1_Advance_Lambda,
};
use crate::src::copies::lib::__utility::pair::{make_pair_e388, pair_d80f};

#[inline]
pub unsafe fn __partition_impl_Lambda_ref_fc4d(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __sentinel: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __pred: *mut InstructionScheduler_SchedulingQueue_0_Advance_Lambda,
    p4: bidirectional_iterator_tag,
) -> pair_d80f {
    let original_last = _IterOps__ClassicAlgPolicy::next_ScheduleGraphNode_ptr_ptr(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if __first == last {
                return make_pair_e388(__first, original_last);
            }
            if !InstructionScheduler_SchedulingQueue_0_Advance_Lambda::call(__pred, *__first) {
                break;
            }
            __first = __first.add(1);
        }
        loop {
            if __first == {
                last = last.sub(1);
                last
            } {
                return make_pair_e388(__first, original_last);
            }
            if InstructionScheduler_SchedulingQueue_0_Advance_Lambda::call(__pred, *last) {
                break;
            }
        }
        _IterOps__ClassicAlgPolicy::iter_swap_5f7c(__first, last);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __partition_impl_Lambda_ref_e57f(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __sentinel: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __pred: *mut InstructionScheduler_SchedulingQueue_1_Advance_Lambda,
    p4: bidirectional_iterator_tag,
) -> pair_d80f {
    let original_last = _IterOps__ClassicAlgPolicy::next_ScheduleGraphNode_ptr_ptr(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if __first == last {
                return make_pair_e388(__first, original_last);
            }
            if !InstructionScheduler_SchedulingQueue_1_Advance_Lambda::call(__pred, *__first) {
                break;
            }
            __first = __first.add(1);
        }
        loop {
            if __first == {
                last = last.sub(1);
                last
            } {
                return make_pair_e388(__first, original_last);
            }
            if InstructionScheduler_SchedulingQueue_1_Advance_Lambda::call(__pred, *last) {
                break;
            }
        }
        _IterOps__ClassicAlgPolicy::iter_swap_5f7c(__first, last);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __partition_09ab(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __pred: *mut InstructionScheduler_SchedulingQueue_0_Advance_Lambda,
    __iter_category: random_access_iterator_tag,
) -> pair_d80f {
    __partition_impl_Lambda_ref_fc4d(
        __first,
        __last,
        __pred,
        *(&raw const __iter_category as *const bidirectional_iterator_tag),
    )
}

#[inline]
pub unsafe fn __partition_a3ad(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __pred: *mut InstructionScheduler_SchedulingQueue_1_Advance_Lambda,
    __iter_category: random_access_iterator_tag,
) -> pair_d80f {
    __partition_impl_Lambda_ref_e57f(
        __first,
        __last,
        __pred,
        *(&raw const __iter_category as *const bidirectional_iterator_tag),
    )
}

#[inline]
pub unsafe fn __Cr_partition_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_2d601(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __pred: InstructionScheduler_SchedulingQueue_0_Advance_Lambda,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let result = __partition_09ab(__first, __last, &raw mut __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}

#[inline]
pub unsafe fn __Cr_partition_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_1e075(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __pred: InstructionScheduler_SchedulingQueue_1_Advance_Lambda,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let result = __partition_a3ad(__first, __last, &raw mut __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}
