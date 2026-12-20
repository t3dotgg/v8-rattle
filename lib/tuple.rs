// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::include::v8_internal::TagRange;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask,
};
use crate::lib::__optional::optional::{
    __Cr___optional_copy_base_def05, __Cr___optional_destruct_base_85709, __Cr___optional_move_base_2a4f5,
    __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_list_ElementOfImplCorpusType_0, __optional_move_base_list_i32_0,
    __optional_move_base_string_0, __optional_move_base_vector_i32_0, __optional_move_base_vector_u8_0,
    optional_array_u8_16,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tuple::ignore::__ignore_type;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::invoke::{__Cr___invoke_fn_ref_T_88_6ceed, __invoke_fn_ref_T_T_T_88};
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_092f5, __Cr_integer_sequence_67d9b, __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d,
    __Cr_integer_sequence_b4991, __Cr_integer_sequence_b668b, __integer_sequence_usize, __integer_sequence_usize_0,
    __integer_sequence_usize_0_1, integer_sequence_usize_0,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_JsType, vector__ConstructTransaction, vector_i32, vector_i8, vector_string,
    vector_u16, vector_vector_u16, vector_vector_u8,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::{__Cr_list_f801f, __list_node, list_ElementOfImplCorpusType, list_i32};
use crate::lib::map::map_u32_i32;
use crate::lib::set::set_i32;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef;
use crate::lib::third_party::simdutf::simdutf::{base64_options, last_chunk_handling_options};
use crate::lib::unordered_map::__hash_map_iterator;
use crate::lib::unordered_set::unordered_set_string;
use crate::opaque::{JSDispatchHandleAliasTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
    MaybeAssignedFlag,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::NonIterableBitMask_u32_16;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::lib::tuple::__tuple_impl_5f96;
#[cfg(feature = "builtins")]
use crate::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_T_88_15d37;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::tuple::{
    __tuple_impl_094d, __tuple_impl_6196, __tuple_impl_6704, __tuple_impl_6e8f, __tuple_impl_8653, __tuple_impl_887f,
    __tuple_impl_934a, __tuple_impl_969e, __tuple_impl_a4af, __tuple_impl_a653, __tuple_impl_dda1, __tuple_impl_f826,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::lib::tuple::__tuple_impl_109d;
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::copies::lib::tuple::{__tuple_impl_0448, __tuple_impl_a571};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::roundtrip_command::Harness_Run_Lambda;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Worker_Launch_Lambda;
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::tuple::__tuple_impl_5697;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::tuple::{
    __tuple_impl_05a4, __tuple_impl_1510, __tuple_impl_4509, __tuple_impl_5a94, __tuple_impl_b25c,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::AnythingMatcher;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, EqMatcher_pair_const_UseCounterFeature_i32, Matcher, MatcherBase, MatcherBase_Handle_HeapObject,
    MatcherBase_Local_Object, MatcherBase_Local_SharedArrayBuffer, MatcherBase_Local_Value_ref,
    MatcherBase_TNode_Context_ref, MatcherBase_TNode_Int32T_ref, MatcherBase_TNode_IntPtrT_ref,
    MatcherBase_TNode_Object_ref, MatcherBase_TNode_Smi_ref, MatcherBase_TNode_Uint32T_ref,
    MatcherBase_TNode_UintPtrT_ref, MatcherBase_Vector_const_i32_ref, MatcherBase_Vector_i32_ref,
    MatcherBase_ZoneVector_BasicBlock_ptr_ref, MatcherBase_ZoneVector_Node_ptr_ref, MatcherBase_dd2b,
    MatcherBase_span_const_i32_ref, MatcherBase_span_i32_ref, MatcherBase_string_view, MatcherBase_string_view_ref,
    MatcherBase_tuple_GCConfig_ref, MatcherBase_tuple_Isolate_ptr_ref, MatcherBase_tuple_Node_ptr_ref,
    MatcherBase_tuple_f64_ref, MatcherBase_tuple_usize_ref, MatcherBase_u32_array_ref, MatcherInterface,
    MatcherInterface_span_const_i32_ref, MatcherInterface_span_i32_ref, Matcher_Local_Object,
    Matcher_Local_SharedArrayBuffer, PolymorphicMatcher,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParamGenerator_SharedFlag, ParamIterator, ParamIterator_SharedFlag, TestParamInfo,
    internal_ValueArray_a8cdf, internal_ValueArray_b7f49, internal_ValueArray_cb361,
};
#[cfg(feature = "testing")]
use crate::third_party::wasm_api::wasm::{Engine, Shared_Module};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::tuple::{__tuple_impl_32e9, __tuple_impl_8d0e};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::lib::__optional::optional::{
    __optional_move_base_193f, __optional_move_base_20a9, __optional_move_base_4f15, __optional_move_base_5ba3,
    __optional_move_base_6a5a, __optional_move_base_6f27, __optional_move_base_7014, __optional_move_base_712c,
    __optional_move_base_8706, __optional_move_base_ASTNode_0, __optional_move_base_CopyableAny_0,
    __optional_move_base_a115, __optional_move_base_a606, __optional_move_base_a676, __optional_move_base_e6bd,
    __optional_move_base_ea11, __optional_move_base_list_CopyableAny_0, optional_a58a,
    optional_tuple_CopyableAny_CopyableAny,
};
#[cfg(feature = "unittests")]
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_T_88_30591, __Cr___invoke_Lambda_ref_T_88_5436f, __invoke_ImplLogUniform_i8_ref,
    __invoke_ImplPoisson_i8_ref, __invoke_ImplUniform_i8_ref_IntervalClosedClosedTag_ref_,
    __invoke_ImplUniform_i8_ref_IntervalClosedOpenTag_ref_i8, __invoke_ImplUniform_i8_ref_IntervalOpenClosedTag_ref_i8,
    __invoke_ImplUniform_i8_ref_IntervalOpenOpenTag_ref_i8_r, __invoke_ImplUniform_i8_ref_i8_ref_i8_ref_88,
    __invoke_ImplZipf_i8_ref, __invoke_Lambda_ref_InRangeImpl_i8_ref_88,
    __invoke_Lambda_ref_OneOfImpl_InRangeImpl_i8_ElementOfIm,
};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{
    vector_DriverActionSpec, vector_EdgeSpec, vector_FuzzBinopOp, vector_FuzzExtMulPairwiseTree, vector_Nullability,
    vector_SourceModuleSpec, vector_StmtSpec, vector_SubType, vector_ValType,
};
#[cfg(feature = "unittests")]
use crate::lib::future::__async_assoc_state_i32_bc60;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_c7b7, list_c801, list_db77, list_tuple_ElementOfImplCorpusType_u8,
    list_tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::bernoulli_distribution::bernoulli_distribution;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, IntervalOpenOpenTag,
};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::poisson_distribution::poisson_distribution;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::zipf_distribution::zipf_distribution;
#[cfg(feature = "unittests")]
use crate::lib::variant::variant_00fe;
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    __Cr___tuple_impl_c7c5_0c7c5, __Cr___tuple_impl_c7c5_bc7c5, __tuple_impl_00b1, __tuple_impl_0162,
    __tuple_impl_0367, __tuple_impl_03a1, __tuple_impl_03bb, __tuple_impl_0400, __tuple_impl_054b, __tuple_impl_0720,
    __tuple_impl_0743, __tuple_impl_07c7, __tuple_impl_0843, __tuple_impl_0914, __tuple_impl_0955, __tuple_impl_0a0e,
    __tuple_impl_0b7a, __tuple_impl_0d2a, __tuple_impl_0d71, __tuple_impl_0ea6, __tuple_impl_0f3a, __tuple_impl_10e1,
    __tuple_impl_10f6, __tuple_impl_1342, __tuple_impl_148a, __tuple_impl_14e8, __tuple_impl_15ae, __tuple_impl_15e5,
    __tuple_impl_166c, __tuple_impl_181d, __tuple_impl_1839, __tuple_impl_188b, __tuple_impl_18a7, __tuple_impl_1a71,
    __tuple_impl_1b93, __tuple_impl_1c13, __tuple_impl_1ca8, __tuple_impl_1d13, __tuple_impl_1d30, __tuple_impl_1d4d,
    __tuple_impl_1de0, __tuple_impl_1eca, __tuple_impl_1ff8, __tuple_impl_2137, __tuple_impl_2139, __tuple_impl_2148,
    __tuple_impl_21e9, __tuple_impl_21f4, __tuple_impl_2246, __tuple_impl_241f, __tuple_impl_249b, __tuple_impl_2676,
    __tuple_impl_2678, __tuple_impl_275e, __tuple_impl_2773, __tuple_impl_27c7, __tuple_impl_29b3, __tuple_impl_29c9,
    __tuple_impl_2af8, __tuple_impl_2b77, __tuple_impl_2d44, __tuple_impl_2e16, __tuple_impl_2e19, __tuple_impl_2ef3,
    __tuple_impl_2f12, __tuple_impl_3030, __tuple_impl_30aa, __tuple_impl_3219, __tuple_impl_333f, __tuple_impl_3343,
    __tuple_impl_3517, __tuple_impl_35d4, __tuple_impl_3620, __tuple_impl_36b8, __tuple_impl_3781, __tuple_impl_3792,
    __tuple_impl_37aa, __tuple_impl_3816, __tuple_impl_3838, __tuple_impl_3977, __tuple_impl_3997, __tuple_impl_3a27,
    __tuple_impl_3b83, __tuple_impl_3c1a, __tuple_impl_3fa7, __tuple_impl_400d, __tuple_impl_41a1, __tuple_impl_4269,
    __tuple_impl_4276, __tuple_impl_437e, __tuple_impl_43b0, __tuple_impl_44ae, __tuple_impl_4588, __tuple_impl_468b,
    __tuple_impl_477c, __tuple_impl_488f, __tuple_impl_48a5, __tuple_impl_4930, __tuple_impl_4966, __tuple_impl_4a29,
    __tuple_impl_4a60, __tuple_impl_4a9f, __tuple_impl_4b71, __tuple_impl_4bb0, __tuple_impl_4bba, __tuple_impl_4be6,
    __tuple_impl_4de7, __tuple_impl_4e29, __tuple_impl_4ea4, __tuple_impl_4f07, __tuple_impl_4f47, __tuple_impl_505c,
    __tuple_impl_51d9, __tuple_impl_52bd, __tuple_impl_5476, __tuple_impl_54c6, __tuple_impl_5574, __tuple_impl_55a5,
    __tuple_impl_55df, __tuple_impl_5645, __tuple_impl_5736, __tuple_impl_58a2, __tuple_impl_5951, __tuple_impl_5997,
    __tuple_impl_59ed, __tuple_impl_5afb, __tuple_impl_5b95, __tuple_impl_5c39, __tuple_impl_5c5c, __tuple_impl_5d30,
    __tuple_impl_5d86, __tuple_impl_5e02, __tuple_impl_5e0e, __tuple_impl_5e52, __tuple_impl_5ea7, __tuple_impl_5f02,
    __tuple_impl_5f34, __tuple_impl_5f43, __tuple_impl_5f5d, __tuple_impl_6174, __tuple_impl_61f3, __tuple_impl_6265,
    __tuple_impl_62f4, __tuple_impl_631d, __tuple_impl_633f, __tuple_impl_63e9, __tuple_impl_6538, __tuple_impl_6726,
    __tuple_impl_6751, __tuple_impl_677e, __tuple_impl_687f, __tuple_impl_69ad, __tuple_impl_6acf, __tuple_impl_6b0a,
    __tuple_impl_6c0d, __tuple_impl_6ce4, __tuple_impl_6d97, __tuple_impl_6e69, __tuple_impl_6ec3, __tuple_impl_6eff,
    __tuple_impl_6f1a, __tuple_impl_6f67, __tuple_impl_6f6c, __tuple_impl_6f94, __tuple_impl_71d0, __tuple_impl_7258,
    __tuple_impl_72e5, __tuple_impl_7488, __tuple_impl_7588, __tuple_impl_7775, __tuple_impl_7823, __tuple_impl_7923,
    __tuple_impl_79b0, __tuple_impl_7a5c, __tuple_impl_7b27, __tuple_impl_7b67, __tuple_impl_7bb5, __tuple_impl_7c3d,
    __tuple_impl_7c60, __tuple_impl_7c7a, __tuple_impl_7e74, __tuple_impl_7e7f, __tuple_impl_7fad, __tuple_impl_7ff8,
    __tuple_impl_8105, __tuple_impl_8161, __tuple_impl_8162, __tuple_impl_81d2, __tuple_impl_8225, __tuple_impl_8241,
    __tuple_impl_829c, __tuple_impl_82a2, __tuple_impl_82ce, __tuple_impl_8387, __tuple_impl_8437, __tuple_impl_84b2,
    __tuple_impl_8534, __tuple_impl_855d, __tuple_impl_85e2, __tuple_impl_87f6, __tuple_impl_8865, __tuple_impl_8b3f,
    __tuple_impl_8c67, __tuple_impl_8d14, __tuple_impl_8e9a, __tuple_impl_8fba, __tuple_impl_8fc7, __tuple_impl_8fde,
    __tuple_impl_9022, __tuple_impl_90d6, __tuple_impl_90fd, __tuple_impl_91f9, __tuple_impl_9270, __tuple_impl_9325,
    __tuple_impl_9382, __tuple_impl_93a5, __tuple_impl_93ac, __tuple_impl_9485, __tuple_impl_9507, __tuple_impl_95a0,
    __tuple_impl_9630, __tuple_impl_964b, __tuple_impl_9678, __tuple_impl_9685, __tuple_impl_979a, __tuple_impl_97cc,
    __tuple_impl_982b, __tuple_impl_98e9, __tuple_impl_98f3, __tuple_impl_9901, __tuple_impl_99f2, __tuple_impl_9c1d,
    __tuple_impl_9cdb, __tuple_impl_9cde, __tuple_impl_9e27, __tuple_impl_9f0d, __tuple_impl_9fdf, __tuple_impl_a00f,
    __tuple_impl_a0af, __tuple_impl_a0ce, __tuple_impl_a0de, __tuple_impl_a21e, __tuple_impl_a29b, __tuple_impl_a2ad,
    __tuple_impl_a2cf, __tuple_impl_a2ed, __tuple_impl_a31b, __tuple_impl_a383, __tuple_impl_a3f5, __tuple_impl_a505,
    __tuple_impl_a54a, __tuple_impl_a585, __tuple_impl_a5c4, __tuple_impl_a80f, __tuple_impl_a9e2, __tuple_impl_aa68,
    __tuple_impl_aaf5, __tuple_impl_ac59, __tuple_impl_ae2d, __tuple_impl_ae3b, __tuple_impl_b12f, __tuple_impl_b176,
    __tuple_impl_b181, __tuple_impl_b216, __tuple_impl_b345, __tuple_impl_b73b, __tuple_impl_b7b4, __tuple_impl_b80b,
    __tuple_impl_b827, __tuple_impl_b895, __tuple_impl_ba7c, __tuple_impl_ba9d, __tuple_impl_baab, __tuple_impl_bafc,
    __tuple_impl_bc82, __tuple_impl_bd56, __tuple_impl_bdd7, __tuple_impl_bfab, __tuple_impl_c027, __tuple_impl_c172,
    __tuple_impl_c1c7, __tuple_impl_c22f, __tuple_impl_c253, __tuple_impl_c49a, __tuple_impl_c4bd, __tuple_impl_c66a,
    __tuple_impl_c86d, __tuple_impl_c882, __tuple_impl_c8fe, __tuple_impl_c92a, __tuple_impl_c957, __tuple_impl_c9cf,
    __tuple_impl_ca1f, __tuple_impl_ca44, __tuple_impl_ca8d, __tuple_impl_ca9e, __tuple_impl_cab9, __tuple_impl_cb8e,
    __tuple_impl_cb98, __tuple_impl_cbe2, __tuple_impl_ccf7, __tuple_impl_ce55, __tuple_impl_ce5d, __tuple_impl_ce81,
    __tuple_impl_cf36, __tuple_impl_cf87, __tuple_impl_d001, __tuple_impl_d16a, __tuple_impl_d44b, __tuple_impl_d4aa,
    __tuple_impl_d4b5, __tuple_impl_d6b7, __tuple_impl_d752, __tuple_impl_d792, __tuple_impl_d8c4, __tuple_impl_d8fe,
    __tuple_impl_d91e, __tuple_impl_d975, __tuple_impl_d9f2, __tuple_impl_da3f, __tuple_impl_da61, __tuple_impl_da9a,
    __tuple_impl_db2c, __tuple_impl_db54, __tuple_impl_dbb8, __tuple_impl_dc40, __tuple_impl_dde8, __tuple_impl_df00,
    __tuple_impl_dfa4, __tuple_impl_e209, __tuple_impl_e22a, __tuple_impl_e233, __tuple_impl_e26d, __tuple_impl_e27b,
    __tuple_impl_e2a6, __tuple_impl_e2ca, __tuple_impl_e397, __tuple_impl_e44b, __tuple_impl_e457, __tuple_impl_e462,
    __tuple_impl_e4f9, __tuple_impl_e5b3, __tuple_impl_e71a, __tuple_impl_e850, __tuple_impl_e959, __tuple_impl_e999,
    __tuple_impl_eabc, __tuple_impl_ee57, __tuple_impl_eefb, __tuple_impl_ef4a, __tuple_impl_f030, __tuple_impl_f1ee,
    __tuple_impl_f1fc, __tuple_impl_f250, __tuple_impl_f27e, __tuple_impl_f2de, __tuple_impl_f353, __tuple_impl_f3c7,
    __tuple_impl_f3fd, __tuple_impl_f74a, __tuple_impl_f7e0, __tuple_impl_f856, __tuple_impl_fa03, __tuple_impl_fa4b,
    __tuple_impl_fad0, __tuple_impl_fb7f, __tuple_impl_fbd8, __tuple_impl_fc2b, __tuple_impl_fec7, __tuple_impl_ff1d,
    __tuple_impl_ff77, __tuple_impl_fff3,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::variant_1f78;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_04bb;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind, ElementOfImpl_GenericKind, ElementOfImpl_OpKind,
    ElementOfImpl_ThenSettleKind, ElementOfImpl_WasmOpcode, ElementOfImpl_WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher_string, HasSubstrMatcher_string,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleBase_15f7, FlatTupleBase_64b5, FlatTupleBase_888a, FlatTupleBase_a171, FlatTupleBase_f06c,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ValueArray_fb8a;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestConfig, internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_dfa57,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d8620;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytes_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzExtMulPairwiseOp, FuzzExtMulPairwiseTree,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::ValType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FunctionType_1_8b68, AggregateOfImpl_NumType_1_7ad2,
    AggregateOfImpl_RecursionGroup_1_5817, AggregateOfImpl_StructType_1_323a, AggregateOfImpl_ThenExportSpec_1_e32b,
    AggregateOfImpl_array_Simd128_2_fa4c, AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915,
    AggregateOfImpl_array_u8_16_0_89f1,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_string,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32, SequenceContainerOfImpl_0fef, SequenceContainerOfImpl_4edc,
    SequenceContainerOfImpl_cccd, SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_vector_EdgeSpec_0b25, SequenceContainerOfImpl_vector_StmtSpec_3667,
    SequenceContainerOfImpl_vector_SubType_db79, SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    SequenceContainerOfImpl_vector_u16_fa3a, SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u8_7bbb, SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, Domain_Flags};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImpl_SharedFlag,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl_PatternNode};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_3383, MapImpl_Lambda_5faa, MapImpl_Lambda_InRangeImpl_i32, MapImpl_Lambda_e246, MapImpl_Lambda_e38c,
    MapImpl_fn_9d1d, MapImpl_fn_fb3d, internal_MapImpl_Init_Lambda_57_9959f,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2538, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8, OneOfImpl_a0e3, OneOfImpl_bebd,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_fd79,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::FixtureDriver_Test_Lambda_267;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::{
    ImplLogUniform, ImplPoisson, ImplUniform, ImplZipf,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTestFuzzerImpl, Runtime_Watchdog};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder_7e77, CartesianProductHolder_bf7d, ValueArray_0687, ValueArray_1235,
    ValueArray_SharedFlag_SharedFlag,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::common::EmbedderStackState;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_promise::Promise;
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
use crate::lib::__functional::bind_front::__bind_front_t;
#[cfg(feature = "v8")]
use crate::lib::__hash_table::{__hash_iterator_846e, __hash_iterator_ba9d};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr___thread_struct;
#[cfg(feature = "v8")]
use crate::lib::__mutex::mutex::mutex;
#[cfg(feature = "v8")]
use crate::lib::__optional::optional::__optional_move_base_FixedOpIndexSidetable_Liveness_0;
#[cfg(feature = "v8")]
use crate::lib::__ranges::transform_view::{ranges_transform_view_iota_view_i32_i32_Lambda_7d220, transform_view};
#[cfg(feature = "v8")]
use crate::lib::__tree::__tree_const_iterator_const_Block_ptr_9e07;
#[cfg(feature = "v8")]
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_88_9e227, __Cr___invoke_Lambda_ref_88_9fefd, __Cr___invoke_Lambda_ref_88_c978b,
    __Cr___invoke_Lambda_ref_88_e60bd, __Cr___invoke_Lambda_ref_T_88_0596d, __Cr___invoke_Lambda_ref_T_88_1d469,
    __Cr___invoke_Lambda_ref_T_88_37557, __Cr___invoke_Lambda_ref_T_88_4c519, __Cr___invoke_Lambda_ref_T_88_52627,
    __Cr___invoke_Lambda_ref_T_88_b11e7, __Cr___invoke_Lambda_ref_T_88_c089d, __Cr___invoke_Lambda_ref_T_88_eb8c3,
    __Cr___invoke_Lambda_ref_T_88_f7de7, __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_04327,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_0bab5,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_3c927,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_855f9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_8b54f,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_8ec3b,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_91fc3,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_970b1,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_aaae5,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_b2dc3,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_b56b1,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_c360b,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_d28f7,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_e0177,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_f0fe9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_fc159,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_07b7b,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_07c07,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_087eb,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_12063,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_1d2b9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_2eff3,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_3ae39,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_3f819,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_40937,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4294f,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_47c19,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4afd9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4c4e5,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_53a19,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_588f7,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_5935f,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_59b7d,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6076b,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_61073,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_61c0d,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_62e7d,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_62fb9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6c62b,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6d5b5,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_715c3,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_76951,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_794dd,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_79f5f,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_7af07,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_810a5,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_81707,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_861f9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_88169,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_89f21,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8e40f,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8ee43,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8f9d9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_99065,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_9c9ed,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_9e181,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a30eb,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a53e9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a5ecb,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b4513,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b46d5,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b6771,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_bc739,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_bf2eb,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_c1f1d,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_cfd61,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_d111f,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_d5445,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_ddb9f,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f75cb,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f77a9,
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f9ff9,
    __invoke_Lambda_ref_Handle_FeedbackVector_ref_88, __invoke_Lambda_ref_V_String__ref_88,
    __invoke_Lambda_ref_bool_ref_88, __invoke_fn_ref_FormattedStringPart_i8_array_ref_T_Forma,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{vector_ValueType, vector_WasmCode_ptr};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector_bool::vector_bool;
#[cfg(feature = "v8")]
use crate::lib::array::__Cr_array_92459;
#[cfg(feature = "v8")]
use crate::lib::variant::{
    __Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32,
    variant_i8_ElementOfImplCorpusType,
};
#[cfg(feature = "v8")]
use crate::src::base::small_vector::{
    SmallVector_OpIndex_1, SmallVector_V_Object_2, SmallVector_V_Word32_2, SmallVector_V_Word64_2,
    base_SmallVector_fb147, base_kInlineSize_be768,
};
#[cfg(feature = "v8")]
use crate::src::base::string_format::{impl__FormattedStringPart_53111, impl__FormattedStringPart_e418b};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_math_xsum::Xsum_Result_;
#[cfg(feature = "v8")]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::label::{Label, Label_Distance};
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{BoolT, Int32T, IntPtrT, RawPtrT, TNode, TNode_Number, Uint32T, UintPtrT, Word32T};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::InstructionOperand;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::LifetimePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::TypedCodeAssemblerVariable;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, NativeContextRef, ObjectRef, OptionalRef,
    WeakHomomorphicFixedArrayRef, op_eq, op_eq_T,
};
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptor;
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator::StoreRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Control, Effect, Node, Node_Inputs, Node_Uses};
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::compiler_PersistentMap_7e2e3;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, GrowFastElementsMode};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_WasmCallBuiltinThroughJumptable_Lambda, Assembler_3cdf, Assembler_728f, Assembler_9a5c,
    Assembler_GraphVisitor_242c, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c47c, GraphEmitter, ReducerBase,
    ResolveAll_Lambda, StackBottom, turboshaft_Label_12b82, turboshaft_LoopLabel_cdac9,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, ConstOrV, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, FloatWithBits,
    OpIndex, V, V_4d42, V_Number, V_Union_HeapNumber_Undefined, WordWithBits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_unrolling_reducer::StaticCanonicalForLoopMatcher_CmpOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{
    ArraySetOp_Kind, AtomicRMWOp_BinOp, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp_Kind, ComparisonOp_Kind,
    ConstantOp_Kind, ConstantOp_Storage, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind, ConvertOp_Kind,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp_InputInterpretation, EffectHandler, FastApiCallParameters, LoadOp_Kind, NewArrayOp_Kind,
    NumericKind, ObjectIsOp_InputAssumptions, ObjectIsOp_Kind, OpEffects, SelectOp_Implementation, ShiftOp_Kind,
    Simd128LaneMemoryOp_LaneKind, Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp_Kind,
    Simd128ReplaceLaneOp_Kind, Simd128ShuffleOp_Kind, StructSetOp_Kind, SwitchOp_Case, TSCallDescriptor,
    TaggedBitcastOp_Kind, TransitionAndStoreArrayElementOp_Kind, TryChangeOp_Kind, WordBinopDeoptOnOverflowOp_Kind,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MemoryRepresentation_Enum, RegisterRepresentation, WordRepresentation,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::{BoundsCheckResult, CheckForNull};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
use crate::src::copies::lib::__utility::integer_sequence::{
    __integer_sequence_usize_0_1_2, __integer_sequence_usize_0_1_2_3, __integer_sequence_usize_0_1_2_3_4,
    __integer_sequence_usize_0_1_2_3_4_5, __integer_sequence_usize_0_1_2_3_4_5_6,
    __integer_sequence_usize_0_1_2_3_4_5_6_7_8, integer_sequence_usize_0_1_2_3_4_5,
    integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11, integer_sequence_usize_0_1_2_3_4_8db0,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::{
    __Cr___tuple_impl_522f_2522f, __Cr___tuple_impl_522f_8522f, __Cr___tuple_impl_53a8_653a8,
    __Cr___tuple_impl_53a8_c53a8, __Cr___tuple_impl_6f0c_06f0c, __Cr___tuple_impl_6f0c_96f0c, __swallow_i32,
    __tuple_impl_006f, __tuple_impl_012d, __tuple_impl_0190, __tuple_impl_021b, __tuple_impl_02cb, __tuple_impl_0343,
    __tuple_impl_03af, __tuple_impl_041f, __tuple_impl_05bc, __tuple_impl_0702, __tuple_impl_07e2, __tuple_impl_07e8,
    __tuple_impl_080f, __tuple_impl_084d, __tuple_impl_086a, __tuple_impl_08d0, __tuple_impl_093b, __tuple_impl_0992,
    __tuple_impl_0aab, __tuple_impl_0b36, __tuple_impl_0b83, __tuple_impl_0be2, __tuple_impl_0c48, __tuple_impl_0c6e,
    __tuple_impl_0cb7, __tuple_impl_0ce5, __tuple_impl_0d7d, __tuple_impl_0e62, __tuple_impl_0e6f, __tuple_impl_0e89,
    __tuple_impl_0ec9, __tuple_impl_0f0a, __tuple_impl_0f16, __tuple_impl_0fff, __tuple_impl_100f, __tuple_impl_1304,
    __tuple_impl_1384, __tuple_impl_1406, __tuple_impl_1439, __tuple_impl_150f, __tuple_impl_1599, __tuple_impl_15aa,
    __tuple_impl_1612, __tuple_impl_16a8, __tuple_impl_1734, __tuple_impl_1798, __tuple_impl_17b4, __tuple_impl_1868,
    __tuple_impl_18d2, __tuple_impl_19aa, __tuple_impl_19c5, __tuple_impl_1bde, __tuple_impl_1bf2, __tuple_impl_1c10,
    __tuple_impl_1c37, __tuple_impl_1c5d, __tuple_impl_1cb3, __tuple_impl_1cdf, __tuple_impl_1d6e, __tuple_impl_1d83,
    __tuple_impl_1d8b, __tuple_impl_1df0, __tuple_impl_1ec5, __tuple_impl_1f3a, __tuple_impl_1f50, __tuple_impl_1f7e,
    __tuple_impl_1f97, __tuple_impl_209a, __tuple_impl_2119, __tuple_impl_2158, __tuple_impl_228e, __tuple_impl_2313,
    __tuple_impl_231f, __tuple_impl_244a, __tuple_impl_2462, __tuple_impl_24b2, __tuple_impl_2512, __tuple_impl_254d,
    __tuple_impl_2555, __tuple_impl_255b, __tuple_impl_2570, __tuple_impl_2582, __tuple_impl_26b6, __tuple_impl_279c,
    __tuple_impl_279f, __tuple_impl_2860, __tuple_impl_2866, __tuple_impl_2888, __tuple_impl_2890, __tuple_impl_2a9d,
    __tuple_impl_2acd, __tuple_impl_2bd5, __tuple_impl_2c0a, __tuple_impl_2c1f, __tuple_impl_2c3a, __tuple_impl_2cff,
    __tuple_impl_2e8e, __tuple_impl_2f06, __tuple_impl_2fe9, __tuple_impl_30ef, __tuple_impl_30fc, __tuple_impl_313e,
    __tuple_impl_316b, __tuple_impl_319d, __tuple_impl_326b, __tuple_impl_32f0, __tuple_impl_32fa, __tuple_impl_3378,
    __tuple_impl_3405, __tuple_impl_3456, __tuple_impl_34c2, __tuple_impl_3546, __tuple_impl_36d1, __tuple_impl_36d7,
    __tuple_impl_36e1, __tuple_impl_3758, __tuple_impl_3821, __tuple_impl_383b, __tuple_impl_3920, __tuple_impl_392c,
    __tuple_impl_39df, __tuple_impl_3a1a, __tuple_impl_3aa7, __tuple_impl_3c54, __tuple_impl_3c5e, __tuple_impl_3ce1,
    __tuple_impl_3ce4, __tuple_impl_3d34, __tuple_impl_3e21, __tuple_impl_3e9c, __tuple_impl_3f7a, __tuple_impl_3ff0,
    __tuple_impl_4015, __tuple_impl_404d, __tuple_impl_40cf, __tuple_impl_40d2, __tuple_impl_4192, __tuple_impl_41f2,
    __tuple_impl_4267, __tuple_impl_4289, __tuple_impl_428a, __tuple_impl_42e2, __tuple_impl_4309, __tuple_impl_4369,
    __tuple_impl_4386, __tuple_impl_4418, __tuple_impl_447c, __tuple_impl_454e, __tuple_impl_4558, __tuple_impl_46e9,
    __tuple_impl_4799, __tuple_impl_4828, __tuple_impl_4876, __tuple_impl_4a04, __tuple_impl_4a8c, __tuple_impl_4bc0,
    __tuple_impl_4c9a, __tuple_impl_4cce, __tuple_impl_4d7d, __tuple_impl_4e05, __tuple_impl_4eb6, __tuple_impl_4faa,
    __tuple_impl_4fba, __tuple_impl_4fc1, __tuple_impl_4ff6, __tuple_impl_51a2, __tuple_impl_5363, __tuple_impl_5404,
    __tuple_impl_5415, __tuple_impl_5431, __tuple_impl_54e7, __tuple_impl_55c3, __tuple_impl_562f, __tuple_impl_56a1,
    __tuple_impl_56c7, __tuple_impl_5774, __tuple_impl_5822, __tuple_impl_587d, __tuple_impl_58b0, __tuple_impl_590b,
    __tuple_impl_5913, __tuple_impl_5a37, __tuple_impl_5ab2, __tuple_impl_5afd, __tuple_impl_5b6b, __tuple_impl_5bf1,
    __tuple_impl_5c20, __tuple_impl_5ccc, __tuple_impl_5e58, __tuple_impl_5ed7, __tuple_impl_5f01, __tuple_impl_5f5f,
    __tuple_impl_603a, __tuple_impl_60de, __tuple_impl_6256, __tuple_impl_62f7, __tuple_impl_63f4, __tuple_impl_6417,
    __tuple_impl_6494, __tuple_impl_664a, __tuple_impl_6690, __tuple_impl_66a8, __tuple_impl_66be, __tuple_impl_66e7,
    __tuple_impl_684f, __tuple_impl_6959, __tuple_impl_69eb, __tuple_impl_69f0, __tuple_impl_6a23, __tuple_impl_6a53,
    __tuple_impl_6af5, __tuple_impl_6cd1, __tuple_impl_6d48, __tuple_impl_6d7b, __tuple_impl_6ded, __tuple_impl_6df2,
    __tuple_impl_6dfd, __tuple_impl_6e0e, __tuple_impl_6e18, __tuple_impl_705c, __tuple_impl_715b, __tuple_impl_7230,
    __tuple_impl_73d0, __tuple_impl_7459, __tuple_impl_749f, __tuple_impl_753b, __tuple_impl_75bf, __tuple_impl_75d3,
    __tuple_impl_76e5, __tuple_impl_77cd, __tuple_impl_783e, __tuple_impl_78b5, __tuple_impl_7940, __tuple_impl_7958,
    __tuple_impl_7a25, __tuple_impl_7a89, __tuple_impl_7af9, __tuple_impl_7b18, __tuple_impl_7bb1, __tuple_impl_7cb0,
    __tuple_impl_7d64, __tuple_impl_7d8e, __tuple_impl_7ee7, __tuple_impl_7f39, __tuple_impl_7f3a, __tuple_impl_7f51,
    __tuple_impl_8036, __tuple_impl_80a6, __tuple_impl_80de, __tuple_impl_818d, __tuple_impl_824c, __tuple_impl_82ab,
    __tuple_impl_8503, __tuple_impl_8514, __tuple_impl_8545, __tuple_impl_8582, __tuple_impl_8761, __tuple_impl_876e,
    __tuple_impl_89d9, __tuple_impl_8a7a, __tuple_impl_8a92, __tuple_impl_8ca3, __tuple_impl_8d8a, __tuple_impl_8da9,
    __tuple_impl_8dc3, __tuple_impl_8e99, __tuple_impl_8f24, __tuple_impl_8f7f, __tuple_impl_9011, __tuple_impl_918a,
    __tuple_impl_91d1, __tuple_impl_92d4, __tuple_impl_93a7, __tuple_impl_93e4, __tuple_impl_941e, __tuple_impl_9520,
    __tuple_impl_954c, __tuple_impl_95ac, __tuple_impl_95f7, __tuple_impl_960a, __tuple_impl_9616, __tuple_impl_96dd,
    __tuple_impl_9777, __tuple_impl_979d, __tuple_impl_97d1, __tuple_impl_9864, __tuple_impl_9897, __tuple_impl_9997,
    __tuple_impl_9a49, __tuple_impl_9b2a, __tuple_impl_9b3e, __tuple_impl_9b4c, __tuple_impl_9ba3, __tuple_impl_9cb0,
    __tuple_impl_9d9e, __tuple_impl_9dee, __tuple_impl_9df1, __tuple_impl_9e46, __tuple_impl_9e60, __tuple_impl_9eca,
    __tuple_impl_9f3b, __tuple_impl_9f64, __tuple_impl_9fd2, __tuple_impl_a087, __tuple_impl_a0b7, __tuple_impl_a191,
    __tuple_impl_a2e7, __tuple_impl_a3db, __tuple_impl_a3dd, __tuple_impl_a4a1, __tuple_impl_a5d9, __tuple_impl_a601,
    __tuple_impl_a610, __tuple_impl_a636, __tuple_impl_a774, __tuple_impl_a861, __tuple_impl_a943, __tuple_impl_a998,
    __tuple_impl_aa76, __tuple_impl_ab07, __tuple_impl_ab79, __tuple_impl_aba6, __tuple_impl_ac1c, __tuple_impl_ac2d,
    __tuple_impl_ad00, __tuple_impl_ae24, __tuple_impl_aed4, __tuple_impl_af46, __tuple_impl_b082, __tuple_impl_b0e0,
    __tuple_impl_b197, __tuple_impl_b256, __tuple_impl_b262, __tuple_impl_b3ef, __tuple_impl_b420, __tuple_impl_b464,
    __tuple_impl_b4be, __tuple_impl_b4d1, __tuple_impl_b52c, __tuple_impl_b5a8, __tuple_impl_b6ae, __tuple_impl_b6bd,
    __tuple_impl_b6c6, __tuple_impl_b6d0, __tuple_impl_b769, __tuple_impl_b79c, __tuple_impl_b7b9, __tuple_impl_b870,
    __tuple_impl_b872, __tuple_impl_b8aa, __tuple_impl_b9f8, __tuple_impl_ba23, __tuple_impl_babb, __tuple_impl_baca,
    __tuple_impl_bc17, __tuple_impl_bc1d, __tuple_impl_bc54, __tuple_impl_bd67, __tuple_impl_bdb6, __tuple_impl_be1f,
    __tuple_impl_be7a, __tuple_impl_be8f, __tuple_impl_beb7, __tuple_impl_bf23, __tuple_impl_bff3, __tuple_impl_c087,
    __tuple_impl_c161, __tuple_impl_c1f2, __tuple_impl_c226, __tuple_impl_c2ae, __tuple_impl_c3a6, __tuple_impl_c456,
    __tuple_impl_c561, __tuple_impl_c5cc, __tuple_impl_c606, __tuple_impl_c69f, __tuple_impl_c6e2, __tuple_impl_c759,
    __tuple_impl_c7ce, __tuple_impl_c860, __tuple_impl_ca55, __tuple_impl_caa3, __tuple_impl_caab, __tuple_impl_cb49,
    __tuple_impl_cb99, __tuple_impl_cd0d, __tuple_impl_cdc2, __tuple_impl_cde5, __tuple_impl_ced4, __tuple_impl_cf06,
    __tuple_impl_cf20, __tuple_impl_cf55, __tuple_impl_cfaa, __tuple_impl_d1c2, __tuple_impl_d1e4, __tuple_impl_d211,
    __tuple_impl_d2be, __tuple_impl_d2c5, __tuple_impl_d34d, __tuple_impl_d36d, __tuple_impl_d454, __tuple_impl_d57e,
    __tuple_impl_d661, __tuple_impl_d6cc, __tuple_impl_d6d8, __tuple_impl_d759, __tuple_impl_d78a, __tuple_impl_d7c5,
    __tuple_impl_d7d3, __tuple_impl_d901, __tuple_impl_dae1, __tuple_impl_db1d, __tuple_impl_dc41, __tuple_impl_dc83,
    __tuple_impl_dd89, __tuple_impl_ddc6, __tuple_impl_df3d, __tuple_impl_df57, __tuple_impl_df85, __tuple_impl_df99,
    __tuple_impl_dfa3, __tuple_impl_dfbe, __tuple_impl_e04d, __tuple_impl_e0ca, __tuple_impl_e0ed, __tuple_impl_e19c,
    __tuple_impl_e2d1, __tuple_impl_e2ff, __tuple_impl_e3f5, __tuple_impl_e41e, __tuple_impl_e449, __tuple_impl_e497,
    __tuple_impl_e632, __tuple_impl_e6bc, __tuple_impl_e6d1, __tuple_impl_e6ff, __tuple_impl_e741, __tuple_impl_e75f,
    __tuple_impl_e7bd, __tuple_impl_e7cc, __tuple_impl_e860, __tuple_impl_e872, __tuple_impl_e8c4, __tuple_impl_e9ac,
    __tuple_impl_e9c0, __tuple_impl_ea3a, __tuple_impl_ea6a, __tuple_impl_eab2, __tuple_impl_eac2, __tuple_impl_eacb,
    __tuple_impl_eb09, __tuple_impl_eb45, __tuple_impl_eb53, __tuple_impl_eb9c, __tuple_impl_ec1d, __tuple_impl_ec35,
    __tuple_impl_ed90, __tuple_impl_ee73, __tuple_impl_eeb9, __tuple_impl_ef12, __tuple_impl_ef1b, __tuple_impl_ef7b,
    __tuple_impl_efa8, __tuple_impl_f048, __tuple_impl_f079, __tuple_impl_f29a, __tuple_impl_f2b7, __tuple_impl_f484,
    __tuple_impl_f628, __tuple_impl_f6d7, __tuple_impl_f729, __tuple_impl_f85d, __tuple_impl_f911, __tuple_impl_f916,
    __tuple_impl_f93f, __tuple_impl_f970, __tuple_impl_fa08, __tuple_impl_fa5c, __tuple_impl_faa8, __tuple_impl_fb13,
    __tuple_impl_fb86, __tuple_impl_fc10, __tuple_impl_fc55, __tuple_impl_fc86, __tuple_impl_fccc, __tuple_impl_fdf0,
    __tuple_impl_fe71, __tuple_impl_feff, __tuple_impl_ff45, __tuple_impl_ff4e, __tuple_impl_ffbf, __tuple_impl_ffca,
    get_0_HeapObjectRef_DeoptimizeReason, get_0_Register_NodeType, get_0_c739, get_0_dc11, get_0_i32_MaybeAssignedFlag,
    get_0_i32_NodeType_a47b, get_1_HeapObjectRef_DeoptimizeReason, get_1_Register_NodeType, get_1_db7f, get_1_e7a8,
    get_1_i32_MaybeAssignedFlag, get_1_i32_NodeType_af56, get_2_i32_NodeType_f6e2, get_3_i32_NodeType_15e9,
    get_4_i32_NodeType_15a6, get_5_i32_NodeType_c0c6,
};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
#[cfg(feature = "v8")]
use crate::src::heap::heap::Heap_IncrementalMarkingLimit;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::SlotType;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::BytecodeGenerator_FeedbackSlotCache_SlotKind;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::{
    MaglevAssembler, MaglevAssembler_ValueIsCompressed, MapCompare, PushArgumentsForBuiltin_Lambda, ZoneLabelRef,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::HashNode_Lambda;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, CallWithSpread_args_no_spread_Lambda,
    CheckDerivedConstructResult, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckType,
    CheckValueEqualsString, CheckedInternalizedString, CheckedObjectToIndex, ConstructWithSpread_args_no_spread_Lambda,
    DeoptFrame, FunctionEntryStackCheck, HasInPrototypeChain, Input, Int32DivideWithOverflow, Int32ModulusWithOverflow,
    Int32ToNumber, IntPtrToNumber, IsArrayLength, LoadContextSlot, LoadDictionaryField, MaybeGrowFastElements,
    MigrateMapIfNeeded, PropertyKey, ReduceInterruptBudgetForLoop, RegisterSnapshot, StoreContextSlotWithWriteBarrier,
    ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperNotCalledIfTdzHole, ToNumberOrNumeric, Uint32ToNumber, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_node_type::NodeType;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::CommonSubexpressionEliminationProcessor_TryCSE_Lambda;
#[cfg(feature = "v8")]
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(feature = "v8")]
use crate::src::objects::code::{Code, GcSafeCode};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::ByteArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, Object_Conversion};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyConstness;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_Inlineability};
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, String_};
#[cfg(feature = "v8")]
use crate::src::objects::swiss_hash_table_helpers::{BitMask_u32_16, BitMask_usize_8_3};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Smi, Tagged_TaggedIndex, internal_Tagged_c3d49,
};
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_Undefined};
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::AllocationTracker;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::StandardCharacterSet;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::{
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_code_generator::CodeGenerator_GetArgumentValuesAsTuple_Lambda;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_interpreter::{
    RawMatch_Lambda_1000, RawMatch_Lambda_1010, RawMatch_Lambda_1023, RawMatch_Lambda_1036, RawMatch_Lambda_1049,
    RawMatch_Lambda_1066, RawMatch_Lambda_1086, RawMatch_Lambda_1111, RawMatch_Lambda_585, RawMatch_Lambda_592,
    RawMatch_Lambda_600, RawMatch_Lambda_605, RawMatch_Lambda_613, RawMatch_Lambda_618, RawMatch_Lambda_623,
    RawMatch_Lambda_628, RawMatch_Lambda_633, RawMatch_Lambda_643, RawMatch_Lambda_657, RawMatch_Lambda_673,
    RawMatch_Lambda_678, RawMatch_Lambda_682, RawMatch_Lambda_687, RawMatch_Lambda_696, RawMatch_Lambda_705,
    RawMatch_Lambda_711, RawMatch_Lambda_720, RawMatch_Lambda_726, RawMatch_Lambda_736, RawMatch_Lambda_743,
    RawMatch_Lambda_751, RawMatch_Lambda_759, RawMatch_Lambda_767, RawMatch_Lambda_775, RawMatch_Lambda_783,
    RawMatch_Lambda_791, RawMatch_Lambda_799, RawMatch_Lambda_807, RawMatch_Lambda_816, RawMatch_Lambda_824,
    RawMatch_Lambda_832, RawMatch_Lambda_840, RawMatch_Lambda_848, RawMatch_Lambda_856, RawMatch_Lambda_864,
    RawMatch_Lambda_872, RawMatch_Lambda_880, RawMatch_Lambda_894, RawMatch_Lambda_908, RawMatch_Lambda_922,
    RawMatch_Lambda_937, RawMatch_Lambda_952, RawMatch_Lambda_967, RawMatch_Lambda_975, RawMatch_Lambda_983,
    RawMatch_Lambda_991,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_macro_assembler::RegExpMacroAssembler_StackCheckFlag;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::{Float32, Float64};
#[cfg(feature = "v8")]
use crate::src::utils::utils::FeedbackSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalEquality;
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types::{ArrayType, StructType};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, CanonicalValueType, HeapType, IndependentHeapType, ModuleTypeIndex, Nullability, ValueType,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModule_JumpTablesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmGlobal;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmFuncRef;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_result::ErrorThrower;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::status::Status;

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_da199<T: Copy, U: Copy>(__x: T, __y: U) -> bool { true }

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_98447(
    __x: *const __Cr_tuple_39ed7<u8>,
    __y: *const __Cr_tuple_39ed7<*mut u8>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<u8>, *const __Cr_tuple_39ed7<*mut u8>>(__x, __y)
        && *__Cr_get_T_1094_2d401::<u8>(__x) == *__Cr_get_T_1094_d3529::<*mut u8>(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_6bb1d(
    __x: *const __Cr_tuple_39ed7<u8>,
    __y: *const __Cr_tuple_39ed7<u8>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<u8>, *const __Cr_tuple_39ed7<u8>>(__x, __y)
        && *__Cr_get_T_1094_2d401::<u8>(__x) == *__Cr_get_T_1094_2d401::<u8>(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_11503(
    __x: *const __Cr_tuple_39ed7<u8>,
    __y: *const __Cr_tuple_39ed7<*const u8>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<u8>, *const __Cr_tuple_39ed7<*const u8>>(
        __x, __y,
    ) && *__Cr_get_T_1094_2d401::<u8>(__x) == *__Cr_get_T_1094_d3529::<*const u8>(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_MaybeAssignedFlag_ref_tuple_i32_ref_M_5ffb3(
    __x: *const tuple_i32_MaybeAssignedFlag,
    __y: *const tuple_i32_ref_MaybeAssignedFlag_ref,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<
        *const tuple_i32_MaybeAssignedFlag,
        *const tuple_i32_ref_MaybeAssignedFlag_ref,
    >(__x, __y)
        && *get_0_i32_MaybeAssignedFlag(__x) == *__Cr_get_tuple_i32_ref_MaybeAssignedFlag_ref_ref_1094_727c7(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_948c3(
    __x: *const tuple_i32_NodeType_3e5d,
    __y: *const tuple_i32_ref_783d,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const tuple_i32_NodeType_3e5d, *const tuple_i32_ref_783d>(__x, __y)
        && *get_0_i32_NodeType_a47b(__x) == *__Cr_get_T_1094_a25eb(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_f4983(
    __x: *const __Cr_tuple_39ed7<i32>,
    __y: *const __Cr_tuple_39ed7<*mut i32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<i32>, *const __Cr_tuple_39ed7<*mut i32>>(
        __x, __y,
    ) && *__Cr_get_T_1094_2d401::<i32>(__x) == *__Cr_get_T_1094_d3529::<*mut i32>(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_1dd1d(
    __x: *const __Cr_tuple_39ed7<i32>,
    __y: *const __Cr_tuple_39ed7<i32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<i32>, *const __Cr_tuple_39ed7<i32>>(__x, __y)
        && *__Cr_get_T_1094_2d401::<i32>(__x) == *__Cr_get_T_1094_2d401::<i32>(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_6639b(
    __x: *const __Cr_tuple_39ed7<u32>,
    __y: *const __Cr_tuple_39ed7<*const u32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<u32>, *const __Cr_tuple_39ed7<*const u32>>(
        __x, __y,
    ) && *__Cr_get_T_1094_2d401::<u32>(__x) == *__Cr_get_T_1094_d3529::<*const u32>(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_cbc99(
    __x: *const __Cr_tuple_39ed7<u32>,
    __y: *const __Cr_tuple_39ed7<*mut u32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<u32>, *const __Cr_tuple_39ed7<*mut u32>>(
        __x, __y,
    ) && *__Cr_get_T_1094_2d401::<u32>(__x) == *__Cr_get_T_1094_d3529::<*mut u32>(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_c2859(
    __x: *const __Cr_tuple_39ed7<u32>,
    __y: *const __Cr_tuple_39ed7<u32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<u32>, *const __Cr_tuple_39ed7<u32>>(__x, __y)
        && *__Cr_get_T_1094_2d401::<u32>(__x) == *__Cr_get_T_1094_2d401::<u32>(__y)
}

#[inline]
pub unsafe fn __Cr___tuple_compare_equal_T_T_291_43eef(
    __x: *const __Cr_tuple_39ed7<i32>,
    __y: *const __Cr_tuple_39ed7<*const i32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const __Cr_tuple_39ed7<i32>, *const __Cr_tuple_39ed7<*const i32>>(
        __x, __y,
    ) && *__Cr_get_T_1094_2d401::<i32>(__x) == *__Cr_get_T_1094_d3529::<*const i32>(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_HeapObjectRef_DeoptimizeReason_ref_T_291_8b07b(
    __x: *const tuple_HeapObjectRef_DeoptimizeReason,
    __y: *const tuple_a40b,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const tuple_HeapObjectRef_DeoptimizeReason, *const tuple_a40b>(__x, __y)
        && op_eq(
            (*get_0_HeapObjectRef_DeoptimizeReason(__x)).base,
            (*__Cr_get_T_1094_09ef7::<*mut HeapObjectRef, *mut DeoptimizeReason>(__y)).base,
        )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_Register_NodeType_ref_tuple_Register_ref__892a3(
    __x: *const tuple_Register_NodeType,
    __y: *const tuple_Register_ref_NodeType_ref,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const tuple_Register_NodeType, *const tuple_Register_ref_NodeType_ref>(
        __x, __y,
    ) && (*get_0_Register_NodeType(__x)).op_eq(*__Cr_get_tuple_Register_ref_NodeType_ref_ref_1094_187d1(__y))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_AssertCondition_DeoptimizeReason_ref_T_29_164b9(
    __x: *const tuple_AssertCondition_DeoptimizeReason,
    __y: *const tuple_f41c,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_da199::<*const tuple_AssertCondition_DeoptimizeReason, *const tuple_f41c>(
        __x, __y,
    ) && *get_0_dc11(__x) == *__Cr_get_T_1094_1cadf::<*mut AssertCondition, *mut DeoptimizeReason>(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_MaybeAssignedFlag_ref_tuple_i32_ref_M_9777f(
    __x: *const tuple_i32_MaybeAssignedFlag,
    __y: *const tuple_i32_ref_MaybeAssignedFlag_ref,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_MaybeAssignedFlag_ref_tuple_i32_ref_M_5ffb3(__x, __y)
        && *get_1_i32_MaybeAssignedFlag(__x) == *__Cr_get_tuple_i32_ref_MaybeAssignedFlag_ref_ref_1094_44513(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_67dfd(
    __x: *const tuple_i32_NodeType_3e5d,
    __y: *const tuple_i32_ref_783d,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_948c3(__x, __y)
        && *get_1_i32_NodeType_af56(__x) == *__Cr_get_T_1094_208cb(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_HeapObjectRef_DeoptimizeReason_ref_T_291_d6975(
    __x: *const tuple_HeapObjectRef_DeoptimizeReason,
    __y: *const tuple_a40b,
) -> bool {
    __Cr___tuple_compare_equal_tuple_HeapObjectRef_DeoptimizeReason_ref_T_291_8b07b(__x, __y)
        && *get_1_HeapObjectRef_DeoptimizeReason(__x)
            == *__Cr_get_T_1094_d1a93::<*mut HeapObjectRef, *mut DeoptimizeReason>(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_Register_NodeType_ref_tuple_Register_ref__c0ee3(
    __x: *const tuple_Register_NodeType,
    __y: *const tuple_Register_ref_NodeType_ref,
) -> bool {
    __Cr___tuple_compare_equal_tuple_Register_NodeType_ref_tuple_Register_ref__892a3(__x, __y)
        && *get_1_Register_NodeType(__x) == *__Cr_get_tuple_Register_ref_NodeType_ref_ref_1094_6ec47(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_AssertCondition_DeoptimizeReason_ref_T_29_f40ad(
    __x: *const tuple_AssertCondition_DeoptimizeReason,
    __y: *const tuple_f41c,
) -> bool {
    __Cr___tuple_compare_equal_tuple_AssertCondition_DeoptimizeReason_ref_T_29_164b9(__x, __y)
        && *get_1_e7a8(__x) == *__Cr_get_T_1094_65a4b::<*mut AssertCondition, *mut DeoptimizeReason>(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_a338b(
    __x: *const tuple_i32_NodeType_3e5d,
    __y: *const tuple_i32_ref_783d,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_67dfd(__x, __y)
        && *get_2_i32_NodeType_f6e2(__x) == *__Cr_get_T_1094_c7769(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_4473f(
    __x: *const tuple_i32_NodeType_3e5d,
    __y: *const tuple_i32_ref_783d,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_a338b(__x, __y)
        && (*get_3_i32_NodeType_15e9(__x)).op_eq(*__Cr_get_T_1094_be16d(__y))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_358ed(
    __x: *const tuple_i32_NodeType_3e5d,
    __y: *const tuple_i32_ref_783d,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_4473f(__x, __y)
        && *get_4_i32_NodeType_15a6(__x) == *__Cr_get_T_1094_81291(__y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_2b5d5(
    __x: *const tuple_i32_NodeType_3e5d,
    __y: *const tuple_i32_ref_783d,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_358ed(__x, __y)
        && op_eq_T::<MapRef>(*get_5_i32_NodeType_c0c6(__x), *__Cr_get_T_1094_78d25(__y))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_ee905<const _Ip: usize, _Hp> {
    pub __value_: _Hp,
}

pub type __tuple_leaf_0_fn_ref_0 = __Cr___tuple_leaf_ee905<0, *const Option<unsafe fn(*mut *const i8) -> bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_array_Simd128_4_ref_0 = __Cr___tuple_leaf_ee905<0, *const __Cr_array_b7f31<Simd128, 4>>;

pub type __tuple_leaf_0_pair_i32_i8_ref_0 = __Cr___tuple_leaf_ee905<0, *const pair<i32, i8>>;

pub type __tuple_leaf_0_pair_isize_i8_ref_0 = __Cr___tuple_leaf_ee905<0, *const pair<isize, i8>>;

pub type __tuple_leaf_0_pair_string_ScriptType_ref_0 = __Cr___tuple_leaf_ee905<0, *const pair<string, i32>>;

pub type __Cr___tuple_leaf_0_pair_usize_usize_ref_0_bd779 = __Cr___tuple_leaf_ee905<0, *const pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_8ec3 = __Cr___tuple_leaf_ee905<0, *const pair<*mut ValueNode, *mut ValueNode>>;

pub type __Cr___tuple_leaf_0_string_view_ref_0_bf862 =
    __Cr___tuple_leaf_ee905<0, *const basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_tuple_CopyableAny_ref_0_0d86b =
    __Cr___tuple_leaf_ee905<0, *const __Cr_tuple_39ed7<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_2fa7 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const *mut i8, *mut i8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_b696 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const i32, i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_20bb = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const f64, f64>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_6687 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const map_u32_i32, map_u32_i32>>;

#[cfg(feature = "testing")]
pub type __tuple_leaf_0_7eaf = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const string, string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_d509 =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const __Cr_tuple_ae173, __Cr_tuple_ae173>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ec1a =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_c04e =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_92b9 = __Cr___tuple_leaf_ee905<
    0,
    *const MatcherBase<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>,
>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_80d1 =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_c5a1 =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_22ee =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_8b60 =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_f5f3 =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const unordered_set_string, unordered_set_string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_9490 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const vector_i32, vector_i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_cdf0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const vector_string, vector_string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_279e = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const vector_JsType, vector_JsType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_3af4 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const vector_u16, vector_u16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_u8_ref_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_538a = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_642c = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const usize, usize>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_b2ff = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_c442 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const SourceLocation, SourceLocation>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ae87 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const BasicBlock, BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_56a2 =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const CallDescriptor, *const CallDescriptor>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_362a = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const Node_Inputs, Node_Inputs>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_d114 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const Node_Uses, Node_Uses>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_856a = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const BitMask_u32_16, BitMask_u32_16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_daac =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const BitMask_usize_8_3, BitMask_usize_8_3>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_015f = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const Status, Status>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_80d8 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<GCConfig, GCConfig>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_f64_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<f64, f64>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_f32_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<f32, f32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_i32_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<i32, i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_isize_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<isize, isize>>;

#[cfg(feature = "testing")]
pub type __tuple_leaf_0_const_MatcherBase_string_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<string, string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_434c =
    __Cr___tuple_leaf_ee905<0, *const MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_u32_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<u32, u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_usize_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<usize, usize>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_5049 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*mut Isolate, *mut Isolate>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_79a4 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<ExternalReference, ExternalReference>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_f26e = __Cr___tuple_leaf_ee905<0, *const MatcherBase<u8, u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_a0d4 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<MachineType, MachineType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_808b = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_dc05 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<FieldAccess, FieldAccess>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_3804 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_90eb = __Cr___tuple_leaf_ee905<0, *const MatcherBase<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_4df6 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<StoreRepresentation, StoreRepresentation>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_const_MatcherBase_Status_ptr_0 = __Cr___tuple_leaf_ee905<0, *const MatcherBase<Status, Status>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_JSDispatchHandle_ref_0 =
    __Cr___tuple_leaf_ee905<0, *const StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_35af = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_0345 = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_9aa1 = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_38bf = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_f1bb = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_3d65 = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_664b = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_d639 = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_b463 = __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_u32_ref_0_b8674 =
    __Cr___tuple_leaf_ee905<0, *const impl__FormattedStringPart_e418b<u32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_HeapObject_ref_0 = __Cr___tuple_leaf_ee905<0, *const Handle<HeapObject>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_ZoneCompactSet_MapRef_ref_0_14a1d =
    __Cr___tuple_leaf_ee905<0, *const ZoneCompactSet<MapRef>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Domain_Value_0 = __Cr___tuple_leaf_ee905<0, Domain<Value>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, Domain<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_267fd<U: Copy, V: Copy>(this: *mut Self) {
        Domain::<T>::dtor::<U, V>(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_373_1dc1b<U: Copy, V: Copy>(this: *mut Self, __t: *mut Domain<T>)
    where
        __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>: rt::Destroy,
    {
        Domain::<T>::ctor::<U, V>(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_8110d<U: Copy, V: Copy>(this: *mut Self, __t: *const Self)
    where
        __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>: rt::Destroy,
    {
        Domain::<T>::ctor::<U, V>(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_29d0d<U: Copy, V: Copy>(this: *mut Self, __t: *mut Self)
    where
        __Cr_unique_ptr_3dab3<TypedDomainConcept<T>, __Cr_default_delete_b7b17<TypedDomainConcept<T>>>: rt::Destroy,
    {
        Domain::<T>::ctor::<U, V>(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Domain_Simd128_0 = __Cr___tuple_leaf_ee905<0, Domain<Simd128>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, AggregateOfImpl_array_Simd128_4_f915> {
    #[inline]
    pub unsafe fn __Cr_dtor_07255(this: *mut Self) {
        AggregateOfImpl_array_Simd128_4_f915::internal_dtor_d8c51(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_array_Simd128_4_f915_ref(
        this: *mut Self,
        __t: *mut AggregateOfImpl_array_Simd128_4_f915,
    ) {
        AggregateOfImpl_array_Simd128_4_f915::internal_ctor_AggregateOfImpl_array_Simd128_4_f915_ref_dc144(
            &raw mut (*this).__value_,
            __t,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_0348b(this: *mut Self, __t: *const Self) {
        AggregateOfImpl_array_Simd128_4_f915::internal_ctor_AggregateOfImpl_array_Simd128_4_f915_ref_555e7(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_ee0e5(this: *mut Self, __t: *mut Self) {
        AggregateOfImpl_array_Simd128_4_f915::internal_ctor_AggregateOfImpl_array_Simd128_4_f915_ref_dc144(
            &raw mut (*this).__value_,
            &raw mut (*__t).__value_,
        );
    }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, AggregateOfImpl_RecursionGroup_1_5817> {
    #[inline]
    pub unsafe fn __Cr_dtor_a2619(this: *mut Self) {
        AggregateOfImpl_RecursionGroup_1_5817::internal_dtor_4a7ba(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_RecursionGroup_1_5817_ref(
        this: *mut Self,
        __t: *mut AggregateOfImpl_RecursionGroup_1_5817,
    ) {
        AggregateOfImpl_RecursionGroup_1_5817::internal_ctor_AggregateOfImpl_RecursionGroup_1_5817_ref_39567(
            &raw mut (*this).__value_,
            __t,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_4eccb(this: *mut Self, __t: *const Self) {
        AggregateOfImpl_RecursionGroup_1_5817::internal_ctor_AggregateOfImpl_RecursionGroup_1_5817_ref_cf9a8(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_30763(this: *mut Self, __t: *mut Self) {
        AggregateOfImpl_RecursionGroup_1_5817::internal_ctor_AggregateOfImpl_RecursionGroup_1_5817_ref_39567(
            &raw mut (*this).__value_,
            &raw mut (*__t).__value_,
        );
    }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ArbitraryImpl_bool> {
    #[inline]
    pub unsafe fn __Cr_dtor_1b21f(this: *mut Self) { ArbitraryImpl_bool::dtor(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_bool_ref(__t: *mut ArbitraryImpl_bool) -> Self {
        Self { __value_: ArbitraryImpl_bool::new(__t) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_0ea01(this: *mut Self, __t: *const Self) {
        ArbitraryImpl_bool::ctor(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_b775b(__t: *mut Self) -> Self {
        Self { __value_: ArbitraryImpl_bool::new(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ArbitraryImpl_i32_0 = __Cr___tuple_leaf_ee905<0, ArbitraryImpl<i32>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn __Cr_dtor_a13e1(this: *mut Self) {
        ArbitraryImpl::<i32>::internal_dtor_3c47c(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_i32_ref(this: *mut Self, __t: *mut ArbitraryImpl<i32>) {
        (*this).__value_ = ArbitraryImpl::<i32>::new_ArbitraryImpl_i32_ref(__t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_03905(this: *mut Self, __t: *const Self) {
        ArbitraryImpl::<i32>::ctor_ArbitraryImpl_i32_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_7d3cd(__t: *mut Self) -> Self {
        Self { __value_: ArbitraryImpl::<i32>::new_ArbitraryImpl_i32_ref(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ArbitraryImpl_u8_0 = __Cr___tuple_leaf_ee905<0, ArbitraryImpl<u8>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ArbitraryImpl<u8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_33abb(this: *mut Self) {
        ArbitraryImpl::<u8>::internal_dtor_619f5(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u8_ref(this: *mut Self, __t: *mut ArbitraryImpl<u8>) {
        (*this).__value_ = ArbitraryImpl::<u8>::new_ArbitraryImpl_u8_ref(__t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_c2fa5(this: *mut Self, __t: *const Self) {
        ArbitraryImpl::<u8>::ctor_ArbitraryImpl_u8_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_120d9(__t: *mut Self) -> Self {
        Self { __value_: ArbitraryImpl::<u8>::new_ArbitraryImpl_u8_ref(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ArbitraryImpl_u32_0 = __Cr___tuple_leaf_ee905<0, ArbitraryImpl<u32>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_e9445(this: *mut Self) {
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_dtor_fb196(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl_i32_ref(
        this: *mut Self,
        __t: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    ) {
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_12c47(this: *mut Self, __t: *const Self) {
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__fdb7c(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_30fd3(this: *mut Self, __t: *mut Self) {
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, BitFlagCombinationOfImpl_Flag> {
    #[inline]
    pub unsafe fn __Cr_dtor_455bf(this: *mut Self) { BitFlagCombinationOfImpl_Flag::dtor(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn ctor_BitFlagCombinationOfImpl_Flag_ref(this: *mut Self, __t: *mut BitFlagCombinationOfImpl_Flag) {
        (*this).__value_ = BitFlagCombinationOfImpl_Flag::new(__t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_269a1(this: *mut Self, __t: *const Self) {
        BitFlagCombinationOfImpl_Flag::ctor_BitFlagCombinationOfImpl_Flag_ref(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_T_4abbb(__t: *mut Self) -> Self {
        Self { __value_: BitFlagCombinationOfImpl_Flag::new(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_dtor_1124b(this: *mut Self) { CopyableAny::dtor(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(__t: *mut CopyableAny) -> Self {
        Self { __value_: CopyableAny::internal_new_CopyableAny_ref_1c830(__t) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_06193(__t: *const Self) -> Self {
        Self { __value_: CopyableAny::internal_new_CopyableAny_ref_11b81(&raw const (*__t).__value_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_96553(__t: *mut Self) -> Self {
        Self { __value_: CopyableAny::internal_new_CopyableAny_ref_1c830(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ElementOfImpl_i32_0 = __Cr___tuple_leaf_ee905<0, ElementOfImpl<i32, vector_i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ElementOfImpl_vector_u8_0 =
    __Cr___tuple_leaf_ee905<0, ElementOfImpl<vector_JsType, vector_vector_u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ElementOfImpl_vector_u16_0 =
    __Cr___tuple_leaf_ee905<0, ElementOfImpl<vector_u16, vector_vector_u16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ElementOfImpl_u32_0 = __Cr___tuple_leaf_ee905<0, ElementOfImpl<u32, vector_BigO>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_b332 =
    __Cr___tuple_leaf_ee905<0, ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize>
    __Cr___tuple_leaf_ee905<_Ip, ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_8a83d(this: *mut Self) {
        ElementOfImpl::<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>::internal_dtor_0e97a(
            &raw mut (*this).__value_,
        );
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_FuzzExtMulPairwiseTree_ref(
        this: *mut Self,
        __t: *mut ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    ) {
        (*this).__value_ = ElementOfImpl::<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>::new_ElementOfImpl_FuzzExtMulPairwiseTree_ref(__t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_3bf99(this: *mut Self, __t: *const Self) {
        ElementOfImpl::<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>::ctor_ElementOfImpl_FuzzExtMulPairwiseTree_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_e404b(__t: *mut Self) -> Self {
        Self { __value_: ElementOfImpl::<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>::new_ElementOfImpl_FuzzExtMulPairwiseTree_ref(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ElementOfImpl_ValueType_0 =
    __Cr___tuple_leaf_ee905<0, ElementOfImpl<ValueType, vector_ValueType>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ElementOfImpl_WasmOpcode> {
    #[inline]
    pub unsafe fn __Cr_dtor_b1589(this: *mut Self) { ElementOfImpl_WasmOpcode::dtor(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_WasmOpcode_ref(this: *mut Self, __t: *mut ElementOfImpl_WasmOpcode) {
        (*this).__value_ = ElementOfImpl_WasmOpcode::new(__t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_5d155(this: *mut Self, __t: *const Self) {
        ElementOfImpl_WasmOpcode::ctor_ElementOfImpl_WasmOpcode_ref(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_T_09025(__t: *mut Self) -> Self {
        Self { __value_: ElementOfImpl_WasmOpcode::new(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_InRangeImpl_i8_0 = __Cr___tuple_leaf_ee905<0, InRangeImpl<i8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_InRangeImpl_i32_0 = __Cr___tuple_leaf_ee905<0, InRangeImpl<i32>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, InRangeImpl<i32>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7c6fb(this: *mut Self) {
        InRangeImpl::<i32>::internal_dtor_48646(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_InRangeImpl_i32_ref(this: *mut Self, __t: *mut InRangeImpl<i32>) {
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_95781(this: *mut Self, __t: *const Self) {
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_e14d0(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_bb873(this: *mut Self, __t: *mut Self) {
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(
            &raw mut (*this).__value_,
            &raw mut (*__t).__value_,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<0, InRangeImpl<u8>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_929a7(this: *mut Self) {
        InRangeImpl::<u8>::internal_dtor_227f6(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_InRangeImpl_u8_ref(this: *mut Self, __t: *mut InRangeImpl<u8>) {
        InRangeImpl::<u8>::internal_ctor_InRangeImpl_u8_ref_1af5f(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_bf0d7(this: *mut Self, __t: *const Self) {
        InRangeImpl::<u8>::internal_ctor_InRangeImpl_u8_ref_b7501(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_387a9(this: *mut Self, __t: *mut Self) {
        InRangeImpl::<u8>::internal_ctor_InRangeImpl_u8_ref_1af5f(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, SequenceContainerOfImpl_string_InRangeImpl_i8> {
    #[inline]
    pub unsafe fn __Cr_dtor_d13a9(this: *mut Self) {
        SequenceContainerOfImpl_string_InRangeImpl_i8::internal_dtor_b7ad8(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_ref(
        this: *mut Self,
        __t: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
    ) {
        SequenceContainerOfImpl_string_InRangeImpl_i8::internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_efb61(this: *mut Self, __t: *const Self) {
        SequenceContainerOfImpl_string_InRangeImpl_i8::internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_50df9(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_7b187(this: *mut Self, __t: *mut Self) {
        SequenceContainerOfImpl_string_InRangeImpl_i8::internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, SequenceContainerOfImpl_vector_ValType_dc8a> {
    #[inline]
    pub unsafe fn __Cr_dtor_83719(this: *mut Self) {
        SequenceContainerOfImpl_vector_ValType_dc8a::internal_dtor_aff7e(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref(
        this: *mut Self,
        __t: *mut SequenceContainerOfImpl_vector_ValType_dc8a,
    ) {
        SequenceContainerOfImpl_vector_ValType_dc8a::internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_37cd0(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_65b59(this: *mut Self, __t: *const Self) {
        SequenceContainerOfImpl_vector_ValType_dc8a::internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_47469(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_88407(this: *mut Self, __t: *mut Self) {
        SequenceContainerOfImpl_vector_ValType_dc8a::internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_37cd0(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

pub type __tuple_leaf_0_fn_0 =
    __Cr___tuple_leaf_ee905<0, Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_3ef6 = __Cr___tuple_leaf_ee905<0, *mut __hash_map_iterator<__hash_iterator_846e>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_304a = __Cr___tuple_leaf_ee905<0, *mut __hash_map_iterator<__hash_iterator_ba9d>>;

pub type __tuple_leaf_0_array_i32_4_0 = __Cr___tuple_leaf_ee905<0, __Cr_array_b7f31<i32, 4>>;

pub type __tuple_leaf_0_array_u8_16_0 = __Cr___tuple_leaf_ee905<0, __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_0_array_u8_32_0 = __Cr___tuple_leaf_ee905<0, __Cr_array_b7f31<u8, 32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_array_Simd128_4_0 = __Cr___tuple_leaf_ee905<0, __Cr_array_b7f31<Simd128, 4>>;

impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, __Cr_list_f801f<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_6b371(this: *mut Self) {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_dtor_abdb5(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_373_2ab47(this: *mut Self, __t: *mut __Cr_list_f801f<T, allocator<T>>) {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_4486f(&raw mut (*this).__value_, __t);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_62097(this: *mut Self, __t: *const Self)
    where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_c76db(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_6874b(this: *mut Self, __t: *mut Self) {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_4486f(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_optional_CopyableAny_0 =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize>
    __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_e3405(this: *mut Self) {
        __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_dtor_255f8(
            &raw mut (*this).__value_,
        );
    }
}

pub type __tuple_leaf_0_ba6a = __Cr___tuple_leaf_ee905<0, __Cr_optional_15d95<usize>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_optional_ASTNode_0 =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>>;

pub type __tuple_leaf_0_optional_i32_0 = __Cr___tuple_leaf_ee905<0, __Cr_optional_15d95<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_optional_list_CopyableAny_0 =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>>;

pub type __tuple_leaf_0_optional_list_i32_0 =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>>;

impl<const _Ip: usize, T: Copy>
    __Cr___tuple_leaf_ee905<
        _Ip,
        __Cr_optional_695cf<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_aa633(this: *mut Self) {
        __Cr_optional_695cf::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_dtor_7e94d(&raw mut (*this).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_5940 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_6dd3, __optional_move_base_193f>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_c699 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_4a66 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_c7b7, __optional_move_base_a676>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_3718 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_c801, __optional_move_base_6a5a>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_d21b =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_aec0 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<list_24c3, __optional_move_base_7014>>;

pub type __tuple_leaf_0_optional_string_0 =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<string, __optional_move_base_string_0>>;

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_695cf<string, __optional_move_base_string_0>> {
    #[inline]
    pub unsafe fn __Cr_dtor_9e723(this: *mut Self) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).__value_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor_optional_string_ref(
        this: *mut Self,
        __t: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    ) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).__value_,
            __t,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_beab =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize>
    __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_beac9(this: *mut Self) {
        __Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_dtor_33832(
            &raw mut (*this).__value_,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_1723 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_3294 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<tuple_f893, __optional_move_base_8706>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_be22 = __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<variant_1f78, __optional_move_base_712c>>;

pub type __tuple_leaf_0_optional_vector_i32_0 =
    __Cr___tuple_leaf_ee905<0, __Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>>;

impl<const _Ip: usize, T: Copy>
    __Cr___tuple_leaf_ee905<
        _Ip,
        __Cr_optional_695cf<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_5ae63(this: *mut Self) {
        __Cr_optional_695cf::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_dtor_baffd(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_373_d64d9(
        this: *mut Self,
        __t: *mut __Cr_optional_695cf<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
    ) {
        __Cr_optional_695cf::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_T_c768d(&raw mut (*this).__value_, __t);
    }
}

pub type __tuple_leaf_0_optional_u8_0 = __Cr___tuple_leaf_ee905<0, __Cr_optional_15d95<u8>>;

pub type __tuple_leaf_0_optional_u32_0 = __Cr___tuple_leaf_ee905<0, __Cr_optional_15d95<u32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_ae86 = __Cr___tuple_leaf_ee905<
    0,
    *mut __Cr_optional_695cf<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>,
>;

pub type __tuple_leaf_0_pair_i32_i32_ref_0 = __Cr___tuple_leaf_ee905<0, *mut pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_pair_i32_String16_ref_0 = __Cr___tuple_leaf_ee905<0, *mut pair<i32, String16>>;

pub type __Cr___tuple_leaf_0_pair_usize_usize_ref_0_c3261 = __Cr___tuple_leaf_ee905<0, *mut pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type __tuple_leaf_0_pair_usize_Symbol_ptr_ref_0 = __Cr___tuple_leaf_ee905<0, *mut pair<usize, *mut Symbol>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_18bf = __Cr___tuple_leaf_ee905<0, transform_view<CallWithSpread_args_no_spread_Lambda>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_ae1c = __Cr___tuple_leaf_ee905<0, transform_view<ConstructWithSpread_args_no_spread_Lambda>>;

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, set_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_479c1(this: *mut Self) { set_i32::__Cr_dtor_92975(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn ctor_set_i32_ref(this: *mut Self, __t: *mut set_i32) {
        set_i32::ctor_T(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_b2b53(this: *mut Self, __t: *mut Self) {
        set_i32::ctor_T(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_shared_ptr_NativeModule_ref_0 =
    __Cr___tuple_leaf_ee905<0, *mut shared_ptr<NativeModule, *mut NativeModule>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_shared_ptr_NativeModule_0 =
    __Cr___tuple_leaf_ee905<0, shared_ptr<NativeModule, *mut NativeModule>>;

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, string> {
    #[inline]
    pub unsafe fn __Cr_dtor_def0b(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, __t: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_45b8f(this: *mut Self, __t: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_98abb(this: *mut Self, __t: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

pub type __Cr___tuple_leaf_0_string_view_ref_0_3029f =
    __Cr___tuple_leaf_ee905<0, *mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, tuple_CopyableAny_7dda> {
    #[inline]
    pub unsafe fn __Cr_dtor_13d8d(this: *mut Self) {
        tuple_CopyableAny_7dda::__Cr_dtor_65ed1(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny_7dda_ref(this: *mut Self, __t: *mut tuple_CopyableAny_7dda) {
        (*this).__value_ = tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(__t);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_ba463(__t: *const Self) -> Self {
        Self { __value_: tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_f57c7(&raw const (*__t).__value_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_c8a87(__t: *mut Self) -> Self {
        Self { __value_: tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_tuple_CopyableAny_ref_0_6156c =
    __Cr___tuple_leaf_ee905<0, *mut __Cr_tuple_39ed7<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_tuple_CopyableAny_0 = __Cr___tuple_leaf_ee905<0, __Cr_tuple_39ed7<CopyableAny>>;

pub type __tuple_leaf_0_6b0f = __Cr___tuple_leaf_ee905<0, __Cr_tuple_39ed7<usize>>;

impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_915ab(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_373_d78bf(__t: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self { __value_: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(__t) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_373_d439d(this: *mut Self, __t: *mut __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).__value_, __t);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_479df(this: *mut Self, __t: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_0a20f(__t: *mut Self) -> Self {
        Self { __value_: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_EmbedderStackState_0 =
    __Cr___tuple_leaf_ee905<0, Matcher<EmbedderStackState, EmbedderStackState>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_GCConfig_0 = __Cr___tuple_leaf_ee905<0, Matcher<GCConfig, GCConfig>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_f64_0 = __Cr___tuple_leaf_ee905<0, Matcher<f64, f64>>;

#[cfg(feature = "testing")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, Matcher<f64, f64>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_877c5(this: *mut Self) {
        Matcher::<f64, f64>::testing_dtor_bd852(&raw mut (*this).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_unique_ptr_IdleTask_0 =
    __Cr___tuple_leaf_ee905<0, Matcher<unique_ptr_IdleTask, unique_ptr_IdleTask>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_unique_ptr_Task_0 =
    __Cr___tuple_leaf_ee905<0, Matcher<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_usize_0 = __Cr___tuple_leaf_ee905<0, Matcher<usize, usize>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_Isolate_ptr_0 = __Cr___tuple_leaf_ee905<0, Matcher<*mut Isolate, *mut Isolate>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_Matcher_Node_ptr_0 = __Cr___tuple_leaf_ee905<0, Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "testing")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, Matcher<*mut Node, *mut Node>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_4ec55(this: *mut Self) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(&raw mut (*this).__value_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_Matcher_Node_ptr_ref_373_12117(__t: *const Matcher<*mut Node, *mut Node>) -> Self {
        Self { __value_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(__t) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_Matcher_Node_ptr_ref_373_b94ed(__t: *mut Matcher<*mut Node, *mut Node>) -> Self {
        Self { __value_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_171d8(__t) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_d537f(__t: *const Self) -> Self {
        Self {
            __value_: Matcher::<*mut Node, *mut Node>::testing_new_Matcher_Node_ptr_ref_ed5f4(
                &raw const (*__t).__value_,
            ),
        }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_c540 = __Cr___tuple_leaf_ee905<0, PolymorphicMatcher<EndsWithMatcher_string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_9c88 = __Cr___tuple_leaf_ee905<0, PolymorphicMatcher<HasSubstrMatcher_string>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, PolymorphicMatcher<HasSubstrMatcher_string>> {
    #[inline]
    pub unsafe fn __Cr_dtor_d3399(this: *mut Self) {
        PolymorphicMatcher::<HasSubstrMatcher_string>::testing_dtor_0388e(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref(
        this: *mut Self,
        __t: *const PolymorphicMatcher<HasSubstrMatcher_string>,
    ) {
        PolymorphicMatcher::<HasSubstrMatcher_string>::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_0baa4(&raw mut (*this).__value_, __t);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_EqMatcher_TryAbortResult_0 = __Cr___tuple_leaf_ee905<0, EqMatcher<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_bool_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<bool>>;

#[cfg(feature = "testing")]
impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, ParamGenerator<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_6d4fd(this: *mut Self) { ParamGenerator::<T>::dtor(&raw mut (*this).__value_); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_373_298bd(__t: *const ParamGenerator<T>) -> Self {
        Self { __value_: ParamGenerator::<T>::new(__t) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_b80fd(__t: *const Self) -> Self {
        Self { __value_: ParamGenerator::<T>::new(&raw const (*__t).__value_) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_9da49(__t: *mut Self) -> Self {
        Self { __value_: ParamGenerator::<T>::new(&raw const (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_i32_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_path_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<path>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_e37a = __Cr___tuple_leaf_ee905<0, ParamGenerator<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_ElementAccess_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<ElementAccess>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_7dd9 = __Cr___tuple_leaf_ee905<0, ParamGenerator<SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_58df =
    __Cr___tuple_leaf_ee905<0, ParamGenerator<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_PureOperator_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<PureOperator>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_1bd2 = __Cr___tuple_leaf_ee905<0, ParamGenerator<BinaryOperation>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_d720 = __Cr___tuple_leaf_ee905<0, ParamGenerator<LoadWithToInt64Extension>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_MachInst2_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<MachInst2>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_MemoryAccess_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<MemoryAccess>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_AddOrSub128_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_ArchShuffle_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_BoundedLoop_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_3209 = __Cr___tuple_leaf_ee905<0, ParamGenerator<BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_542a = __Cr___tuple_leaf_ee905<0, ParamGenerator<OverflowBinopOp>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_96ad = __Cr___tuple_leaf_ee905<0, ParamGenerator<ShuffleWithZeroInput>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_e3e1 = __Cr___tuple_leaf_ee905<0, ParamGenerator<SwizzleConstants>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamGenerator_ValueType_0 = __Cr___tuple_leaf_ee905<0, ParamGenerator<ValueType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamIterator_bool_0 = __Cr___tuple_leaf_ee905<0, ParamIterator<bool>>;

#[cfg(feature = "testing")]
impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, ParamIterator<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_cdb4b(this: *mut Self) { ParamIterator::<T>::dtor(&raw mut (*this).__value_); }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamIterator_i32_0 = __Cr___tuple_leaf_ee905<0, ParamIterator<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_889b = __Cr___tuple_leaf_ee905<0, ParamIterator<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ParamIterator_ValueType_0 = __Cr___tuple_leaf_ee905<0, ParamIterator<ValueType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_ValueArray_i32_i32_i32_0 =
    __Cr___tuple_leaf_ee905<0, internal_ValueArray_cb361<i32, FlatTupleBase_888a>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_6727 = __Cr___tuple_leaf_ee905<0, internal_ValueArray_b7f49<FlagAndName, FlatTupleBase_f06c>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_aed3 =
    __Cr___tuple_leaf_ee905<0, internal_ValueArray_b7f49<MicrotaskQueueTestConfig, FlatTupleBase_a171>>;

#[cfg(feature = "shell")]
pub type __tuple_leaf_0_Global_Promise_0 = __Cr___tuple_leaf_ee905<0, Global<Promise>>;

#[cfg(feature = "v8")]
impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, Global<T>> {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_dtor_b363d(this: *mut Self) { Global::<T>::dtor(&raw mut (*this).__value_); }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_373_1368d(this: *mut Self, __t: *mut Global<T>) {
        Global::<T>::ctor(&raw mut (*this).__value_, __t);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_77abd(this: *mut Self, __t: *mut Self) {
        Global::<T>::ctor(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_FunctionRef_fn_0 =
    __Cr___tuple_leaf_ee905<0, crate::src::base::functional::function_ref::FunctionRef<unsafe fn(usize) -> bool>>;

#[cfg(feature = "v8")]
impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, base_SmallVector_fb147<V<T>, 2, 8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_c8ecb(this: *mut Self) {
        base_SmallVector_fb147::<V<T>, 2, 8>::base_dtor_3888b(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_0eb15(this: *mut Self) {
        (*this).__value_ = rt::zeroed::<base_SmallVector_fb147<V<T>, 2, 8>>();
        base_SmallVector_fb147::<V<T>, 2, 8>::ctor::<{ base_kInlineSize_be768 }>(&raw mut (*this).__value_);
    }
}

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_SharedFlag_0 = __Cr___tuple_leaf_ee905<0, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_LazyDeoptOnThrow_0 = __Cr___tuple_leaf_ee905<0, StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Vector_u8_ref_0 = __Cr___tuple_leaf_ee905<0, *mut base_Vector_02473<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Vector_Case_0 = __Cr___tuple_leaf_ee905<0, base_Vector_02473<SwitchOp_Case>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_72cc = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_5d484 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_49187 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 11]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_654a = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_2dc04 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_4de5 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_93081 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_875a = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_10015 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_ba5a0 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_4d5df =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_1905c =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 24]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_1683 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_d0054 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_bf87 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_5e749 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_13f7d =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 2]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_e5c0 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_a23c3 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_c707 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_4229d =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_e96c9 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_57eef =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_ca06 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_6c831 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_d614 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_53111<[i8; 4]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_e46d9 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 4]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_9b9f8 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 5]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_32675 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 6]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_i8_array_0_09011 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_53111<[i8; 7]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_FormattedStringPart_i32_ref_0 =
    __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_e418b<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_FormattedStringPart_i32_0 = __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_e418b<i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_0_FormattedStringPart_u32_ref_0_f65cf =
    __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_e418b<u32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_FormattedStringPart_u32_0 = __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_e418b<u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_0_cc65 = __Cr___tuple_leaf_ee905<0, *mut impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_FormattedStringPart_usize_0 =
    __Cr___tuple_leaf_ee905<0, impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_FeedbackCell_0 = __Cr___tuple_leaf_ee905<0, Handle<FeedbackCell>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_FeedbackVector_0 = __Cr___tuple_leaf_ee905<0, Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_Name_0 = __Cr___tuple_leaf_ee905<0, Handle<Name>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_NativeContext_ref_0 = __Cr___tuple_leaf_ee905<0, *mut Handle<NativeContext>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_Object_ref_0 = __Cr___tuple_leaf_ee905<0, *mut Handle<Object>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_ScopeInfo_0 = __Cr___tuple_leaf_ee905<0, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Handle_SharedFunctionInfo_0 = __Cr___tuple_leaf_ee905<0, Handle<SharedFunctionInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_1e63 = __Cr___tuple_leaf_ee905<0, *mut MaybeDirectHandle<String_>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_TNode_JSArray_ref_0 = __Cr___tuple_leaf_ee905<0, *mut TNode<JSArray>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_TNode_Object_ref_0 = __Cr___tuple_leaf_ee905<0, *mut TNode<Object>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_TNode_OrderedHashMap_ref_0 = __Cr___tuple_leaf_ee905<0, *mut TNode<OrderedHashMap>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_TNode_OrderedHashSet_ref_0 = __Cr___tuple_leaf_ee905<0, *mut TNode<OrderedHashSet>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_TNode_RawPtrT_ref_0 = __Cr___tuple_leaf_ee905<0, *mut TNode<RawPtrT>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_TNode_JSAny_ref_0 = __Cr___tuple_leaf_ee905<0, *mut TNode<JSAny>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_TNode_JSAny_0 = __Cr___tuple_leaf_ee905<0, TNode<JSAny>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Tagged_AbstractCode_ref_0 =
    __Cr___tuple_leaf_ee905<0, *mut internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Tagged_AbstractCode_0 =
    __Cr___tuple_leaf_ee905<0, internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Tagged_Code_ref_0 =
    __Cr___tuple_leaf_ee905<0, *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Tagged_GcSafeCode_ref_0 =
    __Cr___tuple_leaf_ee905<0, *mut internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Tagged_Script_ref_0 =
    __Cr___tuple_leaf_ee905<0, *mut internal_Tagged_c3d49<Script, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_Tagged_String__ref_0 =
    __Cr___tuple_leaf_ee905<0, *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_0_ZoneCompactSet_MapRef_ref_0_91c29 =
    __Cr___tuple_leaf_ee905<0, *mut ZoneCompactSet<MapRef>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_ZoneCompactSet_MapRef_0 = __Cr___tuple_leaf_ee905<0, ZoneCompactSet<MapRef>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_ZoneList_i32_ptr_ref_0 = __Cr___tuple_leaf_ee905<0, *mut *mut ZoneList<i32>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_0_e498 = __Cr___tuple_leaf_ee905<0, *mut TypedCodeAssemblerVariable<JSArray>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_ConstOrV_Smi_Tagged_Smi_0 = __Cr___tuple_leaf_ee905<0, ConstOrV<Smi, Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_BigInt_0 = __Cr___tuple_leaf_ee905<0, V<BigInt>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Boolean_0 = __Cr___tuple_leaf_ee905<0, V<Boolean>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_HeapObject_0 = __Cr___tuple_leaf_ee905<0, V<HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_InternalizedString_0 = __Cr___tuple_leaf_ee905<0, V<InternalizedString>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Map_0 = __Cr___tuple_leaf_ee905<0, V<Map>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Object_0 = __Cr___tuple_leaf_ee905<0, V<Object>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Smi_0 = __Cr___tuple_leaf_ee905<0, V<Smi>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_String__0 = __Cr___tuple_leaf_ee905<0, V<String_>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_71cc = __Cr___tuple_leaf_ee905<0, V<Union_Smi_HeapNumber_Undefined>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_WasmFuncRef_0 = __Cr___tuple_leaf_ee905<0, V<WasmFuncRef>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Any_0 = __Cr___tuple_leaf_ee905<0, V<Any>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Float64_0 = __Cr___tuple_leaf_ee905<0, V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Word32_0 = __Cr___tuple_leaf_ee905<0, V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Word64_ref_0 = __Cr___tuple_leaf_ee905<0, *mut V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_0_V_Word64_0 = __Cr___tuple_leaf_ee905<0, V<WordWithBits<64>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_array_Simd128_3_ref_0 = __Cr___tuple_leaf_ee905<1, *const __Cr_array_b7f31<Simd128, 3>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_cb5e = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const *mut i8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_7504 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const GCConfig>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_4228 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const f64>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_6ff1 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const f32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_c1d4 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_371e = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const map_u32_i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_008b = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_73d1 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_2d78 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const unordered_set_string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_4ae4 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const vector_i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_a76d = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const vector_string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_c636 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const vector_JsType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_3c59 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const vector_u16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_b91a = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const [u32; 4]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_eb62 =
    __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const Local<crate::include::v8_value::Value>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_d1e1 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const base_Vector_d161b<i32>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_0283 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const base_Vector_02473<i32>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_b88c = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const TNode<Context>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_6cf3 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const TNode<Int32T>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_3981 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const TNode<IntPtrT>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_46a6 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const TNode<Object>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_fa52 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const TNode<Smi>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_cb2a = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const TNode<Uint32T>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_0e40 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const TNode<UintPtrT>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_f446 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const ZoneVector<*mut BasicBlock>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ea95 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const ZoneVector<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_e7cd = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_e99e = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const Node_Inputs>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_596b = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const Node_Uses>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_fd70 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const BitMask_u32_16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_c3cf = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const BitMask_usize_8_3>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_e56a = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const Status>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_fb27 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<f64>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_e386 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_fba5 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<*const *mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_6fe0 = __Cr___tuple_leaf_ee905<1, *const MatcherInterface<Status>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_f29f = __Cr___tuple_leaf_ee905<1, *const EqMatcher<*const i8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_0ca0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_f64_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<f64>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_f32_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<f32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_isize_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<isize>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_5789 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<*mut rt::c_void>>;

#[cfg(feature = "testing")]
pub type __tuple_leaf_1_const_EqMatcher_string_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_u8_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_u32_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_usize_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<usize>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_u16_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<u16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_37a4 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<*mut Isolate>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_3d05 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<Local<SharedArrayBuffer>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_91a3 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<ExternalReference>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_87d7 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<Handle<HeapObject>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ef7c = __Cr___tuple_leaf_ee905<1, *const EqMatcher<MachineType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_9753 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<TNode<Context>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_e462 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<TNode<HeapObject>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_7d85 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<TNode<IntPtrT>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_d8db = __Cr___tuple_leaf_ee905<1, *const EqMatcher<TNode<Object>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_71ad = __Cr___tuple_leaf_ee905<1, *const EqMatcher<TNode<Uint32T>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_5f9a = __Cr___tuple_leaf_ee905<1, *const EqMatcher<TNode<Word32T>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ea90 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<*mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_dd49 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<FieldAccess>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_const_EqMatcher_Node_ptr_ptr_0 = __Cr___tuple_leaf_ee905<1, *const EqMatcher<*mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_801d = __Cr___tuple_leaf_ee905<1, *const EqMatcher<StoreRepresentation>>;

pub type __tuple_leaf_1_Flags_ref_0 = __Cr___tuple_leaf_ee905<1, *const Flags<i32, i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_4655 = __Cr___tuple_leaf_ee905<1, *const impl__FormattedStringPart_53111<[i8; 5]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_1_FormattedStringPart_i32_ref_0_d52ae =
    __Cr___tuple_leaf_ee905<1, *const impl__FormattedStringPart_e418b<i32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_7c63 = __Cr___tuple_leaf_ee905<1, *const impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_OptionalObjectRef_ref_0 = __Cr___tuple_leaf_ee905<1, *const OptionalRef<ObjectRef>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Domain_Value_0 = __Cr___tuple_leaf_ee905<1, Domain<Value>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Domain_Float32_0 = __Cr___tuple_leaf_ee905<1, Domain<Float32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Domain_Simd128_0 = __Cr___tuple_leaf_ee905<1, Domain<Simd128>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_e23d = __Cr___tuple_leaf_ee905<1, Domain<FuzzExtMulPairwiseTree>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ArbitraryImpl_i32_0 = __Cr___tuple_leaf_ee905<1, ArbitraryImpl<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ArbitraryImpl_u8_0 = __Cr___tuple_leaf_ee905<1, ArbitraryImpl<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ElementOfImpl_bool_0 = __Cr___tuple_leaf_ee905<1, ElementOfImpl<bool, vector_bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ElementOfImpl_i8_0 = __Cr___tuple_leaf_ee905<1, ElementOfImpl<i8, vector_i8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_6094 = __Cr___tuple_leaf_ee905<1, ElementOfImpl<DefaultExportKind, vector_JsType>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ElementOfImpl_OpKind> {
    #[inline]
    pub unsafe fn __Cr_dtor_3670f(this: *mut Self) { ElementOfImpl_OpKind::dtor(&raw mut (*this).__value_); }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_OpKind_ref(this: *mut Self, __t: *mut ElementOfImpl_OpKind) {
        (*this).__value_ = ElementOfImpl_OpKind::new(__t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_e4e79(this: *mut Self, __t: *const Self) {
        ElementOfImpl_OpKind::ctor_ElementOfImpl_OpKind_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_new_T_a7af5(__t: *mut Self) -> Self {
        Self { __value_: ElementOfImpl_OpKind::new(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_12df =
    __Cr___tuple_leaf_ee905<1, ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_InRangeImpl_i32_0 = __Cr___tuple_leaf_ee905<1, InRangeImpl<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<1, InRangeImpl<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_InRangeImpl_u32_0 = __Cr___tuple_leaf_ee905<1, InRangeImpl<u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_4389 = __Cr___tuple_leaf_ee905<1, __bind_front_t<*mut Runtime_Watchdog, __tuple_impl_ca8d>>;

pub type __tuple_leaf_1_array_u8_16_0 = __Cr___tuple_leaf_ee905<1, __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_array_Simd128_3_0 = __Cr___tuple_leaf_ee905<1, __Cr_array_b7f31<Simd128, 3>>;

pub type __tuple_leaf_1_function_fn_0 = __Cr___tuple_leaf_ee905<1, __Cr_function_703b7<*const __policy_storage, i32>>;

pub type __tuple_leaf_1_optional_bool_0 = __Cr___tuple_leaf_ee905<1, __Cr_optional_15d95<bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_optional_CopyableAny_0 =
    __Cr___tuple_leaf_ee905<1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>>;

pub type __tuple_leaf_1_5354 = __Cr___tuple_leaf_ee905<1, __Cr_optional_15d95<usize>>;

pub type __tuple_leaf_1_optional_i32_0 = __Cr___tuple_leaf_ee905<1, __Cr_optional_15d95<i32>>;

pub type __tuple_leaf_1_c77d = __Cr___tuple_leaf_ee905<
    1,
    __Cr_optional_695cf<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>,
>;

pub type __tuple_leaf_1_optional_list_i32_0 =
    __Cr___tuple_leaf_ee905<1, __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_58ec = __Cr___tuple_leaf_ee905<1, __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>>;

pub type __tuple_leaf_1_optional_string_0 =
    __Cr___tuple_leaf_ee905<1, __Cr_optional_695cf<string, __optional_move_base_string_0>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_f9fc =
    __Cr___tuple_leaf_ee905<1, __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>>;

pub type __tuple_leaf_1_optional_u8_0 = __Cr___tuple_leaf_ee905<1, __Cr_optional_15d95<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_18c3 = __Cr___tuple_leaf_ee905<1, transform_view<ConstructWithSpread_args_no_spread_Lambda>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_1_fn_0_eb9b0 =
    __Cr___tuple_leaf_ee905<1, Option<unsafe fn(*mut string, TestParamInfo<tuple_bool_bool>)>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_1_fn_0_21505 =
    __Cr___tuple_leaf_ee905<1, Option<unsafe fn(*mut string, TestParamInfo<FlagAndName>)>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Matcher_SourceLocation_ref_0 =
    __Cr___tuple_leaf_ee905<1, Matcher<*const SourceLocation, SourceLocation>>;

#[cfg(feature = "testing")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, Matcher<*const SourceLocation, SourceLocation>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_cdfd9(this: *mut Self) {
        Matcher::<*const SourceLocation, SourceLocation>::testing_dtor_1bd60(&raw mut (*this).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Matcher_f64_0 = __Cr___tuple_leaf_ee905<1, Matcher<f64, f64>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Matcher_u32_0 = __Cr___tuple_leaf_ee905<1, Matcher<u32, u32>>;

#[cfg(feature = "testing")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, Matcher<u32, u32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_d9ac7(this: *mut Self) {
        Matcher::<u32, u32>::testing_dtor_004e8(&raw mut (*this).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Matcher_Node_ptr_0 = __Cr___tuple_leaf_ee905<1, Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_719e = __Cr___tuple_leaf_ee905<1, PolymorphicMatcher<HasSubstrMatcher_string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_EqMatcher_TryAbortResult_0 = __Cr___tuple_leaf_ee905<1, EqMatcher<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamGenerator_bool_0 = __Cr___tuple_leaf_ee905<1, ParamGenerator<bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamGenerator_i32_0 = __Cr___tuple_leaf_ee905<1, ParamGenerator<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_907d = __Cr___tuple_leaf_ee905<1, ParamGenerator<tuple_016c>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamGenerator_MachineType_0 = __Cr___tuple_leaf_ee905<1, ParamGenerator<MachineType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_c356 = __Cr___tuple_leaf_ee905<1, ParamGenerator<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamGenerator_TestCaseData_0 = __Cr___tuple_leaf_ee905<1, ParamGenerator<TestCaseData>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamIterator_bool_0 = __Cr___tuple_leaf_ee905<1, ParamIterator<bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamIterator_i32_0 = __Cr___tuple_leaf_ee905<1, ParamIterator<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_b171 = __Cr___tuple_leaf_ee905<1, ParamIterator<tuple_016c>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamIterator_MachineType_0 = __Cr___tuple_leaf_ee905<1, ParamIterator<MachineType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ee27 = __Cr___tuple_leaf_ee905<1, ParamIterator<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ParamIterator_TestCaseData_0 = __Cr___tuple_leaf_ee905<1, ParamIterator<TestCaseData>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_ValueArray_bool_bool_0 =
    __Cr___tuple_leaf_ee905<1, internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_a9bb =
    __Cr___tuple_leaf_ee905<1, internal_ValueArray_a8cdf<WriteBarrierKind, FlatTupleBase_15f7>>;

#[cfg(feature = "shell")]
pub type __tuple_leaf_1_Global_Message_0 = __Cr___tuple_leaf_ee905<1, Global<Message>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Local_Context_ref_0 =
    __Cr___tuple_leaf_ee905<1, *mut Local<crate::include::v8_context::Context>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Local_Object_0 = __Cr___tuple_leaf_ee905<1, Local<crate::include::v8_object::Object>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_Local_SharedArrayBuffer_0 = __Cr___tuple_leaf_ee905<1, Local<SharedArrayBuffer>>;

pub type __tuple_leaf_1_CheckMapsFlags_0 = __Cr___tuple_leaf_ee905<1, Flags<u8, u8>>;

pub type __tuple_leaf_1_Flags_0 = __Cr___tuple_leaf_ee905<1, Flags<i32, i32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_SharedFlag_0 = __Cr___tuple_leaf_ee905<1, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_LazyDeoptOnThrow_0 = __Cr___tuple_leaf_ee905<1, StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_575c = __Cr___tuple_leaf_ee905<1, *mut impl__FormattedStringPart_53111<[i8; 5]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_FormattedStringPart_i8_array_0 =
    __Cr___tuple_leaf_ee905<1, impl__FormattedStringPart_53111<[i8; 5]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_1_FormattedStringPart_i32_ref_0_20dea =
    __Cr___tuple_leaf_ee905<1, *mut impl__FormattedStringPart_e418b<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_1_FormattedStringPart_i32_0 = __Cr___tuple_leaf_ee905<1, impl__FormattedStringPart_e418b<i32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_FormattedStringPart_u32_ref_0 =
    __Cr___tuple_leaf_ee905<1, *mut impl__FormattedStringPart_e418b<u32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_FormattedStringPart_u32_0 = __Cr___tuple_leaf_ee905<1, impl__FormattedStringPart_e418b<u32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_fdd8 = __Cr___tuple_leaf_ee905<1, *mut impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_FormattedStringPart_usize_0 =
    __Cr___tuple_leaf_ee905<1, impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_ByteArray_0 = __Cr___tuple_leaf_ee905<1, Handle<ByteArray>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_FeedbackCell_0 = __Cr___tuple_leaf_ee905<1, Handle<FeedbackCell>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_FeedbackVector_ref_0 = __Cr___tuple_leaf_ee905<1, *mut Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_0651 = __Cr___tuple_leaf_ee905<1, *mut Handle<InternalizedString>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_InternalizedString_0 = __Cr___tuple_leaf_ee905<1, Handle<InternalizedString>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_Name_ref_0 = __Cr___tuple_leaf_ee905<1, *mut Handle<Name>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_Name_0 = __Cr___tuple_leaf_ee905<1, Handle<Name>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_Object_ref_0 = __Cr___tuple_leaf_ee905<1, *mut Handle<Object>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_Handle_ScopeInfo_ref_0 = __Cr___tuple_leaf_ee905<1, *mut Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_a82d = __Cr___tuple_leaf_ee905<1, *mut Handle<SharedFunctionInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_MaybeHandle_Map_0 = __Cr___tuple_leaf_ee905<1, MaybeHandle<Map>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_MaybeHandle_Object_ref_0 = __Cr___tuple_leaf_ee905<1, *mut MaybeHandle<Object>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_TNode_BoolT_ref_0 = __Cr___tuple_leaf_ee905<1, *mut TNode<BoolT>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_TNode_Boolean_ref_0 = __Cr___tuple_leaf_ee905<1, *mut TNode<Boolean>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_TNode_FixedArrayBase_ref_0 = __Cr___tuple_leaf_ee905<1, *mut TNode<FixedArrayBase>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_TNode_IntPtrT_ref_0 = __Cr___tuple_leaf_ee905<1, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_TNode_IntPtrT_0 = __Cr___tuple_leaf_ee905<1, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_TNode_Map_ref_0 = __Cr___tuple_leaf_ee905<1, *mut TNode<Map>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_TNode_Map_0 = __Cr___tuple_leaf_ee905<1, TNode<Map>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_TNode_Object_ref_0 = __Cr___tuple_leaf_ee905<1, *mut TNode<Object>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_ZoneVector_u8_0 = __Cr___tuple_leaf_ee905<1, ZoneVector<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_4fea =
    __Cr___tuple_leaf_ee905<1, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_ec9d =
    __Cr___tuple_leaf_ee905<1, compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_1_967a = __Cr___tuple_leaf_ee905<1, *mut TypedCodeAssemblerVariable<FixedArrayBase>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_8a78 = __Cr___tuple_leaf_ee905<1, *mut SparseOpIndexSideTable<BlockIndex>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_BigInt_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<BigInt>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_BigInt_0 = __Cr___tuple_leaf_ee905<1, V<BigInt>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Boolean_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<Boolean>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Boolean_0 = __Cr___tuple_leaf_ee905<1, V<Boolean>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_HeapObject_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_HeapObject_0 = __Cr___tuple_leaf_ee905<1, V<HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_InternalizedString_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<InternalizedString>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_InternalizedString_0 = __Cr___tuple_leaf_ee905<1, V<InternalizedString>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Map_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<Map>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Map_0 = __Cr___tuple_leaf_ee905<1, V<Map>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Object_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<Object>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Object_0 = __Cr___tuple_leaf_ee905<1, V<Object>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Smi_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<Smi>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Smi_0 = __Cr___tuple_leaf_ee905<1, V<Smi>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_String__ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<String_>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_String__0 = __Cr___tuple_leaf_ee905<1, V<String_>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_d934 = __Cr___tuple_leaf_ee905<1, *mut V<Union_Smi_HeapNumber_Undefined>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_ba79 = __Cr___tuple_leaf_ee905<1, V<Union_Smi_HeapNumber_Undefined>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_WasmFuncRef_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<WasmFuncRef>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_WasmFuncRef_0 = __Cr___tuple_leaf_ee905<1, V<WasmFuncRef>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Any_0 = __Cr___tuple_leaf_ee905<1, V<Any>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Float64_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Float64_0 = __Cr___tuple_leaf_ee905<1, V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Word32_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Word32_0 = __Cr___tuple_leaf_ee905<1, V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Word64_ref_0 = __Cr___tuple_leaf_ee905<1, *mut V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_1_V_Word64_0 = __Cr___tuple_leaf_ee905<1, V<WordWithBits<64>>>;

#[cfg(feature = "testing")]
pub type __Cr___tuple_leaf_1_fn_0_f154c =
    __Cr___tuple_leaf_ee905<1, Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_10_InRangeImpl_i32_0 = __Cr___tuple_leaf_ee905<10, InRangeImpl<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_10_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<10, InRangeImpl<u8>>;

pub type __tuple_leaf_10_optional_i32_0 = __Cr___tuple_leaf_ee905<10, __Cr_optional_15d95<i32>>;

pub type __tuple_leaf_10_optional_u8_0 = __Cr___tuple_leaf_ee905<10, __Cr_optional_15d95<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_11_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<11, InRangeImpl<u8>>;

pub type __tuple_leaf_11_optional_bool_0 = __Cr___tuple_leaf_ee905<11, __Cr_optional_15d95<bool>>;

pub type __tuple_leaf_11_optional_u8_0 = __Cr___tuple_leaf_ee905<11, __Cr_optional_15d95<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_12_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<12, InRangeImpl<u8>>;

pub type __tuple_leaf_12_optional_u8_0 = __Cr___tuple_leaf_ee905<12, __Cr_optional_15d95<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_13_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<13, InRangeImpl<u8>>;

pub type __tuple_leaf_13_optional_u8_0 = __Cr___tuple_leaf_ee905<13, __Cr_optional_15d95<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_14_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<14, InRangeImpl<u8>>;

pub type __tuple_leaf_14_optional_u8_0 = __Cr___tuple_leaf_ee905<14, __Cr_optional_15d95<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_15_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<15, InRangeImpl<u8>>;

pub type __tuple_leaf_15_optional_u8_0 = __Cr___tuple_leaf_ee905<15, __Cr_optional_15d95<u8>>;

pub type __tuple_leaf_2_FunctionRef_fn_0 = __Cr___tuple_leaf_ee905<2, FunctionRef<unsafe fn(usize) -> bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_5505 = __Cr___tuple_leaf_ee905<2, *const impl__FormattedStringPart_53111<[i8; 11]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_d092 = __Cr___tuple_leaf_ee905<2, *const impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_57b8 = __Cr___tuple_leaf_ee905<2, *const impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_056a = __Cr___tuple_leaf_ee905<2, *const impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_b9d2 = __Cr___tuple_leaf_ee905<2, *const impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_c758 = __Cr___tuple_leaf_ee905<2, *const impl__FormattedStringPart_53111<[i8; 6]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Domain_Value_0 = __Cr___tuple_leaf_ee905<2, Domain<Value>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Domain_vector_u8_0 = __Cr___tuple_leaf_ee905<2, Domain<vector_JsType>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Domain_vector_u16_0 = __Cr___tuple_leaf_ee905<2, Domain<vector_u16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Domain_Float32_0 = __Cr___tuple_leaf_ee905<2, Domain<Float32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Domain_Simd128_0 = __Cr___tuple_leaf_ee905<2, Domain<Simd128>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_ArbitraryImpl_i32_0 = __Cr___tuple_leaf_ee905<2, ArbitraryImpl<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_ArbitraryImpl_u8_0 = __Cr___tuple_leaf_ee905<2, ArbitraryImpl<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_ElementOfImpl_Nullability_0 =
    __Cr___tuple_leaf_ee905<2, ElementOfImpl<Nullability, vector_Nullability>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_InRangeImpl_i32_0 = __Cr___tuple_leaf_ee905<2, InRangeImpl<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<2, InRangeImpl<u8>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8> {
    #[inline]
    pub unsafe fn __Cr_dtor_5af25(this: *mut Self) {
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_dtor_9e333(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8_ref(
        this: *mut Self,
        __t: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ) {
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_dfd2d(this: *mut Self, __t: *const Self) {
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_f0125(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_4b337(this: *mut Self, __t: *mut Self) {
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(&raw mut (*this).__value_, &raw mut (*__t).__value_);
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_optional_CopyableAny_0 =
    __Cr___tuple_leaf_ee905<2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>>;

pub type __tuple_leaf_2_79ee = __Cr___tuple_leaf_ee905<2, __Cr_optional_15d95<usize>>;

pub type __tuple_leaf_2_optional_i32_0 = __Cr___tuple_leaf_ee905<2, __Cr_optional_15d95<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_ac1b =
    __Cr___tuple_leaf_ee905<2, __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>>;

pub type __tuple_leaf_2_optional_vector_u8_0 =
    __Cr___tuple_leaf_ee905<2, __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>>;

pub type __tuple_leaf_2_optional_u8_0 = __Cr___tuple_leaf_ee905<2, __Cr_optional_15d95<u8>>;

pub type __tuple_leaf_2_tuple_i32_0 = __Cr___tuple_leaf_ee905<2, __Cr_tuple_39ed7<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Matcher_SourceLocation_ref_0 =
    __Cr___tuple_leaf_ee905<2, Matcher<*const SourceLocation, SourceLocation>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Matcher_u32_0 = __Cr___tuple_leaf_ee905<2, Matcher<u32, u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Matcher_Node_ptr_0 = __Cr___tuple_leaf_ee905<2, Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_d019 = __Cr___tuple_leaf_ee905<2, PolymorphicMatcher<HasSubstrMatcher_string>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_ValueArray_bool_bool_0 =
    __Cr___tuple_leaf_ee905<2, internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>>;

#[cfg(feature = "shell")]
pub type __tuple_leaf_2_Global_Value_0 = __Cr___tuple_leaf_ee905<2, Global<crate::include::v8_value::Value>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_SharedFlag_0 = __Cr___tuple_leaf_ee905<2, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_LazyDeoptOnThrow_0 = __Cr___tuple_leaf_ee905<2, StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Vector_EffectHandler_0 = __Cr___tuple_leaf_ee905<2, base_Vector_02473<EffectHandler>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_3a19 = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 11]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_16282 =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 11]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_3818 = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_c9eb3 =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_ba4f = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_e1cf2 =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_c7cb = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 24]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_77dea =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 24]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_d647 = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_24792 =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_d4a7 = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_185d9 =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_baf1 = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_9fb25 =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_9993 = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 6]>>;

#[cfg(feature = "unittests")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_22d8f =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 6]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_895b = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_53111<[i8; 7]>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_2_FormattedStringPart_i8_array_0_37eca =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_53111<[i8; 7]>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_c88d = __Cr___tuple_leaf_ee905<2, *mut impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_FormattedStringPart_usize_0 =
    __Cr___tuple_leaf_ee905<2, impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_ByteArray_0 = __Cr___tuple_leaf_ee905<2, Handle<ByteArray>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_BytecodeArray_0 = __Cr___tuple_leaf_ee905<2, Handle<BytecodeArray>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_FeedbackCell_ref_0 = __Cr___tuple_leaf_ee905<2, *mut Handle<FeedbackCell>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_FeedbackVector_0 = __Cr___tuple_leaf_ee905<2, Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_FunctionTemplateInfo_0 = __Cr___tuple_leaf_ee905<2, Handle<FunctionTemplateInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_HeapObject_0 = __Cr___tuple_leaf_ee905<2, Handle<HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_Name_ref_0 = __Cr___tuple_leaf_ee905<2, *mut Handle<Name>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_Name_0 = __Cr___tuple_leaf_ee905<2, Handle<Name>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Handle_Object_0 = __Cr___tuple_leaf_ee905<2, Handle<Object>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_0358 = __Cr___tuple_leaf_ee905<2, Handle<ObjectBoilerplateDescription>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_2_Handle_Smi_0 = __Cr___tuple_leaf_ee905<2, Handle<Smi>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_Handle_String__0 = __Cr___tuple_leaf_ee905<2, Handle<String_>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_MaybeHandle_Map_0 = __Cr___tuple_leaf_ee905<2, MaybeHandle<Map>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_2_TNode_IntPtrT_ref_0 = __Cr___tuple_leaf_ee905<2, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type __tuple_leaf_2_TNode_IntPtrT_0 = __Cr___tuple_leaf_ee905<2, TNode<IntPtrT>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_ZoneVector_u8_0 = __Cr___tuple_leaf_ee905<2, ZoneVector<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_653e =
    __Cr___tuple_leaf_ee905<2, compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_8238 =
    __Cr___tuple_leaf_ee905<2, compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_V_Word32_ref_0 = __Cr___tuple_leaf_ee905<2, *mut V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_V_Word32_0 = __Cr___tuple_leaf_ee905<2, V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_V_Word64_ref_0 = __Cr___tuple_leaf_ee905<2, *mut V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_2_V_Word64_0 = __Cr___tuple_leaf_ee905<2, V<WordWithBits<64>>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_array_Simd128_4_ref_0 = __Cr___tuple_leaf_ee905<3, *const __Cr_array_b7f31<Simd128, 4>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_8994 = __Cr___tuple_leaf_ee905<3, *const impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_5402 = __Cr___tuple_leaf_ee905<3, *const internal_PerThreadAssertScopeEmpty_a2f5d<false>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_Domain_Value_0 = __Cr___tuple_leaf_ee905<3, Domain<Value>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_Domain_Simd128_0 = __Cr___tuple_leaf_ee905<3, Domain<Simd128>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_ArbitraryImpl_i32_0 = __Cr___tuple_leaf_ee905<3, ArbitraryImpl<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_ArbitraryImpl_u8_0 = __Cr___tuple_leaf_ee905<3, ArbitraryImpl<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_f048 = __Cr___tuple_leaf_ee905<3, FilterImpl<vector_FuzzBinopOp>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<3, InRangeImpl<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_array_Simd128_4_0 = __Cr___tuple_leaf_ee905<3, __Cr_array_b7f31<Simd128, 4>>;

pub type __tuple_leaf_3_optional_bool_0 = __Cr___tuple_leaf_ee905<3, __Cr_optional_15d95<bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_optional_CopyableAny_0 =
    __Cr___tuple_leaf_ee905<3, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>>;

pub type __tuple_leaf_3_ad5a = __Cr___tuple_leaf_ee905<3, __Cr_optional_15d95<usize>>;

pub type __tuple_leaf_3_optional_i32_0 = __Cr___tuple_leaf_ee905<3, __Cr_optional_15d95<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_a586 =
    __Cr___tuple_leaf_ee905<3, __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_a731 = __Cr___tuple_leaf_ee905<3, __Cr_optional_695cf<tuple_225c, __optional_move_base_6f27>>;

pub type __tuple_leaf_3_optional_u8_0 = __Cr___tuple_leaf_ee905<3, __Cr_optional_15d95<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_9a54 = __Cr___tuple_leaf_ee905<3, transform_view<CallWithSpread_args_no_spread_Lambda>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_Matcher_Node_ptr_0 = __Cr___tuple_leaf_ee905<3, Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_3_b626 = __Cr___tuple_leaf_ee905<3, PolymorphicMatcher<HasSubstrMatcher_string>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_SharedFlag_0 = __Cr___tuple_leaf_ee905<3, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_FormattedStringPart_u32_ref_0 =
    __Cr___tuple_leaf_ee905<3, *mut impl__FormattedStringPart_e418b<u32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_FormattedStringPart_u32_0 = __Cr___tuple_leaf_ee905<3, impl__FormattedStringPart_e418b<u32>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_f5a4 = __Cr___tuple_leaf_ee905<3, *mut impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_FormattedStringPart_usize_0 =
    __Cr___tuple_leaf_ee905<3, impl__FormattedStringPart_e418b<usize>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_Handle_BytecodeArray_ref_0 = __Cr___tuple_leaf_ee905<3, *mut Handle<BytecodeArray>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_Handle_BytecodeArray_0 = __Cr___tuple_leaf_ee905<3, Handle<BytecodeArray>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_Handle_FeedbackVector_ref_0 = __Cr___tuple_leaf_ee905<3, *mut Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_Handle_FeedbackVector_0 = __Cr___tuple_leaf_ee905<3, Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_7c57 = __Cr___tuple_leaf_ee905<3, *mut Handle<FunctionTemplateInfo>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_Handle_HeapObject_ref_0 = __Cr___tuple_leaf_ee905<3, *mut Handle<HeapObject>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_Handle_Name_ref_0 = __Cr___tuple_leaf_ee905<3, *mut Handle<Name>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_4a00 = __Cr___tuple_leaf_ee905<3, *mut Handle<ObjectBoilerplateDescription>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_Handle_String__ref_0 = __Cr___tuple_leaf_ee905<3, *mut Handle<String_>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_ZoneVector_u8_0 = __Cr___tuple_leaf_ee905<3, ZoneVector<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_V_Word32_ref_0 = __Cr___tuple_leaf_ee905<3, *mut V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_3_V_Word32_0 = __Cr___tuple_leaf_ee905<3, V<WordWithBits<32>>>;

pub type __Cr___tuple_leaf_4_array_u8_16_ref_0_2235a = __Cr___tuple_leaf_ee905<4, *const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_4_array_Simd128_2_ref_0 = __Cr___tuple_leaf_ee905<4, *const __Cr_array_b7f31<Simd128, 2>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_4_1aba =
    __Cr___tuple_leaf_ee905<4, *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_4_Handle_FeedbackVector_ref_0_ee1b4 =
    __Cr___tuple_leaf_ee905<4, *const Handle<FeedbackVector>>;

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, AggregateOfImpl_array_u8_16_0_89f1> {
    #[inline]
    pub unsafe fn __Cr_dtor_3605b(this: *mut Self) {
        AggregateOfImpl_array_u8_16_0_89f1::dtor(&raw mut (*this).__value_);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_array_u8_16_0_89f1_ref(
        this: *mut Self,
        __t: *mut AggregateOfImpl_array_u8_16_0_89f1,
    ) {
        AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
            &raw mut (*this).__value_,
            __t,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_93a21(this: *mut Self, __t: *const Self) {
        AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_b75d7(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_fcc31(this: *mut Self, __t: *mut Self) {
        AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
            &raw mut (*this).__value_,
            &raw mut (*__t).__value_,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_leaf_4_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<4, InRangeImpl<u8>>;

pub type __Cr___tuple_leaf_4_array_u8_16_ref_0_c604f = __Cr___tuple_leaf_ee905<4, *mut __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_4_array_u8_16_0 = __Cr___tuple_leaf_ee905<4, __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_4_array_Simd128_2_0 = __Cr___tuple_leaf_ee905<4, __Cr_array_b7f31<Simd128, 2>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_4_bfd4 = __Cr___tuple_leaf_ee905<4, __Cr_optional_695cf<list_db77, __optional_move_base_a606>>;

pub type __tuple_leaf_4_optional_u8_0 = __Cr___tuple_leaf_ee905<4, __Cr_optional_15d95<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_4_339c = __Cr___tuple_leaf_ee905<4, *mut transform_view<CallWithSpread_args_no_spread_Lambda>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_4_0661 =
    __Cr___tuple_leaf_ee905<4, *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_4_7549 =
    __Cr___tuple_leaf_ee905<4, __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_4_LazyDeoptOnThrow_0 = __Cr___tuple_leaf_ee905<4, StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_4_0c56 = __Cr___tuple_leaf_ee905<4, *mut impl__FormattedStringPart_53111<[i8; 2]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_4_FormattedStringPart_i8_array_0 =
    __Cr___tuple_leaf_ee905<4, impl__FormattedStringPart_53111<[i8; 2]>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_4_Handle_BytecodeArray_ref_0 = __Cr___tuple_leaf_ee905<4, *mut Handle<BytecodeArray>>;

#[cfg(feature = "v8")]
pub type __Cr___tuple_leaf_4_Handle_FeedbackVector_ref_0_c3dce =
    __Cr___tuple_leaf_ee905<4, *mut Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_4_Handle_FeedbackVector_0 = __Cr___tuple_leaf_ee905<4, Handle<FeedbackVector>>;

pub type __Cr___tuple_leaf_5_array_u8_16_ref_0_bb107 = __Cr___tuple_leaf_ee905<5, *const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_5_6b94 = __Cr___tuple_leaf_ee905<
    5,
    *const __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_5_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<5, InRangeImpl<u8>>;

pub type __Cr___tuple_leaf_5_array_u8_16_ref_0_ca6ee = __Cr___tuple_leaf_ee905<5, *mut __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_5_array_u8_16_0 = __Cr___tuple_leaf_ee905<5, __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_5_optional_u8_0 = __Cr___tuple_leaf_ee905<5, __Cr_optional_15d95<u8>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_5_64c3 = __Cr___tuple_leaf_ee905<
    5,
    *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_5_be6c = __Cr___tuple_leaf_ee905<
    5,
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_5_Handle_FeedbackVector_ref_0 = __Cr___tuple_leaf_ee905<5, *mut Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_5_Handle_FeedbackVector_0 = __Cr___tuple_leaf_ee905<5, Handle<FeedbackVector>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_5_OptionalMapRef_ref_0 = __Cr___tuple_leaf_ee905<5, *mut OptionalRef<MapRef>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_5_OptionalMapRef_0 = __Cr___tuple_leaf_ee905<5, OptionalRef<MapRef>>;

pub type __Cr___tuple_leaf_6_array_u8_16_ref_0_9a081 = __Cr___tuple_leaf_ee905<6, *const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_6_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<6, InRangeImpl<u8>>;

pub type __Cr___tuple_leaf_6_array_u8_16_ref_0_9ef77 = __Cr___tuple_leaf_ee905<6, *mut __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_6_array_u8_16_0 = __Cr___tuple_leaf_ee905<6, __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_6_optional_u8_0 = __Cr___tuple_leaf_ee905<6, __Cr_optional_15d95<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_6_optional_Register_0 = __Cr___tuple_leaf_ee905<6, __Cr_optional_15d95<Register>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_6_dad1 = __Cr___tuple_leaf_ee905<6, transform_view<ConstructWithSpread_args_no_spread_Lambda>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_6_Handle_FeedbackVector_ref_0 = __Cr___tuple_leaf_ee905<6, *mut Handle<FeedbackVector>>;

pub type __Cr___tuple_leaf_7_array_u8_16_ref_0_48f88 = __Cr___tuple_leaf_ee905<7, *const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_7_InRangeImpl_i32_0 = __Cr___tuple_leaf_ee905<7, InRangeImpl<i32>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_7_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<7, InRangeImpl<u8>>;

pub type __Cr___tuple_leaf_7_array_u8_16_ref_0_85c8b = __Cr___tuple_leaf_ee905<7, *mut __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_7_array_u8_16_0 = __Cr___tuple_leaf_ee905<7, __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_7_optional_i32_0 = __Cr___tuple_leaf_ee905<7, __Cr_optional_15d95<i32>>;

pub type __tuple_leaf_7_optional_u8_0 = __Cr___tuple_leaf_ee905<7, __Cr_optional_15d95<u8>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_7_optional_Register_ref_0 = __Cr___tuple_leaf_ee905<7, *mut __Cr_optional_15d95<Register>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_7_optional_Register_0 = __Cr___tuple_leaf_ee905<7, __Cr_optional_15d95<Register>>;

#[cfg(feature = "v8")]
pub type __tuple_leaf_7_9069 =
    __Cr___tuple_leaf_ee905<7, *mut transform_view<ConstructWithSpread_args_no_spread_Lambda>>;

pub type __Cr___tuple_leaf_8_array_u8_16_ref_0_da2a2 = __Cr___tuple_leaf_ee905<8, *const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_8_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<8, InRangeImpl<u8>>;

pub type __Cr___tuple_leaf_8_array_u8_16_ref_0_eb2de = __Cr___tuple_leaf_ee905<8, *mut __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_8_array_u8_16_0 = __Cr___tuple_leaf_ee905<8, __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_8_optional_bool_0 = __Cr___tuple_leaf_ee905<8, __Cr_optional_15d95<bool>>;

pub type __tuple_leaf_8_optional_u8_0 = __Cr___tuple_leaf_ee905<8, __Cr_optional_15d95<u8>>;

pub type __Cr___tuple_leaf_9_array_u8_16_ref_0_a75a7 = __Cr___tuple_leaf_ee905<9, *const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __tuple_leaf_9_InRangeImpl_u8_0 = __Cr___tuple_leaf_ee905<9, InRangeImpl<u8>>;

pub type __Cr___tuple_leaf_9_array_u8_16_ref_0_2f105 = __Cr___tuple_leaf_ee905<9, *mut __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_9_array_u8_16_0 = __Cr___tuple_leaf_ee905<9, __Cr_array_b7f31<u8, 16>>;

pub type __tuple_leaf_9_optional_u8_0 = __Cr___tuple_leaf_ee905<9, __Cr_optional_15d95<u8>>;

impl<const _Ip: usize, T: Copy>
    __Cr___tuple_leaf_ee905<
        _Ip,
        __Cr_optional_695cf<T, __Cr___optional_move_base_b371d<T, __Cr___optional_destruct_base_85709<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_5aec3() -> Self {
        Self {
            __value_: __Cr_optional_695cf::<
                T,
                __Cr___optional_move_base_b371d<T, __Cr___optional_destruct_base_85709<T>>,
            >::__Cr_new_5e35f(),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_2fd8f(this: *mut Self) {
        (*this).__value_ = __Cr_optional_695cf::<
            T,
            __Cr___optional_move_base_b371d<T, __Cr___optional_destruct_base_85709<T>>,
        >::__Cr_new_5e35f();
    }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_15d95<usize>> {
    #[inline]
    pub unsafe fn __Cr_new_66a87() -> Self { Self { __value_: __Cr_optional_15d95::<usize>::__Cr_new_2e22f() } }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_15d95<i32>> {
    #[inline]
    pub unsafe fn __Cr_new_bf5c7() -> Self { Self { __value_: __Cr_optional_15d95::<i32>::__Cr_new_fc009() } }
}

impl<T: Copy>
    __Cr___tuple_leaf_ee905<
        0,
        __Cr_optional_695cf<T, __Cr___optional_move_base_2a4f5<T, __Cr___optional_copy_base_def05<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_6bc37(this: *mut Self) {
        (*this).__value_ = __Cr_optional_695cf::<
            T,
            __Cr___optional_move_base_2a4f5<T, __Cr___optional_copy_base_def05<T>>,
        >::__Cr_new_9b70d();
    }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_15d95<u8>> {
    #[inline]
    pub unsafe fn __Cr_new_ed97f() -> Self { Self { __value_: __Cr_optional_15d95::<u8>::__Cr_new_7944d() } }
}

#[cfg(feature = "v8")]
impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, V<T>> {
    #[inline]
    pub unsafe fn __Cr_new_2e1d9() -> Self { Self { __value_: V::<T>::new() } }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, isize> {
    #[inline]
    pub unsafe fn __Cr_new_bdbdf() -> Self { Self { __value_: 0 } }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_15d95<bool>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_c45cf() -> Self { Self { __value_: __Cr_optional_15d95::<bool>::__Cr_new_0dd15() } }
}

impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, __Cr_optional_15d95<T>> {
    #[inline]
    pub unsafe fn __Cr_new_f3e63() -> Self { Self { __value_: __Cr_optional_15d95::<T>::__Cr_new_0c043() } }
}

impl<const _Ip: usize, _Hp: Copy> __Cr___tuple_leaf_ee905<_Ip, _Hp> {
    #[inline]
    pub unsafe fn __Cr_new_T_373_ff57d(__t: _Hp) -> Self { Self { __value_: __t } }

    #[inline]
    pub unsafe fn __Cr_new_T_373_45b33(__t: *mut _Hp) -> Self { Self { __value_: *__t } }

    #[inline]
    pub unsafe fn __Cr_new_T_373_7b695(__t: *const _Hp) -> Self { Self { __value_: *__t } }

    #[inline]
    pub unsafe fn __Cr_ctor_T_373_7d96d(this: *mut Self, __t: *mut _Hp) { (*this).__value_ = *__t; }

    #[inline]
    pub unsafe fn __Cr_get_6bd9f(this: *mut Self) -> _Hp { (*this).__value_ }

    #[inline]
    pub unsafe fn __Cr_get_de6a9(this: *mut Self) -> *mut _Hp { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn __Cr_get_const_30ba3(this: *const Self) -> _Hp { (*this).__value_ }

    #[inline]
    pub unsafe fn __Cr_get_const_31685(this: *const Self) -> *const _Hp { &raw const (*this).__value_ }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, *const i8> {
    #[inline]
    pub unsafe fn new_i8_array_ref<const N: usize>(__t: *const [i8; N]) -> Self { Self { __value_: __t as *const i8 } }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, Domain<Simd128>> {
    #[inline]
    pub unsafe fn ctor_Domain_Simd128_ref(this: *mut Self, __t: *mut Domain<Simd128>) {
        Domain::<Simd128>::ctor_Domain_Simd128_ref(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_89d15(this: *mut Self, __t: *const Self) {
        Domain::<Simd128>::ctor_Domain_Simd128_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_f5587(this: *mut Self, __t: *mut Self) {
        Domain::<Simd128>::ctor_Domain_Simd128_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }
}

impl<const _Ip: usize, T: Copy> __Cr___tuple_leaf_ee905<_Ip, *mut T> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref<U: Copy>(__t: U) -> Self { Self { __value_: std::ptr::null_mut::<T>() } }
}

impl<T: Copy> __Cr___tuple_leaf_ee905<0, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn __Cr_new_T_373_64b31(__t: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>) -> Self {
        Self { __value_: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(__t) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_9b0c7(__t: *mut Self) -> Self {
        Self { __value_: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(&raw mut (*__t).__value_) }
    }
}

#[cfg(feature = "testing")]
impl<T: Copy> __Cr___tuple_leaf_ee905<0, ParamGenerator<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_373_e1541(__t: *mut ParamGenerator<T>) -> Self {
        Self { __value_: ParamGenerator::<T>::new(__t) }
    }
}

#[cfg(feature = "testing")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ParamIterator<bool>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_ParamIterator_bool_ref(__t: *mut ParamIterator<bool>) -> Self {
        Self { __value_: ParamIterator::<bool>::new_ParamIterator_bool_ref(__t) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_21ca3(__t: *const Self) -> Self {
        Self { __value_: ParamIterator::<bool>::new_ParamIterator_bool_ref(&raw const (*__t).__value_) }
    }
}

#[cfg(feature = "testing")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ParamIterator<i32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_ParamIterator_i32_ref(__t: *mut ParamIterator<i32>) -> Self {
        Self { __value_: ParamIterator::<i32>::new_ParamIterator_i32_ref(__t) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_a8523(__t: *const Self) -> Self {
        Self { __value_: ParamIterator::<i32>::new_ParamIterator_i32_ref(&raw const (*__t).__value_) }
    }
}

#[cfg(feature = "v8")]
impl __tuple_leaf_0_ConstOrV_Smi_Tagged_Smi_0 {
    #[inline]
    pub unsafe fn new_V_Smi_ref(__t: V<Smi>) -> Self { Self { __value_: ConstOrV::<Smi, Tagged_Smi>::new_Smi(__t) } }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __Cr___tuple_leaf_ee905<0, ConstOrV<T, U>> {
    #[inline]
    pub unsafe fn __Cr_new_T_373_4d3d3(__t: U) -> Self { Self { __value_: ConstOrV::<T, U>::new(__t) } }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_leaf_ee905<0, ConstOrV_Float64_f64> {
    #[inline]
    pub unsafe fn new_V_Float64_ref(__t: V<FloatWithBits<64>>) -> Self {
        Self { __value_: ConstOrV_Float64_f64::new_Float64(__t) }
    }
}

#[cfg(feature = "v8")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ConstOrV_Word32_u32> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_373_94577(__t: i32) -> Self {
        Self { __value_: ConstOrV_Word32_u32::new(__t as u32) }
    }

    #[inline]
    pub unsafe fn new_V_Word32_ref(__t: V<WordWithBits<32>>) -> Self {
        Self { __value_: ConstOrV_Word32_u32::new_Word32(__t) }
    }
}

#[cfg(feature = "v8")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ConstOrV_Word64_usize> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_373_47e45(__t: i32) -> Self {
        Self { __value_: ConstOrV_Word64_usize::new(__t as usize) }
    }

    #[inline]
    pub unsafe fn new_V_Word64_ref(__t: V<WordWithBits<64>>) -> Self {
        Self { __value_: ConstOrV_Word64_usize::new_Word64(__t) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___tuple_leaf_ee905<0, V<T>> {
    #[inline]
    pub unsafe fn __Cr_new_T_373_2069f<U: Copy>(__t: V<U>) -> Self { Self { __value_: V::<T>::new_T::<U>(__t) } }
}

#[cfg(feature = "v8")]
impl __tuple_leaf_0_V_Object_0 {
    #[inline]
    pub unsafe fn new_OpIndex_ref(__t: OpIndex) -> Self { Self { __value_: V::<Object>::new_OpIndex(__t) } }
}

#[cfg(feature = "v8")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, HeapType> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_IndependentHeapType_ref(__t: IndependentHeapType) -> Self { Self { __value_: __t.to_HeapType() } }
}

#[cfg(feature = "unittests")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, Domain<Float32>> {
    #[inline]
    pub unsafe fn ctor_Domain_Float32_ref(this: *mut Self, __t: *mut Domain<Float32>) {
        Domain::<Float32>::ctor_Domain_Float32_ref(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_ba2eb(this: *mut Self, __t: *const Self) {
        Domain::<Float32>::ctor_Domain_Float32_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_51151(this: *mut Self, __t: *mut Self) {
        Domain::<Float32>::ctor_Domain_Float32_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }
}

#[cfg(feature = "testing")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ParamIterator_SharedFlag> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_ParamIterator_SharedFlag_ref(__t: *mut ParamIterator_SharedFlag) -> Self {
        Self { __value_: ParamIterator_SharedFlag::new_ParamIterator_SharedFlag_ref(__t) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_b829f(__t: *const Self) -> Self {
        Self { __value_: ParamIterator_SharedFlag::new_ParamIterator_SharedFlag_ref(&raw const (*__t).__value_) }
    }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, usize> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_373_a07d9(__t: i32) -> Self { Self { __value_: __t as usize } }
}

#[cfg(feature = "v8")]
impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, ZoneVector<u8>> {
    #[inline]
    pub unsafe fn ctor_ZoneVector_u8_ref(this: *mut Self, __t: *mut ZoneVector<u8>) {
        ZoneVector::<u8>::internal_ctor_T_526a1(&raw mut (*this).__value_, __t);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_0f9af(this: *mut Self, __t: *const Self) {
        ZoneVector::<u8>::internal_ctor_T_c54d3(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }
}

impl<const _Ip: usize> __Cr___tuple_leaf_ee905<_Ip, list_i32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_90acb(this: *mut Self, __t: *const Self) {
        list_i32::ctor_list_i32_ref(&raw mut (*this).__value_, &raw const (*__t).__value_);
    }
}

impl<const _Ip: usize, T: Copy, U: Copy, V: Copy>
    __Cr___tuple_leaf_ee905<_Ip, __Cr_list_f801f<__Cr_tuple_273e7<T, U, V>, allocator<__Cr_tuple_273e7<T, U, V>>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_c2115(this: *mut Self, __t: *const Self)
    where
        __allocation_guard<allocator<__list_node<__Cr_tuple_273e7<T, U, V>>>, __list_node<__Cr_tuple_273e7<T, U, V>>>:
            rt::Destroy,
    {
        __Cr_list_f801f::<__Cr_tuple_273e7<T, U, V>, allocator<__Cr_tuple_273e7<T, U, V>>>::__Cr_ctor_T_f7d39(
            &raw mut (*this).__value_,
            &raw const (*__t).__value_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_94a47<const _Ip: usize, _Hp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Hp>,
}

pub type __tuple_leaf_0_integral_constant_Operand_0_1 = __Cr___tuple_leaf_94a47<0, integral_constant<i32>>;

pub type __tuple_leaf_1_integral_constant_Operand_1_1 = __Cr___tuple_leaf_94a47<1, integral_constant<i32>>;

pub type __tuple_leaf_10_4d72 = __Cr___tuple_leaf_94a47<10, integral_constant<i32>>;

pub type __tuple_leaf_11_7340 = __Cr___tuple_leaf_94a47<11, integral_constant<i32>>;

pub type __tuple_leaf_12_54b7 = __Cr___tuple_leaf_94a47<12, integral_constant<i32>>;

pub type __tuple_leaf_13_f00a = __Cr___tuple_leaf_94a47<13, integral_constant<i32>>;

pub type __tuple_leaf_14_9506 = __Cr___tuple_leaf_94a47<14, integral_constant<i32>>;

pub type __tuple_leaf_15_63c4 = __Cr___tuple_leaf_94a47<15, integral_constant<i32>>;

pub type __tuple_leaf_16_d7b3 = __Cr___tuple_leaf_94a47<16, integral_constant<i32>>;

pub type __tuple_leaf_17_7845 = __Cr___tuple_leaf_94a47<17, integral_constant<i32>>;

pub type __tuple_leaf_18_5862 = __Cr___tuple_leaf_94a47<18, integral_constant<i32>>;

pub type __tuple_leaf_19_aedb = __Cr___tuple_leaf_94a47<19, integral_constant<i32>>;

pub type __tuple_leaf_2_integral_constant_Operand_2_1 = __Cr___tuple_leaf_94a47<2, integral_constant<i32>>;

pub type __tuple_leaf_3_integral_constant_Operand_3_1 = __Cr___tuple_leaf_94a47<3, integral_constant<i32>>;

pub type __tuple_leaf_4_integral_constant_Operand_4_1 = __Cr___tuple_leaf_94a47<4, integral_constant<i32>>;

pub type __tuple_leaf_5_integral_constant_Operand_5_1 = __Cr___tuple_leaf_94a47<5, integral_constant<i32>>;

pub type __tuple_leaf_6_integral_constant_Operand_6_1 = __Cr___tuple_leaf_94a47<6, integral_constant<i32>>;

pub type __tuple_leaf_7_integral_constant_Operand_7_1 = __Cr___tuple_leaf_94a47<7, integral_constant<i32>>;

pub type __tuple_leaf_8_integral_constant_Operand_8_1 = __Cr___tuple_leaf_94a47<8, integral_constant<i32>>;

pub type __tuple_leaf_9_integral_constant_Operand_9_1 = __Cr___tuple_leaf_94a47<9, integral_constant<i32>>;

impl<const _Ip: usize, _Hp: Copy> __Cr___tuple_leaf_94a47<_Ip, _Hp> {
    #[inline]
    pub unsafe fn new<T: Copy>(__t: T) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut _Hp { this as *mut _Hp }
}

impl<const _Ip: usize> __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>> {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const integral_constant<i32> {
        this as *const integral_constant<i32>
    }
}

#[inline]
pub unsafe fn __swallow(p1: *mut i32, p2: *mut i32) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_args {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __from_tuple {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_bb629<_Tp0> {
    pub base___tuple_leaf_0_u8_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_u8_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_u8_ref_0: __Cr___tuple_leaf_ee905<2, _Tp0>,
    pub base___tuple_leaf_3_u8_ref_0: __Cr___tuple_leaf_ee905<3, _Tp0>,
    pub base___tuple_leaf_4_u8_ref_0: __Cr___tuple_leaf_ee905<4, _Tp0>,
    pub base___tuple_leaf_5_u8_ref_0: __Cr___tuple_leaf_ee905<5, _Tp0>,
    pub base___tuple_leaf_6_u8_ref_0: __Cr___tuple_leaf_ee905<6, _Tp0>,
    pub base___tuple_leaf_7_u8_ref_0: __Cr___tuple_leaf_ee905<7, _Tp0>,
    pub base___tuple_leaf_8_u8_ref_0: __Cr___tuple_leaf_ee905<8, _Tp0>,
    pub base___tuple_leaf_9_u8_ref_0: __Cr___tuple_leaf_ee905<9, _Tp0>,
    pub base___tuple_leaf_10_u8_ref_0: __Cr___tuple_leaf_ee905<10, _Tp0>,
    pub base___tuple_leaf_11_u8_ref_0: __Cr___tuple_leaf_ee905<11, _Tp0>,
    pub base___tuple_leaf_12_u8_ref_0: __Cr___tuple_leaf_ee905<12, _Tp0>,
    pub base___tuple_leaf_13_u8_ref_0: __Cr___tuple_leaf_ee905<13, _Tp0>,
    pub base___tuple_leaf_14_u8_ref_0: __Cr___tuple_leaf_ee905<14, _Tp0>,
    pub base___tuple_leaf_15_u8_ref_0: __Cr___tuple_leaf_ee905<15, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_880d1 {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_32139 {
    pub base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905<0, *mut i32>,
    pub base___tuple_leaf_1_NodeType_ref_0: __Cr___tuple_leaf_ee905<1, *mut u32>,
    pub base___tuple_leaf_2_PropertyConstness_ref_0: __Cr___tuple_leaf_ee905<2, *mut i32>,
    pub base___tuple_leaf_3_PropertyKey_ref_0: __Cr___tuple_leaf_ee905<3, *mut PropertyKey>,
    pub base___tuple_leaf_4_IsArrayLength_ref_0: __Cr___tuple_leaf_ee905<4, *mut i32>,
    pub base___tuple_leaf_5_OptionalMapRef_ref_0: __tuple_leaf_5_OptionalMapRef_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_5f673 {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_dcaa5<_Tp0, _Tp2> {
    pub base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_FormattedStringPart_usize_0: __tuple_leaf_1_FormattedStringPart_usize_0,
    pub base___tuple_leaf_2_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905<2, _Tp2>,
    pub base___tuple_leaf_3_FormattedStringPart_usize_0: __tuple_leaf_3_FormattedStringPart_usize_0,
    pub base___tuple_leaf_4_FormattedStringPart_i8_array_0: __tuple_leaf_4_FormattedStringPart_i8_array_0,
}

#[cfg(feature = "v8")]
pub type __tuple_impl_1a0d =
    __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; 26]>, impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_8d6a =
    __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; 31]>, impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_7615 =
    __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; 34]>, impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_6e365 {
    pub base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905<0, *mut bool>,
    pub base___tuple_leaf_1_V_Object_ref_0: __tuple_leaf_1_V_Object_ref_0,
    pub base___tuple_leaf_2_V_Word32_ref_0: __tuple_leaf_2_V_Word32_ref_0,
    pub base___tuple_leaf_3_V_Word32_ref_0: __tuple_leaf_3_V_Word32_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_1adcf<_Tp0> {
    pub base___tuple_leaf_0_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<2, _Tp0>,
    pub base___tuple_leaf_3_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<3, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_30883<_Tp0, _Tp2> {
    pub base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<2, _Tp2>,
    pub base___tuple_leaf_3_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<3, _Tp2>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_de887<_Tp0, _Tp3> {
    pub base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<2, _Tp0>,
    pub base___tuple_leaf_3_u8_ref_0: __Cr___tuple_leaf_ee905<3, _Tp3>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_1bf51<_Tp0> {
    pub base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_i32_ref_0: __Cr___tuple_leaf_ee905<2, _Tp0>,
    pub base___tuple_leaf_3_i32_ref_0: __Cr___tuple_leaf_ee905<3, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_2515f<_Tp0, _Tp2, _Tp3> {
    pub base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_vector_u8_ref_0: __Cr___tuple_leaf_ee905<2, _Tp2>,
    pub base___tuple_leaf_3_bool_ref_0: __Cr___tuple_leaf_ee905<3, _Tp3>,
}

pub type __tuple_impl_41d2 = __Cr___tuple_impl_2515f<*const i32, *const vector_JsType, *const bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_eb22b {
    pub base___tuple_leaf_0_Kind_ref_0: __Cr___tuple_leaf_ee905<0, *const u8>,
    pub base___tuple_leaf_1_Kind_ref_0: __Cr___tuple_leaf_ee905<1, *const u8>,
    pub base___tuple_leaf_2_Kind_ref_0: __Cr___tuple_leaf_ee905<2, *const u8>,
    pub base___tuple_leaf_3_Kind_ref_0: __Cr___tuple_leaf_ee905<3, *const u8>,
}

pub type __tuple_impl_7738 = __Cr___tuple_impl_2515f<*mut i32, *mut vector_JsType, *mut bool>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_643c1<_Tp0, _Tp2> {
    pub base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_FormattedStringPart_usize_0: __tuple_leaf_1_FormattedStringPart_usize_0,
    pub base___tuple_leaf_2_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905<2, _Tp2>,
    pub base___tuple_leaf_3_FormattedStringPart_usize_0: __tuple_leaf_3_FormattedStringPart_usize_0,
}

#[cfg(feature = "v8")]
pub type __tuple_impl_1729 =
    __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; 18]>, impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_0795 =
    __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; 26]>, impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_4860 =
    __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; 31]>, impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_72a0 =
    __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; 34]>, impl__FormattedStringPart_53111<[i8; 19]>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_f86dd<_Tp0> {
    pub base___tuple_leaf_1_i8_0: __Cr___tuple_leaf_ee905<1, i8>,
    pub base___tuple_leaf_2_i8_0: __Cr___tuple_leaf_ee905<2, i8>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_5e5c3<_Tp0> {
    pub base___tuple_leaf_1_f64_0: __Cr___tuple_leaf_ee905<1, f64>,
    pub base___tuple_leaf_2_f64_0: __Cr___tuple_leaf_ee905<2, f64>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_5ec19<_Tp0> {
    pub base___tuple_leaf_1_f32_0: __Cr___tuple_leaf_ee905<1, f32>,
    pub base___tuple_leaf_2_f32_0: __Cr___tuple_leaf_ee905<2, f32>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_48a3f<_Tp0> {
    pub base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905<1, i32>,
    pub base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905<2, i32>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_4284d<_Tp0> {
    pub base___tuple_leaf_1_i64_0: __Cr___tuple_leaf_ee905<1, i64>,
    pub base___tuple_leaf_2_i64_0: __Cr___tuple_leaf_ee905<2, i64>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_cac41<_Tp0> {
    pub base___tuple_leaf_1_isize_0: __Cr___tuple_leaf_ee905<1, isize>,
    pub base___tuple_leaf_2_isize_0: __Cr___tuple_leaf_ee905<2, isize>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_c180d<_Tp0> {
    pub base___tuple_leaf_1_i16_0: __Cr___tuple_leaf_ee905<1, i16>,
    pub base___tuple_leaf_2_i16_0: __Cr___tuple_leaf_ee905<2, i16>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_7e3bd<_Tp0> {
    pub base___tuple_leaf_1_u8_0: __Cr___tuple_leaf_ee905<1, u8>,
    pub base___tuple_leaf_2_u8_0: __Cr___tuple_leaf_ee905<2, u8>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_30c29<_Tp0> {
    pub base___tuple_leaf_1_u32_0: __Cr___tuple_leaf_ee905<1, u32>,
    pub base___tuple_leaf_2_u32_0: __Cr___tuple_leaf_ee905<2, u32>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_0e255<_Tp0> {
    pub base___tuple_leaf_1_u64_0: __Cr___tuple_leaf_ee905<1, u64>,
    pub base___tuple_leaf_2_u64_0: __Cr___tuple_leaf_ee905<2, u64>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_ac491<_Tp0> {
    pub base___tuple_leaf_1_usize_0: __Cr___tuple_leaf_ee905<1, usize>,
    pub base___tuple_leaf_2_usize_0: __Cr___tuple_leaf_ee905<2, usize>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_0261f<_Tp0> {
    pub base___tuple_leaf_1_u16_0: __Cr___tuple_leaf_ee905<1, u16>,
    pub base___tuple_leaf_2_u16_0: __Cr___tuple_leaf_ee905<2, u16>,
    pub _of: std::marker::PhantomData<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_2ef1b {
    pub base___tuple_leaf_0_i8_0: __Cr___tuple_leaf_ee905<0, i8>,
    pub base___tuple_leaf_1_i8_0: __Cr___tuple_leaf_ee905<1, i8>,
    pub base___tuple_leaf_2_i8_0: __Cr___tuple_leaf_ee905<2, i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_94789 {
    pub base___tuple_leaf_0_i8_0: __Cr___tuple_leaf_ee905<0, i8>,
    pub base___tuple_leaf_1_f64_0: __Cr___tuple_leaf_ee905<1, f64>,
    pub base___tuple_leaf_2_f64_0: __Cr___tuple_leaf_ee905<2, f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_71311<_Tp0> {
    pub base___tuple_leaf_0_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<2, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_ef43b<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
    pub base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<2, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_9d9cf<_Tp0, _Tp2> {
    pub base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_u8_ref_0: __Cr___tuple_leaf_ee905<2, _Tp2>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_0466d<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_ASTNode_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
    pub base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<2, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_35c87<_Tp0, _Tp2> {
    pub base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
    pub base___tuple_leaf_2_vector_u8_ref_0: __Cr___tuple_leaf_ee905<2, _Tp2>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_ee953<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_CheckType_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_InstanceType_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
    pub base___tuple_leaf_2_InstanceType_ref_0: __Cr___tuple_leaf_ee905<2, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_4d5b3 {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_10d9b<_Tp0, _Tp2> {
    pub base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_FormattedStringPart_usize_0: __tuple_leaf_1_FormattedStringPart_usize_0,
    pub base___tuple_leaf_2_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905<2, _Tp2>,
}

#[cfg(feature = "v8")]
pub type __tuple_impl_5d78 =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 13]>, impl__FormattedStringPart_53111<[i8; 11]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_a089 =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 13]>, impl__FormattedStringPart_53111<[i8; 24]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_b6e8 =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 13]>, impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_ff62 =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 18]>, impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_ec24 =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 26]>, impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_2438 =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 31]>, impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_e63e =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 34]>, impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_9578 =
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; 47]>, impl__FormattedStringPart_53111<[i8; 7]>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_fe733 {
    pub base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905<0, LoadOp_Kind>,
    pub base___tuple_leaf_1_TransformKind_0: __Cr___tuple_leaf_ee905<1, u8>,
    pub base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905<2, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_38c1 {
    pub base___tuple_leaf_0_FindInfo_ref_0: __Cr___tuple_leaf_ee905<0, *mut FindInfo>,
    pub base___tuple_leaf_1_2418: __Cr___tuple_leaf_ee905<1, *mut NonIterableBitMask_u32_16>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_efd79 {
    pub base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905<0, *mut bool>,
    pub base___tuple_leaf_1_V_Map_ref_0: __tuple_leaf_1_V_Map_ref_0,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_2a4e1 {
    pub base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905<0, *mut bool>,
    pub base___tuple_leaf_1_V_Word32_ref_0: __tuple_leaf_1_V_Word32_ref_0,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_ac7af {
    pub base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905<0, *mut bool>,
    pub base___tuple_leaf_1_V_Word64_ref_0: __tuple_leaf_1_V_Word64_ref_0,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_03b83 {
    pub base___tuple_leaf_0_member_0: __Cr___tuple_leaf_ee905<0, rt::MemberFn>,
    pub base___tuple_leaf_1_const_CanonicalEquality_ptr_0:
        __Cr___tuple_leaf_ee905<1, *const TypeCanonicalizer_CanonicalEquality>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_f110f {
    pub base___tuple_leaf_0_i8_0: __Cr___tuple_leaf_ee905<0, i8>,
    pub base___tuple_leaf_1_i8_0: __Cr___tuple_leaf_ee905<1, i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_373bb<_Tp0> {
    pub base___tuple_leaf_0_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_aa877<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_236c9<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_u8_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_832eb<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_f4d9d<_Tp0> {
    pub base___tuple_leaf_0_list_i32_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_list_i32_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_15775<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_string_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_de653<_Tp0> {
    pub base___tuple_leaf_0_string_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_string_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_509b5<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_vector_i32_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_27517<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_u8_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_d0445<_Tp1> {
    pub base___tuple_leaf_0_35af: __tuple_leaf_0_35af,
    pub base___tuple_leaf_1_FormattedStringPart_i32_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_ae201<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_Float64_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_97817<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_HeapObjectRef_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_c8965<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_InternalizedStringRef_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_babb9 {
    pub base___tuple_leaf_0_Kind_ref_0: __Cr___tuple_leaf_ee905<0, *const u8>,
    pub base___tuple_leaf_1_Kind_ref_0: __Cr___tuple_leaf_ee905<1, *const u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_f8c19<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_AssertCondition_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_AbortReason_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_1e567<_Tp0, _Tp1> {
    pub base___tuple_leaf_0_AssertCondition_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_d7e9b {
    pub base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905<0, *mut i32>,
    pub base___tuple_leaf_1_MaybeAssignedFlag_ref_0: __Cr___tuple_leaf_ee905<1, *mut u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_a259d {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_5ead5<_Tp1> {
    pub base___tuple_leaf_0_unique_ptr___thread_struct_0: __Cr___tuple_leaf_ee905<0, unique_ptr___thread_struct>,
    pub base___tuple_leaf_1_Lambda_0: __Cr___tuple_leaf_ee905<1, _Tp1>,
}

#[cfg(feature = "v8")]
impl<_Tp1: Copy> __Cr___tuple_impl_5ead5<_Tp1> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_dtor_005ec(
            this as *mut __Cr___tuple_leaf_ee905<0, unique_ptr___thread_struct>,
        );
    }

    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut unique_ptr___thread_struct, __args_3: *mut _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_unique_ptr___thread_struct_0:
                __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_new_T_373_64b31(__args),
            base___tuple_leaf_1_Lambda_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_45b33(__args_3),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_2bd07<_Tp0, _Tp1> {
    pub base: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub _of: std::marker::PhantomData<_Tp1>,
}

#[cfg(feature = "unittests")]
pub type __tuple_impl_1c6f = __Cr___tuple_impl_2bd07<
    ParamGenerator<path>,
    interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d8620,
>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_8b86 = __Cr___tuple_impl_2bd07<
    internal_ValueArray_b7f49<MicrotaskQueueTestConfig, FlatTupleBase_a171>,
    internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_dfa57,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_56d6 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905<0, *mut usize>,
    pub base___tuple_leaf_1___ignore_type_ref_0: __Cr___tuple_leaf_ee905<1, *const __ignore_type>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_b185 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905<0, *mut usize>,
    pub base___tuple_leaf_1_usize_ref_0: __Cr___tuple_leaf_ee905<1, *mut usize>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_ca119<_Tp0> {
    pub base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_FormattedStringPart_usize_0: __tuple_leaf_1_FormattedStringPart_usize_0,
}

#[cfg(feature = "v8")]
pub type __tuple_impl_1da5 = __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_29d1 = __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_02fc = __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_1d0a = __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_83ab = __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_dd02 = __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_7755 = __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; 47]>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_5f825<_Tp0> {
    pub base___tuple_leaf_0_Register_ref_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_Register_ref_0: __Cr___tuple_leaf_ee905<1, _Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_83883 {
    pub base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905<0, u8>,
    pub base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905<1, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_22287 {
    pub base___tuple_leaf_0_UntaggedKind_0: __Cr___tuple_leaf_ee905<0, u8>,
    pub base___tuple_leaf_1_InputAssumptions_0: __Cr___tuple_leaf_ee905<1, u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_71bcb<_Tp0> {
    pub base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905<0, _Tp0>,
    pub base___tuple_leaf_1_Kind_0: __Cr___tuple_leaf_ee905<1, u8>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_d8553 {
    pub base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905<0, u8>,
    pub base___tuple_leaf_1_FloatRepresentation_0: __Cr___tuple_leaf_ee905<1, FloatRepresentation>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_41a89 {
    pub base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905<0, u8>,
    pub base___tuple_leaf_1_LazyDeoptOnThrow_0: __tuple_leaf_1_LazyDeoptOnThrow_0,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_2503d {
    pub base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905<0, u8>,
    pub base___tuple_leaf_1_WordRepresentation_0: __Cr___tuple_leaf_ee905<1, WordRepresentation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_080bf {
    pub base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905<0, u8>,
    pub base___tuple_leaf_1_u8_0: __Cr___tuple_leaf_ee905<1, u8>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_6f517 {
    pub base___tuple_leaf_0_Register_ref_0:
        __Cr___tuple_leaf_ee905<0, *mut crate::src::interpreter::bytecode_register::Register>,
    pub base___tuple_leaf_1_NodeType_ref_0: __Cr___tuple_leaf_ee905<1, *mut u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_5e553<_Tp0> {
    pub base: __Cr___tuple_leaf_ee905<0, _Tp0>,
}

pub type __tuple_impl_b821 = __Cr___tuple_impl_5e553<*const pair<i32, i8>>;

pub type __tuple_impl_c8c3 = __Cr___tuple_impl_5e553<*const pair<isize, i8>>;

pub type __tuple_impl_e97a = __Cr___tuple_impl_5e553<*const pair<string, i32>>;

pub type __tuple_impl_0710 = __Cr___tuple_impl_5e553<*const pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_3685 = __Cr___tuple_impl_5e553<*const pair<*mut ValueNode, *mut ValueNode>>;

pub type __tuple_impl_2ced = __Cr___tuple_impl_5e553<*const basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_1d3e = __Cr___tuple_impl_5e553<*const StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_68e1 = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_a4f5 = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_fab1 = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_b29c = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_ad2d = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_8760 = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_1a31 = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_2a4f = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_0569 = __Cr___tuple_impl_5e553<*const impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_e0a3 = __Cr___tuple_impl_5e553<ElementOfImpl<ValueType, vector_ValueType>>;

pub type __tuple_impl_d7c4 = __Cr___tuple_impl_5e553<__Cr_array_b7f31<i32, 4>>;

pub type __tuple_impl_b72a = __Cr___tuple_impl_5e553<__Cr_array_b7f31<u8, 16>>;

pub type __tuple_impl_8d30 = __Cr___tuple_impl_5e553<__Cr_array_b7f31<u8, 32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_impl_44bd7 {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
pub type __tuple_impl_138b =
    __Cr___tuple_impl_5e553<__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_30b4 = __Cr___tuple_impl_5e553<__Cr_optional_695cf<list_c801, __optional_move_base_6a5a>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_5eb9 = __Cr___tuple_impl_5e553<__Cr_optional_695cf<list_24c3, __optional_move_base_7014>>;

pub type __tuple_impl_47a3 = __Cr___tuple_impl_5e553<__Cr_optional_695cf<string, __optional_move_base_string_0>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_a638 = __Cr___tuple_impl_5e553<__Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_63bc = __Cr___tuple_impl_5e553<__Cr_optional_695cf<tuple_f893, __optional_move_base_8706>>;

pub type __tuple_impl_a1bb = __Cr___tuple_impl_5e553<*mut pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_28f0 = __Cr___tuple_impl_5e553<*mut pair<i32, String16>>;

pub type __tuple_impl_b23d = __Cr___tuple_impl_5e553<*mut pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type __tuple_impl_17c9 = __Cr___tuple_impl_5e553<*mut pair<usize, *mut Symbol>>;

pub type __tuple_impl_b2d0 = __Cr___tuple_impl_5e553<*mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_e3e1 = __Cr___tuple_impl_5e553<Matcher<EmbedderStackState, EmbedderStackState>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_0507 = __Cr___tuple_impl_5e553<Matcher<GCConfig, GCConfig>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_0168 = __Cr___tuple_impl_5e553<Matcher<f64, f64>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_649e = __Cr___tuple_impl_5e553<Matcher<usize, usize>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_064f = __Cr___tuple_impl_5e553<Matcher<*mut Isolate, *mut Isolate>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_b19f = __Cr___tuple_impl_5e553<Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "testing")]
impl<T: Copy> __Cr___tuple_impl_5e553<ParamGenerator<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_b0e99(this: *mut Self) {
        __Cr___tuple_leaf_ee905::<0, ParamGenerator<T>>::__Cr_dtor_6d4fd(
            this as *mut __Cr___tuple_leaf_ee905<0, ParamGenerator<T>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new___forward_args_T_496_bca67(p1: __forward_args, __args: *mut ParamGenerator<T>) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, ParamGenerator<T>>::__Cr_new_T_373_e1541(__args) }
    }
}

#[cfg(feature = "unittests")]
pub type __tuple_impl_8135 =
    __Cr___tuple_impl_5e553<crate::src::base::functional::function_ref::FunctionRef<unsafe fn(usize) -> bool>>;

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___tuple_impl_5e553<base_SmallVector_fb147<V<T>, 2, 8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_a05eb(this: *mut Self) {
        __Cr___tuple_leaf_ee905::<0, base_SmallVector_fb147<V<T>, 2, 8>>::__Cr_dtor_c8ecb(
            this as *mut __Cr___tuple_leaf_ee905<0, base_SmallVector_fb147<V<T>, 2, 8>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___tuple_leaf_ee905::<0, base_SmallVector_fb147<V<T>, 2, 8>>::__Cr_ctor_0eb15(
            this as *mut __Cr___tuple_leaf_ee905<0, base_SmallVector_fb147<V<T>, 2, 8>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type __tuple_impl_25d7 = __Cr___tuple_impl_5e553<StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_cdb1 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_f3d4 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_ee21 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 11]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_6a27 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_8ef7 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_d489 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_f4c0 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_03b0 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_dcc2 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_e448 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_fc4c = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_37c1 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 24]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_aef4 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_fa18 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_3553 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_1aa7 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_d43e = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 2]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_f1ec = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_7eb1 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_92f9 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_6bab = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_f5e5 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_9370 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_3818 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_42d7 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_48e4 = __Cr___tuple_impl_5e553<*mut impl__FormattedStringPart_53111<[i8; 4]>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_1b4c = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 4]>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_df04 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 5]>>;

#[cfg(feature = "unittests")]
pub type __tuple_impl_2958 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 6]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_52a7 = __Cr___tuple_impl_5e553<impl__FormattedStringPart_53111<[i8; 7]>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_f7a3 = __Cr___tuple_impl_5e553<ConstOrV<Smi, Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_df98 = __Cr___tuple_impl_5e553<V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_9b84 = __Cr___tuple_impl_5e553<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __tuple_impl_c9e0 = __Cr___tuple_impl_5e553<V<WordWithBits<64>>>;

impl<T: Copy>
    __Cr___tuple_impl_5e553<
        __Cr_optional_695cf<T, __Cr___optional_move_base_b371d<T, __Cr___optional_destruct_base_85709<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_4e347() -> Self {
        Self {
            base: __Cr___tuple_leaf_ee905::<
                0,
                __Cr_optional_695cf<T, __Cr___optional_move_base_b371d<T, __Cr___optional_destruct_base_85709<T>>>,
            >::__Cr_new_5aec3(),
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___tuple_impl_5e553<V<T>> {
    #[inline]
    pub unsafe fn __Cr_new_47dad() -> Self { Self { base: __Cr___tuple_leaf_ee905::<0, V<T>>::__Cr_new_2e1d9() } }

    #[inline]
    pub unsafe fn __Cr_new___forward_args_T_496_607f1<U: Copy>(p1: __forward_args, __args: V<U>) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, V<T>>::__Cr_new_T_373_2069f::<U>(__args) }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_bb629<_Tp0> {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: _Tp0,
        __args_3: _Tp0,
        __args_4: _Tp0,
        __args_5: _Tp0,
        __args_6: _Tp0,
        __args_7: _Tp0,
        __args_8: _Tp0,
        __args_9: _Tp0,
        __args_10: _Tp0,
        __args_11: _Tp0,
        __args_12: _Tp0,
        __args_13: _Tp0,
        __args_14: _Tp0,
        __args_15: _Tp0,
        __args_16: _Tp0,
        __args_17: _Tp0,
    ) -> Self {
        Self {
            base___tuple_leaf_0_u8_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u8_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_u8_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_u8_ref_0: __Cr___tuple_leaf_ee905::<3, _Tp0>::__Cr_new_T_373_ff57d(__args_5),
            base___tuple_leaf_4_u8_ref_0: __Cr___tuple_leaf_ee905::<4, _Tp0>::__Cr_new_T_373_ff57d(__args_6),
            base___tuple_leaf_5_u8_ref_0: __Cr___tuple_leaf_ee905::<5, _Tp0>::__Cr_new_T_373_ff57d(__args_7),
            base___tuple_leaf_6_u8_ref_0: __Cr___tuple_leaf_ee905::<6, _Tp0>::__Cr_new_T_373_ff57d(__args_8),
            base___tuple_leaf_7_u8_ref_0: __Cr___tuple_leaf_ee905::<7, _Tp0>::__Cr_new_T_373_ff57d(__args_9),
            base___tuple_leaf_8_u8_ref_0: __Cr___tuple_leaf_ee905::<8, _Tp0>::__Cr_new_T_373_ff57d(__args_10),
            base___tuple_leaf_9_u8_ref_0: __Cr___tuple_leaf_ee905::<9, _Tp0>::__Cr_new_T_373_ff57d(__args_11),
            base___tuple_leaf_10_u8_ref_0: __Cr___tuple_leaf_ee905::<10, _Tp0>::__Cr_new_T_373_ff57d(__args_12),
            base___tuple_leaf_11_u8_ref_0: __Cr___tuple_leaf_ee905::<11, _Tp0>::__Cr_new_T_373_ff57d(__args_13),
            base___tuple_leaf_12_u8_ref_0: __Cr___tuple_leaf_ee905::<12, _Tp0>::__Cr_new_T_373_ff57d(__args_14),
            base___tuple_leaf_13_u8_ref_0: __Cr___tuple_leaf_ee905::<13, _Tp0>::__Cr_new_T_373_ff57d(__args_15),
            base___tuple_leaf_14_u8_ref_0: __Cr___tuple_leaf_ee905::<14, _Tp0>::__Cr_new_T_373_ff57d(__args_16),
            base___tuple_leaf_15_u8_ref_0: __Cr___tuple_leaf_ee905::<15, _Tp0>::__Cr_new_T_373_ff57d(__args_17),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_32139 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut i32,
        __args_3: *mut NodeType,
        __args_4: *mut PropertyConstness,
        __args_5: *mut PropertyKey,
        __args_6: *mut IsArrayLength,
        __args_7: *mut OptionalRef<MapRef>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905::<0, *mut i32>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_NodeType_ref_0: __Cr___tuple_leaf_ee905::<1, *mut u32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_PropertyConstness_ref_0: __Cr___tuple_leaf_ee905::<2, *mut i32>::__Cr_new_T_373_ff57d(
                __args_4,
            ),
            base___tuple_leaf_3_PropertyKey_ref_0: __Cr___tuple_leaf_ee905::<3, *mut PropertyKey>::__Cr_new_T_373_ff57d(
                __args_5,
            ),
            base___tuple_leaf_4_IsArrayLength_ref_0: __Cr___tuple_leaf_ee905::<4, *mut i32>::__Cr_new_T_373_ff57d(
                __args_6,
            ),
            base___tuple_leaf_5_OptionalMapRef_ref_0: __tuple_leaf_5_OptionalMapRef_ref_0::__Cr_new_T_373_ff57d(
                __args_7,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize>
    __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>
{
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: impl__FormattedStringPart_53111<[i8; N]>,
        __args_3: impl__FormattedStringPart_e418b<usize>,
        __args_4: impl__FormattedStringPart_53111<[i8; M]>,
        __args_5: impl__FormattedStringPart_e418b<usize>,
        __args_6: impl__FormattedStringPart_53111<[i8; 2]>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905::<
                0,
                impl__FormattedStringPart_53111<[i8; N]>,
            >::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FormattedStringPart_usize_0:
                __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905::<
                2,
                impl__FormattedStringPart_53111<[i8; M]>,
            >::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_FormattedStringPart_usize_0:
                __tuple_leaf_3_FormattedStringPart_usize_0::__Cr_new_T_373_ff57d(__args_5),
            base___tuple_leaf_4_FormattedStringPart_i8_array_0:
                __tuple_leaf_4_FormattedStringPart_i8_array_0::__Cr_new_T_373_ff57d(__args_6),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_7f51 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Register,
        __args_3: Register,
        __args_4: Handle<Name>,
        __args_5: Tagged_TaggedIndex,
        __args_6: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Register_0: __Cr___tuple_leaf_ee905::<0, Register>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Register_0: __Cr___tuple_leaf_ee905::<1, Register>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_Name_0: __tuple_leaf_2_Handle_Name_0::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<3, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_5),
            base___tuple_leaf_4_Handle_FeedbackVector_0: __tuple_leaf_4_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_6,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_4876 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Handle<Name>,
        __args_4: Input,
        __args_5: Tagged_TaggedIndex,
        __args_6: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Handle_Name_0: __tuple_leaf_1_Handle_Name_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Input_0: __Cr___tuple_leaf_ee905::<2, Input>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<3, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_5),
            base___tuple_leaf_4_Handle_FeedbackVector_0: __tuple_leaf_4_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_6,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_5822 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Input,
        __args_4: Handle<Name>,
        __args_5: Tagged_TaggedIndex,
        __args_6: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_Name_0: __tuple_leaf_2_Handle_Name_0::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<3, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_5),
            base___tuple_leaf_4_Handle_FeedbackVector_0: __tuple_leaf_4_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_6,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_fc10 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Input,
        __args_4: Input,
        __args_5: Tagged_TaggedIndex,
        __args_6: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Input_0: __Cr___tuple_leaf_ee905::<2, Input>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<3, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_5),
            base___tuple_leaf_4_Handle_FeedbackVector_0: __tuple_leaf_4_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_6,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_6e365 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut bool,
        __args_3: *mut V<Object>,
        __args_4: *mut V<WordWithBits<32>>,
        __args_5: *mut V<WordWithBits<32>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Object_ref_0: __tuple_leaf_1_V_Object_ref_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_V_Word32_ref_0: __tuple_leaf_2_V_Word32_ref_0::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_V_Word32_ref_0: __tuple_leaf_3_V_Word32_ref_0::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_62f7 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: bool,
        __args_3: V<Object>,
        __args_4: V<WordWithBits<32>>,
        __args_5: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_bool_0: __Cr___tuple_leaf_ee905::<0, bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Object_0: __tuple_leaf_1_V_Object_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_V_Word32_0: __tuple_leaf_2_V_Word32_0::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_V_Word32_0: __tuple_leaf_3_V_Word32_0::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_1adcf<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp0, __args_5: _Tp0) -> Self {
        Self {
            base___tuple_leaf_0_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<3, _Tp0>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy> __Cr___tuple_impl_30883<_Tp0, _Tp2> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp2, __args_5: _Tp2) -> Self {
        Self {
            base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
            base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<3, _Tp2>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

impl<_Tp0: Copy, _Tp3: Copy> __Cr___tuple_impl_de887<_Tp0, _Tp3> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp0, __args_5: _Tp3) -> Self {
        Self {
            base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
            base___tuple_leaf_2_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_new_T_373_ff57d(
                __args_4,
            ),
            base___tuple_leaf_3_u8_ref_0: __Cr___tuple_leaf_ee905::<3, _Tp3>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_1bf51<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp0, __args_5: _Tp0) -> Self {
        Self {
            base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_i32_ref_0: __Cr___tuple_leaf_ee905::<3, _Tp0>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy, _Tp3: Copy> __Cr___tuple_impl_2515f<_Tp0, _Tp2, _Tp3> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp2, __args_5: _Tp3) -> Self {
        Self {
            base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_vector_u8_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_bool_ref_0: __Cr___tuple_leaf_ee905::<3, _Tp3>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

impl __Cr___tuple_impl_eb22b {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *const u8,
        __args_3: *const u8,
        __args_4: *const u8,
        __args_5: *const u8,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Kind_ref_0: __Cr___tuple_leaf_ee905::<0, *const u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Kind_ref_0: __Cr___tuple_leaf_ee905::<1, *const u8>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Kind_ref_0: __Cr___tuple_leaf_ee905::<2, *const u8>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Kind_ref_0: __Cr___tuple_leaf_ee905::<3, *const u8>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_69eb {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u16, __args_3: u16, __args_4: u16, __args_5: *mut Label) -> Self {
        Self {
            base___tuple_leaf_0_u16_0: __Cr___tuple_leaf_ee905::<0, u16>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u16_0: __Cr___tuple_leaf_ee905::<1, u16>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_u16_0: __Cr___tuple_leaf_ee905::<2, u16>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Label_ptr_0: __Cr___tuple_leaf_ee905::<3, *mut Label>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize>
    __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>
{
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: impl__FormattedStringPart_53111<[i8; N]>,
        __args_3: impl__FormattedStringPart_e418b<usize>,
        __args_4: impl__FormattedStringPart_53111<[i8; M]>,
        __args_5: impl__FormattedStringPart_e418b<usize>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905::<
                0,
                impl__FormattedStringPart_53111<[i8; N]>,
            >::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FormattedStringPart_usize_0:
                __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905::<
                2,
                impl__FormattedStringPart_53111<[i8; M]>,
            >::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_FormattedStringPart_usize_0:
                __tuple_leaf_3_FormattedStringPart_usize_0::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_53a8_c53a8 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Handle<FeedbackVector>,
        __args_3: Tagged_TaggedIndex,
        __args_4: Handle<HeapObject>,
        __args_5: Tagged_Smi,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Handle_FeedbackVector_0: __tuple_leaf_0_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<1, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_HeapObject_0: __tuple_leaf_2_Handle_HeapObject_0::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Tagged_Smi_0: __Cr___tuple_leaf_ee905::<3, Tagged_Smi>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_bc17 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Handle<FeedbackVector>,
        __args_3: Tagged_TaggedIndex,
        __args_4: Handle<ObjectBoilerplateDescription>,
        __args_5: Tagged_Smi,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Handle_FeedbackVector_0: __tuple_leaf_0_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<1, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_0358: __tuple_leaf_2_0358::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Tagged_Smi_0: __Cr___tuple_leaf_ee905::<3, Tagged_Smi>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_b872 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Handle<FeedbackVector>,
        __args_3: Tagged_TaggedIndex,
        __args_4: Handle<String_>,
        __args_5: Tagged_Smi,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Handle_FeedbackVector_0: __tuple_leaf_0_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<1, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_String__0: __tuple_leaf_2_Handle_String__0::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Tagged_Smi_0: __Cr___tuple_leaf_ee905::<3, Tagged_Smi>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_c759 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Handle<Name>,
        __args_3: Input,
        __args_4: Tagged_TaggedIndex,
        __args_5: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Handle_Name_0: __tuple_leaf_0_Handle_Name_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<2, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_FeedbackVector_0: __tuple_leaf_3_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_603a {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Handle<SharedFunctionInfo>,
        __args_3: Input,
        __args_4: i32,
        __args_5: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Handle_SharedFunctionInfo_0:
                __tuple_leaf_0_Handle_SharedFunctionInfo_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_FeedbackVector_0: __tuple_leaf_3_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_279f {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Register,
        __args_3: Handle<Name>,
        __args_4: Tagged_TaggedIndex,
        __args_5: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Register_0: __Cr___tuple_leaf_ee905::<0, Register>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Handle_Name_0: __tuple_leaf_1_Handle_Name_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<2, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_FeedbackVector_0: __tuple_leaf_3_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "unittests")]
impl __tuple_impl_2ef3 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut Node,
        __args_3: *mut Node,
        __args_4: *mut Node,
        __args_5: *mut Node,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Node_ptr_0: __Cr___tuple_leaf_ee905::<0, *mut Node>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Node_ptr_0: __Cr___tuple_leaf_ee905::<1, *mut Node>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Node_ptr_0: __Cr___tuple_leaf_ee905::<2, *mut Node>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Node_ptr_0: __Cr___tuple_leaf_ee905::<3, *mut Node>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_d454 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Handle<Name>,
        __args_4: Tagged_TaggedIndex,
        __args_5: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Handle_Name_0: __tuple_leaf_1_Handle_Name_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<2, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_FeedbackVector_0: __tuple_leaf_3_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_2acd {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Tagged_TaggedIndex,
        __args_4: Tagged_TaggedIndex,
        __args_5: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<1, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<2, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_FeedbackVector_0: __tuple_leaf_3_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_ea3a {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: Input, __args_4: i32, __args_5: i32) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_i32_0: __Cr___tuple_leaf_ee905::<3, i32>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_e6d1 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Input,
        __args_4: i32,
        __args_5: Handle<BytecodeArray>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_BytecodeArray_0: __tuple_leaf_3_Handle_BytecodeArray_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_9dee {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Input,
        __args_4: i32,
        __args_5: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_FeedbackVector_0: __tuple_leaf_3_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_2512 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Input,
        __args_4: Tagged_TaggedIndex,
        __args_5: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<2, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Handle_FeedbackVector_0: __tuple_leaf_3_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_5,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_7459 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: Input, __args_4: Input, __args_5: Input) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Input_0: __Cr___tuple_leaf_ee905::<2, Input>::__Cr_new_T_373_ff57d(__args_4),
            base___tuple_leaf_3_Input_0: __Cr___tuple_leaf_ee905::<3, Input>::__Cr_new_T_373_ff57d(__args_5),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_f86dd<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: i8, __args_4: i8) -> Self {
        let mut this = Self {
            base___tuple_leaf_1_i8_0: rt::room!(__Cr___tuple_leaf_ee905<1, i8>),
            base___tuple_leaf_2_i8_0: rt::room!(__Cr___tuple_leaf_ee905<2, i8>),
            _of: std::marker::PhantomData,
        };
        _ = __Cr___tuple_leaf_94a47::<0, _Tp0>::new::<_Tp0>(__args);
        *(&raw mut this as *mut __Cr___tuple_leaf_ee905<1, i8>) =
            __Cr___tuple_leaf_ee905::<1, i8>::__Cr_new_T_373_ff57d(__args_3);
        this.base___tuple_leaf_2_i8_0 = __Cr___tuple_leaf_ee905::<2, i8>::__Cr_new_T_373_ff57d(__args_4);
        this
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_48a3f<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: i32, __args_4: i32) -> Self {
        let mut this = Self {
            base___tuple_leaf_1_i32_0: rt::room!(__Cr___tuple_leaf_ee905<1, i32>),
            base___tuple_leaf_2_i32_0: rt::room!(__Cr___tuple_leaf_ee905<2, i32>),
            _of: std::marker::PhantomData,
        };
        _ = __Cr___tuple_leaf_94a47::<0, _Tp0>::new::<_Tp0>(__args);
        *(&raw mut this as *mut __Cr___tuple_leaf_ee905<1, i32>) =
            __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3);
        this.base___tuple_leaf_2_i32_0 = __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4);
        this
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_7e3bd<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: u8, __args_4: u8) -> Self {
        let mut this = Self {
            base___tuple_leaf_1_u8_0: rt::room!(__Cr___tuple_leaf_ee905<1, u8>),
            base___tuple_leaf_2_u8_0: rt::room!(__Cr___tuple_leaf_ee905<2, u8>),
            _of: std::marker::PhantomData,
        };
        _ = __Cr___tuple_leaf_94a47::<0, _Tp0>::new::<_Tp0>(__args);
        *(&raw mut this as *mut __Cr___tuple_leaf_ee905<1, u8>) =
            __Cr___tuple_leaf_ee905::<1, u8>::__Cr_new_T_373_ff57d(__args_3);
        this.base___tuple_leaf_2_u8_0 = __Cr___tuple_leaf_ee905::<2, u8>::__Cr_new_T_373_ff57d(__args_4);
        this
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_30c29<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: u32, __args_4: u32) -> Self {
        let mut this = Self {
            base___tuple_leaf_1_u32_0: rt::room!(__Cr___tuple_leaf_ee905<1, u32>),
            base___tuple_leaf_2_u32_0: rt::room!(__Cr___tuple_leaf_ee905<2, u32>),
            _of: std::marker::PhantomData,
        };
        _ = __Cr___tuple_leaf_94a47::<0, _Tp0>::new::<_Tp0>(__args);
        *(&raw mut this as *mut __Cr___tuple_leaf_ee905<1, u32>) =
            __Cr___tuple_leaf_ee905::<1, u32>::__Cr_new_T_373_ff57d(__args_3);
        this.base___tuple_leaf_2_u32_0 = __Cr___tuple_leaf_ee905::<2, u32>::__Cr_new_T_373_ff57d(__args_4);
        this
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_0261f<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: u16, __args_4: u16) -> Self {
        let mut this = Self {
            base___tuple_leaf_1_u16_0: rt::room!(__Cr___tuple_leaf_ee905<1, u16>),
            base___tuple_leaf_2_u16_0: rt::room!(__Cr___tuple_leaf_ee905<2, u16>),
            _of: std::marker::PhantomData,
        };
        _ = __Cr___tuple_leaf_94a47::<0, _Tp0>::new::<_Tp0>(__args);
        *(&raw mut this as *mut __Cr___tuple_leaf_ee905<1, u16>) =
            __Cr___tuple_leaf_ee905::<1, u16>::__Cr_new_T_373_ff57d(__args_3);
        this.base___tuple_leaf_2_u16_0 = __Cr___tuple_leaf_ee905::<2, u16>::__Cr_new_T_373_ff57d(__args_4);
        this
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_5e5c3<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: f64, __args_4: f64) -> Self {
        let mut this = Self {
            base___tuple_leaf_1_f64_0: rt::room!(__Cr___tuple_leaf_ee905<1, f64>),
            base___tuple_leaf_2_f64_0: rt::room!(__Cr___tuple_leaf_ee905<2, f64>),
            _of: std::marker::PhantomData,
        };
        _ = __Cr___tuple_leaf_94a47::<0, _Tp0>::new::<_Tp0>(__args);
        *(&raw mut this as *mut __Cr___tuple_leaf_ee905<1, f64>) =
            __Cr___tuple_leaf_ee905::<1, f64>::__Cr_new_T_373_ff57d(__args_3);
        this.base___tuple_leaf_2_f64_0 = __Cr___tuple_leaf_ee905::<2, f64>::__Cr_new_T_373_ff57d(__args_4);
        this
    }
}

#[cfg(feature = "unittests")]
impl __tuple_impl_3792 {
    #[inline]
    pub unsafe fn new<const N: usize, const M: usize>(
        p1: __forward_args,
        __args: *const [i8; N],
        __args_3: *const [i8; M],
        __args_4: Handle<Smi>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<0, *const i8>::new_i8_array_ref::<N>(__args),
            base___tuple_leaf_1_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<1, *const i8>::new_i8_array_ref::<M>(
                __args_3,
            ),
            base___tuple_leaf_2_Handle_Smi_0: __tuple_leaf_2_Handle_Smi_0::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_e9ac {
    #[inline]
    pub unsafe fn new<const N: usize>(
        p1: __forward_args,
        __args: *const [i8; N],
        __args_3: i32,
        __args_4: base64_options,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<0, *const i8>::new_i8_array_ref::<N>(__args),
            base___tuple_leaf_1_usize_0: __Cr___tuple_leaf_ee905::<1, usize>::__Cr_new_i32_ref_373_a07d9(__args_3),
            base___tuple_leaf_2_base64_options_0: __Cr___tuple_leaf_ee905::<2, usize>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_d211 {
    #[inline]
    pub unsafe fn new<const N: usize>(
        p1: __forward_args,
        __args: *const [i8; N],
        __args_3: i32,
        __args_4: last_chunk_handling_options,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<0, *const i8>::new_i8_array_ref::<N>(__args),
            base___tuple_leaf_1_usize_0: __Cr___tuple_leaf_ee905::<1, usize>::__Cr_new_i32_ref_373_a07d9(__args_3),
            base___tuple_leaf_2_last_chunk_handling_options_0:
                __Cr___tuple_leaf_ee905::<2, usize>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "cctest")]
impl __tuple_impl_109d {
    #[inline]
    pub unsafe fn new<const N: usize>(
        p1: __forward_args,
        __args: *const [i8; N],
        __args_3: i32,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<0, *const i8>::new_i8_array_ref::<N>(__args),
            base___tuple_leaf_1_usize_0: __Cr___tuple_leaf_ee905::<1, usize>::__Cr_new_i32_ref_373_a07d9(__args_3),
            base___tuple_leaf_2_usize_0: __Cr___tuple_leaf_ee905::<2, usize>::__Cr_new_i32_ref_373_a07d9(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_ab79 {
    #[inline]
    pub unsafe fn new<const N: usize>(
        p1: __forward_args,
        __args: *const [i8; N],
        __args_3: Builtin,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<0, *const i8>::new_i8_array_ref::<N>(__args),
            base___tuple_leaf_1_Builtin_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_9d9e {
    #[inline]
    pub unsafe fn new<const N: usize>(
        p1: __forward_args,
        __args: *const [i8; N],
        __args_3: ExternalArrayType,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<0, *const i8>::new_i8_array_ref::<N>(__args),
            base___tuple_leaf_1_ExternalArrayType_0: __Cr___tuple_leaf_ee905::<1, u32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_usize_0: __Cr___tuple_leaf_ee905::<2, usize>::__Cr_new_i32_ref_373_a07d9(__args_4),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_71311<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp0) -> Self {
        Self {
            base___tuple_leaf_0_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_ef43b<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1, __args_4: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp1>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy> __Cr___tuple_impl_9d9cf<_Tp0, _Tp2> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp2) -> Self {
        Self {
            base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
            base___tuple_leaf_2_u8_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_0466d<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1, __args_4: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_ASTNode_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp1>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy> __Cr___tuple_impl_35c87<_Tp0, _Tp2> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0, __args_4: _Tp2) -> Self {
        Self {
            base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_vector_u8_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_ee953<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1, __args_4: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_CheckType_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_InstanceType_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_InstanceType_ref_0: __Cr___tuple_leaf_ee905::<2, _Tp1>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "unittests")]
impl __tuple_impl_d16a {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: i32, __args_3: u32, __args_4: u32) -> Self {
        Self {
            base___tuple_leaf_0_i32_0: __Cr___tuple_leaf_ee905::<0, i32>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u32_0: __Cr___tuple_leaf_ee905::<1, u32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_u32_0: __Cr___tuple_leaf_ee905::<2, u32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_ec35 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u32, __args_3: u32, __args_4: u32) -> Self {
        Self {
            base___tuple_leaf_0_u32_0: __Cr___tuple_leaf_ee905::<0, u32>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u32_0: __Cr___tuple_leaf_ee905::<1, u32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_u32_0: __Cr___tuple_leaf_ee905::<2, u32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_eb53 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u32, __args_3: u32, __args_4: *mut Label) -> Self {
        Self {
            base___tuple_leaf_0_u32_0: __Cr___tuple_leaf_ee905::<0, u32>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u32_0: __Cr___tuple_leaf_ee905::<1, u32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Label_ptr_0: __Cr___tuple_leaf_ee905::<2, *mut Label>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_3e9c {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u16, __args_3: u16, __args_4: *mut Label) -> Self {
        Self {
            base___tuple_leaf_0_u16_0: __Cr___tuple_leaf_ee905::<0, u16>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u16_0: __Cr___tuple_leaf_ee905::<1, u16>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Label_ptr_0: __Cr___tuple_leaf_ee905::<2, *mut Label>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize>
    __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>
{
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: impl__FormattedStringPart_53111<[i8; N]>,
        __args_3: impl__FormattedStringPart_e418b<usize>,
        __args_4: impl__FormattedStringPart_53111<[i8; M]>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905::<
                0,
                impl__FormattedStringPart_53111<[i8; N]>,
            >::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FormattedStringPart_usize_0:
                __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905::<
                2,
                impl__FormattedStringPart_53111<[i8; M]>,
            >::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_5913 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: ExternalReference,
        __args_3: i32,
        __args_4: Handle<FunctionTemplateInfo>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_ExternalReference_0:
                __Cr___tuple_leaf_ee905::<0, ExternalReference>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_FunctionTemplateInfo_0:
                __tuple_leaf_2_Handle_FunctionTemplateInfo_0::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_32fa {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Handle<Name>,
        __args_3: Tagged_TaggedIndex,
        __args_4: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Handle_Name_0: __tuple_leaf_0_Handle_Name_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<1, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_FeedbackVector_0: __tuple_leaf_2_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_4,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_f911 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Register, __args_3: i32, __args_4: Register) -> Self {
        Self {
            base___tuple_leaf_0_Register_0: __Cr___tuple_leaf_ee905::<0, Register>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Register_0: __Cr___tuple_leaf_ee905::<2, Register>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_df3d {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Register, __args_3: Register, __args_4: i32) -> Self {
        Self {
            base___tuple_leaf_0_Register_0: __Cr___tuple_leaf_ee905::<0, Register>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Register_0: __Cr___tuple_leaf_ee905::<1, Register>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_954c {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Register, __args_3: Register, __args_4: Register) -> Self {
        Self {
            base___tuple_leaf_0_Register_0: __Cr___tuple_leaf_ee905::<0, Register>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Register_0: __Cr___tuple_leaf_ee905::<1, Register>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Register_0: __Cr___tuple_leaf_ee905::<2, Register>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_66e7 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut Node,
        __args_3: CsaLoadElimination_FieldInfo,
        __args_4: CsaLoadElimination_FieldInfo,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Node_ptr_0: __Cr___tuple_leaf_ee905::<0, *mut Node>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FieldInfo_0:
                __Cr___tuple_leaf_ee905::<1, CsaLoadElimination_FieldInfo>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_FieldInfo_0:
                __Cr___tuple_leaf_ee905::<2, CsaLoadElimination_FieldInfo>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_1599 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut Node,
        __args_3: WasmLoadElimination_FieldOrElementValue,
        __args_4: WasmLoadElimination_FieldOrElementValue,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Node_ptr_0: __Cr___tuple_leaf_ee905::<0, *mut Node>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FieldOrElementValue_0: __Cr___tuple_leaf_ee905::<
                1,
                WasmLoadElimination_FieldOrElementValue,
            >::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_FieldOrElementValue_0: __Cr___tuple_leaf_ee905::<
                2,
                WasmLoadElimination_FieldOrElementValue,
            >::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_c606 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Variable, __args_3: *mut Node, __args_4: *mut Node) -> Self {
        Self {
            base___tuple_leaf_0_Variable_0: __Cr___tuple_leaf_ee905::<0, Variable>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Node_ptr_0: __Cr___tuple_leaf_ee905::<1, *mut Node>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Node_ptr_0: __Cr___tuple_leaf_ee905::<2, *mut Node>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_fe733 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: LoadOp_Kind, __args_3: u8, __args_4: i32) -> Self {
        Self {
            base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905::<0, LoadOp_Kind>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TransformKind_0: __Cr___tuple_leaf_ee905::<1, u8>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_9997 {
    #[inline]
    pub unsafe fn new___forward_args(
        p1: __forward_args,
        __args: V<Object>,
        __args_3: V<WordWithBits<32>>,
        __args_4: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_V_Object_0: __tuple_leaf_0_V_Object_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Word32_0: __tuple_leaf_1_V_Word32_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_V_Word32_0: __tuple_leaf_2_V_Word32_0::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_53a8_653a8 {
    #[inline]
    pub unsafe fn new___forward_args(
        p1: __forward_args,
        __args: V<Object>,
        __args_3: V<WordWithBits<64>>,
        __args_4: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_V_Object_0: __tuple_leaf_0_V_Object_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Word64_0: __tuple_leaf_1_V_Word64_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_V_Word32_0: __tuple_leaf_2_V_Word32_0::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_4e05 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut DeoptFrame,
        __args_3: crate::src::interpreter::bytecode_register::Register,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf_0_DeoptFrame_ptr_0: __Cr___tuple_leaf_ee905::<0, *mut DeoptFrame>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_Register_0: __Cr___tuple_leaf_ee905::<
                1,
                crate::src::interpreter::bytecode_register::Register,
            >::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_5ccc {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: i32, __args_4: i32) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_i32_0: __Cr___tuple_leaf_ee905::<2, i32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_82ab {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: i32, __args_4: Handle<BytecodeArray>) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_BytecodeArray_0: __tuple_leaf_2_Handle_BytecodeArray_0::__Cr_new_T_373_ff57d(
                __args_4,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_1f50 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Handle<InternalizedString>,
        __args_4: Register,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Handle_InternalizedString_0:
                __tuple_leaf_1_Handle_InternalizedString_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Register_0: __Cr___tuple_leaf_ee905::<2, Register>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_5a37 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Input,
        __args_3: Tagged_TaggedIndex,
        __args_4: Handle<FeedbackVector>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Tagged_TaggedIndex_0:
                __Cr___tuple_leaf_ee905::<1, Tagged_TaggedIndex>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Handle_FeedbackVector_0: __tuple_leaf_2_Handle_FeedbackVector_0::__Cr_new_T_373_ff57d(
                __args_4,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_1df0 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: Input, __args_4: Register) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Register_0: __Cr___tuple_leaf_ee905::<2, Register>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_a191 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: Input, __args_4: Tagged_Smi) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Tagged_Smi_0: __Cr___tuple_leaf_ee905::<2, Tagged_Smi>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_e8c4 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: Input, __args_4: Input) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Input_0: __Cr___tuple_leaf_ee905::<2, Input>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl __tuple_impl_38c1 {
    #[inline]
    pub unsafe fn new_FindInfo_ref_8afe(
        p1: __forward_args,
        __args: *mut FindInfo,
        __args_3: *mut NonIterableBitMask_u32_16,
    ) -> Self {
        Self {
            base___tuple_leaf_0_FindInfo_ref_0: __Cr___tuple_leaf_ee905::<0, *mut FindInfo>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_2418:
                __Cr___tuple_leaf_ee905::<1, *mut NonIterableBitMask_u32_16>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_efd79 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut bool, __args_3: *mut V<Map>) -> Self {
        Self {
            base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Map_ref_0: __tuple_leaf_1_V_Map_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_2a4e1 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut bool, __args_3: *mut V<WordWithBits<32>>) -> Self {
        Self {
            base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Word32_ref_0: __tuple_leaf_1_V_Word32_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_ac7af {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut bool, __args_3: *mut V<WordWithBits<64>>) -> Self {
        Self {
            base___tuple_leaf_0_bool_ref_0: __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Word64_ref_0: __tuple_leaf_1_V_Word64_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_03b83 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut rt::MemberFn,
        __args_3: *const TypeCanonicalizer_CanonicalEquality,
    ) -> Self {
        Self {
            base___tuple_leaf_0_member_0: __Cr___tuple_leaf_ee905::<0, rt::MemberFn>::__Cr_new_T_373_45b33(__args),
            base___tuple_leaf_1_const_CanonicalEquality_ptr_0: __Cr___tuple_leaf_ee905::<
                1,
                *const TypeCanonicalizer_CanonicalEquality,
            >::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_1384 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: bool, __args_3: V<Map>) -> Self {
        Self {
            base___tuple_leaf_0_bool_0: __Cr___tuple_leaf_ee905::<0, bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Map_0: __tuple_leaf_1_V_Map_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_f2b7 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: bool, __args_3: V<WordWithBits<32>>) -> Self {
        Self {
            base___tuple_leaf_0_bool_0: __Cr___tuple_leaf_ee905::<0, bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Word32_0: __tuple_leaf_1_V_Word32_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_c3a6 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: bool, __args_3: V<WordWithBits<64>>) -> Self {
        Self {
            base___tuple_leaf_0_bool_0: __Cr___tuple_leaf_ee905::<0, bool>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Word64_0: __tuple_leaf_1_V_Word64_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "unittests")]
impl __tuple_impl_e462 {
    #[inline]
    pub unsafe fn new<const N: usize>(p1: __forward_args, __args: *const [i8; N], __args_3: i32) -> Self {
        Self {
            base___tuple_leaf_0_const_i8_ptr_0: __Cr___tuple_leaf_ee905::<0, *const i8>::new_i8_array_ref::<N>(__args),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_373bb<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0) -> Self {
        Self {
            base___tuple_leaf_0_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_aa877<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_236c9<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_u8_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_832eb<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_f4d9d<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0) -> Self {
        Self {
            base___tuple_leaf_0_list_i32_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_list_i32_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_15775<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_string_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_CopyableAny_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_de653<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp0) -> Self {
        Self {
            base___tuple_leaf_0_string_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_string_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_509b5<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_vector_i32_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_27517<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_u8_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_ElementOfImplCorpusType_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

#[cfg(feature = "unittests")]
impl<_Tp1: Copy> __Cr___tuple_impl_d0445<_Tp1> {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *const impl__FormattedStringPart_53111<[i8; 10]>,
        __args_3: _Tp1,
    ) -> Self {
        Self {
            base___tuple_leaf_0_35af: __tuple_leaf_0_35af::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FormattedStringPart_i32_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_ae201<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_Float64_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_97817<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_HeapObjectRef_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_c8965<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_InternalizedStringRef_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

impl __Cr___tuple_impl_babb9 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *const u8, __args_3: *const u8) -> Self {
        Self {
            base___tuple_leaf_0_Kind_ref_0: __Cr___tuple_leaf_ee905::<0, *const u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Kind_ref_0: __Cr___tuple_leaf_ee905::<1, *const u8>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_f8c19<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_AssertCondition_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_AbortReason_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr___tuple_impl_1e567<_Tp0, _Tp1> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: _Tp1) -> Self {
        Self {
            base___tuple_leaf_0_AssertCondition_ref_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_DeoptimizeReason_ref_0: __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

impl __Cr___tuple_impl_d7e9b {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut i32, __args_3: *mut MaybeAssignedFlag) -> Self {
        Self {
            base___tuple_leaf_0_i32_ref_0: __Cr___tuple_leaf_ee905::<0, *mut i32>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_MaybeAssignedFlag_ref_0: __Cr___tuple_leaf_ee905::<1, *mut u8>::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_8f24 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: i32, __args_3: i32) -> Self {
        Self {
            base___tuple_leaf_0_i32_0: __Cr___tuple_leaf_ee905::<0, i32>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_92d4 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u32, __args_3: *mut Label) -> Self {
        Self {
            base___tuple_leaf_0_u32_0: __Cr___tuple_leaf_ee905::<0, u32>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Label_ptr_0: __Cr___tuple_leaf_ee905::<1, *mut Label>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_56d6 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut usize, __args_3: *const __ignore_type) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1___ignore_type_ref_0:
                __Cr___tuple_leaf_ee905::<1, *const __ignore_type>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_b185 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut usize, __args_3: *mut usize) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_usize_ref_0: __Cr___tuple_leaf_ee905::<1, *mut usize>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "unittests")]
impl __tuple_impl_8437 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: usize, __args_3: usize) -> Self {
        Self {
            base___tuple_leaf_0_usize_0: __Cr___tuple_leaf_ee905::<0, usize>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_usize_0: __Cr___tuple_leaf_ee905::<1, usize>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_2582 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u16, __args_3: *mut Label) -> Self {
        Self {
            base___tuple_leaf_0_u16_0: __Cr___tuple_leaf_ee905::<0, u16>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Label_ptr_0: __Cr___tuple_leaf_ee905::<1, *mut Label>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize> __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; N]>> {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: impl__FormattedStringPart_53111<[i8; N]>,
        __args_3: impl__FormattedStringPart_e418b<usize>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_FormattedStringPart_i8_array_0: __Cr___tuple_leaf_ee905::<
                0,
                impl__FormattedStringPart_53111<[i8; N]>,
            >::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FormattedStringPart_usize_0:
                __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_ab07 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Handle<ScopeInfo>, __args_3: u32) -> Self {
        Self {
            base___tuple_leaf_0_Handle_ScopeInfo_0: __tuple_leaf_0_Handle_ScopeInfo_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u32_0: __Cr___tuple_leaf_ee905::<1, u32>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_8761 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Handle<SharedFunctionInfo>, __args_3: Handle<FeedbackCell>) -> Self {
        Self {
            base___tuple_leaf_0_Handle_SharedFunctionInfo_0:
                __tuple_leaf_0_Handle_SharedFunctionInfo_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Handle_FeedbackCell_0: __tuple_leaf_1_Handle_FeedbackCell_0::__Cr_new_T_373_ff57d(
                __args_3,
            ),
        }
    }
}

impl<T: Copy> __Cr___tuple_impl_5f825<*mut T> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut T, __args_3: *mut T) -> Self {
        Self {
            base___tuple_leaf_0_Register_ref_0: __Cr___tuple_leaf_ee905::<0, *mut T>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Register_ref_0: __Cr___tuple_leaf_ee905::<1, *mut T>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_1c5d {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Register, __args_3: Register) -> Self {
        Self {
            base___tuple_leaf_0_Register_0: __Cr___tuple_leaf_ee905::<0, Register>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Register_0: __Cr___tuple_leaf_ee905::<1, Register>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_cd0d {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut Node, __args_3: *mut Node) -> Self {
        Self {
            base___tuple_leaf_0_Node_ptr_0: __Cr___tuple_leaf_ee905::<0, *mut Node>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Node_ptr_0: __Cr___tuple_leaf_ee905::<1, *mut Node>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __Cr___tuple_impl_83883 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u8, __args_3: i32) -> Self {
        Self {
            base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905::<0, u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __Cr___tuple_impl_22287 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u8, __args_3: u8) -> Self {
        Self {
            base___tuple_leaf_0_UntaggedKind_0: __Cr___tuple_leaf_ee905::<0, u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_InputAssumptions_0: __Cr___tuple_leaf_ee905::<1, u8>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_71bcb<_Tp0> {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: _Tp0, __args_3: u8) -> Self {
        Self {
            base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Kind_0: __Cr___tuple_leaf_ee905::<1, u8>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_d8553 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u8, __args_3: FloatRepresentation) -> Self {
        Self {
            base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905::<0, u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_FloatRepresentation_0:
                __Cr___tuple_leaf_ee905::<1, FloatRepresentation>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_41a89 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u8, __args_3: StrongAlias<LazyDeoptOnThrowTag, bool>) -> Self {
        Self {
            base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905::<0, u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_LazyDeoptOnThrow_0: __tuple_leaf_1_LazyDeoptOnThrow_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_2503d {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u8, __args_3: WordRepresentation) -> Self {
        Self {
            base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905::<0, u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_WordRepresentation_0:
                __Cr___tuple_leaf_ee905::<1, WordRepresentation>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __Cr___tuple_impl_080bf {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: u8, __args_3: u8) -> Self {
        Self {
            base___tuple_leaf_0_Kind_0: __Cr___tuple_leaf_ee905::<0, u8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u8_0: __Cr___tuple_leaf_ee905::<1, u8>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_590b {
    #[inline]
    pub unsafe fn new___forward_args(
        p1: __forward_args,
        __args: V<WordWithBits<32>>,
        __args_3: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_V_Word32_0: __tuple_leaf_0_V_Word32_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_V_Word32_0: __tuple_leaf_1_V_Word32_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_6f517 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut crate::src::interpreter::bytecode_register::Register,
        __args_3: *mut NodeType,
    ) -> Self {
        Self {
            base___tuple_leaf_0_Register_ref_0: __Cr___tuple_leaf_ee905::<
                0,
                *mut crate::src::interpreter::bytecode_register::Register,
            >::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_NodeType_ref_0: __Cr___tuple_leaf_ee905::<1, *mut u32>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_4799 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: u32) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_u32_0: __Cr___tuple_leaf_ee905::<1, u32>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_c1f2 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: Tagged_Smi) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Tagged_Smi_0: __Cr___tuple_leaf_ee905::<1, Tagged_Smi>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_40d2 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: Input, __args_3: Input) -> Self {
        Self {
            base___tuple_leaf_0_Input_0: __Cr___tuple_leaf_ee905::<0, Input>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Input_0: __Cr___tuple_leaf_ee905::<1, Input>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_24b2 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: *mut ValueNode, __args_3: i32) -> Self {
        Self {
            base___tuple_leaf_0_ValueNode_ptr_0: __Cr___tuple_leaf_ee905::<0, *mut ValueNode>::__Cr_new_T_373_ff57d(
                __args,
            ),
            base___tuple_leaf_1_i32_0: __Cr___tuple_leaf_ee905::<1, i32>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_1c37 {
    #[inline]
    pub unsafe fn new(p1: __forward_args, __args: StandardCharacterSet, __args_3: *mut Label) -> Self {
        Self {
            base___tuple_leaf_0_StandardCharacterSet_0: __Cr___tuple_leaf_ee905::<0, i8>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Label_ptr_0: __Cr___tuple_leaf_ee905::<1, *mut Label>::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl<_Tp0: Copy> __Cr___tuple_impl_5e553<_Tp0> {
    #[inline]
    pub unsafe fn __Cr_new___forward_args_T_496_edd4f(p1: __forward_args, __args: _Tp0) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_ff57d(__args) }
    }

    #[inline]
    pub unsafe fn __Cr_new___forward_args_T_496_f7161(p1: __forward_args, __args: *const _Tp0) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_7b695(__args) }
    }

    #[inline]
    pub unsafe fn __Cr_new___forward_args_T_496_5f67b(p1: __forward_args, __args: *mut _Tp0) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_new_T_373_45b33(__args) }
    }
}

impl<T: Copy> __Cr___tuple_impl_5e553<__Cr_list_f801f<T, allocator<T>>> {
    #[inline]
    pub unsafe fn ctor___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr___tuple_leaf_ee905::<0, __Cr_list_f801f<T, allocator<T>>>::__Cr_ctor_T_373_2ab47(
            this as *mut __Cr___tuple_leaf_ee905<0, __Cr_list_f801f<T, allocator<T>>>,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, p1: *mut Self) {
        __Cr___tuple_leaf_ee905::<0, __Cr_list_f801f<T, allocator<T>>>::__Cr_ctor_T_6874b(
            this as *mut __Cr___tuple_leaf_ee905<0, __Cr_list_f801f<T, allocator<T>>>,
            p1 as *mut __Cr___tuple_leaf_ee905<0, __Cr_list_f801f<T, allocator<T>>>,
        );
    }
}

#[cfg(feature = "v8")]
impl __tuple_impl_f7a3 {
    #[inline]
    pub unsafe fn new___forward_args_V_Smi_ref_496(p1: __forward_args, __args: V<Smi>) -> Self {
        Self { base: __tuple_leaf_0_ConstOrV_Smi_Tagged_Smi_0::new_V_Smi_ref(__args) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __Cr___tuple_impl_5e553<ConstOrV<T, U>> {
    #[inline]
    pub unsafe fn __Cr_new___forward_args_T_496_d48af(p1: __forward_args, __args: U) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, ConstOrV<T, U>>::__Cr_new_T_373_4d3d3(__args) }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_5e553<ConstOrV_Float64_f64> {
    #[inline]
    pub unsafe fn new___forward_args_V_Float64_ref_496(p1: __forward_args, __args: V<FloatWithBits<64>>) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, ConstOrV_Float64_f64>::new_V_Float64_ref(__args) }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_5e553<ConstOrV_Word32_u32> {
    #[inline]
    pub unsafe fn new___forward_args_V_Word32_ref_496(p1: __forward_args, __args: V<WordWithBits<32>>) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, ConstOrV_Word32_u32>::new_V_Word32_ref(__args) }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_5e553<ConstOrV_Word64_usize> {
    #[inline]
    pub unsafe fn new___forward_args_V_Word64_ref_496(p1: __forward_args, __args: V<WordWithBits<64>>) -> Self {
        Self { base: __Cr___tuple_leaf_ee905::<0, ConstOrV_Word64_usize>::new_V_Word64_ref(__args) }
    }
}

#[cfg(feature = "v8")]
impl __Cr___tuple_impl_5e553<V<Object>> {
    #[inline]
    pub unsafe fn new___forward_args_OpIndex_ref_496(p1: __forward_args, __args: OpIndex) -> Self {
        Self { base: __tuple_leaf_0_V_Object_0::new_OpIndex_ref(__args) }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __memberwise_copy_assign<T: Copy>(
    __dest: *mut __Cr_tuple_39ed7<V<T>>,
    __source: *const __Cr_tuple_39ed7<V<T>>,
    p3: __integer_sequence_usize_0,
) {
    *__Cr_get_T_1086_a7505::<V<T>>(__dest) = *__Cr_get_T_1094_2d401::<V<T>>(__source);
    __swallow_i32(&mut 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_39ed7<_Tp0> {
    pub __base_: __Cr___tuple_impl_5e553<_Tp0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp2, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1, _Tp2)>,
}

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_i8_i8 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, i8, i8, __Cr___tuple_impl_f86dd<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_f64_f64 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, f64, f64, __Cr___tuple_impl_5e5c3<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_f32_f32 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, f32, f32, __Cr___tuple_impl_5ec19<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_i32_i32 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, i32, i32, __Cr___tuple_impl_48a3f<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_i64_i64 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, i64, i64, __Cr___tuple_impl_4284d<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_164c =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, isize, isize, __Cr___tuple_impl_cac41<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_i16_i16 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, i16, i16, __Cr___tuple_impl_c180d<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_u8_u8 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, u8, u8, __Cr___tuple_impl_7e3bd<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_u32_u32 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, u32, u32, __Cr___tuple_impl_30c29<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_u64_u64 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, u64, u64, __Cr___tuple_impl_0e255<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_7de6 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, usize, usize, __Cr___tuple_impl_ac491<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedClosedTag_u16_u16 =
    __Cr_tuple_5e5fd<IntervalClosedClosedTag, u16, u16, __Cr___tuple_impl_0261f<IntervalClosedClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_i8_i8 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, i8, i8, __Cr___tuple_impl_f86dd<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_f64_f64 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, f64, f64, __Cr___tuple_impl_5e5c3<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_f32_f32 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, f32, f32, __Cr___tuple_impl_5ec19<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_i32_i32 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, i32, i32, __Cr___tuple_impl_48a3f<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_i64_i64 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, i64, i64, __Cr___tuple_impl_4284d<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_974d =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, isize, isize, __Cr___tuple_impl_cac41<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_i16_i16 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, i16, i16, __Cr___tuple_impl_c180d<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_u8_u8 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, u8, u8, __Cr___tuple_impl_7e3bd<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_u32_u32 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, u32, u32, __Cr___tuple_impl_30c29<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_u64_u64 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, u64, u64, __Cr___tuple_impl_0e255<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_6c09 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, usize, usize, __Cr___tuple_impl_ac491<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalClosedOpenTag_u16_u16 =
    __Cr_tuple_5e5fd<IntervalClosedOpenTag, u16, u16, __Cr___tuple_impl_0261f<IntervalClosedOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_i8_i8 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, i8, i8, __Cr___tuple_impl_f86dd<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_f64_f64 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, f64, f64, __Cr___tuple_impl_5e5c3<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_f32_f32 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, f32, f32, __Cr___tuple_impl_5ec19<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_i32_i32 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, i32, i32, __Cr___tuple_impl_48a3f<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_i64_i64 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, i64, i64, __Cr___tuple_impl_4284d<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_49f2 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, isize, isize, __Cr___tuple_impl_cac41<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_i16_i16 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, i16, i16, __Cr___tuple_impl_c180d<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_u8_u8 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, u8, u8, __Cr___tuple_impl_7e3bd<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_u32_u32 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, u32, u32, __Cr___tuple_impl_30c29<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_u64_u64 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, u64, u64, __Cr___tuple_impl_0e255<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_7017 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, usize, usize, __Cr___tuple_impl_ac491<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenClosedTag_u16_u16 =
    __Cr_tuple_5e5fd<IntervalOpenClosedTag, u16, u16, __Cr___tuple_impl_0261f<IntervalOpenClosedTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_i8_i8 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, i8, i8, __Cr___tuple_impl_f86dd<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_f64_f64 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, f64, f64, __Cr___tuple_impl_5e5c3<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_f32_f32 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, f32, f32, __Cr___tuple_impl_5ec19<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_i32_i32 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, i32, i32, __Cr___tuple_impl_48a3f<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_i64_i64 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, i64, i64, __Cr___tuple_impl_4284d<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_isize_isize =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, isize, isize, __Cr___tuple_impl_cac41<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_i16_i16 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, i16, i16, __Cr___tuple_impl_c180d<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_u8_u8 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, u8, u8, __Cr___tuple_impl_7e3bd<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_u32_u32 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, u32, u32, __Cr___tuple_impl_30c29<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_u64_u64 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, u64, u64, __Cr___tuple_impl_0e255<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_usize_usize =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, usize, usize, __Cr___tuple_impl_ac491<IntervalOpenOpenTag>>;

#[cfg(feature = "unittests")]
pub type tuple_IntervalOpenOpenTag_u16_u16 =
    __Cr_tuple_5e5fd<IntervalOpenOpenTag, u16, u16, __Cr___tuple_impl_0261f<IntervalOpenOpenTag>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_273e7<_Tp0, _Tp1, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1)>,
}

pub type tuple_FindInfo_ref_e4d3 = __Cr_tuple_273e7<*mut FindInfo, *mut NonIterableBitMask_u32_16, __tuple_impl_38c1>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_BigInt_ref = __Cr_tuple_273e7<*mut bool, *mut V<BigInt>, __tuple_impl_19aa>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Boolean_ref = __Cr_tuple_273e7<*mut bool, *mut V<Boolean>, __tuple_impl_56c7>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_HeapObject_ref = __Cr_tuple_273e7<*mut bool, *mut V<HeapObject>, __tuple_impl_1734>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_9366 = __Cr_tuple_273e7<*mut bool, *mut V<InternalizedString>, __tuple_impl_4fc1>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Map_ref = __Cr_tuple_273e7<*mut bool, *mut V<Map>, __Cr___tuple_impl_efd79>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_78ba7<_Tp0, _Tp1, _Tp2, _Tp3, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1, _Tp2, _Tp3)>,
}

#[cfg(feature = "v8")]
pub type tuple_bool_ref_d44d = __Cr_tuple_78ba7<
    *mut bool,
    *mut V<Object>,
    *mut V<WordWithBits<32>>,
    *mut V<WordWithBits<32>>,
    __Cr___tuple_impl_6e365,
>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_6a3f =
    __Cr_tuple_78ba7<*mut bool, *mut V<Object>, *mut V<WordWithBits<64>>, *mut V<WordWithBits<32>>, __tuple_impl_0992>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Object_ref = __Cr_tuple_273e7<*mut bool, *mut V<Object>, __tuple_impl_c5cc>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Smi_ref = __Cr_tuple_273e7<*mut bool, *mut V<Smi>, __tuple_impl_e6ff>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_String__ref = __Cr_tuple_273e7<*mut bool, *mut V<String_>, __tuple_impl_3a1a>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_4ce4 = __Cr_tuple_273e7<*mut bool, *mut V_4d42, __tuple_impl_36d1>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_60a3 = __Cr_tuple_273e7<*mut bool, *mut V_Union_HeapNumber_Undefined, __tuple_impl_8da9>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_401b = __Cr_tuple_273e7<*mut bool, *mut V<Union_Smi_HeapNumber_Undefined>, __tuple_impl_7d8e>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Number_ref = __Cr_tuple_273e7<*mut bool, *mut V_Number, __tuple_impl_0190>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_WasmFuncRef_ref = __Cr_tuple_273e7<*mut bool, *mut V<WasmFuncRef>, __tuple_impl_3d34>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Float64_ref = __Cr_tuple_273e7<*mut bool, *mut V<FloatWithBits<64>>, __tuple_impl_e04d>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_090d =
    __Cr_tuple_5e5fd<*mut bool, *mut V<WordWithBits<32>>, *mut V<WordWithBits<32>>, __tuple_impl_4ff6>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Word32_ref = __Cr_tuple_273e7<*mut bool, *mut V<WordWithBits<32>>, __Cr___tuple_impl_2a4e1>;

#[cfg(feature = "v8")]
pub type tuple_bool_ref_V_Word64_ref = __Cr_tuple_273e7<*mut bool, *mut V<WordWithBits<64>>, __Cr___tuple_impl_ac7af>;

#[cfg(feature = "v8")]
pub type tuple_member_9dce =
    __Cr_tuple_273e7<rt::MemberFn, *const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>;

#[cfg(feature = "unittests")]
pub type tuple_bool_bool = __Cr_tuple_273e7<bool, bool, __tuple_impl_6eff>;

#[cfg(feature = "v8")]
pub type tuple_bool_f777 = __Cr_tuple_273e7<bool, *const DeoptimizeParameters, __tuple_impl_454e>;

#[cfg(feature = "v8")]
pub type tuple_bool_TrapId = __Cr_tuple_273e7<bool, TrapId, __tuple_impl_9520>;

#[cfg(feature = "v8")]
pub type tuple_bool_FrameStateData = __Cr_tuple_273e7<bool, FrameStateData, __tuple_impl_428a>;

#[cfg(feature = "v8")]
pub type tuple_bool_LoopLabel_Label =
    __Cr_tuple_5e5fd<bool, turboshaft_LoopLabel_cdac9, turboshaft_Label_12b82, __tuple_impl_e19c>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_BigInt = __Cr_tuple_273e7<bool, V<BigInt>, __tuple_impl_684f>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Boolean = __Cr_tuple_273e7<bool, V<Boolean>, __tuple_impl_9ba3>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_HeapObject = __Cr_tuple_273e7<bool, V<HeapObject>, __tuple_impl_4015>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_InternalizedString = __Cr_tuple_273e7<bool, V<InternalizedString>, __tuple_impl_6690>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Map = __Cr_tuple_273e7<bool, V<Map>, __tuple_impl_1384>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Object_V_Word32_V_Word32 =
    __Cr_tuple_78ba7<bool, V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>, __tuple_impl_62f7>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Object_V_Word64_V_Word32 =
    __Cr_tuple_78ba7<bool, V<Object>, V<WordWithBits<64>>, V<WordWithBits<32>>, __tuple_impl_ad00>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Object = __Cr_tuple_273e7<bool, V<Object>, __tuple_impl_3e21>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Smi = __Cr_tuple_273e7<bool, V<Smi>, __tuple_impl_4eb6>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_String_ = __Cr_tuple_273e7<bool, V<String_>, __tuple_impl_66a8>;

#[cfg(feature = "v8")]
pub type tuple_bool_55ee = __Cr_tuple_273e7<bool, V_4d42, __tuple_impl_8e99>;

#[cfg(feature = "v8")]
pub type tuple_bool_bb91 = __Cr_tuple_273e7<bool, V_Union_HeapNumber_Undefined, __tuple_impl_f85d>;

#[cfg(feature = "v8")]
pub type tuple_bool_1c00 = __Cr_tuple_273e7<bool, V<Union_Smi_HeapNumber_Undefined>, __tuple_impl_8a7a>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Number = __Cr_tuple_273e7<bool, V_Number, __tuple_impl_1d6e>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_WasmFuncRef = __Cr_tuple_273e7<bool, V<WasmFuncRef>, __tuple_impl_5bf1>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Float64 = __Cr_tuple_273e7<bool, V<FloatWithBits<64>>, __tuple_impl_5774>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Word32_V_Word32 =
    __Cr_tuple_5e5fd<bool, V<WordWithBits<32>>, V<WordWithBits<32>>, __tuple_impl_b197>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Word32 = __Cr_tuple_273e7<bool, V<WordWithBits<32>>, __tuple_impl_f2b7>;

#[cfg(feature = "v8")]
pub type tuple_bool_V_Word64 = __Cr_tuple_273e7<bool, V<WordWithBits<64>>, __tuple_impl_c3a6>;

pub type tuple_i8_i8_i8 = __Cr_tuple_5e5fd<i8, i8, i8, __Cr___tuple_impl_2ef1b>;

pub type tuple_i8_i8 = __Cr_tuple_273e7<i8, i8, __Cr___tuple_impl_f110f>;

pub type tuple_i8_f64_f64 = __Cr_tuple_5e5fd<i8, f64, f64, __Cr___tuple_impl_94789>;

#[cfg(feature = "unittests")]
pub type tuple_const_i8_ptr_c33f = __Cr_tuple_5e5fd<*const i8, *const i8, Handle<Object>, __tuple_impl_e397>;

#[cfg(feature = "unittests")]
pub type tuple_const_i8_ptr_ac48 = __Cr_tuple_5e5fd<*const i8, *const i8, Handle<Smi>, __tuple_impl_3792>;

#[cfg(feature = "unittests")]
pub type tuple_const_i8_ptr_i32 = __Cr_tuple_273e7<*const i8, i32, __tuple_impl_e462>;

#[cfg(feature = "v8")]
pub type tuple_const_i8_ptr_601b = __Cr_tuple_5e5fd<*const i8, usize, base64_options, __tuple_impl_e9ac>;

#[cfg(feature = "v8")]
pub type tuple_const_i8_ptr_0dbc = __Cr_tuple_5e5fd<*const i8, usize, last_chunk_handling_options, __tuple_impl_d211>;

#[cfg(feature = "cctest")]
pub type tuple_const_i8_ptr_usize_usize = __Cr_tuple_5e5fd<*const i8, usize, usize, __tuple_impl_109d>;

#[cfg(feature = "v8")]
pub type tuple_const_i8_ptr_Builtin_i32 = __Cr_tuple_5e5fd<*const i8, Builtin, i32, __tuple_impl_ab79>;

#[cfg(feature = "v8")]
pub type tuple_const_i8_ptr_a2e1 = __Cr_tuple_5e5fd<*const i8, ExternalArrayType, usize, __tuple_impl_9d9e>;

#[cfg(feature = "unittests")]
pub type tuple_CopyableAny_ref_6307 = __Cr_tuple_78ba7<
    *const CopyableAny,
    *const CopyableAny,
    *const CopyableAny,
    *const CopyableAny,
    __Cr___tuple_impl_1adcf<*const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_CopyableAny_ref_c39a = __Cr_tuple_5e5fd<
    *const CopyableAny,
    *const CopyableAny,
    *const CopyableAny,
    __Cr___tuple_impl_71311<*const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_CopyableAny_ref_CopyableAny_ref_72806 =
    __Cr_tuple_273e7<*const CopyableAny, *const CopyableAny, __Cr___tuple_impl_373bb<*const CopyableAny>>;

#[cfg(feature = "unittests")]
pub type tuple_a943 = __Cr_tuple_5e5fd<
    *const ElementOfImplCorpusType,
    *const CopyableAny,
    *const CopyableAny,
    __Cr___tuple_impl_ef43b<*const ElementOfImplCorpusType, *const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_e073 = __Cr_tuple_273e7<
    *const ElementOfImplCorpusType,
    *const CopyableAny,
    __Cr___tuple_impl_aa877<*const ElementOfImplCorpusType, *const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_6910 = __Cr_tuple_78ba7<
    *const ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const CopyableAny,
    *const CopyableAny,
    __Cr___tuple_impl_30883<*const ElementOfImplCorpusType, *const CopyableAny>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_6331b<_Tp0, _Tp1, _Tp4, _Tp5, _Tp6, _Tp7, _Tp8, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1, _Tp4, _Tp5, _Tp6, _Tp7, _Tp8)>,
}

#[cfg(feature = "unittests")]
pub type tuple_17fb = __Cr_tuple_6331b<
    *const ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    *const __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    *const u8,
    *const i32,
    *const bool,
    __tuple_impl_1ca8,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_a3741<_Tp0, _Tp1, _Tp2, _Tp3, _Tp4, _Tp5, _Tp6, _Tp7, _Tp8, _Tp9, _Tp10, _Tp11, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1, _Tp2, _Tp3, _Tp4, _Tp5, _Tp6, _Tp7, _Tp8, _Tp9, _Tp10, _Tp11)>,
}

#[cfg(feature = "unittests")]
pub type tuple_64ec = __Cr_tuple_a3741<
    *const ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const tuple_CopyableAny_7dda,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const i32,
    *const bool,
    __tuple_impl_6751,
>;

pub type tuple_b0ae = __Cr_tuple_78ba7<
    *const ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const u8,
    __Cr___tuple_impl_de887<*const ElementOfImplCorpusType, *const u8>,
>;

pub type tuple_e6c2 = __Cr_tuple_5e5fd<
    *const ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const u8,
    __Cr___tuple_impl_9d9cf<*const ElementOfImplCorpusType, *const u8>,
>;

#[cfg(feature = "unittests")]
pub type tuple_96c9 = __Cr_tuple_78ba7<
    *const ElementOfImplCorpusType,
    *const tuple_CopyableAny_aefe,
    *const i32,
    *const bool,
    __tuple_impl_505c,
>;

pub type tuple_0a34 = __Cr_tuple_273e7<
    *const ElementOfImplCorpusType,
    *const u8,
    __Cr___tuple_impl_236c9<*const ElementOfImplCorpusType, *const u8>,
>;

#[cfg(feature = "unittests")]
pub type tuple_ASTNode_ref_5ca4 = __Cr_tuple_5e5fd<
    *const ASTNode,
    *const CopyableAny,
    *const CopyableAny,
    __Cr___tuple_impl_0466d<*const ASTNode, *const CopyableAny>,
>;

pub type __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_6d381 =
    __Cr_tuple_78ba7<*const i32, *const i32, *const i32, *const i32, __Cr___tuple_impl_1bf51<*const i32>>;

#[cfg(feature = "v8")]
pub type tuple_i32_ref_i32_ref_i32_ref = __Cr_tuple_5e5fd<*const i32, *const i32, *const i32, __tuple_impl_b6ae>;

pub type tuple_i32_ref_i32_ref_a331 =
    __Cr_tuple_78ba7<*const i32, *const i32, *const vector_JsType, *const bool, __tuple_impl_41d2>;

pub type __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261 = __Cr_tuple_5e5fd<
    *const i32,
    *const i32,
    *const vector_JsType,
    __Cr___tuple_impl_35c87<*const i32, *const vector_JsType>,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_i32_ref_DeoptimizeReason_ref_d9daa =
    __Cr_tuple_273e7<*const i32, *const DeoptimizeReason, __Cr___tuple_impl_832eb<*const i32, *const DeoptimizeReason>>;

#[cfg(feature = "v8")]
pub type tuple___ignore_type_ref_usize_ref = __Cr_tuple_273e7<*const __ignore_type, *mut usize, __tuple_impl_beb7>;

#[cfg(feature = "unittests")]
pub type tuple_cdce = __Cr_tuple_78ba7<
    *const __Cr_array_b7f31<Simd128, 4>,
    *const FuzzExtMulPairwiseTree,
    *const i32,
    *const bool,
    __tuple_impl_f1fc,
>;

pub type __Cr_tuple_list_i32_ref_list_i32_ref_8ee58 =
    __Cr_tuple_273e7<*const list_i32, *const list_i32, __Cr___tuple_impl_f4d9d<*const list_i32>>;

#[cfg(feature = "unittests")]
pub type tuple_8727 = __Cr_tuple_5e5fd<
    *const list_6dd3,
    *const list_ElementOfImplCorpusType,
    *const list_tuple_ElementOfImplCorpusType_u8,
    __tuple_impl_1eca,
>;

#[cfg(feature = "unittests")]
pub type tuple_434a = __Cr_tuple_273e7<*const list_98dd, *const list_98dd, __tuple_impl_3a27>;

#[cfg(feature = "unittests")]
pub type tuple_5667 = __Cr_tuple_273e7<*const list_c7b7, *const ElementOfImplCorpusType, __tuple_impl_7923>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_616ed<_Tp0, _Tp1, _Tp2, _Tp3, _Tp4, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1, _Tp2, _Tp3, _Tp4)>,
}

#[cfg(feature = "unittests")]
pub type tuple_ff39 = __Cr_tuple_616ed<
    *const list_tuple_u8_ElementOfImplCorpusType,
    *const ElementOfImplCorpusType,
    *const u8,
    *const tuple_225c,
    *const list_db77,
    __tuple_impl_7c3d,
>;

pub type tuple_pair_i32_i8_ref = __Cr_tuple_39ed7<*const pair<i32, i8>>;

pub type tuple_pair_isize_i8_ref = __Cr_tuple_39ed7<*const pair<isize, i8>>;

pub type tuple_pair_string_ScriptType_ref = __Cr_tuple_39ed7<*const pair<string, i32>>;

pub type __Cr_tuple_pair_usize_usize_ref_ad768 = __Cr_tuple_39ed7<*const pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type tuple_eafd = __Cr_tuple_39ed7<*const pair<*mut ValueNode, *mut ValueNode>>;

#[cfg(feature = "unittests")]
pub type tuple_set_i32_ref_set_i32_ref = __Cr_tuple_273e7<*const set_i32, *const set_i32, __tuple_impl_8241>;

#[cfg(feature = "unittests")]
pub type tuple_string_ref_Value_ref = __Cr_tuple_273e7<*const string, *const Value, __tuple_impl_148a>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_string_ref_CopyableAny_ref_92b4e =
    __Cr_tuple_273e7<*const string, *const CopyableAny, __Cr___tuple_impl_15775<*const string, *const CopyableAny>>;

pub type __Cr_tuple_string_ref_string_ref_63dea =
    __Cr_tuple_273e7<*const string, *const string, __Cr___tuple_impl_de653<*const string>>;

#[cfg(feature = "unittests")]
pub type tuple_string_ref_85d2 =
    __Cr_tuple_5e5fd<*const string, *const Flags<i32, i32>, *const vector_JsType, __tuple_impl_0b7a>;

#[cfg(feature = "unittests")]
pub type tuple_string_ref_4e6b =
    __Cr_tuple_5e5fd<*const string, *const Flags<i32, i32>, *const vector_u16, __tuple_impl_1839>;

pub type __Cr_tuple_string_view_ref_bb6fb = __Cr_tuple_39ed7<*const basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type tuple_a185 =
    __Cr_tuple_78ba7<*const tuple_CopyableAny_7dda, *const CopyableAny, *const i32, *const bool, __tuple_impl_4276>;

#[cfg(feature = "unittests")]
pub type tuple_99fd = __Cr_tuple_273e7<*const variant_1f78, *const bool, __tuple_impl_21e9>;

pub type __Cr_tuple_vector_i32_ref_i32_ref_ba3ab =
    __Cr_tuple_273e7<*const vector_i32, *const i32, __Cr___tuple_impl_509b5<*const vector_i32, *const i32>>;

#[cfg(feature = "unittests")]
pub type tuple_4a95 = __Cr_tuple_616ed<
    *const vector_EdgeSpec,
    *const DefaultExportKind,
    *const u8,
    *const ThenExportSpec,
    *const vector_StmtSpec,
    __tuple_impl_9e27,
>;

#[cfg(feature = "unittests")]
pub type tuple_f146 = __Cr_tuple_5e5fd<
    *const vector_SourceModuleSpec,
    *const vector_JsType,
    *const vector_DriverActionSpec,
    __tuple_impl_e233,
>;

#[cfg(feature = "unittests")]
pub type tuple_vector_SubType_ref_bool_ref = __Cr_tuple_273e7<*const vector_SubType, *const bool, __tuple_impl_90fd>;

#[cfg(feature = "unittests")]
pub type tuple_7b50 = __Cr_tuple_273e7<*const vector_ValType, *const vector_ValType, __Cr___tuple_impl_c7c5_bc7c5>;

#[cfg(feature = "unittests")]
pub type tuple_5d5e = __Cr_tuple_273e7<
    *const MatcherBase<*const *mut i8, *mut i8>,
    *const MatcherInterface<*const *mut i8>,
    __tuple_impl_cf87,
>;

#[cfg(feature = "unittests")]
pub type tuple_ba6d = __Cr_tuple_273e7<*const MatcherBase<*const i32, i32>, *const EqMatcher<i32>, __tuple_impl_62f4>;

#[cfg(feature = "unittests")]
pub type tuple_334a =
    __Cr_tuple_273e7<*const MatcherBase<*const f64, f64>, *const MatcherInterface<*const f64>, __tuple_impl_2139>;

#[cfg(feature = "unittests")]
pub type tuple_739a = __Cr_tuple_273e7<*const MatcherBase<*const f64, f64>, *const EqMatcher<f64>, __tuple_impl_9485>;

#[cfg(feature = "unittests")]
pub type tuple_08c1 =
    __Cr_tuple_273e7<*const MatcherBase<*const i32, i32>, *const MatcherInterface<*const i32>, __tuple_impl_1c13>;

#[cfg(feature = "unittests")]
pub type tuple_974b = __Cr_tuple_273e7<*const MatcherBase<*const i32, i32>, *const EqMatcher<i32>, __tuple_impl_baab>;

#[cfg(feature = "unittests")]
pub type tuple_ef98 = __Cr_tuple_273e7<
    *const MatcherBase<*const map_u32_i32, map_u32_i32>,
    *const MatcherInterface<*const map_u32_i32>,
    __tuple_impl_a21e,
>;

#[cfg(feature = "unittests")]
pub type tuple_abe1 =
    __Cr_tuple_273e7<*const MatcherBase_dd2b, *const EqMatcher_pair_const_UseCounterFeature_i32, __tuple_impl_b73b>;

#[cfg(feature = "unittests")]
pub type tuple_4a2b = __Cr_tuple_273e7<
    *const MatcherBase_span_const_i32_ref,
    *const MatcherInterface_span_const_i32_ref,
    __tuple_impl_bd56,
>;

#[cfg(feature = "unittests")]
pub type tuple_b37d =
    __Cr_tuple_273e7<*const MatcherBase_span_i32_ref, *const MatcherInterface_span_i32_ref, __tuple_impl_91f9>;

#[cfg(feature = "unittests")]
pub type tuple_961d = __Cr_tuple_273e7<
    *const MatcherBase<*const string, string>,
    *const MatcherInterface<*const string>,
    __tuple_impl_687f,
>;

#[cfg(feature = "unittests")]
pub type tuple_4976 =
    __Cr_tuple_273e7<*const MatcherBase<*const string, string>, *const EqMatcher<*const i8>, __tuple_impl_5afb>;

#[cfg(feature = "testing")]
pub type tuple_c185 =
    __Cr_tuple_273e7<*const MatcherBase<*const string, string>, *const EqMatcher<string>, __tuple_impl_1510>;

#[cfg(feature = "testing")]
pub type __Cr_tuple_91ea_091ea =
    __Cr_tuple_273e7<*const MatcherBase_string_view_ref, *const EqMatcher<string>, __tuple_impl_4509>;

#[cfg(feature = "unittests")]
pub type tuple_ae55 = __Cr_tuple_273e7<
    *const MatcherBase<*const __Cr_tuple_ae173, __Cr_tuple_ae173>,
    *const AnythingMatcher,
    __tuple_impl_bfab,
>;

#[cfg(feature = "unittests")]
pub type tuple_7c39 =
    __Cr_tuple_273e7<*const MatcherBase_tuple_GCConfig_ref, *const AnythingMatcher, __tuple_impl_7c60>;

#[cfg(feature = "unittests")]
pub type tuple_30a8 = __Cr_tuple_273e7<*const MatcherBase_tuple_f64_ref, *const AnythingMatcher, __tuple_impl_c882>;

#[cfg(feature = "unittests")]
pub type tuple_9d72 = __Cr_tuple_273e7<
    *const MatcherBase<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>,
    *const AnythingMatcher,
    __tuple_impl_8105,
>;

#[cfg(feature = "unittests")]
pub type tuple_b29e = __Cr_tuple_273e7<*const MatcherBase_tuple_usize_ref, *const AnythingMatcher, __tuple_impl_5f43>;

#[cfg(feature = "unittests")]
pub type tuple_4e93 = __Cr_tuple_273e7<
    *const MatcherBase<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>,
    *const AnythingMatcher,
    __tuple_impl_7258,
>;

#[cfg(feature = "unittests")]
pub type tuple_0379 = __Cr_tuple_273e7<
    *const MatcherBase<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>,
    *const AnythingMatcher,
    __tuple_impl_a585,
>;

#[cfg(feature = "unittests")]
pub type tuple_fba2 = __Cr_tuple_273e7<
    *const MatcherBase<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>,
    *const AnythingMatcher,
    __tuple_impl_2f12,
>;

#[cfg(feature = "unittests")]
pub type tuple_20fd =
    __Cr_tuple_273e7<*const MatcherBase_tuple_Isolate_ptr_ref, *const AnythingMatcher, __tuple_impl_52bd>;

#[cfg(feature = "unittests")]
pub type tuple_3c43 = __Cr_tuple_273e7<
    *const MatcherBase<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>,
    *const AnythingMatcher,
    __tuple_impl_2b77,
>;

#[cfg(feature = "unittests")]
pub type tuple_2e9c = __Cr_tuple_273e7<
    *const MatcherBase<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>,
    *const AnythingMatcher,
    __tuple_impl_d9f2,
>;

#[cfg(feature = "unittests")]
pub type tuple_79d7 =
    __Cr_tuple_273e7<*const MatcherBase_tuple_Node_ptr_ref, *const AnythingMatcher, __tuple_impl_36b8>;

#[cfg(feature = "unittests")]
pub type tuple_222b = __Cr_tuple_273e7<
    *const MatcherBase<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
    *const MatcherInterface<*const __Cr_unique_ptr_Task_abff1>,
    __tuple_impl_5e02,
>;

#[cfg(feature = "unittests")]
pub type tuple_06ca = __Cr_tuple_273e7<
    *const MatcherBase<*const unordered_set_string, unordered_set_string>,
    *const MatcherInterface<*const unordered_set_string>,
    __tuple_impl_ca1f,
>;

#[cfg(feature = "unittests")]
pub type tuple_cfbe = __Cr_tuple_273e7<
    *const MatcherBase<*const vector_i32, vector_i32>,
    *const MatcherInterface<*const vector_i32>,
    __tuple_impl_f74a,
>;

#[cfg(feature = "unittests")]
pub type tuple_2548 = __Cr_tuple_273e7<
    *const MatcherBase<*const vector_string, vector_string>,
    *const MatcherInterface<*const vector_string>,
    __tuple_impl_f3fd,
>;

#[cfg(feature = "unittests")]
pub type tuple_42b8 = __Cr_tuple_273e7<
    *const MatcherBase<*const vector_JsType, vector_JsType>,
    *const MatcherInterface<*const vector_JsType>,
    __tuple_impl_6538,
>;

#[cfg(feature = "unittests")]
pub type tuple_bdfd = __Cr_tuple_273e7<
    *const MatcherBase<*const vector_u16, vector_u16>,
    *const MatcherInterface<*const vector_u16>,
    __tuple_impl_8534,
>;

#[cfg(feature = "unittests")]
pub type tuple_ab57 = __Cr_tuple_273e7<*const MatcherBase<*const u8, u8>, *const EqMatcher<u8>, __tuple_impl_ba9d>;

#[cfg(feature = "unittests")]
pub type tuple_1bac = __Cr_tuple_273e7<*const MatcherBase<*const u32, u32>, *const EqMatcher<u32>, __tuple_impl_275e>;

#[cfg(feature = "unittests")]
pub type tuple_6924 =
    __Cr_tuple_273e7<*const MatcherBase_u32_array_ref, *const MatcherInterface<*const [u32; 4]>, __tuple_impl_e2a6>;

#[cfg(feature = "unittests")]
pub type tuple_4e38 =
    __Cr_tuple_273e7<*const MatcherBase<*const usize, usize>, *const EqMatcher<u32>, __tuple_impl_fad0>;

#[cfg(feature = "unittests")]
pub type tuple_9474 = __Cr_tuple_273e7<*const MatcherBase<*const u16, u16>, *const EqMatcher<u16>, __tuple_impl_82ce>;

#[cfg(feature = "unittests")]
pub type tuple_c210 = __Cr_tuple_273e7<
    *const MatcherBase_Local_Value_ref,
    *const MatcherInterface<*const Local<crate::include::v8_value::Value>>,
    __tuple_impl_a3f5,
>;

#[cfg(feature = "unittests")]
pub type tuple_0d71 = __Cr_tuple_273e7<
    *const MatcherBase<*const SourceLocation, SourceLocation>,
    *const AnythingMatcher,
    __tuple_impl_979a,
>;

#[cfg(feature = "unittests")]
pub type tuple_73ed = __Cr_tuple_273e7<
    *const MatcherBase_Vector_const_i32_ref,
    *const MatcherInterface<*const base_Vector_d161b<i32>>,
    __tuple_impl_0a0e,
>;

#[cfg(feature = "unittests")]
pub type tuple_17eb = __Cr_tuple_273e7<
    *const MatcherBase_Vector_i32_ref,
    *const MatcherInterface<*const base_Vector_02473<i32>>,
    __tuple_impl_7fad,
>;

#[cfg(feature = "unittests")]
pub type tuple_1f25 = __Cr_tuple_273e7<
    *const MatcherBase_TNode_Context_ref,
    *const MatcherInterface<*const TNode<Context>>,
    __tuple_impl_b345,
>;

#[cfg(feature = "unittests")]
pub type tuple_a335 = __Cr_tuple_273e7<
    *const MatcherBase_TNode_Int32T_ref,
    *const MatcherInterface<*const TNode<Int32T>>,
    __tuple_impl_1a71,
>;

#[cfg(feature = "unittests")]
pub type tuple_d8aa = __Cr_tuple_273e7<
    *const MatcherBase_TNode_IntPtrT_ref,
    *const MatcherInterface<*const TNode<IntPtrT>>,
    __tuple_impl_2e19,
>;

#[cfg(feature = "unittests")]
pub type tuple_04fb = __Cr_tuple_273e7<
    *const MatcherBase_TNode_Object_ref,
    *const MatcherInterface<*const TNode<Object>>,
    __tuple_impl_6f67,
>;

#[cfg(feature = "unittests")]
pub type tuple_2c6a =
    __Cr_tuple_273e7<*const MatcherBase_TNode_Smi_ref, *const MatcherInterface<*const TNode<Smi>>, __tuple_impl_054b>;

#[cfg(feature = "unittests")]
pub type tuple_7853 = __Cr_tuple_273e7<
    *const MatcherBase_TNode_Uint32T_ref,
    *const MatcherInterface<*const TNode<Uint32T>>,
    __tuple_impl_71d0,
>;

#[cfg(feature = "unittests")]
pub type tuple_62c4 = __Cr_tuple_273e7<
    *const MatcherBase_TNode_UintPtrT_ref,
    *const MatcherInterface<*const TNode<UintPtrT>>,
    __tuple_impl_1d13,
>;

#[cfg(feature = "unittests")]
pub type tuple_24a5 =
    __Cr_tuple_273e7<*const MatcherBase<*const i32, i32>, *const MatcherInterface<*const i32>, __tuple_impl_8b3f>;

#[cfg(feature = "unittests")]
pub type tuple_8c07 = __Cr_tuple_273e7<*const MatcherBase<*const i32, i32>, *const EqMatcher<i32>, __tuple_impl_59ed>;

#[cfg(feature = "unittests")]
pub type tuple_b9da = __Cr_tuple_273e7<
    *const MatcherBase_ZoneVector_BasicBlock_ptr_ref,
    *const MatcherInterface<*const ZoneVector<*mut BasicBlock>>,
    __tuple_impl_fc2b,
>;

#[cfg(feature = "unittests")]
pub type tuple_4ea3 = __Cr_tuple_273e7<
    *const MatcherBase_ZoneVector_Node_ptr_ref,
    *const MatcherInterface<*const ZoneVector<*mut Node>>,
    __tuple_impl_ef4a,
>;

#[cfg(feature = "unittests")]
pub type tuple_08d1 = __Cr_tuple_273e7<
    *const MatcherBase<*const BasicBlock, BasicBlock>,
    *const MatcherInterface<*const BasicBlock>,
    __tuple_impl_0743,
>;

#[cfg(feature = "unittests")]
pub type tuple_2ecc = __Cr_tuple_273e7<
    *const MatcherBase<*const CallDescriptor, *const CallDescriptor>,
    *const AnythingMatcher,
    __tuple_impl_4ea4,
>;

#[cfg(feature = "unittests")]
pub type tuple_3594 = __Cr_tuple_273e7<
    *const MatcherBase<*const Node_Inputs, Node_Inputs>,
    *const MatcherInterface<*const Node_Inputs>,
    __tuple_impl_87f6,
>;

#[cfg(feature = "unittests")]
pub type tuple_b8d2 = __Cr_tuple_273e7<
    *const MatcherBase<*const Node_Uses, Node_Uses>,
    *const MatcherInterface<*const Node_Uses>,
    __tuple_impl_2137,
>;

#[cfg(feature = "unittests")]
pub type tuple_912a = __Cr_tuple_273e7<
    *const MatcherBase<*const BitMask_u32_16, BitMask_u32_16>,
    *const MatcherInterface<*const BitMask_u32_16>,
    __tuple_impl_4b71,
>;

#[cfg(feature = "unittests")]
pub type tuple_89dd = __Cr_tuple_273e7<
    *const MatcherBase<*const BitMask_usize_8_3, BitMask_usize_8_3>,
    *const MatcherInterface<*const BitMask_usize_8_3>,
    __tuple_impl_3977,
>;

#[cfg(feature = "unittests")]
pub type tuple_025b = __Cr_tuple_273e7<
    *const MatcherBase<*const Status, Status>,
    *const MatcherInterface<*const Status>,
    __tuple_impl_b80b,
>;

#[cfg(feature = "unittests")]
pub type tuple_6b0b = __Cr_tuple_273e7<
    *const MatcherBase<GCConfig, GCConfig>,
    *const MatcherInterface<*const GCConfig>,
    __tuple_impl_d44b,
>;

#[cfg(feature = "unittests")]
pub type tuple_f8b7 =
    __Cr_tuple_273e7<*const MatcherBase<GCConfig, GCConfig>, *const AnythingMatcher, __tuple_impl_6e69>;

#[cfg(feature = "unittests")]
pub type tuple_427a =
    __Cr_tuple_273e7<*const MatcherBase<f64, f64>, *const MatcherInterface<*const f64>, __tuple_impl_3517>;

#[cfg(feature = "unittests")]
pub type tuple_bc1c = __Cr_tuple_273e7<*const MatcherBase<f64, f64>, *const MatcherInterface<f64>, __tuple_impl_1342>;

#[cfg(feature = "unittests")]
pub type tuple_29df = __Cr_tuple_273e7<*const MatcherBase<f64, f64>, *const EqMatcher<f64>, __tuple_impl_964b>;

#[cfg(feature = "unittests")]
pub type tuple_8ff7 =
    __Cr_tuple_273e7<*const MatcherBase<f32, f32>, *const MatcherInterface<*const f32>, __tuple_impl_03a1>;

#[cfg(feature = "unittests")]
pub type tuple_44ef = __Cr_tuple_273e7<*const MatcherBase<f32, f32>, *const EqMatcher<f32>, __tuple_impl_3620>;

#[cfg(feature = "unittests")]
pub type tuple_bd2c = __Cr_tuple_273e7<*const MatcherBase<i32, i32>, *const EqMatcher<i32>, __tuple_impl_dc40>;

#[cfg(feature = "unittests")]
pub type tuple_7bb2 = __Cr_tuple_273e7<*const MatcherBase<isize, isize>, *const EqMatcher<isize>, __tuple_impl_4f07>;

#[cfg(feature = "testing")]
pub type tuple_cdeb = __Cr_tuple_273e7<*const MatcherBase<string, string>, *const EqMatcher<string>, __tuple_impl_5a94>;

#[cfg(feature = "testing")]
pub type tuple_df19 = __Cr_tuple_273e7<*const MatcherBase_string_view, *const EqMatcher<string>, __tuple_impl_05a4>;

#[cfg(feature = "unittests")]
pub type tuple_4dd0 = __Cr_tuple_273e7<
    *const MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
    *const AnythingMatcher,
    __tuple_impl_4930,
>;

#[cfg(feature = "unittests")]
pub type tuple_97db = __Cr_tuple_273e7<*const MatcherBase<u32, u32>, *const EqMatcher<u32>, __tuple_impl_8d14>;

#[cfg(feature = "unittests")]
pub type tuple_67f8 = __Cr_tuple_273e7<*const MatcherBase<usize, usize>, *const EqMatcher<usize>, __tuple_impl_29b3>;

#[cfg(feature = "unittests")]
pub type tuple_5f88 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Isolate, *mut Isolate>, *const AnythingMatcher, __tuple_impl_c22f>;

#[cfg(feature = "unittests")]
pub type tuple_d983 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Isolate, *mut Isolate>, *const EqMatcher<*mut Isolate>, __tuple_impl_15ae>;

#[cfg(feature = "unittests")]
pub type tuple_6128 = __Cr_tuple_273e7<*const MatcherBase_Local_Object, *const AnythingMatcher, __tuple_impl_c253>;

#[cfg(feature = "unittests")]
pub type tuple_20ee = __Cr_tuple_273e7<
    *const MatcherBase_Local_SharedArrayBuffer,
    *const EqMatcher<Local<SharedArrayBuffer>>,
    __tuple_impl_9f0d,
>;

#[cfg(feature = "unittests")]
pub type tuple_4097 = __Cr_tuple_273e7<
    *const MatcherBase<ExternalReference, ExternalReference>,
    *const EqMatcher<ExternalReference>,
    __tuple_impl_6c0d,
>;

#[cfg(feature = "unittests")]
pub type tuple_c6e5 =
    __Cr_tuple_273e7<*const MatcherBase_Handle_HeapObject, *const EqMatcher<Handle<HeapObject>>, __tuple_impl_e22a>;

#[cfg(feature = "unittests")]
pub type tuple_c5e3 = __Cr_tuple_273e7<*const MatcherBase<u8, u8>, *const EqMatcher<u8>, __tuple_impl_3838>;

#[cfg(feature = "unittests")]
pub type tuple_6f57 =
    __Cr_tuple_273e7<*const MatcherBase<MachineType, MachineType>, *const EqMatcher<MachineType>, __tuple_impl_6acf>;

#[cfg(feature = "unittests")]
pub type tuple_4305 = __Cr_tuple_273e7<
    *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
    *const EqMatcher<*mut BasicBlock>,
    __tuple_impl_8fba,
>;

#[cfg(feature = "unittests")]
pub type tuple_1ad4 =
    __Cr_tuple_273e7<*const MatcherBase<FieldAccess, FieldAccess>, *const EqMatcher<FieldAccess>, __tuple_impl_8e9a>;

#[cfg(feature = "unittests")]
pub type tuple_5a7b =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const MatcherInterface<*mut Node>, __tuple_impl_da9a>;

#[cfg(feature = "unittests")]
pub type tuple_5b42 = __Cr_tuple_273e7<
    *const MatcherBase<*mut Node, *mut Node>,
    *const MatcherInterface<*const *mut Node>,
    __tuple_impl_5e0e,
>;

#[cfg(feature = "unittests")]
pub type tuple_9656 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const AnythingMatcher, __tuple_impl_9022>;

#[cfg(feature = "unittests")]
pub type tuple_a851 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<*mut rt::c_void>, __tuple_impl_7c7a>;

#[cfg(feature = "unittests")]
pub type tuple_a75d =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<TNode<Context>>, __tuple_impl_a80f>;

#[cfg(feature = "unittests")]
pub type tuple_7aa4 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<TNode<HeapObject>>, __tuple_impl_0720>;

#[cfg(feature = "unittests")]
pub type tuple_ddff =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<TNode<IntPtrT>>, __tuple_impl_7ff8>;

#[cfg(feature = "unittests")]
pub type tuple_b021 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<TNode<Object>>, __tuple_impl_fa03>;

#[cfg(feature = "unittests")]
pub type tuple_90f6 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<TNode<Uint32T>>, __tuple_impl_b7b4>;

#[cfg(feature = "unittests")]
pub type tuple_6d18 =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<TNode<Word32T>>, __tuple_impl_9cde>;

#[cfg(feature = "unittests")]
pub type tuple_905d =
    __Cr_tuple_273e7<*const MatcherBase<*mut Node, *mut Node>, *const EqMatcher<*mut Node>, __tuple_impl_829c>;

#[cfg(feature = "unittests")]
pub type tuple_8aa1 = __Cr_tuple_273e7<
    *const MatcherBase<*const *mut Node, *mut Node>,
    *const MatcherInterface<*const *mut Node>,
    __tuple_impl_4a29,
>;

#[cfg(feature = "unittests")]
pub type tuple_298a = __Cr_tuple_273e7<
    *const MatcherBase<*const *mut Node, *mut Node>,
    *const EqMatcher<*mut rt::c_void>,
    __tuple_impl_1b93,
>;

#[cfg(feature = "unittests")]
pub type tuple_363a =
    __Cr_tuple_273e7<*const MatcherBase<*const *mut Node, *mut Node>, *const EqMatcher<*mut Node>, __tuple_impl_0914>;

#[cfg(feature = "unittests")]
pub type tuple_6dec = __Cr_tuple_273e7<*const MatcherBase<u8, u8>, *const EqMatcher<u8>, __tuple_impl_7a5c>;

#[cfg(feature = "unittests")]
pub type tuple_41d6 = __Cr_tuple_273e7<
    *const MatcherBase<StoreRepresentation, StoreRepresentation>,
    *const EqMatcher<StoreRepresentation>,
    __tuple_impl_cb98,
>;

#[cfg(feature = "unittests")]
pub type tuple_083c =
    __Cr_tuple_273e7<*const MatcherBase<Status, Status>, *const MatcherInterface<Status>, __tuple_impl_cab9>;

pub type tuple_u8_ref_a264 = __Cr_tuple_273e7<
    *const u8,
    *const ElementOfImplCorpusType,
    __Cr___tuple_impl_27517<*const u8, *const ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type tuple_u8_ref_u8_ref_bool_ref = __Cr_tuple_5e5fd<*const u8, *const u8, *const bool, __tuple_impl_f27e>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_6bd31<_Tp0, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<_Tp0>,
}

pub type tuple_u8_ref_u8_ref_4417 = __Cr_tuple_6bd31<*const u8, __Cr___tuple_impl_bb629<*const u8>>;

#[cfg(feature = "unittests")]
pub type tuple_u8_ref_EdgeKind_ref = __Cr_tuple_273e7<*const u8, *const EdgeKind, __tuple_impl_3343>;

#[cfg(feature = "unittests")]
pub type tuple_DriverActionKind_ref_u8_ref = __Cr_tuple_273e7<*const DriverActionKind, *const u8, __tuple_impl_2676>;

#[cfg(feature = "unittests")]
pub type tuple_90fd = __Cr_tuple_5e5fd<*const ThenSettleKind, *const OpKind, *const u8, __tuple_impl_7bb5>;

#[cfg(feature = "unittests")]
pub type tuple_WrapperKind_ref_a18e =
    __Cr_tuple_78ba7<*const WrapperKind, *const OpKind, *const OpKind, *const u8, __tuple_impl_d792>;

#[cfg(feature = "v8")]
pub type tuple_JSDispatchHandle_ref = __Cr_tuple_39ed7<*const StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "unittests")]
pub type tuple_d4a0 = __Cr_tuple_616ed<
    *const impl__FormattedStringPart_53111<[i8; 10]>,
    *const impl__FormattedStringPart_e418b<i32>,
    *const impl__FormattedStringPart_53111<[i8; 6]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_a2ed,
>;

#[cfg(feature = "unittests")]
pub type tuple_c9e4 = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 10]>,
    *const impl__FormattedStringPart_e418b<i32>,
    *const impl__FormattedStringPart_53111<[i8; 6]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_e27b,
>;

#[cfg(feature = "unittests")]
pub type tuple_8ff0 = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 10]>,
    *const impl__FormattedStringPart_e418b<i32>,
    *const impl__FormattedStringPart_53111<[i8; 6]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_1d4d,
>;

#[cfg(feature = "unittests")]
pub type tuple_f5dd = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 10]>,
    *const impl__FormattedStringPart_e418b<i32>,
    *const impl__FormattedStringPart_53111<[i8; 6]>,
    __tuple_impl_5997,
>;

#[cfg(feature = "unittests")]
pub type tuple_d214 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 10]>,
    *const impl__FormattedStringPart_e418b<i32>,
    *mut impl__FormattedStringPart_53111<[i8; 6]>,
    __tuple_impl_f030,
>;

#[cfg(feature = "unittests")]
pub type tuple_2441 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 10]>,
    *const impl__FormattedStringPart_e418b<i32>,
    __Cr___tuple_impl_d0445<*const impl__FormattedStringPart_e418b<i32>>,
>;

#[cfg(feature = "unittests")]
pub type tuple_d63d = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 10]>,
    *mut impl__FormattedStringPart_e418b<i32>,
    __Cr___tuple_impl_d0445<*mut impl__FormattedStringPart_e418b<i32>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_4cfdc =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "v8")]
pub type tuple_a48d = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 13]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 11]>,
    *mut impl__FormattedStringPart_e418b<u32>,
    __tuple_impl_75bf,
>;

#[cfg(feature = "v8")]
pub type tuple_0d5c = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 13]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 11]>,
    __tuple_impl_fa5c,
>;

#[cfg(feature = "v8")]
pub type tuple_9733 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 13]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 11]>,
    __tuple_impl_f079,
>;

#[cfg(feature = "v8")]
pub type tuple_89c3 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 13]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 24]>,
    __tuple_impl_cb49,
>;

#[cfg(feature = "v8")]
pub type tuple_4995 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 13]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 26]>,
    __tuple_impl_562f,
>;

#[cfg(feature = "v8")]
pub type tuple_8fc9 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 13]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_c226,
>;

#[cfg(feature = "v8")]
pub type tuple_cd12 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 13]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_e0ca,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_3099a =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type tuple_cff2 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 14]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_2c1f,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_54adb =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type tuple_00ac = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 18]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 21]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_7bb1,
>;

#[cfg(feature = "v8")]
pub type tuple_5071 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 18]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 21]>,
    __tuple_impl_2bd5,
>;

#[cfg(feature = "v8")]
pub type tuple_7467 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 18]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 21]>,
    __Cr___tuple_impl_6f0c_06f0c,
>;

#[cfg(feature = "v8")]
pub type tuple_7b35 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 18]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_b3ef,
>;

#[cfg(feature = "v8")]
pub type tuple_110c = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 18]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_93e4,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_f4954 =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type tuple_f992 = __Cr_tuple_616ed<
    *const impl__FormattedStringPart_53111<[i8; 26]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 44]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_255b,
>;

#[cfg(feature = "v8")]
pub type tuple_6e04 = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 26]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 44]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_1bde,
>;

#[cfg(feature = "v8")]
pub type tuple_1d50 = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 26]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 44]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_b6c6,
>;

#[cfg(feature = "v8")]
pub type tuple_66ff = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 26]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 44]>,
    __tuple_impl_e741,
>;

#[cfg(feature = "v8")]
pub type tuple_04a0 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 26]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 44]>,
    __tuple_impl_e2ff,
>;

#[cfg(feature = "v8")]
pub type tuple_38ce = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 26]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_89d9,
>;

#[cfg(feature = "v8")]
pub type tuple_8652 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 26]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_80a6,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_d2cca =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type tuple_0578 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 28]>,
    *mut impl__FormattedStringPart_e418b<u32>,
    __tuple_impl_4192,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_fdec2 =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type tuple_262b = __Cr_tuple_616ed<
    *const impl__FormattedStringPart_53111<[i8; 31]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 37]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_e41e,
>;

#[cfg(feature = "v8")]
pub type tuple_eef7 = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 31]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 37]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_efa8,
>;

#[cfg(feature = "v8")]
pub type tuple_b26c = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 31]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 37]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_eacb,
>;

#[cfg(feature = "v8")]
pub type tuple_85f6 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 31]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 37]>,
    __tuple_impl_bff3,
>;

#[cfg(feature = "v8")]
pub type tuple_b5d0 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 31]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 37]>,
    __tuple_impl_d661,
>;

#[cfg(feature = "v8")]
pub type tuple_28b0 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 31]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_af46,
>;

#[cfg(feature = "v8")]
pub type tuple_b373 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 31]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_cf20,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_f9ccc =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type tuple_1994 = __Cr_tuple_616ed<
    *const impl__FormattedStringPart_53111<[i8; 34]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 19]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_ba23,
>;

#[cfg(feature = "v8")]
pub type tuple_2a29 = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 34]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 19]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_705c,
>;

#[cfg(feature = "v8")]
pub type tuple_6c37 = __Cr_tuple_78ba7<
    *const impl__FormattedStringPart_53111<[i8; 34]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 19]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_9897,
>;

#[cfg(feature = "v8")]
pub type tuple_0919 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 34]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *const impl__FormattedStringPart_53111<[i8; 19]>,
    __tuple_impl_be7a,
>;

#[cfg(feature = "v8")]
pub type tuple_cb98 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 34]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 19]>,
    __tuple_impl_7b18,
>;

#[cfg(feature = "v8")]
pub type tuple_314d = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 34]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_9b3e,
>;

#[cfg(feature = "v8")]
pub type tuple_1e58 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 34]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_db1d,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_6df37 =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type tuple_cf6a = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_53111<[i8; 47]>,
    *const impl__FormattedStringPart_e418b<usize>,
    *mut impl__FormattedStringPart_53111<[i8; 7]>,
    __tuple_impl_a943,
>;

#[cfg(feature = "v8")]
pub type tuple_7351 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 47]>,
    *const impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_eac2,
>;

#[cfg(feature = "v8")]
pub type tuple_aecd = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_53111<[i8; 47]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_3821,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_a6b4a =
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "unittests")]
pub type tuple_a029 = __Cr_tuple_5e5fd<
    *const impl__FormattedStringPart_e418b<u32>,
    *const impl__FormattedStringPart_53111<[i8; 5]>,
    *mut impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_c1c7,
>;

#[cfg(feature = "unittests")]
pub type tuple_3441 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_e418b<u32>,
    *const impl__FormattedStringPart_53111<[i8; 5]>,
    __tuple_impl_7775,
>;

#[cfg(feature = "unittests")]
pub type tuple_e9c2 = __Cr_tuple_273e7<
    *const impl__FormattedStringPart_e418b<u32>,
    *mut impl__FormattedStringPart_53111<[i8; 5]>,
    __tuple_impl_e999,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_Float64_ref_DeoptimizeReason_ref_65cd5 = __Cr_tuple_273e7<
    *const Float64,
    *const DeoptimizeReason,
    __Cr___tuple_impl_ae201<*const Float64, *const DeoptimizeReason>,
>;

#[cfg(feature = "v8")]
pub type tuple_InstanceType_ref_4361 =
    __Cr_tuple_5e5fd<*const InstanceType, *const InstanceType, *const InstanceType, __tuple_impl_54e7>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_83f8_883f8 = __Cr_tuple_273e7<
    *const SharedFunctionInfo_Inlineability,
    *const SharedFunctionInfo_Inlineability,
    __tuple_impl_960a,
>;

#[cfg(feature = "unittests")]
pub type tuple_Simd128_ref_efc2 =
    __Cr_tuple_78ba7<*const Simd128, *const Simd128, *const Simd128, *const Simd128, __tuple_impl_d001>;

#[cfg(feature = "unittests")]
pub type tuple_Simd128_ref_c67b = __Cr_tuple_5e5fd<*const Simd128, *const Simd128, *const Simd128, __tuple_impl_3781>;

#[cfg(feature = "unittests")]
pub type tuple_Simd128_ref_Simd128_ref = __Cr_tuple_273e7<*const Simd128, *const Simd128, __tuple_impl_4e29>;

#[cfg(feature = "v8")]
pub type tuple_72d2 = __Cr_tuple_273e7<
    *const HeapObjectRef,
    *const DeoptimizeReason,
    __Cr___tuple_impl_97817<*const HeapObjectRef, *const DeoptimizeReason>,
>;

#[cfg(feature = "v8")]
pub type tuple_044b = __Cr_tuple_273e7<*const InstructionOperand, *const InstructionOperand, __tuple_impl_1406>;

#[cfg(feature = "v8")]
pub type tuple_be59 = __Cr_tuple_273e7<
    *const InternalizedStringRef,
    *const DeoptimizeReason,
    __Cr___tuple_impl_c8965<*const InternalizedStringRef, *const DeoptimizeReason>,
>;

#[cfg(feature = "unittests")]
pub type tuple_17b9 = __Cr_tuple_273e7<*const LifetimePosition, *const LifetimePosition, __tuple_impl_79b0>;

#[cfg(feature = "v8")]
pub type tuple_MapRef_ref_OptionalObjectRef_ref =
    __Cr_tuple_273e7<*const MapRef, *const OptionalRef<ObjectRef>, __tuple_impl_2119>;

#[cfg(feature = "v8")]
pub type tuple_const_MapRef_ptr_e1c7 =
    __Cr_tuple_273e7<*const MapRef, *const OptionalRef<ObjectRef>, __tuple_impl_0cb7>;

#[cfg(feature = "v8")]
pub type tuple_Block_ptr_ref_Block_ptr_ref = __Cr_tuple_273e7<*const *const Block, *mut *mut Block, __tuple_impl_dc41>;

pub type tuple_Kind_ref_Kind_ref = __Cr_tuple_273e7<*const u8, *const u8, __Cr___tuple_impl_babb9>;

pub type tuple_Kind_ref_273b = __Cr_tuple_78ba7<*const u8, *const u8, *const u8, *const u8, __Cr___tuple_impl_eb22b>;

#[cfg(feature = "v8")]
pub type tuple_abdf = __Cr_tuple_5e5fd<
    *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    *const ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    __tuple_impl_0ce5,
>;

#[cfg(feature = "v8")]
pub type tuple_919a = __Cr_tuple_5e5fd<
    *const FastApiCallParameters,
    RegisterRepresentation,
    StrongAlias<LazyDeoptOnThrowTag, bool>,
    __tuple_impl_6dfd,
>;

#[cfg(feature = "v8")]
pub type tuple_4632 = __Cr_tuple_273e7<*const MemoryRepresentation, *const MemoryRepresentation, __tuple_impl_b8aa>;

#[cfg(feature = "v8")]
pub type tuple_Enum_ref_Enum_ref =
    __Cr_tuple_273e7<*const MemoryRepresentation_Enum, *const MemoryRepresentation_Enum, __tuple_impl_fa08>;

#[cfg(feature = "v8")]
pub type tuple_cfb9 = __Cr_tuple_273e7<*const RegisterRepresentation, *const RegisterRepresentation, __tuple_impl_dae1>;

#[cfg(feature = "v8")]
pub type tuple_Kind_ref_Kind_ref_Kind_ref =
    __Cr_tuple_5e5fd<*const ShiftOp_Kind, *const ShiftOp_Kind, *const ShiftOp_Kind, __tuple_impl_42e2>;

#[cfg(feature = "v8")]
pub type tuple_CmpOp_ref_c30e = __Cr_tuple_78ba7<
    *const StaticCanonicalForLoopMatcher_CmpOp,
    *const StaticCanonicalForLoopMatcher_CmpOp,
    *const StaticCanonicalForLoopMatcher_CmpOp,
    *const StaticCanonicalForLoopMatcher_CmpOp,
    __tuple_impl_5431,
>;

#[cfg(feature = "v8")]
pub type tuple_0317 = __Cr_tuple_273e7<*const TSCallDescriptor, OpEffects, __tuple_impl_5ab2>;

#[cfg(feature = "v8")]
pub type tuple_96a3 = __Cr_tuple_273e7<
    *const AssertCondition,
    *const AbortReason,
    __Cr___tuple_impl_f8c19<*const AssertCondition, *const AbortReason>,
>;

#[cfg(feature = "v8")]
pub type tuple_fe87 = __Cr_tuple_273e7<
    *const AssertCondition,
    *const DeoptimizeReason,
    __Cr___tuple_impl_1e567<*const AssertCondition, *const DeoptimizeReason>,
>;

#[cfg(feature = "v8")]
pub type tuple_CheckType_ref_129d = __Cr_tuple_5e5fd<
    *const CheckType,
    *const InstanceType,
    *const InstanceType,
    __Cr___tuple_impl_ee953<*const CheckType, *const InstanceType>,
>;

#[cfg(feature = "v8")]
pub type tuple_c060 = __Cr_tuple_78ba7<
    *const ArrayType,
    bool,
    __Cr_optional_15d95<u8>,
    StrongAlias<SharedFlagTag, bool>,
    __tuple_impl_e6bc,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_8dc33<_Tp0, _Tp1, _Tp2, _Tp3, _Tp4, _Tp5, _Tp6, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1, _Tp2, _Tp3, _Tp4, _Tp5, _Tp6)>,
}

#[cfg(feature = "unittests")]
pub type tuple_6b53 = __Cr_tuple_8dc33<
    *const FuzzExtMulPairwiseOp,
    *const FuzzExtMulPairwiseOp,
    *const WasmOpcode,
    *const u8,
    *const bool,
    *const WasmOpcode,
    *const bool,
    __tuple_impl_ae2d,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_640ff<A00, A01, A02, A03, A04, A05, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(A00, A01, A02, A03, A04, A05)>,
}

#[cfg(feature = "v8")]
pub type tuple_3f4e = __Cr_tuple_640ff<
    *const StructType,
    ModuleTypeIndex,
    i32,
    bool,
    CheckForNull,
    __Cr_optional_15d95<u8>,
    __tuple_impl_78b5,
>;

#[cfg(feature = "v8")]
pub type tuple_a1a0 = __Cr_tuple_8dc33<
    *const StructType,
    ModuleTypeIndex,
    i32,
    CheckForNull,
    __Cr_optional_15d95<u8>,
    WriteBarrierKind,
    StructSetOp_Kind,
    __tuple_impl_f729,
>;

#[cfg(feature = "v8")]
pub type tuple_d707 = __Cr_tuple_273e7<*const StructType, ModuleTypeIndex, __tuple_impl_d34d>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ref_8bdb = __Cr_tuple_78ba7<
    *const WasmOpcode,
    *const __Cr_array_b7f31<Simd128, 3>,
    *const i32,
    *const bool,
    __tuple_impl_d975,
>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ref_b009 =
    __Cr_tuple_5e5fd<*const WasmOpcode, *const Float32, *const Float32, __tuple_impl_b12f>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ref_Float32_ref = __Cr_tuple_273e7<*const WasmOpcode, *const Float32, __tuple_impl_0843>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ref_2ed7 =
    __Cr_tuple_78ba7<*const WasmOpcode, *const WasmOpcode, *const u8, *const u8, __tuple_impl_4be6>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ref_f45b = __Cr_tuple_78ba7<
    *const WasmOpcode,
    *const WasmOpcode,
    *const Simd128,
    *const vector_FuzzBinopOp,
    __tuple_impl_241f,
>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ref_eda1 = __Cr_tuple_a3741<
    *const WasmOpcode,
    *const WasmOpcode,
    *const WasmOpcode,
    *const __Cr_array_b7f31<Simd128, 4>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const __Cr_array_b7f31<u8, 16>,
    *const i32,
    *const bool,
    __tuple_impl_9630,
>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ref_d830 = __Cr_tuple_6331b<
    *const WasmOpcode,
    *const WasmOpcode,
    *const __Cr_array_b7f31<Simd128, 2>,
    *const i32,
    *const u8,
    *const i32,
    *const bool,
    __tuple_impl_a0de,
>;

#[cfg(feature = "unittests")]
pub type tuple_ValType_ref_bool_ref = __Cr_tuple_273e7<*const ValType, *const bool, __tuple_impl_f3c7>;

#[cfg(feature = "v8")]
pub type tuple_f64_ref_f64_ref = __Cr_tuple_273e7<*mut f64, *mut f64, __tuple_impl_3ff0>;

#[cfg(feature = "unittests")]
pub type tuple_f64_f64 = __Cr_tuple_273e7<f64, f64, __tuple_impl_fbd8>;

#[cfg(feature = "v8")]
pub type tuple_f32_ref_f32_ref = __Cr_tuple_273e7<*mut f32, *mut f32, __tuple_impl_b870>;

#[cfg(feature = "unittests")]
pub type tuple_f32_f32 = __Cr_tuple_273e7<f32, f32, __tuple_impl_5d30>;

#[cfg(feature = "unittests")]
pub type tuple_Domain_Value_85b8 =
    __Cr_tuple_78ba7<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, __tuple_impl_9901>;

#[cfg(feature = "unittests")]
pub type tuple_Domain_Value_6703 = __Cr_tuple_5e5fd<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d, __tuple_impl_8387>;

#[cfg(feature = "unittests")]
pub type tuple_Domain_Simd128_4860 =
    __Cr_tuple_78ba7<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, __tuple_impl_72e5>;

#[cfg(feature = "unittests")]
pub type tuple_Domain_Simd128_7bfc =
    __Cr_tuple_5e5fd<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, __tuple_impl_bdd7>;

#[cfg(feature = "unittests")]
pub type tuple_Domain_Simd128_Domain_Simd128 = __Cr_tuple_273e7<Domain<Simd128>, Domain<Simd128>, __tuple_impl_eabc>;

#[cfg(feature = "unittests")]
pub type tuple_b07b = __Cr_tuple_78ba7<
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_f250,
>;

#[cfg(feature = "unittests")]
pub type tuple_5087 = __Cr_tuple_5e5fd<
    AggregateOfImpl_FunctionType_1_8b68,
    AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ArrayType_1_e6c3,
    __tuple_impl_a29b,
>;

#[cfg(feature = "unittests")]
pub type tuple_4461 = __Cr_tuple_273e7<AggregateOfImpl_NumType_1_7ad2, MapImpl_Lambda_3383, __tuple_impl_ac59>;

#[cfg(feature = "unittests")]
pub type tuple_3512 =
    __Cr_tuple_273e7<AggregateOfImpl_RecursionGroup_1_5817, AggregateOfImpl_RecursionGroup_1_5817, __tuple_impl_da3f>;

#[cfg(feature = "unittests")]
pub type tuple_b616 =
    __Cr_tuple_78ba7<ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>, __tuple_impl_0d2a>;

#[cfg(feature = "unittests")]
pub type tuple_632e = __Cr_tuple_78ba7<
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ArbitraryImpl_bool,
    __tuple_impl_f7e0,
>;

#[cfg(feature = "unittests")]
pub type tuple_4a47 = __Cr_tuple_5e5fd<
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    __tuple_impl_b895,
>;

#[cfg(feature = "unittests")]
pub type tuple_8e48 = __Cr_tuple_273e7<ArbitraryImpl_string, Domain<Value>, __tuple_impl_0955>;

#[cfg(feature = "unittests")]
pub type tuple_ArbitraryImpl_u8_f46a = __Cr_tuple_273e7<ArbitraryImpl<u8>, ElementOfImpl_EdgeKind, __tuple_impl_c92a>;

#[cfg(feature = "unittests")]
pub type tuple_4141 = __Cr_tuple_273e7<
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    __tuple_impl_c86d,
>;

#[cfg(feature = "unittests")]
pub type tuple_0142 = __Cr_tuple_273e7<BitFlagCombinationOfImpl_Flag, BitFlagCombinationOfImpl_Flag, __tuple_impl_477c>;

#[cfg(feature = "unittests")]
pub type tuple_CopyableAny_ref_1766 = __Cr_tuple_78ba7<
    *mut CopyableAny,
    *mut CopyableAny,
    *mut CopyableAny,
    *mut CopyableAny,
    __Cr___tuple_impl_1adcf<*mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_CopyableAny_ref_a2d1 =
    __Cr_tuple_5e5fd<*mut CopyableAny, *mut CopyableAny, *mut CopyableAny, __Cr___tuple_impl_71311<*mut CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_CopyableAny_ref_CopyableAny_ref_ad811 =
    __Cr_tuple_273e7<*mut CopyableAny, *mut CopyableAny, __Cr___tuple_impl_373bb<*mut CopyableAny>>;

#[cfg(feature = "unittests")]
pub type tuple_CopyableAny_7dda =
    __Cr_tuple_78ba7<CopyableAny, CopyableAny, CopyableAny, CopyableAny, __tuple_impl_8161>;

#[cfg(feature = "unittests")]
pub type tuple_CopyableAny_aefe = __Cr_tuple_5e5fd<CopyableAny, CopyableAny, CopyableAny, __tuple_impl_7823>;

#[cfg(feature = "unittests")]
pub type tuple_043d = __Cr_tuple_273e7<ElementOfImpl<i32, vector_i32>, ArbitraryImpl<i32>, __tuple_impl_2246>;

#[cfg(feature = "unittests")]
pub type tuple_28e7 = __Cr_tuple_78ba7<
    ElementOfImpl<vector_JsType, vector_vector_u8>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    __tuple_impl_c66a,
>;

#[cfg(feature = "unittests")]
pub type tuple_e332 = __Cr_tuple_78ba7<
    ElementOfImpl<vector_u16, vector_vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    __tuple_impl_4588,
>;

#[cfg(feature = "unittests")]
pub type tuple_03e4 = __Cr_tuple_273e7<ElementOfImpl<u32, vector_BigO>, InRangeImpl<u32>, __tuple_impl_9fdf>;

#[cfg(feature = "unittests")]
pub type tuple_3ebf = __Cr_tuple_273e7<ElementOfImpl_DriverActionKind, ArbitraryImpl<u8>, __tuple_impl_da61>;

#[cfg(feature = "unittests")]
pub type tuple_59cb =
    __Cr_tuple_5e5fd<ElementOfImpl_ThenSettleKind, ElementOfImpl_OpKind, ArbitraryImpl<u8>, __tuple_impl_6d97>;

#[cfg(feature = "unittests")]
pub type tuple_e635 = __Cr_tuple_78ba7<
    ElementOfImpl_WrapperKind,
    ElementOfImpl_OpKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
    __tuple_impl_82a2,
>;

#[cfg(feature = "unittests")]
pub type tuple_8f7e = __Cr_tuple_5e5fd<
    ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    __tuple_impl_2678,
>;

#[cfg(feature = "unittests")]
pub type tuple_fb12 = __Cr_tuple_273e7<ElementOfImpl_GenericKind, InRangeImpl<u32>, __tuple_impl_ae3b>;

#[cfg(feature = "unittests")]
pub type tuple_ElementOfImpl_ValueType = __Cr_tuple_39ed7<ElementOfImpl<ValueType, vector_ValueType>>;

#[cfg(feature = "unittests")]
pub type tuple_d730 = __Cr_tuple_5e5fd<ElementOfImpl_WasmOpcode, Domain<Float32>, Domain<Float32>, __tuple_impl_ca9e>;

#[cfg(feature = "unittests")]
pub type tuple_38d3 = __Cr_tuple_273e7<ElementOfImpl_WasmOpcode, Domain<Float32>, __tuple_impl_4a9f>;

#[cfg(feature = "unittests")]
pub type tuple_47a8 = __Cr_tuple_78ba7<
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_3_fe02,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_0162,
>;

#[cfg(feature = "unittests")]
pub type tuple_e0ae = __Cr_tuple_78ba7<
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector_FuzzBinopOp>,
    __Cr___tuple_impl_c7c5_0c7c5,
>;

#[cfg(feature = "unittests")]
pub type tuple_243e = __Cr_tuple_a3741<
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_4_f915,
    AggregateOfImpl_array_u8_16_0_89f1,
    AggregateOfImpl_array_u8_16_0_89f1,
    AggregateOfImpl_array_u8_16_0_89f1,
    AggregateOfImpl_array_u8_16_0_89f1,
    AggregateOfImpl_array_u8_16_0_89f1,
    AggregateOfImpl_array_u8_16_0_89f1,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_81d2,
>;

#[cfg(feature = "unittests")]
pub type tuple_f4d3 = __Cr_tuple_6331b<
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_2_fa4c,
    OneOfImpl_2538,
    InRangeImpl<u8>,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_a505,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_5068d<_Tp0, _Tp2, _Tp10, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp2, _Tp10)>,
}

#[cfg(feature = "unittests")]
pub type tuple_1b51 =
    __Cr_tuple_5068d<ElementOfImpl_WasmOpcode, InRangeImpl<u8>, ArbitraryImpl_bool, __tuple_impl_a5c4>;

#[cfg(feature = "unittests")]
pub type tuple_8946 = __Cr_tuple_5e5fd<
    *mut ElementOfImplCorpusType,
    *mut CopyableAny,
    *mut CopyableAny,
    __Cr___tuple_impl_ef43b<*mut ElementOfImplCorpusType, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_86b7 = __Cr_tuple_273e7<
    *mut ElementOfImplCorpusType,
    *mut CopyableAny,
    __Cr___tuple_impl_aa877<*mut ElementOfImplCorpusType, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_4051 = __Cr_tuple_78ba7<
    *mut ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut CopyableAny,
    *mut CopyableAny,
    __Cr___tuple_impl_30883<*mut ElementOfImplCorpusType, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_3d6d = __Cr_tuple_6331b<
    *mut ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    *mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    *mut u8,
    *mut i32,
    *mut bool,
    __tuple_impl_9507,
>;

#[cfg(feature = "unittests")]
pub type tuple_0d7b = __Cr_tuple_a3741<
    *mut ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut tuple_CopyableAny_7dda,
    *mut __Cr_array_b7f31<u8, 16>,
    *mut __Cr_array_b7f31<u8, 16>,
    *mut __Cr_array_b7f31<u8, 16>,
    *mut __Cr_array_b7f31<u8, 16>,
    *mut __Cr_array_b7f31<u8, 16>,
    *mut __Cr_array_b7f31<u8, 16>,
    *mut i32,
    *mut bool,
    __tuple_impl_437e,
>;

pub type tuple_2167 = __Cr_tuple_78ba7<
    *mut ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut u8,
    __Cr___tuple_impl_de887<*mut ElementOfImplCorpusType, *mut u8>,
>;

pub type tuple_bff9 = __Cr_tuple_5e5fd<
    *mut ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut u8,
    __Cr___tuple_impl_9d9cf<*mut ElementOfImplCorpusType, *mut u8>,
>;

#[cfg(feature = "unittests")]
pub type tuple_7a98 =
    __Cr_tuple_78ba7<*mut ElementOfImplCorpusType, *mut tuple_CopyableAny_aefe, *mut i32, *mut bool, __tuple_impl_43b0>;

pub type tuple_f23d = __Cr_tuple_273e7<
    *mut ElementOfImplCorpusType,
    *mut u8,
    __Cr___tuple_impl_236c9<*mut ElementOfImplCorpusType, *mut u8>,
>;

#[cfg(feature = "unittests")]
pub type tuple_b38f = __Cr_tuple_5e5fd<ElementOfImplCorpusType, CopyableAny, CopyableAny, __tuple_impl_10e1>;

#[cfg(feature = "unittests")]
pub type tuple_1705 = __Cr_tuple_273e7<ElementOfImplCorpusType, CopyableAny, __tuple_impl_3030>;

#[cfg(feature = "unittests")]
pub type tuple_c20e =
    __Cr_tuple_78ba7<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny, __tuple_impl_f2de>;

#[cfg(feature = "unittests")]
pub type tuple_5abf = __Cr_tuple_6331b<
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    u8,
    i32,
    bool,
    __tuple_impl_5645,
>;

#[cfg(feature = "unittests")]
pub type tuple_8723 = __Cr_tuple_a3741<
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_CopyableAny_7dda,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    i32,
    bool,
    __tuple_impl_5951,
>;

#[cfg(feature = "unittests")]
pub type tuple_59c5 =
    __Cr_tuple_78ba7<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8, __tuple_impl_c8fe>;

#[cfg(feature = "unittests")]
pub type tuple_cefd = __Cr_tuple_5068d<ElementOfImplCorpusType, u8, bool, __tuple_impl_cbe2>;

#[cfg(feature = "unittests")]
pub type tuple_225c = __Cr_tuple_5e5fd<ElementOfImplCorpusType, ElementOfImplCorpusType, u8, __tuple_impl_e2ca>;

#[cfg(feature = "unittests")]
pub type tuple_292b = __Cr_tuple_78ba7<ElementOfImplCorpusType, tuple_CopyableAny_aefe, i32, bool, __tuple_impl_ce55>;

#[cfg(feature = "unittests")]
pub type tuple_ElementOfImplCorpusType_u8 = __Cr_tuple_273e7<ElementOfImplCorpusType, u8, __tuple_impl_6ec3>;

#[cfg(feature = "unittests")]
pub type tuple_InRangeImpl_i8_ElementOfImpl_i8 =
    __Cr_tuple_273e7<InRangeImpl<i8>, ElementOfImpl<i8, vector_i8>, __tuple_impl_7b67>;

#[cfg(feature = "unittests")]
pub type tuple_InRangeImpl_i32_64c0 =
    __Cr_tuple_5e5fd<InRangeImpl<i32>, InRangeImpl<i32>, MapImpl_Lambda_InRangeImpl_i32, __tuple_impl_ce5d>;

#[cfg(feature = "unittests")]
pub type tuple_InRangeImpl_u8_6429 = __Cr_tuple_6bd31<InRangeImpl<u8>, __tuple_impl_9cdb>;

#[cfg(feature = "unittests")]
pub type tuple_ea4e = __Cr_tuple_273e7<MapImpl_Lambda_5faa, MapImpl_Lambda_e38c, __tuple_impl_d4aa>;

#[cfg(feature = "unittests")]
pub type tuple_71c3 = __Cr_tuple_273e7<OneOfImpl_a0e3, ArbitraryImpl_bool, __tuple_impl_db2c>;

#[cfg(feature = "unittests")]
pub type tuple_b943 = __Cr_tuple_273e7<
    SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_string_InRangeImpl_i8,
    __tuple_impl_6ce4,
>;

#[cfg(feature = "unittests")]
pub type tuple_43c3 =
    __Cr_tuple_273e7<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32, InRangeImpl<i32>, __tuple_impl_ca44>;

#[cfg(feature = "unittests")]
pub type tuple_ead1 = __Cr_tuple_616ed<
    SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    ElementOfImpl<DefaultExportKind, vector_JsType>,
    InRangeImpl<u8>,
    AggregateOfImpl_ThenExportSpec_1_e32b,
    SequenceContainerOfImpl_vector_StmtSpec_3667,
    __tuple_impl_6b0a,
>;

#[cfg(feature = "unittests")]
pub type tuple_2094 = __Cr_tuple_5e5fd<
    SequenceContainerOfImpl_4edc,
    SequenceContainerOfImpl_0fef,
    SequenceContainerOfImpl_cccd,
    __tuple_impl_b181,
>;

#[cfg(feature = "unittests")]
pub type tuple_4e98 =
    __Cr_tuple_273e7<SequenceContainerOfImpl_vector_SubType_db79, ElementOfImpl<bool, vector_bool>, __tuple_impl_df00>;

#[cfg(feature = "unittests")]
pub type tuple_6aaf = __Cr_tuple_273e7<
    SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_ValType_dc8a,
    __tuple_impl_30aa,
>;

#[cfg(feature = "unittests")]
pub type tuple_f5b0 = __Cr_tuple_5e5fd<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability, vector_Nullability>,
    __tuple_impl_69ad,
>;

#[cfg(feature = "unittests")]
pub type tuple_0e87 = __Cr_tuple_5e5fd<VariantOfImpl_fd79, ArbitraryImpl_bool, OneOfImpl_bebd, __tuple_impl_5c39>;

#[cfg(feature = "unittests")]
pub type tuple_ASTNode_ref_241d = __Cr_tuple_5e5fd<
    *mut ASTNode,
    *mut CopyableAny,
    *mut CopyableAny,
    __Cr___tuple_impl_0466d<*mut ASTNode, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type tuple_ASTNode_CopyableAny_CopyableAny = __Cr_tuple_5e5fd<ASTNode, CopyableAny, CopyableAny, __tuple_impl_e457>;

#[cfg(feature = "unittests")]
pub type tuple_a93c =
    __Cr_tuple_5e5fd<InGrammarImpl_PatternNode, Domain_Flags, Domain<vector_JsType>, __tuple_impl_7588>;

#[cfg(feature = "unittests")]
pub type tuple_8976 = __Cr_tuple_5e5fd<InGrammarImpl_PatternNode, Domain_Flags, Domain<vector_u16>, __tuple_impl_cb8e>;

#[cfg(feature = "v8")]
pub type tuple_i32_ref_783d = __Cr_tuple_640ff<
    *mut i32,
    *mut u32,
    *mut i32,
    *mut PropertyKey,
    *mut i32,
    *mut OptionalRef<MapRef>,
    __Cr___tuple_impl_32139,
>;

#[cfg(feature = "v8")]
pub type tuple_i32_ref_bool_ref = __Cr_tuple_273e7<*mut i32, *mut bool, __tuple_impl_df85>;

pub type __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_f0743 =
    __Cr_tuple_78ba7<*mut i32, *mut i32, *mut i32, *mut i32, __Cr___tuple_impl_1bf51<*mut i32>>;

pub type tuple_i32_ref_i32_ref_49d1 =
    __Cr_tuple_78ba7<*mut i32, *mut i32, *mut vector_JsType, *mut bool, __tuple_impl_7738>;

pub type __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_591fd =
    __Cr_tuple_5e5fd<*mut i32, *mut i32, *mut vector_JsType, __Cr___tuple_impl_35c87<*mut i32, *mut vector_JsType>>;

#[cfg(feature = "v8")]
pub type tuple_i32_ref_u32_ref = __Cr_tuple_273e7<*mut i32, *mut u32, __tuple_impl_ef12>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_i32_ref_DeoptimizeReason_ref_5ee9f =
    __Cr_tuple_273e7<*mut i32, *mut DeoptimizeReason, __Cr___tuple_impl_832eb<*mut i32, *mut DeoptimizeReason>>;

pub type tuple_i32_ref_MaybeAssignedFlag_ref = __Cr_tuple_273e7<*mut i32, *mut u8, __Cr___tuple_impl_d7e9b>;

#[cfg(feature = "unittests")]
pub type tuple_fn_i32_FunctionRef_fn = __Cr_tuple_5e5fd<
    Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
    i32,
    FunctionRef<unsafe fn(usize) -> bool>,
    __tuple_impl_63e9,
>;

#[cfg(feature = "unittests")]
pub type tuple_i32_ptr_ref_WasmGlobal_ptr_ref =
    __Cr_tuple_273e7<*mut *mut i32, *mut *const WasmGlobal, __tuple_impl_ee57>;

#[cfg(feature = "unittests")]
pub type tuple_i32_ptr_const_WasmGlobal_ptr = __Cr_tuple_273e7<*mut i32, *const WasmGlobal, __tuple_impl_e4f9>;

#[cfg(feature = "v8")]
pub type tuple_i32_bool_SourcePosition = __Cr_tuple_5e5fd<i32, bool, SourcePosition, __tuple_impl_1612>;

#[cfg(feature = "unittests")]
pub type tuple_i32_f64_f64 = __Cr_tuple_5e5fd<i32, f64, f64, __tuple_impl_ccf7>;

#[cfg(feature = "v8")]
pub type tuple_i32_i32_bool = __Cr_tuple_5e5fd<i32, i32, bool, __tuple_impl_b52c>;

#[cfg(feature = "unittests")]
pub type tuple_i32_i32_i32_i32_i32_i32 = __Cr_tuple_640ff<i32, i32, i32, i32, i32, i32, __tuple_impl_58a2>;

#[cfg(feature = "unittests")]
pub type tuple_i32_i32_i32_i32 = __Cr_tuple_78ba7<i32, i32, i32, i32, __tuple_impl_6265>;

#[cfg(feature = "unittests")]
pub type tuple_i32_i32_i32 = __Cr_tuple_5e5fd<i32, i32, i32, __tuple_impl_e71a>;

#[cfg(feature = "unittests")]
pub type tuple_i32_i32_tuple_i32 = __Cr_tuple_5e5fd<i32, i32, __Cr_tuple_39ed7<i32>, __tuple_impl_8225>;

#[cfg(feature = "unittests")]
pub type tuple_i32_i32_vector_u8_bool = __Cr_tuple_78ba7<i32, i32, vector_JsType, bool, __tuple_impl_48a5>;

#[cfg(feature = "unittests")]
pub type tuple_i32_i32_vector_u8 = __Cr_tuple_5e5fd<i32, i32, vector_JsType, __tuple_impl_d4b5>;

#[cfg(feature = "v8")]
pub type tuple_i32_i32_u32_i32_1dca = __Cr_tuple_640ff<i32, i32, u32, i32, *mut Label, *mut Label, __tuple_impl_e7bd>;

#[cfg(feature = "v8")]
pub type tuple_i32_i32_u32_u32_056c = __Cr_tuple_a3741<
    i32,
    i32,
    u32,
    u32,
    i32,
    u32,
    u32,
    u32,
    u32,
    *mut Label,
    *mut Label,
    *mut Label,
    __tuple_impl_313e,
>;

#[cfg(feature = "v8")]
pub type tuple_i32_i32_u32_u32_3a6f =
    __Cr_tuple_8dc33<i32, i32, u32, u32, i32, *mut Label, *mut Label, __tuple_impl_05bc>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_21735<
    _Tp0,
    _Tp1,
    _Tp2,
    _Tp3,
    _Tp4,
    _Tp5,
    _Tp6,
    _Tp7,
    _Tp8,
    _Tp9,
    _Tp10,
    _Tp11,
    _Tp12,
    _Tp13,
    _Tp14,
    _Tp15,
    _Tp16,
    _Tp17,
    _Tp18,
    _Tp19,
    T,
> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(
        _Tp0,
        _Tp1,
        _Tp2,
        _Tp3,
        _Tp4,
        _Tp5,
        _Tp6,
        _Tp7,
        _Tp8,
        _Tp9,
        _Tp10,
        _Tp11,
        _Tp12,
        _Tp13,
        _Tp14,
        _Tp15,
        _Tp16,
        _Tp17,
        _Tp18,
        _Tp19,
    )>,
}

#[cfg(feature = "v8")]
pub type tuple_i32_i32_4cc9 = __Cr_tuple_21735<
    i32,
    i32,
    Handle<ByteArray>,
    i32,
    *mut Label,
    i32,
    u32,
    u32,
    i32,
    i32,
    i32,
    u32,
    u32,
    *mut Label,
    u32,
    u32,
    *mut Label,
    u32,
    u32,
    *mut Label,
    __tuple_impl_9e60,
>;

#[cfg(feature = "v8")]
pub type tuple_i32_i32_7f20 =
    __Cr_tuple_640ff<i32, i32, Handle<ByteArray>, i32, *mut Label, *mut Label, __tuple_impl_1f97>;

#[cfg(feature = "v8")]
pub type tuple_i32_i32_Label_ptr = __Cr_tuple_5e5fd<i32, i32, *mut Label, __tuple_impl_209a>;

#[cfg(feature = "v8")]
pub type tuple_i32_i32 = __Cr_tuple_273e7<i32, i32, __tuple_impl_8f24>;

#[cfg(feature = "unittests")]
pub type tuple_i32_u32_u32 = __Cr_tuple_5e5fd<i32, u32, u32, __tuple_impl_d16a>;

#[cfg(feature = "v8")]
pub type tuple_i32_DeoptimizeReason = __Cr_tuple_273e7<i32, DeoptimizeReason, __tuple_impl_4267>;

#[cfg(feature = "v8")]
pub type tuple_i32_Label_ptr = __Cr_tuple_273e7<i32, *mut Label, __tuple_impl_fdf0>;

#[cfg(feature = "v8")]
pub type tuple_i32_MaybeAssignedFlag = __Cr_tuple_273e7<i32, MaybeAssignedFlag, __tuple_impl_0f0a>;

#[cfg(feature = "v8")]
pub type tuple_i32_1706 = __Cr_tuple_5e5fd<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    __tuple_impl_b256,
>;

#[cfg(feature = "v8")]
pub type tuple_i32_5ef2 = __Cr_tuple_5e5fd<i32, RegisterRepresentation, *const i8, __tuple_impl_fe71>;

#[cfg(feature = "unittests")]
pub type tuple_i32_TestCaseData = __Cr_tuple_273e7<i32, TestCaseData, __tuple_impl_fb7f>;

#[cfg(feature = "v8")]
pub type tuple_i32_Input_Input_af18 =
    __Cr_tuple_640ff<i32, Input, Input, Input, Input, Handle<FeedbackVector>, __tuple_impl_c561>;

#[cfg(feature = "v8")]
pub type tuple_i32_Input_Input_Input_Input = __Cr_tuple_616ed<i32, Input, Input, Input, Input, __tuple_impl_ffbf>;

#[cfg(feature = "v8")]
pub type tuple_i32_NodeType_3e5d = __Cr_tuple_640ff<
    i32,
    NodeType,
    PropertyConstness,
    PropertyKey,
    IsArrayLength,
    OptionalRef<MapRef>,
    __tuple_impl_ae24,
>;

#[cfg(feature = "v8")]
pub type tuple_i32_StackCheckFlag = __Cr_tuple_273e7<i32, RegExpMacroAssembler_StackCheckFlag, __tuple_impl_979d>;

#[cfg(feature = "v8")]
pub type tuple_isize_ref_u32_ref = __Cr_tuple_273e7<*mut isize, *mut u32, __tuple_impl_41f2>;

#[cfg(feature = "unittests")]
pub type tuple_isize_ptr_ref_WasmGlobal_ptr_ref =
    __Cr_tuple_273e7<*mut *mut isize, *mut *const WasmGlobal, __tuple_impl_b176>;

#[cfg(feature = "unittests")]
pub type tuple_isize_ptr_const_WasmGlobal_ptr = __Cr_tuple_273e7<*mut isize, *const WasmGlobal, __tuple_impl_8865>;

#[cfg(feature = "unittests")]
pub type tuple_i64_f64_f64 = __Cr_tuple_5e5fd<i64, f64, f64, __tuple_impl_333f>;

#[cfg(feature = "unittests")]
pub type tuple_i64_i64_i64 = __Cr_tuple_5e5fd<i64, i64, i64, __tuple_impl_a2ad>;

#[cfg(feature = "unittests")]
pub type tuple_i64_i64 = __Cr_tuple_273e7<i64, i64, __tuple_impl_631d>;

#[cfg(feature = "unittests")]
pub type tuple_isize_f64_f64 = __Cr_tuple_5e5fd<isize, f64, f64, __tuple_impl_90d6>;

#[cfg(feature = "unittests")]
pub type tuple_isize_isize_isize = __Cr_tuple_5e5fd<isize, isize, isize, __tuple_impl_a54a>;

#[cfg(feature = "unittests")]
pub type tuple_isize_isize = __Cr_tuple_273e7<isize, isize, __tuple_impl_9270>;

#[cfg(feature = "unittests")]
pub type tuple_i16_f64_f64 = __Cr_tuple_5e5fd<i16, f64, f64, __tuple_impl_e959>;

#[cfg(feature = "v8")]
pub type tuple_i16_i32_u32 = __Cr_tuple_5e5fd<i16, i32, u32, __tuple_impl_2158>;

#[cfg(feature = "v8")]
pub type tuple_i16_i32_Label_ptr = __Cr_tuple_5e5fd<i16, i32, *mut Label, __tuple_impl_16a8>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_3642 = __Cr_tuple_21735<
    i16,
    i16,
    *const u8,
    i32,
    u32,
    i16,
    u32,
    u32,
    i16,
    i32,
    i16,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    __tuple_impl_2313,
>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_const_u8_ptr_i32_u32_u32 =
    __Cr_tuple_640ff<i16, i16, *const u8, i32, u32, u32, __tuple_impl_006f>;

#[cfg(feature = "unittests")]
pub type tuple_i16_i16_i16 = __Cr_tuple_5e5fd<i16, i16, i16, __tuple_impl_95a0>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u32_u32_5949 =
    __Cr_tuple_a3741<i16, i16, u32, u32, i32, u32, u32, u32, u32, u32, u32, u32, __tuple_impl_3920>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u32_u32_35e8 = __Cr_tuple_a3741<
    i16,
    i16,
    u32,
    u32,
    i32,
    u32,
    u32,
    u32,
    u32,
    *mut Label,
    *mut Label,
    *mut Label,
    __tuple_impl_a3db,
>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_3bcd = __Cr_tuple_8dc33<i16, i16, u16, *const u8, i32, u32, u32, __tuple_impl_6af5>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_i32_u32_u32 = __Cr_tuple_640ff<i16, i16, u16, i32, u32, u32, __tuple_impl_aba6>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_i32_318b = __Cr_tuple_640ff<i16, i16, u16, i32, *mut Label, *mut Label, __tuple_impl_8503>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_u32_i32_u32_u32 = __Cr_tuple_8dc33<i16, i16, u16, u32, i32, u32, u32, __tuple_impl_bc1d>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_u32_186c =
    __Cr_tuple_8dc33<i16, i16, u16, u32, i32, *mut Label, *mut Label, __Cr___tuple_impl_522f_8522f>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_u16_i32_u32_u32 = __Cr_tuple_8dc33<i16, i16, u16, u16, i32, u32, u32, __tuple_impl_7a89>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_u16_381b =
    __Cr_tuple_8dc33<i16, i16, u16, u16, i32, *mut Label, *mut Label, __tuple_impl_3758>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_u16_50c0 =
    __Cr_tuple_8dc33<i16, i16, u16, ZoneVector<u8>, i32, *mut Label, *mut Label, __tuple_impl_1c10>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_8909 = __Cr_tuple_21735<
    i16,
    i16,
    ZoneVector<u8>,
    i32,
    *mut Label,
    i16,
    u32,
    u32,
    i16,
    i32,
    i16,
    u32,
    u32,
    *mut Label,
    u32,
    u32,
    *mut Label,
    u32,
    u32,
    *mut Label,
    __tuple_impl_093b,
>;

#[cfg(feature = "v8")]
pub type tuple_i16_i16_586d =
    __Cr_tuple_640ff<i16, i16, ZoneVector<u8>, i32, *mut Label, *mut Label, __tuple_impl_244a>;

#[cfg(feature = "unittests")]
pub type tuple_i16_i16 = __Cr_tuple_273e7<i16, i16, __tuple_impl_2148>;

#[cfg(feature = "v8")]
pub type tuple_i16_u32 = __Cr_tuple_273e7<i16, u32, __tuple_impl_ddc6>;

#[cfg(feature = "v8")]
pub type tuple_i16_Label_ptr = __Cr_tuple_273e7<i16, *mut Label, __tuple_impl_4a8c>;

#[cfg(feature = "v8")]
pub type tuple_beef = __Cr_tuple_273e7<*mut __hash_map_iterator<__hash_iterator_846e>, *mut bool, __tuple_impl_8a92>;

#[cfg(feature = "v8")]
pub type tuple_36be = __Cr_tuple_273e7<*mut __hash_map_iterator<__hash_iterator_ba9d>, *mut bool, __tuple_impl_5afd>;

#[cfg(feature = "v8")]
pub type tuple_208d = __Cr_tuple_273e7<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block, __tuple_impl_1d8b>;

pub type tuple_array_i32_4 = __Cr_tuple_39ed7<__Cr_array_b7f31<i32, 4>>;

pub type tuple_array_u8_16 = __Cr_tuple_39ed7<__Cr_array_b7f31<u8, 16>>;

pub type tuple_array_u8_32 = __Cr_tuple_39ed7<__Cr_array_b7f31<u8, 32>>;

#[cfg(feature = "unittests")]
pub type tuple_array_Simd128_4_a123 =
    __Cr_tuple_78ba7<__Cr_array_b7f31<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool, __tuple_impl_bc82>;

pub type tuple_e09b = __Cr_tuple_273e7<integral_constant<i32>, integral_constant<i32>, __Cr___tuple_impl_a259d>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_3e009 {
    pub __base_: __Cr___tuple_impl_44bd7,
}

pub type tuple_ab11 =
    __Cr_tuple_5e5fd<integral_constant<i32>, integral_constant<i32>, integral_constant<i32>, __Cr___tuple_impl_4d5b3>;

#[cfg(feature = "v8")]
pub type tuple_b53e = __Cr_tuple_78ba7<
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    __tuple_impl_2e8e,
>;

pub type tuple_c3a7 = __Cr_tuple_640ff<
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    __Cr___tuple_impl_5f673,
>;

pub type tuple_1b0e = __Cr_tuple_8dc33<
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    __Cr___tuple_impl_880d1,
>;

#[cfg(feature = "v8")]
pub type tuple_8601 = __Cr_tuple_21735<
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    __tuple_impl_1cb3,
>;

#[cfg(feature = "v8")]
pub type tuple_a53f = __Cr_tuple_a3741<
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    integral_constant<i32>,
    __tuple_impl_7230,
>;

pub type __Cr_tuple_list_i32_ref_list_i32_ref_f2403 =
    __Cr_tuple_273e7<*mut list_i32, *mut list_i32, __Cr___tuple_impl_f4d9d<*mut list_i32>>;

#[cfg(feature = "unittests")]
pub type tuple_list_i32_list_i32 = __Cr_tuple_273e7<list_i32, list_i32, __tuple_impl_e44b>;

#[cfg(feature = "unittests")]
pub type tuple_8320 = __Cr_tuple_5e5fd<
    *mut list_6dd3,
    *mut list_ElementOfImplCorpusType,
    *mut list_tuple_ElementOfImplCorpusType_u8,
    __tuple_impl_7e74,
>;

#[cfg(feature = "unittests")]
pub type tuple_fff1 =
    __Cr_tuple_5e5fd<list_6dd3, list_ElementOfImplCorpusType, list_tuple_ElementOfImplCorpusType_u8, __tuple_impl_fec7>;

#[cfg(feature = "unittests")]
pub type tuple_3caf = __Cr_tuple_273e7<*mut list_98dd, *mut list_98dd, __tuple_impl_55df>;

#[cfg(feature = "unittests")]
pub type tuple_4b37 = __Cr_tuple_273e7<list_98dd, list_98dd, __tuple_impl_6f6c>;

#[cfg(feature = "unittests")]
pub type tuple_d637 = __Cr_tuple_273e7<*mut list_c7b7, *mut ElementOfImplCorpusType, __tuple_impl_0367>;

#[cfg(feature = "unittests")]
pub type tuple_7018 = __Cr_tuple_273e7<list_c7b7, ElementOfImplCorpusType, __tuple_impl_37aa>;

#[cfg(feature = "unittests")]
pub type tuple_078b = __Cr_tuple_616ed<
    *mut list_tuple_u8_ElementOfImplCorpusType,
    *mut ElementOfImplCorpusType,
    *mut u8,
    *mut tuple_225c,
    *mut list_db77,
    __tuple_impl_5d86,
>;

#[cfg(feature = "unittests")]
pub type tuple_5bd2 = __Cr_tuple_616ed<
    list_tuple_u8_ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    u8,
    tuple_225c,
    list_db77,
    __tuple_impl_855d,
>;

#[cfg(feature = "unittests")]
pub type tuple_9b3d = __Cr_tuple_78ba7<
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_4966,
>;

#[cfg(feature = "unittests")]
pub type tuple_fe5a = __Cr_tuple_5e5fd<
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_2d44,
>;

#[cfg(feature = "unittests")]
pub type tuple_fbea = __Cr_tuple_273e7<
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_6f94,
>;

#[cfg(feature = "unittests")]
pub type tuple_34ca = __Cr_tuple_5e5fd<
    __Cr_optional_15d95<usize>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_488f,
>;

#[cfg(feature = "unittests")]
pub type tuple_d792 = __Cr_tuple_273e7<
    __Cr_optional_15d95<usize>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_5736,
>;

#[cfg(feature = "unittests")]
pub type tuple_ebea = __Cr_tuple_78ba7<
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<usize>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_93a5,
>;

#[cfg(feature = "unittests")]
pub type tuple_166c = __Cr_tuple_6331b<
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<usize>,
    optional_tuple_CopyableAny_CopyableAny,
    optional_a58a,
    __Cr_optional_15d95<u8>,
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<bool>,
    __tuple_impl_8c67,
>;

#[cfg(feature = "unittests")]
pub type tuple_9442 = __Cr_tuple_a3741<
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<usize>,
    __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
    optional_array_u8_16,
    optional_array_u8_16,
    optional_array_u8_16,
    optional_array_u8_16,
    optional_array_u8_16,
    optional_array_u8_16,
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<bool>,
    __tuple_impl_ff77,
>;

#[cfg(feature = "unittests")]
pub type tuple_53df = __Cr_tuple_78ba7<
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<u8>,
    __tuple_impl_5b95,
>;

#[cfg(feature = "unittests")]
pub type tuple_7d94 = __Cr_tuple_5e5fd<
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<u8>,
    __tuple_impl_e26d,
>;

#[cfg(feature = "unittests")]
pub type tuple_0c20 = __Cr_tuple_78ba7<
    __Cr_optional_15d95<usize>,
    __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>,
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<bool>,
    __tuple_impl_c49a,
>;

#[cfg(feature = "unittests")]
pub type tuple_a034 = __Cr_tuple_273e7<__Cr_optional_15d95<usize>, __Cr_optional_15d95<u8>, __tuple_impl_7e7f>;

#[cfg(feature = "unittests")]
pub type tuple_optional_ASTNode_c1c6 = __Cr_tuple_5e5fd<
    __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_d8c4,
>;

#[cfg(feature = "unittests")]
pub type tuple_optional_i32_7fe4 = __Cr_tuple_78ba7<
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<i32>,
    __tuple_impl_f353,
>;

#[cfg(feature = "unittests")]
pub type tuple_optional_i32_3e04 = __Cr_tuple_78ba7<
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<i32>,
    __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>,
    __Cr_optional_15d95<bool>,
    __tuple_impl_4269,
>;

#[cfg(feature = "unittests")]
pub type tuple_optional_i32_85e9 = __Cr_tuple_5e5fd<
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<i32>,
    __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>,
    __tuple_impl_166c,
>;

#[cfg(feature = "unittests")]
pub type tuple_optional_list_CopyableAny =
    __Cr_tuple_39ed7<__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>>;

#[cfg(feature = "unittests")]
pub type tuple_32f2 = __Cr_tuple_273e7<
    __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>,
    __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>,
    __tuple_impl_468b,
>;

#[cfg(feature = "unittests")]
pub type tuple_eb07 = __Cr_tuple_5e5fd<
    __Cr_optional_695cf<list_6dd3, __optional_move_base_193f>,
    __Cr_optional_695cf<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>,
    __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>,
    __tuple_impl_5c5c,
>;

#[cfg(feature = "unittests")]
pub type tuple_90ff = __Cr_tuple_273e7<
    __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>,
    __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>,
    __tuple_impl_9c1d,
>;

#[cfg(feature = "unittests")]
pub type tuple_1fef = __Cr_tuple_273e7<
    __Cr_optional_695cf<list_c7b7, __optional_move_base_a676>,
    __Cr_optional_15d95<usize>,
    __tuple_impl_400d,
>;

#[cfg(feature = "unittests")]
pub type tuple_cc1f = __Cr_tuple_39ed7<__Cr_optional_695cf<list_c801, __optional_move_base_6a5a>>;

#[cfg(feature = "unittests")]
pub type tuple_0c57 = __Cr_tuple_616ed<
    __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>,
    __Cr_optional_15d95<usize>,
    __Cr_optional_15d95<u8>,
    __Cr_optional_695cf<tuple_225c, __optional_move_base_6f27>,
    __Cr_optional_695cf<list_db77, __optional_move_base_a606>,
    __tuple_impl_4f47,
>;

#[cfg(feature = "unittests")]
pub type tuple_f006 = __Cr_tuple_39ed7<__Cr_optional_695cf<list_24c3, __optional_move_base_7014>>;

#[cfg(feature = "unittests")]
pub type tuple_optional_string_966a = __Cr_tuple_273e7<
    __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __tuple_impl_0d71,
>;

#[cfg(feature = "unittests")]
pub type tuple_optional_string_optional_string = __Cr_tuple_273e7<
    __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __tuple_impl_1ff8,
>;

pub type tuple_optional_string = __Cr_tuple_39ed7<__Cr_optional_695cf<string, __optional_move_base_string_0>>;

#[cfg(feature = "unittests")]
pub type tuple_6261 = __Cr_tuple_78ba7<
    __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
    __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    __Cr_optional_15d95<i32>,
    __Cr_optional_15d95<bool>,
    crate::test_::unittests::copies::lib::tuple::__tuple_impl_05a4,
>;

#[cfg(feature = "unittests")]
pub type tuple_2f70 = __Cr_tuple_39ed7<__Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_83f8_383f8 = __Cr_tuple_39ed7<__Cr_optional_695cf<tuple_f893, __optional_move_base_8706>>;

#[cfg(feature = "unittests")]
pub type tuple_08f8 = __Cr_tuple_273e7<
    __Cr_optional_695cf<variant_1f78, __optional_move_base_712c>,
    __Cr_optional_15d95<bool>,
    __tuple_impl_5f02,
>;

#[cfg(feature = "unittests")]
pub type tuple_optional_vector_i32_optional_i32 = __Cr_tuple_273e7<
    __Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>,
    __Cr_optional_15d95<i32>,
    __tuple_impl_00b1,
>;

#[cfg(feature = "unittests")]
pub type tuple_optional_u8_9e62 =
    __Cr_tuple_273e7<__Cr_optional_15d95<u8>, __Cr_optional_15d95<usize>, __tuple_impl_a383>;

#[cfg(feature = "unittests")]
pub type tuple_optional_u8_0002 = __Cr_tuple_6bd31<__Cr_optional_15d95<u8>, __tuple_impl_8fde>;

#[cfg(feature = "v8")]
pub type tuple_98a2 = __Cr_tuple_273e7<
    *mut __Cr_optional_695cf<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>,
    *mut SparseOpIndexSideTable<BlockIndex>,
    __tuple_impl_3aa7,
>;

pub type tuple_pair_i32_i32_ref = __Cr_tuple_39ed7<*mut pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type tuple_pair_i32_String16_ref = __Cr_tuple_39ed7<*mut pair<i32, String16>>;

pub type __Cr_tuple_pair_usize_usize_ref_de7e6 = __Cr_tuple_39ed7<*mut pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type tuple_pair_usize_Symbol_ptr_ref = __Cr_tuple_39ed7<*mut pair<usize, *mut Symbol>>;

#[cfg(feature = "unittests")]
pub type tuple_set_i32_set_i32 = __Cr_tuple_273e7<set_i32, set_i32, __tuple_impl_d8fe>;

#[cfg(feature = "v8")]
pub type tuple_6fd1 = __Cr_tuple_273e7<*mut shared_ptr<NativeModule, *mut NativeModule>, *mut bool, __tuple_impl_9a49>;

#[cfg(feature = "v8")]
pub type tuple_shared_ptr_NativeModule_bool =
    __Cr_tuple_273e7<shared_ptr<NativeModule, *mut NativeModule>, bool, __tuple_impl_9b4c>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_string_ref_CopyableAny_ref_f9e27 =
    __Cr_tuple_273e7<*mut string, *mut CopyableAny, __Cr___tuple_impl_15775<*mut string, *mut CopyableAny>>;

pub type __Cr_tuple_string_ref_string_ref_45939 =
    __Cr_tuple_273e7<*mut string, *mut string, __Cr___tuple_impl_de653<*mut string>>;

#[cfg(feature = "unittests")]
pub type tuple_string_CopyableAny = __Cr_tuple_273e7<string, CopyableAny, __tuple_impl_2773>;

#[cfg(feature = "unittests")]
pub type tuple_string_string = __Cr_tuple_273e7<string, string, __tuple_impl_188b>;

#[cfg(feature = "unittests")]
pub type tuple_string_Flags_vector_u8 = __Cr_tuple_5e5fd<string, Flags<i32, i32>, vector_JsType, __tuple_impl_a0ce>;

#[cfg(feature = "unittests")]
pub type tuple_string_Flags_vector_u16 = __Cr_tuple_5e5fd<string, Flags<i32, i32>, vector_u16, __tuple_impl_d6b7>;

pub type __Cr_tuple_string_view_ref_c4d50 = __Cr_tuple_39ed7<*mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type tuple_d7a2 =
    __Cr_tuple_78ba7<*mut tuple_CopyableAny_7dda, *mut CopyableAny, *mut i32, *mut bool, __tuple_impl_3219>;

#[cfg(feature = "unittests")]
pub type tuple_8356 = __Cr_tuple_78ba7<tuple_CopyableAny_7dda, CopyableAny, i32, bool, __tuple_impl_0400>;

#[cfg(feature = "redline")]
pub type tuple_b298 =
    __Cr_tuple_273e7<unique_ptr___thread_struct, Harness_Run_Lambda, __Cr___tuple_impl_5ead5<Harness_Run_Lambda>>;

#[cfg(feature = "v8")]
impl<_Tp1: Copy> __Cr_tuple_273e7<unique_ptr___thread_struct, _Tp1, __Cr___tuple_impl_5ead5<_Tp1>> {
    #[inline]
    pub unsafe fn __Cr_dtor_448ed(this: *mut Self) { __Cr___tuple_impl_5ead5::<_Tp1>::dtor(&raw mut (*this).__base_); }

    #[inline]
    pub unsafe fn new_unique_ptr___thread_struct_ref(__u: *mut unique_ptr___thread_struct, __u_2: *mut _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5ead5::<_Tp1>::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "redline")]
pub type tuple_96ed =
    __Cr_tuple_273e7<unique_ptr___thread_struct, Worker_Launch_Lambda, __Cr___tuple_impl_5ead5<Worker_Launch_Lambda>>;

#[cfg(feature = "unittests")]
pub type tuple_76ee = __Cr_tuple_273e7<
    unique_ptr___thread_struct,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
    __Cr___tuple_impl_5ead5<ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745>,
>;

#[cfg(feature = "unittests")]
pub type tuple_672b = __Cr_tuple_273e7<
    unique_ptr___thread_struct,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
    __Cr___tuple_impl_5ead5<ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750>,
>;

#[cfg(feature = "unittests")]
pub type tuple_e960 = __Cr_tuple_273e7<
    unique_ptr___thread_struct,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
    __Cr___tuple_impl_5ead5<ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756>,
>;

#[cfg(feature = "unittests")]
pub type tuple_706f = __Cr_tuple_273e7<
    unique_ptr___thread_struct,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
    __Cr___tuple_impl_5ead5<ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762>,
>;

#[cfg(feature = "unittests")]
pub type tuple_aa3a = __Cr_tuple_273e7<
    unique_ptr___thread_struct,
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
    __Cr___tuple_impl_5ead5<
        ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
    >,
>;

#[cfg(feature = "unittests")]
pub type tuple_2f34 = __Cr_tuple_273e7<
    unique_ptr___thread_struct,
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
    __Cr___tuple_impl_5ead5<
        ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
    >,
>;

#[cfg(feature = "unittests")]
pub type tuple_551e = __Cr_tuple_273e7<
    unique_ptr___thread_struct,
    __bind_front_t<*mut Runtime_Watchdog, __tuple_impl_ca8d>,
    __tuple_impl_dbb8,
>;

#[cfg(feature = "benchmarks")]
pub type tuple_1a69 = __Cr_tuple_5e5fd<
    unique_ptr___thread_struct,
    __Cr_function_703b7<*const __policy_storage, i32>,
    i32,
    __tuple_impl_5f96,
>;

#[cfg(feature = "testing")]
pub type tuple_b790 = __Cr_tuple_640ff<
    unique_ptr___thread_struct,
    Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
    *mut Engine,
    *mut Shared_Module,
    *mut mutex,
    i32,
    __tuple_impl_b25c,
>;

#[cfg(feature = "unittests")]
pub type tuple_e0f7 =
    __Cr_tuple_5e5fd<unique_ptr___thread_struct, rt::MemberFn, *mut __async_assoc_state_i32_bc60, __tuple_impl_98e9>;

#[cfg(feature = "unittests")]
pub type tuple_122e = __Cr_tuple_273e7<unique_ptr_IdleTask, *const SourceLocation, __tuple_impl_85e2>;

#[cfg(feature = "unittests")]
pub type tuple_unique_ptr_Task_e724 =
    __Cr_tuple_273e7<__Cr_unique_ptr_Task_abff1, *const SourceLocation, __tuple_impl_27c7>;

#[cfg(feature = "unittests")]
pub type tuple_unique_ptr_Task_cb6d =
    __Cr_tuple_5e5fd<__Cr_unique_ptr_Task_abff1, f64, *const SourceLocation, __tuple_impl_c027>;

#[cfg(feature = "unittests")]
pub type tuple_7caf = __Cr_tuple_5e5fd<
    variant_ElementOfImplCorpusType_u32,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    __tuple_impl_f1ee,
>;

#[cfg(feature = "unittests")]
pub type tuple_d73d = __Cr_tuple_5e5fd<variant_00fe, bool, variant_ElementOfImplCorpusType_u32, __tuple_impl_ce81>;

#[cfg(feature = "unittests")]
pub type tuple_3581 = __Cr_tuple_273e7<*mut variant_1f78, *mut bool, __tuple_impl_9325>;

#[cfg(feature = "unittests")]
pub type tuple_f893 = __Cr_tuple_273e7<variant_1f78, bool, __tuple_impl_c957>;

pub type __Cr_tuple_vector_i32_ref_i32_ref_385df =
    __Cr_tuple_273e7<*mut vector_i32, *mut i32, __Cr___tuple_impl_509b5<*mut vector_i32, *mut i32>>;

#[cfg(feature = "unittests")]
pub type tuple_vector_i32_i32 = __Cr_tuple_273e7<vector_i32, i32, __tuple_impl_55a5>;

#[cfg(feature = "v8")]
pub type tuple_vector_ValueType_vector_u8 = __Cr_tuple_273e7<vector_ValueType, vector_JsType, __tuple_impl_0343>;

#[cfg(feature = "v8")]
pub type tuple_d4c2 = __Cr_tuple_273e7<*mut vector_WasmCode_ptr, *mut vector_JsType, __tuple_impl_a3dd>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_EmbedderStackState = __Cr_tuple_39ed7<Matcher<EmbedderStackState, EmbedderStackState>>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_GCConfig = __Cr_tuple_39ed7<Matcher<GCConfig, GCConfig>>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_f64 = __Cr_tuple_39ed7<Matcher<f64, f64>>;

#[cfg(feature = "unittests")]
pub type tuple_6c30 = __Cr_tuple_273e7<
    Matcher<unique_ptr_IdleTask, unique_ptr_IdleTask>,
    Matcher<*const SourceLocation, SourceLocation>,
    __tuple_impl_3c1a,
>;

#[cfg(feature = "unittests")]
pub type tuple_fe2e = __Cr_tuple_273e7<
    Matcher<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
    Matcher<*const SourceLocation, SourceLocation>,
    __tuple_impl_a2cf,
>;

#[cfg(feature = "unittests")]
pub type tuple_01b8 = __Cr_tuple_5e5fd<
    Matcher<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
    Matcher<f64, f64>,
    Matcher<*const SourceLocation, SourceLocation>,
    __tuple_impl_51d9,
>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_usize = __Cr_tuple_39ed7<Matcher<usize, usize>>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_Isolate_ptr_Matcher_u32 =
    __Cr_tuple_273e7<Matcher<*mut Isolate, *mut Isolate>, Matcher<u32, u32>, __tuple_impl_3b83>;

#[cfg(feature = "unittests")]
pub type tuple_b8cb = __Cr_tuple_273e7<Matcher<*mut Isolate, *mut Isolate>, Matcher_Local_Object, __tuple_impl_ff1d>;

#[cfg(feature = "unittests")]
pub type tuple_0804 =
    __Cr_tuple_273e7<Matcher<*mut Isolate, *mut Isolate>, Matcher_Local_SharedArrayBuffer, __tuple_impl_8162>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_Isolate_ptr = __Cr_tuple_39ed7<Matcher<*mut Isolate, *mut Isolate>>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_Node_ptr_fb6a = __Cr_tuple_5e5fd<
    Matcher<*mut Node, *mut Node>,
    Matcher<*mut Node, *mut Node>,
    Matcher<u32, u32>,
    __tuple_impl_1d30,
>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_Node_ptr_c7d4 = __Cr_tuple_78ba7<
    Matcher<*mut Node, *mut Node>,
    Matcher<*mut Node, *mut Node>,
    Matcher<*mut Node, *mut Node>,
    Matcher<*mut Node, *mut Node>,
    __tuple_impl_b827,
>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_Node_ptr_829d =
    __Cr_tuple_273e7<Matcher<*mut Node, *mut Node>, Matcher<*mut Node, *mut Node>, __tuple_impl_aaf5>;

#[cfg(feature = "unittests")]
pub type tuple_Matcher_Node_ptr = __Cr_tuple_39ed7<Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type tuple_b976 = __Cr_tuple_78ba7<
    PolymorphicMatcher<EndsWithMatcher_string>,
    PolymorphicMatcher<HasSubstrMatcher_string>,
    PolymorphicMatcher<HasSubstrMatcher_string>,
    PolymorphicMatcher<HasSubstrMatcher_string>,
    __tuple_impl_9685,
>;

#[cfg(feature = "unittests")]
pub type tuple_c241 = __Cr_tuple_273e7<
    PolymorphicMatcher<HasSubstrMatcher_string>,
    PolymorphicMatcher<HasSubstrMatcher_string>,
    __tuple_impl_dde8,
>;

#[cfg(feature = "unittests")]
pub type tuple_b129 = __Cr_tuple_273e7<
    CartesianProductHolder_bf7d,
    Option<unsafe fn(*mut string, TestParamInfo<tuple_bool_bool>)>,
    __tuple_impl_d91e,
>;

#[cfg(feature = "unittests")]
pub type tuple_1300 = __Cr_tuple_273e7<EqMatcher<i32>, EqMatcher<i32>, __tuple_impl_6f1a>;

#[cfg(feature = "unittests")]
pub type tuple_db05 = __Cr_tuple_273e7<ParamGenerator<bool>, ParamGenerator<bool>, __tuple_impl_b216>;

#[cfg(feature = "unittests")]
pub type tuple_6a3d = __Cr_tuple_273e7<ParamGenerator<i32>, ParamGenerator<TestCaseData>, __tuple_impl_a9e2>;

#[cfg(feature = "unittests")]
pub type tuple_ParamGenerator_path_Lambda = __Cr_tuple_273e7<
    ParamGenerator<path>,
    interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d8620,
    __tuple_impl_1c6f,
>;

#[cfg(feature = "unittests")]
pub type tuple_5dbb = __Cr_tuple_273e7<ParamGenerator<u8>, CartesianProductHolder_7e77, __tuple_impl_a0af>;

#[cfg(feature = "unittests")]
pub type tuple_fd94 = __Cr_tuple_273e7<ParamGenerator<u8>, ParamGenerator<tuple_016c>, __tuple_impl_a31b>;

#[cfg(feature = "unittests")]
pub type tuple_0367 = __Cr_tuple_273e7<ParamGenerator<u8>, ParamGenerator<MachineType>, __tuple_impl_2e16>;

#[cfg(feature = "unittests")]
pub type tuple_c1e4 = __Cr_tuple_273e7<ParamGenerator<u8>, ParamGenerator<u8>, __tuple_impl_61f3>;

#[cfg(feature = "unittests")]
pub type tuple_cf18 = __Cr_tuple_273e7<
    ParamGenerator<u8>,
    internal_ValueArray_a8cdf<WriteBarrierKind, FlatTupleBase_15f7>,
    __tuple_impl_18a7,
>;

#[cfg(feature = "unittests")]
pub type tuple_e134 = __Cr_tuple_273e7<ParamGenerator<i32>, ParamGenerator<i32>, __tuple_impl_9678>;

#[cfg(feature = "testing")]
impl<T: Copy> __Cr_tuple_39ed7<ParamGenerator<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_6f64f(this: *mut Self) {
        __Cr___tuple_impl_5e553::<ParamGenerator<T>>::__Cr_dtor_b0e99(&raw mut (*this).__base_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_617_43ef3(__u: *mut ParamGenerator<T>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<ParamGenerator<T>>::__Cr_new___forward_args_T_496_bca67(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

#[cfg(feature = "unittests")]
pub type tuple_43bb =
    __Cr_tuple_5e5fd<ParamGenerator<ValueType>, ParamGenerator<bool>, ParamGenerator_SharedFlag, __tuple_impl_35d4>;

#[cfg(feature = "unittests")]
pub type tuple_83fc = __Cr_tuple_273e7<ParamGenerator<ValueType>, ParamGenerator_SharedFlag, __tuple_impl_5574>;

#[cfg(feature = "unittests")]
pub type tuple_bc29 = __Cr_tuple_273e7<ParamIterator<bool>, ParamIterator<bool>, __tuple_impl_93ac>;

#[cfg(feature = "unittests")]
pub type tuple_a58d = __Cr_tuple_273e7<ParamIterator<i32>, ParamIterator<TestCaseData>, __tuple_impl_f856>;

#[cfg(feature = "unittests")]
pub type tuple_20ef = __Cr_tuple_273e7<ParamIterator<u8>, ParamIterator<tuple_016c>, __tuple_impl_8fc7>;

#[cfg(feature = "unittests")]
pub type tuple_989a = __Cr_tuple_273e7<ParamIterator<u8>, ParamIterator<MachineType>, __tuple_impl_4a60>;

#[cfg(feature = "unittests")]
pub type tuple_1c64 = __Cr_tuple_273e7<ParamIterator<u8>, ParamIterator<u8>, __tuple_impl_4bb0>;

#[cfg(feature = "unittests")]
pub type tuple_d12a = __Cr_tuple_273e7<ParamIterator<i32>, ParamIterator<i32>, __tuple_impl_e5b3>;

#[cfg(feature = "unittests")]
pub type tuple_c047 =
    __Cr_tuple_5e5fd<ParamIterator<ValueType>, ParamIterator<bool>, ParamIterator_SharedFlag, __tuple_impl_5ea7>;

#[cfg(feature = "unittests")]
pub type tuple_a824 = __Cr_tuple_273e7<ParamIterator<ValueType>, ParamIterator_SharedFlag, __tuple_impl_41a1>;

#[cfg(feature = "unittests")]
pub type tuple_3d78 = __Cr_tuple_273e7<
    internal_ValueArray_cb361<i32, FlatTupleBase_888a>,
    ParamGenerator<TestCaseData>,
    __tuple_impl_3997,
>;

#[cfg(feature = "unittests")]
pub type tuple_782c = __Cr_tuple_273e7<
    internal_ValueArray_b7f49<FlagAndName, FlatTupleBase_f06c>,
    Option<unsafe fn(*mut string, TestParamInfo<FlagAndName>)>,
    __tuple_impl_c4bd,
>;

#[cfg(feature = "unittests")]
pub type tuple_3599 = __Cr_tuple_273e7<
    internal_ValueArray_b7f49<MicrotaskQueueTestConfig, FlatTupleBase_a171>,
    internal_gtest_MicrotaskQueueTest_EvalGenerateName__Lambda_744_dfa57,
    __tuple_impl_8b86,
>;

#[cfg(feature = "unittests")]
pub type tuple_1658 = __Cr_tuple_5e5fd<
    ValueArray_fb8a,
    internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
    internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
    __tuple_impl_fff3,
>;

#[cfg(feature = "unittests")]
pub type tuple_5958 = __Cr_tuple_273e7<ValueArray_0687, ValueArray_SharedFlag_SharedFlag, __tuple_impl_54c6>;

#[cfg(feature = "unittests")]
pub type tuple_fd1d = __Cr_tuple_5e5fd<
    ValueArray_1235,
    internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
    internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
    __tuple_impl_1de0,
>;

pub type tuple_u8_ref_4ee6 = __Cr_tuple_273e7<
    *mut u8,
    *mut ElementOfImplCorpusType,
    __Cr___tuple_impl_27517<*mut u8, *mut ElementOfImplCorpusType>,
>;

pub type tuple_u8_ref_u8_ref_63bd = __Cr_tuple_6bd31<*mut u8, __Cr___tuple_impl_bb629<*mut u8>>;

#[cfg(feature = "unittests")]
pub type tuple_u8_f64_f64 = __Cr_tuple_5e5fd<u8, f64, f64, __tuple_impl_15e5>;

#[cfg(feature = "unittests")]
pub type tuple_u8_u8_u8 = __Cr_tuple_5e5fd<u8, u8, u8, __tuple_impl_6174>;

#[cfg(feature = "unittests")]
pub type tuple_u8_u8 = __Cr_tuple_273e7<u8, u8, __tuple_impl_03bb>;

#[cfg(feature = "v8")]
pub type tuple_u32_ref_u32_ref = __Cr_tuple_273e7<*mut u32, *mut u32, __tuple_impl_5404>;

#[cfg(feature = "v8")]
pub type tuple_u32_ref_2b8c = __Cr_tuple_640ff<
    *mut u32,
    *mut NodeType,
    *mut PropertyConstness,
    *mut PropertyKey,
    *mut IsArrayLength,
    *mut OptionalRef<MapRef>,
    __tuple_impl_ca55,
>;

#[cfg(feature = "v8")]
pub type tuple_u32_const_u8_ptr = __Cr_tuple_273e7<u32, *const u8, __tuple_impl_5c20>;

#[cfg(feature = "unittests")]
pub type tuple_u32_f64_f64 = __Cr_tuple_5e5fd<u32, f64, f64, __tuple_impl_5e52>;

#[cfg(feature = "v8")]
pub type tuple_u32_u32_u32 = __Cr_tuple_5e5fd<u32, u32, u32, __tuple_impl_ec35>;

#[cfg(feature = "v8")]
pub type tuple_u32_u32_Label_ptr = __Cr_tuple_5e5fd<u32, u32, *mut Label, __tuple_impl_eb53>;

#[cfg(feature = "v8")]
pub type tuple_u32_u32 = __Cr_tuple_273e7<u32, u32, __tuple_impl_6959>;

#[cfg(feature = "v8")]
pub type tuple_u32_Label_ptr = __Cr_tuple_273e7<u32, *mut Label, __tuple_impl_92d4>;

#[cfg(feature = "v8")]
pub type tuple_u32_93d2 = __Cr_tuple_5e5fd<
    u32,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    __tuple_impl_eb09,
>;

pub type tuple_usize_ref___ignore_type_ref = __Cr_tuple_273e7<*mut usize, *const __ignore_type, __tuple_impl_56d6>;

#[cfg(feature = "debug_helper")]
pub type tuple_usize_ref_isize_ref_isize_ref = __Cr_tuple_5e5fd<*mut usize, *mut isize, *mut isize, __tuple_impl_0448>;

#[cfg(feature = "torque_base")]
pub type tuple_usize_ref_string_ref = __Cr_tuple_273e7<*mut usize, *mut string, __tuple_impl_32e9>;

#[cfg(feature = "v8")]
pub type tuple_usize_ref_u32_ref = __Cr_tuple_273e7<*mut usize, *mut u32, __tuple_impl_6a23>;

pub type tuple_usize_ref_usize_ref = __Cr_tuple_273e7<*mut usize, *mut usize, __tuple_impl_b185>;

#[cfg(feature = "unittests")]
pub type tuple_u64_f64_f64 = __Cr_tuple_5e5fd<u64, f64, f64, __tuple_impl_9382>;

#[cfg(feature = "unittests")]
pub type tuple_u64_u64_u64 = __Cr_tuple_5e5fd<u64, u64, u64, __tuple_impl_aa68>;

#[cfg(feature = "unittests")]
pub type tuple_u64_u64 = __Cr_tuple_273e7<u64, u64, __tuple_impl_14e8>;

#[cfg(feature = "unittests")]
pub type tuple_usize_f64_f64 = __Cr_tuple_5e5fd<usize, f64, f64, __tuple_impl_99f2>;

#[cfg(feature = "debug_helper")]
pub type tuple_usize_isize_isize = __Cr_tuple_5e5fd<usize, isize, isize, __tuple_impl_a571>;

#[cfg(feature = "torque_base")]
pub type tuple_usize_string = __Cr_tuple_273e7<usize, string, __tuple_impl_8d0e>;

#[cfg(feature = "unittests")]
pub type tuple_usize_usize_usize = __Cr_tuple_5e5fd<usize, usize, usize, __tuple_impl_07c7>;

#[cfg(feature = "unittests")]
pub type tuple_usize_usize = __Cr_tuple_273e7<usize, usize, __tuple_impl_8437>;

#[cfg(feature = "v8")]
pub type tuple_usize_NameRef_d430 =
    __Cr_tuple_616ed<usize, NameRef, FeedbackSource, bool, StrongAlias<LazyDeoptOnThrowTag, bool>, __tuple_impl_f93f>;

#[cfg(feature = "unittests")]
pub type tuple_u16_f64_f64 = __Cr_tuple_5e5fd<u16, f64, f64, __tuple_impl_84b2>;

#[cfg(feature = "v8")]
pub type tuple_u16_i32_u32 = __Cr_tuple_5e5fd<u16, i32, u32, __tuple_impl_cfaa>;

#[cfg(feature = "v8")]
pub type tuple_u16_i32_Label_ptr = __Cr_tuple_5e5fd<u16, i32, *mut Label, __tuple_impl_d1e4>;

#[cfg(feature = "v8")]
pub type tuple_u16_i32 = __Cr_tuple_273e7<u16, i32, __tuple_impl_2888>;

#[cfg(feature = "v8")]
pub type tuple_u16_i16 = __Cr_tuple_273e7<u16, i16, __tuple_impl_f916>;

#[cfg(feature = "v8")]
pub type tuple_u16_u32_u32 = __Cr_tuple_5e5fd<u16, u32, u32, __tuple_impl_32f0>;

#[cfg(feature = "v8")]
pub type tuple_u16_u32_Label_ptr = __Cr_tuple_5e5fd<u16, u32, *mut Label, __tuple_impl_aed4>;

#[cfg(feature = "v8")]
pub type tuple_u16_u32 = __Cr_tuple_273e7<u16, u32, __tuple_impl_6ded>;

#[cfg(feature = "v8")]
pub type tuple_u16_u16_u32 = __Cr_tuple_5e5fd<u16, u16, u32, __tuple_impl_9b2a>;

#[cfg(feature = "v8")]
pub type tuple_u16_u16_u16_u32 = __Cr_tuple_78ba7<u16, u16, u16, u32, __tuple_impl_ffca>;

#[cfg(feature = "v8")]
pub type tuple_u16_u16_u16_Label_ptr = __Cr_tuple_78ba7<u16, u16, u16, *mut Label, __tuple_impl_69eb>;

#[cfg(feature = "unittests")]
pub type tuple_u16_u16_u16 = __Cr_tuple_5e5fd<u16, u16, u16, __tuple_impl_21f4>;

#[cfg(feature = "v8")]
pub type tuple_u16_u16_Label_ptr = __Cr_tuple_5e5fd<u16, u16, *mut Label, __tuple_impl_3e9c>;

#[cfg(feature = "v8")]
pub type tuple_u16_u16 = __Cr_tuple_273e7<u16, u16, __tuple_impl_aa76>;

#[cfg(feature = "v8")]
pub type tuple_u16_Label_ptr = __Cr_tuple_273e7<u16, *mut Label, __tuple_impl_2582>;

#[cfg(feature = "v8")]
pub type tuple_u16_RegisterRepresentation = __Cr_tuple_273e7<u16, RegisterRepresentation, __tuple_impl_b7b9>;

#[cfg(feature = "v8")]
pub type tuple_u16_StackCheckFlag = __Cr_tuple_273e7<u16, RegExpMacroAssembler_StackCheckFlag, __tuple_impl_56a1>;

#[cfg(feature = "shell")]
pub type tuple_Global_Promise_67ea =
    __Cr_tuple_5e5fd<Global<Promise>, Global<Message>, Global<crate::include::v8_value::Value>, __tuple_impl_5697>;

#[cfg(feature = "v8")]
pub type tuple_Isolate_ptr_ref_f986 =
    __Cr_tuple_273e7<*mut *mut Isolate, *mut Local<crate::include::v8_context::Context>, __tuple_impl_c7ce>;

#[cfg(feature = "unittests")]
pub type tuple_Isolate_ptr_u32 = __Cr_tuple_273e7<*mut Isolate, u32, __tuple_impl_5476>;

#[cfg(feature = "unittests")]
pub type tuple_Isolate_ptr_Local_Object =
    __Cr_tuple_273e7<*mut Isolate, Local<crate::include::v8_object::Object>, __tuple_impl_677e>;

#[cfg(feature = "unittests")]
pub type tuple_Isolate_ptr_8b82 = __Cr_tuple_273e7<*mut Isolate, Local<SharedArrayBuffer>, __tuple_impl_2af8>;

#[cfg(feature = "v8")]
pub type tuple_Isolate_ptr_b82d =
    __Cr_tuple_5e5fd<*mut Isolate, *mut crate::src::execution::isolate::Isolate, *mut ErrorThrower, __tuple_impl_383b>;

#[cfg(feature = "unittests")]
pub type tuple_FunctionRef_fn =
    __Cr_tuple_39ed7<crate::src::base::functional::function_ref::FunctionRef<unsafe fn(usize) -> bool>>;

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_tuple_39ed7<base_SmallVector_fb147<V<T>, 2, 8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_ec1d9(this: *mut Self) {
        __Cr___tuple_impl_5e553::<base_SmallVector_fb147<V<T>, 2, 8>>::__Cr_dtor_a05eb(&raw mut (*this).__base_);
    }

    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn ctor_583(this: *mut Self) {
        __Cr___tuple_impl_5e553::<base_SmallVector_fb147<V<T>, 2, 8>>::ctor(&raw mut (*this).__base_);
    }
}

#[cfg(feature = "v8")]
pub type tuple_fe7c =
    __Cr_tuple_5e5fd<SmallVector_V_Object_2, SmallVector_V_Word32_2, SmallVector_V_Word32_2, __tuple_impl_0f16>;

#[cfg(feature = "v8")]
pub type tuple_d94c =
    __Cr_tuple_5e5fd<SmallVector_V_Object_2, SmallVector_V_Word64_2, SmallVector_V_Word32_2, __tuple_impl_cf06>;

#[cfg(feature = "v8")]
pub type tuple_0d31 = __Cr_tuple_273e7<SmallVector_V_Word32_2, SmallVector_V_Word32_2, __tuple_impl_ff4e>;

#[cfg(feature = "v8")]
pub type tuple_SharedFlag_bool = __Cr_tuple_273e7<StrongAlias<SharedFlagTag, bool>, bool, __tuple_impl_447c>;

#[cfg(feature = "v8")]
pub type tuple_LazyDeoptOnThrow = __Cr_tuple_39ed7<StrongAlias<LazyDeoptOnThrowTag, bool>>;

#[cfg(feature = "v8")]
pub type tuple_TimeDelta_ref_usize_ref = __Cr_tuple_273e7<*mut TimeDelta, *mut usize, __tuple_impl_8036>;

#[cfg(feature = "v8")]
pub type tuple_Vector_u8_ref_JumpTablesRef_ref =
    __Cr_tuple_273e7<*mut base_Vector_02473<u8>, *mut NativeModule_JumpTablesRef, __tuple_impl_ced4>;

#[cfg(feature = "v8")]
pub type tuple_Vector_Case_Block_ptr_BranchHint =
    __Cr_tuple_5e5fd<base_Vector_02473<SwitchOp_Case>, *mut Block, BranchHint, __tuple_impl_5415>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_8d64e =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "unittests")]
pub type tuple_8597 = __Cr_tuple_616ed<
    impl__FormattedStringPart_53111<[i8; 10]>,
    impl__FormattedStringPart_e418b<i32>,
    impl__FormattedStringPart_53111<[i8; 6]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_982b,
>;

#[cfg(feature = "unittests")]
pub type tuple_f77e = __Cr_tuple_78ba7<
    impl__FormattedStringPart_53111<[i8; 10]>,
    impl__FormattedStringPart_e418b<i32>,
    impl__FormattedStringPart_53111<[i8; 6]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_0f3a,
>;

#[cfg(feature = "unittests")]
pub type tuple_cd5f = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 10]>,
    impl__FormattedStringPart_e418b<i32>,
    impl__FormattedStringPart_53111<[i8; 6]>,
    __tuple_impl_29c9,
>;

#[cfg(feature = "unittests")]
pub type tuple_c986 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 10]>,
    impl__FormattedStringPart_e418b<i32>,
    __tuple_impl_e209,
>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_FormattedStringPart_i8_array_fd92e = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 10]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_384d1 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 11]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_9acf7 =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type tuple_1613 = __Cr_tuple_78ba7<
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 11]>,
    impl__FormattedStringPart_e418b<u32>,
    __tuple_impl_7958,
>;

#[cfg(feature = "v8")]
pub type tuple_b1d4 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 11]>,
    __tuple_impl_5d78,
>;

#[cfg(feature = "v8")]
pub type tuple_cd41 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 24]>,
    __tuple_impl_a089,
>;

#[cfg(feature = "v8")]
pub type tuple_82fd = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 26]>,
    __tuple_impl_b6e8,
>;

#[cfg(feature = "v8")]
pub type tuple_71b9 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 13]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_1da5,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_c56c2 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 13]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_378c9 =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type tuple_2a6d = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 14]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_29d1,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_883a4 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 14]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_dbf9d =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type tuple_72a0 = __Cr_tuple_78ba7<
    impl__FormattedStringPart_53111<[i8; 18]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 21]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_1729,
>;

#[cfg(feature = "v8")]
pub type tuple_4904 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 18]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 21]>,
    __tuple_impl_ff62,
>;

#[cfg(feature = "v8")]
pub type tuple_c2e3 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 18]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_02fc,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_38341 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 18]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_4597f = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 19]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_e0431 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 21]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_70ec6 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 24]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_ce2a3 =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type tuple_6cbf = __Cr_tuple_616ed<
    impl__FormattedStringPart_53111<[i8; 26]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 44]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_1a0d,
>;

#[cfg(feature = "v8")]
pub type tuple_b84b = __Cr_tuple_78ba7<
    impl__FormattedStringPart_53111<[i8; 26]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 44]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_0795,
>;

#[cfg(feature = "v8")]
pub type tuple_bf19 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 26]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 44]>,
    __tuple_impl_ec24,
>;

#[cfg(feature = "v8")]
pub type tuple_ccb5 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 26]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_1d0a,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_f2bd0 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 26]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_5c5a0 =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type tuple_7602 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 28]>,
    impl__FormattedStringPart_e418b<u32>,
    __tuple_impl_749f,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_8c7d5 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 28]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_d47a4 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 2]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_e0c42 =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type tuple_f290 = __Cr_tuple_616ed<
    impl__FormattedStringPart_53111<[i8; 31]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 37]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_8d6a,
>;

#[cfg(feature = "v8")]
pub type tuple_aae1 = __Cr_tuple_78ba7<
    impl__FormattedStringPart_53111<[i8; 31]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 37]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_4860,
>;

#[cfg(feature = "v8")]
pub type tuple_3078 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 31]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 37]>,
    __tuple_impl_2438,
>;

#[cfg(feature = "v8")]
pub type tuple_e2e8 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 31]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_83ab,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_0d275 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 31]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_7a994 =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type tuple_78e1 = __Cr_tuple_616ed<
    impl__FormattedStringPart_53111<[i8; 34]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 19]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 2]>,
    __tuple_impl_7615,
>;

#[cfg(feature = "v8")]
pub type tuple_e81c = __Cr_tuple_78ba7<
    impl__FormattedStringPart_53111<[i8; 34]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 19]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_72a0,
>;

#[cfg(feature = "v8")]
pub type tuple_1c36 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 34]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 19]>,
    __tuple_impl_e63e,
>;

#[cfg(feature = "v8")]
pub type tuple_f0b9 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 34]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_dd02,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_f23b9 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 34]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_f8f77 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 37]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_21af2 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 44]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_fe3b8 =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "v8")]
pub type tuple_8de1 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_53111<[i8; 47]>,
    impl__FormattedStringPart_e418b<usize>,
    impl__FormattedStringPart_53111<[i8; 7]>,
    __tuple_impl_9578,
>;

#[cfg(feature = "v8")]
pub type tuple_eaf6 = __Cr_tuple_273e7<
    impl__FormattedStringPart_53111<[i8; 47]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_7755,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ebae5 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 47]>>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_FormattedStringPart_i8_array_ref_1174f =
    __Cr_tuple_39ed7<*mut impl__FormattedStringPart_53111<[i8; 4]>>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_FormattedStringPart_i8_array_1a5f7 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 4]>>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_FormattedStringPart_i8_array_94816 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 5]>>;

#[cfg(feature = "unittests")]
pub type __Cr_tuple_FormattedStringPart_i8_array_59c34 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 6]>>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_FormattedStringPart_i8_array_da295 = __Cr_tuple_39ed7<impl__FormattedStringPart_53111<[i8; 7]>>;

#[cfg(feature = "unittests")]
pub type tuple_88b8 = __Cr_tuple_5e5fd<
    impl__FormattedStringPart_e418b<u32>,
    impl__FormattedStringPart_53111<[i8; 5]>,
    impl__FormattedStringPart_e418b<usize>,
    __tuple_impl_a00f,
>;

#[cfg(feature = "unittests")]
pub type tuple_f44c =
    __Cr_tuple_273e7<impl__FormattedStringPart_e418b<u32>, impl__FormattedStringPart_53111<[i8; 5]>, __tuple_impl_5f5d>;

#[cfg(feature = "v8")]
pub type tuple_AllocationType_c697 = __Cr_tuple_273e7<AllocationType, AllocationAlignment, __tuple_impl_e449>;

#[cfg(feature = "v8")]
pub type tuple_CreateArgumentsType_i32 = __Cr_tuple_273e7<CreateArgumentsType, i32, __tuple_impl_5e58>;

#[cfg(feature = "v8")]
pub type tuple_f97c = __Cr_tuple_5e5fd<ExternalReference, i32, Handle<FunctionTemplateInfo>, __tuple_impl_5913>;

#[cfg(feature = "v8")]
pub type tuple_Flag_ptr_Flag_ptr = __Cr_tuple_273e7<*mut Flag, *mut Flag, __tuple_impl_9616>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_Float64_ref_DeoptimizeReason_ref_59b25 =
    __Cr_tuple_273e7<*mut Float64, *mut DeoptimizeReason, __Cr___tuple_impl_ae201<*mut Float64, *mut DeoptimizeReason>>;

#[cfg(feature = "v8")]
pub type tuple_Float64_DeoptimizeReason = __Cr_tuple_273e7<Float64, DeoptimizeReason, __tuple_impl_084d>;

#[cfg(feature = "v8")]
pub type tuple_d722 = __Cr_tuple_273e7<
    Handle<FeedbackVector>,
    transform_view<ConstructWithSpread_args_no_spread_Lambda>,
    __tuple_impl_c456,
>;

#[cfg(feature = "v8")]
pub type tuple_7a62 =
    __Cr_tuple_273e7<Handle<FeedbackVector>, ranges_transform_view_iota_view_i32_i32_Lambda_7d220, __tuple_impl_eb45>;

#[cfg(feature = "v8")]
pub type tuple_bbe0 = __Cr_tuple_78ba7<
    Handle<FeedbackVector>,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
    __Cr___tuple_impl_53a8_c53a8,
>;

#[cfg(feature = "v8")]
pub type tuple_4568 = __Cr_tuple_78ba7<
    Handle<FeedbackVector>,
    Tagged_TaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
    __tuple_impl_bc17,
>;

#[cfg(feature = "v8")]
pub type tuple_0611 =
    __Cr_tuple_78ba7<Handle<FeedbackVector>, Tagged_TaggedIndex, Handle<String_>, Tagged_Smi, __tuple_impl_b872>;

#[cfg(feature = "v8")]
pub type tuple_Handle_Name_a4c2 =
    __Cr_tuple_5e5fd<Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_32fa>;

#[cfg(feature = "v8")]
pub type tuple_Handle_Name_a9a5 =
    __Cr_tuple_78ba7<Handle<Name>, Input, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_c759>;

#[cfg(feature = "v8")]
pub type tuple_56a8 = __Cr_tuple_78ba7<
    *mut Handle<NativeContext>,
    *mut ExternalReference,
    *mut i32,
    *mut Handle<FunctionTemplateInfo>,
    __tuple_impl_2c3a,
>;

#[cfg(feature = "v8")]
pub type tuple_9834 = __Cr_tuple_616ed<
    *mut Handle<NativeContext>,
    *mut Handle<FeedbackVector>,
    *mut Tagged_TaggedIndex,
    *mut Handle<HeapObject>,
    *mut Tagged_Smi,
    __tuple_impl_8545,
>;

#[cfg(feature = "v8")]
pub type tuple_09b5 = __Cr_tuple_616ed<
    *mut Handle<NativeContext>,
    *mut Handle<FeedbackVector>,
    *mut Tagged_TaggedIndex,
    *mut Handle<ObjectBoilerplateDescription>,
    *mut Tagged_Smi,
    __tuple_impl_1f7e,
>;

#[cfg(feature = "v8")]
pub type tuple_f901 = __Cr_tuple_616ed<
    *mut Handle<NativeContext>,
    *mut Handle<FeedbackVector>,
    *mut Tagged_TaggedIndex,
    *mut Handle<String_>,
    *mut Tagged_Smi,
    __tuple_impl_9864,
>;

#[cfg(feature = "v8")]
pub type tuple_51a2 = __Cr_tuple_616ed<
    *mut Handle<NativeContext>,
    *mut Handle<SharedFunctionInfo>,
    *mut Input,
    *mut i32,
    *mut Handle<FeedbackVector>,
    __tuple_impl_b082,
>;

#[cfg(feature = "v8")]
pub type tuple_9cab = __Cr_tuple_273e7<*mut Handle<NativeContext>, *mut Register, __tuple_impl_2890>;

#[cfg(feature = "v8")]
pub type tuple_9581 =
    __Cr_tuple_78ba7<*mut Handle<NativeContext>, *mut Input, *mut i32, *mut Handle<BytecodeArray>, __tuple_impl_91d1>;

#[cfg(feature = "v8")]
pub type tuple_a753 = __Cr_tuple_616ed<
    *mut Handle<NativeContext>,
    *mut Input,
    *mut Input,
    *mut i32,
    *mut Handle<BytecodeArray>,
    __tuple_impl_07e2,
>;

#[cfg(feature = "v8")]
pub type tuple_1af2 =
    __Cr_tuple_616ed<*mut Handle<NativeContext>, *mut Input, *mut Input, *mut Input, *mut Input, __tuple_impl_9cb0>;

#[cfg(feature = "v8")]
pub type tuple_7eb5 = __Cr_tuple_5e5fd<*mut Handle<NativeContext>, *mut Input, *mut Input, __tuple_impl_40cf>;

#[cfg(feature = "v8")]
pub type tuple_3902 = __Cr_tuple_273e7<*mut Handle<NativeContext>, *mut Input, __tuple_impl_6a53>;

#[cfg(feature = "v8")]
pub type tuple_fde6 =
    __Cr_tuple_273e7<*mut Handle<Object>, *mut Handle<Object>, crate::src::copies::lib::tuple::__tuple_impl_e4f9>;

#[cfg(feature = "v8")]
pub type tuple_880f = __Cr_tuple_273e7<*mut Handle<Object>, *mut MaybeHandle<Object>, __tuple_impl_228e>;

#[cfg(feature = "v8")]
pub type tuple_Handle_ScopeInfo_u32 = __Cr_tuple_273e7<Handle<ScopeInfo>, u32, __tuple_impl_ab07>;

#[cfg(feature = "v8")]
pub type tuple_a240 = __Cr_tuple_273e7<Handle<SharedFunctionInfo>, Handle<FeedbackCell>, __tuple_impl_8761>;

#[cfg(feature = "v8")]
pub type tuple_411e =
    __Cr_tuple_78ba7<Handle<SharedFunctionInfo>, Input, i32, Handle<FeedbackVector>, __tuple_impl_603a>;

#[cfg(feature = "v8")]
pub type tuple_6dc3 = __Cr_tuple_273e7<*mut Heap_IncrementalMarkingLimit, *mut *const i8, __tuple_impl_c69f>;

#[cfg(feature = "v8")]
pub type tuple_InstanceType_Label_ptr_Distance =
    __Cr_tuple_5e5fd<InstanceType, *mut Label, Label_Distance, __tuple_impl_664a>;

#[cfg(feature = "v8")]
pub type tuple_Label_ptr_Handle_ByteArray = __Cr_tuple_273e7<*mut Label, Handle<ByteArray>, __tuple_impl_69f0>;

#[cfg(feature = "v8")]
pub type tuple_Label_ptr_ZoneVector_u8 = __Cr_tuple_273e7<*mut Label, ZoneVector<u8>, __tuple_impl_7940>;

#[cfg(feature = "unittests")]
pub type tuple_d5eb = __Cr_tuple_273e7<MachineRepresentation, tuple_016c, __tuple_impl_0ea6>;

#[cfg(feature = "unittests")]
pub type tuple_ce01 = __Cr_tuple_273e7<MachineRepresentation, MachineType, __tuple_impl_6726>;

#[cfg(feature = "unittests")]
pub type tuple_016c = __Cr_tuple_273e7<MachineRepresentation, WriteBarrierKind, __tuple_impl_e850>;

#[cfg(feature = "v8")]
pub type tuple_1999 = __Cr_tuple_273e7<*mut MaybeDirectHandle<String_>, *mut bool, __tuple_impl_1ec5>;

#[cfg(feature = "v8")]
pub type tuple_Conversion_LazyDeoptOnThrow =
    __Cr_tuple_273e7<Object_Conversion, StrongAlias<LazyDeoptOnThrowTag, bool>, __tuple_impl_392c>;

#[cfg(feature = "v8")]
pub type tuple_Conversion_3164 =
    __Cr_tuple_616ed<Object_Conversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef, __tuple_impl_6cd1>;

#[cfg(feature = "v8")]
pub type tuple_Register_ref_ba4c = __Cr_tuple_5e5fd<*mut Register, *mut i32, *mut Register, __tuple_impl_753b>;

#[cfg(feature = "v8")]
pub type tuple_Register_ref_a90c = __Cr_tuple_5e5fd<*mut Register, *mut Register, *mut i32, __tuple_impl_b464>;

#[cfg(feature = "v8")]
pub type tuple_Register_ref_551a = __Cr_tuple_5e5fd<*mut Register, *mut Register, *mut Register, __tuple_impl_d759>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_Register_ref_Register_ref_8ec84 =
    __Cr_tuple_273e7<*mut Register, *mut Register, __Cr___tuple_impl_5f825<*mut Register>>;

#[cfg(feature = "v8")]
pub type tuple_Register_i32_Register = __Cr_tuple_5e5fd<Register, i32, Register, __tuple_impl_f911>;

#[cfg(feature = "v8")]
pub type tuple_Register_cabd =
    __Cr_tuple_78ba7<Register, Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_279f>;

#[cfg(feature = "v8")]
pub type tuple_Register_Register_i32 = __Cr_tuple_5e5fd<Register, Register, i32, __tuple_impl_df3d>;

#[cfg(feature = "v8")]
pub type tuple_Register_ba97 =
    __Cr_tuple_616ed<Register, Register, Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_7f51>;

#[cfg(feature = "v8")]
pub type tuple_Register_2717 = __Cr_tuple_8dc33<
    Register,
    Register,
    Register,
    Register,
    *mut StoreContextSlotWithWriteBarrier,
    ZoneLabelRef,
    ZoneLabelRef,
    __tuple_impl_0c48,
>;

#[cfg(feature = "v8")]
pub type tuple_Register_b27f =
    __Cr_tuple_616ed<Register, Register, Register, RegisterSnapshot, ZoneLabelRef, __tuple_impl_2f06>;

#[cfg(feature = "v8")]
pub type tuple_Register_73a2 =
    __Cr_tuple_616ed<Register, Register, Register, ZoneLabelRef, *mut Int32ToNumber, __tuple_impl_5ed7>;

#[cfg(feature = "v8")]
pub type tuple_Register_Register_Register = __Cr_tuple_5e5fd<Register, Register, Register, __tuple_impl_954c>;

#[cfg(feature = "v8")]
pub type tuple_Register_cf59 =
    __Cr_tuple_78ba7<Register, Register, *mut LoadContextSlot, ZoneLabelRef, __Cr___tuple_impl_522f_2522f>;

#[cfg(feature = "v8")]
pub type tuple_Register_311b = __Cr_tuple_8dc33<
    Register,
    Register,
    RegisterSnapshot,
    MapRef,
    bool,
    ZoneLabelRef,
    __Cr_optional_15d95<Register>,
    __tuple_impl_4d7d,
>;

#[cfg(feature = "v8")]
pub type tuple_Register_c151 =
    __Cr_tuple_78ba7<Register, Register, ZoneLabelRef, *mut CheckedObjectToIndex, __tuple_impl_e872>;

#[cfg(feature = "v8")]
pub type tuple_Register_3245 =
    __Cr_tuple_78ba7<Register, Register, ZoneLabelRef, *mut IntPtrToNumber, __tuple_impl_58b0>;

#[cfg(feature = "v8")]
pub type tuple_Register_1cd8 =
    __Cr_tuple_78ba7<Register, Register, ZoneLabelRef, *mut Uint32ToNumber, __tuple_impl_19c5>;

#[cfg(feature = "v8")]
pub type tuple_Register_40e2 = __Cr_tuple_78ba7<Register, Register, ZoneLabelRef, ZoneLabelRef, __tuple_impl_95ac>;

#[cfg(feature = "v8")]
pub type tuple_Register_Register = __Cr_tuple_273e7<Register, Register, __tuple_impl_1c5d>;

#[cfg(feature = "v8")]
pub type tuple_Register_6a49 = __Cr_tuple_5e5fd<Register, ZoneLabelRef, ZoneLabelRef, __tuple_impl_b79c>;

#[cfg(feature = "v8")]
pub type tuple_Register_ZoneLabelRef = __Cr_tuple_273e7<Register, ZoneLabelRef, __tuple_impl_15aa>;

#[cfg(feature = "v8")]
pub type tuple_SourcePosition_i32 = __Cr_tuple_273e7<SourcePosition, i32, __tuple_impl_1439>;

#[cfg(feature = "builtins")]
pub type tuple_d86c = __Cr_tuple_273e7<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>, __tuple_impl_934a>;

#[cfg(feature = "builtins")]
pub type tuple_TNode_Object_ref_d666 = __Cr_tuple_273e7<*mut TNode<Object>, *mut TNode<Boolean>, __tuple_impl_094d>;

#[cfg(feature = "builtins")]
pub type tuple_TNode_Object_ref_472e =
    __Cr_tuple_5e5fd<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>, __tuple_impl_969e>;

#[cfg(feature = "builtins")]
pub type tuple_TNode_Object_ref_0e94 = __Cr_tuple_273e7<*mut TNode<Object>, *mut TNode<Object>, __tuple_impl_dda1>;

#[cfg(feature = "builtins")]
pub type tuple_6058 = __Cr_tuple_273e7<*mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>, __tuple_impl_6704>;

#[cfg(feature = "builtins")]
pub type tuple_a65e = __Cr_tuple_273e7<*mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>, __tuple_impl_6e8f>;

#[cfg(feature = "builtins")]
pub type tuple_19fe = __Cr_tuple_273e7<*mut TNode<RawPtrT>, *mut TNode<BoolT>, __tuple_impl_a653>;

#[cfg(feature = "builtins")]
pub type tuple_TNode_JSAny_ref_9775 =
    __Cr_tuple_5e5fd<*mut TNode<JSAny>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>, __tuple_impl_6196>;

#[cfg(feature = "builtins")]
pub type tuple_TNode_JSAny_ref_TNode_Map_ref = __Cr_tuple_273e7<*mut TNode<JSAny>, *mut TNode<Map>, __tuple_impl_8653>;

#[cfg(feature = "builtins")]
pub type tuple_TNode_JSAny_92e7 = __Cr_tuple_5e5fd<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>, __tuple_impl_f826>;

#[cfg(feature = "builtins")]
pub type tuple_TNode_JSAny_TNode_Map = __Cr_tuple_273e7<TNode<JSAny>, TNode<Map>, __tuple_impl_887f>;

#[cfg(feature = "v8")]
pub type tuple_TNode_Number_ref_7f67 = __Cr_tuple_273e7<*mut TNode_Number, *mut TNode<Object>, __tuple_impl_4c9a>;

#[cfg(feature = "v8")]
pub type tuple_Tagged_AbstractCode_ref_i32_ref =
    __Cr_tuple_273e7<*mut internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>, *mut i32, __tuple_impl_4828>;

#[cfg(feature = "v8")]
pub type tuple_Tagged_AbstractCode_i32 =
    __Cr_tuple_273e7<internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>, i32, __tuple_impl_7f3a>;

#[cfg(feature = "v8")]
pub type tuple_Tagged_Code_ref_i32_ref =
    __Cr_tuple_273e7<*mut internal_Tagged_c3d49<Code, Tagged_HeapObject>, *mut i32, __tuple_impl_c6e2>;

#[cfg(feature = "v8")]
pub type tuple_Tagged_GcSafeCode_ref_i32_ref =
    __Cr_tuple_273e7<*mut internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>, *mut i32, __tuple_impl_e75f>;

#[cfg(feature = "v8")]
pub type tuple_Tagged_HeapObject_SlotType_usize =
    __Cr_tuple_5e5fd<Tagged_HeapObject, SlotType, usize, __tuple_impl_55c3>;

#[cfg(feature = "v8")]
pub type tuple_8fad = __Cr_tuple_78ba7<
    *mut internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    *mut *mut crate::src::execution::isolate::Isolate,
    *mut *mut AllocationTracker,
    *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    __tuple_impl_021b,
>;

#[cfg(feature = "v8")]
pub type tuple_Tagged_String__ref_i32_ref =
    __Cr_tuple_273e7<*mut internal_Tagged_c3d49<String_, Tagged_HeapObject>, *mut i32, __tuple_impl_f29a>;

#[cfg(feature = "v8")]
pub type tuple_971a = __Cr_tuple_273e7<*mut Tagged_MaybeObject, *mut Tagged_MaybeObject, __tuple_impl_8f7f>;

#[cfg(feature = "v8")]
pub type tuple_XMMRegister_c68c =
    __Cr_tuple_78ba7<XMMRegister, Register, ZoneLabelRef, ZoneLabelRef, __tuple_impl_ec1d>;

#[cfg(feature = "v8")]
pub type tuple_XMMRegister_e29d = __Cr_tuple_5e5fd<XMMRegister, Register, ZoneLabelRef, __tuple_impl_b6bd>;

#[cfg(feature = "v8")]
pub type tuple_Result__f64 = __Cr_tuple_273e7<Xsum_Result_, f64, __tuple_impl_d36d>;

#[cfg(feature = "v8")]
pub type tuple_28dc = __Cr_tuple_5e5fd<ZoneCompactSet<MapRef>, Flags<u8, u8>, FeedbackSource, __tuple_impl_36e1>;

#[cfg(feature = "unittests")]
pub type tuple_ParameterType_i32 = __Cr_tuple_273e7<ParameterType, i32, __tuple_impl_cf36>;

#[cfg(feature = "unittests")]
pub type tuple_BasicBlock_ptr_BasicBlock_ptr = __Cr_tuple_273e7<*mut BasicBlock, *mut BasicBlock, __tuple_impl_db54>;

#[cfg(feature = "v8")]
pub type tuple_CheckForNull_SharedFlag =
    __Cr_tuple_273e7<CheckForNull, StrongAlias<SharedFlagTag, bool>, __tuple_impl_080f>;

#[cfg(feature = "v8")]
pub type tuple_Effect_ref_Control_ref = __Cr_tuple_273e7<*mut Effect, *mut Control, __tuple_impl_e632>;

#[cfg(feature = "v8")]
pub type tuple_71b1 = __Cr_tuple_273e7<GrowFastElementsMode, FeedbackSource, __tuple_impl_6e18>;

#[cfg(feature = "v8")]
pub type tuple_a40b =
    __Cr_tuple_273e7<*mut HeapObjectRef, *mut u8, __Cr___tuple_impl_97817<*mut HeapObjectRef, *mut u8>>;

#[cfg(feature = "v8")]
pub type tuple_HeapObjectRef_DeoptimizeReason = __Cr_tuple_273e7<HeapObjectRef, DeoptimizeReason, __tuple_impl_918a>;

#[cfg(feature = "v8")]
pub type tuple_1d42 = __Cr_tuple_273e7<
    *mut InternalizedStringRef,
    *mut DeoptimizeReason,
    __Cr___tuple_impl_c8965<*mut InternalizedStringRef, *mut DeoptimizeReason>,
>;

#[cfg(feature = "v8")]
pub type tuple_5e6e = __Cr_tuple_273e7<InternalizedStringRef, DeoptimizeReason, __tuple_impl_f970>;

#[cfg(feature = "v8")]
pub type tuple_cdc6 = __Cr_tuple_273e7<*mut JSTypedArrayRef, *mut ElementsKind, __tuple_impl_1798>;

#[cfg(feature = "v8")]
pub type tuple_JSTypedArrayRef_ElementsKind = __Cr_tuple_273e7<JSTypedArrayRef, ElementsKind, __tuple_impl_086a>;

#[cfg(feature = "v8")]
pub type tuple_NameRef_ref_5d1b =
    __Cr_tuple_78ba7<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType, __tuple_impl_e7cc>;

#[cfg(feature = "v8")]
pub type tuple_NameRef_98d9 =
    __Cr_tuple_616ed<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource, __tuple_impl_ef1b>;

#[cfg(feature = "v8")]
pub type tuple_NameRef_c5fe =
    __Cr_tuple_78ba7<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType, __tuple_impl_4cce>;

#[cfg(feature = "v8")]
pub type tuple_NativeContextRef_2423 = __Cr_tuple_273e7<NativeContextRef, ConvertReceiverMode, __tuple_impl_bf23>;

#[cfg(feature = "v8")]
pub type tuple_Node_ptr_ref_Node_ptr_ref = __Cr_tuple_273e7<*mut *mut Node, *mut *mut Node, __tuple_impl_dc83>;

#[cfg(feature = "v8")]
pub type tuple_Node_ptr_FieldInfo_FieldInfo =
    __Cr_tuple_5e5fd<*mut Node, CsaLoadElimination_FieldInfo, CsaLoadElimination_FieldInfo, __tuple_impl_66e7>;

#[cfg(feature = "unittests")]
pub type tuple_Node_ptr_Node_ptr_u32 = __Cr_tuple_5e5fd<*mut Node, *mut Node, u32, __tuple_impl_3fa7>;

#[cfg(feature = "unittests")]
pub type tuple_Node_ptr_9e96 =
    __Cr_tuple_640ff<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node, *mut Node, __tuple_impl_eefb>;

#[cfg(feature = "unittests")]
pub type tuple_Node_ptr_96ef =
    __Cr_tuple_616ed<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node, __tuple_impl_249b>;

#[cfg(feature = "unittests")]
pub type tuple_Node_ptr_458a = __Cr_tuple_78ba7<*mut Node, *mut Node, *mut Node, *mut Node, __tuple_impl_2ef3>;

#[cfg(feature = "unittests")]
pub type tuple_Node_ptr_Node_ptr_Node_ptr = __Cr_tuple_5e5fd<*mut Node, *mut Node, *mut Node, __tuple_impl_dfa4>;

#[cfg(feature = "v8")]
pub type tuple_Node_ptr_Node_ptr = __Cr_tuple_273e7<*mut Node, *mut Node, __tuple_impl_cd0d>;

#[cfg(feature = "v8")]
pub type tuple_Node_ptr_2b52 = __Cr_tuple_5e5fd<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    __tuple_impl_6256,
>;

#[cfg(feature = "v8")]
pub type tuple_Node_ptr_e3db = __Cr_tuple_5e5fd<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    __tuple_impl_c860,
>;

#[cfg(feature = "v8")]
pub type tuple_Node_ptr_ba64 = __Cr_tuple_5e5fd<
    *mut Node,
    WasmLoadElimination_FieldOrElementValue,
    WasmLoadElimination_FieldOrElementValue,
    __tuple_impl_1599,
>;

#[cfg(feature = "builtins")]
pub type tuple_9a6d = __Cr_tuple_273e7<
    *mut TypedCodeAssemblerVariable<JSArray>,
    *mut TypedCodeAssemblerVariable<FixedArrayBase>,
    __tuple_impl_a4af,
>;

#[cfg(feature = "v8")]
pub type tuple_Variable_Node_ptr_Node_ptr = __Cr_tuple_5e5fd<Variable, *mut Node, *mut Node, __tuple_impl_c606>;

pub type tuple_Kind_i32 = __Cr_tuple_273e7<u8, i32, __Cr___tuple_impl_83883>;

#[cfg(feature = "v8")]
pub type tuple_BinOp_b903 = __Cr_tuple_640ff<
    AtomicRMWOp_BinOp,
    *const StructType,
    ModuleTypeIndex,
    i32,
    CheckForNull,
    AtomicMemoryOrder,
    __tuple_impl_0aab,
>;

#[cfg(feature = "v8")]
pub type tuple_BinOp_5d39 = __Cr_tuple_616ed<
    AtomicRMWOp_BinOp,
    RegisterRepresentation,
    MemoryRepresentation,
    MemoryAccessKind,
    RegisterRepresentation,
    __tuple_impl_feff,
>;

#[cfg(feature = "v8")]
pub type tuple_BinOp_ValueType_f902 = __Cr_tuple_78ba7<
    AtomicRMWOp_BinOp,
    ValueType,
    StrongAlias<SharedFlagTag, bool>,
    AtomicMemoryOrder,
    __tuple_impl_d78a,
>;

#[cfg(feature = "v8")]
pub type tuple_Block_ptr_bool = __Cr_tuple_273e7<*mut Block, bool, __tuple_impl_4369>;

#[cfg(feature = "v8")]
pub type tuple_Block_ptr_3aa7 =
    __Cr_tuple_5e5fd<*mut Block, *mut Block, base_Vector_02473<EffectHandler>, __tuple_impl_66be>;

#[cfg(feature = "v8")]
pub type tuple_Block_ptr_Block_ptr_BranchHint = __Cr_tuple_5e5fd<*mut Block, *mut Block, BranchHint, __tuple_impl_4faa>;

#[cfg(feature = "v8")]
pub type tuple_Kind_Assumption_ca6c = __Cr_tuple_78ba7<
    ChangeOp_Kind,
    ChangeOp_Assumption,
    RegisterRepresentation,
    RegisterRepresentation,
    __tuple_impl_1d83,
>;

#[cfg(feature = "v8")]
pub type tuple_Kind_587f =
    __Cr_tuple_5e5fd<ChangeOrDeoptOp_Kind, CheckForMinusZeroMode, FeedbackSource, __tuple_impl_0b83>;

#[cfg(feature = "v8")]
pub type tuple_Kind_RegisterRepresentation =
    __Cr_tuple_273e7<ComparisonOp_Kind, RegisterRepresentation, __tuple_impl_0e62>;

#[cfg(feature = "v8")]
pub type tuple_ConstOrV_Smi_Tagged_Smi = __Cr_tuple_39ed7<ConstOrV<Smi, Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type tuple_c903 = __Cr_tuple_273e7<ConstOrV_Word32_u32, ConstOrV_Word32_u32, __tuple_impl_a861>;

#[cfg(feature = "v8")]
pub type tuple_Kind_Storage = __Cr_tuple_273e7<ConstantOp_Kind, ConstantOp_Storage, __tuple_impl_9f64>;

pub type tuple_UntaggedKind_InputAssumptions = __Cr_tuple_273e7<u8, u8, __Cr___tuple_impl_22287>;

#[cfg(feature = "v8")]
pub type tuple_JSPrimitiveKind_FeedbackSource =
    __Cr_tuple_273e7<ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, FeedbackSource, __tuple_impl_7af9>;

#[cfg(feature = "v8")]
pub type tuple_JSPrimitiveKind_240d = __Cr_tuple_78ba7<
    ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    CheckForMinusZeroMode,
    FeedbackSource,
    __tuple_impl_ea6a,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_Kind_Kind_a4ecc =
    __Cr_tuple_273e7<ConvertOp_Kind, ConvertOp_Kind, __Cr___tuple_impl_71bcb<ConvertOp_Kind>>;

#[cfg(feature = "v8")]
pub type tuple_JSPrimitiveKind_e58c = __Cr_tuple_78ba7<
    ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    RegisterRepresentation,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    CheckForMinusZeroMode,
    __tuple_impl_d2c5,
>;

#[cfg(feature = "v8")]
pub type tuple_Kind_FloatRepresentation = __Cr_tuple_273e7<u8, FloatRepresentation, __Cr___tuple_impl_d8553>;

#[cfg(feature = "v8")]
pub type tuple_Kind_LazyDeoptOnThrow =
    __Cr_tuple_273e7<u8, StrongAlias<LazyDeoptOnThrowTag, bool>, __Cr___tuple_impl_41a89>;

#[cfg(feature = "v8")]
pub type tuple_Kind_TrustedPointerTagRange_i32 = __Cr_tuple_5e5fd<LoadOp_Kind, TagRange, i32, __tuple_impl_6417>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_2b897<A00, A01, A02, A03, A04, A05, A06, A07, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(A00, A01, A02, A03, A04, A05, A06, A07)>,
}

#[cfg(feature = "v8")]
pub type tuple_Kind_2c52 = __Cr_tuple_2b897<
    LoadOp_Kind,
    MemoryRepresentation,
    WriteBarrierKind,
    __Cr_optional_15d95<u8>,
    i32,
    u8,
    bool,
    TrustedPointerTag,
    __tuple_impl_bc54,
>;

#[cfg(feature = "v8")]
pub type tuple_Kind_d70f =
    __Cr_tuple_616ed<LoadOp_Kind, MemoryRepresentation, RegisterRepresentation, i32, u8, __tuple_impl_fb86>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_Kind_Kind_86261 =
    __Cr_tuple_273e7<LoadOp_Kind, Simd128LoadPairDeinterleaveOp_Kind, __Cr___tuple_impl_71bcb<LoadOp_Kind>>;

#[cfg(feature = "v8")]
pub type tuple_Kind_TransformKind_i32 = __Cr_tuple_5e5fd<LoadOp_Kind, u8, i32, __Cr___tuple_impl_fe733>;

#[cfg(feature = "v8")]
pub type tuple_Kind_AllocationType = __Cr_tuple_273e7<NewArrayOp_Kind, AllocationType, __tuple_impl_bdb6>;

#[cfg(feature = "v8")]
pub type tuple_NumericKind_FloatRepresentation = __Cr_tuple_273e7<NumericKind, FloatRepresentation, __tuple_impl_4386>;

#[cfg(feature = "v8")]
pub type tuple_Kind_InputAssumptions =
    __Cr_tuple_273e7<ObjectIsOp_Kind, ObjectIsOp_InputAssumptions, __tuple_impl_e3f5>;

#[cfg(feature = "v8")]
pub type tuple_OpEffects_bool = __Cr_tuple_273e7<OpEffects, bool, __tuple_impl_5f01>;

#[cfg(feature = "v8")]
pub type tuple_OpIndex_3aca = __Cr_tuple_5e5fd<OpIndex, MemoryRepresentation, WriteBarrierKind, __tuple_impl_100f>;

#[cfg(feature = "v8")]
pub type tuple_OpIndex_OpIndex_3abc = __Cr_tuple_5e5fd<OpIndex, OpIndex, tuple_Kind_d70f, __tuple_impl_73d0>;

#[cfg(feature = "v8")]
pub type tuple_Kind_WordRepresentation = __Cr_tuple_273e7<u8, WordRepresentation, __Cr___tuple_impl_2503d>;

#[cfg(feature = "v8")]
pub type tuple_01ab = __Cr_tuple_5e5fd<RegisterRepresentation, BranchHint, SelectOp_Implementation, __tuple_impl_77cd>;

#[cfg(feature = "v8")]
pub type tuple_dd07 = __Cr_tuple_5e5fd<
    RegisterRepresentation,
    ConvertWordToSmiOrDeoptOp_InputInterpretation,
    FeedbackSource,
    __tuple_impl_876e,
>;

#[cfg(feature = "v8")]
pub type tuple_fbcc =
    __Cr_tuple_5e5fd<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOp_Kind, __tuple_impl_254d>;

#[cfg(feature = "v8")]
pub type tuple_RegisterRepresentation_Type_bool =
    __Cr_tuple_5e5fd<RegisterRepresentation, Type, bool, __tuple_impl_fccc>;

pub type tuple_Kind_u8 = __Cr_tuple_273e7<u8, u8, __Cr___tuple_impl_080bf>;

#[cfg(feature = "v8")]
pub type tuple_Mode_Kind_LaneKind_u8_i32 =
    __Cr_tuple_616ed<Simd128LaneMemoryOp_Mode, LoadOp_Kind, Simd128LaneMemoryOp_LaneKind, u8, i32, __tuple_impl_b769>;

#[cfg(feature = "v8")]
pub type tuple_Kind_u8_u8 = __Cr_tuple_5e5fd<Simd128ReplaceLaneOp_Kind, u8, u8, __tuple_impl_3f7a>;

#[cfg(feature = "v8")]
pub type tuple_Kind_array_u8_16 = __Cr_tuple_273e7<Simd128ShuffleOp_Kind, __Cr_array_b7f31<u8, 16>, __tuple_impl_2555>;

#[cfg(feature = "v8")]
pub type tuple_Kind_b784 =
    __Cr_tuple_5e5fd<TransitionAndStoreArrayElementOp_Kind, MaybeHandle<Map>, MaybeHandle<Map>, __tuple_impl_1bf2>;

#[cfg(feature = "v8")]
pub type tuple_Kind_3350 =
    __Cr_tuple_5e5fd<TryChangeOp_Kind, FloatRepresentation, WordRepresentation, __tuple_impl_b5a8>;

#[cfg(feature = "v8")]
pub type tuple_Type_ref_Type_ref = __Cr_tuple_273e7<*mut Type, *mut Type, __tuple_impl_3456>;

#[cfg(feature = "v8")]
pub type tuple_V_Object_0ee8 = __Cr_tuple_5e5fd<V<Object>, ConstOrV_Word32_u32, ConstOrV_Word32_u32, __tuple_impl_dfa3>;

#[cfg(feature = "v8")]
pub type tuple_V_Object_7238 =
    __Cr_tuple_5e5fd<V<Object>, ConstOrV_Word64_usize, ConstOrV_Word32_u32, __tuple_impl_d901>;

#[cfg(feature = "v8")]
pub type tuple_V_Object_V_Word32_V_Word32 =
    __Cr_tuple_5e5fd<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>, __tuple_impl_9997>;

#[cfg(feature = "v8")]
pub type tuple_V_Object_V_Word64_V_Word32 =
    __Cr_tuple_5e5fd<V<Object>, V<WordWithBits<64>>, V<WordWithBits<32>>, __Cr___tuple_impl_53a8_653a8>;

#[cfg(feature = "v8")]
pub type tuple_V_Any_V_Any = __Cr_tuple_273e7<V<Any>, V<Any>, __tuple_impl_ff45>;

#[cfg(feature = "v8")]
pub type tuple_V_Float64 = __Cr_tuple_39ed7<V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type tuple_V_Word32_V_Word32 = __Cr_tuple_273e7<V<WordWithBits<32>>, V<WordWithBits<32>>, __tuple_impl_590b>;

#[cfg(feature = "v8")]
pub type tuple_V_Word32 = __Cr_tuple_39ed7<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type tuple_V_Word64_ref_9db5 =
    __Cr_tuple_273e7<*mut V<WordWithBits<64>>, *mut BoundsCheckResult, __tuple_impl_c2ae>;

#[cfg(feature = "v8")]
pub type tuple_V_Word64 = __Cr_tuple_39ed7<V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type tuple_Kind_5b85 = __Cr_tuple_78ba7<
    WordBinopDeoptOnOverflowOp_Kind,
    WordRepresentation,
    FeedbackSource,
    CheckForMinusZeroMode,
    __tuple_impl_f628,
>;

#[cfg(feature = "v8")]
pub type tuple_SlotKind_i32_const_void_ptr =
    __Cr_tuple_5e5fd<BytecodeGenerator_FeedbackSlotCache_SlotKind, i32, *const rt::c_void, __tuple_impl_6df2>;

#[cfg(feature = "v8")]
pub type tuple_Register_ref_NodeType_ref =
    __Cr_tuple_273e7<*mut crate::src::interpreter::bytecode_register::Register, *mut u32, __Cr___tuple_impl_6f517>;

#[cfg(feature = "v8")]
pub type tuple_Register_ref_i32_ref =
    __Cr_tuple_273e7<*mut crate::src::interpreter::bytecode_register::Register, *mut i32, __tuple_impl_eb9c>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_Register_ref_Register_ref_bc214 = __Cr_tuple_273e7<
    *mut crate::src::interpreter::bytecode_register::Register,
    *mut crate::src::interpreter::bytecode_register::Register,
    __Cr___tuple_impl_5f825<*mut crate::src::interpreter::bytecode_register::Register>,
>;

#[cfg(feature = "v8")]
pub type tuple_Register_NodeType =
    __Cr_tuple_273e7<crate::src::interpreter::bytecode_register::Register, NodeType, __tuple_impl_39df>;

#[cfg(feature = "v8")]
pub type tuple_4c73 = __Cr_tuple_273e7<
    *mut AssertCondition,
    *mut AbortReason,
    __Cr___tuple_impl_f8c19<*mut AssertCondition, *mut AbortReason>,
>;

pub type tuple_f41c = __Cr_tuple_273e7<*mut i32, *mut u8, __Cr___tuple_impl_1e567<*mut i32, *mut u8>>;

#[cfg(feature = "v8")]
pub type tuple_AssertCondition_AbortReason = __Cr_tuple_273e7<AssertCondition, AbortReason, __tuple_impl_326b>;

#[cfg(feature = "v8")]
pub type tuple_AssertCondition_DeoptimizeReason =
    __Cr_tuple_273e7<AssertCondition, DeoptimizeReason, __tuple_impl_be8f>;

#[cfg(feature = "v8")]
pub type tuple_Mode_3a5f = __Cr_tuple_640ff<
    BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    Register,
    __tuple_impl_4a04,
>;

#[cfg(feature = "v8")]
pub type tuple_CheckType_ref_6b30 = __Cr_tuple_5e5fd<
    *mut CheckType,
    *mut InstanceType,
    *mut InstanceType,
    __Cr___tuple_impl_ee953<*mut CheckType, *mut InstanceType>,
>;

#[cfg(feature = "v8")]
pub type tuple_CheckType_89cc = __Cr_tuple_5e5fd<CheckType, InstanceType, InstanceType, __tuple_impl_02cb>;

#[cfg(feature = "v8")]
pub type tuple_7b02 = __Cr_tuple_5e5fd<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason, __tuple_impl_eab2>;

#[cfg(feature = "v8")]
pub type tuple_DeoptFrame_ptr_Register_i32 =
    __Cr_tuple_5e5fd<*mut DeoptFrame, crate::src::interpreter::bytecode_register::Register, i32, __tuple_impl_4e05>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_7f6f = __Cr_tuple_8dc33<
    *mut Input,
    *mut i32,
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Handle<FeedbackVector>,
    __tuple_impl_d1c2,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_f246 =
    __Cr_tuple_5e5fd<*mut Input, *mut Handle<InternalizedString>, *mut Register, __tuple_impl_4289>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_cb8b = __Cr_tuple_78ba7<
    *mut Input,
    *mut Handle<Name>,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_fb13,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_684a = __Cr_tuple_616ed<
    *mut Input,
    *mut Handle<Name>,
    *mut Input,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_ed90,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_c22c = __Cr_tuple_5e5fd<*mut Input, *mut Handle<ScopeInfo>, *mut u32, __tuple_impl_7f39>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_2a0c =
    __Cr_tuple_5e5fd<*mut Input, *mut Handle<SharedFunctionInfo>, *mut Handle<FeedbackCell>, __tuple_impl_0fff>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_57b9 = __Cr_tuple_616ed<
    *mut Input,
    *mut Register,
    *mut Handle<Name>,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_6494,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_b43e = __Cr_tuple_640ff<
    *mut Input,
    *mut Register,
    *mut Register,
    *mut Handle<Name>,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_36d7,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_Tagged_Smi_ref = __Cr_tuple_273e7<*mut Input, *mut Tagged_Smi, __tuple_impl_a610>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_3407 = __Cr_tuple_78ba7<*mut Input, *mut Input, *mut i32, *mut i32, __tuple_impl_6d48>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_a3c0 = __Cr_tuple_616ed<
    *mut Input,
    *mut Input,
    *mut i32,
    *mut Input,
    *mut transform_view<CallWithSpread_args_no_spread_Lambda>,
    __tuple_impl_319d,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_Input_ref_u32_ref = __Cr_tuple_5e5fd<*mut Input, *mut Input, *mut u32, __tuple_impl_be1f>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_fc71 = __Cr_tuple_616ed<
    *mut Input,
    *mut Input,
    *mut Handle<Name>,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_9777,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_907e = __Cr_tuple_640ff<
    *mut Input,
    *mut Input,
    *mut Handle<Name>,
    *mut Input,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_a601,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_Input_ref_Register_ref =
    __Cr_tuple_5e5fd<*mut Input, *mut Input, *mut Register, __tuple_impl_2c0a>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_6539 =
    __Cr_tuple_78ba7<*mut Input, *mut Input, *mut Tagged_TaggedIndex, *mut Handle<FeedbackVector>, __tuple_impl_8582>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_2fd3 = __Cr_tuple_616ed<
    *mut Input,
    *mut Input,
    *mut Tagged_TaggedIndex,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_7cb0,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_3b20 =
    __Cr_tuple_616ed<*mut Input, *mut Input, *mut Input, *mut i32, *const Handle<FeedbackVector>, __tuple_impl_46e9>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_a606 = __Cr_tuple_8dc33<
    *mut Input,
    *mut Input,
    *mut Input,
    *mut i32,
    *mut i32,
    *mut Handle<FeedbackVector>,
    *mut ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    __tuple_impl_941e,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_ba12 =
    __Cr_tuple_616ed<*mut Input, *mut Input, *mut Input, *mut i32, *mut i32, __tuple_impl_7ee7>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_333e = __Cr_tuple_2b897<
    *mut Input,
    *mut Input,
    *mut Input,
    *mut i32,
    *mut Input,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    *mut transform_view<ConstructWithSpread_args_no_spread_Lambda>,
    __tuple_impl_a4a1,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_a288 = __Cr_tuple_640ff<
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Handle<Name>,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_8ca3,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_a7cc =
    __Cr_tuple_78ba7<*mut Input, *mut Input, *mut Input, *mut Tagged_Smi, __tuple_impl_b4be>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_182f = __Cr_tuple_616ed<
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_caab,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_439f = __Cr_tuple_640ff<
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_7d64,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_12b2 = __Cr_tuple_8dc33<
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Input,
    *mut Tagged_TaggedIndex,
    *mut Handle<FeedbackVector>,
    __tuple_impl_30fc,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_Input_ref_Input_ref = __Cr_tuple_5e5fd<*mut Input, *mut Input, *mut Input, __tuple_impl_ef7b>;

#[cfg(feature = "v8")]
pub type tuple_Input_ref_Input_ref = __Cr_tuple_273e7<*mut Input, *mut Input, __tuple_impl_97d1>;

#[cfg(feature = "v8")]
pub type tuple_Input_i32_i32 = __Cr_tuple_5e5fd<Input, i32, i32, __tuple_impl_5ccc>;

#[cfg(feature = "v8")]
pub type tuple_Input_i32_Handle_BytecodeArray = __Cr_tuple_5e5fd<Input, i32, Handle<BytecodeArray>, __tuple_impl_82ab>;

#[cfg(feature = "v8")]
pub type tuple_Input_i32_Input_70b9 =
    __Cr_tuple_78ba7<Input, i32, Input, transform_view<CallWithSpread_args_no_spread_Lambda>, __tuple_impl_d2be>;

#[cfg(feature = "v8")]
pub type tuple_Input_i32_Input = __Cr_tuple_5e5fd<Input, i32, Input, __tuple_impl_f6d7>;

#[cfg(feature = "v8")]
pub type tuple_Input_u32 = __Cr_tuple_273e7<Input, u32, __tuple_impl_4799>;

#[cfg(feature = "v8")]
pub type tuple_Input_ee41 = __Cr_tuple_5e5fd<Input, Handle<InternalizedString>, Register, __tuple_impl_1f50>;

#[cfg(feature = "v8")]
pub type tuple_Input_6f93 =
    __Cr_tuple_78ba7<Input, Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_d454>;

#[cfg(feature = "v8")]
pub type tuple_Input_f56c =
    __Cr_tuple_616ed<Input, Handle<Name>, Input, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_4876>;

#[cfg(feature = "v8")]
pub type tuple_Input_Tagged_Smi = __Cr_tuple_273e7<Input, Tagged_Smi, __tuple_impl_c1f2>;

#[cfg(feature = "v8")]
pub type tuple_Input_6124 = __Cr_tuple_5e5fd<Input, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_5a37>;

#[cfg(feature = "v8")]
pub type tuple_Input_8f1e =
    __Cr_tuple_78ba7<Input, Tagged_TaggedIndex, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_2acd>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_i32_f137 = __Cr_tuple_640ff<
    Input,
    Input,
    i32,
    i32,
    Handle<FeedbackVector>,
    ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    __tuple_impl_eeb9,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_i32_i32 = __Cr_tuple_78ba7<Input, Input, i32, i32, __tuple_impl_ea3a>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_i32_9b4b = __Cr_tuple_78ba7<Input, Input, i32, Handle<BytecodeArray>, __tuple_impl_e6d1>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_i32_bfed = __Cr_tuple_78ba7<Input, Input, i32, Handle<FeedbackVector>, __tuple_impl_9dee>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_i32_4ed5 = __Cr_tuple_8dc33<
    Input,
    Input,
    i32,
    Input,
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
    transform_view<ConstructWithSpread_args_no_spread_Lambda>,
    __tuple_impl_d7c5,
>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_i32_91be = __Cr_tuple_616ed<Input, Input, i32, Input, Tagged_TaggedIndex, __tuple_impl_d57e>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_f31f =
    __Cr_tuple_616ed<Input, Input, Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_5822>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_Register = __Cr_tuple_5e5fd<Input, Input, Register, __tuple_impl_1df0>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_Tagged_Smi = __Cr_tuple_5e5fd<Input, Input, Tagged_Smi, __tuple_impl_a191>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_cbec =
    __Cr_tuple_78ba7<Input, Input, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_2512>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_3c3b =
    __Cr_tuple_616ed<Input, Input, Input, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_fc10>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_d82d =
    __Cr_tuple_640ff<Input, Input, Input, Input, Tagged_TaggedIndex, Handle<FeedbackVector>, __tuple_impl_93a7>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_5ff3 = __Cr_tuple_616ed<Input, Input, Input, Input, Tagged_TaggedIndex, __tuple_impl_9f3b>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_Input_Input = __Cr_tuple_78ba7<Input, Input, Input, Input, __tuple_impl_7459>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input_Input = __Cr_tuple_5e5fd<Input, Input, Input, __tuple_impl_e8c4>;

#[cfg(feature = "v8")]
pub type tuple_Input_Input = __Cr_tuple_273e7<Input, Input, __tuple_impl_40d2>;

#[cfg(feature = "v8")]
pub type tuple_b51d = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut Object_Conversion,
    *mut Register,
    *mut Register,
    *mut *mut ToNumberOrNumeric,
    *mut ZoneLabelRef,
    __tuple_impl_bd67,
>;

#[cfg(feature = "v8")]
pub type tuple_e48a = __Cr_tuple_2b897<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut *mut StoreContextSlotWithWriteBarrier,
    *mut ZoneLabelRef,
    *mut ZoneLabelRef,
    __tuple_impl_e2d1,
>;

#[cfg(feature = "v8")]
pub type tuple_ced1 = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    __tuple_impl_783e,
>;

#[cfg(feature = "v8")]
pub type tuple_3c7c = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut Int32ToNumber,
    __tuple_impl_5363,
>;

#[cfg(feature = "v8")]
pub type tuple_6b43 = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut *mut LoadContextSlot,
    *mut ZoneLabelRef,
    __tuple_impl_df57,
>;

#[cfg(feature = "v8")]
pub type tuple_a55a = __Cr_tuple_2b897<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut MapRef,
    *mut bool,
    *mut ZoneLabelRef,
    *mut __Cr_optional_15d95<Register>,
    __tuple_impl_d6d8,
>;

#[cfg(feature = "v8")]
pub type tuple_13d5 = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut CheckedObjectToIndex,
    __tuple_impl_2a9d,
>;

#[cfg(feature = "v8")]
pub type tuple_b6fc = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut IntPtrToNumber,
    __tuple_impl_34c2,
>;

#[cfg(feature = "v8")]
pub type tuple_479c = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut *mut Uint32ToNumber,
    __tuple_impl_a0b7,
>;

#[cfg(feature = "v8")]
pub type tuple_628b = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut Register,
    *mut Register,
    *mut ZoneLabelRef,
    *mut ZoneLabelRef,
    __tuple_impl_51a2,
>;

#[cfg(feature = "v8")]
pub type tuple_3b8a =
    __Cr_tuple_78ba7<*mut *mut MaglevAssembler, *mut Register, *mut ZoneLabelRef, *mut ZoneLabelRef, __tuple_impl_587d>;

#[cfg(feature = "v8")]
pub type tuple_ca0a = __Cr_tuple_5e5fd<*mut *mut MaglevAssembler, *mut Register, *mut ZoneLabelRef, __tuple_impl_30ef>;

#[cfg(feature = "v8")]
pub type tuple_bb20 = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut XMMRegister,
    *mut Register,
    *mut ZoneLabelRef,
    *mut ZoneLabelRef,
    __tuple_impl_1cdf,
>;

#[cfg(feature = "v8")]
pub type tuple_2868 =
    __Cr_tuple_78ba7<*mut *mut MaglevAssembler, *mut XMMRegister, *mut Register, *mut ZoneLabelRef, __tuple_impl_75d3>;

#[cfg(feature = "v8")]
pub type tuple_9202 = __Cr_tuple_8dc33<
    *mut *mut MaglevAssembler,
    *mut BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    __tuple_impl_df99,
>;

#[cfg(feature = "v8")]
pub type tuple_ed0f =
    __Cr_tuple_273e7<*mut *mut MaglevAssembler, *mut *mut CheckDerivedConstructResult, __tuple_impl_8514>;

#[cfg(feature = "v8")]
pub type tuple_8725 = __Cr_tuple_78ba7<
    *mut *mut MaglevAssembler,
    *mut *mut CheckValueEqualsString,
    *mut ZoneLabelRef,
    *mut DeoptimizeReason,
    __tuple_impl_b420,
>;

#[cfg(feature = "v8")]
pub type tuple_6bcf = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut Builtin,
    *mut i32,
    *mut ZoneLabelRef,
    __tuple_impl_0be2,
>;

#[cfg(feature = "v8")]
pub type tuple_960e = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut Builtin,
    *mut Register,
    *mut ZoneLabelRef,
    __tuple_impl_4309,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_2787f<_Tp0, _Tp1, _Tp2, _Tp7, _Tp8, T> {
    pub __base_: T,
    pub _of: std::marker::PhantomData<(_Tp0, _Tp1, _Tp2, _Tp7, _Tp8)>,
}

#[cfg(feature = "v8")]
pub type tuple_d807 = __Cr_tuple_2787f<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut Register,
    *mut *mut HasInPrototypeChain,
    *mut ZoneLabelRef,
    __tuple_impl_715b,
>;

#[cfg(feature = "v8")]
pub type tuple_ede7 = __Cr_tuple_78ba7<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut MapCompare,
    *mut *mut CheckMapsWithMigrationAndDeopt,
    __tuple_impl_6e0e,
>;

#[cfg(feature = "v8")]
pub type tuple_3e29 = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    __tuple_impl_0e89,
>;

#[cfg(feature = "v8")]
pub type tuple_a701 = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut *mut MigrateMapIfNeeded,
    __tuple_impl_404d,
>;

#[cfg(feature = "v8")]
pub type tuple_18d2 = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut RegisterSnapshot,
    *mut ZoneLabelRef,
    *mut MapCompare,
    *mut *mut CheckMapsWithMigration,
    __tuple_impl_fc86,
>;

#[cfg(feature = "v8")]
pub type tuple_18c4 = __Cr_tuple_273e7<*mut *mut MaglevAssembler, *mut *mut ThrowIfNotCallable, __tuple_impl_8d8a>;

#[cfg(feature = "v8")]
pub type tuple_2e49 =
    __Cr_tuple_273e7<*mut *mut MaglevAssembler, *mut *mut ThrowIfNotSuperConstructor, __tuple_impl_b4d1>;

#[cfg(feature = "v8")]
pub type tuple_59c8 =
    __Cr_tuple_273e7<*mut *mut MaglevAssembler, *mut *mut ThrowReferenceErrorIfTdzHole, __tuple_impl_2462>;

#[cfg(feature = "v8")]
pub type tuple_90ac =
    __Cr_tuple_273e7<*mut *mut MaglevAssembler, *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole, __tuple_impl_3378>;

#[cfg(feature = "v8")]
pub type tuple_0913 =
    __Cr_tuple_273e7<*mut *mut MaglevAssembler, *mut *mut ThrowSuperNotCalledIfTdzHole, __tuple_impl_76e5>;

#[cfg(feature = "v8")]
pub type tuple_9dd6 = __Cr_tuple_8dc33<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut i32,
    *mut Register,
    *mut RegisterSnapshot,
    *mut TrustedPointerTag,
    __tuple_impl_0702,
>;

#[cfg(feature = "v8")]
pub type tuple_8e15 = __Cr_tuple_8dc33<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut i32,
    *mut Register,
    *mut RegisterSnapshot,
    *mut MaglevAssembler_ValueIsCompressed,
    __tuple_impl_faa8,
>;

#[cfg(feature = "v8")]
pub type tuple_b4a8 = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut *mut MaybeGrowFastElements,
    __tuple_impl_b262,
>;

#[cfg(feature = "v8")]
pub type tuple_f5f4 = __Cr_tuple_8dc33<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    *mut MaglevAssembler_ValueIsCompressed,
    __tuple_impl_b0e0,
>;

#[cfg(feature = "v8")]
pub type tuple_b88f = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut *mut Int32ModulusWithOverflow,
    __tuple_impl_e497,
>;

#[cfg(feature = "v8")]
pub type tuple_b5c6 = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut Register,
    *mut RegisterSnapshot,
    __tuple_impl_0c6e,
>;

#[cfg(feature = "v8")]
pub type tuple_4ddb = __Cr_tuple_78ba7<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut *mut Int32DivideWithOverflow,
    __tuple_impl_818d,
>;

#[cfg(feature = "v8")]
pub type tuple_4ade = __Cr_tuple_78ba7<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut Register,
    *mut *mut Int32ModulusWithOverflow,
    __tuple_impl_c087,
>;

#[cfg(feature = "v8")]
pub type tuple_f735 = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut CheckedInternalizedString,
    *mut Register,
    *mut Register,
    __tuple_impl_1868,
>;

#[cfg(feature = "v8")]
pub type tuple_08bc = __Cr_tuple_616ed<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut FunctionEntryStackCheck,
    *mut Builtin,
    *mut i32,
    __tuple_impl_4418,
>;

#[cfg(feature = "v8")]
pub type tuple_3eac = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut LoadDictionaryField,
    *mut Register,
    *mut Register,
    *mut Register,
    __tuple_impl_dd89,
>;

#[cfg(feature = "v8")]
pub type tuple_47b8 = __Cr_tuple_78ba7<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut crate::src::maglev::maglev_ir::Node,
    *mut ReduceInterruptBudgetType,
    __tuple_impl_a2e7,
>;

#[cfg(feature = "v8")]
pub type tuple_1fd3 = __Cr_tuple_5e5fd<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut crate::src::maglev::maglev_ir::Node,
    __tuple_impl_f484,
>;

#[cfg(feature = "v8")]
pub type __Cr_tuple_91ea_c91ea = __Cr_tuple_640ff<
    *mut *mut MaglevAssembler,
    *mut ZoneLabelRef,
    *mut *mut ReduceInterruptBudgetForLoop,
    *mut Register,
    *mut Register,
    *mut FeedbackSlot,
    __tuple_impl_2570,
>;

#[cfg(feature = "v8")]
pub type tuple_bf83 =
    __Cr_tuple_78ba7<*mut *mut MaglevAssembler, *mut ZoneLabelRef, *mut ZoneLabelRef, *mut Register, __tuple_impl_3ce1>;

#[cfg(feature = "v8")]
pub type tuple_b275 = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    Object_Conversion,
    Register,
    Register,
    *mut ToNumberOrNumeric,
    ZoneLabelRef,
    __tuple_impl_ee73,
>;

#[cfg(feature = "v8")]
pub type tuple_5618 = __Cr_tuple_2b897<
    *mut MaglevAssembler,
    Register,
    Register,
    Register,
    Register,
    *mut StoreContextSlotWithWriteBarrier,
    ZoneLabelRef,
    ZoneLabelRef,
    __tuple_impl_231f,
>;

#[cfg(feature = "v8")]
pub type tuple_db7e = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    Register,
    Register,
    Register,
    RegisterSnapshot,
    ZoneLabelRef,
    __tuple_impl_150f,
>;

#[cfg(feature = "v8")]
pub type tuple_22dc = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    Register,
    Register,
    Register,
    ZoneLabelRef,
    *mut Int32ToNumber,
    __tuple_impl_18d2,
>;

#[cfg(feature = "v8")]
pub type tuple_b6b8 =
    __Cr_tuple_616ed<*mut MaglevAssembler, Register, Register, *mut LoadContextSlot, ZoneLabelRef, __tuple_impl_9fd2>;

#[cfg(feature = "v8")]
pub type tuple_ce2a = __Cr_tuple_2b897<
    *mut MaglevAssembler,
    Register,
    Register,
    RegisterSnapshot,
    MapRef,
    bool,
    ZoneLabelRef,
    __Cr_optional_15d95<Register>,
    __tuple_impl_2fe9,
>;

#[cfg(feature = "v8")]
pub type tuple_b0e3 = __Cr_tuple_616ed<
    *mut MaglevAssembler,
    Register,
    Register,
    ZoneLabelRef,
    *mut CheckedObjectToIndex,
    __tuple_impl_3c54,
>;

#[cfg(feature = "v8")]
pub type tuple_45c8 =
    __Cr_tuple_616ed<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut IntPtrToNumber, __tuple_impl_8dc3>;

#[cfg(feature = "v8")]
pub type tuple_6660 =
    __Cr_tuple_616ed<*mut MaglevAssembler, Register, Register, ZoneLabelRef, *mut Uint32ToNumber, __tuple_impl_0ec9>;

#[cfg(feature = "v8")]
pub type tuple_bc3b =
    __Cr_tuple_616ed<*mut MaglevAssembler, Register, Register, ZoneLabelRef, ZoneLabelRef, __tuple_impl_2cff>;

#[cfg(feature = "v8")]
pub type tuple_c953 = __Cr_tuple_78ba7<*mut MaglevAssembler, Register, ZoneLabelRef, ZoneLabelRef, __tuple_impl_ac2d>;

#[cfg(feature = "v8")]
pub type tuple_d23a = __Cr_tuple_5e5fd<*mut MaglevAssembler, Register, ZoneLabelRef, __tuple_impl_4558>;

#[cfg(feature = "v8")]
pub type tuple_6032 =
    __Cr_tuple_616ed<*mut MaglevAssembler, XMMRegister, Register, ZoneLabelRef, ZoneLabelRef, __tuple_impl_4bc0>;

#[cfg(feature = "v8")]
pub type tuple_e158 = __Cr_tuple_78ba7<*mut MaglevAssembler, XMMRegister, Register, ZoneLabelRef, __tuple_impl_0d7d>;

#[cfg(feature = "v8")]
pub type tuple_bce5 = __Cr_tuple_8dc33<
    *mut MaglevAssembler,
    BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    Register,
    __tuple_impl_041f,
>;

#[cfg(feature = "v8")]
pub type tuple_2895 = __Cr_tuple_273e7<*mut MaglevAssembler, *mut CheckDerivedConstructResult, __tuple_impl_b9f8>;

#[cfg(feature = "v8")]
pub type tuple_0a70 = __Cr_tuple_78ba7<
    *mut MaglevAssembler,
    *mut CheckValueEqualsString,
    ZoneLabelRef,
    DeoptimizeReason,
    __tuple_impl_9df1,
>;

#[cfg(feature = "v8")]
pub type tuple_635e =
    __Cr_tuple_640ff<*mut MaglevAssembler, RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, __tuple_impl_caa3>;

#[cfg(feature = "v8")]
pub type tuple_0da8 = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    RegisterSnapshot,
    Register,
    Builtin,
    Register,
    ZoneLabelRef,
    __tuple_impl_07e8,
>;

#[cfg(feature = "v8")]
pub type tuple_6f86 = __Cr_tuple_2787f<
    *mut MaglevAssembler,
    RegisterSnapshot,
    Register,
    *mut HasInPrototypeChain,
    ZoneLabelRef,
    crate::src::copies::lib::tuple::__tuple_impl_84b2,
>;

#[cfg(feature = "v8")]
pub type tuple_9246 = __Cr_tuple_78ba7<
    *mut MaglevAssembler,
    RegisterSnapshot,
    MapCompare,
    *mut CheckMapsWithMigrationAndDeopt,
    __tuple_impl_ac1c,
>;

#[cfg(feature = "v8")]
pub type tuple_a2e8 = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    Register,
    __tuple_impl_e0ed,
>;

#[cfg(feature = "v8")]
pub type tuple_a4fa = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    RegisterSnapshot,
    ZoneLabelRef,
    Register,
    Register,
    *mut MigrateMapIfNeeded,
    __tuple_impl_0e6f,
>;

#[cfg(feature = "v8")]
pub type tuple_0015 = __Cr_tuple_616ed<
    *mut MaglevAssembler,
    RegisterSnapshot,
    ZoneLabelRef,
    MapCompare,
    *mut CheckMapsWithMigration,
    __tuple_impl_3405,
>;

#[cfg(feature = "v8")]
pub type tuple_389e = __Cr_tuple_273e7<*mut MaglevAssembler, *mut ThrowIfNotCallable, __tuple_impl_a636>;

#[cfg(feature = "v8")]
pub type tuple_592f = __Cr_tuple_273e7<*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor, __tuple_impl_9011>;

#[cfg(feature = "v8")]
pub type tuple_10c7 =
    __Cr_tuple_273e7<*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole, __Cr___tuple_impl_6f0c_96f0c>;

#[cfg(feature = "v8")]
pub type tuple_5131 =
    __Cr_tuple_273e7<*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole, __tuple_impl_012d>;

#[cfg(feature = "v8")]
pub type tuple_afa3 = __Cr_tuple_273e7<*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole, __tuple_impl_e860>;

#[cfg(feature = "v8")]
pub type tuple_05d6 = __Cr_tuple_8dc33<
    *mut MaglevAssembler,
    ZoneLabelRef,
    Register,
    i32,
    Register,
    RegisterSnapshot,
    TrustedPointerTag,
    __tuple_impl_1304,
>;

#[cfg(feature = "v8")]
pub type tuple_c7ba = __Cr_tuple_8dc33<
    *mut MaglevAssembler,
    ZoneLabelRef,
    Register,
    i32,
    Register,
    RegisterSnapshot,
    MaglevAssembler_ValueIsCompressed,
    __tuple_impl_316b,
>;

#[cfg(feature = "v8")]
pub type tuple_1157 = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    ZoneLabelRef,
    Register,
    Register,
    Register,
    *mut MaybeGrowFastElements,
    __tuple_impl_a998,
>;

#[cfg(feature = "v8")]
pub type tuple_eaef = __Cr_tuple_8dc33<
    *mut MaglevAssembler,
    ZoneLabelRef,
    Register,
    Register,
    Register,
    RegisterSnapshot,
    MaglevAssembler_ValueIsCompressed,
    __tuple_impl_cf55,
>;

#[cfg(feature = "v8")]
pub type tuple_97bd = __Cr_tuple_616ed<
    *mut MaglevAssembler,
    ZoneLabelRef,
    Register,
    Register,
    *mut Int32ModulusWithOverflow,
    __tuple_impl_0b36,
>;

#[cfg(feature = "v8")]
pub type tuple_39a9 =
    __Cr_tuple_616ed<*mut MaglevAssembler, ZoneLabelRef, Register, Register, RegisterSnapshot, __tuple_impl_26b6>;

#[cfg(feature = "v8")]
pub type tuple_8490 =
    __Cr_tuple_78ba7<*mut MaglevAssembler, ZoneLabelRef, Register, *mut Int32DivideWithOverflow, __tuple_impl_e9c0>;

#[cfg(feature = "v8")]
pub type tuple_73b9 =
    __Cr_tuple_78ba7<*mut MaglevAssembler, ZoneLabelRef, Register, *mut Int32ModulusWithOverflow, __tuple_impl_2860>;

#[cfg(feature = "v8")]
pub type tuple_2bdb = __Cr_tuple_616ed<
    *mut MaglevAssembler,
    ZoneLabelRef,
    *mut CheckedInternalizedString,
    Register,
    Register,
    __tuple_impl_a087,
>;

#[cfg(feature = "v8")]
pub type tuple_dd86 =
    __Cr_tuple_616ed<*mut MaglevAssembler, ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32, __tuple_impl_c161>;

#[cfg(feature = "v8")]
pub type tuple_5f63 = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    ZoneLabelRef,
    *mut LoadDictionaryField,
    Register,
    Register,
    Register,
    __tuple_impl_fc55,
>;

#[cfg(feature = "v8")]
pub type tuple_4a97 = __Cr_tuple_78ba7<
    *mut MaglevAssembler,
    ZoneLabelRef,
    *mut crate::src::maglev::maglev_ir::Node,
    ReduceInterruptBudgetType,
    __tuple_impl_96dd,
>;

#[cfg(feature = "v8")]
pub type tuple_dd13 =
    __Cr_tuple_5e5fd<*mut MaglevAssembler, ZoneLabelRef, *mut crate::src::maglev::maglev_ir::Node, __tuple_impl_f048>;

#[cfg(feature = "v8")]
pub type tuple_69bd = __Cr_tuple_640ff<
    *mut MaglevAssembler,
    ZoneLabelRef,
    *mut ReduceInterruptBudgetForLoop,
    Register,
    Register,
    FeedbackSlot,
    __tuple_impl_b6d0,
>;

#[cfg(feature = "v8")]
pub type tuple_abbc = __Cr_tuple_78ba7<*mut MaglevAssembler, ZoneLabelRef, ZoneLabelRef, Register, __tuple_impl_cde5>;

#[cfg(feature = "v8")]
pub type tuple_RegisterSnapshot_52f3 =
    __Cr_tuple_616ed<RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, __tuple_impl_95f7>;

#[cfg(feature = "v8")]
pub type tuple_RegisterSnapshot_2c8f =
    __Cr_tuple_616ed<RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef, __tuple_impl_3546>;

#[cfg(feature = "v8")]
pub type tuple_RegisterSnapshot_0973 = __Cr_tuple_6331b<
    RegisterSnapshot,
    Register,
    Register,
    Register,
    *mut HasInPrototypeChain,
    ZoneLabelRef,
    ZoneLabelRef,
    __tuple_impl_babb,
>;

#[cfg(feature = "v8")]
pub type tuple_RegisterSnapshot_043c =
    __Cr_tuple_5e5fd<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt, __tuple_impl_03af>;

#[cfg(feature = "v8")]
pub type tuple_RegisterSnapshot_4c92 =
    __Cr_tuple_616ed<RegisterSnapshot, ZoneLabelRef, Register, Register, Register, __tuple_impl_5b6b>;

#[cfg(feature = "v8")]
pub type tuple_RegisterSnapshot_5d7d =
    __Cr_tuple_616ed<RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded, __tuple_impl_17b4>;

#[cfg(feature = "v8")]
pub type tuple_RegisterSnapshot_a153 =
    __Cr_tuple_78ba7<RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration, __tuple_impl_1f3a>;

#[cfg(feature = "v8")]
pub type tuple_ValueNode_ptr_i32 = __Cr_tuple_273e7<*mut ValueNode, i32, __tuple_impl_24b2>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_2566 =
    __Cr_tuple_640ff<ZoneLabelRef, Register, i32, Register, RegisterSnapshot, TrustedPointerTag, __tuple_impl_d6cc>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_5dcb = __Cr_tuple_640ff<
    ZoneLabelRef,
    Register,
    i32,
    Register,
    RegisterSnapshot,
    MaglevAssembler_ValueIsCompressed,
    __tuple_impl_dfbe,
>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_f195 =
    __Cr_tuple_616ed<ZoneLabelRef, Register, Register, Register, *mut MaybeGrowFastElements, __tuple_impl_279c>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_9e85 = __Cr_tuple_640ff<
    ZoneLabelRef,
    Register,
    Register,
    Register,
    RegisterSnapshot,
    MaglevAssembler_ValueIsCompressed,
    __tuple_impl_4fba,
>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_9e23 =
    __Cr_tuple_78ba7<ZoneLabelRef, Register, Register, *mut Int32ModulusWithOverflow, __tuple_impl_9e46>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_d467 =
    __Cr_tuple_78ba7<ZoneLabelRef, Register, Register, RegisterSnapshot, __tuple_impl_cdc2>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_67f5 =
    __Cr_tuple_5e5fd<ZoneLabelRef, Register, *mut Int32DivideWithOverflow, __tuple_impl_cb99>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_e230 =
    __Cr_tuple_5e5fd<ZoneLabelRef, Register, *mut Int32ModulusWithOverflow, __tuple_impl_a774>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_fd46 =
    __Cr_tuple_78ba7<ZoneLabelRef, *mut CheckedInternalizedString, Register, Register, __tuple_impl_80de>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_fbed =
    __Cr_tuple_78ba7<ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32, __tuple_impl_5f5f>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_6cb9 =
    __Cr_tuple_616ed<ZoneLabelRef, *mut LoadDictionaryField, Register, Register, Register, __tuple_impl_08d0>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_f8d4 = __Cr_tuple_5e5fd<
    ZoneLabelRef,
    *mut crate::src::maglev::maglev_ir::Node,
    ReduceInterruptBudgetType,
    __tuple_impl_6d7b,
>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_Node_ptr =
    __Cr_tuple_273e7<ZoneLabelRef, *mut crate::src::maglev::maglev_ir::Node, __tuple_impl_63f4>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_6440 = __Cr_tuple_616ed<
    ZoneLabelRef,
    *mut ReduceInterruptBudgetForLoop,
    Register,
    Register,
    FeedbackSlot,
    __tuple_impl_9eca,
>;

#[cfg(feature = "v8")]
pub type tuple_ZoneLabelRef_5582 = __Cr_tuple_5e5fd<ZoneLabelRef, ZoneLabelRef, Register, __tuple_impl_3c5e>;

#[cfg(feature = "v8")]
pub type tuple_StandardCharacterSet_u32 = __Cr_tuple_273e7<StandardCharacterSet, u32, __tuple_impl_3ce4>;

#[cfg(feature = "v8")]
pub type tuple_StandardCharacterSet_Label_ptr = __Cr_tuple_273e7<StandardCharacterSet, *mut Label, __tuple_impl_1c37>;

#[cfg(feature = "v8")]
pub type tuple_76e5 = __Cr_tuple_78ba7<CanonicalTypeIndex, usize, usize, *const CanonicalValueType, __tuple_impl_60de>;

#[cfg(feature = "v8")]
pub type tuple_6b63 =
    __Cr_tuple_5e5fd<CanonicalTypeIndex, CanonicalValueType, StrongAlias<SharedFlagTag, bool>, __tuple_impl_baca>;

#[cfg(feature = "v8")]
pub type tuple_HeapType_ref_u32_ref = __Cr_tuple_273e7<*mut HeapType, *mut u32, __tuple_impl_a5d9>;

#[cfg(feature = "unittests")]
pub type tuple_HeapType_HeapType_bool = __Cr_tuple_5e5fd<HeapType, HeapType, bool, __tuple_impl_4de7>;

#[cfg(feature = "unittests")]
pub type tuple_HeapType_HeapType = __Cr_tuple_273e7<HeapType, HeapType, __tuple_impl_97cc>;

#[cfg(feature = "unittests")]
pub type tuple_HeapType_IndependentHeapType = __Cr_tuple_273e7<HeapType, IndependentHeapType, __tuple_impl_98f3>;

#[cfg(feature = "unittests")]
pub type tuple_7a6c = __Cr_tuple_5e5fd<IndependentHeapType, HeapType, bool, __tuple_impl_5f34>;

#[cfg(feature = "unittests")]
pub type tuple_IndependentHeapType_HeapType = __Cr_tuple_273e7<IndependentHeapType, HeapType, __tuple_impl_10f6>;

#[cfg(feature = "unittests")]
pub type tuple_e6cb = __Cr_tuple_5e5fd<IndependentHeapType, IndependentHeapType, bool, __tuple_impl_c172>;

#[cfg(feature = "unittests")]
pub type tuple_5e84 = __Cr_tuple_273e7<IndependentHeapType, IndependentHeapType, __tuple_impl_fa4b>;

#[cfg(feature = "v8")]
pub type tuple_ValueType_ref_u32_ref = __Cr_tuple_273e7<*mut ValueType, *mut u32, __tuple_impl_7a25>;

#[cfg(feature = "unittests")]
pub type tuple_ValueType_bool_SharedFlag =
    __Cr_tuple_5e5fd<ValueType, bool, StrongAlias<SharedFlagTag, bool>, __tuple_impl_bafc>;

#[cfg(feature = "v8")]
pub type tuple_ValueType_e5b7 = __Cr_tuple_616ed<
    ValueType,
    StrongAlias<SharedFlagTag, bool>,
    __Cr_optional_15d95<u8>,
    WriteBarrierKind,
    ArraySetOp_Kind,
    __tuple_impl_d7d3,
>;

#[cfg(feature = "unittests")]
pub type tuple_ValueType_SharedFlag = __Cr_tuple_273e7<ValueType, StrongAlias<SharedFlagTag, bool>, __tuple_impl_ba7c>;

#[cfg(feature = "v8")]
pub type tuple_ValueType_TrapId = __Cr_tuple_273e7<ValueType, TrapId, __tuple_impl_2866>;

#[cfg(feature = "v8")]
pub type tuple_WasmOpcode_ref_u32_ref = __Cr_tuple_273e7<*mut WasmOpcode, *mut u32, __tuple_impl_824c>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_7741 =
    __Cr_tuple_78ba7<WasmOpcode, __Cr_array_b7f31<Simd128, 3>, i32, bool, __tuple_impl_3816>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_Float32_Float32 = __Cr_tuple_5e5fd<WasmOpcode, Float32, Float32, __tuple_impl_7b27>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_Float32 = __Cr_tuple_273e7<WasmOpcode, Float32, __tuple_impl_44ae>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_ca5a =
    __Cr_tuple_78ba7<WasmOpcode, WasmOpcode, Simd128, vector_FuzzBinopOp, __tuple_impl_181d>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_913c = __Cr_tuple_a3741<
    WasmOpcode,
    WasmOpcode,
    WasmOpcode,
    __Cr_array_b7f31<Simd128, 4>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    __Cr_array_b7f31<u8, 16>,
    i32,
    bool,
    __tuple_impl_633f,
>;

#[cfg(feature = "unittests")]
pub type tuple_WasmOpcode_25df =
    __Cr_tuple_6331b<WasmOpcode, WasmOpcode, __Cr_array_b7f31<Simd128, 2>, i32, u8, i32, bool, __tuple_impl_7488>;

#[cfg(feature = "unittests")]
pub type tuple_fn_ref_fn_ref = __Cr_tuple_273e7<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>, __tuple_impl_c9cf>;

#[cfg(feature = "unittests")]
pub type tuple_member_FuzzTestFuzzerImpl_ptr =
    __Cr_tuple_273e7<rt::MemberFn, *mut FuzzTestFuzzerImpl, __tuple_impl_4bba>;

#[cfg(feature = "unittests")]
pub type tuple_member_Watchdog_ptr = __Cr_tuple_273e7<rt::MemberFn, *mut Runtime_Watchdog, __tuple_impl_ca8d>;

impl<T: Copy>
    __Cr_tuple_39ed7<__Cr_optional_695cf<T, __Cr___optional_move_base_b371d<T, __Cr___optional_destruct_base_85709<T>>>>
{
    #[inline]
    pub unsafe fn __Cr_new_583_8b911() -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<
                __Cr_optional_695cf<T, __Cr___optional_move_base_b371d<T, __Cr___optional_destruct_base_85709<T>>>,
            >::__Cr_new_4e347(),
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_tuple_39ed7<V<T>> {
    #[inline]
    pub unsafe fn __Cr_new_583_fc051() -> Self { Self { __base_: __Cr___tuple_impl_5e553::<V<T>>::__Cr_new_47dad() } }

    #[inline]
    pub unsafe fn __Cr_new_T_617_128eb<U: Copy>(__u: V<U>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<V<T>>::__Cr_new___forward_args_T_496_607f1::<U>(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    /// [tuple.assign]
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __tuple: *const Self) -> *mut Self {
        __memberwise_copy_assign::<T>(this, __tuple, rt::zeroed!(__integer_sequence_usize_0));
        this
    }
}

impl<_Tp0: Copy> __Cr_tuple_39ed7<_Tp0> {
    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn __Cr_new_T_596_c27a1(__t: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<_Tp0>::__Cr_new___forward_args_T_496_edd4f(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_617_7c417(__u: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<_Tp0>::__Cr_new___forward_args_T_496_edd4f(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl tuple_FindInfo_ref_e4d3 {
    #[inline]
    pub unsafe fn new__And_0_FindInfo_ref(__t: *mut FindInfo, __t_2: *mut NonIterableBitMask_u32_16) -> Self {
        Self {
            __base_: __tuple_impl_38c1::new_FindInfo_ref_8afe(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign_FindInfo_aaee(
        this: *mut Self,
        __pair: *mut pair<FindInfo, NonIterableBitMask_u32_16>,
    ) -> *mut Self {
        *get_0_FindInfo_ref_247f(this) = (*__pair).first;
        *get_1_FindInfo_ref_1860(this) = (*__pair).second;
        this
    }
}

impl<_Tp0: Copy> __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1adcf<_Tp0>> {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(__t: _Tp0, __t_2: _Tp0, __t_3: _Tp0, __t_4: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_1adcf::<_Tp0>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3, __t_4),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp0, __Cr___tuple_impl_71311<_Tp0>> {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(__t: _Tp0, __t_2: _Tp0, __t_3: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_71311::<_Tp0>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_373bb<_Tp0>> {
    #[inline]
    pub unsafe fn new_CopyableAny_ref(__t: _Tp0, __t_2: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_373bb::<_Tp0>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_ef43b<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref_CopyableAny_ref_Cop(__t: _Tp0, __t_2: _Tp1, __t_3: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_ef43b::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_aa877<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref_CopyableAny_ref_596(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_aa877::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy> __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp2, __Cr___tuple_impl_30883<_Tp0, _Tp2>> {
    #[inline]
    pub unsafe fn __Cr_new_ElementOfImplCorpusType_ref_ElementOfImplCorpus_22def(
        __t: _Tp0,
        __t_2: _Tp0,
        __t_3: _Tp2,
        __t_4: _Tp2,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_30883::<_Tp0, _Tp2>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3, __t_4),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp3: Copy> __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp3, __Cr___tuple_impl_de887<_Tp0, _Tp3>> {
    #[inline]
    pub unsafe fn __Cr_new_ElementOfImplCorpusType_ref_ElementOfImplCorpus_b5745(
        __t: _Tp0,
        __t_2: _Tp0,
        __t_3: _Tp0,
        __t_4: _Tp3,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_de887::<_Tp0, _Tp3>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3, __t_4),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy> __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_9d9cf<_Tp0, _Tp2>> {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref_ElementOfImplCorpus(__t: _Tp0, __t_2: _Tp0, __t_3: _Tp2) -> Self {
        Self {
            __base_: __Cr___tuple_impl_9d9cf::<_Tp0, _Tp2>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_236c9<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref_u8_ref_596(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_236c9::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_0466d<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_ASTNode_ref(__t: _Tp0, __t_2: _Tp1, __t_3: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_0466d::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1bf51<_Tp0>> {
    #[inline]
    pub unsafe fn new_i32_ref_i32_ref_i32_ref_i32_ref_596(__t: _Tp0, __t_2: _Tp0, __t_3: _Tp0, __t_4: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_1bf51::<_Tp0>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3, __t_4),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy, _Tp3: Copy>
    __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp3, __Cr___tuple_impl_2515f<_Tp0, _Tp2, _Tp3>>
{
    #[inline]
    pub unsafe fn new_i32_ref_i32_ref_vector_u8_ref_bool_ref_596(
        __t: _Tp0,
        __t_2: _Tp0,
        __t_3: _Tp2,
        __t_4: _Tp3,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_2515f::<_Tp0, _Tp2, _Tp3>::new(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
                __t_3,
                __t_4,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp2: Copy> __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_35c87<_Tp0, _Tp2>> {
    #[inline]
    pub unsafe fn new_i32_ref_i32_ref_vector_u8_ref_596(__t: _Tp0, __t_2: _Tp0, __t_3: _Tp2) -> Self {
        Self {
            __base_: __Cr___tuple_impl_35c87::<_Tp0, _Tp2>::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_832eb<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_i32_ref(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_832eb::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_f4d9d<_Tp0>> {
    #[inline]
    pub unsafe fn new_list_i32_ref(__t: _Tp0, __t_2: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_f4d9d::<_Tp0>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_15775<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_string_ref_CopyableAny_ref_596(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_15775::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_de653<_Tp0>> {
    #[inline]
    pub unsafe fn new_string_ref_string_ref_596(__t: _Tp0, __t_2: _Tp0) -> Self {
        Self {
            __base_: __Cr___tuple_impl_de653::<_Tp0>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_509b5<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_vector_i32_ref(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_509b5::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_27517<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_u8_ref(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_27517::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>> {
    #[inline]
    pub unsafe fn new(
        __t: _Tp0,
        __t_2: _Tp0,
        __t_3: _Tp0,
        __t_4: _Tp0,
        __t_5: _Tp0,
        __t_6: _Tp0,
        __t_7: _Tp0,
        __t_8: _Tp0,
        __t_9: _Tp0,
        __t_10: _Tp0,
        __t_11: _Tp0,
        __t_12: _Tp0,
        __t_13: _Tp0,
        __t_14: _Tp0,
        __t_15: _Tp0,
        __t_16: _Tp0,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_bb629::<_Tp0>::new(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
                __t_3,
                __t_4,
                __t_5,
                __t_6,
                __t_7,
                __t_8,
                __t_9,
                __t_10,
                __t_11,
                __t_12,
                __t_13,
                __t_14,
                __t_15,
                __t_16,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_ae201<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_Float64_ref(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_ae201::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_97817<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_HeapObjectRef_ref(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_97817::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_c8965<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_InternalizedStringRef_ref(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_c8965::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_Kind_ref_Kind_ref {
    #[inline]
    pub unsafe fn __Cr_new_Kind_ref_Kind_ref_596_954c7(__t: *const u8, __t_2: *const u8) -> Self {
        Self {
            __base_: __Cr___tuple_impl_babb9::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_Kind_ref_273b {
    #[inline]
    pub unsafe fn new_Kind_ref(__t: *const u8, __t_2: *const u8, __t_3: *const u8, __t_4: *const u8) -> Self {
        Self {
            __base_: __Cr___tuple_impl_eb22b::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3, __t_4),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy, _Tp1: Copy> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_1e567<_Tp0, _Tp1>> {
    #[inline]
    pub unsafe fn new_AssertCondition_ref(__t: _Tp0, __t_2: _Tp1) -> Self {
        Self {
            __base_: __Cr___tuple_impl_1e567::<_Tp0, _Tp1>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<A00: Copy> __Cr_tuple_39ed7<A00> {
    #[inline]
    pub unsafe fn __Cr_new_T_596_3eb79(__t: *const A00) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<A00>::__Cr_new___forward_args_T_496_f7161(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_617_09985(__u: *mut A00) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<A00>::__Cr_new___forward_args_T_496_5f67b(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl tuple_usize_ref___ignore_type_ref {
    #[inline]
    pub unsafe fn new_usize_ref___ignore_type_ref_596(__t: *mut usize, __t_2: *const __ignore_type) -> Self {
        Self {
            __base_: __tuple_impl_56d6::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_usize_ref_usize_ref {
    #[inline]
    pub unsafe fn new_usize_ref_usize_ref_596(__t: *mut usize, __t_2: *mut usize) -> Self {
        Self {
            __base_: __tuple_impl_b185::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign_pair_usize_usize_ref(this: *mut Self, __pair: *mut pair<usize, usize>) -> *mut Self {
        *__Cr_get_tuple_usize_ref_usize_ref_ref_1086_b7c27(this) = (*__pair).first;
        *__Cr_get_tuple_usize_ref_usize_ref_ref_1086_85a3d(this) = (*__pair).second;
        this
    }
}

impl<T: Copy> __Cr_tuple_273e7<*mut T, *mut T, __Cr___tuple_impl_5f825<*mut T>> {
    #[inline]
    pub unsafe fn new_Register_ref(__t: *mut T, __t_2: *mut T) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5f825::<*mut T>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_Kind_i32 {
    #[inline]
    pub unsafe fn new_Kind_ref_i32_ref_596(__t: u8, __t_2: i32) -> Self {
        Self {
            __base_: __Cr___tuple_impl_83883::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_UntaggedKind_InputAssumptions {
    #[inline]
    pub unsafe fn new_UntaggedKind_ref(__t: u8, __t_2: u8) -> Self {
        Self {
            __base_: __Cr___tuple_impl_22287::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<A00: Copy> __Cr_tuple_273e7<A00, u8, __Cr___tuple_impl_71bcb<A00>> {
    #[inline]
    pub unsafe fn __Cr_new_Kind_ref_Kind_ref_596_89c35(__t: A00, __t_2: u8) -> Self {
        Self {
            __base_: __Cr___tuple_impl_71bcb::<A00>::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Kind_FloatRepresentation {
    #[inline]
    pub unsafe fn new_Kind_ref_FloatRepresentation_ref_596(__t: u8, __t_2: FloatRepresentation) -> Self {
        Self {
            __base_: __Cr___tuple_impl_d8553::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Kind_LazyDeoptOnThrow {
    #[inline]
    pub unsafe fn new_Kind_ref_LazyDeoptOnThrow_ref_596(
        __t: u8,
        __t_2: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_41a89::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Kind_TransformKind_i32 {
    #[inline]
    pub unsafe fn new_Kind_ref(__t: LoadOp_Kind, __t_2: u8, __t_3: i32) -> Self {
        Self {
            __base_: __Cr___tuple_impl_fe733::new(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Kind_WordRepresentation {
    #[inline]
    pub unsafe fn new_Kind_ref_WordRepresentation_ref_596(__t: u8, __t_2: WordRepresentation) -> Self {
        Self {
            __base_: __Cr___tuple_impl_2503d::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_Kind_u8 {
    #[inline]
    pub unsafe fn new_Kind_ref_u8_ref_596(__t: u8, __t_2: u8) -> Self {
        Self {
            __base_: __Cr___tuple_impl_080bf::new(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_5e5fd<_Tp0, i8, i8, __Cr___tuple_impl_f86dd<_Tp0>> {
    #[inline]
    pub unsafe fn new_T_i8_ref_i8_ref_617(__u: _Tp0, __u_2: i8, __u_3: i8) -> Self {
        Self {
            __base_: __Cr___tuple_impl_f86dd::<_Tp0>::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_5e5fd<_Tp0, i32, i32, __Cr___tuple_impl_48a3f<_Tp0>> {
    #[inline]
    pub unsafe fn new_T_i32_ref_i32_ref_617(__u: _Tp0, __u_2: i32, __u_3: i32) -> Self {
        Self {
            __base_: __Cr___tuple_impl_48a3f::<_Tp0>::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_5e5fd<_Tp0, u8, u8, __Cr___tuple_impl_7e3bd<_Tp0>> {
    #[inline]
    pub unsafe fn new_T_u8_ref_u8_ref_617(__u: _Tp0, __u_2: u8, __u_3: u8) -> Self {
        Self {
            __base_: __Cr___tuple_impl_7e3bd::<_Tp0>::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_5e5fd<_Tp0, u32, u32, __Cr___tuple_impl_30c29<_Tp0>> {
    #[inline]
    pub unsafe fn new_T_u32_ref_u32_ref_617(__u: _Tp0, __u_2: u32, __u_3: u32) -> Self {
        Self {
            __base_: __Cr___tuple_impl_30c29::<_Tp0>::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_5e5fd<_Tp0, u16, u16, __Cr___tuple_impl_0261f<_Tp0>> {
    #[inline]
    pub unsafe fn new_T_u16_ref_u16_ref_617(__u: _Tp0, __u_2: u16, __u_3: u16) -> Self {
        Self {
            __base_: __Cr___tuple_impl_0261f::<_Tp0>::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Tp0: Copy> __Cr_tuple_5e5fd<_Tp0, f64, f64, __Cr___tuple_impl_5e5c3<_Tp0>> {
    #[inline]
    pub unsafe fn new_T_f64_ref_f64_ref_617(__u: _Tp0, __u_2: f64, __u_3: f64) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e5c3::<_Tp0>::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_ref_V_Map_ref {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Map_ref_617_53d29(__u: *mut bool, __u_2: *mut V<Map>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_efd79::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_ref_d44d {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Object_ref_V_Word32_ref_V_Word32_ref_157c7(
        __u: *mut bool,
        __u_2: *mut V<Object>,
        __u_3: *mut V<WordWithBits<32>>,
        __u_4: *mut V<WordWithBits<32>>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_6e365::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_ref_V_Word32_ref {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Word32_ref_617_8ff6f(__u: *mut bool, __u_2: *mut V<WordWithBits<32>>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_2a4e1::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_ref_V_Word64_ref {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Word64_ref_617_6ba01(__u: *mut bool, __u_2: *mut V<WordWithBits<64>>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_ac7af::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_member_9dce {
    #[inline]
    pub unsafe fn new_member_ref(__u: *mut rt::MemberFn, __u_2: *const TypeCanonicalizer_CanonicalEquality) -> Self {
        Self {
            __base_: __Cr___tuple_impl_03b83::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_V_Map {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Map_ref_617_d3af7(__u: bool, __u_2: V<Map>) -> Self {
        Self {
            __base_: __tuple_impl_1384::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_V_Object_V_Word32_V_Word32 {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Object_ref_V_Word32_ref_V_Word32_ref_0c89d(
        __u: bool,
        __u_2: V<Object>,
        __u_3: V<WordWithBits<32>>,
        __u_4: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_62f7::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_V_Word32 {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Word32_ref_617_48fcf(__u: bool, __u_2: V<WordWithBits<32>>) -> Self {
        Self {
            __base_: __tuple_impl_f2b7::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_bool_V_Word64 {
    #[inline]
    pub unsafe fn __Cr_new_bool_ref_V_Word64_ref_617_bacf5(__u: bool, __u_2: V<WordWithBits<64>>) -> Self {
        Self {
            __base_: __tuple_impl_c3a6::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl tuple_const_i8_ptr_ac48 {
    #[inline]
    pub unsafe fn new_i8_array_ref_i8_array_ref_Handle_Smi_ref_617<const N: usize, const M: usize>(
        __u: *const [i8; N],
        __u_2: *const [i8; M],
        __u_3: Handle<Smi>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_3792::new::<N, M>(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn new_i8_array_ref<const N: usize>(__u: *const [i8; N], __u_2: i32) -> Self {
        Self {
            __base_: __tuple_impl_e462::new::<N>(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_const_i8_ptr_601b {
    #[inline]
    pub unsafe fn new_i8_array_ref_i32_ref_base64_options_ref_617<const N: usize>(
        __u: *const [i8; N],
        __u_2: i32,
        __u_3: base64_options,
    ) -> Self {
        Self {
            __base_: __tuple_impl_e9ac::new::<N>(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_const_i8_ptr_0dbc {
    #[inline]
    pub unsafe fn new_i8_array_ref_i32_ref_last_chunk_handling_option<const N: usize>(
        __u: *const [i8; N],
        __u_2: i32,
        __u_3: last_chunk_handling_options,
    ) -> Self {
        Self {
            __base_: __tuple_impl_d211::new::<N>(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "cctest")]
impl tuple_const_i8_ptr_usize_usize {
    #[inline]
    pub unsafe fn new_i8_array_ref_i32_ref_i32_ref_617<const N: usize>(
        __u: *const [i8; N],
        __u_2: i32,
        __u_3: i32,
    ) -> Self {
        Self {
            __base_: __tuple_impl_109d::new::<N>(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_const_i8_ptr_Builtin_i32 {
    #[inline]
    pub unsafe fn new_i8_array_ref_Builtin_ref_i32_ref_617<const N: usize>(
        __u: *const [i8; N],
        __u_2: Builtin,
        __u_3: i32,
    ) -> Self {
        Self {
            __base_: __tuple_impl_ab79::new::<N>(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_const_i8_ptr_a2e1 {
    #[inline]
    pub unsafe fn new_i8_array_ref_ExternalArrayType_ref_i32_ref_617<const N: usize>(
        __u: *const [i8; N],
        __u_2: ExternalArrayType,
        __u_3: i32,
    ) -> Self {
        Self {
            __base_: __tuple_impl_9d9e::new::<N>(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_i32_ref_783d {
    #[inline]
    pub unsafe fn new(
        __u: *mut i32,
        __u_2: *mut NodeType,
        __u_3: *mut PropertyConstness,
        __u_4: *mut PropertyKey,
        __u_5: *mut IsArrayLength,
        __u_6: *mut OptionalRef<MapRef>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_32139::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4, __u_5, __u_6),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl tuple_i32_u32_u32 {
    #[inline]
    pub unsafe fn new_i32_ref_u32_ref_u32_ref_617(__u: i32, __u_2: u32, __u_3: u32) -> Self {
        Self {
            __base_: __tuple_impl_d16a::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>> {
    #[inline]
    pub unsafe fn ctor_617(this: *mut Self, __u: *mut __Cr_list_f801f<T, allocator<T>>) {
        __Cr___tuple_impl_5e553::<__Cr_list_f801f<T, allocator<T>>>::ctor___forward_args(
            &raw mut (*this).__base_,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __Cr___tuple_impl_5e553::<__Cr_list_f801f<T, allocator<T>>>::ctor_T(
            &raw mut (*this).__base_,
            &raw mut (*p1).__base_,
        );
    }
}

#[cfg(feature = "v8")]
impl tuple_u32_u32_u32 {
    #[inline]
    pub unsafe fn new_u32_ref_u32_ref_u32_ref_617(__u: u32, __u_2: u32, __u_3: u32) -> Self {
        Self {
            __base_: __tuple_impl_ec35::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_u32_u32_Label_ptr {
    #[inline]
    pub unsafe fn new_u32_ref_u32_ref_Label_ptr_ref_617(__u: u32, __u_2: u32, __u_3: *mut Label) -> Self {
        Self {
            __base_: __tuple_impl_eb53::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_u32_Label_ptr {
    #[inline]
    pub unsafe fn new_u32_ref(__u: u32, __u_2: *mut Label) -> Self {
        Self {
            __base_: __tuple_impl_92d4::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl tuple_usize_usize {
    #[inline]
    pub unsafe fn new_usize_ref_usize_ref_617(__u: usize, __u_2: usize) -> Self {
        Self {
            __base_: __tuple_impl_8437::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_u16_u16_u16_Label_ptr {
    #[inline]
    pub unsafe fn new_u16_ref(__u: u16, __u_2: u16, __u_3: u16, __u_4: *mut Label) -> Self {
        Self {
            __base_: __tuple_impl_69eb::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_u16_u16_Label_ptr {
    #[inline]
    pub unsafe fn new_u16_ref(__u: u16, __u_2: u16, __u_3: *mut Label) -> Self {
        Self {
            __base_: __tuple_impl_3e9c::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_u16_Label_ptr {
    #[inline]
    pub unsafe fn new_u16_ref(__u: u16, __u_2: *mut Label) -> Self {
        Self {
            __base_: __tuple_impl_2582::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize>
    __Cr_tuple_5e5fd<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >
{
    #[inline]
    pub unsafe fn new_FormattedStringPart_i8_array_ref(
        __u: impl__FormattedStringPart_53111<[i8; N]>,
        __u_2: impl__FormattedStringPart_e418b<usize>,
        __u_3: impl__FormattedStringPart_53111<[i8; M]>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_10d9b::<
                impl__FormattedStringPart_53111<[i8; N]>,
                impl__FormattedStringPart_53111<[i8; M]>,
            >::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize>
    __Cr_tuple_273e7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; N]>>,
    >
{
    #[inline]
    pub unsafe fn new_FormattedStringPart_i8_array_ref(
        __u: impl__FormattedStringPart_53111<[i8; N]>,
        __u_2: impl__FormattedStringPart_e418b<usize>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_ca119::<impl__FormattedStringPart_53111<[i8; N]>>::new(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize>
    __Cr_tuple_78ba7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >
{
    #[inline]
    pub unsafe fn new_FormattedStringPart_i8_array_ref(
        __u: impl__FormattedStringPart_53111<[i8; N]>,
        __u_2: impl__FormattedStringPart_e418b<usize>,
        __u_3: impl__FormattedStringPart_53111<[i8; M]>,
        __u_4: impl__FormattedStringPart_e418b<usize>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_643c1::<
                impl__FormattedStringPart_53111<[i8; N]>,
                impl__FormattedStringPart_53111<[i8; M]>,
            >::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, const M: usize>
    __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >
{
    #[inline]
    pub unsafe fn new(
        __u: impl__FormattedStringPart_53111<[i8; N]>,
        __u_2: impl__FormattedStringPart_e418b<usize>,
        __u_3: impl__FormattedStringPart_53111<[i8; M]>,
        __u_4: impl__FormattedStringPart_e418b<usize>,
        __u_5: impl__FormattedStringPart_53111<[i8; 2]>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_dcaa5::<
                impl__FormattedStringPart_53111<[i8; N]>,
                impl__FormattedStringPart_53111<[i8; M]>,
            >::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4, __u_5),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Node_ptr_FieldInfo_FieldInfo {
    #[inline]
    pub unsafe fn new_Node_ptr_ref_FieldInfo_ref_FieldInfo_ref_617(
        __u: *mut Node,
        __u_2: CsaLoadElimination_FieldInfo,
        __u_3: CsaLoadElimination_FieldInfo,
    ) -> Self {
        Self {
            __base_: __tuple_impl_66e7::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr_ref(__u: *mut Node, __u_2: *mut Node) -> Self {
        Self {
            __base_: __tuple_impl_cd0d::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Node_ptr_ba64 {
    #[inline]
    pub unsafe fn new_Node_ptr_ref_FieldOrElementValue_ref_FieldOrEle(
        __u: *mut Node,
        __u_2: WasmLoadElimination_FieldOrElementValue,
        __u_3: WasmLoadElimination_FieldOrElementValue,
    ) -> Self {
        Self {
            __base_: __tuple_impl_1599::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_Variable_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new_Variable_ref(__u: Variable, __u_2: *mut Node, __u_3: *mut Node) -> Self {
        Self {
            __base_: __tuple_impl_c606::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_ConstOrV_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn new_V_Smi_ref(__u: V<Smi>) -> Self {
        Self { __base_: __tuple_impl_f7a3::new___forward_args_V_Smi_ref_496(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __Cr_tuple_39ed7<ConstOrV<T, U>> {
    #[inline]
    pub unsafe fn __Cr_new_T_617_96fd7(__u: U) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<ConstOrV<T, U>>::__Cr_new___forward_args_T_496_d48af(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr_tuple_39ed7<ConstOrV_Float64_f64> {
    #[inline]
    pub unsafe fn new_V_Float64_ref(__u: V<FloatWithBits<64>>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<ConstOrV_Float64_f64>::new___forward_args_V_Float64_ref_496(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr_tuple_39ed7<ConstOrV_Word32_u32> {
    #[inline]
    pub unsafe fn new_V_Word32_ref(__u: V<WordWithBits<32>>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<ConstOrV_Word32_u32>::new___forward_args_V_Word32_ref_496(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr_tuple_39ed7<ConstOrV_Word64_usize> {
    #[inline]
    pub unsafe fn new_V_Word64_ref(__u: V<WordWithBits<64>>) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<ConstOrV_Word64_usize>::new___forward_args_V_Word64_ref_496(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_V_Object_V_Word32_V_Word32 {
    #[inline]
    pub unsafe fn new_V_Object_ref_V_Word32_ref_V_Word32_ref_617(
        __u: V<Object>,
        __u_2: V<WordWithBits<32>>,
        __u_3: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_9997::new___forward_args(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_V_Object_V_Word64_V_Word32 {
    #[inline]
    pub unsafe fn new_V_Object_ref_V_Word64_ref_V_Word32_ref_617(
        __u: V<Object>,
        __u_2: V<WordWithBits<64>>,
        __u_3: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            __base_: __Cr___tuple_impl_53a8_653a8::new___forward_args(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr_tuple_39ed7<V<Object>> {
    #[inline]
    pub unsafe fn new_OpIndex_ref(__u: OpIndex) -> Self {
        Self {
            __base_: __Cr___tuple_impl_5e553::<V<Object>>::new___forward_args_OpIndex_ref_496(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_V_Word32_V_Word32 {
    #[inline]
    pub unsafe fn new_V_Word32_ref(__u: V<WordWithBits<32>>, __u_2: V<WordWithBits<32>>) -> Self {
        Self {
            __base_: __tuple_impl_590b::new___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_DeoptFrame_ptr_Register_i32 {
    #[inline]
    pub unsafe fn new_DeoptFrame_ptr_ref(
        __u: *mut DeoptFrame,
        __u_2: crate::src::interpreter::bytecode_register::Register,
        __u_3: i32,
    ) -> Self {
        Self {
            __base_: __tuple_impl_4e05::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_ValueNode_ptr_i32 {
    #[inline]
    pub unsafe fn new_ValueNode_ptr_ref(__u: *mut ValueNode, __u_2: i32) -> Self {
        Self {
            __base_: __tuple_impl_24b2::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_StandardCharacterSet_Label_ptr {
    #[inline]
    pub unsafe fn new_StandardCharacterSet_ref(__u: StandardCharacterSet, __u_2: *mut Label) -> Self {
        Self {
            __base_: __tuple_impl_1c37::new(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl tuple_fde6 {
    #[inline]
    pub unsafe fn op_assign_T<T: Copy>(this: *mut Self, __pair: *mut pair<Handle<Object>, Handle<T>>) -> *mut Self {
        *get_0_c739(this) = (*__pair).first;
        *get_1_db7f(this) = Handle::<Object>::new_T_172::<T>((*__pair).second);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_ae173 {
    pub _empty: u8,
}

// get

#[inline]
pub unsafe fn __Cr_get_T_1086_31771<_Tp0: Copy, _Tp1: Copy, T: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, T>,
) -> *mut _Tp0 {
    __Cr___tuple_leaf_94a47::<0, _Tp0>::get(&raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<0, _Tp0>)
}

#[inline]
pub unsafe fn get_0_FindInfo_ref_247f(__t: *mut tuple_FindInfo_ref_e4d3) -> *mut FindInfo {
    __Cr___tuple_leaf_ee905::<0, *mut FindInfo>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_FindInfo_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_dd313<_Tp0: Copy>(__t: *mut __Cr_tuple_39ed7<_Tp0>) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1086_50eef(__t: *mut tuple_member_9dce) -> *mut rt::MemberFn {
    __Cr___tuple_leaf_ee905::<0, rt::MemberFn>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_member_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_a7505<_Tp0: Copy>(__t: *mut __Cr_tuple_39ed7<_Tp0>) -> *mut _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_de6a9(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_i8_i8_ref_1086_dfbc3(__t: *mut tuple_i8_i8_i8) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<0, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_i8_ref_1086_5d847(__t: *mut tuple_i8_i8) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<0, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_f64_f64_ref_1086_b4491(__t: *mut tuple_i8_f64_f64) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<0, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_84869<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1adcf<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_b62b9<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp0, __Cr___tuple_impl_71311<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_CopyableAny_ref_CopyableAny_ref_ref_1086_07fe5<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_373bb<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_24f11<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_ef43b<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_3baf9<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_aa877<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_3285f<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp2, __Cr___tuple_impl_30883<_Tp0, _Tp2>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_a109f<_Tp0: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp3, __Cr___tuple_impl_de887<_Tp0, _Tp3>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_7899b<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_9d9cf<_Tp0, _Tp2>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_8d299<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_236c9<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_462c7<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_0466d<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_ASTNode_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_28365<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1bf51<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_a459b<_Tp0: Copy, _Tp2: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp3, __Cr___tuple_impl_2515f<_Tp0, _Tp2, _Tp3>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_acd3f<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_35c87<_Tp0, _Tp2>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_list_i32_ref_list_i32_ref_ref_1086_49641<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_f4d9d<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_list_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_string_ref_CopyableAny_ref_ref_1086_10d45<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_15775<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_string_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_string_ref_string_ref_ref_1086_1c71d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_de653<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_string_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_4c319<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_509b5<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_vector_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_2b8bb<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_27517<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_e8f4d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_ref_Kind_ref_ref_1086_ef117(__t: *mut tuple_Kind_ref_Kind_ref) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, *const u8>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_b3a4b(__t: *mut tuple_Kind_ref_273b) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, *const u8>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1086_98e19<_Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<unique_ptr___thread_struct, _Tp1, __Cr___tuple_impl_5ead5<_Tp1>>,
) -> *mut unique_ptr___thread_struct {
    __Cr___tuple_leaf_ee905::<0, unique_ptr___thread_struct>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_0_unique_ptr___thread_struct_0,
    )
}

#[inline]
pub unsafe fn get_tuple_usize_ref___ignore_type_ref_ref(__t: *mut tuple_usize_ref___ignore_type_ref) -> *mut usize {
    __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_usize_ref_usize_ref_ref_1086_b7c27(__t: *mut tuple_usize_ref_usize_ref) -> *mut usize {
    __Cr___tuple_leaf_ee905::<0, *mut usize>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1086_ce833(
    __t: *mut tuple_UntaggedKind_InputAssumptions,
) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_UntaggedKind_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_Kind_ref_1086_57e67<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, u8, __Cr___tuple_impl_71bcb<_Tp0>>,
) -> *mut _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_FloatRepresentation_ref_1086_c2b97(
    __t: *mut tuple_Kind_FloatRepresentation,
) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1086_11e77(__t: *mut tuple_Kind_LazyDeoptOnThrow) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_TransformKind_i32_ref_1086_96595(
    __t: *mut tuple_Kind_TransformKind_i32,
) -> *mut LoadOp_Kind {
    __Cr___tuple_leaf_ee905::<0, LoadOp_Kind>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_WordRepresentation_ref_1086_e59cf(
    __t: *mut tuple_Kind_WordRepresentation,
) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_u8_ref_1086_60593(__t: *mut tuple_Kind_u8) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_18215<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<10, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_10_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_16b43<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<11, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_11_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_09dd7<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<12, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_12_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_3e63d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<13, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_13_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_85a2b<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<14, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_14_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_62765<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<15, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_15_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_796bd<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i8, i8, __Cr___tuple_impl_f86dd<_Tp0>>,
) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<1, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_bc7ab<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, f64, f64, __Cr___tuple_impl_5e5c3<_Tp0>>,
) -> *mut f64 {
    __Cr___tuple_leaf_ee905::<1, f64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_f64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_d6903<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, f32, f32, __Cr___tuple_impl_5ec19<_Tp0>>,
) -> *mut f32 {
    __Cr___tuple_leaf_ee905::<1, f32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_f32_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_1c3af<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i32, i32, __Cr___tuple_impl_48a3f<_Tp0>>,
) -> *mut i32 {
    __Cr___tuple_leaf_ee905::<1, i32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_i32_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_2a7c1<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i64, i64, __Cr___tuple_impl_4284d<_Tp0>>,
) -> *mut i64 {
    __Cr___tuple_leaf_ee905::<1, i64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_i64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_43ff5<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, isize, isize, __Cr___tuple_impl_cac41<_Tp0>>,
) -> *mut isize {
    __Cr___tuple_leaf_ee905::<1, isize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_isize_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_9aa4d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i16, i16, __Cr___tuple_impl_c180d<_Tp0>>,
) -> *mut i16 {
    __Cr___tuple_leaf_ee905::<1, i16>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_i16_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_72711<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u8, u8, __Cr___tuple_impl_7e3bd<_Tp0>>,
) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_u8_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_54297<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u32, u32, __Cr___tuple_impl_30c29<_Tp0>>,
) -> *mut u32 {
    __Cr___tuple_leaf_ee905::<1, u32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_u32_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_ec1b1<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u64, u64, __Cr___tuple_impl_0e255<_Tp0>>,
) -> *mut u64 {
    __Cr___tuple_leaf_ee905::<1, u64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_u64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_a3267<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, usize, usize, __Cr___tuple_impl_ac491<_Tp0>>,
) -> *mut usize {
    __Cr___tuple_leaf_ee905::<1, usize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_usize_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_af811<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u16, u16, __Cr___tuple_impl_0261f<_Tp0>>,
) -> *mut u16 {
    __Cr___tuple_leaf_ee905::<1, u16>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_u16_0)
}

#[inline]
pub unsafe fn get_1_FindInfo_ref_1860(__t: *mut tuple_FindInfo_ref_e4d3) -> *mut NonIterableBitMask_u32_16 {
    __Cr___tuple_leaf_ee905::<1, *mut NonIterableBitMask_u32_16>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_1_2418,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1086_db03f(__t: *mut tuple_member_9dce) -> *mut *const TypeCanonicalizer_CanonicalEquality {
    __Cr___tuple_leaf_ee905::<1, *const TypeCanonicalizer_CanonicalEquality>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_1_const_CanonicalEquality_ptr_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_i8_i8_ref_1086_59957(__t: *mut tuple_i8_i8_i8) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<1, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_i8_ref_1086_c805b(__t: *mut tuple_i8_i8) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<1, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_f64_f64_ref_1086_e821f(__t: *mut tuple_i8_f64_f64) -> *mut f64 {
    __Cr___tuple_leaf_ee905::<1, f64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_f64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_3e839<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1adcf<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_24ac1<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp0, __Cr___tuple_impl_71311<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_CopyableAny_ref_CopyableAny_ref_ref_1086_cd449<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_373bb<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_491a7<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_ef43b<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_72bb9<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_aa877<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_084c3<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp2, __Cr___tuple_impl_30883<_Tp0, _Tp2>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_1_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_b7b3b<_Tp0: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp3, __Cr___tuple_impl_de887<_Tp0, _Tp3>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_1_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_5bf33<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_9d9cf<_Tp0, _Tp2>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_1_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_e128f<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_236c9<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_49e67<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_0466d<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_f5e13<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1bf51<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_e6171<_Tp0: Copy, _Tp2: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp3, __Cr___tuple_impl_2515f<_Tp0, _Tp2, _Tp3>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_4ce17<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_35c87<_Tp0, _Tp2>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_list_i32_ref_list_i32_ref_ref_1086_7693d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_f4d9d<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_list_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_string_ref_CopyableAny_ref_ref_1086_b6ab3<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_15775<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_string_ref_string_ref_ref_1086_c83ff<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp0, __Cr___tuple_impl_de653<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_string_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_a1371<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_509b5<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_30b05<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_27517<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_1_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_7ae05<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<1, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_ref_Kind_ref_ref_1086_45739(__t: *mut tuple_Kind_ref_Kind_ref) -> *const u8 {
    __Cr___tuple_leaf_ee905::<1, *const u8>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_Kind_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_bca7d(__t: *mut tuple_Kind_ref_273b) -> *const u8 {
    __Cr___tuple_leaf_ee905::<1, *const u8>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_Kind_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1086_10293<_Tp1: Copy>(
    __t: *mut __Cr_tuple_273e7<unique_ptr___thread_struct, _Tp1, __Cr___tuple_impl_5ead5<_Tp1>>,
) -> *mut _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_Lambda_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_usize_ref_usize_ref_ref_1086_85a3d(__t: *mut tuple_usize_ref_usize_ref) -> *mut usize {
    __Cr___tuple_leaf_ee905::<1, *mut usize>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_usize_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1086_c34d5(
    __t: *mut tuple_UntaggedKind_InputAssumptions,
) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_InputAssumptions_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_Kind_ref_1086_c5a51<_Tp0: Copy>(
    __t: *mut __Cr_tuple_273e7<_Tp0, u8, __Cr___tuple_impl_71bcb<_Tp0>>,
) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_FloatRepresentation_ref_1086_211e1(
    __t: *mut tuple_Kind_FloatRepresentation,
) -> *mut FloatRepresentation {
    __Cr___tuple_leaf_ee905::<1, FloatRepresentation>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_1_FloatRepresentation_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1086_0fb69(
    __t: *mut tuple_Kind_LazyDeoptOnThrow,
) -> *mut StrongAlias<LazyDeoptOnThrowTag, bool> {
    __tuple_leaf_1_LazyDeoptOnThrow_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_LazyDeoptOnThrow_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_TransformKind_i32_ref_1086_14c5f(__t: *mut tuple_Kind_TransformKind_i32) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_TransformKind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_WordRepresentation_ref_1086_b3e77(
    __t: *mut tuple_Kind_WordRepresentation,
) -> *mut WordRepresentation {
    __Cr___tuple_leaf_ee905::<1, WordRepresentation>::__Cr_get_de6a9(
        &raw mut (*__t).__base_.base___tuple_leaf_1_WordRepresentation_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_u8_ref_1086_1d1f1(__t: *mut tuple_Kind_u8) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_u8_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_74ef5<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i8, i8, __Cr___tuple_impl_f86dd<_Tp0>>,
) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<2, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_de32d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, f64, f64, __Cr___tuple_impl_5e5c3<_Tp0>>,
) -> *mut f64 {
    __Cr___tuple_leaf_ee905::<2, f64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_f64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_f4315<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, f32, f32, __Cr___tuple_impl_5ec19<_Tp0>>,
) -> *mut f32 {
    __Cr___tuple_leaf_ee905::<2, f32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_f32_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_187bf<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i32, i32, __Cr___tuple_impl_48a3f<_Tp0>>,
) -> *mut i32 {
    __Cr___tuple_leaf_ee905::<2, i32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_i32_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_fdad5<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i64, i64, __Cr___tuple_impl_4284d<_Tp0>>,
) -> *mut i64 {
    __Cr___tuple_leaf_ee905::<2, i64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_i64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_7fc37<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, isize, isize, __Cr___tuple_impl_cac41<_Tp0>>,
) -> *mut isize {
    __Cr___tuple_leaf_ee905::<2, isize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_isize_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_7622d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, i16, i16, __Cr___tuple_impl_c180d<_Tp0>>,
) -> *mut i16 {
    __Cr___tuple_leaf_ee905::<2, i16>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_i16_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_ba24d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u8, u8, __Cr___tuple_impl_7e3bd<_Tp0>>,
) -> *mut u8 {
    __Cr___tuple_leaf_ee905::<2, u8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_u8_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_5cb4b<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u32, u32, __Cr___tuple_impl_30c29<_Tp0>>,
) -> *mut u32 {
    __Cr___tuple_leaf_ee905::<2, u32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_u32_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_24625<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u64, u64, __Cr___tuple_impl_0e255<_Tp0>>,
) -> *mut u64 {
    __Cr___tuple_leaf_ee905::<2, u64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_u64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_f66a3<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, usize, usize, __Cr___tuple_impl_ac491<_Tp0>>,
) -> *mut usize {
    __Cr___tuple_leaf_ee905::<2, usize>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_usize_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_ec613<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, u16, u16, __Cr___tuple_impl_0261f<_Tp0>>,
) -> *mut u16 {
    __Cr___tuple_leaf_ee905::<2, u16>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_u16_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_i8_i8_ref_1086_4a465(__t: *mut tuple_i8_i8_i8) -> *mut i8 {
    __Cr___tuple_leaf_ee905::<2, i8>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_i8_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i8_f64_f64_ref_1086_7886f(__t: *mut tuple_i8_f64_f64) -> *mut f64 {
    __Cr___tuple_leaf_ee905::<2, f64>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_f64_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_590e9<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1adcf<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_185f7<_Tp0: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp0, __Cr___tuple_impl_71311<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_fec45<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_ef43b<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<2, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_c0815<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp2, __Cr___tuple_impl_30883<_Tp0, _Tp2>>,
) -> _Tp2 {
    __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_18ce7<_Tp0: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp3, __Cr___tuple_impl_de887<_Tp0, _Tp3>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_2_ElementOfImplCorpusType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1086_cbc09<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_9d9cf<_Tp0, _Tp2>>,
) -> _Tp2 {
    __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_c9005<_Tp0: Copy, _Tp1: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_0466d<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<2, _Tp1>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_e703f<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1bf51<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_d19f7<_Tp0: Copy, _Tp2: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp3, __Cr___tuple_impl_2515f<_Tp0, _Tp2, _Tp3>>,
) -> _Tp2 {
    __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_vector_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_37f05<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_5e5fd<_Tp0, _Tp0, _Tp2, __Cr___tuple_impl_35c87<_Tp0, _Tp2>>,
) -> _Tp2 {
    __Cr___tuple_leaf_ee905::<2, _Tp2>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_vector_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_e06a1<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<2, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_1438f(__t: *mut tuple_Kind_ref_273b) -> *const u8 {
    __Cr___tuple_leaf_ee905::<2, *const u8>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_Kind_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_TransformKind_i32_ref_1086_79021(__t: *mut tuple_Kind_TransformKind_i32) -> *mut i32 {
    __Cr___tuple_leaf_ee905::<2, i32>::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_i32_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_6a7c5<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1adcf<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<3, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_64bc9<_Tp0: Copy, _Tp2: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp2, __Cr___tuple_impl_30883<_Tp0, _Tp2>>,
) -> _Tp2 {
    __Cr___tuple_leaf_ee905::<3, _Tp2>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_CopyableAny_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_cebdb<_Tp0: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp3, __Cr___tuple_impl_de887<_Tp0, _Tp3>>,
) -> _Tp3 {
    __Cr___tuple_leaf_ee905::<3, _Tp3>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_29715<_Tp0: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp0, _Tp0, __Cr___tuple_impl_1bf51<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<3, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_9ce53<_Tp0: Copy, _Tp2: Copy, _Tp3: Copy>(
    __t: *mut __Cr_tuple_78ba7<_Tp0, _Tp0, _Tp2, _Tp3, __Cr___tuple_impl_2515f<_Tp0, _Tp2, _Tp3>>,
) -> _Tp3 {
    __Cr___tuple_leaf_ee905::<3, _Tp3>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_bool_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_2212f<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<3, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_eaefb(__t: *mut tuple_Kind_ref_273b) -> *const u8 {
    __Cr___tuple_leaf_ee905::<3, *const u8>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_Kind_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_022f3<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<4, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_4_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_5b9e9<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<5, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_5_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_4b98f<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<6, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_6_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_81b4d<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<7, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_7_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_f83fd<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<8, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_8_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1086_fc0fd<_Tp0: Copy>(
    __t: *mut __Cr_tuple_6bd31<_Tp0, __Cr___tuple_impl_bb629<_Tp0>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<9, _Tp0>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_9_u8_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1094_d3529<_Tp0: Copy>(__t: *const __Cr_tuple_39ed7<_Tp0>) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(&raw const (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_T_1094_2d401<_Tp0: Copy>(__t: *const __Cr_tuple_39ed7<_Tp0>) -> *const _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_31685(&raw const (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_DeoptimizeReason_ref_ref_1094_c1351<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_832eb<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(&raw const (*__t).__base_.base___tuple_leaf_0_i32_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Float64_ref_DeoptimizeReason_ref_ref_1094_18b8d<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_ae201<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_Float64_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_09ef7<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_97817<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_HeapObjectRef_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_23957<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_c8965<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_InternalizedStringRef_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_79915<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_f8c19<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_AssertCondition_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_1cadf<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_1e567<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_AssertCondition_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_1b483<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_ee953<_Tp0, _Tp1>>,
) -> _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_CheckType_ref_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_a25eb(__t: *const tuple_i32_ref_783d) -> *mut i32 {
    __Cr___tuple_leaf_ee905::<0, *mut i32>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_i32_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_MaybeAssignedFlag_ref_ref_1094_727c7(
    __t: *const tuple_i32_ref_MaybeAssignedFlag_ref,
) -> *mut i32 {
    __Cr___tuple_leaf_ee905::<0, *mut i32>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_i32_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_bb115<const _Ip: usize>(__t: *const tuple_e09b) -> *const integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get_const(
        &raw const (*__t).__base_ as *const __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[inline]
pub unsafe fn get_tuple_integral_constant_Operand_0_ref_1094(
    __t: *const __Cr_tuple_3e009,
) -> *const integral_constant<i32> {
    __tuple_leaf_0_integral_constant_Operand_0_1::get_const(
        &raw const (*__t).__base_ as *const __tuple_leaf_0_integral_constant_Operand_0_1,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_07d33<const _Ip: usize>(__t: *const tuple_ab11) -> *const integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get_const(
        &raw const (*__t).__base_ as *const __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_tuple_b53e_ref_1094<const _Ip: usize>(__t: *const tuple_b53e) -> *const integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get_const(
        &raw const (*__t).__base_ as *const __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_c6459<const _Ip: usize>(__t: *const tuple_c3a7) -> *const integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get_const(
        &raw const (*__t).__base_ as *const __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_41827<const _Ip: usize>(__t: *const tuple_1b0e) -> *const integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get_const(
        &raw const (*__t).__base_ as *const __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_tuple_8601_ref_1094<const _Ip: usize>(__t: *const tuple_8601) -> *const integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get_const(
        &raw const (*__t).__base_ as *const __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_tuple_a53f_ref_1094<const _Ip: usize>(__t: *const tuple_a53f) -> *const integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get_const(
        &raw const (*__t).__base_ as *const __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_dca39<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_5e5fd<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; N]> {
    __Cr___tuple_leaf_ee905::<0, impl__FormattedStringPart_53111<[i8; N]>>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_0_FormattedStringPart_i8_array_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_6786f<const N: usize>(
    __t: *const __Cr_tuple_273e7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; N]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; N]> {
    __Cr___tuple_leaf_ee905::<0, impl__FormattedStringPart_53111<[i8; N]>>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_0_FormattedStringPart_i8_array_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_9bc3d<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_78ba7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; N]> {
    __Cr___tuple_leaf_ee905::<0, impl__FormattedStringPart_53111<[i8; N]>>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_0_FormattedStringPart_i8_array_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_c430f<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; N]> {
    __Cr___tuple_leaf_ee905::<0, impl__FormattedStringPart_53111<[i8; N]>>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_0_FormattedStringPart_i8_array_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_i32_ref_1094_7adef(__t: *const tuple_Kind_i32) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1094_b5deb(
    __t: *const tuple_UntaggedKind_InputAssumptions,
) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_UntaggedKind_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_Kind_ref_1094_82bab<_Tp0: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, u8, __Cr___tuple_impl_71bcb<_Tp0>>,
) -> *const _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_FloatRepresentation_ref_1094_8a647(
    __t: *const tuple_Kind_FloatRepresentation,
) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1094_2e8b7(
    __t: *const tuple_Kind_LazyDeoptOnThrow,
) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_d1ff1(
    __t: *const tuple_Kind_TransformKind_i32,
) -> *const LoadOp_Kind {
    __Cr___tuple_leaf_ee905::<0, LoadOp_Kind>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_0_Kind_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_WordRepresentation_ref_1094_da9d5(
    __t: *const tuple_Kind_WordRepresentation,
) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_u8_ref_1094_cc069(__t: *const tuple_Kind_u8) -> *const u8 {
    __Cr___tuple_leaf_ee905::<0, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_0_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Register_ref_NodeType_ref_ref_1094_187d1(
    __t: *const tuple_Register_ref_NodeType_ref,
) -> *mut crate::src::interpreter::bytecode_register::Register {
    __Cr___tuple_leaf_ee905::<0, *mut crate::src::interpreter::bytecode_register::Register>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_0_Register_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_DeoptimizeReason_ref_ref_1094_c13e7<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_832eb<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_DeoptimizeReason_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_Float64_ref_DeoptimizeReason_ref_ref_1094_fa717<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_ae201<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_DeoptimizeReason_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_d1a93<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_97817<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_DeoptimizeReason_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_5a4f3<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_c8965<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_DeoptimizeReason_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_28947<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_f8c19<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_AbortReason_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_65a4b<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_1e567<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_DeoptimizeReason_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_61529<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_ee953<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<1, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_InstanceType_ref_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_208cb(__t: *const tuple_i32_ref_783d) -> *mut NodeType {
    __Cr___tuple_leaf_ee905::<1, *mut u32>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_NodeType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_i32_ref_MaybeAssignedFlag_ref_ref_1094_44513(
    __t: *const tuple_i32_ref_MaybeAssignedFlag_ref,
) -> *mut MaybeAssignedFlag {
    __Cr___tuple_leaf_ee905::<1, *mut u8>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_MaybeAssignedFlag_ref_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_4275f<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_5e5fd<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_e418b<usize> {
    __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_FormattedStringPart_usize_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_e9e3d<const N: usize>(
    __t: *const __Cr_tuple_273e7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_ca119<impl__FormattedStringPart_53111<[i8; N]>>,
    >,
) -> *const impl__FormattedStringPart_e418b<usize> {
    __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_FormattedStringPart_usize_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_ed94f<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_78ba7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_e418b<usize> {
    __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_FormattedStringPart_usize_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_f90a9<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_e418b<usize> {
    __tuple_leaf_1_FormattedStringPart_usize_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_FormattedStringPart_usize_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_i32_ref_1094_ca7c3(__t: *const tuple_Kind_i32) -> *const i32 {
    __Cr___tuple_leaf_ee905::<1, i32>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_1_i32_0)
}

#[inline]
pub unsafe fn __Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1094_90cd7(
    __t: *const tuple_UntaggedKind_InputAssumptions,
) -> *const u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_InputAssumptions_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_Kind_ref_1094_5c3b7<_Tp0: Copy>(
    __t: *const __Cr_tuple_273e7<_Tp0, u8, __Cr___tuple_impl_71bcb<_Tp0>>,
) -> *const u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_1_Kind_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_FloatRepresentation_ref_1094_bbfff(
    __t: *const tuple_Kind_FloatRepresentation,
) -> *const FloatRepresentation {
    __Cr___tuple_leaf_ee905::<1, FloatRepresentation>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_FloatRepresentation_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1094_c7cdb(
    __t: *const tuple_Kind_LazyDeoptOnThrow,
) -> *const StrongAlias<LazyDeoptOnThrowTag, bool> {
    __tuple_leaf_1_LazyDeoptOnThrow_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_LazyDeoptOnThrow_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_bc3b3(
    __t: *const tuple_Kind_TransformKind_i32,
) -> *const u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_TransformKind_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_WordRepresentation_ref_1094_18307(
    __t: *const tuple_Kind_WordRepresentation,
) -> *const WordRepresentation {
    __Cr___tuple_leaf_ee905::<1, WordRepresentation>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_1_WordRepresentation_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_tuple_Kind_u8_ref_1094_ed567(__t: *const tuple_Kind_u8) -> *const u8 {
    __Cr___tuple_leaf_ee905::<1, u8>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_1_u8_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Register_ref_NodeType_ref_ref_1094_6ec47(
    __t: *const tuple_Register_ref_NodeType_ref,
) -> *mut NodeType {
    __Cr___tuple_leaf_ee905::<1, *mut u32>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_1_NodeType_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1094_cfd3b<_Tp0: Copy, _Tp1: Copy>(
    __t: *const __Cr_tuple_5e5fd<_Tp0, _Tp1, _Tp1, __Cr___tuple_impl_ee953<_Tp0, _Tp1>>,
) -> _Tp1 {
    __Cr___tuple_leaf_ee905::<2, _Tp1>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_2_InstanceType_ref_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_c7769(__t: *const tuple_i32_ref_783d) -> *mut PropertyConstness {
    __Cr___tuple_leaf_ee905::<2, *mut i32>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_2_PropertyConstness_ref_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_16303<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_5e5fd<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; M]> {
    __Cr___tuple_leaf_ee905::<2, impl__FormattedStringPart_53111<[i8; M]>>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_2_FormattedStringPart_i8_array_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_b9303<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_78ba7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; M]> {
    __Cr___tuple_leaf_ee905::<2, impl__FormattedStringPart_53111<[i8; M]>>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_2_FormattedStringPart_i8_array_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_0942f<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; M]> {
    __Cr___tuple_leaf_ee905::<2, impl__FormattedStringPart_53111<[i8; M]>>::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_2_FormattedStringPart_i8_array_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_f604d(
    __t: *const tuple_Kind_TransformKind_i32,
) -> *const i32 {
    __Cr___tuple_leaf_ee905::<2, i32>::__Cr_get_const_31685(&raw const (*__t).__base_.base___tuple_leaf_2_i32_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_be16d(__t: *const tuple_i32_ref_783d) -> *mut PropertyKey {
    __Cr___tuple_leaf_ee905::<3, *mut PropertyKey>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_3_PropertyKey_ref_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_08c67<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_78ba7<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        __Cr___tuple_impl_643c1<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_e418b<usize> {
    __tuple_leaf_3_FormattedStringPart_usize_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_3_FormattedStringPart_usize_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_d4755<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_e418b<usize> {
    __tuple_leaf_3_FormattedStringPart_usize_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_3_FormattedStringPart_usize_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_81291(__t: *const tuple_i32_ref_783d) -> *mut IsArrayLength {
    __Cr___tuple_leaf_ee905::<4, *mut i32>::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_4_IsArrayLength_ref_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_513bd<const N: usize, const M: usize>(
    __t: *const __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; N]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; N]>, impl__FormattedStringPart_53111<[i8; M]>>,
    >,
) -> *const impl__FormattedStringPart_53111<[i8; 2]> {
    __tuple_leaf_4_FormattedStringPart_i8_array_0::__Cr_get_const_31685(
        &raw const (*__t).__base_.base___tuple_leaf_4_FormattedStringPart_i8_array_0,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1094_78d25(__t: *const tuple_i32_ref_783d) -> *mut OptionalRef<MapRef> {
    __tuple_leaf_5_OptionalMapRef_ref_0::__Cr_get_const_30ba3(
        &raw const (*__t).__base_.base___tuple_leaf_5_OptionalMapRef_ref_0,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1102_8b057<T: Copy>(__t: *mut __Cr_tuple_39ed7<*mut T>) -> *mut T {
    __Cr___tuple_leaf_ee905::<0, *mut T>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn __Cr_get_T_1102_891b9<_Tp0: Copy>(__t: *mut __Cr_tuple_39ed7<_Tp0>) -> *mut _Tp0 {
    __Cr___tuple_leaf_ee905::<0, _Tp0>::__Cr_get_de6a9(&raw mut (*__t).__base_.base)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_bool_ref_V_Map_ref_ref_1102_792a3(__t: *mut tuple_bool_ref_V_Map_ref) -> *mut bool {
    __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_bool_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1102_74af9(__t: *mut tuple_bool_ref_d44d) -> *mut bool {
    __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_bool_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_bool_ref_V_Word32_ref_ref_1102_a2bf9(__t: *mut tuple_bool_ref_V_Word32_ref) -> *mut bool {
    __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_bool_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_bool_ref_V_Word64_ref_ref_1102_07217(__t: *mut tuple_bool_ref_V_Word64_ref) -> *mut bool {
    __Cr___tuple_leaf_ee905::<0, *mut bool>::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_bool_ref_0)
}

#[inline]
pub unsafe fn __Cr_get_T_1102_dd971<const _Ip: usize>(__t: *mut tuple_e09b) -> *mut integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get(
        &raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[inline]
pub unsafe fn get_tuple_integral_constant_Operand_0_ref_1102(
    __t: *mut __Cr_tuple_3e009,
) -> *mut integral_constant<i32> {
    __tuple_leaf_0_integral_constant_Operand_0_1::get(
        &raw mut (*__t).__base_ as *mut __tuple_leaf_0_integral_constant_Operand_0_1,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1102_ad05f<const _Ip: usize>(__t: *mut tuple_ab11) -> *mut integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get(
        &raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_tuple_b53e_ref_1102<const _Ip: usize>(__t: *mut tuple_b53e) -> *mut integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get(
        &raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1102_e6fe9<const _Ip: usize>(__t: *mut tuple_c3a7) -> *mut integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get(
        &raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[inline]
pub unsafe fn __Cr_get_T_1102_fc43b<const _Ip: usize>(__t: *mut tuple_1b0e) -> *mut integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get(
        &raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_tuple_8601_ref_1102<const _Ip: usize>(__t: *mut tuple_8601) -> *mut integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get(
        &raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_tuple_a53f_ref_1102<const _Ip: usize>(__t: *mut tuple_a53f) -> *mut integral_constant<i32> {
    __Cr___tuple_leaf_94a47::<_Ip, integral_constant<i32>>::get(
        &raw mut (*__t).__base_ as *mut __Cr___tuple_leaf_94a47<_Ip, integral_constant<i32>>,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_bool_ref_V_Map_ref_ref_1102_29265(__t: *mut tuple_bool_ref_V_Map_ref) -> *mut V<Map> {
    __tuple_leaf_1_V_Map_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_V_Map_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1102_7cdc3(__t: *mut tuple_bool_ref_d44d) -> *mut V<Object> {
    __tuple_leaf_1_V_Object_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_V_Object_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_bool_ref_V_Word32_ref_ref_1102_d8f21(
    __t: *mut tuple_bool_ref_V_Word32_ref,
) -> *mut V<WordWithBits<32>> {
    __tuple_leaf_1_V_Word32_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_V_Word32_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_tuple_bool_ref_V_Word64_ref_ref_1102_c1bcb(
    __t: *mut tuple_bool_ref_V_Word64_ref,
) -> *mut V<WordWithBits<64>> {
    __tuple_leaf_1_V_Word64_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_V_Word64_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1102_483ed(__t: *mut tuple_bool_ref_d44d) -> *mut V<WordWithBits<32>> {
    __tuple_leaf_2_V_Word32_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_V_Word32_ref_0)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_get_T_1102_075cf(__t: *mut tuple_bool_ref_d44d) -> *mut V<WordWithBits<32>> {
    __tuple_leaf_3_V_Word32_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_3_V_Word32_ref_0)
}

// tie

#[inline]
pub unsafe fn tie_FindInfo_e5b3(__t: *mut FindInfo, __t_2: *mut NonIterableBitMask_u32_16) -> tuple_FindInfo_ref_e4d3 {
    tuple_FindInfo_ref_e4d3::new__And_0_FindInfo_ref(__t, __t_2)
}

#[inline]
pub unsafe fn __Cr_tie_CopyableAny_ref_CopyableAny_ref_CopyableAny_ref_c5187<T: Copy>(
    __t: T,
    __t_2: T,
    __t_3: T,
    __t_4: T,
) -> __Cr_tuple_78ba7<T, T, T, T, __Cr___tuple_impl_1adcf<T>> {
    __Cr_tuple_78ba7::<T, T, T, T, __Cr___tuple_impl_1adcf<T>>::new_CopyableAny_ref(__t, __t_2, __t_3, __t_4)
}

#[inline]
pub unsafe fn __Cr_tie_CopyableAny_ref_CopyableAny_ref_CopyableAny_ref_d36b5<T: Copy>(
    __t: T,
    __t_2: T,
    __t_3: T,
) -> __Cr_tuple_5e5fd<T, T, T, __Cr___tuple_impl_71311<T>> {
    __Cr_tuple_5e5fd::<T, T, T, __Cr___tuple_impl_71311<T>>::new_CopyableAny_ref(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn tie_CopyableAny_ref_CopyableAny_ref_1142<T: Copy>(
    __t: T,
    __t_2: T,
) -> __Cr_tuple_273e7<T, T, __Cr___tuple_impl_373bb<T>> {
    __Cr_tuple_273e7::<T, T, __Cr___tuple_impl_373bb<T>>::new_CopyableAny_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_ElementOfImplCorpusType_ref_CopyableAny_ref_Cop<T: Copy, U: Copy>(
    __t: T,
    __t_2: U,
    __t_3: U,
) -> __Cr_tuple_5e5fd<T, U, U, __Cr___tuple_impl_ef43b<T, U>> {
    __Cr_tuple_5e5fd::<T, U, U, __Cr___tuple_impl_ef43b<T, U>>::new_ElementOfImplCorpusType_ref_CopyableAny_ref_Cop(
        __t, __t_2, __t_3,
    )
}

#[inline]
pub unsafe fn tie_ElementOfImplCorpusType_ref_CopyableAny_ref_114<T: Copy, U: Copy>(
    __t: T,
    __t_2: U,
) -> __Cr_tuple_273e7<T, U, __Cr___tuple_impl_aa877<T, U>> {
    __Cr_tuple_273e7::<T, U, __Cr___tuple_impl_aa877<T, U>>::new_ElementOfImplCorpusType_ref_CopyableAny_ref_596(
        __t, __t_2,
    )
}

#[inline]
pub unsafe fn __Cr_tie_ElementOfImplCorpusType_ref_ElementOfImplCorpus_92253<T: Copy, U: Copy>(
    __t: T,
    __t_2: T,
    __t_3: U,
    __t_4: U,
) -> __Cr_tuple_78ba7<T, T, U, U, __Cr___tuple_impl_30883<T, U>> {
    __Cr_tuple_78ba7::<T, T, U, U, __Cr___tuple_impl_30883<T, U>>::__Cr_new_ElementOfImplCorpusType_ref_ElementOfImplCorpus_22def(__t, __t_2, __t_3, __t_4)
}

#[inline]
pub unsafe fn __Cr_tie_ElementOfImplCorpusType_ref_ElementOfImplCorpus_549e5<T: Copy, U: Copy>(
    __t: T,
    __t_2: T,
    __t_3: T,
    __t_4: U,
) -> __Cr_tuple_78ba7<T, T, T, U, __Cr___tuple_impl_de887<T, U>> {
    __Cr_tuple_78ba7::<T, T, T, U, __Cr___tuple_impl_de887<T, U>>::__Cr_new_ElementOfImplCorpusType_ref_ElementOfImplCorpus_b5745(__t, __t_2, __t_3, __t_4)
}

#[inline]
pub unsafe fn __Cr_tie_ElementOfImplCorpusType_ref_ElementOfImplCorpus_23709<T: Copy, U: Copy>(
    __t: T,
    __t_2: T,
    __t_3: U,
) -> __Cr_tuple_5e5fd<T, T, U, __Cr___tuple_impl_9d9cf<T, U>> {
    __Cr_tuple_5e5fd::<T, T, U, __Cr___tuple_impl_9d9cf<T, U>>::new_ElementOfImplCorpusType_ref_ElementOfImplCorpus(
        __t, __t_2, __t_3,
    )
}

#[inline]
pub unsafe fn tie_ElementOfImplCorpusType_ref_u8_ref_1142<T: Copy, U: Copy>(
    __t: T,
    __t_2: U,
) -> __Cr_tuple_273e7<T, U, __Cr___tuple_impl_236c9<T, U>> {
    __Cr_tuple_273e7::<T, U, __Cr___tuple_impl_236c9<T, U>>::new_ElementOfImplCorpusType_ref_u8_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn tie<T: Copy>(__t: T) -> __Cr_tuple_39ed7<T> { __Cr_tuple_39ed7::<T>::__Cr_new_T_596_c27a1(__t) }

#[inline]
pub unsafe fn tie_ASTNode_ref<T: Copy, U: Copy>(
    __t: T,
    __t_2: U,
    __t_3: U,
) -> __Cr_tuple_5e5fd<T, U, U, __Cr___tuple_impl_0466d<T, U>> {
    __Cr_tuple_5e5fd::<T, U, U, __Cr___tuple_impl_0466d<T, U>>::new_ASTNode_ref(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn tie_i32_ref_i32_ref_i32_ref_i32_ref_1142<T: Copy>(
    __t: T,
    __t_2: T,
    __t_3: T,
    __t_4: T,
) -> __Cr_tuple_78ba7<T, T, T, T, __Cr___tuple_impl_1bf51<T>> {
    __Cr_tuple_78ba7::<T, T, T, T, __Cr___tuple_impl_1bf51<T>>::new_i32_ref_i32_ref_i32_ref_i32_ref_596(
        __t, __t_2, __t_3, __t_4,
    )
}

#[inline]
pub unsafe fn tie_i32_ref_i32_ref_vector_u8_ref_bool_ref_1142<T: Copy, U: Copy, V: Copy>(
    __t: T,
    __t_2: T,
    __t_3: U,
    __t_4: V,
) -> __Cr_tuple_78ba7<T, T, U, V, __Cr___tuple_impl_2515f<T, U, V>> {
    __Cr_tuple_78ba7::<T, T, U, V, __Cr___tuple_impl_2515f<T, U, V>>::new_i32_ref_i32_ref_vector_u8_ref_bool_ref_596(
        __t, __t_2, __t_3, __t_4,
    )
}

#[inline]
pub unsafe fn tie_i32_ref_i32_ref_vector_u8_ref_1142<T: Copy, U: Copy>(
    __t: T,
    __t_2: T,
    __t_3: U,
) -> __Cr_tuple_5e5fd<T, T, U, __Cr___tuple_impl_35c87<T, U>> {
    __Cr_tuple_5e5fd::<T, T, U, __Cr___tuple_impl_35c87<T, U>>::new_i32_ref_i32_ref_vector_u8_ref_596(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn tie_list_i32_ref<T: Copy>(__t: T, __t_2: T) -> __Cr_tuple_273e7<T, T, __Cr___tuple_impl_f4d9d<T>> {
    __Cr_tuple_273e7::<T, T, __Cr___tuple_impl_f4d9d<T>>::new_list_i32_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_string_ref_CopyableAny_ref_1142<T: Copy, U: Copy>(
    __t: T,
    __t_2: U,
) -> __Cr_tuple_273e7<T, U, __Cr___tuple_impl_15775<T, U>> {
    __Cr_tuple_273e7::<T, U, __Cr___tuple_impl_15775<T, U>>::new_string_ref_CopyableAny_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn tie_string_ref_string_ref_1142<T: Copy>(
    __t: T,
    __t_2: T,
) -> __Cr_tuple_273e7<T, T, __Cr___tuple_impl_de653<T>> {
    __Cr_tuple_273e7::<T, T, __Cr___tuple_impl_de653<T>>::new_string_ref_string_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn tie_vector_i32_ref<T: Copy, U: Copy>(
    __t: T,
    __t_2: U,
) -> __Cr_tuple_273e7<T, U, __Cr___tuple_impl_509b5<T, U>> {
    __Cr_tuple_273e7::<T, U, __Cr___tuple_impl_509b5<T, U>>::new_vector_i32_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_u8_ref_ElementOfImplCorpusType_ref_1142<T: Copy, U: Copy>(
    __t: T,
    __t_2: U,
) -> __Cr_tuple_273e7<T, U, __Cr___tuple_impl_27517<T, U>> {
    __Cr_tuple_273e7::<T, U, __Cr___tuple_impl_27517<T, U>>::new_u8_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_u8_ref_u8_ref_u8_ref_u8_ref_u8_ref_u8_ref_u8_re<T: Copy>(
    __t: T,
    __t_2: T,
    __t_3: T,
    __t_4: T,
    __t_5: T,
    __t_6: T,
    __t_7: T,
    __t_8: T,
    __t_9: T,
    __t_10: T,
    __t_11: T,
    __t_12: T,
    __t_13: T,
    __t_14: T,
    __t_15: T,
    __t_16: T,
) -> __Cr_tuple_6bd31<T, __Cr___tuple_impl_bb629<T>> {
    __Cr_tuple_6bd31::<T, __Cr___tuple_impl_bb629<T>>::new(
        __t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8, __t_9, __t_10, __t_11, __t_12, __t_13, __t_14, __t_15,
        __t_16,
    )
}

#[inline]
pub unsafe fn tie_usize_ref___ignore_type_ref_1142(
    __t: *mut usize,
    __t_2: *const __ignore_type,
) -> tuple_usize_ref___ignore_type_ref {
    tuple_usize_ref___ignore_type_ref::new_usize_ref___ignore_type_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn tie_usize_ref_usize_ref_1142(__t: *mut usize, __t_2: *mut usize) -> tuple_usize_ref_usize_ref {
    tuple_usize_ref_usize_ref::new_usize_ref_usize_ref_596(__t, __t_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_i8_array_ref_Builtin_ref_i32_ref_1148<const N: usize>(
    __t: *const [i8; N],
    __t_2: Builtin,
    __t_3: i32,
) -> tuple_const_i8_ptr_Builtin_i32 {
    tuple_const_i8_ptr_Builtin_i32::new_i8_array_ref_Builtin_ref_i32_ref_617::<N>(__t, __t_2, __t_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_tuple_i8_array_ref_i8_array_ref_Handle_Smi_ref_1148<const N: usize, const M: usize>(
    __t: *const [i8; N],
    __t_2: *const [i8; M],
    __t_3: Handle<Smi>,
) -> tuple_const_i8_ptr_ac48 {
    tuple_const_i8_ptr_ac48::new_i8_array_ref_i8_array_ref_Handle_Smi_ref_617::<N, M>(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn make_tuple_i8_array_ref_1148<const N: usize>(__t: *const [i8; N]) -> __Cr_tuple_39ed7<*const i8> {
    __Cr_tuple_39ed7::<*const i8>::__Cr_new_T_596_c27a1(__t as *const i8)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_tuple_i8_array_ref_i32_ref_1148<const N: usize>(
    __t: *const [i8; N],
    __t_2: i32,
) -> tuple_const_i8_ptr_i32 {
    tuple_const_i8_ptr_i32::new_i8_array_ref::<N>(__t, __t_2)
}

#[inline]
pub unsafe fn __Cr_make_tuple_T_1148_b019b<T: Copy>(__t: T) -> __Cr_tuple_39ed7<T> {
    __Cr_tuple_39ed7::<T>::__Cr_new_T_596_c27a1(__t)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_tuple_i32_ref(__t: i32, __t_2: u32, __t_3: u32) -> tuple_i32_u32_u32 {
    tuple_i32_u32_u32::new_i32_ref_u32_ref_u32_ref_617(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn __Cr_make_tuple_T_1148_7d1d1<T: Copy>(__t: T) -> __Cr_tuple_39ed7<T> {
    __Cr_tuple_39ed7::<T>::__Cr_new_T_617_7c417(__t)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_make_tuple_T_1148_2ec47<T: Copy>(
    ret: *mut __Cr_tuple_39ed7<ParamGenerator<T>>,
    __t: *mut ParamGenerator<T>,
) {
    *ret = __Cr_tuple_39ed7::<ParamGenerator<T>>::__Cr_new_T_617_43ef3(__t);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_u32_ref_u32_ref_Label_ptr_ref_1148(
    __t: u32,
    __t_2: u32,
    __t_3: *mut Label,
) -> tuple_u32_u32_Label_ptr {
    tuple_u32_u32_Label_ptr::new_u32_ref_u32_ref_Label_ptr_ref_617(__t, __t_2, __t_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_u32_ref_Label_ptr_ref_1148(__t: u32, __t_2: *mut Label) -> tuple_u32_Label_ptr {
    tuple_u32_Label_ptr::new_u32_ref(__t, __t_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_u16_ref_u16_ref_u16_ref_Label_ptr_ref_1148(
    __t: u16,
    __t_2: u16,
    __t_3: u16,
    __t_4: *mut Label,
) -> tuple_u16_u16_u16_Label_ptr {
    tuple_u16_u16_u16_Label_ptr::new_u16_ref(__t, __t_2, __t_3, __t_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_u16_ref_u16_ref_Label_ptr_ref_1148(
    __t: u16,
    __t_2: u16,
    __t_3: *mut Label,
) -> tuple_u16_u16_Label_ptr {
    tuple_u16_u16_Label_ptr::new_u16_ref(__t, __t_2, __t_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_u16_ref_Label_ptr_ref_1148(__t: u16, __t_2: *mut Label) -> tuple_u16_Label_ptr {
    tuple_u16_Label_ptr::new_u16_ref(__t, __t_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_Node_ptr_ref_FieldInfo_ref_FieldInfo_ref_1148(
    __t: *mut Node,
    __t_2: CsaLoadElimination_FieldInfo,
    __t_3: CsaLoadElimination_FieldInfo,
) -> tuple_Node_ptr_FieldInfo_FieldInfo {
    tuple_Node_ptr_FieldInfo_FieldInfo::new_Node_ptr_ref_FieldInfo_ref_FieldInfo_ref_617(__t, __t_2, __t_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_Node_ptr_ref_FieldOrElementValue_ref_FieldOrEle(
    __t: *mut Node,
    __t_2: WasmLoadElimination_FieldOrElementValue,
    __t_3: WasmLoadElimination_FieldOrElementValue,
) -> tuple_Node_ptr_ba64 {
    tuple_Node_ptr_ba64::new_Node_ptr_ref_FieldOrElementValue_ref_FieldOrEle(__t, __t_2, __t_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_Variable_ref(
    __t: Variable,
    __t_2: *mut Node,
    __t_3: *mut Node,
) -> tuple_Variable_Node_ptr_Node_ptr {
    tuple_Variable_Node_ptr_Node_ptr::new_Variable_ref(__t, __t_2, __t_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_DeoptFrame_ptr_ref(
    __t: *mut DeoptFrame,
    __t_2: crate::src::interpreter::bytecode_register::Register,
    __t_3: i32,
) -> tuple_DeoptFrame_ptr_Register_i32 {
    tuple_DeoptFrame_ptr_Register_i32::new_DeoptFrame_ptr_ref(__t, __t_2, __t_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn make_tuple_StandardCharacterSet_ref(
    __t: StandardCharacterSet,
    __t_2: *mut Label,
) -> tuple_StandardCharacterSet_Label_ptr {
    tuple_StandardCharacterSet_Label_ptr::new_StandardCharacterSet_ref(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple() -> __Cr_tuple_ae173 { rt::zeroed!(__Cr_tuple_ae173) }

#[inline]
pub unsafe fn __Cr_forward_as_tuple_T_1154_3845f<_Tp0: Copy>(__t: _Tp0) -> __Cr_tuple_39ed7<_Tp0> {
    __Cr_tuple_39ed7::<_Tp0>::__Cr_new_T_596_c27a1(__t)
}

#[inline]
pub unsafe fn __Cr_forward_as_tuple_T_1154_70407<T: Copy>(__t: T) -> __Cr_tuple_39ed7<T> {
    __Cr_tuple_39ed7::<T>::__Cr_new_T_617_7c417(__t)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn forward_as_tuple_bool_ref_V_Map_ref_1154(__t: *mut bool, __t_2: *mut V<Map>) -> tuple_bool_ref_V_Map_ref {
    tuple_bool_ref_V_Map_ref::__Cr_new_bool_ref_V_Map_ref_617_53d29(__t, __t_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn forward_as_tuple_bool_ref_V_Object_ref_V_Word32_ref_V_Word32_ref(
    __t: *mut bool,
    __t_2: *mut V<Object>,
    __t_3: *mut V<WordWithBits<32>>,
    __t_4: *mut V<WordWithBits<32>>,
) -> tuple_bool_ref_d44d {
    tuple_bool_ref_d44d::__Cr_new_bool_ref_V_Object_ref_V_Word32_ref_V_Word32_ref_157c7(__t, __t_2, __t_3, __t_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn forward_as_tuple_bool_ref_V_Word32_ref_1154(
    __t: *mut bool,
    __t_2: *mut V<WordWithBits<32>>,
) -> tuple_bool_ref_V_Word32_ref {
    tuple_bool_ref_V_Word32_ref::__Cr_new_bool_ref_V_Word32_ref_617_8ff6f(__t, __t_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn forward_as_tuple_bool_ref_V_Word64_ref_1154(
    __t: *mut bool,
    __t_2: *mut V<WordWithBits<64>>,
) -> tuple_bool_ref_V_Word64_ref {
    tuple_bool_ref_V_Word64_ref::__Cr_new_bool_ref_V_Word64_ref_617_6ba01(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple_i32_ref_DeoptimizeReason_ref_1154<_Tp0: Copy, _Tp1: Copy>(
    __t: _Tp0,
    __t_2: _Tp1,
) -> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_832eb<_Tp0, _Tp1>> {
    __Cr_tuple_273e7::<_Tp0, _Tp1, __Cr___tuple_impl_832eb<_Tp0, _Tp1>>::new_i32_ref(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple_Float64_ref<_Tp0: Copy, _Tp1: Copy>(
    __t: _Tp0,
    __t_2: _Tp1,
) -> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_ae201<_Tp0, _Tp1>> {
    __Cr_tuple_273e7::<_Tp0, _Tp1, __Cr___tuple_impl_ae201<_Tp0, _Tp1>>::new_Float64_ref(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple_HeapObjectRef_ref<_Tp0: Copy, _Tp1: Copy>(
    __t: _Tp0,
    __t_2: _Tp1,
) -> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_97817<_Tp0, _Tp1>> {
    __Cr_tuple_273e7::<_Tp0, _Tp1, __Cr___tuple_impl_97817<_Tp0, _Tp1>>::new_HeapObjectRef_ref(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple_InternalizedStringRef_ref<_Tp0: Copy, _Tp1: Copy>(
    __t: _Tp0,
    __t_2: _Tp1,
) -> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_c8965<_Tp0, _Tp1>> {
    __Cr_tuple_273e7::<_Tp0, _Tp1, __Cr___tuple_impl_c8965<_Tp0, _Tp1>>::new_InternalizedStringRef_ref(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple_AssertCondition_ref<_Tp0: Copy, _Tp1: Copy>(
    __t: _Tp0,
    __t_2: _Tp1,
) -> __Cr_tuple_273e7<_Tp0, _Tp1, __Cr___tuple_impl_1e567<_Tp0, _Tp1>> {
    __Cr_tuple_273e7::<_Tp0, _Tp1, __Cr___tuple_impl_1e567<_Tp0, _Tp1>>::new_AssertCondition_ref(__t, __t_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn forward_as_tuple_i32_ref_NodeType_ref_PropertyConstness_ref_Prop(
    __t: *mut i32,
    __t_2: *mut NodeType,
    __t_3: *mut PropertyConstness,
    __t_4: *mut PropertyKey,
    __t_5: *mut IsArrayLength,
    __t_6: *mut OptionalRef<MapRef>,
) -> tuple_i32_ref_783d {
    tuple_i32_ref_783d::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_dc5ed(
    __x: *const __Cr_tuple_39ed7<u8>,
    __y: *const __Cr_tuple_39ed7<*mut u8>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_98447(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_0fe1b(__x: *const __Cr_tuple_39ed7<u8>, __y: *const __Cr_tuple_39ed7<u8>) -> bool {
    __Cr___tuple_compare_equal_T_T_291_6bb1d(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_2de97(
    __x: *const __Cr_tuple_39ed7<u8>,
    __y: *const __Cr_tuple_39ed7<*const u8>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_11503(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_49d13(
    __x: *const __Cr_tuple_39ed7<i32>,
    __y: *const __Cr_tuple_39ed7<*mut i32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_f4983(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_bb629(__x: *const __Cr_tuple_39ed7<i32>, __y: *const __Cr_tuple_39ed7<i32>) -> bool {
    __Cr___tuple_compare_equal_T_T_291_1dd1d(__x, __y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_eq_tuple_i32_MaybeAssignedFlag_ref(
    __x: *const tuple_i32_MaybeAssignedFlag,
    __y: *const tuple_i32_ref_MaybeAssignedFlag_ref,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_MaybeAssignedFlag_ref_tuple_i32_ref_M_9777f(__x, __y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_eq_tuple_i32_NodeType_3e5d_ref(
    __x: *const tuple_i32_NodeType_3e5d,
    __y: *const tuple_i32_ref_783d,
) -> bool {
    __Cr___tuple_compare_equal_tuple_i32_NodeType_3e5d_ref_T_291_2b5d5(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_361cb(
    __x: *const __Cr_tuple_39ed7<u32>,
    __y: *const __Cr_tuple_39ed7<*const u32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_6639b(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_e6113(
    __x: *const __Cr_tuple_39ed7<u32>,
    __y: *const __Cr_tuple_39ed7<*mut u32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_cbc99(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_5e769(__x: *const __Cr_tuple_39ed7<u32>, __y: *const __Cr_tuple_39ed7<u32>) -> bool {
    __Cr___tuple_compare_equal_T_T_291_c2859(__x, __y)
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1165_781c5(
    __x: *const __Cr_tuple_39ed7<i32>,
    __y: *const __Cr_tuple_39ed7<*const i32>,
) -> bool {
    __Cr___tuple_compare_equal_T_T_291_43eef(__x, __y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_eq_tuple_HeapObjectRef_DeoptimizeReason_ref(
    __x: *const tuple_HeapObjectRef_DeoptimizeReason,
    __y: *const tuple_a40b,
) -> bool {
    __Cr___tuple_compare_equal_tuple_HeapObjectRef_DeoptimizeReason_ref_T_291_d6975(__x, __y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_eq_tuple_Register_NodeType_ref(
    __x: *const tuple_Register_NodeType,
    __y: *const tuple_Register_ref_NodeType_ref,
) -> bool {
    __Cr___tuple_compare_equal_tuple_Register_NodeType_ref_tuple_Register_ref__c0ee3(__x, __y)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_eq_tuple_AssertCondition_DeoptimizeReason_ref(
    __x: *const tuple_AssertCondition_DeoptimizeReason,
    __y: *const tuple_f41c,
) -> bool {
    __Cr___tuple_compare_equal_tuple_AssertCondition_DeoptimizeReason_ref_T_29_f40ad(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_cat<_Types, _I0, _J0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types, _I0, _J0)>,
}

#[cfg(feature = "v8")]
pub type __tuple_cat_tuple_e956 =
    __tuple_cat<__Cr_tuple_ae173, __integer_sequence_usize, __integer_sequence_usize_0_1_2_3>;

#[cfg(feature = "v8")]
pub type __tuple_cat_tuple_327d =
    __tuple_cat<__Cr_tuple_ae173, __integer_sequence_usize, __integer_sequence_usize_0_1_2>;

pub type __tuple_cat_tuple_401b = __tuple_cat<__Cr_tuple_ae173, __integer_sequence_usize, __integer_sequence_usize_0_1>;

pub type __tuple_cat_tuple_3f92 = __tuple_cat<__Cr_tuple_ae173, __integer_sequence_usize, __integer_sequence_usize_0>;

pub type __tuple_cat_tuple_9631 = __tuple_cat<__Cr_tuple_ae173, __integer_sequence_usize, __integer_sequence_usize>;

#[cfg(feature = "v8")]
pub type __tuple_cat_tuple_bool_ref_aba3 =
    __tuple_cat<__Cr_tuple_39ed7<*mut bool>, __integer_sequence_usize_0, __integer_sequence_usize_0_1_2>;

pub type __tuple_cat_tuple_bool_ref_cf2b =
    __tuple_cat<__Cr_tuple_39ed7<*mut bool>, __integer_sequence_usize_0, __integer_sequence_usize_0_1>;

pub type __tuple_cat_tuple_bool_ref_f3a7 =
    __tuple_cat<__Cr_tuple_39ed7<*mut bool>, __integer_sequence_usize_0, __integer_sequence_usize_0>;

pub type __tuple_cat_tuple_bool_ref_214e =
    __tuple_cat<__Cr_tuple_39ed7<*mut bool>, __integer_sequence_usize_0, __integer_sequence_usize>;

#[cfg(feature = "unittests")]
pub type __tuple_cat_ca23 = __tuple_cat<tuple_c9e4, __integer_sequence_usize_0_1_2_3, __integer_sequence_usize_0>;

#[cfg(feature = "unittests")]
pub type __tuple_cat_c287 = __tuple_cat<tuple_f5dd, __integer_sequence_usize_0_1_2, __integer_sequence_usize_0>;

#[cfg(feature = "unittests")]
pub type __tuple_cat_bd76 = __tuple_cat<tuple_2441, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "unittests")]
pub type __tuple_cat_374d = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_4cfdc,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_519f = __tuple_cat<tuple_0d5c, __integer_sequence_usize_0_1_2, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_3c59 = __tuple_cat<tuple_8fc9, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_651e = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_3099a,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_b4e6 = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_54adb,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_bb5f = __tuple_cat<tuple_5071, __integer_sequence_usize_0_1_2, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_e45a = __tuple_cat<tuple_7b35, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_4713 = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_f4954,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_97f5 = __tuple_cat<tuple_6e04, __integer_sequence_usize_0_1_2_3, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_529c = __tuple_cat<tuple_66ff, __integer_sequence_usize_0_1_2, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_f1d6 = __tuple_cat<tuple_38ce, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_eab5 = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_d2cca,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_7245 = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_fdec2,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_5d6b = __tuple_cat<tuple_eef7, __integer_sequence_usize_0_1_2_3, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_383c = __tuple_cat<tuple_85f6, __integer_sequence_usize_0_1_2, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_1468 = __tuple_cat<tuple_28b0, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_016c = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_f9ccc,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_073c = __tuple_cat<tuple_2a29, __integer_sequence_usize_0_1_2_3, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_2efe = __tuple_cat<tuple_0919, __integer_sequence_usize_0_1_2, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_01c0 = __tuple_cat<tuple_314d, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_15fb = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_6df37,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_a049 = __tuple_cat<tuple_7351, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "v8")]
pub type __tuple_cat_6bdd = __tuple_cat<
    __Cr_tuple_FormattedStringPart_i8_array_ref_a6b4a,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "unittests")]
pub type __tuple_cat_92a9 = __tuple_cat<tuple_3441, __integer_sequence_usize_0_1, __integer_sequence_usize_0>;

#[cfg(feature = "unittests")]
pub type __tuple_cat_4c71 = __tuple_cat<
    __Cr_tuple_39ed7<*const impl__FormattedStringPart_e418b<u32>>,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_f93e = __tuple_cat<
    __Cr_tuple_39ed7<*mut *mut MaglevAssembler>,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0_1_2_3_4_5_6_7_8,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_0b37 = __tuple_cat<
    __Cr_tuple_39ed7<*mut *mut MaglevAssembler>,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0_1_2_3_4_5_6,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_dfff = __tuple_cat<
    __Cr_tuple_39ed7<*mut *mut MaglevAssembler>,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0_1_2_3_4_5,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_4f80 = __tuple_cat<
    __Cr_tuple_39ed7<*mut *mut MaglevAssembler>,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0_1_2_3_4,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_3431 = __tuple_cat<
    __Cr_tuple_39ed7<*mut *mut MaglevAssembler>,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0_1_2_3,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_44c4 = __tuple_cat<
    __Cr_tuple_39ed7<*mut *mut MaglevAssembler>,
    __integer_sequence_usize_0,
    __integer_sequence_usize_0_1_2,
>;

#[cfg(feature = "v8")]
pub type __tuple_cat_a2dd =
    __tuple_cat<__Cr_tuple_39ed7<*mut *mut MaglevAssembler>, __integer_sequence_usize_0, __integer_sequence_usize_0_1>;

#[cfg(feature = "v8")]
pub type __tuple_cat_c69f =
    __tuple_cat<__Cr_tuple_39ed7<*mut *mut MaglevAssembler>, __integer_sequence_usize_0, __integer_sequence_usize_0>;

impl __tuple_cat_tuple_3f92 {
    #[inline]
    pub unsafe fn call<T: Copy>(
        this: *mut Self,
        __t: __Cr_tuple_ae173,
        __t0: *mut __Cr_tuple_39ed7<T>,
    ) -> __Cr_tuple_39ed7<*mut T> {
        __Cr_forward_as_tuple_T_1154_70407::<*mut T>(__Cr_get_T_1102_891b9::<T>(__t0))
    }

    #[inline]
    pub unsafe fn call_tuple_tuple_bool_ref_tuple_ref_1321(
        this: *mut Self,
        __t: __Cr_tuple_ae173,
        __t0: *mut __Cr_tuple_39ed7<bool>,
        __t1: __Cr_tuple_ae173,
    ) -> __Cr_tuple_39ed7<*mut bool> {
        __tuple_cat_tuple_bool_ref_214e::call_tuple_bool_ref_tuple_ref_1312(
            &mut rt::zeroed!(__tuple_cat_tuple_bool_ref_214e),
            __Cr_forward_as_tuple_T_1154_70407::<*mut bool>(__Cr_get_T_1102_891b9::<bool>(__t0)),
            __t1,
        )
    }
}

impl __tuple_cat_tuple_bool_ref_214e {
    #[inline]
    pub unsafe fn call_tuple_bool_ref_tuple_ref_1312(
        this: *mut Self,
        mut __t: __Cr_tuple_39ed7<*mut bool>,
        __t0: __Cr_tuple_ae173,
    ) -> __Cr_tuple_39ed7<*mut bool> {
        __Cr_forward_as_tuple_T_1154_70407::<*mut bool>(__Cr_get_T_1086_dd313::<*mut bool>(&raw mut __t))
    }
}

impl __tuple_cat_tuple_9631 {
    #[inline]
    pub unsafe fn call_tuple_ref<T: Copy>(
        this: *mut Self,
        __t: __Cr_tuple_ae173,
        __t0: __Cr_tuple_ae173,
        __t1: *mut __Cr_tuple_39ed7<T>,
    ) -> __Cr_tuple_39ed7<*mut T> {
        __tuple_cat_tuple_3f92::call::<T>(&mut rt::zeroed!(__tuple_cat_tuple_3f92), forward_as_tuple(), __t1)
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __tuple_cat_select_element_wise_tuple_bool_ref_V_Map_ref_ref(
    __src: *mut tuple_bool_ref_V_Map_ref,
    p2: __integer_sequence_usize_0_1,
) -> tuple_bool_V_Map {
    tuple_bool_V_Map::__Cr_new_bool_ref_V_Map_ref_617_d3af7(
        *__Cr_get_tuple_bool_ref_V_Map_ref_ref_1102_792a3(__src),
        *__Cr_get_tuple_bool_ref_V_Map_ref_ref_1102_29265(__src),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __tuple_cat_select_element_wise___integer_sequence_usize_0_1_2_3(
    __src: *mut tuple_bool_ref_d44d,
    p2: __integer_sequence_usize_0_1_2_3,
) -> tuple_bool_V_Object_V_Word32_V_Word32 {
    tuple_bool_V_Object_V_Word32_V_Word32::__Cr_new_bool_ref_V_Object_ref_V_Word32_ref_V_Word32_ref_0c89d(
        *__Cr_get_T_1102_74af9(__src),
        *__Cr_get_T_1102_7cdc3(__src),
        *__Cr_get_T_1102_483ed(__src),
        *__Cr_get_T_1102_075cf(__src),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __tuple_cat_select_element_wise_tuple_bool_ref_V_Word32_ref_ref(
    __src: *mut tuple_bool_ref_V_Word32_ref,
    p2: __integer_sequence_usize_0_1,
) -> tuple_bool_V_Word32 {
    tuple_bool_V_Word32::__Cr_new_bool_ref_V_Word32_ref_617_48fcf(
        *__Cr_get_tuple_bool_ref_V_Word32_ref_ref_1102_a2bf9(__src),
        *__Cr_get_tuple_bool_ref_V_Word32_ref_ref_1102_d8f21(__src),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __tuple_cat_select_element_wise_tuple_bool_ref_V_Word64_ref_ref(
    __src: *mut tuple_bool_ref_V_Word64_ref,
    p2: __integer_sequence_usize_0_1,
) -> tuple_bool_V_Word64 {
    tuple_bool_V_Word64::__Cr_new_bool_ref_V_Word64_ref_617_bacf5(
        *__Cr_get_tuple_bool_ref_V_Word64_ref_ref_1102_07217(__src),
        *__Cr_get_tuple_bool_ref_V_Word64_ref_ref_1102_c1bcb(__src),
    )
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise<T: Copy>(
    __src: *mut __Cr_tuple_39ed7<*mut T>,
    p2: __integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<T> {
    __Cr_tuple_39ed7::<T>::__Cr_new_T_617_7c417(*__Cr_get_T_1102_8b057::<T>(__src))
}

#[inline]
pub unsafe fn tuple_cat<T: Copy>(__t0: __Cr_tuple_ae173, __tpls: *mut __Cr_tuple_39ed7<T>) -> __Cr_tuple_39ed7<T> {
    __tuple_cat_select_element_wise::<T>(
        &mut __tuple_cat_tuple_9631::call_tuple_ref::<T>(
            &mut rt::zeroed!(__tuple_cat_tuple_9631),
            rt::zeroed!(__Cr_tuple_ae173),
            __t0,
            __tpls,
        ),
        rt::zeroed!(__integer_sequence_usize_0),
    )
}

#[inline]
pub unsafe fn tuple_cat_tuple_bool_ref(
    __t0: *mut __Cr_tuple_39ed7<bool>,
    __tpls: __Cr_tuple_ae173,
) -> __Cr_tuple_39ed7<bool> {
    __tuple_cat_select_element_wise::<bool>(
        &mut __tuple_cat_tuple_3f92::call_tuple_tuple_bool_ref_tuple_ref_1321(
            &mut rt::zeroed!(__tuple_cat_tuple_3f92),
            rt::zeroed!(__Cr_tuple_ae173),
            __t0,
            __tpls,
        ),
        rt::zeroed!(__integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_ace6d<T: Copy>(
    __f: *mut ResolveAll_Lambda<T, __Cr_tuple_ae173>,
    __t: __Cr_tuple_ae173,
    p3: __Cr_integer_sequence_b4991<usize>,
) -> __Cr_tuple_ae173 {
    __Cr___invoke_Lambda_ref_88_9e227::<T>(__f)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_1da3f<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_04bb, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_5436f::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_bf3e7<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_bef9, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_4c519::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_ea801<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_e670, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_15d37::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_2e8b1<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_728f, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_f7de7::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_debe3<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_242c, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_1d469::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_0647b<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_3cdf, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_b11e7::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_cf511<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_c47c, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_37557::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_30de3<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_9a5c, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___invoke_Lambda_ref_T_88_eb8c3::<T>(__f, *__Cr_get_T_1094_2d401::<V<T>>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_V_String__ref_integer_sequence<T: Copy, U: Copy>(
    ret: *mut SmallVector_OpIndex_1,
    __f: *mut AssemblerOpInterface_WasmCallBuiltinThroughJumptable_Lambda<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
    __t: *const __Cr_tuple_39ed7<V<String_>>,
    p3: integer_sequence_usize_0,
) {
    __invoke_Lambda_ref_V_String__ref_88::<T, U>(ret, __f, *__Cr_get_T_1094_2d401::<V<String_>>(__t));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_Handle_FeedbackVector_ref_inte<T: Copy, const N: i32>(
    __f: *mut PushArgumentsForBuiltin_Lambda<T, Handle<FeedbackVector>>,
    __t: *mut __Cr_tuple_39ed7<Handle<FeedbackVector>>,
    p3: integer_sequence_usize_0,
) {
    __invoke_Lambda_ref_Handle_FeedbackVector_ref_88::<T, N>(
        __f,
        *__Cr_get_T_1086_a7505::<Handle<FeedbackVector>>(__t),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_75fa5<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: __Cr_tuple_ae173,
    p3: __Cr_integer_sequence_b4991<usize>,
) -> usize {
    __Cr___invoke_Lambda_ref_88_c978b::<T, N>(__f)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_01b11<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<u8>,
    p3: integer_sequence_usize_0,
) -> usize {
    __Cr___invoke_Lambda_ref_T_88_0596d::<T, N>(__f, __Cr_get_T_1102_891b9::<u8>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_bool_ref_integer_sequence_usiz<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<bool>,
    p3: integer_sequence_usize_0,
) -> usize {
    __invoke_Lambda_ref_bool_ref_88::<T, N>(__f, __Cr_get_T_1102_891b9::<bool>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_ab49d<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<u32>,
    p3: integer_sequence_usize_0,
) -> usize {
    __Cr___invoke_Lambda_ref_T_88_c089d::<T, N>(__f, __Cr_get_T_1102_891b9::<u32>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_e1f85<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<i32>,
    p3: integer_sequence_usize_0,
) -> usize {
    __Cr___invoke_Lambda_ref_T_88_52627::<T, N>(__f, __Cr_get_T_1102_891b9::<i32>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_37521<
    T: Copy,
    const N: usize,
    const M: u16,
>(
    __f: *mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda<T, __Cr_array_b7f31<*mut ValueNode, N>>,
    __t: __Cr_tuple_ae173,
    p3: __Cr_integer_sequence_b4991<usize>,
) -> *mut T {
    __Cr___invoke_Lambda_ref_88_9fefd::<T, N, M>(__f)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_20519<T: Copy, const N: u16>(
    __f: *mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda<T, __Cr_array_92459<*mut ValueNode>>,
    __t: __Cr_tuple_ae173,
    p3: __Cr_integer_sequence_b4991<usize>,
) -> *mut T {
    __Cr___invoke_Lambda_ref_88_e60bd::<T, N>(__f)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_b2887<
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<N, M, K>,
    >,
    __t: *const tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_7af07::<N, M, K, L>(
        __f,
        *__Cr_get_T_1094_bb115::<0>(__t),
        *__Cr_get_T_1094_bb115::<1>(__t),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_9a523<
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<N, M, K>,
    >,
    __t: *const tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_810a5::<N, M, K, L>(
        __f,
        *__Cr_get_T_1094_07d33::<0>(__t),
        *__Cr_get_T_1094_07d33::<1>(__t),
        *__Cr_get_T_1094_07d33::<2>(__t),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_f9b31<const N: u8>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        N,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<N>,
    >,
    __t: *const __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_fc159::<N>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1094(__t),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_3_4_5_2accb<
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<N, M>,
    >,
    __t: *const tuple_c3a7,
    p3: integer_sequence_usize_0_1_2_3_4_5,
) {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_c1f1d::<N, M, K, L>(
        __f,
        *__Cr_get_T_1094_c6459::<0>(__t),
        *__Cr_get_T_1094_c6459::<1>(__t),
        *__Cr_get_T_1094_c6459::<2>(__t),
        *__Cr_get_T_1094_c6459::<3>(__t),
        *__Cr_get_T_1094_c6459::<4>(__t),
        *__Cr_get_T_1094_c6459::<5>(__t),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_3_4_5_821e3<
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<N, M>,
    >,
    __t: *const tuple_1b0e,
    p3: __Cr_integer_sequence_67d9b<usize>,
) {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_bf2eb::<N, M, K, L>(
        __f,
        *__Cr_get_T_1094_41827::<0>(__t),
        *__Cr_get_T_1094_41827::<1>(__t),
        *__Cr_get_T_1094_41827::<2>(__t),
        *__Cr_get_T_1094_41827::<3>(__t),
        *__Cr_get_T_1094_41827::<4>(__t),
        *__Cr_get_T_1094_41827::<5>(__t),
        *__Cr_get_T_1094_41827::<6>(__t),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_7219b<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_i16_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_07b7b::<T, N>(
        __f,
        *__Cr_get_T_1094_bb115::<0>(__t),
        *__Cr_get_T_1094_bb115::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_67be5<
    T: Copy,
    U: Copy,
    const N: u8,
    const M: u8,
>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<U> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_d28f7::<T, U, N, M>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1094(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_c3287<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_i16 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_861f9::<T, N>(
        __f,
        *__Cr_get_T_1094_bb115::<0>(__t),
        *__Cr_get_T_1094_bb115::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_664b3<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u32_u32_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_d5445::<T, N>(
        __f,
        *__Cr_get_T_1094_07d33::<0>(__t),
        *__Cr_get_T_1094_07d33::<1>(__t),
        *__Cr_get_T_1094_07d33::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_a82fb<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u32_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f75cb::<T, N>(
        __f,
        *__Cr_get_T_1094_bb115::<0>(__t),
        *__Cr_get_T_1094_bb115::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_b6767<
    T: Copy,
    const N: u8,
    const M: u8,
>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_61c0d::<T, N, M>(
        __f,
        *__Cr_get_T_1094_bb115::<0>(__t),
        *__Cr_get_T_1094_bb115::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_8270f<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_u32_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_cfd61::<T, N>(
        __f,
        *__Cr_get_T_1094_07d33::<0>(__t),
        *__Cr_get_T_1094_07d33::<1>(__t),
        *__Cr_get_T_1094_07d33::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_fc045<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_u16_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_715c3::<T, N>(
        __f,
        *__Cr_get_T_1094_07d33::<0>(__t),
        *__Cr_get_T_1094_07d33::<1>(__t),
        *__Cr_get_T_1094_07d33::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_dde03<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<*mut Label> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_3c927::<T, N>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1094(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_77655<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_i32_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a53e9::<T, N>(
        __f,
        *__Cr_get_T_1094_07d33::<0>(__t),
        *__Cr_get_T_1094_07d33::<1>(__t),
        *__Cr_get_T_1094_07d33::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_6a28b<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_i16_i32_Label_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_62e7d::<T, N>(
        __f,
        *__Cr_get_T_1094_07d33::<0>(__t),
        *__Cr_get_T_1094_07d33::<1>(__t),
        *__Cr_get_T_1094_07d33::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_bf85_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1000<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_StandardCharacterSet_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_53a19::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_6df8_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1010<T>,
    __t: *mut tuple_c3a7,
    p3: integer_sequence_usize_0_1_2_3_4_5,
) -> tuple_i16_i16_u16_i32_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_9e181::<T>(
        __f,
        *__Cr_get_T_1102_e6fe9::<0>(__t),
        *__Cr_get_T_1102_e6fe9::<1>(__t),
        *__Cr_get_T_1102_e6fe9::<2>(__t),
        *__Cr_get_T_1102_e6fe9::<3>(__t),
        *__Cr_get_T_1102_e6fe9::<4>(__t),
        *__Cr_get_T_1102_e6fe9::<5>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_1b0e_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1023<T>,
    __t: *mut tuple_1b0e,
    p3: __Cr_integer_sequence_67d9b<usize>,
) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8ee43::<T>(
        __f,
        *__Cr_get_T_1102_fc43b::<0>(__t),
        *__Cr_get_T_1102_fc43b::<1>(__t),
        *__Cr_get_T_1102_fc43b::<2>(__t),
        *__Cr_get_T_1102_fc43b::<3>(__t),
        *__Cr_get_T_1102_fc43b::<4>(__t),
        *__Cr_get_T_1102_fc43b::<5>(__t),
        *__Cr_get_T_1102_fc43b::<6>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_c3a7_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1036<T>,
    __t: *mut tuple_c3a7,
    p3: integer_sequence_usize_0_1_2_3_4_5,
) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_9c9ed::<T>(
        __f,
        *__Cr_get_T_1102_e6fe9::<0>(__t),
        *__Cr_get_T_1102_e6fe9::<1>(__t),
        *__Cr_get_T_1102_e6fe9::<2>(__t),
        *__Cr_get_T_1102_e6fe9::<3>(__t),
        *__Cr_get_T_1102_e6fe9::<4>(__t),
        *__Cr_get_T_1102_e6fe9::<5>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_8173_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1049<T>,
    __t: *mut tuple_1b0e,
    p3: __Cr_integer_sequence_67d9b<usize>,
) -> tuple_i16_i16_u16_3bcd {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4c4e5::<T>(
        __f,
        *__Cr_get_T_1102_fc43b::<0>(__t),
        *__Cr_get_T_1102_fc43b::<1>(__t),
        *__Cr_get_T_1102_fc43b::<2>(__t),
        *__Cr_get_T_1102_fc43b::<3>(__t),
        *__Cr_get_T_1102_fc43b::<4>(__t),
        *__Cr_get_T_1102_fc43b::<5>(__t),
        *__Cr_get_T_1102_fc43b::<6>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_eecd_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1066<T>,
    __t: *mut tuple_1b0e,
    p3: __Cr_integer_sequence_67d9b<usize>,
) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4afd9::<T>(
        __f,
        *__Cr_get_T_1102_fc43b::<0>(__t),
        *__Cr_get_T_1102_fc43b::<1>(__t),
        *__Cr_get_T_1102_fc43b::<2>(__t),
        *__Cr_get_T_1102_fc43b::<3>(__t),
        *__Cr_get_T_1102_fc43b::<4>(__t),
        *__Cr_get_T_1102_fc43b::<5>(__t),
        *__Cr_get_T_1102_fc43b::<6>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_a53f_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1086<T>,
    __t: *mut tuple_a53f,
    p3: integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11,
) -> tuple_i16_i16_u32_u32_5949 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_76951::<T>(
        __f,
        *get_tuple_a53f_ref_1102::<0>(__t),
        *get_tuple_a53f_ref_1102::<1>(__t),
        *get_tuple_a53f_ref_1102::<2>(__t),
        *get_tuple_a53f_ref_1102::<3>(__t),
        *get_tuple_a53f_ref_1102::<4>(__t),
        *get_tuple_a53f_ref_1102::<5>(__t),
        *get_tuple_a53f_ref_1102::<6>(__t),
        *get_tuple_a53f_ref_1102::<7>(__t),
        *get_tuple_a53f_ref_1102::<8>(__t),
        *get_tuple_a53f_ref_1102::<9>(__t),
        *get_tuple_a53f_ref_1102::<10>(__t),
        *get_tuple_a53f_ref_1102::<11>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_8601_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_1111<T>,
    __t: *mut tuple_8601,
    p3: integer_sequence_usize_0_1_2_3_4_8db0,
) -> tuple_i16_i16_3642 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_79f5f::<T>(
        __f,
        *get_tuple_8601_ref_1102::<0>(__t),
        *get_tuple_8601_ref_1102::<1>(__t),
        *get_tuple_8601_ref_1102::<2>(__t),
        *get_tuple_8601_ref_1102::<3>(__t),
        *get_tuple_8601_ref_1102::<4>(__t),
        *get_tuple_8601_ref_1102::<5>(__t),
        *get_tuple_8601_ref_1102::<6>(__t),
        *get_tuple_8601_ref_1102::<7>(__t),
        *get_tuple_8601_ref_1102::<8>(__t),
        *get_tuple_8601_ref_1102::<9>(__t),
        *get_tuple_8601_ref_1102::<10>(__t),
        *get_tuple_8601_ref_1102::<11>(__t),
        *get_tuple_8601_ref_1102::<12>(__t),
        *get_tuple_8601_ref_1102::<13>(__t),
        *get_tuple_8601_ref_1102::<14>(__t),
        *get_tuple_8601_ref_1102::<15>(__t),
        *get_tuple_8601_ref_1102::<16>(__t),
        *get_tuple_8601_ref_1102::<17>(__t),
        *get_tuple_8601_ref_1102::<18>(__t),
        *get_tuple_8601_ref_1102::<19>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_8108f<T: Copy>(
    __f: *mut RawMatch_Lambda_585<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<u32> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_e0177::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_fdaf_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_592<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_StackCheckFlag {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_1d2b9::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_49dd_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_600<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_i32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_07c07::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_fb5d_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_605<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u16 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_5935f::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_8562_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_613<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_i16 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6c62b::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_ee9b_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_618<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_i16 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_bc739::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_3a057<T: Copy>(
    __f: *mut RawMatch_Lambda_623<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_04327::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_fb5fd<T: Copy>(
    __f: *mut RawMatch_Lambda_628<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_970b1::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_f73a5<T: Copy>(
    __f: *mut RawMatch_Lambda_633<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_8ec3b::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_032fd<T: Copy>(
    __f: *mut RawMatch_Lambda_643<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_c360b::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_bbe49<T: Copy>(
    __f: *mut RawMatch_Lambda_657<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_8b54f::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_90be7<T: Copy>(
    __f: *mut RawMatch_Lambda_673<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_b56b1::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_7de6d<T: Copy>(
    __f: *mut RawMatch_Lambda_678<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<u32> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_b2dc3::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_e09b_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_682<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_i16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_3ae39::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_c3073<T: Copy>(
    __f: *mut RawMatch_Lambda_687<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<u32> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_855f9::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_efd7_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_696<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_i16_i32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b6771::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_6acbf<T: Copy>(
    __f: *mut RawMatch_Lambda_705<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_f0fe9::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_d4ed_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_711<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_i16_i32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8e40f::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_29f2b<T: Copy>(
    __f: *mut RawMatch_Lambda_720<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_91fc3::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_ee69_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_726<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_i16_i32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_12063::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_2e875<T: Copy>(
    __f: *mut RawMatch_Lambda_736<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_aaae5::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_eb78_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_743<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a30eb::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_27af_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_751<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_588f7::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_06aa_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_759<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b4513::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_d7c3_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_767<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_89f21::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_ab11_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_775<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u32_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_61073::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_65e8_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_783<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4294f::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_30e5_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_791<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u32_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_59b7d::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_f16a_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_799<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_u32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_2eff3::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_b53e_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_807<T>,
    __t: *mut tuple_b53e,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_u16_u16_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8f9d9::<T>(
        __f,
        *get_tuple_b53e_ref_1102::<0>(__t),
        *get_tuple_b53e_ref_1102::<1>(__t),
        *get_tuple_b53e_ref_1102::<2>(__t),
        *get_tuple_b53e_ref_1102::<3>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_8474_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_816<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_d111f::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_dcce_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_824<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_62fb9::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_be60_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_832<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u32_const_u8_ptr {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_47c19::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_6eba_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_840<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6d5b5::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_a801_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_848<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6076b::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_a6ac_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_856<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_i32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_ddb9f::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_0b2f_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_864<T>,
    __t: *mut tuple_ab11,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> tuple_u16_i32_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_99065::<T>(
        __f,
        *__Cr_get_T_1102_ad05f::<0>(__t),
        *__Cr_get_T_1102_ad05f::<1>(__t),
        *__Cr_get_T_1102_ad05f::<2>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_f406_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_872<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a5ecb::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_d13f_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_880<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f77a9::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_24c6_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_894<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f9ff9::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_1cf7_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_908<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_40937::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_63be_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_922<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_087eb::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_396f_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_937<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b46d5::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_5491_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_952<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_u16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_3f819::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_df3f_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_967<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_i16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_81707::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_def0_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_975<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_i16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_794dd::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_85db5<T: Copy>(
    __f: *mut RawMatch_Lambda_983<T>,
    __t: *mut __Cr_tuple_3e009,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_0bab5::<T>(
        __f,
        *get_tuple_integral_constant_Operand_0_ref_1102(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_ad12_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut RawMatch_Lambda_991<T>,
    __t: *mut tuple_e09b,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> tuple_i16_u32 {
    __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_88169::<T>(
        __f,
        *__Cr_get_T_1102_dd971::<0>(__t),
        *__Cr_get_T_1102_dd971::<1>(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_InRangeImpl_i8_ref_integer_seq<T: Copy>(
    __f: *mut internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>>,
    __t: *mut __Cr_tuple_39ed7<InRangeImpl<i8>>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<i8> {
    __invoke_Lambda_ref_InRangeImpl_i8_ref_88::<T>(__f, __Cr_get_T_1086_a7505::<InRangeImpl<i8>>(__t))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_ref_tuple_dfb1_ref_integer_sequence_usiz<T: Copy>(
    __f: *mut internal_MapImpl_Init_Lambda_57_9959f<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    >,
    __t: *mut __Cr_tuple_39ed7<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>,
    p3: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
    __invoke_Lambda_ref_OneOfImpl_InRangeImpl_i8_ElementOfIm::<T>(
        __f,
        __Cr_get_T_1086_a7505::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_d3cd5<T: Copy, U: Copy>(
    __f: *mut FixtureDriver_Test_Lambda_267<T, __Cr_tuple_39ed7<U>>,
    __t: *mut __Cr_tuple_39ed7<U>,
    p3: integer_sequence_usize_0,
) {
    __Cr___invoke_Lambda_ref_T_88_30591::<T, U>(__f, __Cr_get_T_1086_a7505::<U>(__t));
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplLogUniform_i8_ref(
    __f: *mut ImplLogUniform<i8>,
    __t: *mut tuple_i8_i8_i8,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> i8 {
    __invoke_ImplLogUniform_i8_ref(
        __f,
        *__Cr_get_tuple_i8_i8_i8_ref_1086_dfbc3(__t),
        *__Cr_get_tuple_i8_i8_i8_ref_1086_59957(__t),
        *__Cr_get_tuple_i8_i8_i8_ref_1086_4a465(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplPoisson_i8_ref(
    __f: *mut ImplPoisson<i8>,
    __t: *mut __Cr_tuple_39ed7<f64>,
    p3: integer_sequence_usize_0,
) -> i8 {
    __invoke_ImplPoisson_i8_ref(__f, *__Cr_get_T_1086_a7505::<f64>(__t))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalClosedClosedTa(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalClosedClosedTag_i8_i8,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> i8 {
    __invoke_ImplUniform_i8_ref_IntervalClosedClosedTag_ref_(
        __f,
        *__Cr_get_T_1086_31771::<IntervalClosedClosedTag, i8, __Cr___tuple_impl_f86dd<IntervalClosedClosedTag>>(__t),
        *__Cr_get_T_1086_796bd::<IntervalClosedClosedTag>(__t),
        *__Cr_get_T_1086_74ef5::<IntervalClosedClosedTag>(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalClosedOpenTag_(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalClosedOpenTag_i8_i8,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> i8 {
    __invoke_ImplUniform_i8_ref_IntervalClosedOpenTag_ref_i8(
        __f,
        *__Cr_get_T_1086_31771::<IntervalClosedOpenTag, i8, __Cr___tuple_impl_f86dd<IntervalClosedOpenTag>>(__t),
        *__Cr_get_T_1086_796bd::<IntervalClosedOpenTag>(__t),
        *__Cr_get_T_1086_74ef5::<IntervalClosedOpenTag>(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalOpenClosedTag_(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalOpenClosedTag_i8_i8,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> i8 {
    __invoke_ImplUniform_i8_ref_IntervalOpenClosedTag_ref_i8(
        __f,
        *__Cr_get_T_1086_31771::<IntervalOpenClosedTag, i8, __Cr___tuple_impl_f86dd<IntervalOpenClosedTag>>(__t),
        *__Cr_get_T_1086_796bd::<IntervalOpenClosedTag>(__t),
        *__Cr_get_T_1086_74ef5::<IntervalOpenClosedTag>(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalOpenOpenTag_i8(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalOpenOpenTag_i8_i8,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> i8 {
    __invoke_ImplUniform_i8_ref_IntervalOpenOpenTag_ref_i8_r(
        __f,
        *__Cr_get_T_1086_31771::<IntervalOpenOpenTag, i8, __Cr___tuple_impl_f86dd<IntervalOpenOpenTag>>(__t),
        *__Cr_get_T_1086_796bd::<IntervalOpenOpenTag>(__t),
        *__Cr_get_T_1086_74ef5::<IntervalOpenOpenTag>(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplUniform_i8_ref_tuple_i8_i8_ref_integer_sequ(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_i8_i8,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> i8 {
    __invoke_ImplUniform_i8_ref_i8_ref_i8_ref_88(
        __f,
        *__Cr_get_tuple_i8_i8_ref_1086_5d847(__t),
        *__Cr_get_tuple_i8_i8_ref_1086_c805b(__t),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __apply_tuple_impl_ImplZipf_i8_ref(
    __f: *mut ImplZipf<i8>,
    __t: *mut tuple_i8_f64_f64,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> i8 {
    __invoke_ImplZipf_i8_ref(
        __f,
        *__Cr_get_tuple_i8_f64_f64_ref_1086_b4491(__t),
        *__Cr_get_tuple_i8_f64_f64_ref_1086_e821f(__t),
        *__Cr_get_tuple_i8_f64_f64_ref_1086_7886f(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_integer_sequence_usize_0_1_2_3_4<const N: usize, const M: usize, const K: usize>(
    __f: Option<unsafe fn(usize, usize, usize, usize, usize) -> __Cr_array_b7f31<i8, N>>,
    __t: *const __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; K]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; M]>, impl__FormattedStringPart_53111<[i8; K]>>,
    >,
    p3: __Cr_integer_sequence_092f5<usize>,
) -> __Cr_array_b7f31<i8, N> {
    __invoke_fn_ref_FormattedStringPart_i8_array_ref_T_Forma::<usize, N, M, usize, K>(
        __f,
        *__Cr_get_T_1094_c430f::<M, K>(__t),
        *__Cr_get_T_1094_f90a9::<M, K>(__t),
        *__Cr_get_T_1094_0942f::<M, K>(__t),
        *__Cr_get_T_1094_d4755::<M, K>(__t),
        *__Cr_get_T_1094_513bd::<M, K>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl<T: Copy, const N: usize, U: Copy>(
    __f: Option<unsafe fn(T) -> __Cr_array_b7f31<i8, N>>,
    __t: *const __Cr_tuple_39ed7<U>,
    p3: integer_sequence_usize_0,
) -> __Cr_array_b7f31<i8, N> {
    __Cr___invoke_fn_ref_T_88_6ceed::<T, N, U>(__f, *__Cr_get_T_1094_2d401::<U>(__t))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __apply_tuple_impl_integer_sequence_usize_0_1_2<const N: usize, const M: usize, const K: usize>(
    __f: Option<unsafe fn(usize, usize, usize) -> __Cr_array_b7f31<i8, N>>,
    __t: *const __Cr_tuple_5e5fd<
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; K]>,
        __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; M]>, impl__FormattedStringPart_53111<[i8; K]>>,
    >,
    p3: __Cr_integer_sequence_b668b<usize>,
) -> __Cr_array_b7f31<i8, N> {
    __invoke_fn_ref_T_T_T_88::<
        usize,
        N,
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; K]>,
    >(
        __f,
        *__Cr_get_T_1094_dca39::<M, K>(__t),
        *__Cr_get_T_1094_4275f::<M, K>(__t),
        *__Cr_get_T_1094_16303::<M, K>(__t),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_ref_1370_dc4b1<T: Copy>(
    __f: *mut ResolveAll_Lambda<T, __Cr_tuple_ae173>,
    __t: __Cr_tuple_ae173,
) -> __Cr_tuple_ae173 {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_ace6d::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b4991<usize>),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_b8fe7<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_04bb, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_1da3f::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_26ad3<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_bef9, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_bf3e7::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_ae455<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_e670, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_ea801::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_e87d3<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_728f, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_2e8b1::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_12bfd<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_242c, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_debe3::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_4b871<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_3cdf, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_0647b::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_45925<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_GraphVisitor_c47c, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_cf511::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_357cf<T: Copy>(
    __f: *mut ResolveAll_Lambda<Assembler_9a5c, __Cr_tuple_39ed7<V<T>>>,
    __t: *const __Cr_tuple_39ed7<V<T>>,
) -> __Cr_tuple_39ed7<V<T>> {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_30de3::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_V_String__ref_1370<T: Copy, U: Copy>(
    ret: *mut SmallVector_OpIndex_1,
    __f: *mut AssemblerOpInterface_WasmCallBuiltinThroughJumptable_Lambda<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
    __t: *const __Cr_tuple_39ed7<V<String_>>,
) {
    __apply_tuple_impl_Lambda_ref_tuple_V_String__ref_integer_sequence::<T, U>(
        ret,
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_Handle_FeedbackVector_ref_1370<T: Copy, const N: i32>(
    __f: *mut PushArgumentsForBuiltin_Lambda<T, Handle<FeedbackVector>>,
    __t: *mut __Cr_tuple_39ed7<Handle<FeedbackVector>>,
) {
    __apply_tuple_impl_Lambda_ref_tuple_Handle_FeedbackVector_ref_inte::<T, N>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_ref_1370_29647<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: __Cr_tuple_ae173,
) -> usize {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_75fa5::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b4991<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_fd94d<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<u8>,
) -> usize {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_01b11::<T, N>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_bool_ref_1370<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<bool>,
) -> usize {
    __apply_tuple_impl_Lambda_ref_tuple_bool_ref_integer_sequence_usiz::<T, N>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_bc041<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<u32>,
) -> usize {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_ab49d::<T, N>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_27fe9<T: Copy, const N: u16>(
    __f: *mut HashNode_Lambda<T>,
    __t: *mut __Cr_tuple_39ed7<i32>,
) -> usize {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_e1f85::<T, N>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_ref_1370_bef5f<T: Copy, const N: usize, const M: u16>(
    __f: *mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda<T, __Cr_array_b7f31<*mut ValueNode, N>>,
    __t: __Cr_tuple_ae173,
) -> *mut T {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_37521::<T, N, M>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b4991<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_ref_1370_07213<T: Copy, const N: u16>(
    __f: *mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda<T, __Cr_array_92459<*mut ValueNode>>,
    __t: __Cr_tuple_ae173,
) -> *mut T {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_ref_integer_sequence_usize_136_20519::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b4991<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_19b2b<const N: u8, const M: u8, const K: u8, const L: i32>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<N, M, K>,
    >,
    __t: *const tuple_e09b,
) {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_b2887::<N, M, K, L>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_82b0d<const N: u8, const M: u8, const K: u8, const L: i32>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<N, M, K>,
    >,
    __t: *const tuple_ab11,
) {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_9a523::<N, M, K, L>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_ebc93<const N: u8>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        N,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<N>,
    >,
    __t: *const __Cr_tuple_3e009,
) {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_f9b31::<N>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_5cc45<const N: u8, const M: u8, const K: i32, const L: i32>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<N, M>,
    >,
    __t: *const tuple_c3a7,
) {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_3_4_5_2accb::<N, M, K, L>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_ba005<const N: u8, const M: u8, const K: i32, const L: i32>(
    __f: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<N, M>,
    >,
    __t: *const tuple_1b0e,
) {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_3_4_5_821e3::<N, M, K, L>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_67d9b<usize>),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_e5c7b<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
) -> tuple_i16_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_7219b::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_4f8f5<
    T: Copy,
    U: Copy,
    const N: u8,
    const M: u8,
>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<U> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_67be5::<T, U, N, M>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_4ae3b<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
) -> tuple_u16_i16 {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_c3287::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_7b3f5<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
) -> tuple_u32_u32_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_664b3::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_2e3f7<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
) -> tuple_u32_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_a82fb::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_ea369<T: Copy, const N: u8, const M: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_e09b,
) -> tuple_u16_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_1366_b6767::<T, N, M>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_f3d21<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
) -> tuple_u16_u32_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_8270f::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_ec407<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
) -> tuple_u16_u16_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_fc045::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_e201b<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<*mut Label> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_dde03::<T, N>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_0da95<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
) -> tuple_u16_i32_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_77655::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_2ffa5<T: Copy, const N: u8>(
    __f: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __t: *const tuple_ab11,
) -> tuple_i16_i32_Label_ptr {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1_2_1366_6a28b::<T, N>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_bf85_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1000<T>,
    __t: *mut tuple_e09b,
) -> tuple_StandardCharacterSet_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_bf85_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_6df8_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1010<T>,
    __t: *mut tuple_c3a7,
) -> tuple_i16_i16_u16_i32_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_6df8_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_1b0e_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1023<T>,
    __t: *mut tuple_1b0e,
) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_1b0e_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_67d9b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_c3a7_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1036<T>,
    __t: *mut tuple_c3a7,
) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_c3a7_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_8173_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1049<T>,
    __t: *mut tuple_1b0e,
) -> tuple_i16_i16_u16_3bcd {
    __apply_tuple_impl_Lambda_ref_tuple_8173_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_67d9b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_eecd_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1066<T>,
    __t: *mut tuple_1b0e,
) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_eecd_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_67d9b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_a53f_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1086<T>,
    __t: *mut tuple_a53f,
) -> tuple_i16_i16_u32_u32_5949 {
    __apply_tuple_impl_Lambda_ref_tuple_a53f_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_8601_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_1111<T>,
    __t: *mut tuple_8601,
) -> tuple_i16_i16_3642 {
    __apply_tuple_impl_Lambda_ref_tuple_8601_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0_1_2_3_4_8db0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_7cc2f<T: Copy>(
    __f: *mut RawMatch_Lambda_585<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<u32> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_8108f::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_fdaf_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_592<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_StackCheckFlag {
    __apply_tuple_impl_Lambda_ref_tuple_fdaf_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_49dd_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_600<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_i32 {
    __apply_tuple_impl_Lambda_ref_tuple_49dd_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_fb5d_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_605<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u16 {
    __apply_tuple_impl_Lambda_ref_tuple_fb5d_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_8562_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_613<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_i16 {
    __apply_tuple_impl_Lambda_ref_tuple_8562_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_ee9b_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_618<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_i16 {
    __apply_tuple_impl_Lambda_ref_tuple_ee9b_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_ae8bb<T: Copy>(
    __f: *mut RawMatch_Lambda_623<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_3a057::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_44a49<T: Copy>(
    __f: *mut RawMatch_Lambda_628<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_fb5fd::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_71a39<T: Copy>(
    __f: *mut RawMatch_Lambda_633<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_f73a5::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_08943<T: Copy>(
    __f: *mut RawMatch_Lambda_643<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_032fd::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_80a29<T: Copy>(
    __f: *mut RawMatch_Lambda_657<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<u16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_bbe49::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_395eb<T: Copy>(
    __f: *mut RawMatch_Lambda_673<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_90be7::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_2a895<T: Copy>(
    __f: *mut RawMatch_Lambda_678<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<u32> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_7de6d::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_e09b_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_682<T>,
    __t: *mut tuple_e09b,
) -> tuple_i16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_e09b_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_a9ffb<T: Copy>(
    __f: *mut RawMatch_Lambda_687<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<u32> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_c3073::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_efd7_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_696<T>,
    __t: *mut tuple_ab11,
) -> tuple_i16_i32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_efd7_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_dd351<T: Copy>(
    __f: *mut RawMatch_Lambda_705<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_6acbf::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_d4ed_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_711<T>,
    __t: *mut tuple_ab11,
) -> tuple_i16_i32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_d4ed_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_9cea5<T: Copy>(
    __f: *mut RawMatch_Lambda_720<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_29f2b::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_ee69_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_726<T>,
    __t: *mut tuple_ab11,
) -> tuple_i16_i32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_ee69_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_1cd0b<T: Copy>(
    __f: *mut RawMatch_Lambda_736<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_2e875::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_eb78_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_743<T>,
    __t: *mut tuple_e09b,
) -> tuple_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_eb78_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_27af_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_751<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_27af_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_06aa_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_759<T>,
    __t: *mut tuple_e09b,
) -> tuple_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_06aa_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_d7c3_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_767<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_d7c3_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_ab11_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_775<T>,
    __t: *mut tuple_ab11,
) -> tuple_u32_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_ab11_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_65e8_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_783<T>,
    __t: *mut tuple_ab11,
) -> tuple_u16_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_65e8_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_30e5_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_791<T>,
    __t: *mut tuple_ab11,
) -> tuple_u32_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_30e5_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_f16a_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_799<T>,
    __t: *mut tuple_ab11,
) -> tuple_u16_u32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_f16a_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_b53e_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_807<T>,
    __t: *mut tuple_b53e,
) -> tuple_u16_u16_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_b53e_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_8474_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_816<T>,
    __t: *mut tuple_ab11,
) -> tuple_u16_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_8474_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_dcce_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_824<T>,
    __t: *mut tuple_ab11,
) -> tuple_u16_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_dcce_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_be60_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_832<T>,
    __t: *mut tuple_e09b,
) -> tuple_u32_const_u8_ptr {
    __apply_tuple_impl_Lambda_ref_tuple_be60_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_6eba_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_840<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_6eba_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_a801_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_848<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_a801_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_a6ac_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_856<T>,
    __t: *mut tuple_ab11,
) -> tuple_u16_i32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_a6ac_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_0b2f_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_864<T>,
    __t: *mut tuple_ab11,
) -> tuple_u16_i32_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_0b2f_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_f406_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_872<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_f406_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_d13f_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_880<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_d13f_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_24c6_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_894<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_24c6_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_1cf7_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_908<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_1cf7_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_63be_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_922<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_63be_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_396f_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_937<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_396f_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_5491_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_952<T>,
    __t: *mut tuple_e09b,
) -> tuple_u16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_5491_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_df3f_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_967<T>,
    __t: *mut tuple_e09b,
) -> tuple_i16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_df3f_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_def0_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_975<T>,
    __t: *mut tuple_e09b,
) -> tuple_i16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_def0_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_6ee99<T: Copy>(
    __f: *mut RawMatch_Lambda_983<T>,
    __t: *mut __Cr_tuple_3e009,
) -> __Cr_tuple_39ed7<i16> {
    __Cr___apply_tuple_impl_Lambda_ref_tuple_integral_constant_Operand_0_re_85db5::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_ad12_ref_1370<T: Copy>(
    __f: *mut RawMatch_Lambda_991<T>,
    __t: *mut tuple_e09b,
) -> tuple_i16_u32 {
    __apply_tuple_impl_Lambda_ref_tuple_ad12_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_InRangeImpl_i8_ref_1370<T: Copy>(
    __f: *mut internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>>,
    __t: *mut __Cr_tuple_39ed7<InRangeImpl<i8>>,
) -> __Cr_tuple_39ed7<i8> {
    __apply_tuple_impl_Lambda_ref_tuple_InRangeImpl_i8_ref_integer_seq::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_Lambda_ref_tuple_dfb1_ref_1370<T: Copy>(
    __f: *mut internal_MapImpl_Init_Lambda_57_9959f<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    >,
    __t: *mut __Cr_tuple_39ed7<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>,
) -> __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
    __apply_tuple_impl_Lambda_ref_tuple_dfb1_ref_integer_sequence_usiz::<T>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_apply_Lambda_ref_T_1370_d2f71<T: Copy, U: Copy>(
    __f: *mut FixtureDriver_Test_Lambda_267<T, __Cr_tuple_39ed7<U>>,
    __t: *mut __Cr_tuple_39ed7<U>,
) {
    __Cr___apply_tuple_impl_Lambda_ref_T_integer_sequence_usize_0_1366_d3cd5::<T, U>(
        __f,
        __t,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplLogUniform_i8_ref(__f: *mut ImplLogUniform<i8>, __t: *mut tuple_i8_i8_i8) -> i8 {
    __apply_tuple_impl_ImplLogUniform_i8_ref(__f, __t, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplPoisson_i8_ref(__f: *mut ImplPoisson<i8>, __t: *mut __Cr_tuple_39ed7<f64>) -> i8 {
    __apply_tuple_impl_ImplPoisson_i8_ref(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplUniform_i8_ref_tuple_IntervalClosedClosedTa(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalClosedClosedTag_i8_i8,
) -> i8 {
    __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalClosedClosedTa(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplUniform_i8_ref_tuple_IntervalClosedOpenTag_(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalClosedOpenTag_i8_i8,
) -> i8 {
    __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalClosedOpenTag_(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplUniform_i8_ref_tuple_IntervalOpenClosedTag_(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalOpenClosedTag_i8_i8,
) -> i8 {
    __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalOpenClosedTag_(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplUniform_i8_ref_tuple_IntervalOpenOpenTag_i8(
    __f: *mut ImplUniform<i8>,
    __t: *mut tuple_IntervalOpenOpenTag_i8_i8,
) -> i8 {
    __apply_tuple_impl_ImplUniform_i8_ref_tuple_IntervalOpenOpenTag_i8(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplUniform_i8_ref_tuple_i8_i8_ref_1370(__f: *mut ImplUniform<i8>, __t: *mut tuple_i8_i8) -> i8 {
    __apply_tuple_impl_ImplUniform_i8_ref_tuple_i8_i8_ref_integer_sequ(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn apply_ImplZipf_i8_ref(__f: *mut ImplZipf<i8>, __t: *mut tuple_i8_f64_f64) -> i8 {
    __apply_tuple_impl_ImplZipf_i8_ref(__f, __t, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_fn_ref_T_1370_0cb4b<const N: usize, const M: usize, const K: usize>(
    __f: Option<unsafe fn(usize, usize, usize, usize, usize) -> __Cr_array_b7f31<i8, N>>,
    __t: *const __Cr_tuple_616ed<
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; K]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; 2]>,
        __Cr___tuple_impl_dcaa5<impl__FormattedStringPart_53111<[i8; M]>, impl__FormattedStringPart_53111<[i8; K]>>,
    >,
) -> __Cr_array_b7f31<i8, N> {
    __apply_tuple_impl_integer_sequence_usize_0_1_2_3_4::<N, M, K>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_092f5<usize>),
    )
}

#[inline]
pub unsafe fn __Cr_apply_fn_ref_T_1370_ebe09<T: Copy, const N: usize, U: Copy>(
    __f: Option<unsafe fn(T) -> __Cr_array_b7f31<i8, N>>,
    __t: *const __Cr_tuple_39ed7<U>,
) -> __Cr_array_b7f31<i8, N> {
    __apply_tuple_impl::<T, N, U>(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_apply_fn_ref_T_1370_afd89<const N: usize, const M: usize, const K: usize>(
    __f: Option<unsafe fn(usize, usize, usize) -> __Cr_array_b7f31<i8, N>>,
    __t: *const __Cr_tuple_5e5fd<
        impl__FormattedStringPart_53111<[i8; M]>,
        impl__FormattedStringPart_e418b<usize>,
        impl__FormattedStringPart_53111<[i8; K]>,
        __Cr___tuple_impl_10d9b<impl__FormattedStringPart_53111<[i8; M]>, impl__FormattedStringPart_53111<[i8; K]>>,
    >,
) -> __Cr_array_b7f31<i8, N> {
    __apply_tuple_impl_integer_sequence_usize_0_1_2::<N, M, K>(
        __f,
        __t,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct make_from_tuple_Lambda<_Tp, _Tuple> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Tp, _Tuple)>,
}

#[cfg(feature = "unittests")]
pub type make_from_tuple_fdb5_Lambda = make_from_tuple_Lambda<bernoulli_distribution, *mut __Cr_tuple_39ed7<f64>>;

#[cfg(feature = "unittests")]
pub type make_from_tuple_f8c2_Lambda = make_from_tuple_Lambda<zipf_distribution<i32>, *mut tuple_i32_f64_f64>;

#[cfg(feature = "unittests")]
pub type make_from_tuple_aae8_Lambda = make_from_tuple_Lambda<poisson_distribution<i32>, *mut __Cr_tuple_39ed7<f64>>;

#[cfg(feature = "unittests")]
pub type make_from_tuple_1ded_Lambda = make_from_tuple_Lambda<zipf_distribution<usize>, *mut tuple_usize_f64_f64>;
