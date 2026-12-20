//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/make_heap.h

use crate::lib::__algorithm::comp::__less;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__algorithm::sift_down::{
    __sift_down_15cd, __sift_down_2652, __sift_down_a1e6, __sift_down_c7ec, __sift_down_d60c,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_string_Regexp_ptr;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_322, RegexpDFA_State_StateTransition,
};
use crate::third_party::re2::src::re2::set::RE2_Set_Compile_Lambda;
use crate::third_party::re2::src::re2::sparse_array::SparseArray_i32_IndexValue;

#[inline]
pub unsafe fn __make_heap_5590(
    __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    let comp_ref: *mut RegexpDFA_BuildEntireDFA_Lambda_322 = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_15cd(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_aea8(
    __first: *mut pair_string_Regexp_ptr,
    __last: *mut pair_string_Regexp_ptr,
    __comp: *mut RE2_Set_Compile_Lambda,
) {
    let comp_ref: *mut RE2_Set_Compile_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_a1e6(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_4bba(
    __first: *mut SparseArray_i32_IndexValue,
    __last: *mut SparseArray_i32_IndexValue,
    __comp: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool> =
        __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_2652(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_baa0(__first: *mut SnapshotScopeId, __last: *mut SnapshotScopeId, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_c7ec(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_daa4(__first: *mut Tagged_Object, __last: *mut Tagged_Object, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d60c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}
