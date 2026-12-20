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
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_SchedulingQueue_Advance_Lambda,
};

#[inline]
pub unsafe fn __partition_impl<const N: u8>(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __sentinel: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __pred: *mut InstructionScheduler_SchedulingQueue_Advance_Lambda<N>,
    p4: bidirectional_iterator_tag,
) -> pair<*mut *mut InstructionScheduler_ScheduleGraphNode, *mut *mut InstructionScheduler_ScheduleGraphNode> {
    let original_last =
        _IterOps__ClassicAlgPolicy::next::<*mut *mut InstructionScheduler_ScheduleGraphNode>(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if __first == last {
                return __Cr_make_pair_T_T_525_9be21::<
                    *mut *mut InstructionScheduler_ScheduleGraphNode,
                    *mut *mut InstructionScheduler_ScheduleGraphNode,
                >(__first, original_last);
            }
            if !InstructionScheduler_SchedulingQueue_Advance_Lambda::<N>::call(__pred, *__first) {
                break;
            }
            __first = __first.add(1);
        }
        loop {
            if __first == {
                last = last.sub(1);
                last
            } {
                return __Cr_make_pair_T_T_525_9be21::<
                    *mut *mut InstructionScheduler_ScheduleGraphNode,
                    *mut *mut InstructionScheduler_ScheduleGraphNode,
                >(__first, original_last);
            }
            if InstructionScheduler_SchedulingQueue_Advance_Lambda::<N>::call(__pred, *last) {
                break;
            }
        }
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut InstructionScheduler_ScheduleGraphNode>(
            __first, last,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __partition<const N: u8>(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __pred: *mut InstructionScheduler_SchedulingQueue_Advance_Lambda<N>,
    __iter_category: random_access_iterator_tag,
) -> pair<*mut *mut InstructionScheduler_ScheduleGraphNode, *mut *mut InstructionScheduler_ScheduleGraphNode> {
    __partition_impl::<N>(__first, __last, __pred, bidirectional_iterator_tag { _empty: 0 })
}

#[inline]
pub unsafe fn partition<const N: u8>(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __pred: InstructionScheduler_SchedulingQueue_Advance_Lambda<N>,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let result = __partition::<N>(__first, __last, &raw mut __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}
