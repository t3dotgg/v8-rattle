//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::bidirectional_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_i8_ptr, __wrap_iter_string_ptr};
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_i32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_i32_ptr,
    __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__tree::{__tree_const_iterator_usize_1501, op_ne___tree_const_iterator_usize_1501_ref};
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::common::copies::lib::__algorithm::iter_swap::iter_swap_a4da;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::iter_swap::{
    iter_swap_432d, iter_swap_4447, iter_swap_4a73, iter_swap_6752, iter_swap_9a67,
    iter_swap_IndexValue_ptr_IndexValue_ptr, iter_swap_c60c, iter_swap_d135, iter_swap_e705,
};
use crate::test_::unittests::copies::lib::__iterator::advance::{
    advance_5b82, advance_664b, advance_88c6, advance_98cd, advance_i32_ptr_ptr_isize_isize_0,
};
use crate::test_::unittests::copies::lib::__iterator::distance::{
    distance_05cb, distance_676e, distance___wrap_iter_pair_usize_i32_ptr, distance_i32_ptr_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::next::next___wrap_iter_pair_usize_i32_ptr_0;
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator___wrap_iter_pair_usize_i32_ptr, reverse_iterator_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_AllocatedOperand_ptr, __wrap_iter_Edge_ptr, __wrap_iter_Input_ptr,
    __wrap_iter_const_StateTransition_ptr, __wrap_iter_fb81, __wrap_iter_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_string_Regexp_ptr;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_State_StateTransition;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::sparse_array::SparseArray_i32_IndexValue;

impl _IterOps__ClassicAlgPolicy {
    // advance
    #[inline]
    pub unsafe fn advance_i32_ptr_ptr_isize(__iter: *mut *mut *mut i32, __count: isize) {
        advance_i32_ptr_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_594e(__iter: *mut __tree_const_iterator_usize_1501, __count: isize) {
        advance_88c6(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_44fa(__iter: *mut __wrap_iter_const_StateTransition_ptr, __count: isize) {
        advance_5b82(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_8fcc(__iter: *mut __wrap_iter_fb81, __count: isize) { advance_664b(__iter, __count); }

    #[inline]
    pub unsafe fn advance_0eb2(__iter: *mut __wrap_iter_pair_usize_i32_ptr, __count: isize) {
        advance_98cd(__iter, __count);
    }

    // distance
    #[inline]
    pub unsafe fn distance_i32_ptr_ptr(__first: *mut *mut i32, __last: *mut *mut i32) -> isize {
        distance_i32_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_5df2(
        __first: __wrap_iter_const_StateTransition_ptr,
        __last: __wrap_iter_const_StateTransition_ptr,
    ) -> isize {
        distance_05cb(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_a269(__first: __wrap_iter_fb81, __last: __wrap_iter_fb81) -> isize {
        distance_676e(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_pair_usize_i32_ptr(
        __first: __wrap_iter_pair_usize_i32_ptr,
        __last: __wrap_iter_pair_usize_i32_ptr,
    ) -> isize {
        distance___wrap_iter_pair_usize_i32_ptr(__first, __last)
    }

    // iter_move
    #[inline]
    pub unsafe fn __iter_move_Value_ptr_ref_0(__i: *mut Value) -> *mut Value { __i }

    #[inline]
    pub unsafe fn __iter_move_CopyableAny_ptr_ref_0(__i: *mut CopyableAny) -> *mut CopyableAny { __i }

    #[inline]
    pub unsafe fn __iter_move_DictionaryEntry_string_ptr_ref_0(
        __i: *mut DictionaryEntry_string,
    ) -> *mut DictionaryEntry_string {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_8eba(__i: *mut DictionaryEntry_vector_i32) -> *mut DictionaryEntry_vector_i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_e46a(__i: *mut DictionaryEntry_vector_u8) -> *mut DictionaryEntry_vector_u8 { __i }

    #[inline]
    pub unsafe fn __iter_move_707f(__i: *mut DictionaryEntry_vector_u16) -> *mut DictionaryEntry_vector_u16 { __i }

    #[inline]
    pub unsafe fn __iter_move_StateTransition_ptr_ref_0(
        __i: *mut RegexpDFA_State_StateTransition,
    ) -> *mut RegexpDFA_State_StateTransition {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_StateTransition_ptr_0(
        __i: *mut RegexpDFA_State_StateTransition,
    ) -> *mut RegexpDFA_State_StateTransition {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_ASTNode_ptr_ref_0(__i: *mut ASTNode) -> *mut ASTNode { __i }

    #[inline]
    pub unsafe fn __iter_move_IndexValue_ptr_ref_0(
        __i: *mut SparseArray_i32_IndexValue,
    ) -> *mut SparseArray_i32_IndexValue {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_IndexValue_ptr_0(
        __i: *mut SparseArray_i32_IndexValue,
    ) -> *mut SparseArray_i32_IndexValue {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_i8_ptr_ref_0(__i: __wrap_iter_i8_ptr) -> *mut i8 {
        __i.__Cr_op_deref_const_31ed8()
    }

    #[inline]
    pub unsafe fn __iter_move_d538(__i: __wrap_iter_pair_usize_i32_ptr) -> *mut pair_usize_i32 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_string_ptr_ref_0(__i: __wrap_iter_string_ptr) -> *mut string {
        __i.__Cr_op_deref_const_52dff()
    }

    #[inline]
    pub unsafe fn __iter_move_pair_string_Regexp_ptr_ptr_ref_0(
        __i: *mut pair_string_Regexp_ptr,
    ) -> *mut pair_string_Regexp_ptr {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_pair_string_Regexp_ptr_ptr_0(
        __i: *mut pair_string_Regexp_ptr,
    ) -> *mut pair_string_Regexp_ptr {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_pair_usize_i32_ptr_ref_0(__i: *mut pair_usize_i32) -> *mut pair_usize_i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_396e(__i: reverse_iterator___wrap_iter_pair_usize_i32_ptr) -> *mut pair_usize_i32 {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_16db(__i: reverse_iterator_pair_usize_i32_ptr) -> *mut pair_usize_i32 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_SourceModuleSpec_ptr_ref_0(__i: *mut SourceModuleSpec) -> *mut SourceModuleSpec { __i }

    #[inline]
    pub unsafe fn __iter_move_NonTrivial_i32_ptr_ref_0(__i: *mut NonTrivial_i32) -> *mut NonTrivial_i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_SnapshotScopeId_ptr_ref_0(__i: *mut SnapshotScopeId) -> *mut SnapshotScopeId { __i }

    #[inline]
    pub unsafe fn __iter_move_SnapshotScopeId_ptr_0(__i: *mut SnapshotScopeId) -> *mut SnapshotScopeId { __i }

    #[inline]
    pub unsafe fn __iter_move_Tagged_Object_ptr_ref_0(__i: *mut Tagged_Object) -> *mut Tagged_Object { __i }

    #[inline]
    pub unsafe fn __iter_move_Tagged_Object_ptr_0(__i: *mut Tagged_Object) -> *mut Tagged_Object { __i }

    #[inline]
    pub unsafe fn __iter_move_Module_ptr_ref_0(__i: *mut Module) -> *mut Module { __i }

    #[inline]
    pub unsafe fn __iter_move_RecursionGroup_ptr_ref_0(__i: *mut RecursionGroup) -> *mut RecursionGroup { __i }

    #[inline]
    pub unsafe fn __iter_move_SubType_ptr_ref_0(__i: *mut SubType) -> *mut SubType { __i }

    // iter_swap
    #[inline]
    pub unsafe fn iter_swap_881c(__a: *mut RegexpDFA_State_StateTransition, __b: *mut RegexpDFA_State_StateTransition) {
        iter_swap_4a73(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_f896(__a: *mut RegexpDFA_State_StateTransition, __b: *mut RegexpDFA_State_StateTransition) {
        iter_swap_4a73(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_2835(__a: *mut SparseArray_i32_IndexValue, __b: *mut SparseArray_i32_IndexValue) {
        iter_swap_IndexValue_ptr_IndexValue_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_bd57(__a: *mut SparseArray_i32_IndexValue, __b: *mut SparseArray_i32_IndexValue) {
        iter_swap_IndexValue_ptr_IndexValue_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_0190(__a: __wrap_iter_Input_ptr, __b: __wrap_iter_Input_ptr) { iter_swap_4447(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_138e(__a: __wrap_iter_Edge_ptr, __b: __wrap_iter_Edge_ptr) { iter_swap_432d(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_6fbc(__a: __wrap_iter_i32_ptr, __b: __wrap_iter_i32_ptr) { iter_swap_a4da(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_6311(__a: __wrap_iter_pair_usize_i32_ptr, __b: __wrap_iter_pair_usize_i32_ptr) {
        iter_swap_d135(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_8248(__a: __wrap_iter_AllocatedOperand_ptr, __b: __wrap_iter_AllocatedOperand_ptr) {
        iter_swap_9a67(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_0533(__a: *mut pair_string_Regexp_ptr, __b: *mut pair_string_Regexp_ptr) {
        iter_swap_c60c(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_ae48(__a: *mut pair_string_Regexp_ptr, __b: *mut pair_string_Regexp_ptr) {
        iter_swap_c60c(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_3a78(__a: *mut SnapshotScopeId, __b: *mut SnapshotScopeId) { iter_swap_e705(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_1080(__a: *mut SnapshotScopeId, __b: *mut SnapshotScopeId) { iter_swap_e705(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_798d(__a: *mut Tagged_Object, __b: *mut Tagged_Object) { iter_swap_6752(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_0d4b(__a: *mut Tagged_Object, __b: *mut Tagged_Object) { iter_swap_6752(__a, __b); }

    // next
    #[inline]
    pub unsafe fn next_Value_ptr(p1: *mut Value, __last: *mut Value) -> *mut Value { __last }

    #[inline]
    pub unsafe fn next_CopyableAny_ptr(p1: *mut CopyableAny, __last: *mut CopyableAny) -> *mut CopyableAny { __last }

    #[inline]
    pub unsafe fn next_DictionaryEntry_string_ptr(
        p1: *mut DictionaryEntry_string,
        __last: *mut DictionaryEntry_string,
    ) -> *mut DictionaryEntry_string {
        __last
    }

    #[inline]
    pub unsafe fn next_DictionaryEntry_vector_i32_ptr(
        p1: *mut DictionaryEntry_vector_i32,
        __last: *mut DictionaryEntry_vector_i32,
    ) -> *mut DictionaryEntry_vector_i32 {
        __last
    }

    #[inline]
    pub unsafe fn next_DictionaryEntry_vector_u8_ptr(
        p1: *mut DictionaryEntry_vector_u8,
        __last: *mut DictionaryEntry_vector_u8,
    ) -> *mut DictionaryEntry_vector_u8 {
        __last
    }

    #[inline]
    pub unsafe fn next_DictionaryEntry_vector_u16_ptr(
        p1: *mut DictionaryEntry_vector_u16,
        __last: *mut DictionaryEntry_vector_u16,
    ) -> *mut DictionaryEntry_vector_u16 {
        __last
    }

    #[inline]
    pub unsafe fn next_StateTransition_ptr(
        p1: *mut RegexpDFA_State_StateTransition,
        __last: *mut RegexpDFA_State_StateTransition,
    ) -> *mut RegexpDFA_State_StateTransition {
        __last
    }

    #[inline]
    pub unsafe fn next_IndexValue_ptr(
        p1: *mut SparseArray_i32_IndexValue,
        __last: *mut SparseArray_i32_IndexValue,
    ) -> *mut SparseArray_i32_IndexValue {
        __last
    }

    #[inline]
    pub unsafe fn next_2768(
        p1: __tree_const_iterator_usize_1501,
        __last: __tree_const_iterator_usize_1501,
    ) -> __tree_const_iterator_usize_1501 {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_Input_ptr(
        p1: __wrap_iter_Input_ptr,
        __last: __wrap_iter_Input_ptr,
    ) -> __wrap_iter_Input_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_i32_ptr(
        p1: __wrap_iter_i32_ptr,
        __last: __wrap_iter_i32_ptr,
    ) -> __wrap_iter_i32_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_pair_usize_i32_ptr(
        p1: __wrap_iter_pair_usize_i32_ptr,
        __last: __wrap_iter_pair_usize_i32_ptr,
    ) -> __wrap_iter_pair_usize_i32_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_AllocatedOperand_ptr(
        p1: __wrap_iter_AllocatedOperand_ptr,
        __last: __wrap_iter_AllocatedOperand_ptr,
    ) -> __wrap_iter_AllocatedOperand_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_pair_string_Regexp_ptr_ptr(
        p1: *mut pair_string_Regexp_ptr,
        __last: *mut pair_string_Regexp_ptr,
    ) -> *mut pair_string_Regexp_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_SourceModuleSpec_ptr(
        p1: *mut SourceModuleSpec,
        __last: *mut SourceModuleSpec,
    ) -> *mut SourceModuleSpec {
        __last
    }

    #[inline]
    pub unsafe fn next_NonTrivial_i32_ptr(p1: *mut NonTrivial_i32, __last: *mut NonTrivial_i32) -> *mut NonTrivial_i32 {
        __last
    }

    #[inline]
    pub unsafe fn next_SnapshotScopeId_ptr(
        p1: *mut SnapshotScopeId,
        __last: *mut SnapshotScopeId,
    ) -> *mut SnapshotScopeId {
        __last
    }

    #[inline]
    pub unsafe fn next_Tagged_Object_ptr(p1: *mut Tagged_Object, __last: *mut Tagged_Object) -> *mut Tagged_Object {
        __last
    }

    #[inline]
    pub unsafe fn next_Module_ptr(p1: *mut Module, __last: *mut Module) -> *mut Module { __last }

    #[inline]
    pub unsafe fn next_RecursionGroup_ptr(p1: *mut RecursionGroup, __last: *mut RecursionGroup) -> *mut RecursionGroup {
        __last
    }

    #[inline]
    pub unsafe fn next_SubType_ptr(p1: *mut SubType, __last: *mut SubType) -> *mut SubType { __last }

    #[inline]
    pub unsafe fn next_35f9(__it: __wrap_iter_pair_usize_i32_ptr, __n: isize) -> __wrap_iter_pair_usize_i32_ptr {
        next___wrap_iter_pair_usize_i32_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn __advance_to___wrap_iter_const_i32_ptr(
        __first: *mut __wrap_iter_const_i32_ptr,
        __last: __wrap_iter_const_i32_ptr,
    ) {
        *__first = __last;
    }

    #[inline]
    pub unsafe fn __advance_to___wrap_iter_const_u8_ptr(
        __first: *mut __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
    ) {
        *__first = __last;
    }

    #[inline]
    pub unsafe fn __advance_to___wrap_iter_const_u16_ptr(
        __first: *mut __Cr___wrap_iter_const_u16_ptr_b8fd7,
        __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    ) {
        *__first = __last;
    }

    #[inline]
    pub unsafe fn __advance_to___wrap_iter_u8_ptr(__first: *mut __wrap_iter_u8_ptr, __last: __wrap_iter_u8_ptr) {
        *__first = __last;
    }

    // advance with sentinel, a la std::ranges::advance
    #[inline]
    pub unsafe fn __advance_to_c954(
        __iter: *mut __tree_const_iterator_usize_1501,
        __count: isize,
        __sentinel: *const __tree_const_iterator_usize_1501,
    ) -> isize {
        Self::__advance_to_96cb(__iter, __count, __sentinel, rt::zeroed!(bidirectional_iterator_tag))
    }

    // advance with sentinel, a la std::ranges::advance -- BidirectionalIterator specialization
    #[inline]
    pub unsafe fn __advance_to_96cb(
        __iter: *mut __tree_const_iterator_usize_1501,
        mut __count: isize,
        __sentinel: *const __tree_const_iterator_usize_1501,
        p4: bidirectional_iterator_tag,
    ) -> isize {
        let mut dist: isize = 0;
        if __count >= 0 {
            while dist < __count && op_ne___tree_const_iterator_usize_1501_ref(*__iter, *__sentinel) {
                __tree_const_iterator_usize_1501::op_inc(__iter);
                dist = dist.wrapping_add(1);
            }
        } else {
            __count = __count.wrapping_neg();
            while dist < __count && op_ne___tree_const_iterator_usize_1501_ref(*__iter, *__sentinel) {
                __tree_const_iterator_usize_1501::op_dec(__iter);
                dist = dist.wrapping_add(1);
            }
        }
        __count.wrapping_sub(dist)
    }
}
