//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_AllocatedOperand_ptr, __wrap_iter_Edge_ptr, __wrap_iter_Input_ptr, __wrap_iter_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_string_Regexp_ptr, swap_string_Regexp_ptr_0, swap_usize_i32_0,
};
use crate::test_::unittests::copies::lib::__utility::swap::{
    swap_AllocatedOperand, swap_Edge, swap_IndexValue, swap_Input, swap_SnapshotScopeId, swap_StateTransition,
    swap_Tagged_Object,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_State_StateTransition;
use crate::third_party::re2::src::re2::sparse_array::SparseArray_i32_IndexValue;

#[inline]
pub unsafe fn iter_swap_4a73(__a: *mut RegexpDFA_State_StateTransition, __b: *mut RegexpDFA_State_StateTransition) {
    swap_StateTransition(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_IndexValue_ptr_IndexValue_ptr(
    __a: *mut SparseArray_i32_IndexValue,
    __b: *mut SparseArray_i32_IndexValue,
) {
    swap_IndexValue(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_4447(__a: __wrap_iter_Input_ptr, __b: __wrap_iter_Input_ptr) {
    swap_Input(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_432d(__a: __wrap_iter_Edge_ptr, __b: __wrap_iter_Edge_ptr) {
    swap_Edge(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_d135(__a: __wrap_iter_pair_usize_i32_ptr, __b: __wrap_iter_pair_usize_i32_ptr) {
    swap_usize_i32_0(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_9a67(__a: __wrap_iter_AllocatedOperand_ptr, __b: __wrap_iter_AllocatedOperand_ptr) {
    swap_AllocatedOperand(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_c60c(__a: *mut pair_string_Regexp_ptr, __b: *mut pair_string_Regexp_ptr) {
    swap_string_Regexp_ptr_0(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_e705(__a: *mut SnapshotScopeId, __b: *mut SnapshotScopeId) { swap_SnapshotScopeId(__a, __b); }

#[inline]
pub unsafe fn iter_swap_6752(__a: *mut Tagged_Object, __b: *mut Tagged_Object) { swap_Tagged_Object(__a, __b); }
