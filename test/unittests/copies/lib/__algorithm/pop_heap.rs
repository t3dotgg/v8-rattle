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
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__algorithm::push_heap::{
    __sift_up_3176, __sift_up_a4c6, __sift_up_ba48, __sift_up_fbc2,
};
use crate::test_::unittests::copies::lib::__algorithm::sift_down::{
    __floyd_sift_down_3483, __floyd_sift_down_4362, __floyd_sift_down_9692, __floyd_sift_down_b3f5,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_322, RegexpDFA_State_StateTransition,
};
use crate::third_party::re2::src::re2::regexp::Regexp;
use crate::third_party::re2::src::re2::set::RE2_Set_Compile_Lambda;

#[inline]
pub unsafe fn __pop_heap_2427(
    __first: *mut RegexpDFA_State_StateTransition,
    mut __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            RegexpDFA_State_StateTransition,
        >(__first)); // create a hole at __first
        let _top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_3483(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            RegexpDFA_State_StateTransition::op_assign(hole, &raw mut top);
        } else {
            RegexpDFA_State_StateTransition::op_assign(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RegexpDFA_State_StateTransition>(__last),
            );
            hole = hole.add(1);
            RegexpDFA_State_StateTransition::op_assign(__last, &raw mut top);
            __sift_up_fbc2(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_d8d3(
    __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::local!(top, pair<string, *mut Regexp>);
        pair::<string, *mut Regexp>::__Cr_ctor_T_4273f(
            top,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(__first),
        );
        let _top = rt::guard(top); // create a hole at __first
        let mut hole = __floyd_sift_down_b3f5(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(hole, top);
        } else {
            pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(__last),
            );
            hole = hole.add(1);
            pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(__last, top);
            __sift_up_3176(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_dc78(
    __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_4362(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(__last);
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
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_9692(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_a4c6(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}
