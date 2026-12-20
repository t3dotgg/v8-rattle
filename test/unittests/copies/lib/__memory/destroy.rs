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
use crate::include::v8_persistent_handle::Global_Module;
use crate::lib::json::value::Value;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::src::copies::lib::map::map_i32_i32;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_GCed_69a7, BasicCrossThreadPersistent_GCed_e4e9,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_EphemeronKey_9f7d, BasicPersistent_GCed_240_StrongPersistentPolicy,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_Chunk_ad100, __Cr_allocator_InstantiationInfo_1058b, __Cr_allocator_InstantiationInfo_1c79e,
    __Cr_allocator_InstantiationInfo_2600a, __Cr_allocator_InstantiationInfo_272bc,
    __Cr_allocator_InstantiationInfo_2ca35, __Cr_allocator_InstantiationInfo_43040,
    __Cr_allocator_InstantiationInfo_4a470, __Cr_allocator_InstantiationInfo_4c001,
    __Cr_allocator_InstantiationInfo_4c1fc, __Cr_allocator_InstantiationInfo_4cebd,
    __Cr_allocator_InstantiationInfo_4d724, __Cr_allocator_InstantiationInfo_4e9d8,
    __Cr_allocator_InstantiationInfo_57bc6, __Cr_allocator_InstantiationInfo_60d85,
    __Cr_allocator_InstantiationInfo_6e622, __Cr_allocator_InstantiationInfo_6feea,
    __Cr_allocator_InstantiationInfo_77d43, __Cr_allocator_InstantiationInfo_8782a,
    __Cr_allocator_InstantiationInfo_9bea0, __Cr_allocator_InstantiationInfo_a0773,
    __Cr_allocator_InstantiationInfo_b09ba, __Cr_allocator_InstantiationInfo_b4e96,
    __Cr_allocator_InstantiationInfo_c0681, __Cr_allocator_InstantiationInfo_c19dc,
    __Cr_allocator_InstantiationInfo_c37ff, __Cr_allocator_InstantiationInfo_c462e,
    __Cr_allocator_InstantiationInfo_c6a93, __Cr_allocator_InstantiationInfo_ccda7,
    __Cr_allocator_InstantiationInfo_d04da, __Cr_allocator_InstantiationInfo_d342d,
    __Cr_allocator_InstantiationInfo_e6f6c, __Cr_allocator_InstantiationInfo_e7b66,
    __Cr_allocator_InstantiationInfo_f7089, __Cr_allocator_State_8f3d0, __Cr_allocator_Value_56af6, allocator_07af,
    allocator_0c54, allocator_1143, allocator_1975, allocator_1f0c, allocator_24fb, allocator_2c53, allocator_2ed2,
    allocator_32cd, allocator_375c, allocator_3db1, allocator_4b70, allocator_5308, allocator_63d3, allocator_6cb4,
    allocator_7137, allocator_75ea, allocator_77ff, allocator_7c77, allocator_8216, allocator_856f, allocator_8671,
    allocator_8761, allocator_ASTNode, allocator_AnyInvocable_fn, allocator_Block, allocator_CopyableAny,
    allocator_DebugSideTableEntry, allocator_DictionaryEntry_string, allocator_DictionaryEntry_vector_i32,
    allocator_DictionaryEntry_vector_u16, allocator_DictionaryEntry_vector_u8, allocator_Entry,
    allocator_FilePathAndData, allocator_Frame, allocator_Global_Module, allocator_GoldenCase, allocator_IRObject,
    allocator_Input, allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr, allocator_Matcher_Node_ptr_ref,
    allocator_Matcher_TryAbortResult_ref, allocator_Matcher_i32_ref, allocator_Matcher_string_ref,
    allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_Module,
    allocator_RecursionGroup, allocator_SnapshotSourceScopeData, allocator_SourceModuleSpec, allocator_StateTransition,
    allocator_SubType, allocator_VariableDefinition, allocator_a290, allocator_a590, allocator_a6e7, allocator_aca7,
    allocator_b34d, allocator_b739, allocator_c0b9, allocator_cd9a, allocator_cdb2, allocator_ce71, allocator_cf61,
    allocator_d288, allocator_d5ef, allocator_d7fb, allocator_dc00, allocator_dde4, allocator_df65, allocator_eac5,
    allocator_list_CopyableAny, allocator_list_ElementOfImplCorpusType, allocator_list_i32, allocator_list_tuple_i8,
    allocator_list_tuple_string_CopyableAny, allocator_map_i32_i32, allocator_optional_ASTNode,
    allocator_tuple_CopyableAny, allocator_tuple_CopyableAny_CopyableAny, allocator_tuple_list_CopyableAny,
    allocator_tuple_list_i32_list_i32, allocator_tuple_string_CopyableAny, allocator_tuple_tuple_CopyableAny,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Chunk_c9432, __Cr_allocator_traits_allocator_InstantiationInfo_040f5,
    __Cr_allocator_traits_allocator_InstantiationInfo_06398, __Cr_allocator_traits_allocator_InstantiationInfo_0fb12,
    __Cr_allocator_traits_allocator_InstantiationInfo_1ee71, __Cr_allocator_traits_allocator_InstantiationInfo_26d92,
    __Cr_allocator_traits_allocator_InstantiationInfo_2b189, __Cr_allocator_traits_allocator_InstantiationInfo_30dd2,
    __Cr_allocator_traits_allocator_InstantiationInfo_3ec31, __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a,
    __Cr_allocator_traits_allocator_InstantiationInfo_51c2b, __Cr_allocator_traits_allocator_InstantiationInfo_579d5,
    __Cr_allocator_traits_allocator_InstantiationInfo_5a05c, __Cr_allocator_traits_allocator_InstantiationInfo_5eb46,
    __Cr_allocator_traits_allocator_InstantiationInfo_62fdd, __Cr_allocator_traits_allocator_InstantiationInfo_7491c,
    __Cr_allocator_traits_allocator_InstantiationInfo_89f48, __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e,
    __Cr_allocator_traits_allocator_InstantiationInfo_90ced, __Cr_allocator_traits_allocator_InstantiationInfo_92613,
    __Cr_allocator_traits_allocator_InstantiationInfo_a31a8, __Cr_allocator_traits_allocator_InstantiationInfo_ad493,
    __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf, __Cr_allocator_traits_allocator_InstantiationInfo_b4343,
    __Cr_allocator_traits_allocator_InstantiationInfo_b4a39, __Cr_allocator_traits_allocator_InstantiationInfo_be760,
    __Cr_allocator_traits_allocator_InstantiationInfo_cac51, __Cr_allocator_traits_allocator_InstantiationInfo_cb277,
    __Cr_allocator_traits_allocator_InstantiationInfo_def7f, __Cr_allocator_traits_allocator_InstantiationInfo_e14cb,
    __Cr_allocator_traits_allocator_InstantiationInfo_edb87, __Cr_allocator_traits_allocator_InstantiationInfo_f0682,
    __Cr_allocator_traits_allocator_InstantiationInfo_f333a, __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d,
    __Cr_allocator_traits_allocator_Value_3ba48, __Cr_allocator_traits_f702_ff702, allocator_traits_00ca,
    allocator_traits_010a, allocator_traits_03e2, allocator_traits_058e, allocator_traits_07c6, allocator_traits_08d8,
    allocator_traits_093e, allocator_traits_1aef, allocator_traits_2800, allocator_traits_3276, allocator_traits_356e,
    allocator_traits_453f, allocator_traits_4b9e, allocator_traits_4df1, allocator_traits_6738, allocator_traits_6c13,
    allocator_traits_6ccf, allocator_traits_7765, allocator_traits_7a50, allocator_traits_7d3b, allocator_traits_7e6f,
    allocator_traits_802f, allocator_traits_867a, allocator_traits_8be0, allocator_traits_8f5b, allocator_traits_911e,
    allocator_traits_9ff2, allocator_traits_a3f5, allocator_traits_a4e9, allocator_traits_a6b7, allocator_traits_ae3e,
    allocator_traits_allocator_ASTNode, allocator_traits_allocator_AnyInvocable_fn, allocator_traits_allocator_Block,
    allocator_traits_allocator_CopyableAny, allocator_traits_allocator_DebugSideTableEntry,
    allocator_traits_allocator_DictionaryEntry_string, allocator_traits_allocator_Entry,
    allocator_traits_allocator_FilePathAndData, allocator_traits_allocator_Frame,
    allocator_traits_allocator_Global_Module, allocator_traits_allocator_GoldenCase,
    allocator_traits_allocator_IRObject, allocator_traits_allocator_Input, allocator_traits_allocator_Matcher_Node_ptr,
    allocator_traits_allocator_Matcher_Node_ptr_ref, allocator_traits_allocator_Matcher_i32_ref,
    allocator_traits_allocator_Matcher_string_ref, allocator_traits_allocator_Matcher_u16_ref,
    allocator_traits_allocator_Matcher_u32_ref, allocator_traits_allocator_Matcher_u8_ref,
    allocator_traits_allocator_Module, allocator_traits_allocator_RecursionGroup,
    allocator_traits_allocator_SourceModuleSpec, allocator_traits_allocator_State,
    allocator_traits_allocator_StateTransition, allocator_traits_allocator_SubType,
    allocator_traits_allocator_VariableDefinition, allocator_traits_allocator_list_CopyableAny,
    allocator_traits_allocator_list_i32, allocator_traits_allocator_list_tuple_i8,
    allocator_traits_allocator_map_i32_i32, allocator_traits_allocator_optional_ASTNode,
    allocator_traits_allocator_tuple_CopyableAny, allocator_traits_allocator_tuple_list_CopyableAny,
    allocator_traits_b355, allocator_traits_b670, allocator_traits_c2b1, allocator_traits_c2ef, allocator_traits_c6ee,
    allocator_traits_ce48, allocator_traits_d037, allocator_traits_d598, allocator_traits_d740, allocator_traits_d844,
    allocator_traits_d8e0, allocator_traits_d8ef, allocator_traits_e9ea, allocator_traits_ec2e, allocator_traits_f0ef,
    allocator_traits_f319, allocator_traits_f3f2, allocator_traits_f6d8, allocator_traits_f9ec, allocator_traits_fc9a,
    allocator_traits_ff4b,
};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __destroy_at_NonTrivial_i32, __destroy_at_unique_ptr_i32,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_i32;
use crate::test_::unittests::copies::lib::__optional::optional::optional_ASTNode;
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_1705, tuple_292b, tuple_44cc, tuple_4b37, tuple_59d1, tuple_5abf, tuple_5bd2, tuple_7018, tuple_8356,
    tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_a178, tuple_b38f, tuple_c20e, tuple_d73d, tuple_fff1,
    tuple_list_CopyableAny, tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_string_CopyableAny,
    tuple_tuple_CopyableAny,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0,
};
use crate::test_::unittests::copies::test_::common::collector::Collector_i32_Chunk;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_BasicBlock_ptr_ref, Matcher_Node_ptr, Matcher_Node_ptr_ref, Matcher_TryAbortResult_ref, Matcher_f37d,
    Matcher_i32_ref, Matcher_u16_ref, Matcher_u32_ref, Matcher_u8_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo, ParameterizedTestSuiteInfo_35d5_InstantiationInfo, ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo, ParameterizedTestSuiteInfo_86e2_InstantiationInfo, ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    ParameterizedTestSuiteInfo_9090_InstantiationInfo, ParameterizedTestSuiteInfo_9591_InstantiationInfo, ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo, ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo, ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo, ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo, ParameterizedTestSuiteInfo_a031_InstantiationInfo, ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    ParameterizedTestSuiteInfo_b4c7_InstantiationInfo, ParameterizedTestSuiteInfo_cc61_InstantiationInfo, ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    ParameterizedTestSuiteInfo_d5b8_InstantiationInfo, ParameterizedTestSuiteInfo_e22d_InstantiationInfo, ParameterizedTestSuiteInfo_e542_InstantiationInfo,
ParameterizedTestSuiteInfo_ee71_InstantiationInfo, ParameterizedTestSuiteInfo_f291_InstantiationInfo};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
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
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::re2::src::re2::parse::Frame;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;

#[inline]
pub unsafe fn __destroy_unique_ptr_i32_ptr(
    mut __first: *mut unique_ptr_i32,
    __last: *mut unique_ptr_i32,
) -> *mut unique_ptr_i32 {
    while __first != __last {
        __destroy_at_unique_ptr_i32(__first);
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

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_allocator_Value_b26d(
    __alloc: *mut __Cr_allocator_Value_56af6,
    mut __first: *mut Value,
    __last: *mut Value,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_Value_3ba48::destroy_Value_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_fcda(
    __alloc: *mut allocator_AnyInvocable_fn,
    mut __first: *mut absl_AnyInvocable_fn_1c00c,
    __last: *mut absl_AnyInvocable_fn_1c00c,
) {
    while __first != __last {
        allocator_traits_allocator_AnyInvocable_fn::destroy_AnyInvocable_fn_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Block_a3e7(
    __alloc: *mut allocator_Block,
    mut __first: *mut Block,
    __last: *mut Block,
) {
    while __first != __last {
        allocator_traits_allocator_Block::destroy_Block_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d95d(
    __alloc: *mut allocator_375c,
    mut __first: *mut BasicCrossThreadPersistent_GCed_69a7,
    __last: *mut BasicCrossThreadPersistent_GCed_69a7,
) {
    while __first != __last {
        allocator_traits_d598::destroy_2e84(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e7c2(
    __alloc: *mut allocator_3db1,
    mut __first: *mut BasicCrossThreadPersistent_GCed_e4e9,
    __last: *mut BasicCrossThreadPersistent_GCed_e4e9,
) {
    while __first != __last {
        allocator_traits_ec2e::destroy_6d7d(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0ee2(
    __alloc: *mut allocator_ce71,
    mut __first: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __last: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) {
    while __first != __last {
        allocator_traits_911e::destroy_d0f3(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d32b(
    __alloc: *mut allocator_75ea,
    mut __first: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __last: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) {
    while __first != __last {
        allocator_traits_9ff2::destroy_6e6c(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2a75(
    __alloc: *mut allocator_8671,
    mut __first: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __last: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) {
    while __first != __last {
        allocator_traits_d8e0::destroy_5a38(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_08f7(
    __alloc: *mut allocator_77ff,
    mut __first: *mut BasicPersistent_EphemeronKey_9f7d,
    __last: *mut BasicPersistent_EphemeronKey_9f7d,
) {
    while __first != __last {
        allocator_traits_d740::destroy_2e36(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2ae5(
    __alloc: *mut allocator_CopyableAny,
    mut __first: *mut CopyableAny,
    __last: *mut CopyableAny,
) {
    while __first != __last {
        allocator_traits_allocator_CopyableAny::destroy_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_402a(
    __alloc: *mut allocator_DictionaryEntry_string,
    mut __first: *mut DictionaryEntry_string,
    __last: *mut DictionaryEntry_string,
) {
    while __first != __last {
        allocator_traits_allocator_DictionaryEntry_string::destroy_DictionaryEntry_string_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0fd2(
    __alloc: *mut allocator_DictionaryEntry_vector_i32,
    mut __first: *mut DictionaryEntry_vector_i32,
    __last: *mut DictionaryEntry_vector_i32,
) {
    while __first != __last {
        allocator_traits_08d8::destroy_DictionaryEntry_vector_i32_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1e8f(
    __alloc: *mut allocator_DictionaryEntry_vector_u8,
    mut __first: *mut DictionaryEntry_vector_u8,
    __last: *mut DictionaryEntry_vector_u8,
) {
    while __first != __last {
        allocator_traits_a3f5::destroy_DictionaryEntry_vector_u8_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e096(
    __alloc: *mut allocator_DictionaryEntry_vector_u16,
    mut __first: *mut DictionaryEntry_vector_u16,
    __last: *mut DictionaryEntry_vector_u16,
) {
    while __first != __last {
        allocator_traits_f0ef::destroy_DictionaryEntry_vector_u16_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_826d(
    __alloc: *mut allocator_FilePathAndData,
    mut __first: *mut FilePathAndData,
    __last: *mut FilePathAndData,
) {
    while __first != __last {
        allocator_traits_allocator_FilePathAndData::destroy_FilePathAndData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Input_6796(
    __alloc: *mut allocator_Input,
    mut __first: *mut FuzzTestFuzzerImpl_Input,
    __last: *mut FuzzTestFuzzerImpl_Input,
) {
    while __first != __last {
        allocator_traits_allocator_Input::destroy_Input_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f48b(
    __alloc: *mut allocator_StateTransition,
    mut __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
) {
    while __first != __last {
        allocator_traits_allocator_StateTransition::destroy_StateTransition_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_State_0ee6(
    __alloc: *mut __Cr_allocator_State_8f3d0,
    mut __first: *mut RegexpDFA_State,
    __last: *mut RegexpDFA_State,
) {
    while __first != __last {
        allocator_traits_allocator_State::destroy_State_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4717(
    __alloc: *mut allocator_ASTNode,
    mut __first: *mut ASTNode,
    __last: *mut ASTNode,
) {
    while __first != __last {
        allocator_traits_allocator_ASTNode::destroy_ASTNode_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7b4e(
    __alloc: *mut allocator_IRObject,
    mut __first: *mut IRObject,
    __last: *mut IRObject,
) {
    while __first != __last {
        allocator_traits_allocator_IRObject::destroy_IRObject_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Frame_54a7(
    __alloc: *mut allocator_Frame,
    mut __first: *mut Frame,
    __last: *mut Frame,
) {
    while __first != __last {
        allocator_traits_allocator_Frame::destroy_Frame_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_33f0(
    __alloc: *mut allocator_Entry,
    mut __first: *mut PrefilterTree_Entry,
    __last: *mut PrefilterTree_Entry,
) {
    while __first != __last {
        allocator_traits_allocator_Entry::destroy_Entry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7f15(
    __alloc: *mut allocator_list_CopyableAny,
    mut __first: *mut list_CopyableAny,
    __last: *mut list_CopyableAny,
) {
    while __first != __last {
        allocator_traits_allocator_list_CopyableAny::destroy_list_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_756c(
    __alloc: *mut allocator_list_ElementOfImplCorpusType,
    mut __first: *mut list_ElementOfImplCorpusType,
    __last: *mut list_ElementOfImplCorpusType,
) {
    while __first != __last {
        allocator_traits_ae3e::destroy_list_ElementOfImplCorpusType_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_de14(
    __alloc: *mut allocator_list_i32,
    mut __first: *mut list_i32,
    __last: *mut list_i32,
) {
    while __first != __last {
        allocator_traits_allocator_list_i32::destroy_list_i32_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2c28(
    __alloc: *mut allocator_list_tuple_i8,
    mut __first: *mut list_tuple_i8,
    __last: *mut list_tuple_i8,
) {
    while __first != __last {
        allocator_traits_allocator_list_tuple_i8::destroy_list_tuple_i8_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4b9b(
    __alloc: *mut allocator_5308,
    mut __first: *mut list_db77,
    __last: *mut list_db77,
) {
    while __first != __last {
        allocator_traits_03e2::destroy_af7c(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_162c(
    __alloc: *mut allocator_8761,
    mut __first: *mut list_tuple_ElementOfImplCorpusType_u8,
    __last: *mut list_tuple_ElementOfImplCorpusType_u8,
) {
    while __first != __last {
        allocator_traits_8be0::destroy_e95f(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6b44(
    __alloc: *mut allocator_1143,
    mut __first: *mut list_6dd3,
    __last: *mut list_6dd3,
) {
    while __first != __last {
        allocator_traits_f6d8::destroy_0794(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d79f(
    __alloc: *mut allocator_list_tuple_string_CopyableAny,
    mut __first: *mut list_tuple_string_CopyableAny,
    __last: *mut list_tuple_string_CopyableAny,
) {
    while __first != __last {
        allocator_traits_f3f2::destroy_list_tuple_string_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9052(
    __alloc: *mut allocator_a590,
    mut __first: *mut list_ff33,
    __last: *mut list_ff33,
) {
    while __first != __last {
        allocator_traits_6c13::destroy_85a9(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d584(
    __alloc: *mut allocator_cf61,
    mut __first: *mut list_98dd,
    __last: *mut list_98dd,
) {
    while __first != __last {
        allocator_traits_6738::destroy_c6f2(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b03f(
    __alloc: *mut allocator_8216,
    mut __first: *mut list_c7b7,
    __last: *mut list_c7b7,
) {
    while __first != __last {
        allocator_traits_d844::destroy_cb63(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c0c8(
    __alloc: *mut allocator_eac5,
    mut __first: *mut list_c801,
    __last: *mut list_c801,
) {
    while __first != __last {
        allocator_traits_010a::destroy_cbca(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_339e(
    __alloc: *mut allocator_b34d,
    mut __first: *mut list_tuple_u8_ElementOfImplCorpusType,
    __last: *mut list_tuple_u8_ElementOfImplCorpusType,
) {
    while __first != __last {
        allocator_traits_093e::destroy_9ad0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ed87(
    __alloc: *mut allocator_d288,
    mut __first: *mut list_24c3,
    __last: *mut list_24c3,
) {
    while __first != __last {
        allocator_traits_7a50::destroy_e316(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6cbb(
    __alloc: *mut allocator_map_i32_i32,
    mut __first: *mut map_i32_i32,
    __last: *mut map_i32_i32,
) {
    while __first != __last {
        allocator_traits_allocator_map_i32_i32::destroy_map_i32_i32_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_331a(
    __alloc: *mut allocator_optional_ASTNode,
    mut __first: *mut optional_ASTNode,
    __last: *mut optional_ASTNode,
) {
    while __first != __last {
        allocator_traits_allocator_optional_ASTNode::destroy_optional_ASTNode_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b602(
    __alloc: *mut allocator_df65,
    mut __first: *mut tuple_CopyableAny_7dda,
    __last: *mut tuple_CopyableAny_7dda,
) {
    while __first != __last {
        allocator_traits_f9ec::destroy_6899(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c6fb(
    __alloc: *mut allocator_0c54,
    mut __first: *mut tuple_CopyableAny_aefe,
    __last: *mut tuple_CopyableAny_aefe,
) {
    while __first != __last {
        allocator_traits_c6ee::destroy_eb58(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8423(
    __alloc: *mut allocator_tuple_CopyableAny_CopyableAny,
    mut __first: *mut tuple_CopyableAny_CopyableAny,
    __last: *mut tuple_CopyableAny_CopyableAny,
) {
    while __first != __last {
        allocator_traits_c2ef::destroy_tuple_CopyableAny_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a406(
    __alloc: *mut allocator_tuple_CopyableAny,
    mut __first: *mut tuple_CopyableAny,
    __last: *mut tuple_CopyableAny,
) {
    while __first != __last {
        allocator_traits_allocator_tuple_CopyableAny::destroy_tuple_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e2c1(
    __alloc: *mut allocator_a6e7,
    mut __first: *mut tuple_b38f,
    __last: *mut tuple_b38f,
) {
    while __first != __last {
        allocator_traits_7765::destroy_d465(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6746(
    __alloc: *mut allocator_cd9a,
    mut __first: *mut tuple_1705,
    __last: *mut tuple_1705,
) {
    while __first != __last {
        allocator_traits_a6b7::destroy_1121(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4c3a(
    __alloc: *mut allocator_d5ef,
    mut __first: *mut tuple_c20e,
    __last: *mut tuple_c20e,
) {
    while __first != __last {
        allocator_traits_802f::destroy_cda6(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a0b9(
    __alloc: *mut allocator_b739,
    mut __first: *mut tuple_5abf,
    __last: *mut tuple_5abf,
) {
    while __first != __last {
        allocator_traits_4b9e::destroy_5a77(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7d10(
    __alloc: *mut allocator_7c77,
    mut __first: *mut tuple_8723,
    __last: *mut tuple_8723,
) {
    while __first != __last {
        allocator_traits_c2b1::destroy_fc4e(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9197(
    __alloc: *mut allocator_7137,
    mut __first: *mut tuple_292b,
    __last: *mut tuple_292b,
) {
    while __first != __last {
        allocator_traits_356e::destroy_baa0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4752(
    __alloc: *mut allocator_dc00,
    mut __first: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __last: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) {
    while __first != __last {
        allocator_traits_1aef::destroy_a97c(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_fe3c(
    __alloc: *mut allocator_tuple_list_CopyableAny,
    mut __first: *mut tuple_list_CopyableAny,
    __last: *mut tuple_list_CopyableAny,
) {
    while __first != __last {
        allocator_traits_allocator_tuple_list_CopyableAny::destroy_tuple_list_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_34ea(
    __alloc: *mut allocator_tuple_list_i32_list_i32,
    mut __first: *mut tuple_list_i32_list_i32,
    __last: *mut tuple_list_i32_list_i32,
) {
    while __first != __last {
        allocator_traits_2800::destroy_tuple_list_i32_list_i32_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c5da(
    __alloc: *mut allocator_d7fb,
    mut __first: *mut tuple_fff1,
    __last: *mut tuple_fff1,
) {
    while __first != __last {
        allocator_traits_453f::destroy_6918(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_705c(
    __alloc: *mut allocator_24fb,
    mut __first: *mut tuple_list_tuple_string_CopyableAny,
    __last: *mut tuple_list_tuple_string_CopyableAny,
) {
    while __first != __last {
        allocator_traits_00ca::destroy_08da(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0621(
    __alloc: *mut allocator_dde4,
    mut __first: *mut tuple_4b37,
    __last: *mut tuple_4b37,
) {
    while __first != __last {
        allocator_traits_a4e9::destroy_ae6e(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d11d(
    __alloc: *mut allocator_07af,
    mut __first: *mut tuple_7018,
    __last: *mut tuple_7018,
) {
    while __first != __last {
        allocator_traits_7e6f::destroy_eb8f(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b563(
    __alloc: *mut allocator_1f0c,
    mut __first: *mut tuple_a178,
    __last: *mut tuple_a178,
) {
    while __first != __last {
        allocator_traits_b670::destroy_608e(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_99fb(
    __alloc: *mut allocator_4b70,
    mut __first: *mut tuple_5bd2,
    __last: *mut tuple_5bd2,
) {
    while __first != __last {
        allocator_traits_058e::destroy_a089(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_afe2(
    __alloc: *mut allocator_63d3,
    mut __first: *mut tuple_44cc,
    __last: *mut tuple_44cc,
) {
    while __first != __last {
        allocator_traits_ff4b::destroy_d1df(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_56bc(
    __alloc: *mut allocator_tuple_string_CopyableAny,
    mut __first: *mut tuple_string_CopyableAny,
    __last: *mut tuple_string_CopyableAny,
) {
    while __first != __last {
        allocator_traits_8f5b::destroy_tuple_string_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ab88(
    __alloc: *mut allocator_2c53,
    mut __first: *mut tuple_8356,
    __last: *mut tuple_8356,
) {
    while __first != __last {
        allocator_traits_d037::destroy_2fc3(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_218d(
    __alloc: *mut allocator_tuple_tuple_CopyableAny,
    mut __first: *mut tuple_tuple_CopyableAny,
    __last: *mut tuple_tuple_CopyableAny,
) {
    while __first != __last {
        allocator_traits_f319::destroy_tuple_tuple_CopyableAny_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_da52(
    __alloc: *mut allocator_2ed2,
    mut __first: *mut tuple_59d1,
    __last: *mut tuple_59d1,
) {
    while __first != __last {
        __Cr_allocator_traits_f702_ff702::destroy_c83a(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c459(
    __alloc: *mut allocator_cdb2,
    mut __first: *mut tuple_d73d,
    __last: *mut tuple_d73d,
) {
    while __first != __last {
        allocator_traits_3276::destroy_75d8(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_dbab(
    __alloc: *mut allocator_32cd,
    mut __first: *mut variant_CopyableAny_dc04,
    __last: *mut variant_CopyableAny_dc04,
) {
    while __first != __last {
        allocator_traits_fc9a::destroy_4710(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8f32(
    __alloc: *mut allocator_a290,
    mut __first: *mut variant_CopyableAny_f486,
    __last: *mut variant_CopyableAny_f486,
) {
    while __first != __last {
        allocator_traits_b355::destroy_464b(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_567b(
    __alloc: *mut allocator_aca7,
    mut __first: *mut variant_d3fa,
    __last: *mut variant_d3fa,
) {
    while __first != __last {
        allocator_traits_7d3b::destroy_7d62(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c506(
    __alloc: *mut allocator_c0b9,
    mut __first: *mut variant_e1d0,
    __last: *mut variant_e1d0,
) {
    while __first != __last {
        allocator_traits_ce48::destroy_c2e8(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f6e9(
    __alloc: *mut allocator_856f,
    mut __first: *mut variant_00fe,
    __last: *mut variant_00fe,
) {
    while __first != __last {
        allocator_traits_6ccf::destroy_e9cd(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_952f(
    __alloc: *mut allocator_1975,
    mut __first: *mut variant_37e9,
    __last: *mut variant_37e9,
) {
    while __first != __last {
        allocator_traits_4df1::destroy_9668(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7377(
    __alloc: *mut allocator_Matcher_i32_ref,
    mut __first: *mut Matcher_i32_ref,
    __last: *mut Matcher_i32_ref,
) {
    while __first != __last {
        allocator_traits_allocator_Matcher_i32_ref::destroy_Matcher_i32_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_69e2(
    __alloc: *mut allocator_6cb4,
    mut __first: *mut Matcher_f37d,
    __last: *mut Matcher_f37d,
) {
    while __first != __last {
        allocator_traits_e9ea::destroy_afe2(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5363(
    __alloc: *mut allocator_Matcher_string_ref,
    mut __first: *mut Matcher_string_ref,
    __last: *mut Matcher_string_ref,
) {
    while __first != __last {
        allocator_traits_allocator_Matcher_string_ref::destroy_Matcher_string_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a5da(
    __alloc: *mut allocator_Matcher_u8_ref,
    mut __first: *mut Matcher_u8_ref,
    __last: *mut Matcher_u8_ref,
) {
    while __first != __last {
        allocator_traits_allocator_Matcher_u8_ref::destroy_Matcher_u8_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_3565(
    __alloc: *mut allocator_Matcher_u32_ref,
    mut __first: *mut Matcher_u32_ref,
    __last: *mut Matcher_u32_ref,
) {
    while __first != __last {
        allocator_traits_allocator_Matcher_u32_ref::destroy_Matcher_u32_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5672(
    __alloc: *mut allocator_Matcher_u16_ref,
    mut __first: *mut Matcher_u16_ref,
    __last: *mut Matcher_u16_ref,
) {
    while __first != __last {
        allocator_traits_allocator_Matcher_u16_ref::destroy_Matcher_u16_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_12b1(
    __alloc: *mut allocator_Matcher_TryAbortResult_ref,
    mut __first: *mut Matcher_TryAbortResult_ref,
    __last: *mut Matcher_TryAbortResult_ref,
) {
    while __first != __last {
        allocator_traits_867a::destroy_Matcher_TryAbortResult_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6bc7(
    __alloc: *mut allocator_Matcher_BasicBlock_ptr_ref,
    mut __first: *mut Matcher_BasicBlock_ptr_ref,
    __last: *mut Matcher_BasicBlock_ptr_ref,
) {
    while __first != __last {
        allocator_traits_07c6::destroy_Matcher_BasicBlock_ptr_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9e16(
    __alloc: *mut allocator_Matcher_Node_ptr,
    mut __first: *mut Matcher_Node_ptr,
    __last: *mut Matcher_Node_ptr,
) {
    while __first != __last {
        allocator_traits_allocator_Matcher_Node_ptr::destroy_Matcher_Node_ptr_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c7b3(
    __alloc: *mut allocator_Matcher_Node_ptr_ref,
    mut __first: *mut Matcher_Node_ptr_ref,
    __last: *mut Matcher_Node_ptr_ref,
) {
    while __first != __last {
        allocator_traits_allocator_Matcher_Node_ptr_ref::destroy_Matcher_Node_ptr_ref_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_797a(
    __alloc: *mut __Cr_allocator_InstantiationInfo_1058b,
    mut __first: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_be760::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ff99(
    __alloc: *mut __Cr_allocator_InstantiationInfo_f7089,
    mut __first: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_edb87::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_39e7(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c6a93,
    mut __first: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_0fb12::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_bc2f(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4c001,
    mut __first: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6c68(
    __alloc: *mut __Cr_allocator_InstantiationInfo_d342d,
    mut __first: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_89f48::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2fd2(
    __alloc: *mut __Cr_allocator_InstantiationInfo_a0773,
    mut __first: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a7b0(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4d724,
    mut __first: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_579d5::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_805c(
    __alloc: *mut __Cr_allocator_InstantiationInfo_77d43,
    mut __first: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_06398::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_55bf(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4a470,
    mut __first: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_5eb46::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9ab6(
    __alloc: *mut __Cr_allocator_InstantiationInfo_d04da,
    mut __first: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_def7f::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1ce8(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4c1fc,
    mut __first: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_5a05c::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f256(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c19dc,
    mut __first: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_90ced::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6612(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c462e,
    mut __first: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_30dd2::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0f26(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c37ff,
    mut __first: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_7491c::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_277d(
    __alloc: *mut __Cr_allocator_InstantiationInfo_b4e96,
    mut __first: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_cac51::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_cece(
    __alloc: *mut __Cr_allocator_InstantiationInfo_1c79e,
    mut __first: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_040f5::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0acf(
    __alloc: *mut __Cr_allocator_InstantiationInfo_57bc6,
    mut __first: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_b4a39::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_db10(
    __alloc: *mut __Cr_allocator_InstantiationInfo_6feea,
    mut __first: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_b4343::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4561(
    __alloc: *mut __Cr_allocator_InstantiationInfo_8782a,
    mut __first: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_51c2b::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c880(
    __alloc: *mut __Cr_allocator_InstantiationInfo_e7b66,
    mut __first: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_e14cb::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_28af(
    __alloc: *mut __Cr_allocator_InstantiationInfo_272bc,
    mut __first: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_bd2a(
    __alloc: *mut __Cr_allocator_InstantiationInfo_c0681,
    mut __first: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_92613::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_00b0(
    __alloc: *mut __Cr_allocator_InstantiationInfo_2ca35,
    mut __first: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_abc9(
    __alloc: *mut __Cr_allocator_InstantiationInfo_b09ba,
    mut __first: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_cb277::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_fcec(
    __alloc: *mut __Cr_allocator_InstantiationInfo_2600a,
    mut __first: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_26d92::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7661(
    __alloc: *mut __Cr_allocator_InstantiationInfo_ccda7,
    mut __first: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_f0682::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_eae3(
    __alloc: *mut __Cr_allocator_InstantiationInfo_9bea0,
    mut __first: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_ad493::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d70a(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4cebd,
    mut __first: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_2b189::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1b02(
    __alloc: *mut __Cr_allocator_InstantiationInfo_6e622,
    mut __first: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_1ee71::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_dd17(
    __alloc: *mut __Cr_allocator_InstantiationInfo_60d85,
    mut __first: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_f333a::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_cd17(
    __alloc: *mut __Cr_allocator_InstantiationInfo_e6f6c,
    mut __first: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_62fdd::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_68fb(
    __alloc: *mut __Cr_allocator_InstantiationInfo_4e9d8,
    mut __first: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_3ec31::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c1e8(
    __alloc: *mut __Cr_allocator_InstantiationInfo_43040,
    mut __first: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __last: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_InstantiationInfo_a31a8::destroy_InstantiationInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5605(
    __alloc: *mut allocator_SourceModuleSpec,
    mut __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
) {
    while __first != __last {
        allocator_traits_allocator_SourceModuleSpec::destroy_SourceModuleSpec_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7424(
    __alloc: *mut allocator_Global_Module,
    mut __first: *mut Global_Module,
    __last: *mut Global_Module,
) {
    while __first != __last {
        allocator_traits_allocator_Global_Module::destroy_Global_Module_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_282a(
    __alloc: *mut allocator_SnapshotSourceScopeData,
    mut __first: *mut SnapshotSourceScopeData,
    __last: *mut SnapshotSourceScopeData,
) {
    while __first != __last {
        allocator_traits_d8ef::destroy_SnapshotSourceScopeData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_445a(
    __alloc: *mut allocator_VariableDefinition,
    mut __first: *mut VariableDefinition,
    __last: *mut VariableDefinition,
) {
    while __first != __last {
        allocator_traits_allocator_VariableDefinition::destroy_VariableDefinition_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Chunk_a283(
    __alloc: *mut __Cr_allocator_Chunk_ad100,
    mut __first: *mut Collector_i32_Chunk,
    __last: *mut Collector_i32_Chunk,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_Chunk_c9432::destroy_Chunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d0a5(
    __alloc: *mut allocator_GoldenCase,
    mut __first: *mut GoldenCase,
    __last: *mut GoldenCase,
) {
    while __first != __last {
        allocator_traits_allocator_GoldenCase::destroy_GoldenCase_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ea80(
    __alloc: *mut allocator_DebugSideTableEntry,
    mut __first: *mut DebugSideTableEntry,
    __last: *mut DebugSideTableEntry,
) {
    while __first != __last {
        allocator_traits_allocator_DebugSideTableEntry::destroy_DebugSideTableEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Module_f3a3(
    __alloc: *mut allocator_Module,
    mut __first: *mut Module,
    __last: *mut Module,
) {
    while __first != __last {
        allocator_traits_allocator_Module::destroy_Module_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_28e6(
    __alloc: *mut allocator_RecursionGroup,
    mut __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
) {
    while __first != __last {
        allocator_traits_allocator_RecursionGroup::destroy_RecursionGroup_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c466(
    __alloc: *mut allocator_SubType,
    mut __first: *mut SubType,
    __last: *mut SubType,
) {
    while __first != __last {
        allocator_traits_allocator_SubType::destroy_SubType_0(*__alloc, __first);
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
