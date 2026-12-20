//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::lib::__memory::allocator::{
    allocator, allocator_375c, allocator_3db1, allocator_AnyInvocable_fn, allocator_tuple_CopyableAny_CopyableAny,
    allocator_tuple_tuple_CopyableAny,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_00ca, allocator_traits_allocator_DictionaryEntry_string,
    allocator_traits_allocator_optional_ASTNode, allocator_traits_allocator_tuple_CopyableAny,
    allocator_traits_allocator_tuple_list_CopyableAny, allocator_traits_b670, allocator_traits_f702,
    allocator_traits_ff4b,
};
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_66fe3;
use crate::lib::__memory::unique_ptr::unique_ptr_i32;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ASTNode_0};
use crate::lib::json::value::Value;
use crate::lib::list::{list_6dd3, list_CopyableAny, list_c7b7, list_c801, list_tuple_string_CopyableAny};
use crate::lib::map::map_i32_i32;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_5bd2, tuple_7018,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe,
    tuple_b38f, tuple_c20e, tuple_d73d, tuple_fff1, tuple_list_i32_list_i32, tuple_string_CopyableAny,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0,
};
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__memory::construct_at::__destroy_at_NonTrivial_i32;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::tuple::__tuple_impl_d752;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotSourceScopeData, VariableDefinition};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::re2::src::re2::parse::Frame;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;

#[inline]
pub unsafe fn __destroy_unique_ptr_i32_ptr(
    mut __first: *mut unique_ptr_i32,
    __last: *mut unique_ptr_i32,
) -> *mut unique_ptr_i32 {
    while __first != __last {
        __Cr___destroy_at_T_58_66fe3::<i32>(__first);
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __destroy_NonTrivial_i32_ptr(
    mut __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    while __first != __last {
        __destroy_at_NonTrivial_i32(__first);
        __first = __first.add(1);
    }
    __first
}

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_allocator_Value_b26d(
    __alloc: *mut allocator<Value>,
    mut __first: *mut Value,
    __last: *mut Value,
) {
    while __first != __last {
        allocator_traits::<allocator<Value>>::destroy_Value_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_fcda(
    __alloc: *mut allocator_AnyInvocable_fn,
    mut __first: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    __last: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
) {
    while __first != __last {
        allocator_traits::<allocator_AnyInvocable_fn>::destroy_AnyInvocable_fn_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Block_a3e7(
    __alloc: *mut allocator<Block>,
    mut __first: *mut Block,
    __last: *mut Block,
) {
    while __first != __last {
        allocator_traits::<allocator<Block>>::destroy_Block_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d95d(
    __alloc: *mut allocator_375c,
    mut __first: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    __last: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
) {
    while __first != __last {
        allocator_traits::<allocator_375c>::destroy_2e84(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e7c2(
    __alloc: *mut allocator_3db1,
    mut __first: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    __last: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
) {
    while __first != __last {
        allocator_traits::<allocator_3db1>::destroy_6d7d(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2ae5(
    __alloc: *mut allocator<CopyableAny>,
    mut __first: *mut CopyableAny,
    __last: *mut CopyableAny,
) {
    while __first != __last {
        allocator_traits::<allocator<CopyableAny>>::destroy_CopyableAny_ptr(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_402a(
    __alloc: *mut allocator<DictionaryEntry<string>>,
    mut __first: *mut DictionaryEntry<string>,
    __last: *mut DictionaryEntry<string>,
) {
    while __first != __last {
        allocator_traits_allocator_DictionaryEntry_string::destroy_DictionaryEntry_string_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_826d(
    __alloc: *mut allocator<FilePathAndData>,
    mut __first: *mut FilePathAndData,
    __last: *mut FilePathAndData,
) {
    while __first != __last {
        allocator_traits::<allocator<FilePathAndData>>::destroy_FilePathAndData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Input_6796(
    __alloc: *mut allocator<FuzzTestFuzzerImpl_Input>,
    mut __first: *mut FuzzTestFuzzerImpl_Input,
    __last: *mut FuzzTestFuzzerImpl_Input,
) {
    while __first != __last {
        allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::destroy_Input_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f48b(
    __alloc: *mut allocator<RegexpDFA_State_StateTransition>,
    mut __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
) {
    while __first != __last {
        allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::destroy_StateTransition_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_State_0ee6(
    __alloc: *mut allocator<RegexpDFA_State>,
    mut __first: *mut RegexpDFA_State,
    __last: *mut RegexpDFA_State,
) {
    while __first != __last {
        allocator_traits::<allocator<RegexpDFA_State>>::destroy_State_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4717(
    __alloc: *mut allocator<ASTNode>,
    mut __first: *mut ASTNode,
    __last: *mut ASTNode,
) {
    while __first != __last {
        allocator_traits::<allocator<ASTNode>>::destroy_ASTNode_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7b4e(
    __alloc: *mut allocator<IRObject>,
    mut __first: *mut IRObject,
    __last: *mut IRObject,
) {
    while __first != __last {
        allocator_traits::<allocator<IRObject>>::destroy_IRObject_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Frame_54a7(
    __alloc: *mut allocator<Frame>,
    mut __first: *mut Frame,
    __last: *mut Frame,
) {
    while __first != __last {
        allocator_traits::<allocator<Frame>>::destroy_Frame_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_33f0(
    __alloc: *mut allocator<PrefilterTree_Entry>,
    mut __first: *mut PrefilterTree_Entry,
    __last: *mut PrefilterTree_Entry,
) {
    while __first != __last {
        allocator_traits::<allocator<PrefilterTree_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_d2edb(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7f15(
    __alloc: *mut allocator<list_CopyableAny>,
    mut __first: *mut list_CopyableAny,
    __last: *mut list_CopyableAny,
) {
    while __first != __last {
        allocator_traits::<allocator<list_CopyableAny>>::destroy_list_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6b44(
    __alloc: *mut allocator<list_6dd3>,
    mut __first: *mut list_6dd3,
    __last: *mut list_6dd3,
) {
    while __first != __last {
        allocator_traits::<allocator<list_6dd3>>::destroy_0794(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d79f(
    __alloc: *mut allocator<list_tuple_string_CopyableAny>,
    mut __first: *mut list_tuple_string_CopyableAny,
    __last: *mut list_tuple_string_CopyableAny,
) {
    while __first != __last {
        allocator_traits::<allocator<list_tuple_string_CopyableAny>>::destroy_list_tuple_string_CopyableAny_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b03f(
    __alloc: *mut allocator<list_c7b7>,
    mut __first: *mut list_c7b7,
    __last: *mut list_c7b7,
) {
    while __first != __last {
        allocator_traits::<allocator<list_c7b7>>::destroy_cb63(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ed87(
    __alloc: *mut allocator<list_24c3>,
    mut __first: *mut list_24c3,
    __last: *mut list_24c3,
) {
    while __first != __last {
        allocator_traits::<allocator<list_24c3>>::destroy_e316(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6cbb(
    __alloc: *mut allocator<map_i32_i32>,
    mut __first: *mut map_i32_i32,
    __last: *mut map_i32_i32,
) {
    while __first != __last {
        allocator_traits::<allocator<map_i32_i32>>::destroy_map_i32_i32_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_331a(
    __alloc: *mut allocator<__Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>>,
    mut __first: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    __last: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
) {
    while __first != __last {
        allocator_traits_allocator_optional_ASTNode::destroy_optional_ASTNode_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b602(
    __alloc: *mut allocator<tuple_CopyableAny_7dda>,
    mut __first: *mut tuple_CopyableAny_7dda,
    __last: *mut tuple_CopyableAny_7dda,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_CopyableAny_7dda>>::destroy_6899(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c6fb(
    __alloc: *mut allocator<tuple_CopyableAny_aefe>,
    mut __first: *mut tuple_CopyableAny_aefe,
    __last: *mut tuple_CopyableAny_aefe,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_CopyableAny_aefe>>::destroy_eb58(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8423(
    __alloc: *mut allocator_tuple_CopyableAny_CopyableAny,
    mut __first: *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __last: *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
) {
    while __first != __last {
        allocator_traits::<allocator_tuple_CopyableAny_CopyableAny>::destroy_tuple_CopyableAny_CopyableAny_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a406(
    __alloc: *mut allocator<__Cr_tuple_39ed7<CopyableAny>>,
    mut __first: *mut __Cr_tuple_39ed7<CopyableAny>,
    __last: *mut __Cr_tuple_39ed7<CopyableAny>,
) {
    while __first != __last {
        allocator_traits_allocator_tuple_CopyableAny::destroy_tuple_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e2c1(
    __alloc: *mut allocator<tuple_b38f>,
    mut __first: *mut tuple_b38f,
    __last: *mut tuple_b38f,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_b38f>>::destroy_d465(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6746(
    __alloc: *mut allocator<tuple_1705>,
    mut __first: *mut tuple_1705,
    __last: *mut tuple_1705,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_1705>>::destroy_1121(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4c3a(
    __alloc: *mut allocator<tuple_c20e>,
    mut __first: *mut tuple_c20e,
    __last: *mut tuple_c20e,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_c20e>>::destroy_cda6(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a0b9(
    __alloc: *mut allocator<tuple_5abf>,
    mut __first: *mut tuple_5abf,
    __last: *mut tuple_5abf,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_5abf>>::destroy_5a77(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7d10(
    __alloc: *mut allocator<tuple_8723>,
    mut __first: *mut tuple_8723,
    __last: *mut tuple_8723,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_8723>>::destroy_fc4e(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9197(
    __alloc: *mut allocator<tuple_292b>,
    mut __first: *mut tuple_292b,
    __last: *mut tuple_292b,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_292b>>::destroy_baa0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4752(
    __alloc: *mut allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
    mut __first: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __last: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::destroy_a97c(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_fe3c(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
    mut __first: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    __last: *mut __Cr_tuple_39ed7<list_CopyableAny>,
) {
    while __first != __last {
        allocator_traits_allocator_tuple_list_CopyableAny::destroy_tuple_list_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_34ea(
    __alloc: *mut allocator<tuple_list_i32_list_i32>,
    mut __first: *mut tuple_list_i32_list_i32,
    __last: *mut tuple_list_i32_list_i32,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_list_i32_list_i32>>::destroy_tuple_list_i32_list_i32_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c5da(
    __alloc: *mut allocator<tuple_fff1>,
    mut __first: *mut tuple_fff1,
    __last: *mut tuple_fff1,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_fff1>>::destroy_6918(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_705c(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    mut __first: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __last: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) {
    while __first != __last {
        allocator_traits_00ca::destroy_08da(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0621(
    __alloc: *mut allocator<tuple_4b37>,
    mut __first: *mut tuple_4b37,
    __last: *mut tuple_4b37,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_4b37>>::destroy_ae6e(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d11d(
    __alloc: *mut allocator<tuple_7018>,
    mut __first: *mut tuple_7018,
    __last: *mut tuple_7018,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_7018>>::destroy_eb8f(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b563(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_c801>>,
    mut __first: *mut __Cr_tuple_39ed7<list_c801>,
    __last: *mut __Cr_tuple_39ed7<list_c801>,
) {
    while __first != __last {
        allocator_traits_b670::destroy_608e(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_99fb(
    __alloc: *mut allocator<tuple_5bd2>,
    mut __first: *mut tuple_5bd2,
    __last: *mut tuple_5bd2,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_5bd2>>::destroy_tuple_5bd2_ptr(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_afe2(
    __alloc: *mut allocator<__Cr_tuple_39ed7<list_24c3>>,
    mut __first: *mut __Cr_tuple_39ed7<list_24c3>,
    __last: *mut __Cr_tuple_39ed7<list_24c3>,
) {
    while __first != __last {
        allocator_traits_ff4b::destroy_d1df(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_56bc(
    __alloc: *mut allocator<tuple_string_CopyableAny>,
    mut __first: *mut tuple_string_CopyableAny,
    __last: *mut tuple_string_CopyableAny,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_string_CopyableAny>>::destroy_tuple_string_CopyableAny_ptr(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ab88(
    __alloc: *mut allocator<tuple_8356>,
    mut __first: *mut tuple_8356,
    __last: *mut tuple_8356,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_8356>>::destroy_2fc3(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_218d(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    mut __first: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __last: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
) {
    while __first != __last {
        allocator_traits::<allocator_tuple_tuple_CopyableAny>::destroy_tuple_tuple_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_da52(
    __alloc: *mut allocator<__Cr_tuple_39ed7<tuple_fff1>>,
    mut __first: *mut __Cr_tuple_39ed7<tuple_fff1>,
    __last: *mut __Cr_tuple_39ed7<tuple_fff1>,
) {
    while __first != __last {
        allocator_traits_f702::destroy_c83a(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c459(
    __alloc: *mut allocator<tuple_d73d>,
    mut __first: *mut tuple_d73d,
    __last: *mut tuple_d73d,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_d73d>>::destroy_tuple_d73d_ptr(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_dbab(
    __alloc: *mut allocator<variant_CopyableAny_dc04>,
    mut __first: *mut variant_CopyableAny_dc04,
    __last: *mut variant_CopyableAny_dc04,
) {
    while __first != __last {
        allocator_traits::<allocator<variant_CopyableAny_dc04>>::destroy_4710(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8f32(
    __alloc: *mut allocator<variant_CopyableAny_f486>,
    mut __first: *mut variant_CopyableAny_f486,
    __last: *mut variant_CopyableAny_f486,
) {
    while __first != __last {
        allocator_traits::<allocator<variant_CopyableAny_f486>>::destroy_464b(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_567b(
    __alloc: *mut allocator<variant_d3fa>,
    mut __first: *mut variant_d3fa,
    __last: *mut variant_d3fa,
) {
    while __first != __last {
        allocator_traits::<allocator<variant_d3fa>>::destroy_7d62(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c506(
    __alloc: *mut allocator<variant_e1d0>,
    mut __first: *mut variant_e1d0,
    __last: *mut variant_e1d0,
) {
    while __first != __last {
        allocator_traits::<allocator<variant_e1d0>>::destroy_c2e8(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f6e9(
    __alloc: *mut allocator<variant_00fe>,
    mut __first: *mut variant_00fe,
    __last: *mut variant_00fe,
) {
    while __first != __last {
        allocator_traits::<allocator<variant_00fe>>::destroy_e9cd(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_952f(
    __alloc: *mut allocator<variant_37e9>,
    mut __first: *mut variant_37e9,
    __last: *mut variant_37e9,
) {
    while __first != __last {
        allocator_traits::<allocator<variant_37e9>>::destroy_variant_37e9_ptr(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5363(
    __alloc: *mut allocator<Matcher_string_ref>,
    mut __first: *mut Matcher_string_ref,
    __last: *mut Matcher_string_ref,
) {
    while __first != __last {
        allocator_traits::<allocator<Matcher_string_ref>>::destroy_Matcher_string_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5605(
    __alloc: *mut allocator<SourceModuleSpec>,
    mut __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
) {
    while __first != __last {
        allocator_traits::<allocator<SourceModuleSpec>>::destroy_SourceModuleSpec_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_282a(
    __alloc: *mut allocator<SnapshotSourceScopeData>,
    mut __first: *mut SnapshotSourceScopeData,
    __last: *mut SnapshotSourceScopeData,
) {
    while __first != __last {
        allocator_traits::<allocator<SnapshotSourceScopeData>>::destroy_SnapshotSourceScopeData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_445a(
    __alloc: *mut allocator<VariableDefinition>,
    mut __first: *mut VariableDefinition,
    __last: *mut VariableDefinition,
) {
    while __first != __last {
        allocator_traits::<allocator<VariableDefinition>>::destroy_VariableDefinition_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d0a5(
    __alloc: *mut allocator<GoldenCase>,
    mut __first: *mut GoldenCase,
    __last: *mut GoldenCase,
) {
    while __first != __last {
        allocator_traits::<allocator<GoldenCase>>::destroy_GoldenCase_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ea80(
    __alloc: *mut allocator<DebugSideTableEntry>,
    mut __first: *mut DebugSideTableEntry,
    __last: *mut DebugSideTableEntry,
) {
    while __first != __last {
        allocator_traits::<allocator<DebugSideTableEntry>>::destroy_DebugSideTableEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Module_f3a3(
    __alloc: *mut allocator<Module>,
    mut __first: *mut Module,
    __last: *mut Module,
) {
    while __first != __last {
        allocator_traits::<allocator<Module>>::destroy_Module_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_28e6(
    __alloc: *mut allocator<RecursionGroup>,
    mut __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
) {
    while __first != __last {
        allocator_traits::<allocator<RecursionGroup>>::destroy_RecursionGroup_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c466(
    __alloc: *mut allocator<SubType>,
    mut __first: *mut SubType,
    __last: *mut SubType,
) {
    while __first != __last {
        allocator_traits::<allocator<SubType>>::destroy_SubType_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn destroy_unique_ptr_i32_ptr(__first: *mut unique_ptr_i32, __last: *mut unique_ptr_i32) {
    __destroy_unique_ptr_i32_ptr(__first, __last);
}

#[inline]
pub unsafe fn destroy_NonTrivial_i32_ptr(__first: *mut NonTrivial_i32, __last: *mut NonTrivial_i32) {
    __destroy_NonTrivial_i32_ptr(__first, __last);
}

#[inline]
pub unsafe fn destroy_n_NonTrivial_i32_ptr_usize(
    mut __first: *mut NonTrivial_i32,
    mut __n: usize,
) -> *mut NonTrivial_i32 {
    while __n > 0 {
        __destroy_at_NonTrivial_i32(__first);
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}
