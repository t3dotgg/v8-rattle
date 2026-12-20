//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/pop_heap.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair;
use crate::test_::common::copies::lib::__algorithm::push_heap::{__sift_up_5d22, __sift_up_5d46, __sift_up_828c};
use crate::test_::common::copies::lib::__algorithm::sift_down::{
    __floyd_sift_down_9e70, __floyd_sift_down_bd4d, __floyd_sift_down_ce16,
};
use crate::tools::wasm::module_inspector::{
    InstructionStatistics_Entry, InstructionStatistics_WriteTo_Lambda_148, InstructionStatistics_WriteTo_Lambda_205,
};

#[inline]
pub unsafe fn __pop_heap_3d91(
    __first: *mut InstructionStatistics_Entry,
    mut __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<InstructionStatistics_Entry>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_bd4d(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<InstructionStatistics_Entry>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_5d46(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_05f8(
    __first: *mut pair<i32, i32>,
    mut __last: *mut pair<i32, i32>,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, i32>>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_ce16(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<i32, i32>::__Cr_op_assign_T_a1b69(hole, &raw mut top);
        } else {
            pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, i32>>(__last),
            );
            hole = hole.add(1);
            pair::<i32, i32>::__Cr_op_assign_T_a1b69(__last, &raw mut top);
            __sift_up_828c(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_88a6(
    __first: *mut pair<u32, u32>,
    mut __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<u32, u32>>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_9e70(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<u32, u32>::__Cr_op_assign_T_a1b69(hole, &raw mut top);
        } else {
            pair::<u32, u32>::__Cr_op_assign_T_a1b69(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<u32, u32>>(__last),
            );
            hole = hole.add(1);
            pair::<u32, u32>::__Cr_op_assign_T_a1b69(__last, &raw mut top);
            __sift_up_5d22(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}
