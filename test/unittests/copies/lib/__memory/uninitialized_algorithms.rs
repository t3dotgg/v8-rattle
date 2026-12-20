// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::cppgc::persistent::{BasicPersistent, BasicPersistent_GCed_240_StrongPersistentPolicy};
use crate::include::v8_object::Object;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result_5f26};
use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_T_T_35_4158b, __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter, __wrap_iter_const_DictionaryEntry_string_ptr};
use crate::lib::__memory::allocator::{
    allocator, allocator_375c, allocator_3db1, allocator_75ea, allocator_77ff, allocator_AnyInvocable_fn,
    allocator_DictionaryEntry_string, allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr_ref,
    allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_ce71,
    allocator_optional_ASTNode, allocator_pair_vector_i32_vector_i32, allocator_string_view, allocator_tuple_string,
    allocator_tuple_tuple_CopyableAny,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_00ca, allocator_traits_a3f5, allocator_traits_allocator_Matcher_Node_ptr,
    allocator_traits_allocator_TracedReference_Object, allocator_traits_allocator_tuple_CopyableAny,
    allocator_traits_allocator_tuple_list_CopyableAny, allocator_traits_b670, allocator_traits_f702,
    allocator_traits_ff4b,
};
use crate::lib::__memory::destroy::{
    __Cr___allocator_destroy_T_T_T_48_1470d, __Cr___allocator_destroy_T_T_T_48_79ddb,
    __Cr___allocator_destroy_T_T_T_48_db011,
};
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_00c8, _AllocatorDestroyRangeReverse_05d1, _AllocatorDestroyRangeReverse_0863,
    _AllocatorDestroyRangeReverse_0e41, _AllocatorDestroyRangeReverse_0efc, _AllocatorDestroyRangeReverse_13d7,
    _AllocatorDestroyRangeReverse_1653, _AllocatorDestroyRangeReverse_1715, _AllocatorDestroyRangeReverse_1794,
    _AllocatorDestroyRangeReverse_1cd5, _AllocatorDestroyRangeReverse_2159, _AllocatorDestroyRangeReverse_2329,
    _AllocatorDestroyRangeReverse_23b1, _AllocatorDestroyRangeReverse_2d4f, _AllocatorDestroyRangeReverse_2f12,
    _AllocatorDestroyRangeReverse_340c, _AllocatorDestroyRangeReverse_3c3c, _AllocatorDestroyRangeReverse_40e2,
    _AllocatorDestroyRangeReverse_4c28, _AllocatorDestroyRangeReverse_4c2f, _AllocatorDestroyRangeReverse_4cb2,
    _AllocatorDestroyRangeReverse_4f51, _AllocatorDestroyRangeReverse_4fa2, _AllocatorDestroyRangeReverse_5183,
    _AllocatorDestroyRangeReverse_51b3, _AllocatorDestroyRangeReverse_5313, _AllocatorDestroyRangeReverse_5553,
    _AllocatorDestroyRangeReverse_5eb5, _AllocatorDestroyRangeReverse_5f20, _AllocatorDestroyRangeReverse_620e,
    _AllocatorDestroyRangeReverse_6314, _AllocatorDestroyRangeReverse_64bd, _AllocatorDestroyRangeReverse_68ab,
    _AllocatorDestroyRangeReverse_69c6, _AllocatorDestroyRangeReverse_6cb2, _AllocatorDestroyRangeReverse_7005,
    _AllocatorDestroyRangeReverse_770f, _AllocatorDestroyRangeReverse_786a, _AllocatorDestroyRangeReverse_7b51,
    _AllocatorDestroyRangeReverse_7c13, _AllocatorDestroyRangeReverse_7eda, _AllocatorDestroyRangeReverse_8061,
    _AllocatorDestroyRangeReverse_8081, _AllocatorDestroyRangeReverse_812b, _AllocatorDestroyRangeReverse_8258,
    _AllocatorDestroyRangeReverse_83f7, _AllocatorDestroyRangeReverse_89c1, _AllocatorDestroyRangeReverse_8b8b,
    _AllocatorDestroyRangeReverse_8c1b, _AllocatorDestroyRangeReverse_906e, _AllocatorDestroyRangeReverse_918c,
    _AllocatorDestroyRangeReverse_9195, _AllocatorDestroyRangeReverse_9335, _AllocatorDestroyRangeReverse_9776,
    _AllocatorDestroyRangeReverse_9b48, _AllocatorDestroyRangeReverse_9b64, _AllocatorDestroyRangeReverse_a8a8,
    _AllocatorDestroyRangeReverse_ab69, _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr,
    _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr, _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr,
    _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr,
    _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr, _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr,
    _AllocatorDestroyRangeReverse_allocator_State_State_ptr,
    _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr,
    _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr, _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr,
    _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr, _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr,
    _AllocatorDestroyRangeReverse_b003, _AllocatorDestroyRangeReverse_b2e8, _AllocatorDestroyRangeReverse_b95e,
    _AllocatorDestroyRangeReverse_bc38, _AllocatorDestroyRangeReverse_beaa, _AllocatorDestroyRangeReverse_c3e3,
    _AllocatorDestroyRangeReverse_c61f, _AllocatorDestroyRangeReverse_ce5a, _AllocatorDestroyRangeReverse_cf76,
    _AllocatorDestroyRangeReverse_d6ec, _AllocatorDestroyRangeReverse_d8c1, _AllocatorDestroyRangeReverse_d958,
    _AllocatorDestroyRangeReverse_d96f, _AllocatorDestroyRangeReverse_dbe7, _AllocatorDestroyRangeReverse_dc4d,
    _AllocatorDestroyRangeReverse_ded5, _AllocatorDestroyRangeReverse_e8bc, _AllocatorDestroyRangeReverse_e991,
    _AllocatorDestroyRangeReverse_ee22, _AllocatorDestroyRangeReverse_f755, _AllocatorDestroyRangeReverse_fe70,
    __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_5322c,
    __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c,
    __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122,
    __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212,
    __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a,
    __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_94e95, __always_false, __uninitialized_copy_Lambda,
    __uninitialized_copy_NonTrivial_i32_53ae_Lambda, __uninitialized_default_construct_Lambda,
    __uninitialized_fill_Lambda, __uninitialized_move_Lambda, uninitialized_move_Lambda,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i32;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ASTNode_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_91e41, __Cr___exception_guard_noexceptions_Lambda_c63b4,
    __Cr___exception_guard_noexceptions_Lambda_dad5b, __Cr___exception_guard_noexceptions_Lambda_f0dca,
    __Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions,
};
use crate::lib::__utility::pair::{pair, pair_3bd7};
use crate::lib::__vector::vector::{vector_JsType, vector_i32, vector_string};
use crate::lib::json::value::Value;
use crate::lib::list::{
    list_6dd3, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_i32,
    list_tuple_string_CopyableAny,
};
use crate::lib::map::map_i32_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_5bd2, tuple_7018, tuple_8356, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny,
    tuple_CopyableAny_aefe, tuple_b38f, tuple_c20e, tuple_d73d, tuple_fff1, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_string_CopyableAny, tuple_string_string,
    tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;
use crate::test_::common::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_impl_allocator_path_cdf6;
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
use crate::test_::unittests::copies::lib::__algorithm::unwrap_range::__unwrap_range_c56b;
use crate::test_::unittests::copies::lib::__memory::destroy::{
    __allocator_destroy_0621, __allocator_destroy_218d, __allocator_destroy_282a, __allocator_destroy_28e6,
    __allocator_destroy_2ae5, __allocator_destroy_331a, __allocator_destroy_34ea, __allocator_destroy_402a,
    __allocator_destroy_445a, __allocator_destroy_4717, __allocator_destroy_4752, __allocator_destroy_4c3a,
    __allocator_destroy_5363, __allocator_destroy_5605, __allocator_destroy_567b, __allocator_destroy_56bc,
    __allocator_destroy_6746, __allocator_destroy_6b44, __allocator_destroy_6cbb, __allocator_destroy_705c,
    __allocator_destroy_7b4e, __allocator_destroy_7d10, __allocator_destroy_7f15, __allocator_destroy_826d,
    __allocator_destroy_8423, __allocator_destroy_8f32, __allocator_destroy_9197, __allocator_destroy_952f,
    __allocator_destroy_99fb, __allocator_destroy_a0b9, __allocator_destroy_a406, __allocator_destroy_ab88,
    __allocator_destroy_afe2, __allocator_destroy_allocator_Block_a3e7, __allocator_destroy_allocator_Entry_33f0,
    __allocator_destroy_allocator_Frame_54a7, __allocator_destroy_allocator_Input_6796,
    __allocator_destroy_allocator_Module_f3a3, __allocator_destroy_allocator_State_0ee6,
    __allocator_destroy_allocator_Value_b26d, __allocator_destroy_b03f, __allocator_destroy_b563,
    __allocator_destroy_b602, __allocator_destroy_c459, __allocator_destroy_c466, __allocator_destroy_c506,
    __allocator_destroy_c5da, __allocator_destroy_c6fb, __allocator_destroy_d0a5, __allocator_destroy_d11d,
    __allocator_destroy_d79f, __allocator_destroy_d95d, __allocator_destroy_da52, __allocator_destroy_dbab,
    __allocator_destroy_e2c1, __allocator_destroy_e7c2, __allocator_destroy_ea80, __allocator_destroy_ed87,
    __allocator_destroy_f48b, __allocator_destroy_f6e9, __allocator_destroy_fcda, __allocator_destroy_fe3c,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotSourceScopeData, VariableDefinition};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_DictionaryEntry_string,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, raw_hash_set_2a54_iterator, raw_hash_set_939e_iterator,
    raw_hash_set_FlatHashSetPolicy_u32_iterator, raw_hash_set_FlatHashSetPolicy_u8_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, Matcher_f37d, Matcher_string_ref,
};
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::parse::Frame;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;

// uninitialized_copy

#[inline]
pub unsafe fn __uninitialized_copy_NonTrivial_i32_53ae(
    mut __ifirst: __wrap_iter<*const NonTrivial_i32>,
    __ilast: __wrap_iter<*const NonTrivial_i32>,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_copying: __always_false,
) -> __in_out_result_5f26 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_copy_NonTrivial_i32_53ae_Lambda>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_copy_NonTrivial_i32_53ae_Lambda>(
        &raw mut guard,
        __uninitialized_copy_NonTrivial_i32_53ae_Lambda {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while !__Cr_op_eq_T_T_1f82b::<NonTrivial_i32>(__ifirst, __ilast)
        && !__stop_copying.call::<NonTrivial_i32>(&raw mut idx)
    {
        rt::new_at(idx, NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(__ifirst.op_deref()));
        __wrap_iter::<*const NonTrivial_i32>::__Cr_op_inc_9f5ff(&raw mut __ifirst);
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_copy_NonTrivial_i32_53ae_Lambda>::__complete(&raw mut guard);
    __in_out_result_5f26 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_copy_NonTrivial_i32_cb05(
    mut __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_copying: __always_false,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_f0dca);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_copy_Lambda<NonTrivial_i32, *mut NonTrivial_i32>>(
        &raw mut guard,
        __uninitialized_copy_Lambda::<NonTrivial_i32, *mut NonTrivial_i32> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_copying.call::<NonTrivial_i32>(&raw mut idx) {
        rt::new_at(idx, NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(__ifirst));
        __ifirst = __ifirst.add(1);
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_f0dca::__complete(&raw mut guard);
    __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> { __in_: __ifirst, __out_: idx }
}

pub unsafe fn uninitialized_copy_d539(
    __ifirst: __wrap_iter<*const NonTrivial_i32>,
    __ilast: __wrap_iter<*const NonTrivial_i32>,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let result = __uninitialized_copy_NonTrivial_i32_53ae(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

pub unsafe fn uninitialized_copy_c1fb(
    __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let result = __uninitialized_copy_NonTrivial_i32_cb05(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false));
    result.__out_
}

// uninitialized_fill

#[inline]
pub unsafe fn __uninitialized_fill_NonTrivial_i32_d4ce(
    mut __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __x: *const NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let mut idx = __first;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_fill_Lambda<NonTrivial_i32>>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_fill_Lambda<NonTrivial_i32>>(
        &raw mut guard,
        __uninitialized_fill_Lambda::<NonTrivial_i32> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(__x));
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_fill_Lambda<NonTrivial_i32>>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn uninitialized_fill_2e3e(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __x: *const NonTrivial_i32,
) {
    __uninitialized_fill_NonTrivial_i32_d4ce(__first, __last, __x);
}

// uninitialized_default_construct

#[inline]
pub unsafe fn __uninitialized_default_construct_eed9(
    mut __first: *mut ImplicitLifetimeNonTrivialConstructor,
    __last: *mut ImplicitLifetimeNonTrivialConstructor,
) -> *mut ImplicitLifetimeNonTrivialConstructor {
    let mut idx = __first;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<__uninitialized_default_construct_Lambda<ImplicitLifetimeNonTrivialConstructor>>
    );
    __Cr___make_exception_guard_T_135_366b1::<
        __uninitialized_default_construct_Lambda<ImplicitLifetimeNonTrivialConstructor>,
    >(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<ImplicitLifetimeNonTrivialConstructor> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while idx != __last {
        rt::new_at(idx, ImplicitLifetimeNonTrivialConstructor::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_default_construct_Lambda<ImplicitLifetimeNonTrivialConstructor>>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_NonTrivial_i32_b774(
    mut __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let mut idx = __first;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_default_construct_Lambda<NonTrivial_i32>>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<NonTrivial_i32>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<NonTrivial_i32> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, NonTrivial_i32::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_default_construct_Lambda<NonTrivial_i32>>::__complete(
        &raw mut guard,
    );
    idx
}

#[inline]
pub unsafe fn uninitialized_default_construct_9030(
    __first: *mut ImplicitLifetimeNonTrivialConstructor,
    __last: *mut ImplicitLifetimeNonTrivialConstructor,
) {
    __uninitialized_default_construct_eed9(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_NonTrivial_i32_ptr(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
) {
    __uninitialized_default_construct_NonTrivial_i32_b774(__first, __last);
}

// uninitialized_move

#[inline]
pub unsafe fn __uninitialized_move_unique_ptr_i32_d71b(
    mut __ifirst: *mut unique_ptr_i32,
    __ilast: *mut unique_ptr_i32,
    mut __ofirst: *mut unique_ptr_i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Lambda<*mut unique_ptr_i32, *mut unique_ptr_i32>,
) -> __in_out_result<*mut unique_ptr_i32, *mut unique_ptr_i32> {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_91e41);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_move_Lambda<unique_ptr_i32, *mut unique_ptr_i32>>(
        &raw mut guard,
        __uninitialized_move_Lambda::<unique_ptr_i32, *mut unique_ptr_i32> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_moving.call::<unique_ptr_i32>(&raw mut idx) {
        rt::new_at(
            idx,
            unique_ptr_i32::new(uninitialized_move_Lambda::<*mut unique_ptr_i32, *mut unique_ptr_i32>::call(
                &raw const __iter_move,
                __ifirst,
            )),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_91e41::__complete(&raw mut guard);
    __in_out_result::<*mut unique_ptr_i32, *mut unique_ptr_i32> { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_NonTrivial_i32_573f(
    mut __ifirst: *const NonTrivial_i32,
    __ilast: *const NonTrivial_i32,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Lambda<*const NonTrivial_i32, *mut NonTrivial_i32>,
) -> __in_out_result<*const NonTrivial_i32, *mut NonTrivial_i32> {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_dad5b);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_move_Lambda<NonTrivial_i32, *const NonTrivial_i32>>(
        &raw mut guard,
        __uninitialized_move_Lambda::<NonTrivial_i32, *const NonTrivial_i32> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_moving.call::<NonTrivial_i32>(&raw mut idx) {
        rt::new_at(
            idx,
            NonTrivial_i32::local_new_NonTrivial_i32_ref_4ea5f(uninitialized_move_Lambda::<
                *const NonTrivial_i32,
                *mut NonTrivial_i32,
            >::call(&raw const __iter_move, __ifirst)),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_dad5b::__complete(&raw mut guard);
    __in_out_result::<*const NonTrivial_i32, *mut NonTrivial_i32> { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_NonTrivial_i32_c92f(
    mut __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    mut __ofirst: *mut NonTrivial_i32,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Lambda<*mut NonTrivial_i32, *mut NonTrivial_i32>,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_c63b4);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_move_Lambda<NonTrivial_i32, *mut NonTrivial_i32>>(
        &raw mut guard,
        __uninitialized_move_Lambda::<NonTrivial_i32, *mut NonTrivial_i32> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_moving.call::<NonTrivial_i32>(&raw mut idx) {
        rt::new_at(
            idx,
            NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(uninitialized_move_Lambda::<
                *mut NonTrivial_i32,
                *mut NonTrivial_i32,
            >::call(&raw const __iter_move, __ifirst)),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_c63b4::__complete(&raw mut guard);
    __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn uninitialized_move_0e3d(
    __ifirst: *const NonTrivial_i32,
    __ilast: *const NonTrivial_i32,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let iter_move = uninitialized_move_Lambda::<*const NonTrivial_i32, *mut NonTrivial_i32> {
        _empty: 0,
        _of: std::marker::PhantomData,
    };
    let result =
        __uninitialized_move_NonTrivial_i32_573f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_b6d6(
    __ifirst: *mut unique_ptr_i32,
    __ilast: *mut unique_ptr_i32,
    __ofirst: *mut unique_ptr_i32,
) -> *mut unique_ptr_i32 {
    let iter_move = uninitialized_move_Lambda::<*mut unique_ptr_i32, *mut unique_ptr_i32> {
        _empty: 0,
        _of: std::marker::PhantomData,
    };
    let result =
        __uninitialized_move_unique_ptr_i32_d71b(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_f2a0(
    __ifirst: *mut NonTrivial_i32,
    __ilast: *mut NonTrivial_i32,
    __ofirst: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    let iter_move = uninitialized_move_Lambda::<*mut NonTrivial_i32, *mut NonTrivial_i32> {
        _empty: 0,
        _of: std::marker::PhantomData,
    };
    let result =
        __uninitialized_move_NonTrivial_i32_c92f(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d947 {
    pub __alloc_: *mut allocator<variant_37e9>,
    pub __first_: *mut *mut variant_37e9,
    pub __last_: *mut *mut variant_37e9,
}

impl _AllocatorDestroyRangeReverse_d947 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator<variant_37e9>,
        __first: *mut *mut variant_37e9,
        __last: *mut *mut variant_37e9,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Value_839c(
    __alloc: *mut allocator<Value>,
    mut __first1: *const Value,
    __last1: *const Value,
    mut __first2: *mut Value,
) -> *mut Value {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Value_Value_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Value_Value_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<Value>>::construct_Value_Value_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Value_Value_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a9f9(
    __alloc: *mut allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
    mut __first1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212>
    );
    __Cr___make_exception_guard_T_135_366b1::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212>(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>>::__Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_a01dd(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4d212>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_96c8(
    __alloc: *mut allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
    mut __first1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a>
    );
    __Cr___make_exception_guard_T_135_366b1::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a>(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>>::__Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_17f9f(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_f780a>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_226e(
    __alloc: *mut allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
    mut __first1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c>
    );
    __Cr___make_exception_guard_T_135_366b1::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c>(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>>::__Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_bcfaf(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_46c5c>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f5f3(
    __alloc: *mut allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
    mut __first1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    mut __first2: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122>
    );
    __Cr___make_exception_guard_T_135_366b1::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122>(
        &raw mut guard,
        __Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>>::__Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_f32f3(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_TestCase_TestCase_ptr_4a122>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i8_9c60(
    __alloc: *mut allocator<i8>,
    mut __first1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    mut __first2: *mut i8,
) -> *mut i8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_i8_i8_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_i8_i8_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i8_i8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<u8>, u8>(
        &raw const __first1,
        &raw const __last1,
    ) {
        let a_2 = __first2;
        let p_3 =
            raw_hash_set_FlatHashSetPolicy_u8_iterator::container_internal_op_deref_const_e3293(&raw const __first1);
        allocator_traits::<allocator<i8>>::construct_i8_u8_ref_0(*__alloc, a_2, *p_3);
        raw_hash_set_FlatHashSetPolicy_u8_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_i8_i8_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0db0(
    __alloc: *mut allocator<CopyableAny>,
    mut __first1: *const CopyableAny,
    __last1: *const CopyableAny,
    mut __first2: *mut CopyableAny,
) -> *mut CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_812b>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_812b>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_812b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<CopyableAny>>::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_4cfc7(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_812b>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4128(
    __alloc: *mut allocator_DictionaryEntry_string,
    mut __first1: raw_hash_set_2a54_iterator,
    __last1: raw_hash_set_2a54_iterator,
    mut __first2: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d96f>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d96f>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d96f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
        FlatHashSetPolicy_DictionaryEntry_string,
        DictionaryEntry<basic_string<i8>>,
    >(&raw const __first1, &raw const __last1)
    {
        let a_2 = __first2;
        let a_3 = raw_hash_set_2a54_iterator::container_internal_op_deref_const_e3293(&raw const __first1);
        allocator_traits::<allocator_DictionaryEntry_string>::construct_b5e4(*__alloc, a_2, a_3);
        raw_hash_set_2a54_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d96f>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d13e(
    __alloc: *mut allocator_DictionaryEntry_string,
    mut __first1: *const DictionaryEntry<basic_string<i8>>,
    __last1: *const DictionaryEntry<basic_string<i8>>,
    mut __first2: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d96f>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d96f>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d96f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator_DictionaryEntry_string>::construct_b5e4(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d96f>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bdd1(
    __alloc: *mut allocator<DictionaryEntry<vector_JsType>>,
    mut __first1: raw_hash_set_939e_iterator,
    __last1: raw_hash_set_939e_iterator,
    mut __first2: *mut DictionaryEntry<vector_JsType>,
) -> *mut DictionaryEntry<vector_JsType> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_3c3c>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_3c3c>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3c3c::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
        FlatHashSetPolicy<DictionaryEntry<vector_JsType>>,
        DictionaryEntry<vector_JsType>,
    >(&raw const __first1, &raw const __last1)
    {
        let a_2 = __first2;
        let a_3 = raw_hash_set_939e_iterator::container_internal_op_deref_const_e3293(&raw const __first1);
        allocator_traits_a3f5::construct_371e(*__alloc, a_2, a_3);
        raw_hash_set_939e_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_3c3c>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0bf1(
    __alloc: *mut allocator<DictionaryEntry<vector_JsType>>,
    mut __first1: *const DictionaryEntry<vector_JsType>,
    __last1: *const DictionaryEntry<vector_JsType>,
    mut __first2: *mut DictionaryEntry<vector_JsType>,
) -> *mut DictionaryEntry<vector_JsType> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_3c3c>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_3c3c>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3c3c::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_a3f5::construct_371e(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_3c3c>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_41a5(
    __alloc: *mut allocator<RegexpDFA_State_StateTransition>,
    mut __first1: *const RegexpDFA_State_StateTransition,
    __last1: *const RegexpDFA_State_StateTransition,
    mut __first2: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8258>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8258>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8258::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::construct_StateTransition_1593(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8258>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_State_0d71(
    __alloc: *mut allocator<RegexpDFA_State>,
    mut __first1: *const RegexpDFA_State,
    __last1: *const RegexpDFA_State,
    mut __first2: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_State_State_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_State_State_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_State_State_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<RegexpDFA_State>>::construct_State_State_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_State_State_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8f0f(
    __alloc: *mut allocator<ASTNode>,
    mut __first1: *const ASTNode,
    __last1: *const ASTNode,
    mut __first2: *mut ASTNode,
) -> *mut ASTNode {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<ASTNode>>::construct_ASTNode_ASTNode_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c217(
    __alloc: *mut allocator<IRObject>,
    mut __first1: *const IRObject,
    __last1: *const IRObject,
    mut __first2: *mut IRObject,
) -> *mut IRObject {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<IRObject>>::__Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_09b2e(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_9639(
    __alloc: *mut allocator<i32>,
    mut __first1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<u32>, u32>(
        &raw const __first1,
        &raw const __last1,
    ) {
        let a_2 = __first2;
        let p_3 =
            raw_hash_set_FlatHashSetPolicy_u32_iterator::container_internal_op_deref_const_e3293(&raw const __first1);
        allocator_traits::<allocator<i32>>::construct_allocator_i32_ref(*__alloc, a_2, *p_3);
        raw_hash_set_FlatHashSetPolicy_u32_iterator::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_e6b1(
    __alloc: *mut allocator<i32>,
    mut __first1: SparseBitVector_Iterator_,
    __last1: SparseBitVector_Iterator_,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1.op_ne(__last1) {
        allocator_traits::<allocator<i32>>::__Cr_construct_T_T_T_361_17111::<allocator<i32>, i32>(
            *__alloc,
            __first2,
            __first1.op_deref(),
        );
        SparseBitVector_Iterator_::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e5fd(
    __alloc: *mut allocator<list_CopyableAny>,
    mut __first1: *const list_CopyableAny,
    __last1: *const list_CopyableAny,
    mut __first2: *mut list_CopyableAny,
) -> *mut list_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4c28>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4c28>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4c28::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<list_CopyableAny>>::construct_list_CopyableAny_6ecf(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4c28>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7e59(
    __alloc: *mut allocator<list_ElementOfImplCorpusType>,
    mut __first1: *const list_ElementOfImplCorpusType,
    __last1: *const list_ElementOfImplCorpusType,
    mut __first2: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_83f7>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_83f7>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_83f7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<list_ElementOfImplCorpusType>>::construct_e448(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_83f7>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_34b3(
    __alloc: *mut allocator<list_i32>,
    mut __first1: *const list_i32,
    __last1: *const list_i32,
    mut __first2: *mut list_i32,
) -> *mut list_i32 {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<list_i32>>::construct_list_i32_list_i32_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_list_i32_list_i32_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b28e(
    __alloc: *mut allocator<list_6dd3>,
    mut __first1: *const list_6dd3,
    __last1: *const list_6dd3,
    mut __first2: *mut list_6dd3,
) -> *mut list_6dd3 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ab69>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ab69>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_ab69::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<list_6dd3>>::construct_71f6(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ab69>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7c3a(
    __alloc: *mut allocator<list_tuple_string_CopyableAny>,
    mut __first1: *const list_tuple_string_CopyableAny,
    __last1: *const list_tuple_string_CopyableAny,
    mut __first2: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b2e8>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b2e8>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b2e8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<list_tuple_string_CopyableAny>>::construct_b2ec(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b2e8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_690f(
    __alloc: *mut allocator<list_c7b7>,
    mut __first1: *const list_c7b7,
    __last1: *const list_c7b7,
    mut __first2: *mut list_c7b7,
) -> *mut list_c7b7 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_0863>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_0863>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0863::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<list_c7b7>>::construct_f593(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_0863>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ec9b(
    __alloc: *mut allocator<list_24c3>,
    mut __first1: *const list_24c3,
    __last1: *const list_24c3,
    mut __first2: *mut list_24c3,
) -> *mut list_24c3 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_bc38>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_bc38>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_bc38::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<list_24c3>>::construct_cb08(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_bc38>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c35e(
    __alloc: *mut allocator_pair_vector_i32_vector_i32,
    mut __first1: *const pair<vector_i32, vector_i32>,
    __last1: *const pair<vector_i32, vector_i32>,
    mut __first2: *mut pair<vector_i32, vector_i32>,
) -> *mut pair<vector_i32, vector_i32> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7005>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7005>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7005::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator_pair_vector_i32_vector_i32>::construct_c6c1(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7005>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2599(
    __alloc: *mut allocator<pair_3bd7>,
    mut __first1: *const pair_3bd7,
    __last1: *const pair_3bd7,
    mut __first2: *mut pair_3bd7,
) -> *mut pair_3bd7 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e991>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e991>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e991::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<pair_3bd7>>::construct_1e9c(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e991>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_107f(
    __alloc: *mut allocator_string_view,
    mut __first1: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    __last1: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    mut __first2: *mut basic_string_view<i8, char_traits_i8>,
) -> *mut basic_string_view<i8, char_traits_i8> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_23b1>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_23b1>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_23b1::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator_string_view>::construct_string_view_raw_view_ref_0(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_23b1>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f522(
    __alloc: *mut allocator<tuple_CopyableAny_7dda>,
    mut __first1: *const tuple_CopyableAny_7dda,
    __last1: *const tuple_CopyableAny_7dda,
    mut __first2: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_89c1>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_89c1>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_89c1::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_CopyableAny_7dda>>::construct_fd2b(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_89c1>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4e7c(
    __alloc: *mut allocator<tuple_CopyableAny_aefe>,
    mut __first1: *const tuple_CopyableAny_aefe,
    __last1: *const tuple_CopyableAny_aefe,
    mut __first2: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_f755>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_f755>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_f755::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_CopyableAny_aefe>>::construct_06de(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_f755>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_fe52(
    __alloc: *mut allocator<tuple_CopyableAny_CopyableAny>,
    mut __first1: *const tuple_CopyableAny_CopyableAny,
    __last1: *const tuple_CopyableAny_CopyableAny,
    mut __first2: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_620e>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_620e>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_620e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::construct_d7bd(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_620e>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7dac(
    __alloc: *mut allocator<__Cr_tuple_39ed7<CopyableAny>>,
    mut __first1: *const __Cr_tuple_39ed7<CopyableAny>,
    __last1: *const __Cr_tuple_39ed7<CopyableAny>,
    mut __first2: *mut __Cr_tuple_39ed7<CopyableAny>,
) -> *mut __Cr_tuple_39ed7<CopyableAny> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_c61f>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_c61f>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_c61f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_CopyableAny::construct_76cd(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_c61f>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f283(
    __alloc: *mut allocator<tuple_b38f>,
    mut __first1: *const tuple_b38f,
    __last1: *const tuple_b38f,
    mut __first2: *mut tuple_b38f,
) -> *mut tuple_b38f {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ce5a>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ce5a>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_ce5a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_b38f>>::construct_716b(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ce5a>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4954(
    __alloc: *mut allocator<tuple_1705>,
    mut __first1: *const tuple_1705,
    __last1: *const tuple_1705,
    mut __first2: *mut tuple_1705,
) -> *mut tuple_1705 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7eda>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7eda>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7eda::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_1705>>::construct_dadf(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7eda>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8c2c(
    __alloc: *mut allocator<tuple_c20e>,
    mut __first1: *const tuple_c20e,
    __last1: *const tuple_c20e,
    mut __first2: *mut tuple_c20e,
) -> *mut tuple_c20e {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8b8b>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8b8b>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8b8b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_c20e>>::construct_0676(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8b8b>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_76de(
    __alloc: *mut allocator<tuple_5abf>,
    mut __first1: *const tuple_5abf,
    __last1: *const tuple_5abf,
    mut __first2: *mut tuple_5abf,
) -> *mut tuple_5abf {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_51b3>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_51b3>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_51b3::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_5abf>>::construct_351a(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_51b3>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9fe1(
    __alloc: *mut allocator<tuple_8723>,
    mut __first1: *const tuple_8723,
    __last1: *const tuple_8723,
    mut __first2: *mut tuple_8723,
) -> *mut tuple_8723 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5553>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5553>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_5553::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_8723>>::construct_00d0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5553>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_64d8(
    __alloc: *mut allocator<tuple_292b>,
    mut __first1: *const tuple_292b,
    __last1: *const tuple_292b,
    mut __first2: *mut tuple_292b,
) -> *mut tuple_292b {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_dc4d>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_dc4d>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_dc4d::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_292b>>::construct_dbc5(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_dc4d>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_eb59(
    __alloc: *mut allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
    mut __first1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    __last1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    mut __first2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9776>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9776>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9776::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::construct_ba98(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9776>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d296(
    __alloc: *mut allocator<tuple_i32_i32_vector_u8_bool>,
    mut __first1: *const tuple_i32_i32_vector_u8_bool,
    __last1: *const tuple_i32_i32_vector_u8_bool,
    mut __first2: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9b48>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9b48>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9b48::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_i32_i32_vector_u8_bool>>::construct_bdc1(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9b48>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_641d(
    __alloc: *mut allocator<tuple_i32_i32_vector_u8>,
    mut __first1: *const tuple_i32_i32_vector_u8,
    __last1: *const tuple_i32_i32_vector_u8,
    mut __first2: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_64bd>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_64bd>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_64bd::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_i32_i32_vector_u8>>::construct_8d88(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_64bd>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1c5d(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
    mut __first1: *const __Cr_tuple_39ed7<list_CopyableAny>,
    __last1: *const __Cr_tuple_39ed7<list_CopyableAny>,
    mut __first2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7c13>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7c13>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7c13::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_tuple_list_CopyableAny::construct_1c55(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7c13>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5879(
    __alloc: *mut allocator<tuple_list_i32_list_i32>,
    mut __first1: *const tuple_list_i32_list_i32,
    __last1: *const tuple_list_i32_list_i32,
    mut __first2: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2f12>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2f12>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2f12::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_list_i32_list_i32>>::construct_5f79(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2f12>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ef55(
    __alloc: *mut allocator<tuple_fff1>,
    mut __first1: *const tuple_fff1,
    __last1: *const tuple_fff1,
    mut __first2: *mut tuple_fff1,
) -> *mut tuple_fff1 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8081>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8081>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8081::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_fff1>>::construct_835a(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8081>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d550(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    mut __first1: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __last1: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    mut __first2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_13d7>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_13d7>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_13d7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_00ca::construct_7f51(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_13d7>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_76fe(
    __alloc: *mut allocator<tuple_4b37>,
    mut __first1: *const tuple_4b37,
    __last1: *const tuple_4b37,
    mut __first2: *mut tuple_4b37,
) -> *mut tuple_4b37 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b003>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b003>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_b003::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_4b37>>::construct_ee7e(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b003>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_451f(
    __alloc: *mut allocator<tuple_7018>,
    mut __first1: *const tuple_7018,
    __last1: *const tuple_7018,
    mut __first2: *mut tuple_7018,
) -> *mut tuple_7018 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9335>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9335>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9335::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_7018>>::construct_600d(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9335>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6d0b(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_c801>>,
    mut __first1: *const __Cr_tuple_39ed7<list_c801>,
    __last1: *const __Cr_tuple_39ed7<list_c801>,
    mut __first2: *mut __Cr_tuple_39ed7<list_c801>,
) -> *mut __Cr_tuple_39ed7<list_c801> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2d4f>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2d4f>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2d4f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_b670::construct_cbbc(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2d4f>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d2bc(
    __alloc: *mut allocator<tuple_5bd2>,
    mut __first1: *const tuple_5bd2,
    __last1: *const tuple_5bd2,
    mut __first2: *mut tuple_5bd2,
) -> *mut tuple_5bd2 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_beaa>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_beaa>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_beaa::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_5bd2>>::__Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_64803(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_beaa>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_54d6(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_24c3>>,
    mut __first1: *const __Cr_tuple_39ed7<list_24c3>,
    __last1: *const __Cr_tuple_39ed7<list_24c3>,
    mut __first2: *mut __Cr_tuple_39ed7<list_24c3>,
) -> *mut __Cr_tuple_39ed7<list_24c3> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e8bc>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e8bc>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e8bc::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_ff4b::construct_0b1d(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e8bc>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_cd3b(
    __alloc: *mut allocator<tuple_string_CopyableAny>,
    mut __first1: *const tuple_string_CopyableAny,
    __last1: *const tuple_string_CopyableAny,
    mut __first2: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4c2f>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4c2f>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4c2f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_string_CopyableAny>>::__Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_8adb3(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4c2f>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_77f2(
    __alloc: *mut allocator<tuple_string_string>,
    mut __first1: *const tuple_string_string,
    __last1: *const tuple_string_string,
    mut __first2: *mut tuple_string_string,
) -> *mut tuple_string_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d8c1>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d8c1>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d8c1::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_string_string>>::construct_cd9a(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d8c1>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8e43(
    __alloc: *mut allocator_tuple_string,
    mut __first1: *const __Cr_tuple_39ed7<basic_string<i8>>,
    __last1: *const __Cr_tuple_39ed7<basic_string<i8>>,
    mut __first2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_906e>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_906e>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_906e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator_tuple_string>::construct_tuple_string_tuple_string_ref_0(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_906e>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b4dc(
    __alloc: *mut allocator<tuple_8356>,
    mut __first1: *const tuple_8356,
    __last1: *const tuple_8356,
    mut __first2: *mut tuple_8356,
) -> *mut tuple_8356 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1cd5>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1cd5>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1cd5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_8356>>::construct_1705(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1cd5>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d041(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    mut __first1: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __last1: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    mut __first2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1794>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1794>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1794::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator_tuple_tuple_CopyableAny>::construct_2368(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1794>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ca9c(
    __alloc: *mut allocator<__Cr_tuple_39ed7<tuple_fff1>>,
    mut __first1: *const __Cr_tuple_39ed7<tuple_fff1>,
    __last1: *const __Cr_tuple_39ed7<tuple_fff1>,
    mut __first2: *mut __Cr_tuple_39ed7<tuple_fff1>,
) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8c1b>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8c1b>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8c1b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_f702::construct_e241(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8c1b>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_783f(
    __alloc: *mut allocator<tuple_d73d>,
    mut __first1: *const tuple_d73d,
    __last1: *const tuple_d73d,
    mut __first2: *mut tuple_d73d,
) -> *mut tuple_d73d {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_00c8>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_00c8>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_00c8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_d73d>>::__Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_a1261(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_00c8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c1e9(
    __alloc: *mut allocator<tuple_vector_i32_i32>,
    mut __first1: *const tuple_vector_i32_i32,
    __last1: *const tuple_vector_i32_i32,
    mut __first2: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d6ec>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d6ec>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d6ec::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<tuple_vector_i32_i32>>::construct_7829(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d6ec>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_67a5(
    __alloc: *mut allocator<variant_CopyableAny_dc04>,
    mut __first1: *const variant_CopyableAny_dc04,
    __last1: *const variant_CopyableAny_dc04,
    mut __first2: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_c3e3>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_c3e3>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_c3e3::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<variant_CopyableAny_dc04>>::construct_fb1c(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_c3e3>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3fbf(
    __alloc: *mut allocator<variant_CopyableAny_f486>,
    mut __first1: *const variant_CopyableAny_f486,
    __last1: *const variant_CopyableAny_f486,
    mut __first2: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_68ab>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_68ab>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_68ab::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<variant_CopyableAny_f486>>::construct_abcb(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_68ab>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0f34(
    __alloc: *mut allocator<variant_d3fa>,
    mut __first1: *const variant_d3fa,
    __last1: *const variant_d3fa,
    mut __first2: *mut variant_d3fa,
) -> *mut variant_d3fa {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2329>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2329>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2329::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<variant_d3fa>>::construct_7c17(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2329>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_3305(
    __alloc: *mut allocator<variant_e1d0>,
    mut __first1: *const variant_e1d0,
    __last1: *const variant_e1d0,
    mut __first2: *mut variant_e1d0,
) -> *mut variant_e1d0 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4fa2>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4fa2>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4fa2::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<variant_e1d0>>::construct_a138(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4fa2>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_18ae(
    __alloc: *mut allocator<variant_00fe>,
    mut __first1: *const variant_00fe,
    __last1: *const variant_00fe,
    mut __first2: *mut variant_00fe,
) -> *mut variant_00fe {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_6314>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_6314>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_6314::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<variant_00fe>>::construct_f252(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_6314>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_dde1(
    __alloc: *mut allocator<variant_37e9>,
    mut __first1: *const variant_37e9,
    __last1: *const variant_37e9,
    mut __first2: *mut variant_37e9,
) -> *mut variant_37e9 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d947>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d947>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d947::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<variant_37e9>>::__Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_9f0d5(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d947>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_14e9(
    __alloc: *mut allocator<vector_string>,
    mut __first1: *const vector_string,
    __last1: *const vector_string,
    mut __first2: *mut vector_string,
) -> *mut vector_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1653>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1653>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_1653::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<vector_string>>::construct_vector_string_8655(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1653>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_00a2(
    __alloc: *mut allocator<Matcher<*mut Node>>,
    mut __first1: *const Matcher<*mut Node>,
    __last1: *const Matcher<*mut Node>,
    mut __first2: *mut Matcher<*mut Node>,
) -> *mut Matcher<*mut Node> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_770f>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_770f>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_770f::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_cd36(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_770f>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d9e5(
    __alloc: *mut allocator<BreakHandler_BreakPoint>,
    mut __first1: *const BreakHandler_BreakPoint,
    __last1: *const BreakHandler_BreakPoint,
    mut __first2: *mut BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9195>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9195>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9195::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<BreakHandler_BreakPoint>>::construct_BreakPoint_BreakPoint_ref_0(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9195>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4f42(
    __alloc: *mut allocator<CollectValuesBreakHandler_BreakpointValues>,
    mut __first1: *const CollectValuesBreakHandler_BreakpointValues,
    __last1: *const CollectValuesBreakHandler_BreakpointValues,
    mut __first2: *mut CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_cf76>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_cf76>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_cf76::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<CollectValuesBreakHandler_BreakpointValues>>::construct_BreakpointValues_dde4(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_cf76>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_844f(
    __alloc: *mut allocator<DebugSideTableEntry>,
    mut __first1: *const DebugSideTableEntry,
    __last1: *const DebugSideTableEntry,
    mut __first2: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5eb5>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5eb5>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_5eb5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<DebugSideTableEntry>>::construct_e883(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5eb5>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6b04(
    __alloc: *mut allocator<RecursionGroup>,
    mut __first1: *const RecursionGroup,
    __last1: *const RecursionGroup,
    mut __first2: *mut RecursionGroup,
) -> *mut RecursionGroup {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8061>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8061>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8061::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<RecursionGroup>>::construct_RecursionGroup_7f18(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8061>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_be26(
    __alloc: *mut allocator<SubType>,
    mut __first1: *const SubType,
    __last1: *const SubType,
    mut __first2: *mut SubType,
) -> *mut SubType {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<SubType>>::construct_SubType_SubType_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Value_a8a2(
    __alloc: *mut allocator<Value>,
    __first1: *const Value,
    __last1: *const Value,
    __first2: *mut Value,
) -> *mut Value {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const Value>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Value_839c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Value>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<Value>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_10cf(
    __alloc: *mut allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
    __first1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<
        *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a9f9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2378(
    __alloc: *mut allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
    __first1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<
        *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_96c8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_dea6(
    __alloc: *mut allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
    __first1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<
        *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_226e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_67f7(
    __alloc: *mut allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
    __first1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __last1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __first2: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<
        *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f5f3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i8_570f(
    __alloc: *mut allocator<i8>,
    __first1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    __first2: *mut i8,
) -> *mut i8 {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8a49b::<raw_hash_set_FlatHashSetPolicy_u8_iterator>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i8_9c60(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut i8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<i8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_13f2(
    __alloc: *mut allocator<CopyableAny>,
    __first1: *const CopyableAny,
    __last1: *const CopyableAny,
    __first2: *mut CopyableAny,
) -> *mut CopyableAny {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const CopyableAny>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0db0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut CopyableAny>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<CopyableAny>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9e25(
    __alloc: *mut allocator<CopyableAny>,
    __first1: __wrap_iter<*const CopyableAny>,
    __last1: __wrap_iter<*const CopyableAny>,
    __first2: *mut CopyableAny,
) -> *mut CopyableAny {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const CopyableAny>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0db0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut CopyableAny>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<CopyableAny>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d5bf(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first1: raw_hash_set_2a54_iterator,
    __last1: raw_hash_set_2a54_iterator,
    __first2: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<raw_hash_set_2a54_iterator>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4128(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<basic_string<i8>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<basic_string<i8>>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_25bf(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first1: *const DictionaryEntry<basic_string<i8>>,
    __last1: *const DictionaryEntry<basic_string<i8>>,
    __first2: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const DictionaryEntry<basic_string<i8>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d13e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<basic_string<i8>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<basic_string<i8>>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8949(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first1: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last1: __wrap_iter_const_DictionaryEntry_string_ptr,
    __first2: *mut DictionaryEntry<basic_string<i8>>,
) -> *mut DictionaryEntry<basic_string<i8>> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_4158b::<*const DictionaryEntry<basic_string<i8>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d13e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<basic_string<i8>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<basic_string<i8>>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_514b(
    __alloc: *mut allocator<DictionaryEntry<vector_JsType>>,
    __first1: raw_hash_set_939e_iterator,
    __last1: raw_hash_set_939e_iterator,
    __first2: *mut DictionaryEntry<vector_JsType>,
) -> *mut DictionaryEntry<vector_JsType> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<raw_hash_set_939e_iterator>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bdd1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<vector_JsType>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<vector_JsType>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4466(
    __alloc: *mut allocator<DictionaryEntry<vector_JsType>>,
    __first1: *const DictionaryEntry<vector_JsType>,
    __last1: *const DictionaryEntry<vector_JsType>,
    __first2: *mut DictionaryEntry<vector_JsType>,
) -> *mut DictionaryEntry<vector_JsType> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const DictionaryEntry<vector_JsType>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0bf1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<vector_JsType>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<vector_JsType>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3e96(
    __alloc: *mut allocator<DictionaryEntry<vector_JsType>>,
    __first1: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    __last1: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    __first2: *mut DictionaryEntry<vector_JsType>,
) -> *mut DictionaryEntry<vector_JsType> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const DictionaryEntry<vector_JsType>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0bf1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<vector_JsType>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<vector_JsType>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c043(
    __alloc: *mut allocator<RegexpDFA_State_StateTransition>,
    __first1: *const RegexpDFA_State_StateTransition,
    __last1: *const RegexpDFA_State_StateTransition,
    __first2: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const RegexpDFA_State_StateTransition>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_41a5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut RegexpDFA_State_StateTransition>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<RegexpDFA_State_StateTransition>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_State_e853(
    __alloc: *mut allocator<RegexpDFA_State>,
    __first1: *const RegexpDFA_State,
    __last1: *const RegexpDFA_State,
    __first2: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const RegexpDFA_State>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_State_0d71(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut RegexpDFA_State>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<RegexpDFA_State>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8f49(
    __alloc: *mut allocator<ASTNode>,
    __first1: *const ASTNode,
    __last1: *const ASTNode,
    __first2: *mut ASTNode,
) -> *mut ASTNode {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const ASTNode>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8f0f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut ASTNode>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<ASTNode>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ee90(
    __alloc: *mut allocator<IRObject>,
    __first1: *const IRObject,
    __last1: *const IRObject,
    __first2: *mut IRObject,
) -> *mut IRObject {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const IRObject>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c217(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut IRObject>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<IRObject>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_852a(
    __alloc: *mut allocator<i32>,
    __first1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __last1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8a49b::<raw_hash_set_FlatHashSetPolicy_u32_iterator>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_9639(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<i32>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_9b69(
    __alloc: *mut allocator<i32>,
    __first1: SparseBitVector_Iterator_,
    __last1: SparseBitVector_Iterator_,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<SparseBitVector_Iterator_>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_e6b1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<i32>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_path_3898(
    __alloc: *mut allocator<path>,
    __first1: __wrap_iter<*const path>,
    __last1: __wrap_iter<*const path>,
    __first2: *mut path,
) -> *mut path {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const path>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_path_cdf6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut path>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<path>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0126(
    __alloc: *mut allocator<list_CopyableAny>,
    __first1: *const list_CopyableAny,
    __last1: *const list_CopyableAny,
    __first2: *mut list_CopyableAny,
) -> *mut list_CopyableAny {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const list_CopyableAny>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e5fd(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut list_CopyableAny>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<list_CopyableAny>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d8a9(
    __alloc: *mut allocator<list_ElementOfImplCorpusType>,
    __first1: *const list_ElementOfImplCorpusType,
    __last1: *const list_ElementOfImplCorpusType,
    __first2: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const list_ElementOfImplCorpusType>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7e59(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut list_ElementOfImplCorpusType>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<list_ElementOfImplCorpusType>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1697(
    __alloc: *mut allocator<list_i32>,
    __first1: *const list_i32,
    __last1: *const list_i32,
    __first2: *mut list_i32,
) -> *mut list_i32 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const list_i32>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_34b3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut list_i32>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<list_i32>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ebc5(
    __alloc: *mut allocator<list_6dd3>,
    __first1: *const list_6dd3,
    __last1: *const list_6dd3,
    __first2: *mut list_6dd3,
) -> *mut list_6dd3 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const list_6dd3>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b28e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut list_6dd3>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<list_6dd3>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6537(
    __alloc: *mut allocator<list_tuple_string_CopyableAny>,
    __first1: *const list_tuple_string_CopyableAny,
    __last1: *const list_tuple_string_CopyableAny,
    __first2: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const list_tuple_string_CopyableAny>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7c3a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut list_tuple_string_CopyableAny>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<list_tuple_string_CopyableAny>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f081(
    __alloc: *mut allocator<list_c7b7>,
    __first1: *const list_c7b7,
    __last1: *const list_c7b7,
    __first2: *mut list_c7b7,
) -> *mut list_c7b7 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const list_c7b7>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_690f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut list_c7b7>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<list_c7b7>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8d8e(
    __alloc: *mut allocator<list_24c3>,
    __first1: *const list_24c3,
    __last1: *const list_24c3,
    __first2: *mut list_24c3,
) -> *mut list_24c3 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const list_24c3>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ec9b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut list_24c3>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<list_24c3>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c2d9(
    __alloc: *mut allocator_pair_vector_i32_vector_i32,
    __first1: *const pair<vector_i32, vector_i32>,
    __last1: *const pair<vector_i32, vector_i32>,
    __first2: *mut pair<vector_i32, vector_i32>,
) -> *mut pair<vector_i32, vector_i32> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const pair<vector_i32, vector_i32>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c35e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<vector_i32, vector_i32>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair<vector_i32, vector_i32>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c5ff(
    __alloc: *mut allocator<pair_3bd7>,
    __first1: *const pair_3bd7,
    __last1: *const pair_3bd7,
    __first2: *mut pair_3bd7,
) -> *mut pair_3bd7 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const pair_3bd7>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2599(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_3bd7>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair_3bd7>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6166(
    __alloc: *mut allocator_string_view,
    __first1: __wrap_iter<
        *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    >,
    __last1: __wrap_iter<
        *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    >,
    __first2: *mut basic_string_view<i8, char_traits_i8>,
) -> *mut basic_string_view<i8, char_traits_i8> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<
        *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_107f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string_view<i8, char_traits_i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string_view<i8, char_traits_i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2d7d(
    __alloc: *mut allocator<tuple_CopyableAny_7dda>,
    __first1: *const tuple_CopyableAny_7dda,
    __last1: *const tuple_CopyableAny_7dda,
    __first2: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_CopyableAny_7dda>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f522(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_CopyableAny_7dda>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_CopyableAny_7dda>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ea13(
    __alloc: *mut allocator<tuple_CopyableAny_aefe>,
    __first1: *const tuple_CopyableAny_aefe,
    __last1: *const tuple_CopyableAny_aefe,
    __first2: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_CopyableAny_aefe>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4e7c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_CopyableAny_aefe>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_CopyableAny_aefe>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7539(
    __alloc: *mut allocator<tuple_CopyableAny_CopyableAny>,
    __first1: *const tuple_CopyableAny_CopyableAny,
    __last1: *const tuple_CopyableAny_CopyableAny,
    __first2: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_CopyableAny_CopyableAny>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_fe52(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_CopyableAny_CopyableAny>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_CopyableAny_CopyableAny>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0c96(
    __alloc: *mut allocator<__Cr_tuple_39ed7<CopyableAny>>,
    __first1: *const __Cr_tuple_39ed7<CopyableAny>,
    __last1: *const __Cr_tuple_39ed7<CopyableAny>,
    __first2: *mut __Cr_tuple_39ed7<CopyableAny>,
) -> *mut __Cr_tuple_39ed7<CopyableAny> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<CopyableAny>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7dac(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<CopyableAny>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<CopyableAny>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0d76(
    __alloc: *mut allocator<tuple_b38f>,
    __first1: *const tuple_b38f,
    __last1: *const tuple_b38f,
    __first2: *mut tuple_b38f,
) -> *mut tuple_b38f {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_b38f>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f283(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_b38f>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_b38f>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ced1(
    __alloc: *mut allocator<tuple_1705>,
    __first1: *const tuple_1705,
    __last1: *const tuple_1705,
    __first2: *mut tuple_1705,
) -> *mut tuple_1705 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_1705>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4954(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_1705>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_1705>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f124(
    __alloc: *mut allocator<tuple_c20e>,
    __first1: *const tuple_c20e,
    __last1: *const tuple_c20e,
    __first2: *mut tuple_c20e,
) -> *mut tuple_c20e {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_c20e>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8c2c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_c20e>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_c20e>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2759(
    __alloc: *mut allocator<tuple_5abf>,
    __first1: *const tuple_5abf,
    __last1: *const tuple_5abf,
    __first2: *mut tuple_5abf,
) -> *mut tuple_5abf {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_5abf>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_76de(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_5abf>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_5abf>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_da44(
    __alloc: *mut allocator<tuple_8723>,
    __first1: *const tuple_8723,
    __last1: *const tuple_8723,
    __first2: *mut tuple_8723,
) -> *mut tuple_8723 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_8723>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9fe1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_8723>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_8723>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5222(
    __alloc: *mut allocator<tuple_292b>,
    __first1: *const tuple_292b,
    __last1: *const tuple_292b,
    __first2: *mut tuple_292b,
) -> *mut tuple_292b {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_292b>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_64d8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_292b>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_292b>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_160f(
    __alloc: *mut allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
    __first1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    __last1: *const tuple_ASTNode_CopyableAny_CopyableAny,
    __first2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const tuple_ASTNode_CopyableAny_CopyableAny>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_eb59(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_ASTNode_CopyableAny_CopyableAny>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_ASTNode_CopyableAny_CopyableAny>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fbb3(
    __alloc: *mut allocator<tuple_i32_i32_vector_u8_bool>,
    __first1: *const tuple_i32_i32_vector_u8_bool,
    __last1: *const tuple_i32_i32_vector_u8_bool,
    __first2: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_i32_i32_vector_u8_bool>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d296(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_i32_i32_vector_u8_bool>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_i32_i32_vector_u8_bool>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_53ec(
    __alloc: *mut allocator<tuple_i32_i32_vector_u8>,
    __first1: *const tuple_i32_i32_vector_u8,
    __last1: *const tuple_i32_i32_vector_u8,
    __first2: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_i32_i32_vector_u8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_641d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_i32_i32_vector_u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_i32_i32_vector_u8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_c818(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
    __first1: *const __Cr_tuple_39ed7<list_CopyableAny>,
    __last1: *const __Cr_tuple_39ed7<list_CopyableAny>,
    __first2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<list_CopyableAny>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1c5d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<list_CopyableAny>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<list_CopyableAny>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6d2c(
    __alloc: *mut allocator<tuple_list_i32_list_i32>,
    __first1: *const tuple_list_i32_list_i32,
    __last1: *const tuple_list_i32_list_i32,
    __first2: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_list_i32_list_i32>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5879(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_list_i32_list_i32>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_list_i32_list_i32>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7670(
    __alloc: *mut allocator<tuple_fff1>,
    __first1: *const tuple_fff1,
    __last1: *const tuple_fff1,
    __first2: *mut tuple_fff1,
) -> *mut tuple_fff1 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_fff1>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ef55(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_fff1>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_fff1>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b663(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    __first1: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __last1: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __first2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d550(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6b51(
    __alloc: *mut allocator<tuple_4b37>,
    __first1: *const tuple_4b37,
    __last1: *const tuple_4b37,
    __first2: *mut tuple_4b37,
) -> *mut tuple_4b37 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_4b37>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_76fe(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_4b37>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_4b37>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3124(
    __alloc: *mut allocator<tuple_7018>,
    __first1: *const tuple_7018,
    __last1: *const tuple_7018,
    __first2: *mut tuple_7018,
) -> *mut tuple_7018 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_7018>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_451f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_7018>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_7018>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a114(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_c801>>,
    __first1: *const __Cr_tuple_39ed7<list_c801>,
    __last1: *const __Cr_tuple_39ed7<list_c801>,
    __first2: *mut __Cr_tuple_39ed7<list_c801>,
) -> *mut __Cr_tuple_39ed7<list_c801> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<list_c801>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6d0b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<list_c801>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<list_c801>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9420(
    __alloc: *mut allocator<tuple_5bd2>,
    __first1: *const tuple_5bd2,
    __last1: *const tuple_5bd2,
    __first2: *mut tuple_5bd2,
) -> *mut tuple_5bd2 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_5bd2>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d2bc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_5bd2>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_5bd2>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_824a(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_24c3>>,
    __first1: *const __Cr_tuple_39ed7<list_24c3>,
    __last1: *const __Cr_tuple_39ed7<list_24c3>,
    __first2: *mut __Cr_tuple_39ed7<list_24c3>,
) -> *mut __Cr_tuple_39ed7<list_24c3> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<list_24c3>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_54d6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<list_24c3>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<list_24c3>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0b99(
    __alloc: *mut allocator<tuple_string_CopyableAny>,
    __first1: *const tuple_string_CopyableAny,
    __last1: *const tuple_string_CopyableAny,
    __first2: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_string_CopyableAny>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_cd3b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_string_CopyableAny>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_string_CopyableAny>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_012a(
    __alloc: *mut allocator<tuple_string_string>,
    __first1: *const tuple_string_string,
    __last1: *const tuple_string_string,
    __first2: *mut tuple_string_string,
) -> *mut tuple_string_string {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_string_string>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_77f2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_string_string>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_string_string>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ed09(
    __alloc: *mut allocator_tuple_string,
    __first1: *const __Cr_tuple_39ed7<basic_string<i8>>,
    __last1: *const __Cr_tuple_39ed7<basic_string<i8>>,
    __first2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<basic_string<i8>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8e43(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<basic_string<i8>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<basic_string<i8>>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2036(
    __alloc: *mut allocator<tuple_8356>,
    __first1: *const tuple_8356,
    __last1: *const tuple_8356,
    __first2: *mut tuple_8356,
) -> *mut tuple_8356 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_8356>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b4dc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_8356>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_8356>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6b53(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    __first1: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __last1: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __first2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d041(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7c42(
    __alloc: *mut allocator<__Cr_tuple_39ed7<tuple_fff1>>,
    __first1: *const __Cr_tuple_39ed7<tuple_fff1>,
    __last1: *const __Cr_tuple_39ed7<tuple_fff1>,
    __first2: *mut __Cr_tuple_39ed7<tuple_fff1>,
) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const __Cr_tuple_39ed7<tuple_fff1>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ca9c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_tuple_39ed7<tuple_fff1>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_tuple_39ed7<tuple_fff1>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8843(
    __alloc: *mut allocator<tuple_d73d>,
    __first1: *const tuple_d73d,
    __last1: *const tuple_d73d,
    __first2: *mut tuple_d73d,
) -> *mut tuple_d73d {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_d73d>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_783f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_d73d>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_d73d>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6433(
    __alloc: *mut allocator<tuple_vector_i32_i32>,
    __first1: *const tuple_vector_i32_i32,
    __last1: *const tuple_vector_i32_i32,
    __first2: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const tuple_vector_i32_i32>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c1e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_vector_i32_i32>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<tuple_vector_i32_i32>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bf0f(
    __alloc: *mut allocator<variant_CopyableAny_dc04>,
    __first1: *const variant_CopyableAny_dc04,
    __last1: *const variant_CopyableAny_dc04,
    __first2: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const variant_CopyableAny_dc04>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_67a5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut variant_CopyableAny_dc04>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<variant_CopyableAny_dc04>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5425(
    __alloc: *mut allocator<variant_CopyableAny_f486>,
    __first1: *const variant_CopyableAny_f486,
    __last1: *const variant_CopyableAny_f486,
    __first2: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const variant_CopyableAny_f486>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3fbf(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut variant_CopyableAny_f486>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<variant_CopyableAny_f486>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0e16(
    __alloc: *mut allocator<variant_d3fa>,
    __first1: *const variant_d3fa,
    __last1: *const variant_d3fa,
    __first2: *mut variant_d3fa,
) -> *mut variant_d3fa {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const variant_d3fa>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0f34(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut variant_d3fa>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<variant_d3fa>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_48ec(
    __alloc: *mut allocator<variant_e1d0>,
    __first1: *const variant_e1d0,
    __last1: *const variant_e1d0,
    __first2: *mut variant_e1d0,
) -> *mut variant_e1d0 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const variant_e1d0>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_3305(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut variant_e1d0>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<variant_e1d0>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_2b64(
    __alloc: *mut allocator<variant_00fe>,
    __first1: *const variant_00fe,
    __last1: *const variant_00fe,
    __first2: *mut variant_00fe,
) -> *mut variant_00fe {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const variant_00fe>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_18ae(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut variant_00fe>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<variant_00fe>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6923(
    __alloc: *mut allocator<variant_37e9>,
    __first1: *const variant_37e9,
    __last1: *const variant_37e9,
    __first2: *mut variant_37e9,
) -> *mut variant_37e9 {
    let unwrapped_range = __unwrap_range_c56b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_dde1(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut variant_37e9>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<variant_37e9>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e004(
    __alloc: *mut allocator<vector_string>,
    __first1: *const vector_string,
    __last1: *const vector_string,
    __first2: *mut vector_string,
) -> *mut vector_string {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const vector_string>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_14e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut vector_string>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<vector_string>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4f41(
    __alloc: *mut allocator<Matcher<*mut Node>>,
    __first1: *const Matcher<*mut Node>,
    __last1: *const Matcher<*mut Node>,
    __first2: *mut Matcher<*mut Node>,
) -> *mut Matcher<*mut Node> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const Matcher<*mut Node>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_00a2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Matcher<*mut Node>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<Matcher<*mut Node>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0a47(
    __alloc: *mut allocator<BreakHandler_BreakPoint>,
    __first1: *const BreakHandler_BreakPoint,
    __last1: *const BreakHandler_BreakPoint,
    __first2: *mut BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const BreakHandler_BreakPoint>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d9e5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BreakHandler_BreakPoint>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<BreakHandler_BreakPoint>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1cf1(
    __alloc: *mut allocator<CollectValuesBreakHandler_BreakpointValues>,
    __first1: *const CollectValuesBreakHandler_BreakpointValues,
    __last1: *const CollectValuesBreakHandler_BreakpointValues,
    __first2: *mut CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const CollectValuesBreakHandler_BreakpointValues>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4f42(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut CollectValuesBreakHandler_BreakpointValues>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<CollectValuesBreakHandler_BreakpointValues>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f9c5(
    __alloc: *mut allocator<DebugSideTableEntry>,
    __first1: *const DebugSideTableEntry,
    __last1: *const DebugSideTableEntry,
    __first2: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const DebugSideTableEntry>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_844f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DebugSideTableEntry>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DebugSideTableEntry>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_25b8(
    __alloc: allocator<FieldType>,
    __first1: __wrap_iter<*const FieldType>,
    __last1: __wrap_iter<*const FieldType>,
    __first2: *mut FieldType,
) -> *mut FieldType {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const FieldType>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_94e95::<FieldType, 29>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut FieldType>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<FieldType>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3e8d(
    __alloc: *mut allocator<RecursionGroup>,
    __first1: *const RecursionGroup,
    __last1: *const RecursionGroup,
    __first2: *mut RecursionGroup,
) -> *mut RecursionGroup {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const RecursionGroup>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6b04(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut RecursionGroup>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<RecursionGroup>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_e5c6(
    __alloc: *mut allocator<SubType>,
    __first1: *const SubType,
    __last1: *const SubType,
    __first2: *mut SubType,
) -> *mut SubType {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const SubType>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_be26(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut SubType>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<SubType>(__first2, result)
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Value_Value_ptr(
    __alloc: *mut allocator<Value>,
    __first: *mut Value,
    __last: *mut Value,
    mut __result: *mut Value,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Value_Value_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Value_Value_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Value_Value_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Value>>::construct_Value_Value_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Value_Value_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Value_b26d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7a1b(
    __alloc: *mut allocator_AnyInvocable_fn,
    __first: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    __last: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    mut __result: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_69c6>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_69c6>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_69c6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_AnyInvocable_fn>::construct_AnyInvocable_fn_a905(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_69c6>::__complete(&raw mut guard);
        __allocator_destroy_fcda(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Block_Block_ptr(
    __alloc: *mut allocator<Block>,
    __first: *mut Block,
    __last: *mut Block,
    mut __result: *mut Block,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Block_Block_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Block_Block_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Block_Block_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Block>>::construct_Block_Block_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Block_Block_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Block_a3e7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e4a6(
    __alloc: *mut allocator_375c,
    __first: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    __last: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    mut __result: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7b51>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7b51>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7b51::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_375c>::construct_d289(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7b51>::__complete(&raw mut guard);
        __allocator_destroy_d95d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_072f(
    __alloc: *mut allocator_3db1,
    __first: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    __last: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    mut __result: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5f20>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5f20>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5f20::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_3db1>::construct_e732(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5f20>::__complete(&raw mut guard);
        __allocator_destroy_e7c2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fd6d(
    __alloc: *mut allocator<BasicMember_const_GCed_a77d>,
    __first: *mut BasicMember_const_GCed_a77d,
    __last: *mut BasicMember_const_GCed_a77d,
    mut __result: *mut BasicMember_const_GCed_a77d,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_dbe7>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_dbe7>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_dbe7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BasicMember_const_GCed_a77d>>::construct_e523(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_dbe7>::__complete(&raw mut guard);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ba30(
    __alloc: *mut allocator_ce71,
    __first: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
    __last: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
    mut __result: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4cb2>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4cb2>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4cb2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_ce71>::construct_628d(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4cb2>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_79ddb::<GCed>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2057(
    __alloc: *mut allocator_75ea,
    __first: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
    __last: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
    mut __result: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1715>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1715>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1715::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_75ea>::construct_e9b2(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1715>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_db011::<GCed>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1759(
    __alloc: *mut allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>,
    __first: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __last: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    mut __result: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ee22>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ee22>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ee22::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>>::construct_f9de(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ee22>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_79ddb::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>(
            __alloc, __first, __last,
        );
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6050(
    __alloc: *mut allocator_77ff,
    __first: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    __last: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    mut __result: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4f51>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4f51>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4f51::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_77ff>::construct_c79f(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4f51>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_79ddb::<EphemeronKey>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2a24(
    __alloc: *mut allocator<CopyableAny>,
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    mut __result: *mut CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_812b>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_812b>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_812b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<CopyableAny>>::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_7eac5(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_812b>::__complete(&raw mut guard);
        __allocator_destroy_2ae5(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d140(
    __alloc: *mut allocator_DictionaryEntry_string,
    __first: *mut DictionaryEntry<basic_string<i8>>,
    __last: *mut DictionaryEntry<basic_string<i8>>,
    mut __result: *mut DictionaryEntry<basic_string<i8>>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d96f>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d96f>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d96f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_DictionaryEntry_string>::construct_f609(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d96f>::__complete(&raw mut guard);
        __allocator_destroy_402a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cd25(
    __alloc: *mut allocator<FilePathAndData>,
    __first: *mut FilePathAndData,
    __last: *mut FilePathAndData,
    mut __result: *mut FilePathAndData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_40e2>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_40e2>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_40e2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<FilePathAndData>>::construct_FilePathAndData_50db(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_40e2>::__complete(&raw mut guard);
        __allocator_destroy_826d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Input_Input_ptr(
    __alloc: *mut allocator<FuzzTestFuzzerImpl_Input>,
    __first: *mut FuzzTestFuzzerImpl_Input,
    __last: *mut FuzzTestFuzzerImpl_Input,
    mut __result: *mut FuzzTestFuzzerImpl_Input,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Input_Input_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Input_Input_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Input_Input_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::construct_Input_Input_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Input_Input_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Input_6796(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6843(
    __alloc: *mut allocator<RegexpDFA_State_StateTransition>,
    __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    mut __result: *mut RegexpDFA_State_StateTransition,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8258>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8258>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8258::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::construct_StateTransition_65ad(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8258>::__complete(&raw mut guard);
        __allocator_destroy_f48b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_State_State_ptr(
    __alloc: *mut allocator<RegexpDFA_State>,
    __first: *mut RegexpDFA_State,
    __last: *mut RegexpDFA_State,
    mut __result: *mut RegexpDFA_State,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_State_State_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_State_State_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_State_State_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<RegexpDFA_State>>::construct_State_State_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_State_State_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_State_0ee6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_ASTNode_ASTNode_ptr(
    __alloc: *mut allocator<ASTNode>,
    __first: *mut ASTNode,
    __last: *mut ASTNode,
    mut __result: *mut ASTNode,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ASTNode>>::construct_ASTNode_ASTNode_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_ASTNode_ASTNode_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_4717(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_IRObject_IRObject_ptr(
    __alloc: *mut allocator<IRObject>,
    __first: *mut IRObject,
    __last: *mut IRObject,
    mut __result: *mut IRObject,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<IRObject>>::construct_IRObject_IRObject_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_IRObject_IRObject_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_7b4e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Frame_Frame_ptr(
    __alloc: *mut allocator<Frame>,
    __first: *mut Frame,
    __last: *mut Frame,
    mut __result: *mut Frame,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Frame>>::construct_Frame_Frame_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Frame_Frame_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Frame_54a7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
    __alloc: *mut allocator<PrefilterTree_Entry>,
    __first: *mut PrefilterTree_Entry,
    __last: *mut PrefilterTree_Entry,
    mut __result: *mut PrefilterTree_Entry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(
            __exception_guard_noexceptions<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_5322c>
        );
        __Cr___make_exception_guard_T_135_366b1::<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_5322c>(
            &raw mut guard,
            __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_5322c::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PrefilterTree_Entry>>::__Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_23816(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_5322c>::__complete(&raw mut guard);
        __allocator_destroy_allocator_Entry_33f0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ae26(
    __alloc: *mut allocator<list_CopyableAny>,
    __first: *mut list_CopyableAny,
    __last: *mut list_CopyableAny,
    mut __result: *mut list_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4c28>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4c28>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4c28::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<list_CopyableAny>>::__Cr_construct_T_T_T_361_71571(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4c28>::__complete(&raw mut guard);
        __allocator_destroy_7f15(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e208(
    __alloc: *mut allocator<list_6dd3>,
    __first: *mut list_6dd3,
    __last: *mut list_6dd3,
    mut __result: *mut list_6dd3,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ab69>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ab69>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ab69::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<list_6dd3>>::__Cr_construct_T_T_T_361_71571(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ab69>::__complete(&raw mut guard);
        __allocator_destroy_6b44(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_85c4(
    __alloc: *mut allocator<list_tuple_string_CopyableAny>,
    __first: *mut list_tuple_string_CopyableAny,
    __last: *mut list_tuple_string_CopyableAny,
    mut __result: *mut list_tuple_string_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b2e8>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b2e8>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b2e8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<list_tuple_string_CopyableAny>>::__Cr_construct_T_T_T_361_71571(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b2e8>::__complete(&raw mut guard);
        __allocator_destroy_d79f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0d5b(
    __alloc: *mut allocator<list_c7b7>,
    __first: *mut list_c7b7,
    __last: *mut list_c7b7,
    mut __result: *mut list_c7b7,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_0863>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_0863>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0863::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<list_c7b7>>::__Cr_construct_T_T_T_361_71571(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_0863>::__complete(&raw mut guard);
        __allocator_destroy_b03f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c27c(
    __alloc: *mut allocator<list_24c3>,
    __first: *mut list_24c3,
    __last: *mut list_24c3,
    mut __result: *mut list_24c3,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_bc38>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_bc38>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_bc38::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<list_24c3>>::construct_2a61(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_bc38>::__complete(&raw mut guard);
        __allocator_destroy_ed87(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f5ad(
    __alloc: *mut allocator<map_i32_i32>,
    __first: *mut map_i32_i32,
    __last: *mut map_i32_i32,
    mut __result: *mut map_i32_i32,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b95e>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b95e>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b95e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<map_i32_i32>>::construct_map_i32_i32_map_i32_i32_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b95e>::__complete(&raw mut guard);
        __allocator_destroy_6cbb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_82c8(
    __alloc: *mut allocator_optional_ASTNode,
    __first: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    __last: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    mut __result: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_a8a8>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_a8a8>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a8a8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_optional_ASTNode>::construct_optional_ASTNode_148b(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_a8a8>::__complete(&raw mut guard);
        __allocator_destroy_331a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_add2(
    __alloc: *mut allocator<tuple_CopyableAny_7dda>,
    __first: *mut tuple_CopyableAny_7dda,
    __last: *mut tuple_CopyableAny_7dda,
    mut __result: *mut tuple_CopyableAny_7dda,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_89c1>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_89c1>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_89c1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_CopyableAny_7dda>>::construct_6e28(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_89c1>::__complete(&raw mut guard);
        __allocator_destroy_b602(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_22b7(
    __alloc: *mut allocator<tuple_CopyableAny_aefe>,
    __first: *mut tuple_CopyableAny_aefe,
    __last: *mut tuple_CopyableAny_aefe,
    mut __result: *mut tuple_CopyableAny_aefe,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_f755>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_f755>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_f755::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_CopyableAny_aefe>>::construct_7fc9(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_f755>::__complete(&raw mut guard);
        __allocator_destroy_c6fb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_91fc(
    __alloc: *mut allocator<tuple_CopyableAny_CopyableAny>,
    __first: *mut tuple_CopyableAny_CopyableAny,
    __last: *mut tuple_CopyableAny_CopyableAny,
    mut __result: *mut tuple_CopyableAny_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_620e>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_620e>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_620e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::construct_584c(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_620e>::__complete(&raw mut guard);
        __allocator_destroy_8423(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3374(
    __alloc: *mut allocator<__Cr_tuple_39ed7<CopyableAny>>,
    __first: *mut __Cr_tuple_39ed7<CopyableAny>,
    __last: *mut __Cr_tuple_39ed7<CopyableAny>,
    mut __result: *mut __Cr_tuple_39ed7<CopyableAny>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_c61f>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_c61f>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c61f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_tuple_CopyableAny::construct_7c63(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_c61f>::__complete(&raw mut guard);
        __allocator_destroy_a406(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc2c(
    __alloc: *mut allocator<tuple_b38f>,
    __first: *mut tuple_b38f,
    __last: *mut tuple_b38f,
    mut __result: *mut tuple_b38f,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ce5a>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ce5a>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ce5a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_b38f>>::construct_5d11(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ce5a>::__complete(&raw mut guard);
        __allocator_destroy_e2c1(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0c79(
    __alloc: *mut allocator<tuple_1705>,
    __first: *mut tuple_1705,
    __last: *mut tuple_1705,
    mut __result: *mut tuple_1705,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7eda>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7eda>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7eda::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_1705>>::construct_ad11(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7eda>::__complete(&raw mut guard);
        __allocator_destroy_6746(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_40e9(
    __alloc: *mut allocator<tuple_c20e>,
    __first: *mut tuple_c20e,
    __last: *mut tuple_c20e,
    mut __result: *mut tuple_c20e,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8b8b>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8b8b>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8b8b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_c20e>>::construct_b9fd(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8b8b>::__complete(&raw mut guard);
        __allocator_destroy_4c3a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dfaa(
    __alloc: *mut allocator<tuple_5abf>,
    __first: *mut tuple_5abf,
    __last: *mut tuple_5abf,
    mut __result: *mut tuple_5abf,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_51b3>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_51b3>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_51b3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_5abf>>::construct_d008(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_51b3>::__complete(&raw mut guard);
        __allocator_destroy_a0b9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3a08(
    __alloc: *mut allocator<tuple_8723>,
    __first: *mut tuple_8723,
    __last: *mut tuple_8723,
    mut __result: *mut tuple_8723,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5553>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5553>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5553::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_8723>>::construct_02db(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5553>::__complete(&raw mut guard);
        __allocator_destroy_7d10(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_273f(
    __alloc: *mut allocator<tuple_292b>,
    __first: *mut tuple_292b,
    __last: *mut tuple_292b,
    mut __result: *mut tuple_292b,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_dc4d>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_dc4d>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_dc4d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_292b>>::construct_9777(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_dc4d>::__complete(&raw mut guard);
        __allocator_destroy_9197(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e529(
    __alloc: *mut allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
    __first: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __last: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    mut __result: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9776>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9776>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9776::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::construct_ddfa(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9776>::__complete(&raw mut guard);
        __allocator_destroy_4752(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ac21(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
    __first: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    __last: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    mut __result: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7c13>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7c13>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7c13::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_tuple_list_CopyableAny::__Cr_construct_T_T_T_361_41c51(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7c13>::__complete(&raw mut guard);
        __allocator_destroy_fe3c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_89ee(
    __alloc: *mut allocator<tuple_list_i32_list_i32>,
    __first: *mut tuple_list_i32_list_i32,
    __last: *mut tuple_list_i32_list_i32,
    mut __result: *mut tuple_list_i32_list_i32,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2f12>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2f12>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2f12::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_list_i32_list_i32>>::construct_9d9e(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2f12>::__complete(&raw mut guard);
        __allocator_destroy_34ea(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3d6b(
    __alloc: *mut allocator<tuple_fff1>,
    __first: *mut tuple_fff1,
    __last: *mut tuple_fff1,
    mut __result: *mut tuple_fff1,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8081>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8081>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8081::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_fff1>>::construct_7269(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8081>::__complete(&raw mut guard);
        __allocator_destroy_c5da(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7cf5(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    __first: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __last: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    mut __result: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_13d7>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_13d7>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_13d7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_00ca::__Cr_construct_T_T_T_361_41c51(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_13d7>::__complete(&raw mut guard);
        __allocator_destroy_705c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c3d5(
    __alloc: *mut allocator<tuple_4b37>,
    __first: *mut tuple_4b37,
    __last: *mut tuple_4b37,
    mut __result: *mut tuple_4b37,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b003>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b003>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b003::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_4b37>>::construct_3a1b(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b003>::__complete(&raw mut guard);
        __allocator_destroy_0621(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_60ff(
    __alloc: *mut allocator<tuple_7018>,
    __first: *mut tuple_7018,
    __last: *mut tuple_7018,
    mut __result: *mut tuple_7018,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9335>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9335>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9335::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_7018>>::construct_2385(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9335>::__complete(&raw mut guard);
        __allocator_destroy_d11d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_02b9(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_c801>>,
    __first: *mut __Cr_tuple_39ed7<list_c801>,
    __last: *mut __Cr_tuple_39ed7<list_c801>,
    mut __result: *mut __Cr_tuple_39ed7<list_c801>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2d4f>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2d4f>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2d4f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_b670::__Cr_construct_T_T_T_361_41c51(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2d4f>::__complete(&raw mut guard);
        __allocator_destroy_b563(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4245(
    __alloc: *mut allocator<tuple_5bd2>,
    __first: *mut tuple_5bd2,
    __last: *mut tuple_5bd2,
    mut __result: *mut tuple_5bd2,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_beaa>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_beaa>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_beaa::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_5bd2>>::__Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_4dbf1(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_beaa>::__complete(&raw mut guard);
        __allocator_destroy_99fb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_32c2(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_24c3>>,
    __first: *mut __Cr_tuple_39ed7<list_24c3>,
    __last: *mut __Cr_tuple_39ed7<list_24c3>,
    mut __result: *mut __Cr_tuple_39ed7<list_24c3>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e8bc>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e8bc>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e8bc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_ff4b::construct_70b4(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e8bc>::__complete(&raw mut guard);
        __allocator_destroy_afe2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e27d(
    __alloc: *mut allocator<tuple_string_CopyableAny>,
    __first: *mut tuple_string_CopyableAny,
    __last: *mut tuple_string_CopyableAny,
    mut __result: *mut tuple_string_CopyableAny,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4c2f>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4c2f>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4c2f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_string_CopyableAny>>::__Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_31c23(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4c2f>::__complete(&raw mut guard);
        __allocator_destroy_56bc(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6d65(
    __alloc: *mut allocator<tuple_8356>,
    __first: *mut tuple_8356,
    __last: *mut tuple_8356,
    mut __result: *mut tuple_8356,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1cd5>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1cd5>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1cd5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_8356>>::construct_2bb8(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1cd5>::__complete(&raw mut guard);
        __allocator_destroy_ab88(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_15ad(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    __first: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __last: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    mut __result: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1794>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1794>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1794::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_tuple_tuple_CopyableAny>::construct_717e(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1794>::__complete(&raw mut guard);
        __allocator_destroy_218d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f4ed(
    __alloc: *mut allocator<__Cr_tuple_39ed7<tuple_fff1>>,
    __first: *mut __Cr_tuple_39ed7<tuple_fff1>,
    __last: *mut __Cr_tuple_39ed7<tuple_fff1>,
    mut __result: *mut __Cr_tuple_39ed7<tuple_fff1>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8c1b>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8c1b>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8c1b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_f702::construct_d6af(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8c1b>::__complete(&raw mut guard);
        __allocator_destroy_da52(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ad02(
    __alloc: *mut allocator<tuple_d73d>,
    __first: *mut tuple_d73d,
    __last: *mut tuple_d73d,
    mut __result: *mut tuple_d73d,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_00c8>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_00c8>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_00c8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_d73d>>::__Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_163ab(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_00c8>::__complete(&raw mut guard);
        __allocator_destroy_c459(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c1d2(
    __alloc: *mut allocator<variant_CopyableAny_dc04>,
    __first: *mut variant_CopyableAny_dc04,
    __last: *mut variant_CopyableAny_dc04,
    mut __result: *mut variant_CopyableAny_dc04,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_c3e3>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_c3e3>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c3e3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<variant_CopyableAny_dc04>>::construct_cfb8(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_c3e3>::__complete(&raw mut guard);
        __allocator_destroy_dbab(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_03af(
    __alloc: *mut allocator<variant_CopyableAny_f486>,
    __first: *mut variant_CopyableAny_f486,
    __last: *mut variant_CopyableAny_f486,
    mut __result: *mut variant_CopyableAny_f486,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_68ab>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_68ab>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_68ab::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<variant_CopyableAny_f486>>::construct_1d6a(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_68ab>::__complete(&raw mut guard);
        __allocator_destroy_8f32(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4eea(
    __alloc: *mut allocator<variant_d3fa>,
    __first: *mut variant_d3fa,
    __last: *mut variant_d3fa,
    mut __result: *mut variant_d3fa,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2329>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2329>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2329::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<variant_d3fa>>::construct_d5f8(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2329>::__complete(&raw mut guard);
        __allocator_destroy_567b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0554(
    __alloc: *mut allocator<variant_e1d0>,
    __first: *mut variant_e1d0,
    __last: *mut variant_e1d0,
    mut __result: *mut variant_e1d0,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4fa2>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4fa2>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4fa2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<variant_e1d0>>::construct_a3a2(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4fa2>::__complete(&raw mut guard);
        __allocator_destroy_c506(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_97fb(
    __alloc: *mut allocator<variant_00fe>,
    __first: *mut variant_00fe,
    __last: *mut variant_00fe,
    mut __result: *mut variant_00fe,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_6314>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_6314>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6314::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<variant_00fe>>::construct_9bc9(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_6314>::__complete(&raw mut guard);
        __allocator_destroy_f6e9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e7d0(
    __alloc: *mut allocator<variant_37e9>,
    __first: *mut variant_37e9,
    __last: *mut variant_37e9,
    mut __result: *mut variant_37e9,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d947>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d947>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d947::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<variant_37e9>>::__Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_579bd(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d947>::__complete(&raw mut guard);
        __allocator_destroy_952f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b71a(
    __alloc: *mut allocator<Matcher_i32_ref>,
    __first: *mut Matcher_i32_ref,
    __last: *mut Matcher_i32_ref,
    mut __result: *mut Matcher_i32_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2159>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2159>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2159::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Matcher_i32_ref>>::construct_Matcher_i32_ref_953f(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2159>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher_i32_ref, *const i32>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6e7d(
    __alloc: *mut allocator<Matcher_f37d>,
    __first: *mut Matcher_f37d,
    __last: *mut Matcher_f37d,
    mut __result: *mut Matcher_f37d,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_786a>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_786a>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_786a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Matcher_f37d>>::construct_360c(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_786a>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher_f37d, *const pair<u32, i32>>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f92b(
    __alloc: *mut allocator<Matcher_string_ref>,
    __first: *mut Matcher_string_ref,
    __last: *mut Matcher_string_ref,
    mut __result: *mut Matcher_string_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_918c>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_918c>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_918c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Matcher_string_ref>>::construct_6d2c(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_918c>::__complete(&raw mut guard);
        __allocator_destroy_5363(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f0e8(
    __alloc: *mut allocator_Matcher_u8_ref,
    __first: *mut Matcher<*const u8, u8>,
    __last: *mut Matcher<*const u8, u8>,
    mut __result: *mut Matcher<*const u8, u8>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5313>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5313>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5313::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_Matcher_u8_ref>::construct_Matcher_u8_ref_Matcher_u8_ref_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5313>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher<*const u8, u8>, *const u8>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ea3f(
    __alloc: *mut allocator_Matcher_u32_ref,
    __first: *mut Matcher<*const u32, u32>,
    __last: *mut Matcher<*const u32, u32>,
    mut __result: *mut Matcher<*const u32, u32>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5183>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5183>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5183::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_Matcher_u32_ref>::construct_Matcher_u32_ref_f60e(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5183>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher<*const u32, u32>, *const u32>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_798e(
    __alloc: *mut allocator_Matcher_u16_ref,
    __first: *mut Matcher<*const u16, u16>,
    __last: *mut Matcher<*const u16, u16>,
    mut __result: *mut Matcher<*const u16, u16>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_0e41>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_0e41>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0e41::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_Matcher_u16_ref>::construct_Matcher_u16_ref_afae(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_0e41>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher<*const u16, u16>, *const u16>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_549d(
    __alloc: *mut allocator<Matcher_TryAbortResult_ref>,
    __first: *mut Matcher_TryAbortResult_ref,
    __last: *mut Matcher_TryAbortResult_ref,
    mut __result: *mut Matcher_TryAbortResult_ref,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_fe70>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_fe70>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fe70::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Matcher_TryAbortResult_ref>>::construct_12a5(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_fe70>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher_TryAbortResult_ref, *const TryAbortResult>(
            __alloc, __first, __last,
        );
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d7bd(
    __alloc: *mut allocator_Matcher_BasicBlock_ptr_ref,
    __first: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    __last: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    mut __result: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ded5>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ded5>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ded5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_Matcher_BasicBlock_ptr_ref>::construct_0774(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ded5>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<
            Matcher<*const *mut BasicBlock, *mut BasicBlock>,
            *const *mut BasicBlock,
        >(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6c1a(
    __alloc: *mut allocator<Matcher<*mut Node>>,
    __first: *mut Matcher<*mut Node>,
    __last: *mut Matcher<*mut Node>,
    mut __result: *mut Matcher<*mut Node>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_770f>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_770f>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_770f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_2f10(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_770f>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher<*mut Node>, *mut Node>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3db4(
    __alloc: *mut allocator_Matcher_Node_ptr_ref,
    __first: *mut Matcher<*const *mut Node, *mut Node>,
    __last: *mut Matcher<*const *mut Node, *mut Node>,
    mut __result: *mut Matcher<*const *mut Node, *mut Node>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_340c>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_340c>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_340c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_Matcher_Node_ptr_ref>::construct_bf79(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_340c>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_1470d::<Matcher<*const *mut Node, *mut Node>, *const *mut Node>(
            __alloc, __first, __last,
        );
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2b99(
    __alloc: *mut allocator<SourceModuleSpec>,
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    mut __result: *mut SourceModuleSpec,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_6cb2>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_6cb2>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6cb2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<SourceModuleSpec>>::construct_SourceModuleSpec_18b3(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_6cb2>::__complete(&raw mut guard);
        __allocator_destroy_5605(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3989(
    __alloc: *mut allocator<TracedReference<Object>>,
    __first: *mut TracedReference<Object>,
    __last: *mut TracedReference<Object>,
    mut __result: *mut TracedReference<Object>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_05d1>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_05d1>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_05d1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TracedReference_Object::construct_71d0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_05d1>::__complete(&raw mut guard);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_490c(
    __alloc: *mut allocator<SnapshotSourceScopeData>,
    __first: *mut SnapshotSourceScopeData,
    __last: *mut SnapshotSourceScopeData,
    mut __result: *mut SnapshotSourceScopeData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_0efc>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_0efc>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0efc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<SnapshotSourceScopeData>>::construct_786d(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_0efc>::__complete(&raw mut guard);
        __allocator_destroy_282a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_de1e(
    __alloc: *mut allocator<VariableDefinition>,
    __first: *mut VariableDefinition,
    __last: *mut VariableDefinition,
    mut __result: *mut VariableDefinition,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d958>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d958>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d958::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<VariableDefinition>>::construct_4598(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d958>::__complete(&raw mut guard);
        __allocator_destroy_445a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bf4a(
    __alloc: *mut allocator<GoldenCase>,
    __first: *mut GoldenCase,
    __last: *mut GoldenCase,
    mut __result: *mut GoldenCase,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9b64>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9b64>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9b64::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<GoldenCase>>::construct_GoldenCase_GoldenCase_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9b64>::__complete(&raw mut guard);
        __allocator_destroy_d0a5(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8b13(
    __alloc: *mut allocator<DebugSideTableEntry>,
    __first: *mut DebugSideTableEntry,
    __last: *mut DebugSideTableEntry,
    mut __result: *mut DebugSideTableEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5eb5>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5eb5>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5eb5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DebugSideTableEntry>>::construct_297d(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5eb5>::__complete(&raw mut guard);
        __allocator_destroy_ea80(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Module_Module_ptr(
    __alloc: *mut allocator<Module>,
    __first: *mut Module,
    __last: *mut Module,
    mut __result: *mut Module,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Module_Module_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Module_Module_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Module_Module_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Module>>::construct_Module_Module_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Module_Module_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Module_f3a3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_066a(
    __alloc: *mut allocator<RecursionGroup>,
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    mut __result: *mut RecursionGroup,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8061>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8061>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8061::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<RecursionGroup>>::construct_RecursionGroup_RecursionGroup_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8061>::__complete(&raw mut guard);
        __allocator_destroy_28e6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_SubType_SubType_ptr(
    __alloc: *mut allocator<SubType>,
    __first: *mut SubType,
    __last: *mut SubType,
    mut __result: *mut SubType,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<SubType>>::construct_SubType_SubType_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_SubType_SubType_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_c466(__alloc, __first, __last);
    }
}
