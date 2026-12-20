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
use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__algorithm::push_heap::{
    __sift_up_3176, __sift_up_a4c6, __sift_up_ba48, __sift_up_fb9c, __sift_up_fbc2,
};
use crate::test_::unittests::copies::lib::__algorithm::sift_down::{
    __floyd_sift_down_3483, __floyd_sift_down_4362, __floyd_sift_down_4500, __floyd_sift_down_9692,
    __floyd_sift_down_b3f5,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_string_Regexp_ptr;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_322, RegexpDFA_State_StateTransition,
};
use crate::third_party::re2::src::re2::set::RE2_Set_Compile_Lambda;
use crate::third_party::re2::src::re2::sparse_array::SparseArray_i32_IndexValue;

#[inline]
pub unsafe fn __pop_heap_2427(
    __first: *mut RegexpDFA_State_StateTransition,
    mut __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut RegexpDFA_BuildEntireDFA_Lambda_322 = __comp;
    if __len > 1 {
        let mut top = RegexpDFA_State_StateTransition::new(
            _IterOps__ClassicAlgPolicy::__iter_move_StateTransition_ptr_ref_0(__first),
        );
        let ___top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_3483(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            RegexpDFA_State_StateTransition::op_assign(hole, &raw mut top);
        } else {
            RegexpDFA_State_StateTransition::op_assign(
                hole,
                _IterOps__ClassicAlgPolicy::__iter_move_StateTransition_ptr_ref_0(__last),
            );
            hole = hole.add(1);
            RegexpDFA_State_StateTransition::op_assign(__last, &raw mut top);
            __sift_up_fbc2(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_d8d3(
    __first: *mut pair_string_Regexp_ptr,
    mut __last: *mut pair_string_Regexp_ptr,
    __comp: *mut RE2_Set_Compile_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut RE2_Set_Compile_Lambda = __comp;
    if __len > 1 {
        let mut top = rt::room!(pair_string_Regexp_ptr);
        pair_string_Regexp_ptr::ctor(
            &raw mut top,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_string_Regexp_ptr_ptr_ref_0(__first),
        );
        let ___top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_b3f5(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair_string_Regexp_ptr::op_assign(hole, &raw mut top);
        } else {
            pair_string_Regexp_ptr::op_assign(
                hole,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_string_Regexp_ptr_ptr_ref_0(__last),
            );
            hole = hole.add(1);
            pair_string_Regexp_ptr::op_assign(__last, &raw mut top);
            __sift_up_3176(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_536e(
    __first: *mut SparseArray_i32_IndexValue,
    mut __last: *mut SparseArray_i32_IndexValue,
    __comp: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool> =
        __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_IndexValue_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_4500(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_IndexValue_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_fb9c(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_dc78(
    __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut __less,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_SnapshotScopeId_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_4362(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_SnapshotScopeId_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_ba48(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_5dcc(
    __first: *mut Tagged_Object,
    mut __last: *mut Tagged_Object,
    __comp: *mut __less,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_Tagged_Object_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_9692(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Tagged_Object_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_a4c6(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}
