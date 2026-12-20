//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_322, RegexpDFA_State_StateTransition,
};
use crate::third_party::re2::src::re2::regexp::Regexp;
use crate::third_party::re2::src::re2::set::RE2_Set_Compile_Lambda;

#[inline]
pub unsafe fn __sift_up_fbc2(
    __first: *mut RegexpDFA_State_StateTransition,
    mut __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let mut t =
                RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                    RegexpDFA_State_StateTransition,
                >(__last));
            let ___t = rt::guard(&raw mut t);
            loop {
                RegexpDFA_State_StateTransition::op_assign(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RegexpDFA_State_StateTransition>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, ptr, &raw const t) {
                    break;
                }
            }
            RegexpDFA_State_StateTransition::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3176(
    __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if RE2_Set_Compile_Lambda::call(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::local!(t, pair<string, *mut Regexp>);
            pair::<string, *mut Regexp>::__Cr_ctor_T_4273f(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(__last),
            );
            let ___t = rt::guard(t);
            loop {
                pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !RE2_Set_Compile_Lambda::call(__comp, ptr, t) {
                    break;
                }
            }
            pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(__last, t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ba48(
    __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const SnapshotScopeId;
        __last = __last.sub(1);
        let p_2 = __last as *const SnapshotScopeId;
        if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_SnapshotScopeId_SnapshotScopeId(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_a4c6(
    __first: *mut Tagged_Object,
    mut __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const Tagged_Object;
        __last = __last.sub(1);
        let p_2 = __last as *const Tagged_Object;
        if (*__comp).call_Tagged_Object_Tagged_Object(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_Tagged_Object_Tagged_Object(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}
