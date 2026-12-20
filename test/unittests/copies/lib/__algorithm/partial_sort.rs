//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partial_sort.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__algorithm::make_heap::{
    __make_heap_4bba, __make_heap_5590, __make_heap_aea8, __make_heap_baa0, __make_heap_daa4,
};
use crate::test_::unittests::copies::lib::__algorithm::sift_down::{
    __sift_down_15cd, __sift_down_2652, __sift_down_a1e6, __sift_down_c7ec, __sift_down_d60c,
};
use crate::test_::unittests::copies::lib::__algorithm::sort_heap::{
    __sort_heap_1126, __sort_heap_2d38, __sort_heap_42e7, __sort_heap_5f2b, __sort_heap_e79a,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_string_Regexp_ptr;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_322, RegexpDFA_State_StateTransition,
};
use crate::third_party::re2::src::re2::set::RE2_Set_Compile_Lambda;
use crate::third_party::re2::src::re2::sparse_array::SparseArray_i32_IndexValue;

#[inline]
pub unsafe fn __partial_sort_impl_0df4(
    __first: *mut RegexpDFA_State_StateTransition,
    __middle: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) -> *mut RegexpDFA_State_StateTransition {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_StateTransition_ptr(__middle, __last);
    }
    __make_heap_5590(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_881c(i, __first);
            __sift_down_15cd(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_e79a(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_de9f(
    __first: *mut pair_string_Regexp_ptr,
    __middle: *mut pair_string_Regexp_ptr,
    __last: *mut pair_string_Regexp_ptr,
    __comp: *mut RE2_Set_Compile_Lambda,
) -> *mut pair_string_Regexp_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_string_Regexp_ptr_ptr(__middle, __last);
    }
    __make_heap_aea8(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if RE2_Set_Compile_Lambda::call(__comp, i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_0533(i, __first);
            __sift_down_a1e6(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_5f2b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8dec(
    __first: *mut SparseArray_i32_IndexValue,
    __middle: *mut SparseArray_i32_IndexValue,
    __last: *mut SparseArray_i32_IndexValue,
    __comp: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool>,
) -> *mut SparseArray_i32_IndexValue {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_IndexValue_ptr(__middle, __last);
    }
    __make_heap_4bba(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_2835(i, __first);
            __sift_down_2652(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_42e7(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_1456(
    __first: *mut SnapshotScopeId,
    __middle: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut __less,
) -> *mut SnapshotScopeId {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_SnapshotScopeId_ptr(__middle, __last);
    }
    __make_heap_baa0(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_3a78(i, __first);
            __sift_down_c7ec(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_1126(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b6af(
    __first: *mut Tagged_Object,
    __middle: *mut Tagged_Object,
    __last: *mut Tagged_Object,
    __comp: *mut __less,
) -> *mut Tagged_Object {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_Tagged_Object_ptr(__middle, __last);
    }
    __make_heap_daa4(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_Tagged_Object_Tagged_Object(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_798d(i, __first);
            __sift_down_d60c(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_2d38(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_aa33(
    __first: *mut RegexpDFA_State_StateTransition,
    __middle: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) -> *mut RegexpDFA_State_StateTransition {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_StateTransition_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_0df4(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b7c6(
    __first: *mut pair_string_Regexp_ptr,
    __middle: *mut pair_string_Regexp_ptr,
    __last: *mut pair_string_Regexp_ptr,
    __comp: *mut RE2_Set_Compile_Lambda,
) -> *mut pair_string_Regexp_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_string_Regexp_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_de9f(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_3e97(
    __first: *mut SparseArray_i32_IndexValue,
    __middle: *mut SparseArray_i32_IndexValue,
    __last: *mut SparseArray_i32_IndexValue,
    __comp: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool>,
) -> *mut SparseArray_i32_IndexValue {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_IndexValue_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8dec(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_da3d(
    __first: *mut SnapshotScopeId,
    __middle: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut __less,
) -> *mut SnapshotScopeId {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_SnapshotScopeId_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_1456(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_5b0d(
    __first: *mut Tagged_Object,
    __middle: *mut Tagged_Object,
    __last: *mut Tagged_Object,
    __comp: *mut __less,
) -> *mut Tagged_Object {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_Tagged_Object_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b6af(__first, __middle, __last, __comp);
    last_iter
}
