// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_platform::TaskPriority;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__functional::hash::__Cr_hash_27b25;
use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af};
use crate::lib::__hash_table::{
    __hash_node, __hash_node_08ec, __hash_node_18d6, __hash_node_3a4c, __hash_node_425e, __hash_node_4e92,
    __hash_node_54df, __hash_node_5bed, __hash_node_5cec, __hash_node_6bfd, __hash_node_7511, __hash_node_7615,
    __hash_node_9506, __hash_node_9648, __hash_node_98e3, __hash_node_b13c, __hash_node_base, __hash_node_bd3b,
    __hash_node_c957, __hash_node_d24d, __hash_node_d669, __hash_node_e3c2, __hash_node_f514,
    __hash_node_string_void_ptr,
};
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::{allocator, allocator_5c83, allocator_9f89};
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_43_16123, __Cr___construct_at_T_43_16b49, __Cr___construct_at_T_43_34b7f,
    __Cr___construct_at_T_43_4aae7, __Cr___construct_at_T_43_96549, __Cr___construct_at_T_43_aef17,
    __Cr___construct_at_T_43_b0a81, __Cr___construct_at_T_43_debe1, __Cr___construct_at_T_T_43_03aab,
    __Cr___construct_at_T_T_43_03d7d, __Cr___construct_at_T_T_43_0639f, __Cr___construct_at_T_T_43_08219,
    __Cr___construct_at_T_T_43_09563, __Cr___construct_at_T_T_43_0c375, __Cr___construct_at_T_T_43_0f5c5,
    __Cr___construct_at_T_T_43_105d5, __Cr___construct_at_T_T_43_15cc9, __Cr___construct_at_T_T_43_1e265,
    __Cr___construct_at_T_T_43_2bc29, __Cr___construct_at_T_T_43_3190f, __Cr___construct_at_T_T_43_39fcf,
    __Cr___construct_at_T_T_43_3c81d, __Cr___construct_at_T_T_43_47321, __Cr___construct_at_T_T_43_58845,
    __Cr___construct_at_T_T_43_5f1db, __Cr___construct_at_T_T_43_742d9, __Cr___construct_at_T_T_43_7b49b,
    __Cr___construct_at_T_T_43_7fead, __Cr___construct_at_T_T_43_8380b, __Cr___construct_at_T_T_43_88331,
    __Cr___construct_at_T_T_43_8a3a7, __Cr___construct_at_T_T_43_91163, __Cr___construct_at_T_T_43_a0aa7,
    __Cr___construct_at_T_T_43_b1741, __Cr___construct_at_T_T_43_b4997, __Cr___construct_at_T_T_43_b7ca1,
    __Cr___construct_at_T_T_43_c9425, __Cr___construct_at_T_T_43_cfa29, __Cr___construct_at_T_T_43_d0fad,
    __Cr___construct_at_T_T_43_d2499, __Cr___construct_at_T_T_43_ea8bf, __Cr___construct_at_T_T_43_eb29f,
    __Cr___construct_at_T_T_T_43_00307, __Cr___construct_at_T_T_T_43_133c3, __Cr___construct_at_T_T_T_43_27009,
    __Cr___construct_at_T_T_T_43_4294d, __Cr___construct_at_T_T_T_43_7d0cf, __Cr___construct_at_T_T_T_43_a505d,
    __Cr___construct_at_T_T_T_43_c2451, __Cr___construct_at_T_T_T_43_cf0cd, __Cr___construct_at_T_T_T_43_eecaf,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_0715b,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_07bbb,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_08a6b,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_18331,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_70663,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_74edd,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_801f7,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_8ec03,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_9f115,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_a06ab,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_a4859,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_b6307,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_bc013,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_d5843,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_d8aa9,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_e5583,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_ed505,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_eea41,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_0b461,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_54e57,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_e37a7,
    __Cr___construct_at_T_string_ref_T_43_495d3, __Cr___construct_at_T_string_ref_T_43_6ad1d,
    __Cr___construct_at_T_string_ref_T_43_b4501, __Cr___construct_at_T_string_ref_T_43_b9865,
    __Cr___construct_at_T_string_ref_T_43_c50c9, __Cr___destroy_at_T_58_27d21, __Cr___destroy_at_T_58_2bb2f,
    __Cr___destroy_at_T_58_32499, __Cr___destroy_at_T_58_5c081, __Cr___destroy_at_T_58_66fe3,
    __Cr___destroy_at_T_58_74923, __Cr___destroy_at_T_58_89ad5, __Cr___destroy_at_T_58_95701,
    __Cr___destroy_at_T_58_a33a5, __Cr___destroy_at_T_58_a8363, __Cr___destroy_at_T_58_bd15d,
    __Cr___destroy_at_T_58_ce3b9, __Cr___destroy_at_T_58_e1303, __construct_at_37c0, __construct_at_4817,
    __construct_at_Payload_Payload_Payload_ptr, __construct_at_Payload_Payload_ref_Payload_ptr,
    __construct_at_T_T_i32_ref_43, __construct_at_T_T_mutrtcvoid_ref_43,
    __construct_at_T_piecewise_construct_t_ref_T_T_43, __construct_at_T_string_ref_string_ref_43,
    __construct_at_i32_ptr, __construct_at_i8_ptr_ref, __construct_at_pair_string_string_ptr,
    __construct_at_string_string_string_ptr, __construct_at_u16_ptr_43, __construct_at_u16_ptr_i8_ref_43,
    __construct_at_u32_ptr, __construct_at_u8_ptr, __destroy_at_Payload, __destroy_at_SharedLibraryAddress,
    __destroy_at_d9c8, __destroy_at_string_ptr,
};
use crate::lib::__memory::shared_ptr::{__shared_ptr_emplace, shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_80a71, __Cr_unique_ptr_Task_abff1,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_string};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_16ad7, __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_const_iterator};
use crate::lib::__utility::pair::{
    pair, pair_const_string_4bbf, pair_const_string_const_string, pair_const_string_i32, pair_const_string_pair_fn_fn,
    pair_const_string_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_i32, vector_u16};
use crate::lib::list::{__Cr_list_f801f, __list_node};
use crate::lib::map::{__Cr_map_a2b55, __map_const_iterator, __map_iterator};
use crate::lib::set::set;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50};
use crate::lib::unordered_map::__Cr_unordered_map_1adad;
use crate::opaque::{__hash_value_type, __value_type};
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistry_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::lib::__memory::allocator::allocator_8b30;
#[cfg(feature = "redline")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_43_2bfa7, __Cr___destroy_at_T_58_b4bb5,
    __construct_at_T_piecewise_construct_t_ref_tuple_Scope_ptr_ref, __construct_at_pair_const_string_Entry_ptr,
    __destroy_at_pair_const_string_Entry_ptr,
};
#[cfg(feature = "shell")]
use crate::lib::__hash_table::__hash_node_shared_ptr_Worker_void_ptr;
#[cfg(feature = "shell")]
use crate::lib::__memory::construct_at::{__Cr___construct_at_T_T_43_cfde7, __Cr___destroy_at_T_58_46b2f};
#[cfg(feature = "shell")]
use crate::lib::__tree::__tree_iterator_c53f;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleEmbedderData, PAInSandboxAllocator, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::lib::__hash_table::__hash_node_06fd;
#[cfg(feature = "testing")]
use crate::lib::__memory::construct_at::__construct_at_unique_ptr_SetupGlobalTask_ptr;
#[cfg(feature = "testing")]
use crate::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
#[cfg(feature = "testing")]
use crate::src::wasm::c_api::{FuncData, ManagedData};
#[cfg(feature = "testing")]
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo_InstantiationInfo, TestParamInfo,
};
#[cfg(feature = "tests")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_Chunk_ptr_Chunk_ref_43_beebb, __Cr___destroy_at_Chunk_ptr_58_5fed9,
};
#[cfg(feature = "tests")]
use crate::test_::common::collector::Collector_Chunk;
#[cfg(feature = "tests")]
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
#[cfg(feature = "torque_base")]
use crate::lib::__hash_table::{
    __hash_node_0053, __hash_node_0906, __hash_node_0f90, __hash_node_2dd3, __hash_node_30c1, __hash_node_3120,
    __hash_node_57fd, __hash_node_ed6e, __hash_node_f7c6,
};
#[cfg(feature = "torque_base")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_43_ae6b5, __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_4e76b,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_55d8b,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_df505, __Cr___destroy_at_T_58_36b79,
    __Cr___destroy_at_T_58_5edf1, __Cr___destroy_at_T_58_a3667, __Cr___destroy_at_T_58_f4b79,
    __construct_at_Instruction_ptr, __construct_at_T_piecewise_construct_t_ref_tuple_SourceId_ref_,
    __destroy_at_TorqueMessage_ptr,
};
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::pair_const_string_JsonValue;
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::vector_const_Type_ptr;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_4d227, __construct_at_1e20,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocationReference};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::Instruction;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::Type;
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::TorqueMessage;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphSpec;
#[cfg(feature = "unittests")]
use crate::lib::__functional::function::{
    __Cr_function_fn_1027a, __Cr_function_fn_3eedd, __Cr_function_fn_96194, __Cr_function_fn_ccfbc,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_01f2f,
    __Cr___construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_15f17, __Cr___construct_at_T_T_43_099d1,
    __Cr___construct_at_T_T_43_24a75, __Cr___construct_at_T_T_43_3ab97, __Cr___construct_at_T_T_43_77b6f,
    __Cr___construct_at_T_T_43_f6623, __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_36d31,
    __Cr___destroy_at_T_58_7705f, __Cr___destroy_at_T_58_7a2c9, __Cr___destroy_at_T_58_9a64d,
    __Cr___destroy_at_T_58_c4af1, __Cr___destroy_at_T_58_c62b3, __Cr___destroy_at_T_58_f7edd,
    __construct_at_InstantiationInfo_ptr_InstantiationInfo_ref_43,
    __construct_at_InstantiationInfo_ptr_string_ref_fn_ref_fn_ref_,
    __construct_at_T_piecewise_construct_t_ref_tuple_string_view_r, __destroy_at_InstantiationInfo_ptr,
};
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{pair_const_string_Value, pair_const_string_f1fd};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_Module;
#[cfg(feature = "unittests")]
use crate::lib::list::{list_CopyableAny, list_c801, list_tuple_string_CopyableAny};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::flags_internal_FlagOps_AlignedSpace_897_7221b;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_016c, tuple_59c5, tuple_5bd2, tuple_ElementOfImplCorpusType_u8, tuple_ParameterType_i32,
    tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool, tuple_ce01, tuple_d5eb, tuple_d73d,
    tuple_f893, tuple_fff1, tuple_fn_ref_fn_ref, tuple_i32_TestCaseData, tuple_string_CopyableAny,
    tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::variant_37e9;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::MockPlatform_MockForegroundTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_20c0, __construct_at_507a, __construct_at_5638, __construct_at_8e46, __construct_at_985a,
    __construct_at_CopyableAny_5543, __construct_at_CopyableAny_714f, __construct_at_b755, __construct_at_df13,
    __construct_at_dff1, __destroy_at_4c7b, __destroy_at_CopyableAny, __destroy_at_c93c, __destroy_at_cf42,
    __destroy_at_tuple_string_CopyableAny,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::variant_09ab;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::{MockPlatform_MockTaskRunner, TestResolver};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::CompileResolver;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::ThreadWithNewIsolate;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction, OnceAction_IgnoreIncomingArguments, OnceAction_fn,
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, ReturnAction_Maybe_u32_OnceImpl_Maybe_u32,
    ReturnAction_OnceImpl,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_Info;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::sparse_array::SparseArray_IndexValue;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::include::cppgc::default_platform::DefaultPlatform;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore, SharedArrayBuffer};
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String_;
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{WasmModuleObject, WasmStreaming};
#[cfg(feature = "v8")]
use crate::lib::__hash_table::{
    __hash_node_013d, __hash_node_057e, __hash_node_0605, __hash_node_0ddd, __hash_node_0e35, __hash_node_105c,
    __hash_node_1443, __hash_node_1ab5, __hash_node_29fa, __hash_node_2e31, __hash_node_2ed0, __hash_node_301c,
    __hash_node_3bf9, __hash_node_3fde, __hash_node_4254, __hash_node_4776, __hash_node_4798, __hash_node_4a64,
    __hash_node_4a94, __hash_node_4d2b, __hash_node_5227, __hash_node_54bb, __hash_node_5591, __hash_node_55d5,
    __hash_node_5af7, __hash_node_604b, __hash_node_6213, __hash_node_639c, __hash_node_63f1, __hash_node_63ff,
    __hash_node_65cb, __hash_node_67c9, __hash_node_6e32, __hash_node_6f99, __hash_node_7449, __hash_node_7906,
    __hash_node_7c43, __hash_node_7c4a, __hash_node_7fb2, __hash_node_88a8, __hash_node_8afb, __hash_node_8ce2,
    __hash_node_8e58, __hash_node_9076, __hash_node_9117, __hash_node_911d, __hash_node_922c, __hash_node_92b2,
    __hash_node_9a30, __hash_node_9a32, __hash_node_9eb7, __hash_node_Handle_HeapObject_void_ptr,
    __hash_node_Handle_Module_void_ptr, __hash_node_Handle_String__void_ptr, __hash_node_Tagged_NativeContext_void_ptr,
    __hash_node_Tagged_SourceTextModule_void_ptr, __hash_node_a67a, __hash_node_a6ad, __hash_node_a7c8,
    __hash_node_a7e2, __hash_node_aab3, __hash_node_ab28, __hash_node_ada3, __hash_node_b561, __hash_node_b5c9,
    __hash_node_b6b4, __hash_node_b983, __hash_node_baea, __hash_node_bd3e, __hash_node_be0e, __hash_node_c253,
    __hash_node_c54d, __hash_node_c5af, __hash_node_d457, __hash_node_d494, __hash_node_d8d5, __hash_node_d9d0,
    __hash_node_df8d, __hash_node_e118, __hash_node_e137, __hash_node_e151, __hash_node_e6c1, __hash_node_e6e8,
    __hash_node_eaaf, __hash_node_ebb4, __hash_node_f2e5, __hash_node_f43b, __hash_node_f869,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    allocator_9892, allocator_pair_const_NodeBase_ptr_NodeInfo, allocator_pair_const_i32_GapMoveTargets,
    allocator_pair_const_u32_RegallocLoopInfo,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_Chunk_ptr_Chunk_ref_43_cfd8b, __Cr___construct_at_T_43_d172d, __Cr___construct_at_T_43_dfd7d,
    __Cr___construct_at_T_T_43_0a227, __Cr___construct_at_T_T_43_1f871, __Cr___construct_at_T_T_43_52823,
    __Cr___construct_at_T_T_43_90ed1, __Cr___construct_at_T_T_43_928a3, __Cr___construct_at_T_T_43_a01ff,
    __Cr___construct_at_T_T_43_b02df, __Cr___construct_at_T_T_43_b8135, __Cr___construct_at_T_T_43_bd54d,
    __Cr___construct_at_T_T_43_ce8d5, __Cr___construct_at_T_T_43_dcccb, __Cr___construct_at_T_T_T_43_54697,
    __Cr___construct_at_T_T_T_43_fa047, __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_49297,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_6de7b,
    __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_f4d47,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_String16_ref__875b1,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_String16_ref__b5d57,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_00235,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_95ec7,
    __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_aca49,
    __Cr___construct_at_string_ptr_i8_ptr_ref_43_04af1, __Cr___construct_at_string_ptr_i8_ptr_ref_43_b15e7,
    __Cr___destroy_at_Chunk_ptr_58_939e7, __Cr___destroy_at_T_58_0147b, __Cr___destroy_at_T_58_42137,
    __Cr___destroy_at_T_58_45c5b, __Cr___destroy_at_T_58_5f13d, __Cr___destroy_at_T_58_5f2f3,
    __Cr___destroy_at_T_58_629db, __Cr___destroy_at_T_58_85ff7, __Cr___destroy_at_T_58_a9fdd,
    __Cr___destroy_at_T_58_b3c31, __Cr___destroy_at_T_58_b7a77, __Cr___destroy_at_T_58_bebc5,
    __Cr___destroy_at_T_58_d9b1b, __Cr___destroy_at_T_58_e48cd, __Cr___destroy_at_T_58_efe9f,
    __construct_at_Abort_ptr_ref, __construct_at_AllocateElementsArray_ptr_ref, __construct_at_AllocationBlock_ptr_ref,
    __construct_at_ArgumentsElements_ptr_ref, __construct_at_ArgumentsLength_ptr_ref,
    __construct_at_AssertInt32_ptr_ref, __construct_at_AssertPeeled_ptr_ref, __construct_at_AssertRangeFloat64_ptr_ref,
    __construct_at_AssertRangeInt32_ptr_ref, __construct_at_AssumeMap_ptr_ref, __construct_at_AssumeType_ptr_ref,
    __construct_at_BFEntry_ptr, __construct_at_BigIntBinaryOperation_ptr_ref, __construct_at_BigIntCompare_ptr_ref,
    __construct_at_BigIntNegate_ptr_ref, __construct_at_Block_ptr_ref, __construct_at_BranchIfFloat64Compare_ptr_ref,
    __construct_at_BranchIfFloat64IsHole_ptr_ref, __construct_at_BranchIfFloat64IsUndefinedOrHole_ptr_ref,
    __construct_at_BranchIfFloat64ToBooleanTrue_ptr_ref, __construct_at_BranchIfHoleyFloat64ToBooleanTrue_ptr_ref,
    __construct_at_BranchIfInt32BitwiseAndNonZero_ptr_ref, __construct_at_BranchIfInt32Compare_ptr_ref,
    __construct_at_BranchIfInt32ToBooleanTrue_ptr_ref, __construct_at_BranchIfIntPtrToBooleanTrue_ptr_ref,
    __construct_at_BranchIfJSReceiver_ptr_ref, __construct_at_BranchIfReferenceEqual_ptr_ref,
    __construct_at_BranchIfRootConstant_ptr_ref, __construct_at_BranchIfSmi_ptr_ref,
    __construct_at_BranchIfToBooleanTrue_ptr_ref, __construct_at_BranchIfTypedArrayBounds_ptr_ref,
    __construct_at_BranchIfUint32Compare_ptr_ref, __construct_at_BranchIfUndefinedOrNull_ptr_ref,
    __construct_at_BranchIfUndetectable_ptr_ref, __construct_at_BuiltinStringFromCharCode_ptr_ref,
    __construct_at_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr_ref, __construct_at_Builtin_ref,
    __construct_at_CallBuiltin_ptr_ref, __construct_at_CallForwardVarargs_ptr_ref,
    __construct_at_CallKnownApiFunction_ptr_ref, __construct_at_CallKnownBuiltin_ptr_ref,
    __construct_at_CallKnownJSFunction_ptr_ref, __construct_at_CallRuntime_ptr_ref, __construct_at_CallSelf_ptr_ref,
    __construct_at_CallWithArrayLike_ptr_ref, __construct_at_CallWithSpread_ptr_ref, __construct_at_Call_ptr_ref,
    __construct_at_ChangeFloat64ToHoleyFloat64_ptr_ref, __construct_at_ChangeInt32ToFloat64_ptr_ref,
    __construct_at_ChangeInt32ToHoleyFloat64_ptr_ref, __construct_at_ChangeIntPtrToFloat64_ptr_ref,
    __construct_at_ChangeUint32ToFloat64_ptr_ref, __construct_at_ChangeUint32ToHoleyFloat64_ptr_ref,
    __construct_at_CheckCacheIndicesNotCleared_ptr_ref, __construct_at_CheckConstructResult_ptr_ref,
    __construct_at_CheckDerivedConstructResult_ptr_ref, __construct_at_CheckDetectableCallable_ptr_ref,
    __construct_at_CheckDynamicValue_ptr_ref, __construct_at_CheckFloat64IsSmi_ptr_ref,
    __construct_at_CheckFloat64SameValue_ptr_ref, __construct_at_CheckHeapObject_ptr_ref,
    __construct_at_CheckHoleyFloat64IsSmi_ptr_ref, __construct_at_CheckHoleyFloat64NotHoleOrUndefined_ptr_ref,
    __construct_at_CheckHomomorphicMap_ptr_ref, __construct_at_CheckInstanceType_ptr_ref,
    __construct_at_CheckInt32Condition_ptr_ref, __construct_at_CheckInt32IsSmi_ptr_ref,
    __construct_at_CheckIntPtrIsSmi_ptr_ref, __construct_at_CheckJSDataViewBounds_ptr_ref,
    __construct_at_CheckJSReceiverOrNullOrUndefined_ptr_ref, __construct_at_CheckMaglevType_ptr_ref,
    __construct_at_CheckMapsWithAlreadyLoadedMap_ptr_ref, __construct_at_CheckMapsWithMigrationAndDeopt_ptr_ref,
    __construct_at_CheckMapsWithMigration_ptr_ref, __construct_at_CheckMaps_ptr_ref,
    __construct_at_CheckNotHole_ptr_ref, __construct_at_CheckNotUndefined_ptr_ref, __construct_at_CheckNumber_ptr_ref,
    __construct_at_CheckSmi_ptr_ref, __construct_at_CheckStringOrOddball_ptr_ref,
    __construct_at_CheckStringOrStringWrapper_ptr_ref, __construct_at_CheckString_ptr_ref,
    __construct_at_CheckSymbol_ptr_ref, __construct_at_CheckTypedArrayBounds_ptr_ref,
    __construct_at_CheckTypedArrayValid_ptr_ref, __construct_at_CheckUint32IsSmi_ptr_ref,
    __construct_at_CheckValueEqualsInt32_ptr_ref, __construct_at_CheckValueEqualsString_ptr_ref,
    __construct_at_CheckValue_ptr_ref, __construct_at_CheckedFloat64ToInt32_ptr_ref,
    __construct_at_CheckedFloat64ToSmiSizedInt32_ptr_ref, __construct_at_CheckedFloat64ToUint32_ptr_ref,
    __construct_at_CheckedHoleyFloat64ToFloat64_ptr_ref, __construct_at_CheckedHoleyFloat64ToInt32_ptr_ref,
    __construct_at_CheckedHoleyFloat64ToSmiSizedInt32_ptr_ref, __construct_at_CheckedHoleyFloat64ToUint32_ptr_ref,
    __construct_at_CheckedInt32ToUint32_ptr_ref, __construct_at_CheckedIntPtrToInt32_ptr_ref,
    __construct_at_CheckedIntPtrToUint32_ptr_ref, __construct_at_CheckedInternalizedString_ptr_ref,
    __construct_at_CheckedNumberOrOddballToFloat64_ptr_ref,
    __construct_at_CheckedNumberOrOddballToHoleyFloat64_ptr_ref,
    __construct_at_CheckedNumberOrOddballToUint8Clamped_ptr_ref, __construct_at_CheckedNumberToFloat64_ptr_ref,
    __construct_at_CheckedNumberToInt32_ptr_ref, __construct_at_CheckedObjectToIndex_ptr_ref,
    __construct_at_CheckedSmiDecrement_ptr_ref, __construct_at_CheckedSmiIncrement_ptr_ref,
    __construct_at_CheckedSmiSizedInt32_ptr_ref, __construct_at_CheckedSmiTagFloat64_ptr_ref,
    __construct_at_CheckedSmiTagHoleyFloat64_ptr_ref, __construct_at_CheckedSmiTagInt32_ptr_ref,
    __construct_at_CheckedSmiTagIntPtr_ptr_ref, __construct_at_CheckedSmiTagUint32_ptr_ref,
    __construct_at_CheckedSmiUntag_ptr_ref, __construct_at_CheckedUint32ToInt32_ptr_ref,
    __construct_at_CheckpointedJump_ptr_ref, __construct_at_Chunk_ptr_T_usize_ref_usize_ref_43,
    __construct_at_ConsStringMap_ptr_ref, __construct_at_ConstantGapMove_ptr_ref,
    __construct_at_ConstructForwardVarargs_ptr_ref, __construct_at_ConstructWithSpread_ptr_ref,
    __construct_at_Construct_ptr_ref, __construct_at_ConvertHoleToUndefined_ptr_ref,
    __construct_at_ConvertReceiver_ptr_ref, __construct_at_CoverageBlock_ptr, __construct_at_CoverageScript_ptr,
    __construct_at_CreateArrayLiteral_ptr_ref, __construct_at_CreateClosure_ptr_ref,
    __construct_at_CreateFastArrayElements_ptr_ref, __construct_at_CreateFunctionContext_ptr_ref,
    __construct_at_CreateObjectLiteral_ptr_ref, __construct_at_CreateRegExpLiteral_ptr_ref,
    __construct_at_CreateShallowArrayLiteral_ptr_ref, __construct_at_CreateShallowObjectLiteral_ptr_ref,
    __construct_at_DeadValue_ptr_ref, __construct_at_Dead_ptr_ref, __construct_at_DebugBreak_ptr_ref,
    __construct_at_DefineKeyedOwnGeneric_ptr_ref, __construct_at_DefineNamedOwnGeneric_ptr_ref,
    __construct_at_DeleteProperty_ptr_ref, __construct_at_Deopt_ptr_ref, __construct_at_DiscriminatedUnion_f0d8_ptr,
    __construct_at_EnsureWritableFastElements_ptr_ref, __construct_at_EntryBuilder_ptr,
    __construct_at_ExtendPropertiesBackingStore_ptr_ref, __construct_at_FastCreateClosure_ptr_ref,
    __construct_at_Float64Abs_ptr_ref, __construct_at_Float64Add_ptr_ref, __construct_at_Float64Compare_ptr_ref,
    __construct_at_Float64Constant_ptr_ref, __construct_at_Float64CountLeadingZeros_ptr_ref,
    __construct_at_Float64Divide_ptr_ref, __construct_at_Float64Exponentiate_ptr_ref,
    __construct_at_Float64Ieee754Binary_ptr_ref, __construct_at_Float64Ieee754Unary_ptr_ref,
    __construct_at_Float64Max_ptr_ref, __construct_at_Float64Min_ptr_ref, __construct_at_Float64Modulus_ptr_ref,
    __construct_at_Float64Multiply_ptr_ref, __construct_at_Float64Negate_ptr_ref,
    __construct_at_Float64RoundToFloat32_ptr_ref, __construct_at_Float64Round_ptr_ref,
    __construct_at_Float64SameValue_ptr_ref, __construct_at_Float64SpeculateSafeAdd_ptr_ref,
    __construct_at_Float64Sqrt_ptr_ref, __construct_at_Float64Subtract_ptr_ref,
    __construct_at_Float64ToBoolean_ptr_ref, __construct_at_Float64ToSilencedFloat64_ptr_ref,
    __construct_at_Float64ToString_ptr_ref, __construct_at_Float64ToTagged_ptr_ref,
    __construct_at_Float64ToUint8Clamped_ptr_ref, __construct_at_ForInNext_ptr_ref,
    __construct_at_ForInPrepare_ptr_ref, __construct_at_FulfillPromise_ptr_ref,
    __construct_at_FunctionEntryStackCheck_ptr_ref, __construct_at_GapMove_ptr_ref,
    __construct_at_GeneratorRestoreRegister_ptr_ref, __construct_at_GeneratorStore_ptr_ref,
    __construct_at_GenericAdd_ptr_ref, __construct_at_GenericBitwiseAnd_ptr_ref,
    __construct_at_GenericBitwiseNot_ptr_ref, __construct_at_GenericBitwiseOr_ptr_ref,
    __construct_at_GenericBitwiseXor_ptr_ref, __construct_at_GenericDecrement_ptr_ref,
    __construct_at_GenericDivide_ptr_ref, __construct_at_GenericEqual_ptr_ref,
    __construct_at_GenericExponentiate_ptr_ref, __construct_at_GenericGreaterThanOrEqual_ptr_ref,
    __construct_at_GenericGreaterThan_ptr_ref, __construct_at_GenericIncrement_ptr_ref,
    __construct_at_GenericLessThanOrEqual_ptr_ref, __construct_at_GenericLessThan_ptr_ref,
    __construct_at_GenericModulus_ptr_ref, __construct_at_GenericMultiply_ptr_ref,
    __construct_at_GenericNegate_ptr_ref, __construct_at_GenericShiftLeft_ptr_ref,
    __construct_at_GenericShiftRightLogical_ptr_ref, __construct_at_GenericShiftRight_ptr_ref,
    __construct_at_GenericStrictEqual_ptr_ref, __construct_at_GenericSubtract_ptr_ref,
    __construct_at_GetContinuationPreservedEmbedderData_ptr_ref, __construct_at_GetIterator_ptr_ref,
    __construct_at_GetKeyedGeneric_ptr_ref, __construct_at_GetSecondReturnedValue_ptr_ref,
    __construct_at_GetTemplateObject_ptr_ref, __construct_at_HandleNoHeapWritesInterrupt_ptr_ref,
    __construct_at_HasInPrototypeChain_ptr_ref, __construct_at_HeapConstant_ptr_ref,
    __construct_at_HoleyFloat64Constant_ptr_ref, __construct_at_HoleyFloat64IsUndefinedOrHole_ptr_ref,
    __construct_at_HoleyFloat64ToTagged_ptr_ref, __construct_at_Identity_ptr_ref, __construct_at_InitialValue_ptr_ref,
    __construct_at_Int32AbsWithOverflow_ptr_ref, __construct_at_Int32AddWithOverflow_ptr_ref,
    __construct_at_Int32Add_ptr_ref, __construct_at_Int32BitwiseAnd_ptr_ref, __construct_at_Int32BitwiseNot_ptr_ref,
    __construct_at_Int32BitwiseOr_ptr_ref, __construct_at_Int32BitwiseXor_ptr_ref, __construct_at_Int32Compare_ptr_ref,
    __construct_at_Int32Constant_ptr_ref, __construct_at_Int32CountLeadingZeros_ptr_ref,
    __construct_at_Int32DecrementWithOverflow_ptr_ref, __construct_at_Int32Decrement_ptr_ref,
    __construct_at_Int32DivideWithOverflow_ptr_ref, __construct_at_Int32Divide_ptr_ref,
    __construct_at_Int32IncrementWithOverflow_ptr_ref, __construct_at_Int32Increment_ptr_ref,
    __construct_at_Int32ModulusWithOverflow_ptr_ref, __construct_at_Int32MultiplyOverflownBits_ptr_ref,
    __construct_at_Int32MultiplyWithOverflow_ptr_ref, __construct_at_Int32Multiply_ptr_ref,
    __construct_at_Int32NegateWithOverflow_ptr_ref, __construct_at_Int32ShiftLeft_ptr_ref,
    __construct_at_Int32ShiftRightLogical_ptr_ref, __construct_at_Int32ShiftRight_ptr_ref,
    __construct_at_Int32SubtractWithOverflow_ptr_ref, __construct_at_Int32Subtract_ptr_ref,
    __construct_at_Int32ToBoolean_ptr_ref, __construct_at_Int32ToNumber_ptr_ref, __construct_at_Int32ToString_ptr_ref,
    __construct_at_Int32ToUint8Clamped_ptr_ref, __construct_at_IntPtrConstant_ptr_ref,
    __construct_at_IntPtrToBoolean_ptr_ref, __construct_at_IntPtrToNumber_ptr_ref, __construct_at_JsonContinuation_ptr,
    __construct_at_JumpLoop_ptr_ref, __construct_at_Jump_ptr_ref, __construct_at_LoadContextSlotNoCells_ptr_ref,
    __construct_at_LoadContextSlot_ptr_ref, __construct_at_LoadDataViewByteLength_ptr_ref,
    __construct_at_LoadDataViewDataPointer_ptr_ref, __construct_at_LoadDictionaryField_ptr_ref,
    __construct_at_LoadDoubleConstantTypedArrayElement_ptr_ref, __construct_at_LoadDoubleDataViewElement_ptr_ref,
    __construct_at_LoadDoubleTypedArrayElement_ptr_ref, __construct_at_LoadEnumCacheLength_ptr_ref,
    __construct_at_LoadFixedArrayElement_ptr_ref, __construct_at_LoadFixedDoubleArrayElement_ptr_ref,
    __construct_at_LoadFloat64_ptr_ref, __construct_at_LoadGlobal_ptr_ref,
    __construct_at_LoadHoleyFixedDoubleArrayElement_ptr_ref, __construct_at_LoadInt32DataViewElement_ptr_ref,
    __construct_at_LoadInt32_ptr_ref, __construct_at_LoadNamedFromSuperGeneric_ptr_ref,
    __construct_at_LoadNamedGeneric_ptr_ref, __construct_at_LoadSignedIntConstantTypedArrayElement_ptr_ref,
    __construct_at_LoadSignedIntTypedArrayElement_ptr_ref, __construct_at_LoadTaggedFieldByFieldIndex_ptr_ref,
    __construct_at_LoadTaggedField_ptr_ref, __construct_at_LoadTypedArrayLength_ptr_ref,
    __construct_at_LoadUint32DataViewElement_ptr_ref, __construct_at_LoadUnsignedIntConstantTypedArrayElement_ptr_ref,
    __construct_at_LoadUnsignedIntTypedArrayElement_ptr_ref, __construct_at_LogicalNot_ptr_ref,
    __construct_at_MajorGCForCompilerTesting_ptr_ref, __construct_at_MapPrototypeGetInt32Key_ptr_ref,
    __construct_at_MapPrototypeGet_ptr_ref, __construct_at_MaybeGrowFastElements_ptr_ref,
    __construct_at_MigrateMapIfNeeded_ptr_ref, __construct_at_NewConsString_ptr_ref,
    __construct_at_NumberToString_ptr_ref, __construct_at_ObjectIsArray_ptr_ref, __construct_at_Position_ptr,
    __construct_at_ProcessWasmArgument_ptr_ref, __construct_at_ReduceInterruptBudgetForLoop_ptr_ref,
    __construct_at_ReduceInterruptBudgetForReturn_ptr_ref, __construct_at_RegisterInput_ptr_ref,
    __construct_at_RestLength_ptr_ref, __construct_at_Retain_ptr_ref, __construct_at_Return_ptr_ref,
    __construct_at_ReturnedValue_ptr_ref, __construct_at_RootConstant_ptr_ref,
    __construct_at_SetContinuationPreservedEmbedderData_ptr_ref, __construct_at_SetKeyedGeneric_ptr_ref,
    __construct_at_SetNamedGeneric_ptr_ref, __construct_at_SetPendingMessage_ptr_ref,
    __construct_at_SetPrototypeHas_ptr_ref, __construct_at_SmiConstant_ptr_ref, __construct_at_SmiToString_ptr_ref,
    __construct_at_SnapshotData_ptr, __construct_at_SpillSlotInfo_ptr,
    __construct_at_StoreContextSlotWithWriteBarrier_ptr_ref,
    __construct_at_StoreDoubleConstantTypedArrayElement_ptr_ref, __construct_at_StoreDoubleDataViewElement_ptr_ref,
    __construct_at_StoreDoubleTypedArrayElement_ptr_ref, __construct_at_StoreFixedArrayElementNoWriteBarrier_ptr_ref,
    __construct_at_StoreFixedArrayElementWithWriteBarrier_ptr_ref, __construct_at_StoreFixedDoubleArrayElement_ptr_ref,
    __construct_at_StoreFixedDoubleArrayHole_ptr_ref, __construct_at_StoreFixedHoleyDoubleArrayElement_ptr_ref,
    __construct_at_StoreFloat64ContextCell_ptr_ref, __construct_at_StoreFloat64_ptr_ref,
    __construct_at_StoreGlobal_ptr_ref, __construct_at_StoreInArrayLiteralGeneric_ptr_ref,
    __construct_at_StoreInt32ContextCell_ptr_ref, __construct_at_StoreInt32DataViewElement_ptr_ref,
    __construct_at_StoreInt32_ptr_ref, __construct_at_StoreIntConstantTypedArrayElement_ptr_ref,
    __construct_at_StoreIntTypedArrayElement_ptr_ref, __construct_at_StoreMap_ptr_ref,
    __construct_at_StoreSmiContextCell_ptr_ref, __construct_at_StoreTaggedFieldNoWriteBarrier_ptr_ref,
    __construct_at_StoreTaggedFieldWithWriteBarrier_ptr_ref,
    __construct_at_StoreTrustedPointerFieldWithWriteBarrier_ptr_ref, __construct_at_String16_ptr,
    __construct_at_StringAt_ptr_ref, __construct_at_StringConcat_ptr_ref, __construct_at_StringEqual_ptr_ref,
    __construct_at_StringIndexOf_ptr_ref, __construct_at_StringLength_ptr_ref,
    __construct_at_StringLocaleCompareIntl_ptr_ref, __construct_at_StringSlice_ptr_ref,
    __construct_at_StringSubstring_ptr_ref, __construct_at_Switch_ptr_ref, __construct_at_T_Isolate_ptr_ref_T_43,
    __construct_at_T_OpIndex_ref_BaseData_ref_43, __construct_at_T_OpIndex_ref_Zone_ptr_ref_43,
    __construct_at_T_T_Isolate_ptr_ref_43, __construct_at_T_i32_ref_DoublyThreadedList_ed9f_ref_43,
    __construct_at_T_piecewise_construct_t_ref_tuple_AllocateOp_pt,
    __construct_at_T_piecewise_construct_t_ref_tuple_BasicBlock_pt,
    __construct_at_T_piecewise_construct_t_ref_tuple_BlockIndex_re,
    __construct_at_T_piecewise_construct_t_ref_tuple_OpIndex_ref_r,
    __construct_at_T_piecewise_construct_t_ref_tuple_Phi_ptr_ref_r,
    __construct_at_T_piecewise_construct_t_ref_tuple_u32_ref_ref_t, __construct_at_TaggedCountLeadingZeros_ptr_ref,
    __construct_at_TaggedEqual_ptr_ref, __construct_at_TaggedIndexConstant_ptr_ref,
    __construct_at_TaggedNotEqual_ptr_ref, __construct_at_Tagged_ea67_ptr, __construct_at_TestInstanceOf_ptr_ref,
    __construct_at_TestTypeOf_ptr_ref, __construct_at_TestUndetectable_ptr_ref,
    __construct_at_ThrowIfNotCallable_ptr_ref, __construct_at_ThrowIfNotSuperConstructor_ptr_ref,
    __construct_at_ThrowReferenceErrorIfTdzHole_ptr_ref, __construct_at_ThrowSuperAlreadyCalledIfNotTdzHole_ptr_ref,
    __construct_at_ThrowSuperNotCalledIfTdzHole_ptr_ref, __construct_at_Throw_ptr_ref,
    __construct_at_ToBooleanLogicalNot_ptr_ref, __construct_at_ToBoolean_ptr_ref, __construct_at_ToName_ptr_ref,
    __construct_at_ToNumberOrNumeric_ptr_ref, __construct_at_ToObject_ptr_ref, __construct_at_ToString_ptr_ref,
    __construct_at_TransitionAndStoreArrayElement_ptr_ref, __construct_at_TransitionElementsKindOrCheckMap_ptr_ref,
    __construct_at_TransitionElementsKind_ptr_ref, __construct_at_Trap_ptr_ref,
    __construct_at_TruncateCheckedNumberAsSafeIntToInt32_ptr_ref,
    __construct_at_TruncateCheckedNumberOrOddballToInt32_ptr_ref,
    __construct_at_TruncateFloat64AsSafeIntToInt32_ptr_ref, __construct_at_TruncateFloat64ToInt32_ptr_ref,
    __construct_at_TruncateHoleyFloat64AsSafeIntToInt32_ptr_ref, __construct_at_TruncateHoleyFloat64ToInt32_ptr_ref,
    __construct_at_TruncateUint32ToInt32_ptr_ref, __construct_at_TruncateUnsafeNumberAsSafeIntToInt32_ptr_ref,
    __construct_at_TruncateUnsafeNumberOrOddballToInt32_ptr_ref, __construct_at_TrustedConstant_ptr_ref,
    __construct_at_TurbofanStaticAssert_ptr_ref, __construct_at_Uint32Constant_ptr_ref,
    __construct_at_Uint32ToNumber_ptr_ref, __construct_at_Uint32ToUint8Clamped_ptr_ref,
    __construct_at_UnresolvedForwardRef_ptr, __construct_at_UnsafeFloat64ToHoleyFloat64_ptr_ref,
    __construct_at_UnsafeFloat64ToInt32_ptr_ref, __construct_at_UnsafeHoleyFloat64ToFloat64_ptr_ref,
    __construct_at_UnsafeHoleyFloat64ToInt32_ptr_ref, __construct_at_UnsafeInt32ToUint32_ptr_ref,
    __construct_at_UnsafeNumberOrOddballToFloat64_ptr_ref, __construct_at_UnsafeNumberOrOddballToHoleyFloat64_ptr_ref,
    __construct_at_UnsafeNumberToFloat64_ptr_ref, __construct_at_UnsafeSmiTagFloat64_ptr_ref,
    __construct_at_UnsafeSmiTagHoleyFloat64_ptr_ref, __construct_at_UnsafeSmiTagInt32_ptr_ref,
    __construct_at_UnsafeSmiTagIntPtr_ptr_ref, __construct_at_UnsafeSmiTagUint32_ptr_ref,
    __construct_at_UnsafeSmiUntag_ptr_ref, __construct_at_UnwrapStringWrapper_ptr_ref,
    __construct_at_UpdateJSArrayLength_ptr_ref, __construct_at_VirtualObject_ptr_ref, __construct_at_WasmTag_ptr,
    __construct_at_WasmWrapperHandle_ptr, __construct_at_WeakMapPrototypeGet_ptr_ref, __construct_at_pair_1e97_ptr,
    __construct_at_pair_6e40_ptr, __construct_at_pair_ParallelWorkItem_MutablePage_ptr_ptr,
    __construct_at_pair_const_NodeBase_ptr_NodeInfo_ptr, __construct_at_pair_const_Vector_const_u32_Tree_ptr_ptr,
    __construct_at_string_ptr_i8_array_ref_43, __construct_at_string_ptr_string_view_ref_43, __construct_at_u32_ref,
    __destroy_at_JsonContinuation_ptr, __destroy_at_vector_Chunk_ptr,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{unique_ptr_BasicBlockProfilerData, unique_ptr_TypedSlots};
#[cfg(feature = "v8")]
use crate::lib::__tree::{__tree_const_iterator_19bc, __tree_const_iterator_d5e7, __tree_node_084e, __tree_node_3bdf};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_BasicBlock_ptr_MaybeSnapshot, pair_NodeBase_ptr_Snapshot, pair_const_BlockIndex_035c,
    pair_const_OpIndex_ZoneVector_OpIndex, pair_const_Vector_const_u32_Tree_ptr, pair_const_i32_9ae8,
    pair_const_u32_SmallVector_u8_8,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{
    __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, __Cr_vector_Chunk_c13ac,
    __Cr_vector_Value_ee7f6, vector_PooledPage, vector_PooledVirtualMemory,
};
#[cfg(feature = "v8")]
use crate::lib::forward_list::__forward_list_node;
#[cfg(feature = "v8")]
use crate::lib::regex::sub_match;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
#[cfg(feature = "v8")]
use crate::lib::variant::{variant_ExitCodeT_SignalT, variant_i8_ElementOfImplCorpusType};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::HeapNumberRequest;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::Signature;
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::ThreadIsolation_StlAllocator;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::Assessment;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalence_Bracket;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::osr::OsrHelper;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::compiler_PersistentMap_7814f;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MapMaskAndOr, OffsetListTraits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey, SnapshotTable_Snapshot, SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_0c7b9,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, WordType};
#[cfg(feature = "v8")]
use crate::src::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_fdae7, __construct_at_1d6a,
    __construct_at_90f9, __construct_at_String16_4795, __construct_at_i32_i32_ptr, __construct_at_usize_usize_ptr,
    __destroy_at_EntryBuilder, __destroy_at_String16,
};
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageScript};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::Script;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{
    DirectHandleUnchecked, Handle, Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_4,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::CppgcPlatformAdapter;
#[cfg(feature = "v8")]
use crate::src::heap::memory_measurement::MemoryMeasurement_Request;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::InjectedScript;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_label::BytecodeLabel;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonParser_JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_job::DefaultJobState;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
#[cfg(feature = "v8")]
use crate::src::logging::counters::Counters;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::Recorder;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, Int32AbsWithOverflow, Int32Add,
    Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare,
    Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow, Int32Divide,
    Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply,
    Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight,
    Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString,
    Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop, LoadContextSlot,
    LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas,
    SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole,
    StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric,
    StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement, StoreIntConstantTypedArrayElement,
    StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual,
    StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice, StringSubstring, Switch,
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf,
    TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::{
    RegallocBlockInfo_RegallocLoopInfo, StraightForwardRegisterAllocator_SpillSlotInfo,
};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::JSTypedArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_generator::JSGeneratorObject;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::Module_InState_SourceTextModule_5_6;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::prototype_info::PrototypeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary_Rehash_Entry;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{internal_Tagged_351e1, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, Union_JSObject_bc8a, Union_Smi_HeapNumber_Undefined};
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
#[cfg(feature = "v8")]
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler_MessageDetails;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::ChunkedStream_Chunk;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{Position, ProfileNode};
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_compiler::FilterGroupsCompileVisitor_BFEntry;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Lookaround, Tree};
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test::CodeCacheForTesting;
#[cfg(feature = "v8")]
use crate::src::sandbox::sandbox::DefaultInSandboxAllocator;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::{Deserializer_ReferenceDescriptor, Deserializer_UnresolvedForwardRef};
#[cfg(feature = "v8")]
use crate::src::tasks::operations_barrier::OperationsBarrier;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{Decoder_FullValidationTag, Decoder_NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::WasmDecoder_DecodeLocals_DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModuleWireBytesStorage};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, WasmModuleCompilation_Impl_Resolver,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AdaptiveMap, WasmModule, WasmTag, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::{WasmDispatchTableData, WasmExportedFunction, WasmFuncRef, WasmTagObject};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator, ZoneAllocator, ZoneAllocator_2195, ZoneAllocator_3672, ZoneAllocator_6e76,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis, ZoneAllocator_pair_const_OpIndex_BlockIndex,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocation_result<_Pointer> {
    pub ptr: _Pointer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits<_Alloc> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Alloc>,
}

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_AlignedSpace_19c1b =
    allocator_traits<allocator<flags_internal_FlagOps_AlignedSpace_897_7221b<optional_string>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_AlignedSpace_38224 =
    allocator_traits<allocator<flags_internal_FlagOps_AlignedSpace_897_7221b<usize>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_AlignedSpace_2e40c =
    allocator_traits<allocator<flags_internal_FlagOps_AlignedSpace_897_7221b<Duration>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_AlignedSpace_26597 =
    allocator_traits<allocator<flags_internal_FlagOps_AlignedSpace_897_7221b<TimeBudgetType>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_DecodedLocalEntry_843ac =
    allocator_traits<allocator<WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_DecodedLocalEntry_7bf02 =
    allocator_traits<allocator<WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_Entry_9f9c3 =
    allocator_traits<allocator<SwissNameDictionary_Rehash_Entry<Isolate>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_Entry_ccb62 =
    allocator_traits<allocator<SwissNameDictionary_Rehash_Entry<LocalIsolate>>>;

pub type allocator_traits_allocator_AlignedType_8 = allocator_traits<allocator<AlignedType<8>>>;

pub type allocator_traits_allocator_const_string_ptr = allocator_traits<allocator<*const basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_08d8 = allocator_traits<allocator<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_a3f5 = allocator_traits<allocator<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_f0ef = allocator_traits<allocator<DictionaryEntry<vector_u16>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_IndexValue_ce9a8 = allocator_traits<allocator<SparseArray_IndexValue<i32>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_IndexValue_2810d =
    allocator_traits<allocator<SparseArray_IndexValue<*mut NFA_Thread>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_bool_ptr = allocator_traits<allocator<*mut WalkState<bool>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_bool = allocator_traits<allocator<WalkState<bool>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_i32_ptr = allocator_traits<allocator<*mut WalkState<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_i32 = allocator_traits<allocator<WalkState<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_Frag_ptr = allocator_traits<allocator<*mut WalkState<Frag>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_Frag = allocator_traits<allocator<WalkState<Frag>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_Info_ptr_ptr =
    allocator_traits<allocator<*mut WalkState<*mut Prefilter_Info>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_Info_ptr = allocator_traits<allocator<WalkState<*mut Prefilter_Info>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_9094 = allocator_traits<allocator<*mut WalkState<*mut Regexp>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_WalkState_Regexp_ptr = allocator_traits<allocator<WalkState<*mut Regexp>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_cb1f = allocator_traits<allocator<__forward_list_node<*const AstRawString>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_8b37 = allocator_traits<allocator<__forward_list_node<HeapNumberRequest>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_fe1d =
    allocator_traits<allocator<__forward_list_node<PendingCompilationErrorHandler_MessageDetails>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_11ca = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_a7e2>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1d71 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_a67a>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_f0af = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_a7c8>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_029d = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_639c>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1147 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_ada3>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_2e2a = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_aab3>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_4d1f = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_2dd3>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_cc9e = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_3120>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_e17f = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_f7c6>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_ed8a = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_ed6e>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_dfb6 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_0053>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_3bac = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_0f90>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_8ac8 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_a6ad>>>;

pub type allocator_traits_41b3 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_c957>>>;

pub type allocator_traits_0c17 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_9648>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_7c11 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_df8d>>>;

pub type allocator_traits_830d = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_54df>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b246 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_5227>>>;

pub type allocator_traits_5d22 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_bd3b>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0c82 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_6f99>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_07dc = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_2ed0>>>;

pub type allocator_traits_9ff7 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_5bed>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_3e8a = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_e6e8>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6e4a = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_e118>>>;

pub type allocator_traits_97c1 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_3a4c>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_237e = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_0e35>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_7c23 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_5591>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_3936 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_4254>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_e229 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_57fd>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_446c = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_0906>>>;

pub type allocator_traits_d059 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_425e>>>;

pub type allocator_traits_d9ae = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_7615>>>;

pub type allocator_traits_74c2 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_b13c>>>;

pub type allocator_traits_7029 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_6bfd>>>;

pub type allocator_traits_d3fc = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_4e92>>>;

pub type allocator_traits_7a1d = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_18d6>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_95ac = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_54bb>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0ffe = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_d494>>>;

pub type allocator_traits_3d34 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_5cec>>>;

pub type allocator_traits_17e8 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_d669>>>;

pub type allocator_traits_af2b = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_08ec>>>;

pub type allocator_traits_e35b = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_7511>>>;

pub type allocator_traits_e249 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_e3c2>>>;

pub type allocator_traits_a8ed = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_9506>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_f384 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_6213>>>;

pub type allocator_traits_b88e = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_98e3>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e5b3 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_7fb2>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_958b = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_7c4a>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_7925 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_c54d>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_8cd6 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_eaaf>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5927 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_301c>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_ff63 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_8afb>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_2800 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_2e31>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9eba = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_9a32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_349a = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_55d5>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b84d = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_d457>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_40d2 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_3fde>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_bf50 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_63ff>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0466 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_ebb4>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_fae4 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_3bf9>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1635 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_013d>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_2c55 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_6e32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5bbc = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_0605>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0c70 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_4798>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_ab4f = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_105c>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b950 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_0ddd>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0077 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_be0e>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6557 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_bd3e>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4c2c = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_057e>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_caf8 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_30c1>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_70d0 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_5af7>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_2356 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_c5af>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_aab8 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_9a30>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_962a = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_65cb>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6807 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_911d>>>;

#[cfg(feature = "testing")]
pub type allocator_traits_b487 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_06fd>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_fd16 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_1443>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e3b7 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_f2e5>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_ecc2 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_67c9>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_902a = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_9117>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_fdad = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_7c43>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_18a8 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_4a94>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_2088 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_92b2>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_d352 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_d9d0>>>;

pub type allocator_traits_87c5 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_d24d>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_641b = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_b5c9>>>;

pub type allocator_traits_6f63 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_f514>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_3494 =
    allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_shared_ptr_Worker_void_ptr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4e60 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_29fa>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5d80 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_ab28>>>;

pub type allocator_traits_3d58 = allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_string_void_ptr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e3b4 =
    allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_Handle_HeapObject_void_ptr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_685d =
    allocator_traits<allocator<*mut __hash_node_base<*mut __hash_node_Tagged_NativeContext_void_ptr>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_f7d1 = allocator_traits<allocator<__list_node<CopyableAny>>>;

pub type allocator_traits_5ed0 = allocator_traits<allocator<__list_node<usize>>>;

pub type allocator_traits_02c3 = allocator_traits<allocator<__list_node<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b894 = allocator_traits<allocator<__list_node<tuple_59c5>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_819a = allocator_traits<allocator<__list_node<tuple_ElementOfImplCorpusType_u8>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_ddd8 = allocator_traits<allocator<__list_node<tuple_5bd2>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_edd2 = allocator_traits<allocator<__list_node<tuple_string_CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_f1b3 = allocator_traits<allocator<__list_node<tuple_d73d>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_8600 = allocator_traits<allocator<__list_node<tuple_f893>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_e009 = allocator_traits<allocator<__list_node<tuple_u8_ElementOfImplCorpusType>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5855 = allocator_traits<allocator<__list_node<unique_ptr_BasicBlockProfilerData>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_8403 = allocator_traits<allocator<__list_node<variant_37e9>>>;

pub type allocator_traits_7cab = allocator_traits<allocator<__list_node<vector_u16>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b719 = allocator_traits<allocator<__list_node<MemoryMeasurement_Request>>>;

#[cfg(feature = "mksnapshot")]
pub type allocator_traits_ac24 = allocator_traits<allocator<__list_node<RootIndex>>>;

#[cfg(feature = "builtins")]
pub type allocator_traits_d2f5 = allocator_traits<allocator<__list_node<CodeAssemblerLabel>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_6e03 = allocator_traits<allocator<__list_node<Block>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_82b2 = allocator_traits<allocator<__list_node<DebugSideTableBuilder_EntryBuilder>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_6f41 = allocator_traits<allocator<__list_node<JumpTablePatcher>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_3b36 = allocator_traits<allocator<__list_node<JumpTableRunner>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_d584 = allocator_traits<allocator<__list_node<ThreadWithNewIsolate>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c68e = allocator_traits<allocator<__map_const_iterator<__tree_const_iterator_19bc>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_3ba8 = allocator_traits<allocator<__map_const_iterator<__tree_const_iterator_d5e7>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_1eb9 = allocator_traits<allocator<__map_iterator<__tree_iterator_c53f>>>;

#[cfg(feature = "cctest")]
pub type allocator_traits_6125 = allocator_traits<allocator<__shared_ptr_emplace<MetricsRecorder>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_54bc =
    allocator_traits<allocator<__shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_5961 = allocator_traits<allocator<__shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_c451 = allocator_traits<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>>,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b6f3 = allocator_traits<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>>,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_d0ed = allocator_traits<
    allocator<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_ea18 = allocator_traits<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>>,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_797b = allocator_traits<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>>,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b9f6 = allocator_traits<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>>,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_dc1e = allocator_traits<
    allocator<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>>,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_8c77 = allocator_traits<
    allocator<
        __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_76c6 = allocator_traits<
    allocator<
        __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_691e = allocator_traits<
    allocator<
        __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_3432 = allocator_traits<
    allocator<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_6563 = allocator_traits<
    allocator<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        >,
    >,
>;

#[cfg(feature = "cctest")]
pub type allocator_traits_d444 = allocator_traits<allocator<__shared_ptr_emplace<CustomInSandboxAllocator>>>;

#[cfg(feature = "cctest")]
pub type allocator_traits_6389 = allocator_traits<allocator<__shared_ptr_emplace<DummyAllocator>>>;

#[cfg(feature = "cctest")]
pub type allocator_traits_5254 = allocator_traits<allocator<__shared_ptr_emplace<NullptrAllocator>>>;

#[cfg(feature = "cctest")]
pub type allocator_traits_5296 =
    allocator_traits<allocator<__shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposal_Resolver>>>;

pub type allocator_traits_cf01 = allocator_traits<allocator<__shared_ptr_emplace<bool>>>;

#[cfg(feature = "samples")]
pub type allocator_traits_2342 = allocator_traits<allocator<__shared_ptr_emplace<DefaultPlatform>>>;

#[cfg(feature = "tests")]
pub type allocator_traits_6395 = allocator_traits<allocator<__shared_ptr_emplace<TestPlatform>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_d608 = allocator_traits<allocator<__shared_ptr_emplace<RelativeDateTimeFormatter>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_d3bc = allocator_traits<allocator<__shared_ptr_emplace<LocalizedNumberFormatter>>>;

#[cfg(feature = "redline")]
pub type allocator_traits_ca09 = allocator_traits<allocator<__shared_ptr_emplace<RarityState>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b4f9 = allocator_traits<allocator<__shared_ptr_emplace<tuple_bool_bool>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_40c9 = allocator_traits<allocator<__shared_ptr_emplace<tuple_i32_TestCaseData>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_233c = allocator_traits<allocator<__shared_ptr_emplace<tuple_d5eb>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_402f = allocator_traits<allocator<__shared_ptr_emplace<tuple_ce01>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_6373 = allocator_traits<allocator<__shared_ptr_emplace<tuple_016c>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_bc3b = allocator_traits<allocator<__shared_ptr_emplace<tuple_ParameterType_i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b14a = allocator_traits<allocator<__shared_ptr_emplace<tuple_ValueType_bool_SharedFlag>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_31a6 = allocator_traits<allocator<__shared_ptr_emplace<tuple_ValueType_SharedFlag>>>;

pub type allocator_traits_8bb7 = allocator_traits<allocator<__shared_ptr_emplace<vector_JsType>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9109 = allocator_traits<allocator<__shared_ptr_emplace<__Cr_vector_Chunk_9d677>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e944 = allocator_traits<allocator<__shared_ptr_emplace<__Cr_vector_Chunk_a85c2>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1005 = allocator_traits<allocator<__shared_ptr_emplace<__Cr_vector_Chunk_72ce0>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6740 = allocator_traits<allocator<__shared_ptr_emplace<__Cr_vector_Chunk_c13ac>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_5b9b = allocator_traits<allocator<__shared_ptr_emplace<OnceAction_fn>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_525b =
    allocator_traits<allocator<__shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>>>;

pub type allocator_traits_47e2 = allocator_traits<allocator<__shared_ptr_emplace<usize>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_937a = allocator_traits<allocator<__shared_ptr_emplace<ModuleEmbedderData>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_514f = allocator_traits<allocator<__shared_ptr_emplace<AsyncHooksWrap>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_f876 =
    allocator_traits<allocator<__shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_cfd5 = allocator_traits<allocator<__shared_ptr_emplace<PAInSandboxAllocator>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9ed7 = allocator_traits<allocator<__shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_bdbc = allocator_traits<allocator<__shared_ptr_emplace<WasmStreaming>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_21f0 = allocator_traits<allocator<__shared_ptr_emplace<Worker>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b142 = allocator_traits<allocator<__shared_ptr_emplace<AsyncCompilationResolver>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4596 =
    allocator_traits<allocator<__shared_ptr_emplace<AsyncInstantiateCompileResultResolver>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6f2e = allocator_traits<allocator<__shared_ptr_emplace<CodeCacheForTesting>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c8ea = allocator_traits<allocator<__shared_ptr_emplace<CppgcPlatformAdapter>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0e0c = allocator_traits<allocator<__shared_ptr_emplace<DefaultInSandboxAllocator>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_5f1b = allocator_traits<allocator<__shared_ptr_emplace<DeleteNative>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_2bea =
    allocator_traits<allocator<__shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_37a4 = allocator_traits<allocator<__shared_ptr_emplace<MockTaskRunner>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_24dc = allocator_traits<allocator<__shared_ptr_emplace<Counters>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_139a = allocator_traits<allocator<__shared_ptr_emplace<DeleteCounter>>>;

#[cfg(feature = "testing")]
pub type allocator_traits_a4d0 = allocator_traits<allocator<__shared_ptr_emplace<FrontendChannelImpl>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_d72f = allocator_traits<allocator<__shared_ptr_emplace<FutexManagedObjectWaitList>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_7124 = allocator_traits<allocator<__shared_ptr_emplace<IcuBreakIteratorWithText>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_972e = allocator_traits<allocator<__shared_ptr_emplace<OperationsBarrier>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6be6 = allocator_traits<allocator<__shared_ptr_emplace<WasmDispatchTableData>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_4f5f = allocator_traits<allocator<__shared_ptr_emplace<WithSharedManagedTag>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a05e = allocator_traits<allocator<__shared_ptr_emplace<OsrHelper>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_c27a = allocator_traits<
    allocator<__shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type allocator_traits_3b84 = allocator_traits<allocator<__shared_ptr_emplace<Recorder>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_133e = allocator_traits<allocator<__shared_ptr_emplace<LocationReference>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_1e05 = allocator_traits<allocator<__shared_ptr_emplace<CompileResolver>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_4cf6 = allocator_traits<allocator<__shared_ptr_emplace<MockPlatform_MockTaskRunner>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_2887 = allocator_traits<
    allocator<__shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type allocator_traits_e62b = allocator_traits<allocator<__shared_ptr_emplace<NativeModuleWireBytesStorage>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_3aa8 = allocator_traits<allocator<__shared_ptr_emplace<TestResolver>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_4c40 = allocator_traits<
    allocator<__shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>>,
>;

#[cfg(feature = "unittests")]
pub type allocator_traits_4ef9 = allocator_traits<allocator<__shared_ptr_emplace<EmptyResolver>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_9393 = allocator_traits<
    allocator<__shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MetricsRecorder>>,
>;

#[cfg(feature = "v8")]
pub type allocator_traits_9c1e = allocator_traits<allocator<__shared_ptr_emplace<StreamingDecoder_SectionBuffer>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_c2ce = allocator_traits<allocator<__shared_ptr_emplace<WasmCompileHelper_TestResolver>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_57b8 = allocator_traits<allocator<__shared_ptr_emplace<WasmModule>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_348f = allocator_traits<allocator<__shared_ptr_emplace<WasmModuleCoverageData>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_8972 = allocator_traits<allocator<__shared_ptr_emplace<WasmWrapperHandle>>>;

#[cfg(feature = "fuzzers")]
pub type allocator_traits_e0e0 = allocator_traits<allocator<__shared_ptr_emplace<AsyncFuzzerResolver>>>;

#[cfg(feature = "fuzzers")]
pub type allocator_traits_f9c6 =
    allocator_traits<allocator<__shared_ptr_emplace<crate::test_::fuzzer::wasm::streaming::TestResolver>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9ed3 = allocator_traits<allocator<__shared_ptr_emplace<DefaultForegroundTaskRunner>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_8cba = allocator_traits<allocator<__shared_ptr_emplace<DefaultJobState>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5399 = allocator_traits<allocator<__shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_76a6 = allocator_traits<allocator<__shared_ptr_emplace<InjectedScript>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_cb75 = allocator_traits<allocator<__shared_ptr_emplace<StackFrame>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4ed0 = allocator_traits<allocator<__shared_ptr_emplace<V8DebuggerBarrier>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a63a =
    allocator_traits<allocator<__shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks>>>;

#[cfg(feature = "testing")]
pub type allocator_traits_db7a = allocator_traits<allocator<__shared_ptr_emplace<FuncData>>>;

#[cfg(feature = "testing")]
pub type allocator_traits_cea6 = allocator_traits<allocator<__shared_ptr_emplace<ManagedData>>>;

pub type allocator_traits_2567 = allocator_traits<allocator<__Cr___tree_node_51565<u16>>>;

pub type allocator_traits_087d = allocator_traits<allocator<__Cr___tree_node_51565<f32>>>;

pub type allocator_traits_0544 = allocator_traits<allocator<__Cr___tree_node_51565<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_72bf = allocator_traits<allocator<__Cr___tree_node_51565<RuneRange>>>;

pub type allocator_traits_60d7 = allocator_traits<allocator<__Cr___tree_node_51565<i16>>>;

pub type allocator_traits_e333 = allocator_traits<allocator<__Cr___tree_node_51565<i8>>>;

pub type allocator_traits_2da6 = allocator_traits<allocator<__Cr___tree_node_51565<u8>>>;

pub type allocator_traits_f64e = allocator_traits<allocator<__Cr___tree_node_51565<u32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_bf1a = allocator_traits<allocator<__Cr___tree_node_51565<RpoNumber>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_d12e = allocator_traits<allocator<__Cr___tree_node_51565<OpIndex>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_b079 = allocator_traits<allocator<__Cr___tree_node_51565<SourceId>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_1ed7 = allocator_traits<allocator<__Cr___tree_node_51565<SourcePosition>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_csub_match = allocator_traits<allocator<sub_match<*const i8>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_d24b = allocator_traits<allocator<__Cr_optional_15d95<*const Type>>>;

pub type allocator_traits_allocator_optional_i32 = allocator_traits<allocator<__Cr_optional_15d95<i32>>>;

#[cfg(feature = "testing")]
pub type allocator_traits_d4f3 = allocator_traits<allocator<shared_ptr<ExpectationBase>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_7474 = allocator_traits<allocator<shared_ptr<AsyncHooksWrap>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_3ff8 = allocator_traits<allocator<shared_ptr<BackingStore>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_be88 =
    allocator_traits<allocator<shared_ptr<crate::src::objects::backing_store::BackingStore>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_beb0 = allocator_traits<allocator<shared_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_600f = allocator_traits<allocator<shared_ptr<StreamingDecoder_SectionBuffer>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4793 = allocator_traits<allocator<shared_ptr<AsyncStackTrace>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_shared_ptr_StackFrame = allocator_traits<allocator<shared_ptr<StackFrame>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_30b0 = allocator_traits<allocator<shared_ptr<V8DebuggerScript>>>;

pub type allocator_traits_allocator_string_ptr = allocator_traits<allocator<*mut basic_string<i8>>>;

pub type allocator_traits_allocator_string = allocator_traits<allocator<basic_string<i8>>>;

pub type allocator_traits_allocator_tuple_bool = allocator_traits<allocator<__Cr_tuple_39ed7<bool>>>;

pub type allocator_traits_allocator_tuple_i8 = allocator_traits<allocator<__Cr_tuple_39ed7<i8>>>;

pub type allocator_traits_allocator_tuple_f64 = allocator_traits<allocator<__Cr_tuple_39ed7<f64>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_tuple_CopyableAny = allocator_traits<allocator<__Cr_tuple_39ed7<CopyableAny>>>;

pub type allocator_traits_c93b = allocator_traits<allocator<__Cr_tuple_39ed7<usize>>>;

pub type allocator_traits_allocator_tuple_i32 = allocator_traits<allocator<__Cr_tuple_39ed7<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_tuple_list_CopyableAny =
    allocator_traits<allocator<__Cr_tuple_39ed7<list_CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_00ca = allocator_traits<allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b670 = allocator_traits<allocator<__Cr_tuple_39ed7<list_c801>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_ff4b = allocator_traits<allocator<__Cr_tuple_39ed7<list_24c3>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_f702 = allocator_traits<allocator<__Cr_tuple_39ed7<tuple_fff1>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_1ab5 = allocator_traits<allocator<__Cr_tuple_39ed7<tuple_f893>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_7b2e = allocator_traits<allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_89aa = allocator_traits<allocator<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b623 = allocator_traits<allocator<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_tuple_vector_Module = allocator_traits<allocator<__Cr_tuple_39ed7<vector_Module>>>;

pub type allocator_traits_allocator_tuple_u32 = allocator_traits<allocator<__Cr_tuple_39ed7<u32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_tuple_ModuleGraphSpec =
    allocator_traits<allocator<__Cr_tuple_39ed7<ModuleGraphSpec>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_weak_ptr_NativeModule = allocator_traits<allocator<weak_ptr<NativeModule>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Matcher_Node_ptr = allocator_traits<allocator<Matcher<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_OnceAction_fn_551fb =
    allocator_traits<allocator<OnceAction<__Cr_function_fn_ccfbc>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_39ba =
    allocator_traits<allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c =
    allocator_traits<allocator<OnceAction<__Cr_function_fn_1027a>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_OnceAction_fn_2695a =
    allocator_traits<allocator<OnceAction<__Cr_function_fn_96194>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_OnceAction_fn_51569 =
    allocator_traits<allocator<OnceAction<__Cr_function_fn_3eedd>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_OnceAction_fn_054af =
    allocator_traits<allocator<OnceAction<__Cr_function_fn_d0930>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Global_ArrayBuffer = allocator_traits<allocator<Global<ArrayBuffer>>>;

#[cfg(feature = "testing")]
pub type allocator_traits_allocator_Global_Context = allocator_traits<allocator<Global<Context>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Global_Function = allocator_traits<allocator<Global<Function>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Global_Module = allocator_traits<allocator<Global<Module>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Global_Object = allocator_traits<allocator<Global<Object>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_5125 = allocator_traits<allocator<Global<SharedArrayBuffer>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Global_String_ = allocator_traits<allocator<Global<String_>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Global_Value = allocator_traits<allocator<Global<Value>>>;

#[cfg(feature = "shell")]
pub type allocator_traits_be4d = allocator_traits<allocator<Global<WasmModuleObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Global_Script = allocator_traits<allocator<Global<Script>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Local_String_ = allocator_traits<allocator<Local<String_>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Local_Value = allocator_traits<allocator<Local<Value>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_TracedReference_Object = allocator_traits<allocator<TracedReference<Object>>>;

pub type allocator_traits_allocator_Flags = allocator_traits<allocator<Flags<i32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_UniqueArray_i8 = allocator_traits<allocator<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Vector_const_i8 = allocator_traits<allocator<base_Vector_d161b<i8>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Vector_const_u8 = allocator_traits<allocator<base_Vector_d161b<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_Chunk_d3b97 = allocator_traits<allocator<ChunkedStream_Chunk<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_Chunk_a11ac = allocator_traits<allocator<ChunkedStream_Chunk<u16>>>;

#[cfg(feature = "tests")]
pub type __Cr_allocator_traits_allocator_Chunk_a1296 = allocator_traits<allocator<Collector_Chunk<i8>>>;

#[cfg(feature = "unittests")]
pub type __Cr_allocator_traits_allocator_Chunk_c9432 = allocator_traits<allocator<Collector_Chunk<i32>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_UnresolvedForwardRef_9199d =
    allocator_traits<allocator<Deserializer_UnresolvedForwardRef<Isolate>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_UnresolvedForwardRef_1b332 =
    allocator_traits<allocator<Deserializer_UnresolvedForwardRef<LocalIsolate>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1f35 = allocator_traits<allocator<DirectHandleUnchecked<AccessorInfo>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9442 = allocator_traits<allocator<DirectHandleUnchecked<AccessorPair>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b9f4 = allocator_traits<allocator<DirectHandleUnchecked<BigInt>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9597 = allocator_traits<allocator<DirectHandleUnchecked<ExposedTrustedObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_71cb = allocator_traits<allocator<DirectHandleUnchecked<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_efeb = allocator_traits<allocator<DirectHandleUnchecked<FeedbackVector>>>;

#[cfg(feature = "cctest")]
pub type allocator_traits_97ac = allocator_traits<allocator<DirectHandleUnchecked<FixedArray>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e95c = allocator_traits<allocator<DirectHandleUnchecked<FunctionTemplateInfo>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_0b82 = allocator_traits<allocator<DirectHandleUnchecked<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_7e53 = allocator_traits<allocator<DirectHandleUnchecked<HeapObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c7a4 = allocator_traits<allocator<DirectHandleUnchecked<InstructionStream>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_516f = allocator_traits<allocator<DirectHandleUnchecked<InterceptorInfo>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_f880 = allocator_traits<allocator<DirectHandleUnchecked<InternalizedString>>>;

#[cfg(feature = "tests")]
pub type allocator_traits_585c = allocator_traits<allocator<DirectHandleUnchecked<JSFunction>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4127 = allocator_traits<allocator<DirectHandleUnchecked<JSGeneratorObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_3a95 = allocator_traits<allocator<DirectHandleUnchecked<JSMessageObject>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_c704 = allocator_traits<allocator<DirectHandleUnchecked<JSObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a3a6 = allocator_traits<allocator<DirectHandleUnchecked<JSPromise>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1de4 = allocator_traits<allocator<DirectHandleUnchecked<JSReceiver>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c712 = allocator_traits<allocator<DirectHandleUnchecked<Map>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_86eb =
    allocator_traits<allocator<DirectHandleUnchecked<crate::src::objects::objects::Object>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4d59 =
    allocator_traits<allocator<DirectHandleUnchecked<crate::src::objects::script::Script>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e5ed = allocator_traits<allocator<DirectHandleUnchecked<SourceTextModule>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c793 =
    allocator_traits<allocator<DirectHandleUnchecked<crate::src::objects::string::String_>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_bf36 = allocator_traits<allocator<DirectHandleUnchecked<JSAny>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c90a =
    allocator_traits<allocator<DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a657 = allocator_traits<allocator<DirectHandleUnchecked<WasmTagObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_BytecodeArray = allocator_traits<allocator<Handle<BytecodeArray>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_Code = allocator_traits<allocator<Handle<Code>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Handle_FixedArray = allocator_traits<allocator<Handle<FixedArray>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Handle_HeapNumber = allocator_traits<allocator<Handle<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_HeapObject = allocator_traits<allocator<Handle<HeapObject>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Handle_JSArray = allocator_traits<allocator<Handle<JSArray>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_JSFunction = allocator_traits<allocator<Handle<JSFunction>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_JSObject = allocator_traits<allocator<Handle<JSObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_JSTypedArray = allocator_traits<allocator<Handle<JSTypedArray>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_Map = allocator_traits<allocator<Handle<Map>>>;

#[cfg(feature = "tests")]
pub type allocator_traits_allocator_Handle_Name = allocator_traits<allocator<Handle<Name>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_NativeContext = allocator_traits<allocator<Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_Object =
    allocator_traits<allocator<Handle<crate::src::objects::objects::Object>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_PrototypeInfo = allocator_traits<allocator<Handle<PrototypeInfo>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_ScopeInfo = allocator_traits<allocator<Handle<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Handle_Script =
    allocator_traits<allocator<Handle<crate::src::objects::script::Script>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_753a = allocator_traits<allocator<Handle<SharedFunctionInfo>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Handle_String_ =
    allocator_traits<allocator<Handle<crate::src::objects::string::String_>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_4a17 = allocator_traits<allocator<Handle<Union_JSObject_bc8a>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_caf0 = allocator_traits<allocator<Handle<WasmExportedFunction>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_JsonContinuation_29ba2 =
    allocator_traits<allocator<JsonParser_JsonContinuation<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr_allocator_traits_allocator_JsonContinuation_050f1 =
    allocator_traits<allocator<JsonParser_JsonContinuation<u16>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_LocalUnchecked_Array = allocator_traits<allocator<LocalUnchecked<Array>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_LocalUnchecked_Context = allocator_traits<allocator<LocalUnchecked<Context>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_cbb7 = allocator_traits<allocator<LocalUnchecked<crate::include::v8_data::FixedArray>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_LocalUnchecked_Message = allocator_traits<allocator<LocalUnchecked<Message>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_LocalUnchecked_Module = allocator_traits<allocator<LocalUnchecked<Module>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_LocalUnchecked_Name =
    allocator_traits<allocator<LocalUnchecked<crate::include::v8_primitive::Name>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_LocalUnchecked_Object = allocator_traits<allocator<LocalUnchecked<Object>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_LocalUnchecked_Value = allocator_traits<allocator<LocalUnchecked<Value>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Declaration =
    allocator_traits<allocator<ParserBase_DeclarationParsingResult_Declaration<PreParser>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Tagged_Context =
    allocator_traits<allocator<internal_Tagged_c3d49<crate::src::objects::contexts::Context>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Tagged_FixedArray = allocator_traits<allocator<internal_Tagged_c3d49<FixedArray>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Tagged_Map = allocator_traits<allocator<internal_Tagged_c3d49<Map>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_d78c = allocator_traits<allocator<internal_Tagged_c3d49<SharedFunctionInfo>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Tagged_String_ =
    allocator_traits<allocator<internal_Tagged_c3d49<crate::src::objects::string::String_>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_728c = allocator_traits<allocator<internal_Tagged_351e1<Union_JSObject_bc8a>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Tagged_WeakArrayList =
    allocator_traits<allocator<internal_Tagged_c3d49<WeakArrayList>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_PersistentMap_i32_i32 =
    allocator_traits<allocator<compiler_PersistentMap_7814f<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Float32Type = allocator_traits<allocator<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Float64Type = allocator_traits<allocator<FloatType<64>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_Snapshot = allocator_traits<allocator<SnapshotTable_Snapshot<ValueType>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_BigInt = allocator_traits<allocator<V<BigInt>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_Boolean = allocator_traits<allocator<V<Boolean>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_HeapObject = allocator_traits<allocator<V<HeapObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_InternalizedString = allocator_traits<allocator<V<InternalizedString>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_Map = allocator_traits<allocator<V<Map>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_Object = allocator_traits<allocator<V<crate::src::objects::objects::Object>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_Smi = allocator_traits<allocator<V<Smi>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_String_ = allocator_traits<allocator<V<crate::src::objects::string::String_>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_da2d = allocator_traits<allocator<V<Union_Smi_HeapNumber_Undefined>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_WasmFuncRef = allocator_traits<allocator<V<WasmFuncRef>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_V_Any = allocator_traits<allocator<V<Any>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Word32Type = allocator_traits<allocator<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_allocator_Word64Type = allocator_traits<allocator<WordType<64>>>;

#[cfg(feature = "torque_base")]
pub type allocator_traits_allocator_Binding_LocalLabel_ptr = allocator_traits<allocator<*mut Binding<LocalLabel>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_allocator_NameMap = allocator_traits<allocator<AdaptiveMap<WireBytesRef>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_442b = allocator_traits<RecyclingZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_b004 = allocator_traits<RecyclingZoneAllocator<__Cr___tree_node_51565<i32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_f74b =
    allocator_traits<RecyclingZoneAllocator<*mut Handle<Module_InState_SourceTextModule_5_6>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b058 = allocator_traits<RecyclingZoneAllocator<Handle<Module_InState_SourceTextModule_5_6>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_259a = allocator_traits<RecyclingZoneAllocator<*mut Handle<TrustedObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5091 = allocator_traits<RecyclingZoneAllocator<Handle<TrustedObject>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_54f5 = allocator_traits<RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<bool>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9439 = allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<bool>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a7b4 =
    allocator_traits<RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<*const ValueNode>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1ac4 = allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<*const ValueNode>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_6fa0 = allocator_traits<RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_4450 = allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<i32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_bf6d =
    allocator_traits<RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_077e = allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c307 = allocator_traits<
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<crate::src::compiler::turboshaft::types::Type>>,
>;

#[cfg(feature = "v8")]
pub type allocator_traits_9367 =
    allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<crate::src::compiler::turboshaft::types::Type>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1b13 =
    allocator_traits<RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_1574 = allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6be1 = allocator_traits<RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<ValueType>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_dbb2 = allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<ValueType>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_551c =
    allocator_traits<RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<bool>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c927 = allocator_traits<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<bool>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a629 =
    allocator_traits<RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_927a =
    allocator_traits<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_440b =
    allocator_traits<RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<i32>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_5345 = allocator_traits<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<i32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_855e =
    allocator_traits<RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_8d80 =
    allocator_traits<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_152b = allocator_traits<
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<crate::src::compiler::turboshaft::types::Type>>,
>;

#[cfg(feature = "v8")]
pub type allocator_traits_8e71 = allocator_traits<
    RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<crate::src::compiler::turboshaft::types::Type>>,
>;

#[cfg(feature = "v8")]
pub type allocator_traits_34bd =
    allocator_traits<RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_757a =
    allocator_traits<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_bab2 =
    allocator_traits<RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_26cc =
    allocator_traits<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<ValueType>>>;

pub type allocator_traits_056b = allocator_traits<StrongRootAllocator<__list_node<usize>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_ZoneAllocator_AlignedType_8 = allocator_traits<ZoneAllocator<AlignedType<8>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_39ec =
    allocator_traits<ZoneAllocator<__forward_list_node<Handle_InState_SourceTextModule_4>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b277 =
    allocator_traits<ZoneAllocator<__forward_list_node<Handle_InState_SourceTextModule_2>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_cb3f = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_c253>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5b3c = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_e6c1>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_f980 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_4d2b>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_d58d = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_8e58>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_6a1c = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_9eb7>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0070 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_b561>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_ffb4 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_baea>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_371d = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_9076>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_f16e = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_7449>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_9734 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_d8d5>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_b6b0 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_b983>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_34bf = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_4a64>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_8a9b = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_425e>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_287d = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_e137>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5a16 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_8ce2>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c8c6 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_922c>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_f0bc = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_1ab5>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e62a = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_88a8>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_dc46 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_e151>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_839a = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_f43b>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_e46a = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_f869>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_fa33 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_604b>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_380d = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_63f1>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_dfa9 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_4776>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_7b42 = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_b6b4>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_652a = allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_7906>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_02dd =
    allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_Handle_Module_void_ptr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_622b =
    allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_Handle_String__void_ptr>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_5d5e =
    allocator_traits<ZoneAllocator<*mut __hash_node_base<*mut __hash_node_Tagged_SourceTextModule_void_ptr>>>;

#[cfg(feature = "unittests")]
pub type allocator_traits_7d93 = allocator_traits<ZoneAllocator<__list_node<i32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a09d = allocator_traits<ZoneAllocator<__list_node<u32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_c78f = allocator_traits<ZoneAllocator<__list_node<ControlEquivalence_Bracket>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a74d = allocator_traits<ZoneAllocator<__list_node<BytecodeLabel>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_a5f4 = allocator_traits<ZoneAllocator<__list_node<FilterGroupsCompileVisitor_BFEntry>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_387d = allocator_traits<ZoneAllocator<__list_node<*mut Lookaround>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0861 = allocator_traits<ZoneAllocator<__Cr___tree_node_51565<i32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_2f5e = allocator_traits<ZoneAllocator<__Cr___tree_node_51565<u32>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_77a8 = allocator_traits<ZoneAllocator<__Cr___tree_node_51565<RpoNumber>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_0f8f = allocator_traits<ZoneAllocator<__Cr___tree_node_51565<OpIndex>>>;

#[cfg(feature = "v8")]
pub type allocator_traits_ZoneAllocator_V_None_ = allocator_traits<ZoneAllocator<V<None_>>>;

impl<T: Copy> allocator_traits<allocator<T>> {
    #[inline]
    pub unsafe fn __Cr_allocate_T_usize_1ae15(__a: *mut allocator<T>, __n: usize) -> *mut T {
        allocator::<T>::__Cr_allocate_usize_4c8a3(__a, __n)
    }

    #[inline]
    pub unsafe fn __Cr_allocate_T_usize_80731(__a: *mut allocator<T>, __n: usize) -> *mut T {
        allocator::<T>::__Cr_allocate_usize_7a77b(__a, __n)
    }

    #[inline]
    pub unsafe fn __Cr_allocate_T_usize_3aed9(__a: *mut allocator<T>, __n: usize) -> *mut T {
        allocator::<T>::__Cr_allocate_usize_2afb9(__a, __n)
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_T_T_usize_3a201(__a: *mut allocator<T>, __p: *mut T, __n: usize) {
        allocator::<T>::__Cr_deallocate_T_usize_9d1a1(__a, __p, __n);
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_T_T_usize_80f13(__a: *mut allocator<T>, __p: *mut T, __n: usize) {
        allocator::<T>::__Cr_deallocate_T_usize_30ed9(__a, __p, __n);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_19503<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, __Cr_vector_a38e9<V, allocator<V>>>,
        __args: *mut pair<U, __Cr_vector_a38e9<V, allocator<V>>>,
    ) {
        __Cr___construct_at_T_T_43_d0fad::<U, V>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_39e6f<_Tp: Copy>(p1: allocator<T>, __p: *mut _Tp, __args: _Tp) {
        __Cr___construct_at_T_T_43_39fcf::<_Tp>(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_4cfc7(
        p1: allocator<T>,
        __p: *mut CopyableAny,
        __args: *const CopyableAny,
    ) {
        __construct_at_CopyableAny_714f(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_7eac5(
        p1: allocator<T>,
        __p: *mut CopyableAny,
        __args: *mut CopyableAny,
    ) {
        __construct_at_CopyableAny_5543(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_27fe7<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, __Cr_vector_a38e9<V, allocator<V>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_a4859::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_c5461<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, __Cr_unique_ptr_3dab3<V, __Cr_default_delete_b7b17<V>>>,
        __args: U,
        __args_4: *mut __Cr_unique_ptr_3dab3<V, __Cr_default_delete_b7b17<V>>,
    ) {
        __Cr___construct_at_T_T_T_43_c2451::<U, V>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_68acd<U: Copy>(p1: allocator<T>, __p: *mut pair<U, U>, __args: pair<U, U>) {
        __Cr___construct_at_T_T_43_3c81d::<U>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_bf8f5<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, __Cr_map_a2b55<i32, V, __Cr_less_755af<i32>, allocator<pair<i32, V>>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_eea41::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_25213<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, shared_ptr<V>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_74edd::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_856c3<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, __Cr_vector_a38e9<V, allocator<V>>>,
        __args: U,
        __args_4: *mut __Cr_vector_a38e9<V, allocator<V>>,
    ) {
        __Cr___construct_at_T_T_T_43_00307::<U, V>(__p, __args, __args_4);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_6dab5<
        U: Copy,
        V: Copy,
        const N: usize,
        const M: usize,
    >(
        p1: allocator<T>,
        __p: *mut pair<U, base_SmallVector_fb147<V, N>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_6de7b::<U, V, N, M>(
            __p, __args, __args_4, __args_5,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_T_T_piecewise_construct_t_ref_tuple_i32_ref_ref<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<i32, Handle<U>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_aca49::<U>(__p, __args, __args_4, __args_5);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair_const_string_i32_ptr(
        p1: allocator<T>,
        __p: *mut pair_const_string_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_1d6a(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_bc783<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, U>,
        __args: *mut pair<basic_string<i8>, U>,
    ) {
        __Cr___construct_at_T_T_43_b4997::<U>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_b8a59(
        p1: allocator<T>,
        __p: *mut pair_const_string_const_string,
        __args: *const pair_const_string_const_string,
    ) {
        __Cr___construct_at_T_T_43_7fead(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_pair_const_string_string_ptr(
        p1: allocator<T>,
        __p: *mut pair_const_string_const_string,
        __args: *const basic_string<i8>,
        __args_4: *const basic_string<i8>,
    ) {
        __construct_at_90f9(__p, __args, __args_4);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__dacf5<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, __Cr_vector_a38e9<U, allocator<U>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_55d8b::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_string_ref_T_361_4d685<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, U>,
        __args: *const basic_string<i8>,
        __args_4: *const U,
    ) {
        __Cr___construct_at_T_string_ref_T_43_495d3::<U>(__p, __args, __args_4);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_pair_const_string_usize_ptr(
        p1: allocator<T>,
        __p: *mut pair_const_string_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_1e20(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_string_ref_T_361_59c63<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, U>,
        __args: *mut basic_string<i8>,
        __args_4: *mut U,
    ) {
        __Cr___construct_at_T_string_ref_T_43_c50c9::<U>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_92067<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, __Cr_vector_a38e9<V, allocator<V>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_801f7::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_7f4f5<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, basic_string<i8>>,
        __args: *mut pair<U, basic_string<i8>>,
    ) {
        __Cr___construct_at_T_T_43_88331::<U>(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_String16_re_5e7cf<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<String16, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const String16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_String16_ref__875b1::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_7131f<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut shared_ptr<U, V>,
        __args: shared_ptr<U, V>,
    ) {
        __Cr___construct_at_T_T_43_03d7d::<U, V>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_fe785<U: Copy>(
        p1: allocator<T>,
        __p: *mut shared_ptr<U>,
        __args: *mut shared_ptr<U>,
    ) {
        __Cr___construct_at_T_T_43_5f1db::<U>(__p, __args);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_construct_T_string_ptr_string_ref_361_db93b(
        p1: allocator<T>,
        __p: *mut basic_string<i8>,
        __args: *const basic_string<i8>,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_4d227(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_T_string_ptr_string_ref_361_6129b(
        p1: allocator<T>,
        __p: *mut basic_string<i8>,
        __args: *const basic_string<i8>,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_fdae7(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_string_ptr_string_ref_361_1effb(
        p1: allocator<T>,
        __p: *mut basic_string<i8>,
        __args: *mut basic_string<i8>,
    ) {
        __construct_at_string_string_string_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_u32_ptr(p1: allocator<T>, __p: *mut u32, __args: i32) {
        __construct_at_u32_ptr(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_String16_ptr(p1: allocator<T>, __p: *mut String16, __args: *const String16) {
        __construct_at_String16_4795(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_64803(
        p1: allocator<T>,
        __p: *mut tuple_5bd2,
        __args: *const tuple_5bd2,
    ) {
        __construct_at_507a(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_4dbf1(
        p1: allocator<T>,
        __p: *mut tuple_5bd2,
        __args: *mut tuple_5bd2,
    ) {
        __construct_at_8e46(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_8adb3(
        p1: allocator<T>,
        __p: *mut tuple_string_CopyableAny,
        __args: *const tuple_string_CopyableAny,
    ) {
        __construct_at_985a(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_31c23(
        p1: allocator<T>,
        __p: *mut tuple_string_CopyableAny,
        __args: *mut tuple_string_CopyableAny,
    ) {
        __construct_at_df13(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_a1261(
        p1: allocator<T>,
        __p: *mut tuple_d73d,
        __args: *const tuple_d73d,
    ) {
        __construct_at_dff1(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_163ab(
        p1: allocator<T>,
        __p: *mut tuple_d73d,
        __args: *mut tuple_d73d,
    ) {
        __construct_at_b755(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_827cb<U: Copy>(
        p1: allocator<T>,
        __p: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
        __args: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
    ) {
        __Cr___construct_at_T_T_43_eb29f::<U>(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_9f0d5(
        p1: allocator<T>,
        __p: *mut variant_37e9,
        __args: *const variant_37e9,
    ) {
        __construct_at_20c0(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_579bd(
        p1: allocator<T>,
        __p: *mut variant_37e9,
        __args: *mut variant_37e9,
    ) {
        __construct_at_5638(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_26b4f<U: Copy>(
        p1: allocator<T>,
        __p: *mut __Cr_vector_a38e9<U, allocator<U>>,
        __args: *mut __Cr_vector_a38e9<U, allocator<U>>,
    ) {
        __Cr___construct_at_T_T_43_91163::<U>(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_EntryBuilder_ptr(
        p1: allocator<T>,
        __p: *mut DebugSideTableBuilder_EntryBuilder,
        __args: i32,
        __args_4: i32,
        __args_5: *mut __Cr_vector_Value_ee7f6,
    ) {
        __construct_at_EntryBuilder_ptr(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_57261(
        p1: allocator<T>,
        __p: *mut pair_const_string_const_string,
        __args: *const pair_const_string_const_string,
    ) {
        __Cr___construct_at_T_T_43_d2499(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_fe031<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<*const U, *mut V>,
        __args: *mut U,
        __args_4: *mut V,
    ) {
        __Cr___construct_at_T_T_T_43_eecaf::<U, V>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_83ce3<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, U>,
        __args: *const pair<basic_string<i8>, U>,
    ) {
        __Cr___construct_at_T_T_43_7b49b::<U>(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_i8_ptr_ref<_Args1: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, _Args1>,
        __args: *const i8,
        __args_4: *mut _Args1,
    ) {
        __construct_at_i8_ptr_ref::<_Args1>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_T_T_string_ref_string_ref_361(
        p1: allocator<T>,
        __p: *mut pair_const_string_const_string,
        __args: *mut basic_string<i8>,
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_T_string_ref_string_ref_43(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_002fb<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __args: *mut pair<basic_string<i8>, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    ) {
        __Cr___construct_at_T_T_43_742d9::<U>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_string_ref_T_361_fb2d9<_Args1: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, _Args1>,
        __args: *const basic_string<i8>,
        __args_4: *mut _Args1,
    ) {
        __Cr___construct_at_T_string_ref_T_43_b9865::<_Args1>(__p, __args, __args_4);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_construct_T_string_ptr_string_ref_361_3e583(
        p1: allocator<T>,
        __p: *mut basic_string<i8>,
        __args: *mut basic_string<i8>,
    ) {
        crate::src::torque::copies::lib::__memory::construct_at::__construct_at_string_string_string_ptr(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_T_string_ptr_string_view_ref_361(
        p1: allocator<T>,
        __p: *mut basic_string<i8>,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        __construct_at_string_ptr_string_view_ref_43(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_7aa89(
        p1: allocator<T>,
        __p: *mut pair<*mut Isolate, vector_PooledVirtualMemory>,
    ) {
        __Cr___destroy_at_T_58_efe9f(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_12909(p1: allocator<T>, __p: *mut pair<*mut Isolate, vector_PooledPage>) {
        __Cr___destroy_at_T_58_e48cd(__p);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_CopyableAny_ptr(p1: allocator<T>, __p: *mut CopyableAny) { __destroy_at_CopyableAny(__p); }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_d0237<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, __Cr_vector_a38e9<V, allocator<V>>>,
    ) {
        __Cr___destroy_at_T_58_e1303::<U, V>(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_8309b<U: Copy, V: Copy>(
        p1: allocator<T>,
        __p: *mut pair<
            U,
            set<V, __Cr_less_755af<V>, allocator<V>, __Cr___tree_16ad7<V, __Cr_less_755af<V>, allocator<V>>>,
        >,
    ) {
        __Cr___destroy_at_T_58_27d21::<U, V>(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_f17bb<U: Copy, V: Copy>(p1: allocator<T>, __p: *mut pair<U, shared_ptr<V>>) {
        __Cr___destroy_at_T_58_5c081::<U, V>(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_7a123<U: Copy, V: Copy>(p1: allocator<T>, __p: *mut pair<U, Global<V>>) {
        __Cr___destroy_at_T_58_b3c31::<U, V>(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_7636b<U: Copy, V: Copy, const N: usize>(
        p1: allocator<T>,
        __p: *mut pair<U, base_SmallVector_fb147<V, N>>,
    ) {
        __Cr___destroy_at_T_58_45c5b::<U, V, N>(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_e8af5(p1: allocator<T>, __p: *mut pair<i32, String16>) {
        __Cr___destroy_at_T_58_42137(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_52f8b<U: Copy>(p1: allocator<T>, __p: *mut pair<basic_string<i8>, U>) {
        __Cr___destroy_at_T_58_a8363::<U>(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_41fd7(p1: allocator<T>, __p: *mut pair_const_string_const_string) {
        __Cr___destroy_at_T_58_74923(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_2f3f3<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<basic_string<i8>, __Cr_vector_a38e9<U, allocator<U>>>,
    ) {
        __Cr___destroy_at_T_58_ce3b9::<U>(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_477a5<U: Copy>(p1: allocator<T>, __p: *mut pair<U, basic_string<i8>>) {
        __Cr___destroy_at_T_58_bd15d::<U>(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_e2b6f(
        p1: allocator<T>,
        __p: *mut pair<*mut MutablePage, unique_ptr_TypedSlots>,
    ) {
        __Cr___destroy_at_T_58_bebc5(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_d99d5<U: Copy, V: Copy>(p1: allocator<T>, __p: *mut shared_ptr<U, V>) {
        __Cr___destroy_at_T_58_a33a5::<U, V>(__p);
    }

    #[inline]
    pub unsafe fn destroy_string_ptr(p1: allocator<T>, __p: *mut basic_string<i8>) { __destroy_at_string_ptr(__p); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_String16_ptr(p1: allocator<T>, __p: *mut String16) { __destroy_at_String16(__p); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_tuple_5bd2_ptr(p1: allocator<T>, __p: *mut tuple_5bd2) { __destroy_at_c93c(__p); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_tuple_string_CopyableAny_ptr(p1: allocator<T>, __p: *mut tuple_string_CopyableAny) {
        __destroy_at_tuple_string_CopyableAny(__p);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_tuple_d73d_ptr(p1: allocator<T>, __p: *mut tuple_d73d) { __destroy_at_cf42(__p); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_variant_37e9_ptr(p1: allocator<T>, __p: *mut variant_37e9) { __destroy_at_4c7b(__p); }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_1c663<U: Copy>(p1: allocator<T>, __p: *mut __Cr_vector_a38e9<U, allocator<U>>) {
        __Cr___destroy_at_T_58_95701::<U>(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_EntryBuilder_ptr(p1: allocator<T>, __p: *mut DebugSideTableBuilder_EntryBuilder) {
        __destroy_at_EntryBuilder(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_0dd5d<U: Copy>(p1: allocator<T>, __p: *mut pair<U, __Cr_unique_ptr_Task_abff1>) {
        __Cr___destroy_at_T_58_d9b1b::<U>(__p);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_fb3e1(p1: allocator<T>, __p: *mut pair_const_string_Value) {
        __Cr___destroy_at_T_58_7a2c9(__p);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_29a8d(p1: allocator<T>, __p: *mut pair_const_string_JsonValue) {
        __Cr___destroy_at_T_58_a3667(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<RecyclingZoneAllocator<T>> {
    #[inline]
    pub unsafe fn __Cr_allocate_T_usize_5cf85(__a: *mut RecyclingZoneAllocator<T>, __n: usize) -> *mut T {
        RecyclingZoneAllocator::<T>::allocate(__a, __n)
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_T_T_usize_8f731(__a: *mut RecyclingZoneAllocator<T>, __p: *mut T, __n: usize) {
        RecyclingZoneAllocator::<T>::deallocate(__a, __p, __n);
    }
}

impl<T: Copy> allocator_traits<StrongRootAllocator<T>> {
    #[inline]
    pub unsafe fn __Cr_allocate_T_usize_b01f5(__a: *mut StrongRootAllocator<T>, __n: usize) -> *mut T {
        allocator::<T>::__Cr_allocate_usize_4c8a3(__a as *mut allocator<T>, __n)
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_T_T_usize_64ce3(__a: *mut StrongRootAllocator<T>, __p: *mut T, __n: usize) {
        allocator::<T>::__Cr_deallocate_T_usize_9d1a1(__a as *mut allocator<T>, __p, __n);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    allocator_traits<ThreadIsolation_StlAllocator<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>>
{
    #[inline]
    pub unsafe fn __Cr_allocate_T_usize_47e27(
        __a: *mut ThreadIsolation_StlAllocator<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>,
        __n: usize,
    ) -> *mut __Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>> {
        ThreadIsolation_StlAllocator::<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>::allocate(
            __a, __n,
        )
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_T_T_usize_aa195(
        __a: *mut ThreadIsolation_StlAllocator<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>,
        __p: *mut __Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>,
        __n: usize,
    ) {
        ThreadIsolation_StlAllocator::<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>::deallocate(
            __a, __p, __n,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<ZoneAllocator<T>> {
    #[inline]
    pub unsafe fn __Cr_allocate_T_usize_f3f93(__a: *mut ZoneAllocator<T>, __n: usize) -> *mut T {
        ZoneAllocator::<T>::internal_allocate_usize_bbc71(__a, __n)
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_a465f<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        p1: *mut ZoneAllocator<T>,
        __p: *mut pair<U, SnapshotTableKey<V, W, X>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_49297::<U, V, W, X>(
            __p, __args, __args_4, __args_5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_3390b<U: Copy, V: Copy>(
        p1: *mut ZoneAllocator<T>,
        __p: *mut pair<U, ZoneVector<V>>,
        __args: *mut pair<U, ZoneVector<V>>,
    ) {
        __Cr___construct_at_T_T_43_dcccb::<U, V>(__p, __args);
    }
}

impl allocator_traits<allocator<i8>> {
    #[inline]
    pub unsafe fn allocate_at_least_allocator_i8(
        __alloc: *mut allocator<i8>,
        __n: usize,
    ) -> allocation_result<*mut i8> {
        rt::ok!(allocator::<i8>::__Cr_allocate_at_least_usize_79d8c(__alloc, __n))
    }
}

impl allocator_traits<allocator<i32>> {
    #[inline]
    pub unsafe fn allocate_at_least_allocator_i32(
        __alloc: *mut allocator<i32>,
        __n: usize,
    ) -> allocation_result<*mut i32> {
        allocator::<i32>::__Cr_allocate_at_least_usize_f9dfd(__alloc, __n)
    }
}

impl<_Alloc: Copy> allocator_traits<_Alloc> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_17111<T: Copy, _Tp: Copy>(p1: T, __p: *mut _Tp, __args: _Tp) {
        __Cr___construct_at_T_T_43_58845::<_Tp>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_5c3b5<T: Copy, _Tp: Copy>(p1: T, __p: *mut _Tp, __args: *mut _Tp) {
        __Cr___construct_at_T_T_43_03aab::<_Tp>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_6f243<T: Copy, _Tp: Copy>(p1: T, __p: *mut _Tp, __args: *const _Tp) {
        __Cr___construct_at_T_T_43_2bc29::<_Tp>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_564e9<_Tp: Copy>(p1: _Alloc, __p: *mut _Tp) {
        __Cr___construct_at_T_43_96549::<_Tp>(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_i32_ptr<T: Copy>(p1: T, __p: *mut i32) { __construct_at_i32_i32_ptr(__p); }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_c8f6d<T: Copy, U: Copy, V: Copy>(p1: T, __p: *mut *mut U, __args: *mut V) {
        __Cr___construct_at_T_T_43_0639f::<U, V>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_7f207<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<*const U, *const V>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_18331::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_5e231<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, i32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_ed505::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_178b7<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, i32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_a06ab::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_ee42d<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, V>,
        __args: U,
        __args_4: V,
    ) {
        __Cr___construct_at_T_T_T_43_4294d::<U, V>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_357f9<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, V>,
        __args: pair<U, V>,
    ) {
        __Cr___construct_at_T_T_43_15cc9::<U, V>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_a9551<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, V>,
        __args: *mut pair<U, V>,
    ) {
        __Cr___construct_at_T_T_43_cfa29::<U, V>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_f94d9<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, u32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_9f115::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_95cfb<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, u32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_0715b::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_c9cd7<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, usize>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_e5583::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_f683f<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, *mut V>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_8ec03::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_c6d09<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, V>,
        __args: U,
        __args_4: V,
    ) {
        __Cr___construct_at_T_T_T_43_133c3::<U, V>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_T_T_piecewise_construct_t_ref_T_T_361<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, V>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_39ed7<*mut V>,
    ) {
        __construct_at_T_piecewise_construct_t_ref_T_T_43::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_6e60b<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, *mut V>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_70663::<U, V>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_T_T_T_mutrtcvoid_ref_361<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<*mut U, *mut V>,
        __args: *mut U,
        __args_4: *mut *mut rt::c_void,
    ) {
        __construct_at_T_T_mutrtcvoid_ref_43::<U, V>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_c91b3<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, bool>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_07bbb::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_e6b3b<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, bool>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_bc013::<U>(__p, __args, __args_4, __args_5);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_5b25d<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, OpIndex>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const U>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_f4d47::<U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_1211b<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, V>,
        __args: U,
        __args_4: *mut V,
    ) {
        __Cr___construct_at_T_T_T_43_7d0cf::<U, V>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_T_T_T_i32_ref_361<T: Copy, U: Copy>(
        p1: T,
        __p: *mut pair<U, usize>,
        __args: U,
        __args_4: i32,
    ) {
        __construct_at_T_T_i32_ref_43::<U>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_81a7d<T: Copy, U: Copy, V: Copy>(
        p1: T,
        __p: *mut pair<U, V>,
        __args: *const U,
        __args_4: V,
    ) {
        __Cr___construct_at_T_T_T_43_27009::<U, V>(__p, __args, __args_4);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_usize_ptr<T: Copy>(p1: T, __p: *mut usize) { __construct_at_usize_usize_ptr(__p); }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_1df41<T: Copy, _Tp: Copy>(p1: T, __p: *mut _Tp, __args: *mut _Tp) {
        __Cr___construct_at_T_T_43_08219::<_Tp>(__p, __args);
    }

    #[inline]
    pub unsafe fn max_size<T: Copy, U: Copy>(p1: T) -> usize { usize::MAX / size_of::<U>() }

    #[inline]
    pub unsafe fn select_on_container_copy_construction(__a: _Alloc) -> _Alloc { __a }
}

impl allocator_traits<allocator<Payload>> {
    #[inline]
    pub unsafe fn construct_Payload_Payload_0(p1: allocator<Payload>, __p: *mut Payload, __args: *mut Payload) {
        __construct_at_Payload_Payload_Payload_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Payload_Payload_ref_0(p1: allocator<Payload>, __p: *mut Payload, __args: *const Payload) {
        __construct_at_Payload_Payload_ref_Payload_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Payload_0(p1: allocator<Payload>, __p: *mut Payload) { __destroy_at_Payload(__p); }
}

impl<T: Copy> allocator_traits<allocator<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_ed5b5(p1: allocator<*mut T>, __p: *mut *mut T) {
        __Cr___construct_at_T_43_16123::<T>(__p);
    }
}

impl allocator_traits<allocator<u16>> {
    #[inline]
    pub unsafe fn construct_allocator_u16_ref_u16_ptr_361(p1: allocator<u16>, __p: *mut u16) {
        __construct_at_u16_ptr_43(__p);
    }

    #[inline]
    pub unsafe fn construct_allocator_u16_ref_u16_ptr_i8_ref_361(p1: allocator<u16>, __p: *mut u16, __args: i8) {
        __construct_at_u16_ptr_i8_ref_43(__p, __args);
    }
}

impl<T: Copy> allocator_traits<allocator<*const T>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_66225(p1: allocator<*const T>, __p: *mut *const T, __args: *mut T) {
        __Cr___construct_at_T_T_43_8a3a7::<T>(__p, __args);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> allocator_traits<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_63c33(
        p1: allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __p: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __args: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___construct_at_T_T_43_3ab97::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_2ab55(
        p1: allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __p: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        __Cr___construct_at_T_T_43_099d1::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_6c20b(
        p1: allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __p: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        __Cr___destroy_at_T_58_c4af1::<T>(__p);
    }
}

impl allocator_traits<allocator<i32>> {
    #[inline]
    pub unsafe fn construct_allocator_i32_ref(p1: allocator<i32>, __p: *mut i32, __args: u32) {
        __construct_at_i32_ptr(__p, __args);
    }
}

impl<T: Copy> allocator_traits<allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_aeea1(
        p1: allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>,
        __p: *mut pair<T, usize>,
        __args: pair<T, usize>,
    ) {
        __Cr___construct_at_T_T_43_3190f::<T>(__p, __args);
    }
}

impl<T: Copy, U: Copy>
    allocator_traits<
        allocator<
            __hash_node<
                __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_9f6cb(
        p1: allocator<
            __hash_node<
                __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            >,
        >,
        __p: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const T>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_d8aa9::<T, U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_4ab89(
        p1: allocator<
            __hash_node<
                __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            >,
        >,
        __p: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __args: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    ) {
        __Cr___construct_at_T_T_43_b7ca1::<T, U>(__p, __args);
    }
}

impl<T: Copy, U: Copy>
    allocator_traits<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_c22fd(
        p1: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
        __p: *mut pair<T, weak_ptr<U>>,
        __args: *mut pair<T, weak_ptr<U>>,
    ) {
        __Cr___construct_at_T_T_43_47321::<T, U>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_5d65f(
        p1: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
        __p: *mut pair<T, weak_ptr<U>>,
        __args: T,
        __args_4: shared_ptr<U>,
    ) {
        __Cr___construct_at_T_T_T_43_a505d::<T, U>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_0d6ed(
        p1: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
        __p: *mut pair<T, weak_ptr<U>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const T>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_b6307::<T, U>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_c1349(
        p1: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
        __p: *mut pair<T, weak_ptr<U>>,
    ) {
        __Cr___destroy_at_T_58_89ad5::<T, U>(__p);
    }
}

impl allocator_traits<allocator_5c83> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__e4da3(
        p1: allocator_5c83,
        __p: *mut pair_const_string_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_54e57(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    allocator_traits<
        allocator<
            __hash_node<
                __hash_value_type<basic_string<i8>, __Cr_optional_15d95<*mut Binding<T>>>,
                pair<basic_string<i8>, __Cr_optional_15d95<*mut Binding<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__18619(
        p1: allocator<
            __hash_node<
                __hash_value_type<basic_string<i8>, __Cr_optional_15d95<*mut Binding<T>>>,
                pair<basic_string<i8>, __Cr_optional_15d95<*mut Binding<T>>>,
            >,
        >,
        __p: *mut pair<basic_string<i8>, __Cr_optional_15d95<*mut Binding<T>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_4e76b::<T>(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    allocator_traits<
        allocator<
            __hash_node<
                __hash_value_type<
                    Builtin,
                    __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                >,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_Builtin_ref(
        p1: allocator<
            __hash_node<
                __hash_value_type<
                    Builtin,
                    __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                >,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            >,
        >,
        __p: *mut pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        __args: Builtin,
        __args_4: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
    ) {
        __construct_at_Builtin_ref::<T>(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    allocator_traits<
        allocator<
            __hash_node<
                __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_String16_re_591eb(
        p1: allocator<
            __hash_node<
                __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
        __p: *mut pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const String16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_String16_ref__b5d57::<T>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_9b2d5(
        p1: allocator<
            __hash_node<
                __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
        __p: *mut pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        __Cr___destroy_at_T_58_b7a77::<T>(__p);
    }
}

impl<T: Copy>
    allocator_traits<
        allocator<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, T>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_40b8b(
        p1: allocator<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, T>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                >,
            >,
        >,
        __p: *mut __map_const_iterator<
            __tree_const_iterator<
                __value_type<basic_string<i8>, T>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            >,
        >,
    ) {
        __Cr___construct_at_T_43_debe1::<T>(__p);
    }
}

impl<T: Copy>
    allocator_traits<allocator<__Cr___tree_node_c55ed<__value_type<T, basic_string<i8>>, pair<T, basic_string<i8>>>>>
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_ee135(
        p1: allocator<__Cr___tree_node_c55ed<__value_type<T, basic_string<i8>>, pair<T, basic_string<i8>>>>,
        __p: *mut pair<T, basic_string<i8>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const T>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_08a6b::<T>(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    allocator_traits<
        allocator<
            __Cr___tree_node_c55ed<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_b4b1b(
        p1: allocator<
            __Cr___tree_node_c55ed<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>>,
        >,
        __p: *mut pair<T, unique_ptr_InstanceTypeTree>,
        __args: *mut pair<T, unique_ptr_InstanceTypeTree>,
    ) {
        __Cr___construct_at_T_T_43_ae6b5::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_6963f(
        p1: allocator<
            __Cr___tree_node_c55ed<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>>,
        >,
        __p: *mut pair<T, unique_ptr_InstanceTypeTree>,
    ) {
        __Cr___destroy_at_T_58_5edf1::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    allocator_traits<
        allocator<
            __Cr___tree_node_c55ed<
                __value_type<pair_const_string_i32, Global<T>>,
                pair<pair_const_string_i32, Global<T>>,
            >,
        >,
    >
{
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_cc413(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<pair_const_string_i32, Global<T>>,
                pair<pair_const_string_i32, Global<T>>,
            >,
        >,
        __p: *mut pair<pair_const_string_i32, Global<T>>,
        __args: *mut pair<pair_const_string_i32, Global<T>>,
    ) {
        __Cr___construct_at_T_T_43_cfde7::<T>(__p, __args);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_5806f(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<pair_const_string_i32, Global<T>>,
                pair<pair_const_string_i32, Global<T>>,
            >,
        >,
        __p: *mut pair<pair_const_string_i32, Global<T>>,
    ) {
        __Cr___destroy_at_T_58_46b2f::<T>(__p);
    }
}

impl<T: Copy>
    allocator_traits<allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>>
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_string_ref_T_361_86471(
        p1: allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
        __p: *mut pair<basic_string<i8>, T>,
        __args: *const basic_string<i8>,
        __args_4: *mut T,
    ) {
        __Cr___construct_at_T_string_ref_T_43_b4501::<T>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_string_ref_T_361_2618d(
        p1: allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
        __p: *mut pair<basic_string<i8>, T>,
        __args: *mut basic_string<i8>,
        __args_4: *mut T,
    ) {
        __Cr___construct_at_T_string_ref_T_43_6ad1d::<T>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_d637d(
        p1: allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>>,
        __p: *mut pair<basic_string<i8>, T>,
        __args: *mut pair<basic_string<i8>, T>,
    ) {
        __Cr___construct_at_T_T_43_ea8bf::<T>(__p, __args);
    }
}

impl<T: Copy>
    allocator_traits<
        allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, *const T>, pair<basic_string<i8>, *const T>>>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__194d9(
        p1: allocator<
            __Cr___tree_node_c55ed<__value_type<basic_string<i8>, *const T>, pair<basic_string<i8>, *const T>>,
        >,
        __p: *mut pair<basic_string<i8>, *const T>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_df505::<T>(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "redline")]
impl<T: Copy>
    allocator_traits<
        allocator<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_pair_const_string_Entry_ptr(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >,
        __p: *mut pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
        __args: *mut basic_string<i8>,
        __args_4: *mut SelectorRegistry_Entry<T>,
    ) {
        __construct_at_pair_const_string_Entry_ptr::<T>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_Entry_ptr(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
        >,
        __p: *mut pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
    ) {
        __destroy_at_pair_const_string_Entry_ptr::<T>(__p);
    }
}

impl<T: Copy>
    allocator_traits<
        allocator<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__27b65(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >,
        __p: *mut pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_e37a7::<T>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_tuple_string_ref__43939(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >,
        __p: *mut pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_0b461::<T>(__p, __args, __args_4, __args_5);
    }
}

impl<T: Copy, U: Copy> allocator_traits<allocator<__Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_6b63b(
        p1: allocator<__Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>,
        __p: *mut pair<T, U>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut T>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_d5843::<T, U>(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    allocator_traits<
        allocator<
            __Cr___tree_node_c55ed<
                __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_T_T_piecewise_construct_t_ref_tuple_SourceId_re(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
        __p: *mut pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const SourceId>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_SourceId_ref_::<T>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_ab70b(
        p1: allocator<
            __Cr___tree_node_c55ed<
                __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
        __p: *mut pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        __Cr___destroy_at_T_58_f4b79::<T>(__p);
    }
}

impl<T: Copy> allocator_traits<allocator<__Cr_list_f801f<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_71571(
        p1: allocator<__Cr_list_f801f<T, allocator<T>>>,
        __p: *mut __Cr_list_f801f<T, allocator<T>>,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr___construct_at_T_T_43_c9425::<T>(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_55c45(
        p1: allocator<__Cr_list_f801f<T, allocator<T>>>,
        __p: *mut __Cr_list_f801f<T, allocator<T>>,
        __args: *const __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___construct_at_T_T_43_77b6f::<T>(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_6fba5(
        p1: allocator<__Cr_list_f801f<T, allocator<T>>>,
        __p: *mut __Cr_list_f801f<T, allocator<T>>,
        __args: *const __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___construct_at_T_T_43_f6623::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_ffbc1(
        p1: allocator<__Cr_list_f801f<T, allocator<T>>>,
        __p: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr___destroy_at_T_58_2bb2f::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_p_02207(
        p1: allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        __p: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_95ec7::<T>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_T_a23d1(
        p1: allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        __p: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        __args: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        __Cr___construct_at_T_T_43_b02df::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_allocator_pair_const_i32_GapMoveTargets_ref_T_3_39b93(
        p1: allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        __p: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) {
        __Cr___destroy_at_T_58_5f2f3::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator_pair_const_i32_GapMoveTargets> {
    #[inline]
    pub unsafe fn __Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_p_8f9ef(
        p1: allocator_pair_const_i32_GapMoveTargets,
        __p: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_00235(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_allocator_pair_const_i32_GapMoveTargets_ref_T_T_80f81(
        p1: allocator_pair_const_i32_GapMoveTargets,
        __p: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        __args: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) {
        __Cr___construct_at_T_T_43_0a227(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_allocator_pair_const_i32_GapMoveTargets_ref_T_3_caa67(
        p1: allocator_pair_const_i32_GapMoveTargets,
        __p: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) {
        __Cr___destroy_at_T_58_0147b(__p);
    }
}

impl allocator_traits<allocator<pair_const_string_pair_fn_fn>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_allocator_pair_const_string_pair_fn_fn_ref(
        p1: allocator<pair_const_string_pair_fn_fn>,
        __p: *mut pair_const_string_pair_fn_fn,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: tuple_fn_ref_fn_ref,
    ) {
        __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_36d31(__p, __args, __args_4, __args_5);
    }
}

impl<T: Copy> allocator_traits<allocator<pair<basic_string<i8>, T>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_995b3(
        p1: allocator<pair<basic_string<i8>, T>>,
        __p: *mut pair<basic_string<i8>, T>,
        __args: *mut pair<basic_string<i8>, T>,
    ) {
        __Cr___construct_at_T_T_43_09563::<T>(__p, __args);
    }
}

#[cfg(feature = "unittests")]
impl allocator_traits<allocator<pair_const_string_f1fd>> {
    #[inline]
    pub unsafe fn construct_allocator_8405_ref(
        p1: allocator<pair_const_string_f1fd>,
        __p: *mut pair_const_string_f1fd,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_view_ref_c4d50,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_string_view_r(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_allocator_8405_ref(p1: allocator<pair_const_string_f1fd>, __p: *mut pair_const_string_f1fd) {
        __Cr___destroy_at_T_58_9a64d(__p);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<pair_const_u32_SmallVector_u8_8>> {
    #[inline]
    pub unsafe fn construct_allocator_pair_const_u32_SmallVector_u8_8_ref(
        p1: allocator<pair_const_u32_SmallVector_u8_8>,
        __p: *mut pair_const_u32_SmallVector_u8_8,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_u32_ref_ref_t(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize> allocator_traits<allocator<pair<T, base_SmallVector_fb147<U, N>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_fbfa7<const M: usize, const K: usize>(
        p1: allocator<pair<T, base_SmallVector_fb147<U, N>>>,
        __p: *mut pair<T, base_SmallVector_fb147<U, N>>,
        __args: *mut pair<T, base_SmallVector_fb147<U, N>>,
    ) {
        __Cr___construct_at_T_T_43_52823::<T, U, N, M, K>(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator_pair_const_u32_RegallocLoopInfo> {
    #[inline]
    pub unsafe fn __Cr_construct_allocator_pair_const_u32_RegallocLoopInfo_ref_T_7ef11(
        p1: allocator_pair_const_u32_RegallocLoopInfo,
        __p: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
        __args: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
    ) {
        __Cr___construct_at_T_T_43_a01ff(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_allocator_pair_const_u32_RegallocLoopInfo_ref_T_e96b1(
        p1: allocator_pair_const_u32_RegallocLoopInfo,
        __p: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
        __args: u32,
        __args_4: *mut Zone,
    ) {
        __construct_at_u32_ref(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator_pair_const_NodeBase_ptr_NodeInfo> {
    #[inline]
    pub unsafe fn construct_allocator_pair_const_NodeBase_ptr_NodeInfo_ref(
        p1: allocator_pair_const_NodeBase_ptr_NodeInfo,
        __p: *mut pair<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const NodeBase>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_pair_const_NodeBase_ptr_NodeInfo_ptr(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "redline")]
impl allocator_traits<allocator_8b30> {
    #[inline]
    pub unsafe fn construct_allocator_8b30_ref_T_piecewise_construct_t_ref_(
        p1: allocator_8b30,
        __p: *mut pair<*mut Scope, flat_hash_set_string_view_8258>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut Scope>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_Scope_ptr_ref(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_allocator_8b30_ref_T_T_361(
        p1: allocator_8b30,
        __p: *mut pair<*mut Scope, flat_hash_set_string_view_8258>,
        __args: *mut pair<*mut Scope, flat_hash_set_string_view_8258>,
    ) {
        __Cr___construct_at_T_T_43_2bfa7(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_allocator_8b30_ref(
        p1: allocator_8b30,
        __p: *mut pair<*mut Scope, flat_hash_set_string_view_8258>,
    ) {
        __Cr___destroy_at_T_58_b4bb5(__p);
    }
}

impl<T: Copy, U: Copy> allocator_traits<allocator<pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_f184f(
        p1: allocator<pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        __p: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __args: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    ) {
        __Cr___construct_at_T_T_43_a0aa7::<T, U>(__p, __args);
    }
}

impl allocator_traits<allocator<pair_const_string_const_string>> {
    #[inline]
    pub unsafe fn construct_allocator_pair_string_string_ref<const N: usize, const M: usize>(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *const [i8; N],
        __args_4: *const [i8; M],
    ) {
        __construct_at_pair_string_string_ptr::<N, M>(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator_9892> {
    #[inline]
    pub unsafe fn construct_allocator_9892_ref<T: Copy>(
        p1: allocator_9892,
        __p: *mut pair<ParallelWorkItem, *mut MutablePage>,
        __args: ParallelWorkItem,
        __args_4: *mut T,
    ) {
        __construct_at_pair_ParallelWorkItem_MutablePage_ptr_ptr::<T>(__p, __args, __args_4);
    }
}

impl<T: Copy> allocator_traits<allocator<shared_ptr<T>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_25b87(p1: allocator<shared_ptr<T>>, __p: *mut shared_ptr<T>) {
        __Cr___construct_at_T_43_4aae7::<T>(__p);
    }
}

impl allocator_traits_allocator_string {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_allocator_string_ref_string_ptr_i8_ptr_ref_361_dae2b(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *mut i8,
    ) {
        __Cr___construct_at_string_ptr_i8_ptr_ref_43_b15e7(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_allocator_string_ref_string_ptr_i8_array_ref_36<const N: usize>(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *const [i8; N],
    ) {
        __construct_at_string_ptr_i8_array_ref_43::<N>(__p, __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_allocator_string_ref_string_ptr_i8_ptr_ref_361_b2953(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *const i8,
    ) {
        __Cr___construct_at_string_ptr_i8_ptr_ref_43_04af1(__p, __args);
    }
}

impl<T: Copy> allocator_traits<allocator<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_41c51(
        p1: allocator<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
        __p: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        __args: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr___construct_at_T_T_43_b1741::<T>(__p, __args);
    }
}

impl<T: Copy> allocator_traits<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_6709d(
        p1: allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __p: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        __Cr___construct_at_T_43_aef17::<T>(__p);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_98ded(
        p1: allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __p: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __args: *mut T,
    ) {
        __Cr___construct_at_T_T_43_105d5::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_5044d(
        p1: allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __p: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        __Cr___construct_at_T_T_43_1e265::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_62c25(
        p1: allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __p: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        __Cr___destroy_at_T_58_66fe3::<T>(__p);
    }
}

impl<T: Copy> allocator_traits<allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_883c7(
        p1: allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        __p: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        __args: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
    ) {
        __Cr___construct_at_T_T_43_0c375::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_252f3(
        p1: allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        __p: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
    ) {
        __Cr___destroy_at_T_58_32499::<T>(__p);
    }
}

#[cfg(feature = "testing")]
impl allocator_traits<allocator<unique_ptr_SetupGlobalTask>> {
    #[inline]
    pub unsafe fn construct_allocator_unique_ptr_SetupGlobalTask_ref<T: Copy>(
        p1: allocator<unique_ptr_SetupGlobalTask>,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut T,
    ) {
        __construct_at_unique_ptr_SetupGlobalTask_ptr::<T>(__p, __args);
    }
}

impl<T: Copy> allocator_traits<allocator<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_bfeb7(
        p1: allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        __p: *mut __Cr_vector_a38e9<T, allocator<T>>,
        __args: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___construct_at_T_T_43_928a3::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_d3d7f(
        p1: allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        __p: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        __Cr___construct_at_T_43_34b7f::<T>(__p);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_b2a29(
        p1: allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        __p: *mut __Cr_vector_a38e9<T, allocator<T>>,
        __args: *const T,
        __args_4: *const T,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___construct_at_T_T_T_43_fa047::<T>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_1bd07(
        p1: allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        __p: *mut __Cr_vector_a38e9<T, allocator<T>>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        __Cr___construct_at_T_T_43_0f5c5::<T>(__p, __args);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> allocator_traits<allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_e8859(
        p1: allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>>,
        __p: *mut OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>,
        __args: OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>,
    ) {
        __Cr___construct_at_T_T_43_24a75::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_730d7(
        p1: allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>>,
        __p: *mut OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>,
    ) {
        __Cr___destroy_at_T_58_7705f::<T>(__p);
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> allocator_traits<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_allocator_InstantiationInfo_ref_InstantiationIn_cb3e5(
        p1: allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        __p: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        __args: *mut basic_string<i8>,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
        __args_5: *mut Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<U>)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_InstantiationInfo_ptr_string_ref_fn_ref_fn_ref_::<T, U>(
            __p, __args, __args_4, __args_5, __args_6, __args_7,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_allocator_InstantiationInfo_ref_InstantiationIn_5c453(
        p1: allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        __p: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        __args: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    ) {
        __construct_at_InstantiationInfo_ptr_InstantiationInfo_ref_43::<T, U>(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_allocator_InstantiationInfo_ref(
        p1: allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        __p: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    ) {
        __destroy_at_InstantiationInfo_ptr::<T, U>(__p);
    }
}

impl allocator_traits<allocator<u32>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_d5989(p1: allocator<u32>, __p: *mut u32) {
        __Cr___construct_at_T_43_16b49(__p);
    }
}

impl allocator_traits<allocator<u8>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_f9853(p1: allocator<u8>, __p: *mut u8) { __Cr___construct_at_T_43_b0a81(__p); }

    #[inline]
    pub unsafe fn construct_allocator_u8_ref(p1: allocator<u8>, __p: *mut u8, __args: i8) {
        __construct_at_u8_ptr(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<Global<T>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_bebeb(
        p1: allocator<Global<T>>,
        __p: *mut Global<T>,
        __args: *mut Global<T>,
    ) {
        __Cr___construct_at_T_T_43_b8135::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Isolate_ptr_ref(
        p1: allocator<Global<T>>,
        __p: *mut Global<T>,
        __args: *mut crate::include::v8_isolate::Isolate,
        __args_4: Local<T>,
    ) {
        __construct_at_T_Isolate_ptr_ref_T_43::<T>(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_58101(p1: allocator<Global<T>>, __p: *mut Global<T>) {
        __Cr___destroy_at_T_58_a9fdd::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<DiscriminatedUnion_f0d8>> {
    #[inline]
    pub unsafe fn construct_allocator_f53f_ref<_Args0: Copy, const N: usize>(
        p1: allocator<DiscriminatedUnion_f0d8>,
        __p: *mut DiscriminatedUnion_f0d8,
        __args: _Args0,
    ) {
        __construct_at_DiscriminatedUnion_f0d8_ptr::<_Args0, N>(__p, __args);
    }
}

impl allocator_traits<allocator<OS_SharedLibraryAddress>> {
    #[inline]
    pub unsafe fn construct_fe17(
        p1: allocator<OS_SharedLibraryAddress>,
        __p: *mut OS_SharedLibraryAddress,
        __args: *const [i8; 128],
        __args_4: *mut usize,
        __args_5: *const usize,
    ) {
        __construct_at_37c0(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_1d10(
        p1: allocator<OS_SharedLibraryAddress>,
        __p: *mut OS_SharedLibraryAddress,
        __args: *mut OS_SharedLibraryAddress,
    ) {
        __construct_at_4817(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_SharedLibraryAddress_0(
        p1: allocator<OS_SharedLibraryAddress>,
        __p: *mut OS_SharedLibraryAddress,
    ) {
        __destroy_at_SharedLibraryAddress(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<ChunkedStream_Chunk<T>>> {
    #[inline]
    pub unsafe fn construct_allocator_Chunk_ref_Chunk_ptr_T_usize_ref_usize(
        p1: allocator<ChunkedStream_Chunk<T>>,
        __p: *mut ChunkedStream_Chunk<T>,
        __args: *const T,
        __args_4: usize,
        __args_5: usize,
    ) {
        __construct_at_Chunk_ptr_T_usize_ref_usize_ref_43::<T>(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __Cr_construct_allocator_Chunk_ref_Chunk_ptr_Chunk_ref_361_1c269(
        p1: allocator<ChunkedStream_Chunk<T>>,
        __p: *mut ChunkedStream_Chunk<T>,
        __args: *mut ChunkedStream_Chunk<T>,
    ) {
        __Cr___construct_at_Chunk_ptr_Chunk_ref_43_cfd8b::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_ed6bd(
        p1: allocator<ChunkedStream_Chunk<T>>,
        __p: *mut ChunkedStream_Chunk<T>,
    ) {
        __Cr___destroy_at_Chunk_ptr_58_939e7::<T>(__p);
    }
}

#[cfg(feature = "tests")]
impl<T: Copy> allocator_traits<allocator<Collector_Chunk<T>>> {
    #[inline]
    pub unsafe fn __Cr_construct_allocator_Chunk_ref_Chunk_ptr_Chunk_ref_361_90981(
        p1: allocator<Collector_Chunk<T>>,
        __p: *mut Collector_Chunk<T>,
        __args: *mut Collector_Chunk<T>,
    ) {
        __Cr___construct_at_Chunk_ptr_Chunk_ref_43_beebb::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_0e275(
        p1: allocator<Collector_Chunk<T>>,
        __p: *mut Collector_Chunk<T>,
    ) {
        __Cr___destroy_at_Chunk_ptr_58_5fed9::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<CoverageBlock>> {
    #[inline]
    pub unsafe fn construct_allocator_CoverageBlock_ref(
        p1: allocator<CoverageBlock>,
        __p: *mut CoverageBlock,
        __args: i32,
        __args_4: i32,
        __args_5: u32,
    ) {
        __construct_at_CoverageBlock_ptr(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<CoverageScript>> {
    #[inline]
    pub unsafe fn construct_allocator_CoverageScript_ref(
        p1: allocator<CoverageScript>,
        __p: *mut CoverageScript,
        __args: Handle<crate::src::objects::script::Script>,
    ) {
        __construct_at_CoverageScript_ptr(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<Deserializer_UnresolvedForwardRef<T>>> {
    #[inline]
    pub unsafe fn construct_allocator_UnresolvedForwardRef_ref(
        p1: allocator<Deserializer_UnresolvedForwardRef<T>>,
        __p: *mut Deserializer_UnresolvedForwardRef<T>,
        __args: Handle<HeapObject>,
        __args_4: i32,
        __args_5: Deserializer_ReferenceDescriptor<T>,
    ) {
        __construct_at_UnresolvedForwardRef_ptr::<T>(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<DirectHandleUnchecked<T>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_448c3(
        p1: allocator<DirectHandleUnchecked<T>>,
        __p: *mut DirectHandleUnchecked<T>,
    ) {
        __Cr___construct_at_T_43_dfd7d::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<Handle<T>>> {
    #[inline]
    pub unsafe fn construct_T_T_T_Isolate_ptr_ref_361(
        p1: allocator<Handle<T>>,
        __p: *mut Handle<T>,
        __args: internal_Tagged_c3d49<T>,
        __args_4: *mut Isolate,
    ) {
        __construct_at_T_T_Isolate_ptr_ref_43::<T>(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<JsonParser_JsonContinuation<T>>> {
    #[inline]
    pub unsafe fn construct_allocator_JsonContinuation_ref(
        p1: allocator<JsonParser_JsonContinuation<T>>,
        __p: *mut JsonParser_JsonContinuation<T>,
        __args: *mut JsonParser_JsonContinuation<T>,
    ) {
        __construct_at_JsonContinuation_ptr::<T>(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_allocator_JsonContinuation_ref(
        p1: allocator<JsonParser_JsonContinuation<T>>,
        __p: *mut JsonParser_JsonContinuation<T>,
    ) {
        __destroy_at_JsonContinuation_ptr::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<LocalUnchecked<T>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_361_a7c09(p1: allocator<LocalUnchecked<T>>, __p: *mut LocalUnchecked<T>) {
        __Cr___construct_at_T_43_d172d::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<Position>> {
    #[inline]
    pub unsafe fn construct_allocator_Position_ref(
        p1: allocator<Position>,
        __p: *mut Position,
        __args: *mut ProfileNode,
    ) {
        __construct_at_Position_ptr(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits_728c {
    #[inline]
    pub unsafe fn construct_allocator_9bdd_ref<T: Copy>(
        p1: allocator<internal_Tagged_351e1<Union_JSObject_bc8a>>,
        __p: *mut internal_Tagged_351e1<Union_JSObject_bc8a>,
        __args: internal_Tagged_c3d49<T>,
    ) {
        __construct_at_Tagged_ea67_ptr::<T>(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<StraightForwardRegisterAllocator_SpillSlotInfo>> {
    #[inline]
    pub unsafe fn construct_allocator_SpillSlotInfo_ref(
        p1: allocator<StraightForwardRegisterAllocator_SpillSlotInfo>,
        __p: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
        __args: i32,
        __args_4: u32,
        __args_5: bool,
    ) {
        __construct_at_SpillSlotInfo_ptr(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "torque_base")]
impl allocator_traits<allocator<Instruction>> {
    #[inline]
    pub unsafe fn construct_allocator_Instruction_ref(
        p1: allocator<Instruction>,
        __p: *mut Instruction,
        __args: *mut Instruction,
    ) {
        __construct_at_Instruction_ptr(__p, __args);
    }
}

impl<_Tp: Copy> allocator_traits<allocator<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_361_f5341(p1: allocator<_Tp>, __p: *mut _Tp, __args: *const _Tp) {
        __Cr___construct_at_T_T_43_8380b::<_Tp>(__p, __args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_58823<T: Copy>(p1: allocator<_Tp>, __p: *mut _Tp) {
        __Cr___destroy_at_T_58_c62b3::<_Tp, T>(__p);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<WasmTag>> {
    #[inline]
    pub unsafe fn construct_allocator_WasmTag_ref(
        p1: allocator<WasmTag>,
        __p: *mut WasmTag,
        __args: *const Signature<ValueType>,
        __args_4: ModuleTypeIndex,
    ) {
        __construct_at_WasmTag_ptr(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<WasmWrapperHandle>> {
    #[inline]
    pub unsafe fn construct_allocator_WasmWrapperHandle_ref(
        p1: allocator<WasmWrapperHandle>,
        __p: *mut WasmWrapperHandle,
        __args: usize,
        __args_4: usize,
    ) {
        __construct_at_WasmWrapperHandle_ptr(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<DefaultJobState>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_allocator_DefaultJobState_ref_DefaultJobState_p_2158d<T: Copy>(
        p1: allocator<DefaultJobState>,
        __p: *mut DefaultJobState,
        __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __args_5: *mut TaskPriority,
        __args_6: *const usize,
    ) {
        __Cr___construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_01f2f::<T>(
            __p, __args, __args_4, __args_5, __args_6,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_construct_allocator_DefaultJobState_ref_DefaultJobState_p_4d161<T: Copy>(
        p1: allocator<DefaultJobState>,
        __p: *mut DefaultJobState,
        __args: *mut crate::src::libplatform::default_platform::DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __args_5: *mut TaskPriority,
        __args_6: *mut i32,
    ) {
        __Cr___construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_15f17::<T>(
            __p, __args, __args_4, __args_5, __args_6,
        );
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<allocator<String16>> {
    #[inline]
    pub unsafe fn construct_allocator_String16_ref<const N: usize>(
        p1: allocator<String16>,
        __p: *mut String16,
        __args: *const [i8; N],
    ) {
        __construct_at_String16_ptr::<N>(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> allocator_traits<RecyclingZoneAllocator<SnapshotTable_SnapshotData<T, U>>> {
    #[inline]
    pub unsafe fn construct_RecyclingZoneAllocator_SnapshotData_ref(
        p1: *mut RecyclingZoneAllocator<SnapshotTable_SnapshotData<T, U>>,
        __p: *mut SnapshotTable_SnapshotData<T, U>,
        __args: *mut SnapshotTable_SnapshotData<T, U>,
        __args_4: usize,
    ) {
        __construct_at_SnapshotData_ptr::<T, U>(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    allocator_traits<ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>>
{
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_13ff1(
        p1: *mut ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        __p: *mut pair<T, ZoneVector<*mut U>>,
        __args: T,
        __args_4: *mut ZoneVector<*mut U>,
    ) {
        __Cr___construct_at_T_T_T_43_54697::<T, U>(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits_a5f4 {
    #[inline]
    pub unsafe fn construct_ZoneAllocator___list_node_BFEntry_void_ptr_ref<T: Copy>(
        p1: *mut ZoneAllocator<__list_node<FilterGroupsCompileVisitor_BFEntry>>,
        __p: *mut FilterGroupsCompileVisitor_BFEntry,
        __args: *mut T,
    ) {
        __construct_at_BFEntry_ptr::<T>(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> allocator_traits<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn __Cr_construct_T_T_T_T_361_286d3(
        p1: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
        __p: *mut pair<T, U>,
        __args: T,
        __args_4: *const U,
    ) {
        __Cr___construct_at_T_T_T_43_cf0cd::<T, U>(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator_2195> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_2195_ref(
        p1: *mut ZoneAllocator_2195,
        __p: *mut pair_const_Vector_const_u32_Tree_ptr,
        __args: base_Vector_02473<u32>,
        __args_4: *mut Tree,
    ) {
        __construct_at_pair_const_Vector_const_u32_Tree_ptr_ptr(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator<__tree_node_3bdf>> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_4fd5_ref<T: Copy, U: Copy>(
        p1: *mut ZoneAllocator<__tree_node_3bdf>,
        __p: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __args: *mut T,
        __args_4: *mut U,
    ) {
        __construct_at_pair_6e40_ptr::<T, U>(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator<__tree_node_084e>> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_00b9_ref<T: Copy>(
        p1: *mut ZoneAllocator<__tree_node_084e>,
        __p: *mut pair<InstructionOperand, *mut Assessment>,
        __args: pair<InstructionOperand, *mut T>,
    ) {
        __construct_at_pair_1e97_ptr::<T>(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator<pair_const_i32_9ae8>> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_7e77_ref_T_i32_ref_DoublyThreaded(
        p1: *mut ZoneAllocator<pair_const_i32_9ae8>,
        __p: *mut pair_const_i32_9ae8,
        __args: i32,
        __args_4: *mut DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
    ) {
        __construct_at_T_i32_ref_DoublyThreadedList_ed9f_ref_43(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_ZoneAllocator_7e77_ref_T_T_361(
        p1: *mut ZoneAllocator<pair_const_i32_9ae8>,
        __p: *mut pair_const_i32_9ae8,
        __args: *mut pair_const_i32_9ae8,
    ) {
        __Cr___construct_at_T_T_43_ce8d5(__p, __args);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator_6e76> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_6e76_ref(
        p1: *mut ZoneAllocator_6e76,
        __p: *mut pair<*const AllocateOp, *const AllocateOp>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *const AllocateOp>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_AllocateOp_pt(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator<pair_const_BlockIndex_035c>> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_2b35_ref_T_piecewise_construct_t_(
        p1: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        __p: *mut pair_const_BlockIndex_035c,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut BlockIndex>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_BlockIndex_re(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_ZoneAllocator_2b35_ref_T_T_361(
        p1: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        __p: *mut pair_const_BlockIndex_035c,
        __args: *mut pair_const_BlockIndex_035c,
    ) {
        __Cr___construct_at_T_T_43_90ed1(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ZoneAllocator_2b35_ref(
        p1: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        __p: *mut pair_const_BlockIndex_035c,
    ) {
        __Cr___destroy_at_T_58_85ff7(__p);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_9377_ref(
        p1: *mut ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
        __p: *mut pair_const_OpIndex_ZoneVector_OpIndex,
        __args: OpIndex,
        __args_4: *mut Zone,
    ) {
        __construct_at_T_OpIndex_ref_Zone_ptr_ref_43(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9> {
    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_OpIndex_BaseData_ref_T_43435(
        p1: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        __p: *mut pair<OpIndex, BaseData>,
        __args: *mut pair<OpIndex, BaseData>,
    ) {
        __Cr___construct_at_T_T_43_1f871(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_OpIndex_BaseData_ref_T_60575(
        p1: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        __p: *mut pair<OpIndex, BaseData>,
        __args: OpIndex,
        __args_4: *mut BaseData,
    ) {
        __construct_at_T_OpIndex_ref_BaseData_ref_43(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator_pair_const_OpIndex_BlockIndex> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_pair_const_OpIndex_BlockIndex_ref(
        p1: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        __p: *mut pair<OpIndex, BlockIndex>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const OpIndex>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_OpIndex_ref_r(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator_pair_const_Block_ptr_BlockPhis> {
    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_Block_ptr_BlockPhis_re_f52e7(
        p1: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        __p: *mut pair<*mut crate::src::compiler::turboshaft::graph::Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        __args: *mut pair<
            *mut crate::src::compiler::turboshaft::graph::Block,
            TurboshaftGraphBuildingInterface_BlockPhis,
        >,
    ) {
        __Cr___construct_at_T_T_43_bd54d(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_Block_ptr_BlockPhis_re_e1395(
        p1: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        __p: *mut pair<*mut crate::src::compiler::turboshaft::graph::Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        __args: *mut crate::src::compiler::turboshaft::graph::Block,
        __args_4: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) {
        __construct_at_Block_ptr_ref(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_941c_ref(
        p1: *mut ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
        __p: *mut pair_BasicBlock_ptr_MaybeSnapshot,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *mut BasicBlock>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_BasicBlock_pt(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator<pair_NodeBase_ptr_Snapshot>> {
    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__dd141(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Abort,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Abort_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ef86b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AllocateElementsArray,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AllocateElementsArray_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b161d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AllocationBlock,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AllocationBlock_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9e111(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ArgumentsElements,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ArgumentsElements_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__536d1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ArgumentsLength,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ArgumentsLength_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__93c6d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AssertInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AssertInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__199f1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AssertPeeled,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AssertPeeled_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d944d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AssertRangeFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AssertRangeFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f0709(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AssertRangeInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AssertRangeInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ef66f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AssumeMap,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AssumeMap_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6cc89(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut AssumeType,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_AssumeType_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ef79d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BigIntBinaryOperation,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BigIntBinaryOperation_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__65ee9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BigIntCompare,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BigIntCompare_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5f1b3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BigIntNegate,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BigIntNegate_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ec8db(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfFloat64Compare,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfFloat64Compare_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9a559(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfFloat64IsHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfFloat64IsHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ab8d7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfFloat64IsUndefinedOrHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfFloat64IsUndefinedOrHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9532b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfFloat64ToBooleanTrue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfFloat64ToBooleanTrue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9f77d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfHoleyFloat64ToBooleanTrue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfHoleyFloat64ToBooleanTrue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d4343(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfInt32BitwiseAndNonZero,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfInt32BitwiseAndNonZero_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a99b1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfInt32Compare,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfInt32Compare_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__78183(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfInt32ToBooleanTrue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfInt32ToBooleanTrue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4f893(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfIntPtrToBooleanTrue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfIntPtrToBooleanTrue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7df1b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfJSReceiver,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfJSReceiver_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__bbe49(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfReferenceEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfReferenceEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__11785(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfRootConstant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfRootConstant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ae747(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfSmi,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfSmi_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4a819(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfToBooleanTrue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfToBooleanTrue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__83a9f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfTypedArrayBounds,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfTypedArrayBounds_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1d41b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfUint32Compare,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfUint32Compare_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1d1db(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfUndefinedOrNull,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfUndefinedOrNull_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__76c59(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BranchIfUndetectable,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BranchIfUndetectable_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__27f1b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BuiltinStringFromCharCode,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BuiltinStringFromCharCode_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c7e77(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5179f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Call,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Call_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9b7d3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallBuiltin,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallBuiltin_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d5b81(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallForwardVarargs,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallForwardVarargs_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__72c47(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallKnownApiFunction,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallKnownApiFunction_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7194d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallKnownBuiltin,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallKnownBuiltin_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7d5c1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallKnownJSFunction,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallKnownJSFunction_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__24afb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallRuntime,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallRuntime_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__135fb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallSelf,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallSelf_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__93b8d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallWithArrayLike,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallWithArrayLike_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__66b53(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CallWithSpread,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CallWithSpread_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9c4dd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ChangeFloat64ToHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ChangeFloat64ToHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a3bd3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ChangeInt32ToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ChangeInt32ToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d22a9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ChangeInt32ToHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ChangeInt32ToHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7cb67(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ChangeIntPtrToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ChangeIntPtrToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1fedb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ChangeUint32ToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ChangeUint32ToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__33b35(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ChangeUint32ToHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ChangeUint32ToHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f7b6b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckCacheIndicesNotCleared,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckCacheIndicesNotCleared_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2a037(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckConstructResult,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckConstructResult_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0230f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckDerivedConstructResult,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckDerivedConstructResult_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__eaeab(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckDetectableCallable,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckDetectableCallable_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f97f3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckDynamicValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckDynamicValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__75f61(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckFloat64IsSmi,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckFloat64IsSmi_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__71153(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckFloat64SameValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckFloat64SameValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__357c1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckHeapObject,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckHeapObject_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b928f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckHoleyFloat64IsSmi,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckHoleyFloat64IsSmi_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ed9e1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckHoleyFloat64NotHoleOrUndefined,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckHoleyFloat64NotHoleOrUndefined_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8c43b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckHomomorphicMap,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckHomomorphicMap_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5ccf3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckInstanceType,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckInstanceType_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__af519(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckInt32Condition,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckInt32Condition_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9adb5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckInt32IsSmi,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckInt32IsSmi_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8b0fb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckIntPtrIsSmi,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckIntPtrIsSmi_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__025b5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckJSDataViewBounds,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckJSDataViewBounds_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a66bb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckJSReceiverOrNullOrUndefined,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckJSReceiverOrNullOrUndefined_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__16103(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckMaglevType,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckMaglevType_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__cf8df(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckMaps,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckMaps_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f3fef(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckMapsWithAlreadyLoadedMap,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckMapsWithAlreadyLoadedMap_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__73abd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckMapsWithMigration,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckMapsWithMigration_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__79925(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckMapsWithMigrationAndDeopt,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckMapsWithMigrationAndDeopt_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__667c9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckNotHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckNotHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__52851(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckNotUndefined,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckNotUndefined_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__64761(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckNumber,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckNumber_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9ab87(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckSmi,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckSmi_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__cdd9b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8dc1d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckStringOrOddball,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckStringOrOddball_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__fc709(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckStringOrStringWrapper,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckStringOrStringWrapper_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a790b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckSymbol,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckSymbol_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9f905(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckTypedArrayBounds,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckTypedArrayBounds_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__743b7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckTypedArrayValid,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckTypedArrayValid_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7a279(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckUint32IsSmi,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckUint32IsSmi_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__144d3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4f63f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckValueEqualsInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckValueEqualsInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f6459(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckValueEqualsString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckValueEqualsString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3efff(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedFloat64ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedFloat64ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3720b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedFloat64ToSmiSizedInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedFloat64ToSmiSizedInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3c021(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedFloat64ToUint32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedFloat64ToUint32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__67e97(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedHoleyFloat64ToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedHoleyFloat64ToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c48eb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedHoleyFloat64ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedHoleyFloat64ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d21d3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedHoleyFloat64ToSmiSizedInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__bcd01(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedHoleyFloat64ToUint32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedHoleyFloat64ToUint32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6feb1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedInt32ToUint32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedInt32ToUint32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e0b45(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedIntPtrToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedIntPtrToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d5fa1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedIntPtrToUint32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedIntPtrToUint32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ff8c5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedInternalizedString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedInternalizedString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1f337(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedNumberOrOddballToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedNumberOrOddballToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b9333(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedNumberOrOddballToHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedNumberOrOddballToHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6cd0b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedNumberOrOddballToUint8Clamped,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedNumberOrOddballToUint8Clamped_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__55615(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedNumberToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedNumberToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__332f9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedNumberToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedNumberToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__41869(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedObjectToIndex,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedObjectToIndex_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6fc35(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiDecrement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiDecrement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d27af(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiIncrement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiIncrement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__71beb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiSizedInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiSizedInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__86ed5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiTagFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiTagFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d7b45(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiTagHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiTagHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5ece1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiTagInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiTagInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__84fed(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiTagIntPtr,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiTagIntPtr_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__50015(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiTagUint32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiTagUint32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d06c3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedSmiUntag,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedSmiUntag_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__edf69(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckedUint32ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckedUint32ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2e467(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CheckpointedJump,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CheckpointedJump_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b44c1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ConsStringMap,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ConsStringMap_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c082d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ConstantGapMove,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ConstantGapMove_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__42199(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Construct,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Construct_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__868e1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ConstructForwardVarargs,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ConstructForwardVarargs_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__794a5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ConstructWithSpread,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ConstructWithSpread_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__eafc1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ConvertHoleToUndefined,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ConvertHoleToUndefined_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4228d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ConvertReceiver,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ConvertReceiver_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7c11d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateArrayLiteral,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateArrayLiteral_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__fe3dd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateClosure,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateClosure_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2a399(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateFastArrayElements,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateFastArrayElements_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ded25(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateFunctionContext,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateFunctionContext_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6c3a9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateObjectLiteral,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateObjectLiteral_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1a5ed(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateRegExpLiteral,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateRegExpLiteral_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__fe279(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateShallowArrayLiteral,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateShallowArrayLiteral_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1087b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut CreateShallowObjectLiteral,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_CreateShallowObjectLiteral_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2cd9f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Dead,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Dead_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__353b5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut DeadValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_DeadValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__86ef7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut DebugBreak,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_DebugBreak_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b5cc9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut DefineKeyedOwnGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_DefineKeyedOwnGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5f34b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut DefineNamedOwnGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_DefineNamedOwnGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d999f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut DeleteProperty,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_DeleteProperty_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c3261(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Deopt,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Deopt_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__20a93(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut EnsureWritableFastElements,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_EnsureWritableFastElements_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3490d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ExtendPropertiesBackingStore,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ExtendPropertiesBackingStore_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c47b9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut FastCreateClosure,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_FastCreateClosure_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__180e1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Abs,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Abs_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__fb11b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Add,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Add_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0e39b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Compare,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Compare_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__aaa5d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Constant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Constant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5c1b3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64CountLeadingZeros,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64CountLeadingZeros_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b379b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Divide,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Divide_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__661ed(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Exponentiate,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Exponentiate_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4bd4b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Ieee754Binary,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Ieee754Binary_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__03e9d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Ieee754Unary,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Ieee754Unary_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__74849(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Max,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Max_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2b2a5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Min,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Min_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__112f3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Modulus,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Modulus_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__cf599(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Multiply,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Multiply_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__beeeb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Negate,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Negate_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8e9d9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Round,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Round_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__14867(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64RoundToFloat32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64RoundToFloat32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ceb07(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64SameValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64SameValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4714b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64SpeculateSafeAdd,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64SpeculateSafeAdd_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__efa45(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Sqrt,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Sqrt_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__175cd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64Subtract,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64Subtract_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9f411(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64ToBoolean,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64ToBoolean_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__473b3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64ToSilencedFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64ToSilencedFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__eb619(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64ToString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64ToString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c890b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64ToTagged,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64ToTagged_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0065d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Float64ToUint8Clamped,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Float64ToUint8Clamped_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9e773(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ForInNext,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ForInNext_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e0187(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ForInPrepare,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ForInPrepare_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4c9cd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut FulfillPromise,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_FulfillPromise_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__15147(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut FunctionEntryStackCheck,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_FunctionEntryStackCheck_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c9fcf(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GapMove,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GapMove_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9f5f9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GeneratorRestoreRegister,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GeneratorRestoreRegister_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__699fd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GeneratorStore,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GeneratorStore_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__629dd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericAdd,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericAdd_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b3ae1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericBitwiseAnd,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericBitwiseAnd_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__95189(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericBitwiseNot,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericBitwiseNot_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f458d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericBitwiseOr,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericBitwiseOr_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e1651(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericBitwiseXor,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericBitwiseXor_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__eea9b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericDecrement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericDecrement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__51d5d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericDivide,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericDivide_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__577ff(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a788f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericExponentiate,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericExponentiate_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__772ef(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericGreaterThan,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericGreaterThan_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__27503(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericGreaterThanOrEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericGreaterThanOrEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0a873(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericIncrement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericIncrement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6377d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericLessThan,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericLessThan_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__94a77(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericLessThanOrEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericLessThanOrEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1c331(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericModulus,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericModulus_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__19cef(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericMultiply,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericMultiply_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f4a45(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericNegate,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericNegate_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3d813(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericShiftLeft,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericShiftLeft_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d995d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericShiftRight,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericShiftRight_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7be4b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericShiftRightLogical,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericShiftRightLogical_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__58e93(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericStrictEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericStrictEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3cd65(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GenericSubtract,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GenericSubtract_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__26bf3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GetContinuationPreservedEmbedderData,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GetContinuationPreservedEmbedderData_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__82fa5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GetIterator,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GetIterator_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a8977(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GetKeyedGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GetKeyedGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__10a93(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GetSecondReturnedValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GetSecondReturnedValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5abfd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut GetTemplateObject,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_GetTemplateObject_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3fd3f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut HandleNoHeapWritesInterrupt,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_HandleNoHeapWritesInterrupt_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ab6ed(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut HasInPrototypeChain,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_HasInPrototypeChain_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7ddc5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut HeapConstant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_HeapConstant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__42f4f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut HoleyFloat64Constant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_HoleyFloat64Constant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__99a31(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut HoleyFloat64IsUndefinedOrHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_HoleyFloat64IsUndefinedOrHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1e2ad(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut HoleyFloat64ToTagged,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_HoleyFloat64ToTagged_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7f417(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Identity,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Identity_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__25d53(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut InitialValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_InitialValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c2c95(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32AbsWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32AbsWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4f563(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Add,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Add_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4f491(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32AddWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32AddWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a0119(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32BitwiseAnd,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32BitwiseAnd_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a4fb9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32BitwiseNot,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32BitwiseNot_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ddf59(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32BitwiseOr,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32BitwiseOr_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__13e47(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32BitwiseXor,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32BitwiseXor_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8c84d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Compare,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Compare_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0d92b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Constant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Constant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b82c1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32CountLeadingZeros,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32CountLeadingZeros_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__290bd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Decrement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Decrement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__05243(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32DecrementWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32DecrementWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__456cb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Divide,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Divide_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a51b3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32DivideWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32DivideWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1f22f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Increment,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Increment_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1d51b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32IncrementWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32IncrementWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c883b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ModulusWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ModulusWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__21b55(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Multiply,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Multiply_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d9f9b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32MultiplyOverflownBits,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32MultiplyOverflownBits_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__93bcb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32MultiplyWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32MultiplyWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2bb5d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32NegateWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32NegateWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__93f1f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ShiftLeft,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ShiftLeft_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__92311(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ShiftRight,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ShiftRight_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__cdc13(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ShiftRightLogical,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ShiftRightLogical_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8b599(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32Subtract,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32Subtract_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a3dc1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32SubtractWithOverflow,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32SubtractWithOverflow_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__73b47(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ToBoolean,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ToBoolean_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9116f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ToNumber,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ToNumber_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__891a7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ToString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ToString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2676b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Int32ToUint8Clamped,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Int32ToUint8Clamped_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__43963(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut IntPtrConstant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_IntPtrConstant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__48abd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut IntPtrToBoolean,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_IntPtrToBoolean_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__32a7d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut IntPtrToNumber,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_IntPtrToNumber_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__fff8b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Jump,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Jump_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d45c5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut JumpLoop,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_JumpLoop_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0d0e9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadContextSlot,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadContextSlot_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__bee11(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadContextSlotNoCells,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadContextSlotNoCells_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d7a51(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadDataViewByteLength,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadDataViewByteLength_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__94347(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadDataViewDataPointer,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadDataViewDataPointer_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5b759(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadDictionaryField,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadDictionaryField_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2f6a1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadDoubleConstantTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadDoubleConstantTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__bd687(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadDoubleDataViewElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadDoubleDataViewElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d98bd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadDoubleTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadDoubleTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__00e43(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadEnumCacheLength,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadEnumCacheLength_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4f287(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadFixedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadFixedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a8513(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadFixedDoubleArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadFixedDoubleArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__55905(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__39315(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadGlobal,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadGlobal_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__afd95(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadHoleyFixedDoubleArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadHoleyFixedDoubleArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ed3cf(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9f8eb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadInt32DataViewElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadInt32DataViewElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__75427(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadNamedFromSuperGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadNamedFromSuperGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__209f1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadNamedGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadNamedGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2279f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadSignedIntConstantTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadSignedIntConstantTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__64589(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadSignedIntTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadSignedIntTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9b57f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadTaggedField,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadTaggedField_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7bf31(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadTaggedFieldByFieldIndex,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadTaggedFieldByFieldIndex_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e40c1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadTypedArrayLength,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadTypedArrayLength_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f8073(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadUint32DataViewElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadUint32DataViewElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e5977(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadUnsignedIntConstantTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadUnsignedIntConstantTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d3153(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LoadUnsignedIntTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LoadUnsignedIntTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e7dd5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut LogicalNot,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_LogicalNot_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e0d83(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut MajorGCForCompilerTesting,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_MajorGCForCompilerTesting_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0d287(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut MapPrototypeGet,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_MapPrototypeGet_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__165a3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut MapPrototypeGetInt32Key,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_MapPrototypeGetInt32Key_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__bd9a1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut MaybeGrowFastElements,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_MaybeGrowFastElements_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6fc73(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut MigrateMapIfNeeded,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_MigrateMapIfNeeded_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__732df(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut NewConsString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_NewConsString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2b853(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut NumberToString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_NumberToString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d2b8b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ObjectIsArray,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ObjectIsArray_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2769f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ProcessWasmArgument,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ProcessWasmArgument_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__67393(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ReduceInterruptBudgetForLoop,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ReduceInterruptBudgetForLoop_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6b803(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ReduceInterruptBudgetForReturn,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ReduceInterruptBudgetForReturn_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d92cd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut RegisterInput,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_RegisterInput_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2f04d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut RestLength,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_RestLength_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__bf08d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Retain,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Retain_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__54c5f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Return,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Return_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__70ed3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ReturnedValue,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ReturnedValue_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__16913(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut RootConstant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_RootConstant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__19f4b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut SetContinuationPreservedEmbedderData,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_SetContinuationPreservedEmbedderData_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__97ea5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut SetKeyedGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_SetKeyedGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__22913(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut SetNamedGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_SetNamedGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__17499(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut SetPendingMessage,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_SetPendingMessage_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__14c4d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut SetPrototypeHas,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_SetPrototypeHas_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7ead3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut SmiConstant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_SmiConstant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__292af(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut SmiToString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_SmiToString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__620e9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreContextSlotWithWriteBarrier,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreContextSlotWithWriteBarrier_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__db0b5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreDoubleConstantTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreDoubleConstantTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a0343(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreDoubleDataViewElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreDoubleDataViewElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2c42b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreDoubleTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreDoubleTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ea77b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreFixedArrayElementNoWriteBarrier,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreFixedArrayElementNoWriteBarrier_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__eff5f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreFixedArrayElementWithWriteBarrier,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreFixedArrayElementWithWriteBarrier_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a567d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreFixedDoubleArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreFixedDoubleArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__69f7f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreFixedDoubleArrayHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreFixedDoubleArrayHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1efaf(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreFixedHoleyDoubleArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreFixedHoleyDoubleArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__89c75(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3d4a5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreFloat64ContextCell,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreFloat64ContextCell_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4412b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreGlobal,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreGlobal_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__54051(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreInArrayLiteralGeneric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreInArrayLiteralGeneric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__91553(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c8b99(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreInt32ContextCell,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreInt32ContextCell_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ad6c5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreInt32DataViewElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreInt32DataViewElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__73ae7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreIntConstantTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreIntConstantTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3ead3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreIntTypedArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreIntTypedArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b5665(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreMap,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreMap_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__abeed(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreSmiContextCell,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreSmiContextCell_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__909b3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreTaggedFieldNoWriteBarrier,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreTaggedFieldNoWriteBarrier_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__10e4f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreTaggedFieldWithWriteBarrier,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreTaggedFieldWithWriteBarrier_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3c2b3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StoreTrustedPointerFieldWithWriteBarrier,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StoreTrustedPointerFieldWithWriteBarrier_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__fb965(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringAt,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringAt_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__45729(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringConcat,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringConcat_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__91a71(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1275b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringIndexOf,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringIndexOf_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d4e03(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringLength,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringLength_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__352e9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringLocaleCompareIntl,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringLocaleCompareIntl_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__31f21(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringSlice,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringSlice_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__9111f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut StringSubstring,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_StringSubstring_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f18a5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Switch,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Switch_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7357f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TaggedCountLeadingZeros,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TaggedCountLeadingZeros_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__26b5f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TaggedEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TaggedEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ba433(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TaggedIndexConstant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TaggedIndexConstant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c6feb(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TaggedNotEqual,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TaggedNotEqual_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__67bc1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TestInstanceOf,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TestInstanceOf_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7d419(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TestTypeOf,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TestTypeOf_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__be469(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TestUndetectable,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TestUndetectable_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5b0e7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Throw,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Throw_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__69415(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ThrowIfNotCallable,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ThrowIfNotCallable_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__7a1e5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ThrowIfNotSuperConstructor,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ThrowIfNotSuperConstructor_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__15807(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ThrowReferenceErrorIfTdzHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ThrowReferenceErrorIfTdzHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__77ca9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ThrowSuperAlreadyCalledIfNotTdzHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__81b4f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ThrowSuperNotCalledIfTdzHole,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ThrowSuperNotCalledIfTdzHole_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__1f84b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ToBoolean,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ToBoolean_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4c6fd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ToBooleanLogicalNot,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ToBooleanLogicalNot_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8d229(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ToName,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ToName_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__8e1fd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ToNumberOrNumeric,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ToNumberOrNumeric_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__07bcd(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ToObject,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ToObject_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__c9fa5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut ToString,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_ToString_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2b1b1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TransitionAndStoreArrayElement,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TransitionAndStoreArrayElement_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__246e9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TransitionElementsKind,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TransitionElementsKind_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__83eef(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TransitionElementsKindOrCheckMap,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TransitionElementsKindOrCheckMap_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__cd039(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Trap,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Trap_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__ab227(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateCheckedNumberAsSafeIntToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateCheckedNumberAsSafeIntToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0e35d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateCheckedNumberOrOddballToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateCheckedNumberOrOddballToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__e6d95(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateFloat64AsSafeIntToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateFloat64AsSafeIntToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__db643(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateFloat64ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateFloat64ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__61c3d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateHoleyFloat64AsSafeIntToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__66255(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateHoleyFloat64ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateHoleyFloat64ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__78b6f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateUint32ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateUint32ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5e8ed(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateUnsafeNumberAsSafeIntToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b70d9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TruncateUnsafeNumberOrOddballToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TruncateUnsafeNumberOrOddballToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__98de1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TrustedConstant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TrustedConstant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__2f8f9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut TurbofanStaticAssert,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_TurbofanStaticAssert_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__67671(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Uint32Constant,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Uint32Constant_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__72af7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Uint32ToNumber,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Uint32ToNumber_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5c8f9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut Uint32ToUint8Clamped,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_Uint32ToUint8Clamped_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__0a6b9(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeFloat64ToHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeFloat64ToHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__6350d(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeFloat64ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeFloat64ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__fa4a7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeHoleyFloat64ToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeHoleyFloat64ToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__79f35(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeHoleyFloat64ToInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeHoleyFloat64ToInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__b64b1(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeInt32ToUint32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeInt32ToUint32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a2ed3(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeNumberOrOddballToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeNumberOrOddballToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__f742f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeNumberOrOddballToHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeNumberOrOddballToHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__d6d19(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeNumberToFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeNumberToFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__70017(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeSmiTagFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeSmiTagFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__3ab07(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeSmiTagHoleyFloat64,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeSmiTagHoleyFloat64_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__a169f(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeSmiTagInt32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeSmiTagInt32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__dee0b(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeSmiTagIntPtr,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeSmiTagIntPtr_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__75751(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeSmiTagUint32,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeSmiTagUint32_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__5aa11(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnsafeSmiUntag,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnsafeSmiUntag_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__97435(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UnwrapStringWrapper,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UnwrapStringWrapper_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__951a7(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut UpdateJSArrayLength,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_UpdateJSArrayLength_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__4fbf5(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut VirtualObject,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_VirtualObject_ptr_ref(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot__70e81(
        p1: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        __p: *mut pair_NodeBase_ptr_Snapshot,
        __args: *mut WeakMapPrototypeGet,
        __args_4: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        __construct_at_WeakMapPrototypeGet_ptr_ref(__p, __args, __args_4);
    }
}

#[cfg(feature = "v8")]
impl allocator_traits<ZoneAllocator_3672> {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_3672_ref(
        p1: *mut ZoneAllocator_3672,
        __p: *mut pair<*mut ValueNode, *mut ValueNode>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *mut Phi>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_T_piecewise_construct_t_ref_tuple_Phi_ptr_ref_r(__p, __args, __args_4, __args_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<BasicPersistent<T, StrongPersistentPolicy>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_d053b(
        p1: allocator<BasicPersistent<T, StrongPersistentPolicy>>,
        __p: *mut BasicPersistent<T, StrongPersistentPolicy>,
    ) {
        __Cr___destroy_at_T_58_f7edd::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> allocator_traits<allocator<BasicPersistent<T, WeakPersistentPolicy>>> {
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_fc82f(
        p1: allocator<BasicPersistent<T, WeakPersistentPolicy>>,
        __p: *mut BasicPersistent<T, WeakPersistentPolicy>,
    ) {
        __Cr___destroy_at_T_58_5f13d::<T>(__p);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    allocator_traits<
        allocator<__hash_node<__hash_value_type<vector_const_Type_ptr, T>, pair<vector_const_Type_ptr, T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_5c80b(
        p1: allocator<__hash_node<__hash_value_type<vector_const_Type_ptr, T>, pair<vector_const_Type_ptr, T>>>,
        __p: *mut pair<vector_const_Type_ptr, T>,
    ) {
        __Cr___destroy_at_T_58_36b79::<T>(__p);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    allocator_traits<
        allocator<__Cr___tree_node_c55ed<__value_type<pair<i32, String16>, T>, pair<pair<i32, String16>, T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_destroy_T_T_372_10b37(
        p1: allocator<__Cr___tree_node_c55ed<__value_type<pair<i32, String16>, T>, pair<pair<i32, String16>, T>>>,
        __p: *mut pair<pair<i32, String16>, T>,
    ) {
        __Cr___destroy_at_T_58_629db::<T>(__p);
    }
}

impl allocator_traits<allocator_9f89> {
    #[inline]
    pub unsafe fn destroy_84e4(p1: allocator_9f89, __p: *mut pair_const_string_4bbf) { __destroy_at_d9c8(__p); }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    allocator_traits<allocator<__Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_allocator_vector_Chunk_ref(
        p1: allocator<__Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>>,
        __p: *mut __Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>,
    ) {
        __destroy_at_vector_Chunk_ptr::<T>(__p);
    }
}

#[cfg(feature = "torque_base")]
impl allocator_traits<allocator<TorqueMessage>> {
    #[inline]
    pub unsafe fn destroy_allocator_TorqueMessage_ref(p1: allocator<TorqueMessage>, __p: *mut TorqueMessage) {
        __destroy_at_TorqueMessage_ptr(__p);
    }
}
