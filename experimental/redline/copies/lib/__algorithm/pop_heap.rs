//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/pop_heap.h

use crate::experimental::redline::copies::lib::__algorithm::push_heap::{__sift_up_77fb, __sift_up_835b, __sift_up_88bf};
use crate::experimental::redline::copies::lib::__algorithm::sift_down::{
    __floyd_sift_down_00f2, __floyd_sift_down_622c, __floyd_sift_down_6a12,
};
use crate::experimental::redline::copies::lib::__functional::operations::less_Entry;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Entry_ptr, op_eq___wrap_iter_Entry_ptr_ref, op_sub_Entry_ptr,
};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__vector::vector::vector_usize;

#[inline]
pub unsafe fn __pop_heap_1002(
    __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut TunableRegistry_All_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_Tunable_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_6a12(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Tunable_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_835b(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_d52a(
    __first: *mut vector_usize,
    mut __last: *mut vector_usize,
    __comp: *mut DataflowReducer_Reduce_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut DataflowReducer_Reduce_Lambda = __comp;
    if __len > 1 {
        let mut top =
            vector_usize::new_vector_usize_ref(_IterOps__ClassicAlgPolicy::__iter_move_vector_usize_ptr_ref_0(__first));
        let ___top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_00f2(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            vector_usize::op_assign(hole, &raw mut top);
        } else {
            vector_usize::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_vector_usize_ptr_ref_0(__last));
            hole = hole.add(1);
            vector_usize::op_assign(__last, &raw mut top);
            __sift_up_88bf(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_faff(
    __first: __wrap_iter_Entry_ptr,
    mut __last: __wrap_iter_Entry_ptr,
    __comp: *mut less_Entry,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut less_Entry = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_Entry_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_622c(__first, comp_ref, __len);
        __wrap_iter_Entry_ptr::op_dec(&raw mut __last);
        if op_eq___wrap_iter_Entry_ptr_ref(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_Entry_ptr_ref_0(__last);
            __wrap_iter_Entry_ptr::op_inc(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_77fb(__first, hole, comp_ref, op_sub_Entry_ptr(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn pop_heap___wrap_iter_Entry_ptr_less_Entry(
    __first: __wrap_iter_Entry_ptr,
    __last: __wrap_iter_Entry_ptr,
    mut __comp: less_Entry,
) {
    let len = op_sub_Entry_ptr(__last, __first);
    __pop_heap_faff(__first, __last, &raw mut __comp, len);
}
