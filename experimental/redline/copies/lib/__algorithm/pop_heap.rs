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
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

#[inline]
pub unsafe fn __pop_heap_1002(
    __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_6a12(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const Tunable>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_835b(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_d52a(
    __first: *mut vector_ElementOfImplCorpusType,
    mut __last: *mut vector_ElementOfImplCorpusType,
    __comp: *mut DataflowReducer_Reduce_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = vector_ElementOfImplCorpusType::__Cr_new_T_8c437(
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(__first),
        ); // create a hole at __first
        let _top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_00f2(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(hole, &raw mut top);
        } else {
            vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<vector_ElementOfImplCorpusType>(__last),
            );
            hole = hole.add(1);
            vector_ElementOfImplCorpusType::__Cr_op_assign_T_3184f(__last, &raw mut top);
            __sift_up_88bf(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_faff(
    __first: __wrap_iter<*mut RarityState_Entry>,
    mut __last: __wrap_iter<*mut RarityState_Entry>,
    __comp: *mut __Cr_less_755af<RarityState_Entry>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<RarityState_Entry>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_622c(__first, comp_ref, __len);
        __wrap_iter::<*mut RarityState_Entry>::__Cr_op_dec_62b7f(&raw mut __last);
        if __Cr_op_eq_T_T_bc68b::<RarityState_Entry>(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<RarityState_Entry>(__last);
            __wrap_iter::<*mut RarityState_Entry>::__Cr_op_inc_0be8d(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_77fb(__first, hole, comp_ref, __Cr_op_sub_T_T_218_cf9af::<RarityState_Entry>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn pop_heap___wrap_iter_Entry_ptr_less_Entry(
    __first: __wrap_iter<*mut RarityState_Entry>,
    __last: __wrap_iter<*mut RarityState_Entry>,
    mut __comp: __Cr_less_755af<RarityState_Entry>,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<RarityState_Entry>(__last, __first);
    __pop_heap_faff(__first, __last, &raw mut __comp, len);
}
