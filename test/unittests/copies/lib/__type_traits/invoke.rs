// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::experimental::fuzztests::modules_fuzztest::{DefaultExportKind, ModuleGraphSpec};
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_callbacks::{CrashKeySize, GCCallbackFlags, GCType};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, WasmStreaming_ModuleCachingInterface};
use crate::lib::__algorithm::all_of::{
    __all_of_5988_Lambda, __all_of_Lambda, __all_of_Regexp_ptr_ptr_6527_Lambda, __all_of_const_i32_ptr_e180_Lambda,
    __all_of_f1f7_Lambda,
};
use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::find::__find_generic_Lambda;
use crate::lib::__algorithm::generate::generate___wrap_iter_u32_ptr_Lambda_Lambda;
use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_3eedd, __Cr_function_fn_d0930};
use crate::lib::__functional::operations::plus;
use crate::lib::__functional::perfect_forward::__perfect_forward_impl;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_FuzzTestFuzzer;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0, __optional_move_base_tuple_array_i32_4_1,
    __optional_move_base_tuple_i32_i32_vector_u8_0, __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
    __optional_move_base_tuple_string_string_0, __optional_move_base_tuple_vector_i32_i32_0,
    __optional_move_base_vector_i32_0, __optional_move_base_vector_u8_0, optional_array_i32_4, optional_array_u8_16,
    optional_tuple_i32, optional_tuple_string, optional_tuple_u32,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::invoke::{
    __invoke_void_return_wrapper, __invoke_void_return_wrapper_V_Word32_0, __invoke_void_return_wrapper_void_1,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__variant::monostate::monostate;
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, vector_ASTNode, vector_FuzzBinopOp, vector_IRObject, vector_JsType, vector_Nullability,
    vector_ValueType, vector_i16, vector_i32,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::{list_CopyableAny, list_c801, list_tuple_string_CopyableAny};
use crate::lib::set::set_i32;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::third_party::abseil_cpp::absl::random::bernoulli_distribution::bernoulli_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, IntervalOpenOpenTag,
    UniformDistributionWrapper_f64, UniformDistributionWrapper_i32, UniformDistributionWrapper_i8,
    UniformDistributionWrapper_u16, UniformDistributionWrapper_u32, UniformDistributionWrapper_u8,
    UniformDistributionWrapper_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::poisson_distribution::poisson_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::zipf_distribution::zipf_distribution;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, make_from_tuple_1ded_Lambda, make_from_tuple_Lambda,
    make_from_tuple_aae8_Lambda, make_from_tuple_f8c2_Lambda, make_from_tuple_fdb5_Lambda, tuple_1705, tuple_225c,
    tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf, tuple_7de6, tuple_8356,
    tuple_8723, tuple_ConstOrV_Smi_Tagged_Smi, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType_u8, tuple_IntervalClosedClosedTag_i32_i32, tuple_IntervalClosedClosedTag_i8_i8,
    tuple_IntervalClosedClosedTag_u16_u16, tuple_IntervalClosedClosedTag_u32_u32, tuple_IntervalClosedClosedTag_u8_u8,
    tuple_IntervalClosedOpenTag_f64_f64, tuple_IntervalClosedOpenTag_i32_i32, tuple_IntervalClosedOpenTag_i8_i8,
    tuple_IntervalClosedOpenTag_u16_u16, tuple_IntervalClosedOpenTag_u32_u32, tuple_IntervalClosedOpenTag_u8_u8,
    tuple_IntervalOpenClosedTag_f64_f64, tuple_IntervalOpenClosedTag_i32_i32, tuple_IntervalOpenClosedTag_i8_i8,
    tuple_IntervalOpenClosedTag_u16_u16, tuple_IntervalOpenClosedTag_u32_u32, tuple_IntervalOpenClosedTag_u8_u8,
    tuple_V_Float64, tuple_V_Word32, tuple_V_Word32_V_Word32, tuple_V_Word64, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a,
    tuple_array_i32_4, tuple_b38f, tuple_c20e, tuple_c903, tuple_cefd, tuple_d73d, tuple_f64_f64, tuple_f893,
    tuple_fff1, tuple_i32_i32, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_list_i32_list_i32, tuple_set_i32_set_i32, tuple_string_CopyableAny, tuple_string_string, tuple_usize_usize,
    tuple_vector_i32_i32,
};
use crate::lib::variant::{
    __alt, __alt_1_67f6, __alt_1_tuple_list_CopyableAny, __alt_2_56a9, __alt_2_81b2,
    __assignment_5254___generic_assign_dbd6_Lambda, __assignment_a117___generic_assign_5ec1_Lambda,
    __assignment_a117___generic_assign_d70a_Lambda, __ctor_5be1___generic_construct_2e81_Lambda,
    __ctor_5be1___generic_construct_7c08_Lambda, __ctor_659e___generic_construct_db0e_Lambda,
    __ctor_659e___generic_construct_e9f4_Lambda, __ctor_7157___generic_construct_05c6_Lambda,
    __ctor_7157___generic_construct_bcd9_Lambda, __ctor_aca6___generic_construct_1a17_Lambda,
    __ctor_aca6___generic_construct_9479_Lambda, __ctor_c3ab___generic_construct_7013_Lambda,
    __ctor_c3ab___generic_construct_f304_Lambda, __ctor_fefc___generic_construct_30a9_Lambda,
    __ctor_fefc___generic_construct_9641_Lambda, __dtor___destroy_Lambda, __traits_CopyableAny_afc7,
    __traits_FunctionType_17e1, __traits_e027, __traits_monostate_25bd, variant_5f3a, variant_ExitCodeT_SignalT,
};
use crate::src::ast::scopes::DeclarationScope;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler_LogicalAnd_Lambda, CodeStubAssembler_LogicalOr_Lambda};
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, LocationOperand};
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver_Observation, ObservableNodeState};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer_4497, ResolveAll_4861_Lambda, ResolveAll_925a_Lambda, ResolveAll_98a4_Lambda,
    ResolveAll_Lambda, ResolveAll_e147_Lambda,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    ConstOrV, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, V, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer_CreateSubstring_Lambda_2904, MachineLoweringReducer_CreateSubstring_Lambda_2915,
    MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda, MachineLoweringReducer_ReduceNewArray_Lambda,
    MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259,
};
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::scanner::Utf16CharacterStream_AdvanceUntil_Lambda;
use crate::src::torque::ls::json::JsonValue;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, RefTypeKind, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{CodeAssemblerTester_ctor_Lambda_66, CodeAssemblerTester_ctor_Lambda_67};
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTest_FinishModuleCompilation_Lambda, ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786,
    ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277,
    WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda,
};
use crate::test_::unittests::api::gc_callbacks_unittest::{
    GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329,
    GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335,
    GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302,
    GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308,
    GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204,
    GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230,
};
use crate::test_::unittests::api::interceptor_unittest::IndexedIterableToListCallback_Lambda;
use crate::test_::unittests::api::isolate_unittest::{
    IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373,
    IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378,
};
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::base::unique_array_unittest::UniqueArrayTest_Equals_Test_TestBody_Lambda;
use crate::test_::unittests::codegen::code_pages_unittest::{
    CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227,
    CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270, PagesContainsRange_Lambda,
    PagesHasExactPage_Lambda_64, PagesHasExactPage_Lambda_72,
};
use crate::test_::unittests::codegen::code_stub_assembler_unittest::{
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170,
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173,
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda,
};
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::calls_with_arraylike_or_spread_unittest::{
    CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32,
    CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35,
};
use crate::test_::unittests::compiler::code_generator_unittest::{
    CodeGeneratorTester_GetSpillSlot_Lambda, TestEnvironment_AddStackSlots_Lambda,
    TestEnvironment_OperandToStatePosition_Lambda,
};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::compiler::sloppy_equality_unittest::{
    TestSloppyEqualityFactory_JSEqual_Lambda, TestSloppyEqualityFactory_OperatorChange_Lambda_46,
    TestSloppyEqualityFactory_OperatorChange_Lambda_49, TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
    LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
    LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
};
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CountOp_Lambda;
use crate::test_::unittests::compiler::typer_unittest::{
    TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda,
    TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda,
    TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda,
    TyperTest_TestBinaryMonotonicity_Lambda, TyperTest_TestUnaryMonotonicity_Lambda,
};
use crate::test_::unittests::compiler::verify_type_unittest::{
    VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37, VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_2842, __tuple_impl_4bba, __tuple_impl_ca8d, __tuple_impl_d752,
};
use crate::test_::unittests::copies::lib::variant::{
    __ctor_9bd8___generic_construct_0fa4_Lambda, __ctor_9bd8___generic_construct_38be_Lambda,
    __traits_monostate_usize_26d2, variant_09ab,
};
use crate::test_::unittests::copies::src::codegen::code_stub_assembler::{
    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda,
    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda,
    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_04bb;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind, ElementOfImpl_OpKind, ElementOfImpl_ThenSettleKind,
    ElementOfImpl_WasmOpcode, ElementOfImpl_WrapperKind,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237, MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246,
    MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252, MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda,
    MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda,
    MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda,
};
use crate::test_::unittests::execution::unwinder_code_pages_unittest::PagesContainsAddress_Lambda;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
};
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::{
    CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda,
    CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::heap::global_handles_unittest::{
    GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556,
    GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557,
};
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternals_AllocateExternalBackingStore_Test_TestBody_Lambda;
use crate::test_::unittests::inspector::inspector_unittest::{
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953,
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963,
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973,
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983,
};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{ltrim_Lambda, rtrim_Lambda};
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda;
use crate::test_::unittests::libplatform::default_worker_threads_task_runner_unittest::{
    DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234,
    DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238,
    DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242,
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185,
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189,
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193,
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144,
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149,
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43,
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44,
};
use crate::test_::unittests::libsampler::signals_and_mutexes_unittest::{
    SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51,
    SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57,
    SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61,
};
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::TestSequence;
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::{
    SharedSwissTableTests_TestAddAtBoundaries_Lambda, SharedSwissTableTests_TestAllocation_Lambda,
    SharedSwissTableTests_TestAtFullCapacity_Lambda, SharedSwissTableTests_TestBeyondInitialGroup_Lambda,
    SharedSwissTableTests_TestDeleteAtBoundaries_Lambda, SharedSwissTableTests_TestEmpty_Lambda_457,
    SharedSwissTableTests_TestEmpty_Lambda_462, SharedSwissTableTests_TestEmpty_Lambda_473,
    SharedSwissTableTests_TestEmpty_Lambda_477, SharedSwissTableTests_TestEmpty_Lambda_483,
    SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda, SharedSwissTableTests_TestReAddSameKey_Lambda,
    SharedSwissTableTests_TestRehashInplace_Lambda, SharedSwissTableTests_TestResize1_Lambda,
    SharedSwissTableTests_TestResize2_Lambda, SharedSwissTableTests_TestSameH2_Lambda,
    SharedSwissTableTests_TestShrinkOnDelete_Lambda, SharedSwissTableTests_TestShrinkToInitial_Lambda,
    SharedSwissTableTests_TestShrink_Lambda, SharedSwissTableTests_TestSimpleAdd_Lambda,
    SharedSwissTableTests_TestSimpleDelete_Lambda, SharedSwissTableTests_TestSimpleUpdate_Lambda,
    SharedSwissTableTests_TestUpdateAtBoundaries_Lambda,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
    ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
    ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
    ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
    ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
    ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
    ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
    ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
    ValueSerializerTestWithHostObject_ctor_Lambda_3054, ValueSerializerTestWithHostObject_ctor_Lambda_3059,
    ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
};
use crate::test_::unittests::parser::parsing_unittest::{
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13007,
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13041,
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13085,
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13128,
};
use crate::test_::unittests::parser::scanner_streams_unittest::{
    ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
    ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda,
};
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryFlags_Lambda_54, ArbitraryFlags_Lambda_58};
use crate::test_::unittests::torque::ls_message_unittest::{
    LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda,
    LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda,
    LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda,
    LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104,
    LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122,
    LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda,
    LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda,
    LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda,
    LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda,
};
use crate::test_::unittests::wasm::c_wasm_entry_unittest::{
    CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda,
    CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda,
    CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda,
    CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda,
    CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda,
    CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda,
};
use crate::test_::unittests::wasm::compilation_cache_unittest::TestModuleSharingBetweenIsolates_Lambda;
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    AllResultsEqual_Lambda, ArbitraryFloat32_Lambda_279, Float32CrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::{
    RunWasmSimdTest_RunWasmTurbofan_RegressStoreInfoCompareCollision_Test_TestBody_Lambda,
    RunWasmSimdTest_RunWasmTurbofan_ShuffleToS256Load8x8U_Test_TestBody_Lambda,
};
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasm_I32AddOnDifferentRegisters_Lambda, RunWasm_I32DivSOnDifferentRegisters_Lambda,
    RunWasm_I32DivUOnDifferentRegisters_Lambda, RunWasm_I32MulOnDifferentRegisters_Lambda,
    RunWasm_I32RemSOnDifferentRegisters_Lambda, RunWasm_I32RemUOnDifferentRegisters_Lambda,
    RunWasm_I32ShlOnDifferentRegisters_Lambda, RunWasm_I32ShrSOnDifferentRegisters_Lambda,
    RunWasm_I32ShrUOnDifferentRegisters_Lambda, RunWasm_I32SubOnDifferentRegisters_Lambda,
    RunWasm_I64AddOnDifferentRegisters_Lambda, RunWasm_I64DivSOnDifferentRegisters_Lambda,
    RunWasm_I64DivUOnDifferentRegisters_Lambda, RunWasm_I64MulOnDifferentRegisters_Lambda,
    RunWasm_I64RemSOnDifferentRegisters_Lambda, RunWasm_I64RemUOnDifferentRegisters_Lambda,
    RunWasm_I64ShlOnDifferentRegisters_Lambda, RunWasm_I64ShrSOnDifferentRegisters_Lambda,
    RunWasm_I64ShrUOnDifferentRegisters_Lambda, RunWasm_I64SubOnDifferentRegisters_Lambda,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimd_Lambda_653, FuzzExtMulPairwiseTree, Lambda, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    GetValidCompiledModuleBytes_Lambda, RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410,
    RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414,
    RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312,
    RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316,
    RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834,
    RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439,
    RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448, RunStream_TestHardCachingThreshold_Lambda,
    RunStream_TestIncrementalCaching_Lambda, RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625,
    RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda, StreamTester_FinishStreamWithCachedModuleBytes_Lambda,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType_Print_Lambda, FunctionType, NumType, RefType, StructType, SubType_BuildType_Lambda,
    SubType_CanonicalizeIndexes_Lambda, SubType_Fixup_Lambda_447, SubType_Fixup_Lambda_456,
    SubType_ref_type_kind_Lambda, ValType_Print_Lambda, ValType_value_type_Lambda, op_shl_Lambda,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    RunWasm_WasmRemoveAllBreakPoint_Lambda, RunWasm_WasmRemoveBreakPoint_Lambda,
    RunWasm_WasmRemoveLastBreakPoint_Lambda,
};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    NewIsolateScope, WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239,
    WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246,
    WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218,
    WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225,
    WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269,
    WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
};
use crate::test_::unittests::wasm::wasm_simd_utils::TSSimd256VerifyScope_ctor_Lambda;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_864a, HashKey_Hash_u16_u16_1_0, HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0,
    HashKey_PrefilterHash_Prefilter_ptr_0_8, HashKey_StateHash_State_ptr_0_8, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGen_InvokeMock_Lambda_154, FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::fuzztest_macros::ReadFilesFromDirectory_Lambda;
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTests_Lambda, RunSpecifiedFuzzTest_Lambda};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512_Init_Lambda, AggregateOfImpl_0700_Init_Lambda, AggregateOfImpl_0be6_Init_Lambda,
    AggregateOfImpl_0eec_Init_Lambda, AggregateOfImpl_22b7_Init_Lambda, AggregateOfImpl_501d_Init_Lambda,
    AggregateOfImpl_85b5_Init_Lambda, AggregateOfImpl_860a_Init_Lambda, AggregateOfImpl_ArrayType_1_e6c3_Init_Lambda,
    AggregateOfImpl_DriverActionSpec_3f17_Init_Lambda, AggregateOfImpl_EdgeSpec_1_4dbe_Init_Lambda,
    AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_FieldType_1_661c_Init_Lambda,
    AggregateOfImpl_FunctionType_1_8b68_Init_Lambda, AggregateOfImpl_ModuleGraphSpec_b23a,
    AggregateOfImpl_ModuleGraphSpec_b23a_Init_Lambda, AggregateOfImpl_Module_1_7774_Init_Lambda,
    AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_NumType_1_7ad2_Init_Lambda,
    AggregateOfImpl_RecursionGroup_1_5817_Init_Lambda, AggregateOfImpl_SourceModuleSpec_d111_Init_Lambda,
    AggregateOfImpl_StmtSpec_1_041e_Init_Lambda, AggregateOfImpl_StructType_1_323a_Init_Lambda,
    AggregateOfImpl_ThenExportSpec_1_e32b, AggregateOfImpl_ThenExportSpec_1_e32b_Init_Lambda,
    AggregateOfImpl_a0e1_Init_Lambda, AggregateOfImpl_a415_Init_Lambda, AggregateOfImpl_aa58_Init_Lambda,
    AggregateOfImpl_array_Simd128_2_fa4c, AggregateOfImpl_array_Simd128_2_fa4c_Init_Lambda,
    AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_3_fe02_Init_Lambda,
    AggregateOfImpl_array_Simd128_4_f915, AggregateOfImpl_array_Simd128_4_f915_Init_Lambda,
    AggregateOfImpl_array_i32_4_0_8b08, AggregateOfImpl_array_i32_4_0_8b08_Init_Lambda,
    AggregateOfImpl_array_u8_16_0_89f1, AggregateOfImpl_array_u8_16_0_89f1_Init_Lambda,
    AggregateOfImpl_c116_Init_Lambda, AggregateOfImpl_daa3_Init_Lambda, AggregateOfImpl_ef16_Init_Lambda,
    AggregateOfImpl_fdc7_Init_Lambda, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32_Init_Lambda,
    AggregateOfImpl_tuple_string_0_4be0_Init_Lambda, AggregateOfImpl_tuple_string_0_cf4a_Init_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_map_string_Value_0029, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_0fef, SequenceContainerOfImpl_4edc, SequenceContainerOfImpl_6df2,
    SequenceContainerOfImpl_cccd, SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_vector_EdgeSpec_0b25, SequenceContainerOfImpl_vector_FieldType_ad7d,
    SequenceContainerOfImpl_vector_Module_Domain_Module, SequenceContainerOfImpl_vector_StmtSpec_3667,
    SequenceContainerOfImpl_vector_SubType_db79, SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_Value_Domain_Value, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{
    ASTNode_NodeCount_Lambda, GroupElementByASTType_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{
    InRangeImpl, InRangeImpl_Init_Lambda_96,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_3383_Init_Lambda, MapImpl_Lambda_4042_Init_Lambda, MapImpl_Lambda_5faa_Init_Lambda,
    MapImpl_Lambda_8872_Init_Lambda, MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda,
    MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda, MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda,
    MapImpl_Lambda_InRangeImpl_i32, MapImpl_Lambda_InRangeImpl_i32_Init_Lambda, MapImpl_Lambda_e246_Init_Lambda,
    MapImpl_Lambda_e38c_Init_Lambda, MapImpl_fn_9d1d_Init_Lambda, MapImpl_fn_Domain_Value,
    MapImpl_fn_Domain_Value_Init_Lambda, MapImpl_fn_fb3d_Init_Lambda, ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda,
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda, internal_MapImpl_Init_Lambda_57_9959f,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2538, OneOfImpl_9ab7, OneOfImpl_a0e3, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_277, RegexpDFA_NextState_Lambda, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    FixtureDriver_1281_Test_Lambda, FixtureDriver_1bca_Test_Lambda, FixtureDriver_7529_Test_Lambda,
    FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda, FixtureDriver_Test_Lambda_267, FixtureDriver_fb50_Test_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GTest_TestAdaptor_TestBody_Lambda, RegisterFuzzTestsAsGoogleTests_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::{
    ImplBernoulli, ImplBeta, ImplExponential, ImplGaussian, ImplLogUniform, ImplPoisson, ImplUniform, ImplZipf,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImpl_ForEachInput_Lambda, FuzzTestFuzzerImpl_Input,
    FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda, FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda, FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245,
    FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076, FuzzTestFuzzerImpl_RunOneInput_Lambda,
    FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda, HandleCrash_Lambda, OldSignalHandler,
    Runtime_PrintReport_Lambda_327, Runtime_PrintReport_Lambda_345, Runtime_Watchdog, Runtime_ctor_Lambda_244,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    BinaryOutputVisitor, IRObject, IRObject_FromCorpus_Lambda, IRObject_FromCorpus_array_i32_4_Lambda,
    IRObject_FromCorpus_array_u8_16_Lambda, IRObject_ToCorpus_Lambda_315, IRObject_ToCorpus_array_i32_4_Lambda_315,
    IRObject_ToCorpus_array_u8_16_Lambda_315, OutputVisitor,
};
use crate::third_party::fuzztest::src::fuzztest::internal::status::SetMessage_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{
    RunCommand_Lambda_351, RunCommand_Lambda_352, RunCommand_Lambda_353,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter_4064_PrintCorpusValue_Lambda, AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    AggregatePrinter_fd57_PrintCorpusValue_Lambda,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction_IgnoreIncomingArguments, OnceAction_StdFunctionAdaptor,
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize,
    ReturnAction_Impl, ReturnAction_Maybe_u32_OnceImpl_Maybe_u32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::TypedExpectation_ActionAdaptor;
use crate::third_party::re2::src::re2::dfa::{Prog_GetDFA_Lambda_1810, Prog_GetDFA_Lambda_1815, Prog_GetDFA_Lambda_1820};
use crate::third_party::re2::src::re2::prog::{ByteMapBuilder_Recolor_Lambda, Prog};
use crate::third_party::re2::src::re2::re2::{
    RE2, RE2_CapturingGroupNames_Lambda, RE2_Init_Lambda, RE2_NamedCapturingGroups_Lambda, RE2_ReverseProg_Lambda,
};
use crate::third_party::re2::src::re2::regexp::{Regexp, Regexp_Incref_Lambda};

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f919c(
    __args: *mut CodeStubAssembler_LogicalOr_Lambda,
) -> TNode<BoolT> {
    CodeStubAssembler_LogicalOr_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3da72(
    __args: *mut CodeStubAssembler_LogicalAnd_Lambda,
) -> TNode<BoolT> {
    CodeStubAssembler_LogicalAnd_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_38ec6(
    __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda,
) -> TNode<BoolT> {
    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_34073(
    __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda,
) -> TNode<BoolT> {
    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_09148(
    __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda,
) -> TNode<BoolT> {
    CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_b05b(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_04bb, tuple_ConstOrV_Smi_Tagged_Smi>,
    __args_2: *const ConstOrV<Smi, Tagged_Smi>,
) -> __Cr_tuple_39ed7<V<Smi>> {
    ResolveAll_Lambda::<Assembler_GraphVisitor_04bb, tuple_ConstOrV_Smi_Tagged_Smi>::detail_call_const_ConstOrV_Smi_Tagged_Smi_ConstOrV_Smi_Tagged_Smi_ref_const_368_820cb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ConstOrV_Float64_f64_ref(
    __args: *mut ResolveAll_925a_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_925a_Lambda::detail_call_const_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ref_const_368_9b750(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_9558(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_04bb, tuple_c903>,
    __args_2: *const ConstOrV_Word32_u32,
    __args_3: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32_V_Word32 {
    ResolveAll_Lambda::<Assembler_GraphVisitor_04bb, tuple_c903>::call_215e(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_b2c0c(
    __args: *mut ResolveAll_e147_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_e147_Lambda::detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_aec6b(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_9dfbc(
    __args: *mut ResolveAll_4861_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_4861_Lambda::detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_4384f(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ConstOrV_Word64_usize_ref(
    __args: *mut ResolveAll_98a4_Lambda,
    __args_2: *const ConstOrV_Word64_usize,
) -> tuple_V_Word64 {
    ResolveAll_98a4_Lambda::detail_call_const_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ref_const_368_843cf(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_abc96(
    __args: *mut MachineLoweringReducer_ReduceNewArray_Lambda<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb>,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_ReduceNewArray_Lambda::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb>::turboshaft_call_const_bf5d8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_51ca5(
    __args: *mut MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb>::turboshaft_call_const_7695f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d6f77(
    __args: *mut MachineLoweringReducer_CreateSubstring_Lambda_2904<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_CreateSubstring_Lambda_2904::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb>::turboshaft_call_const_d47e0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_69070(
    __args: *mut MachineLoweringReducer_CreateSubstring_Lambda_2915<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_CreateSubstring_Lambda_2915::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb>::turboshaft_call_const_ac2c3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_152e6(
    __args: *mut MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259::<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >::turboshaft_call_const_1cc99(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_809df(
    __args: *mut Utf16CharacterStream_AdvanceUntil_Lambda<
        ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    >,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntil_Lambda::<
        ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    >::internal_call_u16_const_82baf(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_58d93(
    __args: *mut Utf16CharacterStream_AdvanceUntil_Lambda<ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda>,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntil_Lambda::<ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda>::internal_call_u16_const_22c77(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_352d4(
    __args: *mut Utf16CharacterStream_AdvanceUntil_Lambda<
        ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
    >,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntil_Lambda::<ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda>::internal_call_u16_const_e6787(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Builtin_Handle_Code(
    __args: *mut CodeAssemblerTester_ctor_Lambda_66,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    CodeAssemblerTester_ctor_Lambda_66::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Zone_ptr(
    __args: *mut CodeAssemblerTester_ctor_Lambda_67,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    CodeAssemblerTester_ctor_Lambda_67::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_CompiledWasmModule(
    __args: *mut WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: *mut CompiledWasmModule,
) {
    {
        rt::temp!(t_1, CompiledWasmModule);
        CompiledWasmModule::ctor(t_1.p(), __args_2);
        WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_fd4b(
    __args: *mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2be0(
    __args: *mut ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda,
    __args_2: variant_5f3a,
) {
    ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ffcf(
    __args: *mut ApiWasmTest_FinishModuleCompilation_Lambda,
    __args_2: variant_5f3a,
) {
    ApiWasmTest_FinishModuleCompilation_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b3e6e(
    __args: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
) {
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_08675(
    __args: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
) {
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_6e5b5(
    __args: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
) {
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_3aef9(
    __args: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
) {
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0f52(
    __args: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786,
    __args_2: variant_5f3a,
) {
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3040(
    __args: *mut GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2011(
    __args: *mut GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_edd0(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a8ad(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7312(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329::call(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d71e(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335::call(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_86577(
    __args: *mut IndexedIterableToListCallback_Lambda,
) -> MaybeLocal<Value> {
    IndexedIterableToListCallback_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3374(
    __args: *mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373,
    __args_2: *const i8,
    __args_3: CrashKeySize,
) -> *mut rt::c_void {
    IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_void_ptr_string_view(
    __args: *mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378,
    __args_2: *mut rt::c_void,
    __args_3: basic_string_view<i8, char_traits_i8>,
) {
    IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_48b8b(
    __args: *mut UniqueArrayTest_Equals_Test_TestBody_Lambda,
    __args_2: i32,
) -> bool {
    UniqueArrayTest_Equals_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f6da2(
    __args: *mut CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227,
    __args_2: MemoryRange,
) -> bool {
    CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_fb7d0(
    __args: *mut CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270,
    __args_2: MemoryRange,
) -> bool {
    CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_315df(
    __args: *mut PagesHasExactPage_Lambda_64,
    __args_2: MemoryRange,
) -> bool {
    PagesHasExactPage_Lambda_64::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_5fce5(
    __args: *mut PagesHasExactPage_Lambda_72,
    __args_2: MemoryRange,
) -> bool {
    PagesHasExactPage_Lambda_72::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f390d(
    __args: *mut PagesContainsRange_Lambda,
    __args_2: MemoryRange,
) -> bool {
    PagesContainsRange_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f09ce(
    __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170,
) -> TNode<BoolT> {
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5bdea(
    __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173,
) -> TNode<BoolT> {
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_51010(
    __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda,
) -> TNode<BoolT> {
    CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_fe596(
    __args: *mut CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32,
    __args_2: *const Node,
) {
    CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ac18(
    __args: *mut CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cb94(
    __args: *mut CodeGeneratorTester_GetSpillSlot_Lambda,
    __args_2: pair<LocationOperand, LocationOperand>,
) -> bool {
    CodeGeneratorTester_GetSpillSlot_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ee1b(
    __args: *mut TestEnvironment_AddStackSlots_Lambda,
    __args_2: pair<u8, i32>,
) -> bool {
    TestEnvironment_AddStackSlots_Lambda::call(__args, pair::<u8, i32>::__Cr_new_T_177_7c4c9(__args_2))
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_AllocatedOperand_ref(
    __args: *mut TestEnvironment_OperandToStatePosition_Lambda,
    __args_2: *const AllocatedOperand,
) -> bool {
    TestEnvironment_OperandToStatePosition_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_321d6(
    __args: *mut TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
    __args_2: *const Node,
) {
    TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_f58ad(
    __args: *mut TestSloppyEqualityFactory_JSEqual_Lambda,
    __args_2: *const Node,
) {
    TestSloppyEqualityFactory_JSEqual_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_6cb74(
    __args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_46,
    __args_2: *const Node,
) {
    TestSloppyEqualityFactory_OperatorChange_Lambda_46::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e97d(
    __args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_49,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    TestSloppyEqualityFactory_OperatorChange_Lambda_49::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_33547(
    __args: *mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b08b2(
    __args: *mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_399fc(
    __args: *mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f2de8(
    __args: *mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda::call(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Operation_ref(
    __args: *mut TestInstance_CountOp_Lambda,
    __args_2: *mut Operation,
) -> bool {
    TestInstance_CountOp_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_68bb2(
    __args: *mut TyperTest_TestUnaryMonotonicity_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_TestUnaryMonotonicity_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_8a5fe(
    __args: *mut TyperTest_TestBinaryMonotonicity_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_TestBinaryMonotonicity_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_cb9f3(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_4e3c5(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_95262(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_fb3ce(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_1cab6(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_adca3(
    __args: *mut TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_a4990(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_28646(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_50194(
    __args: *mut TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_d6070(
    __args: *mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_8a9f2(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_4bc12(
    __args: *mut TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_3166e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_c36bd(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_d91c1(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_a79e1(
    __args: *mut TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_ca82e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_9751b(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_e6b0e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_48b23(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_26e32(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_2ee2c(
    __args: *mut TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_c4200(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_cf152(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_8ff9e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_5b246(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_78e2d(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_ab509(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_993fc(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_84d26(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_f1b2b(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_4343a(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_2945e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_8cf52(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_eeb68(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_fc24e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_39a00(
    __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_19a73(
    __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_db598(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_84f1b(
    __args: *mut TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_c08ab(
    __args: *mut TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_c7ac6(
    __args: *mut TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_552c4(
    __args: *mut TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_a2509(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_e722b(
    __args: *mut TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_528df(
    __args: *mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_f4dd7(
    __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_fa5b6(
    __args: *mut TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_e7029(
    __args: *mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_45492(
    __args: *mut TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_66d38(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_dce0a(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_bf8f8(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_c7c67(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_ce588(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_e24bc(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda::call(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_7dbc1(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_00948(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_3ad0a(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda::call(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_8c4c0(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_fcc09(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_ecb7b(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_2cb1e(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_4b470(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_d8f4c(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_697b4(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda::call(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_41565(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda::call(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_81573(
    __args: *mut TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_a81a5(
    __args: *mut TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_c1a4d(
    __args: *mut VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37,
    __args_2: *const Node,
) {
    VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_94c1(
    __args: *mut VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a0673(
    __args: *mut MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda,
) {
    MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_05dd1(
    __args: *mut MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda,
) {
    MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9dae8(
    __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237,
) {
    MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_979df(
    __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246,
) {
    MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_741eb(
    __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252,
) {
    MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e61e4(
    __args: *mut MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda,
) {
    MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_050fd(
    __args: *mut PagesContainsAddress_Lambda,
    __args_2: MemoryRange,
) -> bool {
    PagesContainsAddress_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d54f1(
    __args: *mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
) {
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_31f58(
    __args: *mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
) {
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fa596(
    __args: *mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda,
) {
    CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c636b(
    __args: *mut CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda,
) {
    CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_30d49(
    __args: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556,
) {
    GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_81c9a(
    __args: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557,
) {
    GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a609c(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953,
) {
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_22b40(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963,
) {
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_61567(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973,
) {
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_32186(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983,
) {
    InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a7589(
    __args: *mut rtrim_Lambda,
    __args_2: i8,
) -> bool {
    rtrim_Lambda::call(__args, __args_2 as u8)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a4acd(
    __args: *mut ltrim_Lambda,
    __args_2: i8,
) -> bool {
    ltrim_Lambda::call(__args, __args_2 as u8)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d297(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_11403(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e3df4(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b1cd7(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f00e1(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c76bf(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e3847(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_54c51(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6eaf6(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_55d29(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0cfee(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b9785(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9f5ef(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6ec8f(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_366f6(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_39feb(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_63196(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89,
) {
    DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_53f2b(
    __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51,
) {
    SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_Lambda_ref_usize_ref_88_a979a(
    __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57,
    __args_2: usize,
) {
    SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_Lambda_ref_usize_ref_88_232f1(
    __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61,
    __args_2: usize,
) {
    SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1297(
    __args: *mut SharedSwissTableTests_TestAllocation_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestAllocation_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_caa8(
    __args: *mut SharedSwissTableTests_TestAllocation_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestAllocation_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_71fe(
    __args: *mut SharedSwissTableTests_TestSimpleAdd_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestSimpleAdd_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_832b(
    __args: *mut SharedSwissTableTests_TestSimpleAdd_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestSimpleAdd_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_160e(
    __args: *mut SharedSwissTableTests_TestSimpleUpdate_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestSimpleUpdate_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_18db(
    __args: *mut SharedSwissTableTests_TestSimpleUpdate_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestSimpleUpdate_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e6c4(
    __args: *mut SharedSwissTableTests_TestSimpleDelete_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestSimpleDelete_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9b75(
    __args: *mut SharedSwissTableTests_TestSimpleDelete_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestSimpleDelete_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0f29(
    __args: *mut SharedSwissTableTests_TestAddAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestAddAtBoundaries_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d5ea(
    __args: *mut SharedSwissTableTests_TestAddAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestAddAtBoundaries_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_398e(
    __args: *mut SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestUpdateAtBoundaries_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c593(
    __args: *mut SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestUpdateAtBoundaries_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d3b9(
    __args: *mut SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestDeleteAtBoundaries_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a846(
    __args: *mut SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestDeleteAtBoundaries_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_032a(
    __args: *mut SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e8ab(
    __args: *mut SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1cd9(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_457<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_457::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8ded(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_457<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_457::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cc86(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_462<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_462::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9d75(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_462<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_462::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7b3b(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_473<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_473::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1533(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_473<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_473::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1b56(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_477<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_477::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8805(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_477<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_477::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c681(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_483<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_483::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_91fc(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_483<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestEmpty_Lambda_483::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_fb2c(
    __args: *mut SharedSwissTableTests_TestResize1_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestResize1_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c9e8(
    __args: *mut SharedSwissTableTests_TestResize1_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestResize1_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_931a(
    __args: *mut SharedSwissTableTests_TestResize2_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestResize2_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_24a1(
    __args: *mut SharedSwissTableTests_TestResize2_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestResize2_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_300f(
    __args: *mut SharedSwissTableTests_TestAtFullCapacity_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestAtFullCapacity_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b36a(
    __args: *mut SharedSwissTableTests_TestAtFullCapacity_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestAtFullCapacity_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e0dc(
    __args: *mut SharedSwissTableTests_TestSameH2_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestSameH2_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6c90(
    __args: *mut SharedSwissTableTests_TestSameH2_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestSameH2_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a53e(
    __args: *mut SharedSwissTableTests_TestReAddSameKey_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestReAddSameKey_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c526(
    __args: *mut SharedSwissTableTests_TestReAddSameKey_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestReAddSameKey_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6ee5(
    __args: *mut SharedSwissTableTests_TestBeyondInitialGroup_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestBeyondInitialGroup_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_11cd(
    __args: *mut SharedSwissTableTests_TestBeyondInitialGroup_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestBeyondInitialGroup_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9dc5(
    __args: *mut SharedSwissTableTests_TestRehashInplace_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestRehashInplace_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0245(
    __args: *mut SharedSwissTableTests_TestRehashInplace_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestRehashInplace_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4ce9(
    __args: *mut SharedSwissTableTests_TestShrink_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestShrink_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_94c6(
    __args: *mut SharedSwissTableTests_TestShrink_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestShrink_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d50c(
    __args: *mut SharedSwissTableTests_TestShrinkToInitial_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestShrinkToInitial_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_38f1(
    __args: *mut SharedSwissTableTests_TestShrinkToInitial_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestShrinkToInitial_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b3c0(
    __args: *mut SharedSwissTableTests_TestShrinkOnDelete_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    SharedSwissTableTests_TestShrinkOnDelete_Lambda::<CSATestRunner>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_747c(
    __args: *mut SharedSwissTableTests_TestShrinkOnDelete_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    SharedSwissTableTests_TestShrinkOnDelete_Lambda::<RuntimeTestRunner>::call_TestSequence_RuntimeTestRunner_ref(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_168f5(
    __args: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3054,
    __args_2: *mut Isolate,
) -> bool {
    ValueSerializerTestWithHostObject_ctor_Lambda_3054::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5146(
    __args: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3059,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_ctor_Lambda_3059::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_23aa(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_5c3ea(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
    __args_2: *mut Isolate,
) -> Local<Object> {
    ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_caa4(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_aa8c8(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
    __args_2: *mut Isolate,
) -> Local<Object> {
    ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f068(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_7522c(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
    __args_2: *mut Isolate,
) -> Local<Object> {
    ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_174e(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_287dd(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
    __args_2: *mut Isolate,
) -> Local<Object> {
    ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_58a38(
    __args: *mut ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
    __args_2: *mut Isolate,
) -> Local<Object> {
    ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e671(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2ca2(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1be7(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394::call(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3f89(
    __args: *mut ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda::call(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e805(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13007,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13007::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_af95(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13041,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13041::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e2a2(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13085,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13085::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a397(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13128,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13128::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Flags_ref(__args: *mut ArbitraryFlags_Lambda_58, __args_2: Flags<i32, i32>) -> bool {
    ArbitraryFlags_Lambda_58::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_e200c(
    __args: *mut LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_8fb27(
    __args: *mut LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_7e426(
    __args: *mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_9f5e1(
    __args: *mut LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_5e0b2(
    __args: *mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_cdd25(
    __args: *mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_903ea(
    __args: *mut LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_fbec0(
    __args: *mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda::call(
            __args,
            t_1.live(),
        );
    }
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_53c25(
    __args: *mut LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    {
        rt::temp!(t_1, JsonValue);
        JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
        LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda::call(__args, t_1.live());
    }
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_isize(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda,
    __args_2: isize,
) -> f64 {
    CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f64(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda,
    __args_2: f64,
) -> isize {
    CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f32(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda,
    __args_2: f32,
) -> f64 {
    CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f64_f64(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i32_isize_f32_f64(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda,
    __args_2: i32,
    __args_3: isize,
    __args_4: f32,
    __args_5: f64,
) -> f64 {
    CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda::call(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i32(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda,
    __args_2: i32,
) -> i32 {
    CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c834(
    __args: *mut TestModuleSharingBetweenIsolates_Lambda,
    __args_2: *mut shared_ptr<NativeModule, *mut NativeModule>,
) {
    TestModuleSharingBetweenIsolates_Lambda::call(
        __args,
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(__args_2),
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_c1511(
    __args: *mut AllResultsEqual_Lambda,
    __args_2: Float32,
) -> bool {
    AllResultsEqual_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_88_cb5dd(
    __args: *mut RunWasmSimdTest_RunWasmTurbofan_RegressStoreInfoCompareCollision_Test_TestBody_Lambda,
    __args_2: *const Graph,
) -> bool {
    RunWasmSimdTest_RunWasmTurbofan_RegressStoreInfoCompareCollision_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_88_19a76(
    __args: *mut RunWasmSimdTest_RunWasmTurbofan_ShuffleToS256Load8x8U_Test_TestBody_Lambda,
    __args_2: *const Graph,
) -> bool {
    RunWasmSimdTest_RunWasmTurbofan_ShuffleToS256Load8x8U_Test_TestBody_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_68b92(
    __args: *mut RunWasm_I32AddOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    RunWasm_I32AddOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_d0150(
    __args: *mut RunWasm_I32SubOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    RunWasm_I32SubOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_3502a(
    __args: *mut RunWasm_I32MulOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    RunWasm_I32MulOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_14353(
    __args: *mut RunWasm_I32ShlOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    RunWasm_I32ShlOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_5741c(
    __args: *mut RunWasm_I32ShrSOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    RunWasm_I32ShrSOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_f1d29(
    __args: *mut RunWasm_I32ShrUOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> u32 {
    RunWasm_I32ShrUOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_c31ae(
    __args: *mut RunWasm_I32DivSOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    RunWasm_I32DivSOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_198bd(
    __args: *mut RunWasm_I32DivUOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> u32 {
    RunWasm_I32DivUOnDifferentRegisters_Lambda::call(__args, __args_2 as u32, __args_3 as u32, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_9dcdd(
    __args: *mut RunWasm_I32RemSOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    RunWasm_I32RemSOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_7977c(
    __args: *mut RunWasm_I32RemUOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> u32 {
    RunWasm_I32RemUOnDifferentRegisters_Lambda::call(__args, __args_2 as u32, __args_3 as u32, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_ddaca(
    __args: *mut RunWasm_I64AddOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    RunWasm_I64AddOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_ecb8d(
    __args: *mut RunWasm_I64SubOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    RunWasm_I64SubOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_3db63(
    __args: *mut RunWasm_I64MulOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    RunWasm_I64MulOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_fdd2d(
    __args: *mut RunWasm_I64ShlOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    RunWasm_I64ShlOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_f1ef1(
    __args: *mut RunWasm_I64ShrSOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    RunWasm_I64ShrSOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_12936(
    __args: *mut RunWasm_I64ShrUOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> usize {
    RunWasm_I64ShrUOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_d4c50(
    __args: *mut RunWasm_I64DivSOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    RunWasm_I64DivSOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_6eded(
    __args: *mut RunWasm_I64DivUOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> usize {
    RunWasm_I64DivUOnDifferentRegisters_Lambda::call(__args, __args_2 as usize, __args_3 as usize, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_ea868(
    __args: *mut RunWasm_I64RemSOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    RunWasm_I64RemSOnDifferentRegisters_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_674b2(
    __args: *mut RunWasm_I64RemUOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> usize {
    RunWasm_I64RemUOnDifferentRegisters_Lambda::call(__args, __args_2 as usize, __args_3 as usize, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_86c8b(
    __args: *mut crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda<i32>,
    __args_2: i32,
) -> bool {
    crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda::<i32>::call(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_3ae89(
    __args: *mut crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda<
        Simd128,
    >,
    __args_2: Simd128,
) -> bool {
    crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda::<Simd128>::call_Simd128(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_25a4(
    __args: *mut RunStream_TestIncrementalCaching_Lambda,
    __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
) {
    RunStream_TestIncrementalCaching_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2cfe(
    __args: *mut RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda::call(
        __args,
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(__args_2),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_12e9(
    __args: *mut RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625::call(
        __args,
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(__args_2),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e524(
    __args: *mut RunStream_TestHardCachingThreshold_Lambda,
    __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
) {
    RunStream_TestHardCachingThreshold_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_dc8c(
    __args: *mut RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834,
    __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
) {
    RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1a31(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0d7e(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316,
    __args_2: variant_5f3a,
) {
    RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9baf(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d989(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414,
    __args_2: variant_5f3a,
) {
    RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4882(
    __args: *mut RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_55ec(
    __args: *mut RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448,
    __args_2: variant_5f3a,
) {
    RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4c73(
    __args: *mut StreamTester_FinishStreamWithCachedModuleBytes_Lambda,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    StreamTester_FinishStreamWithCachedModuleBytes_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_aa746(
    __args: *mut GetValidCompiledModuleBytes_Lambda,
    __args_2: *mut WasmCode,
) -> bool {
    GetValidCompiledModuleBytes_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_3b3ff(
    __args: *mut ValType_value_type_Lambda,
    __args_2: NumType,
) -> ValueType {
    ValType_value_type_Lambda::call_const_NumType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_ea2cd(
    __args: *mut ValType_value_type_Lambda,
    __args_2: *const RefType,
) -> ValueType {
    ValType_value_type_Lambda::call_const_RefType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_ef753(
    __args: *mut ValType_Print_Lambda,
    __args_2: *const NumType,
) {
    ValType_Print_Lambda::call_const_NumType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_f4c86(
    __args: *mut ValType_Print_Lambda,
    __args_2: *const RefType,
) {
    ValType_Print_Lambda::call_const_RefType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumType_ref_Lambda_ref_NumType_ref_88_1764f(
    __args: *mut FieldType_Print_Lambda,
    __args_2: *const NumType,
) {
    FieldType_Print_Lambda::call_const_NumType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_RefType_ref_Lambda_ref_RefType_ref_88_8763d(
    __args: *mut FieldType_Print_Lambda,
    __args_2: *const RefType,
) {
    FieldType_Print_Lambda::call_const_RefType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_08118(
    __args: *mut op_shl_Lambda,
    __args_2: *const ArrayType,
) {
    op_shl_Lambda::call_const_ArrayType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_d37a2(
    __args: *mut op_shl_Lambda,
    __args_2: *const FunctionType,
) {
    op_shl_Lambda::call_const_FunctionType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_2f34c(
    __args: *mut op_shl_Lambda,
    __args_2: *const StructType,
) {
    op_shl_Lambda::call_const_StructType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_0ff03(
    __args: *mut SubType_ref_type_kind_Lambda,
    __args_2: *const ArrayType,
) -> RefTypeKind {
    SubType_ref_type_kind_Lambda::call_ArrayType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_4da3d(
    __args: *mut SubType_ref_type_kind_Lambda,
    __args_2: *const FunctionType,
) -> RefTypeKind {
    SubType_ref_type_kind_Lambda::call_FunctionType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_37692(
    __args: *mut SubType_ref_type_kind_Lambda,
    __args_2: *const StructType,
) -> RefTypeKind {
    SubType_ref_type_kind_Lambda::call_StructType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_38ec8(
    __args: *mut SubType_Fixup_Lambda_447,
    __args_2: *mut ArrayType,
) {
    SubType_Fixup_Lambda_447::call_ArrayType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_79bf2(
    __args: *mut SubType_Fixup_Lambda_447,
    __args_2: *mut FunctionType,
) {
    SubType_Fixup_Lambda_447::call_FunctionType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_a0a41(
    __args: *mut SubType_Fixup_Lambda_447,
    __args_2: *mut StructType,
) {
    SubType_Fixup_Lambda_447::call_StructType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_48e27(
    __args: *mut SubType_Fixup_Lambda_456,
    __args_2: *mut ArrayType,
) {
    SubType_Fixup_Lambda_456::call_ArrayType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_cbc63(
    __args: *mut SubType_Fixup_Lambda_456,
    __args_2: *mut FunctionType,
) {
    SubType_Fixup_Lambda_456::call_FunctionType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_47def(
    __args: *mut SubType_Fixup_Lambda_456,
    __args_2: *mut StructType,
) {
    SubType_Fixup_Lambda_456::call_StructType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_744ff(
    __args: *mut SubType_CanonicalizeIndexes_Lambda,
    __args_2: *mut ArrayType,
) {
    SubType_CanonicalizeIndexes_Lambda::call_ArrayType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_83f8b(
    __args: *mut SubType_CanonicalizeIndexes_Lambda,
    __args_2: *mut FunctionType,
) {
    SubType_CanonicalizeIndexes_Lambda::call_FunctionType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_8b86b(
    __args: *mut SubType_CanonicalizeIndexes_Lambda,
    __args_2: *mut StructType,
) {
    SubType_CanonicalizeIndexes_Lambda::call_StructType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArrayType_ref_Lambda_ref_ArrayType_ref_88_cfa33(
    __args: *mut SubType_BuildType_Lambda,
    __args_2: *const ArrayType,
) {
    SubType_BuildType_Lambda::call_ArrayType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_FunctionType_ref_Lambda_ref_FunctionType_ref_88_b0ccb(
    __args: *mut SubType_BuildType_Lambda,
    __args_2: *const FunctionType,
) {
    SubType_BuildType_Lambda::call_FunctionType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StructType_ref_Lambda_ref_StructType_ref_88_0aa1e(
    __args: *mut SubType_BuildType_Lambda,
    __args_2: *const StructType,
) {
    SubType_BuildType_Lambda::call_StructType(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_672e8(__args: *mut RunWasm_WasmRemoveBreakPoint_Lambda) {
    RunWasm_WasmRemoveBreakPoint_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_70803(__args: *mut RunWasm_WasmRemoveLastBreakPoint_Lambda) {
    RunWasm_WasmRemoveLastBreakPoint_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d3750(__args: *mut RunWasm_WasmRemoveAllBreakPoint_Lambda) {
    RunWasm_WasmRemoveAllBreakPoint_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_8f6af(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_91cbb(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_82c45(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_6b5f1(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_9ca36(
    __args: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_0e65e(
    __args: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_93efc(
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_406b5(
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    __args_2: *mut NewIsolateScope,
) {
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_88_cd09c(
    __args: *mut TSSimd256VerifyScope_ctor_Lambda,
    __args_2: *const Graph,
) {
    TSSimd256VerifyScope_ctor_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_FastTypeIdType_fn(
    __args: *mut FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
    __args_2: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    FuzzingBitGen_InvokeMock_Lambda_call_Lambda::call_fn(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_void_ptr_usize(
    __args: *mut FuzzingBitGen_InvokeMock_Lambda_154,
    __args_2: *mut rt::c_void,
    __args_3: usize,
) {
    FuzzingBitGen_InvokeMock_Lambda_154::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_d2c66(
    __args: *mut ReadFilesFromDirectory_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
) -> bool {
    ReadFilesFromDirectory_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d522d(
    __args: *mut ListRegisteredTests_Lambda,
    __args_2: *mut FuzzTest,
) {
    ListRegisteredTests_Lambda::call_FuzzTest(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d49b5(
    __args: *mut RunSpecifiedFuzzTest_Lambda,
    __args_2: *mut FuzzTest,
) {
    RunSpecifiedFuzzTest_Lambda::call_FuzzTest(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_be35(
    ret: *mut tuple_CopyableAny_7dda,
    __args: *mut AggregateOfImpl_array_Simd128_4_f915_Init_Lambda,
    __args_2: *mut Domain<Simd128>,
    __args_3: *mut Domain<Simd128>,
    __args_4: *mut Domain<Simd128>,
    __args_5: *mut Domain<Simd128>,
) {
    AggregateOfImpl_array_Simd128_4_f915_Init_Lambda::call_Domain_Simd128_d3ba(
        ret, __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_2fd8(
    ret: *mut tuple_CopyableAny_aefe,
    __args: *mut AggregateOfImpl_array_Simd128_3_fe02_Init_Lambda,
    __args_2: *mut Domain<Simd128>,
    __args_3: *mut Domain<Simd128>,
    __args_4: *mut Domain<Simd128>,
) {
    AggregateOfImpl_array_Simd128_3_fe02_Init_Lambda::call_Domain_Simd128_f78f(
        ret, __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_fbac(
    ret: *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __args: *mut AggregateOfImpl_array_Simd128_2_fa4c_Init_Lambda,
    __args_2: *mut Domain<Simd128>,
    __args_3: *mut Domain<Simd128>,
) {
    AggregateOfImpl_array_Simd128_2_fa4c_Init_Lambda::call_Domain_Simd128_Domain_Simd128(
        ret, __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_2d4e(
    ret: *mut tuple_8356,
    __args: *mut AggregateOfImpl_0eec_Init_Lambda,
    __args_2: *mut AggregateOfImpl_array_Simd128_4_f915,
    __args_3: *mut Domain<FuzzExtMulPairwiseTree>,
    __args_4: *mut InRangeImpl<i32>,
    __args_5: *mut ArbitraryImpl_bool,
) {
    AggregateOfImpl_0eec_Init_Lambda::call_c116(ret, __args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_Lambda_141a(
    ret: *mut __Cr_tuple_39ed7<tuple_fff1>,
    __args: *mut AggregateOfImpl_c116_Init_Lambda,
    __args_2: *mut AggregateOfImpl_ModuleGraphSpec_b23a,
) {
    AggregateOfImpl_c116_Init_Lambda::call_088f(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_9fc9(
    __args: *mut AggregateOfImpl_ArrayType_1_e6c3_Init_Lambda,
    __args_2: *mut AggregateOfImpl_FieldType_1_661c,
) -> __Cr_tuple_39ed7<tuple_f893> {
    AggregateOfImpl_ArrayType_1_e6c3_Init_Lambda::call_b1a0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_249b(
    __args: *mut AggregateOfImpl_array_i32_4_0_8b08_Init_Lambda,
    __args_2: *mut ArbitraryImpl<i32>,
    __args_3: *mut ArbitraryImpl<i32>,
    __args_4: *mut ArbitraryImpl<i32>,
    __args_5: *mut ArbitraryImpl<i32>,
) -> __Cr_array_b7f31<i32, 4> {
    AggregateOfImpl_array_i32_4_0_8b08_Init_Lambda::call_bfd3(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_Lambda_3ced(
    ret: *mut tuple_i32_i32_vector_u8_bool,
    __args: *mut AggregateOfImpl_a415_Init_Lambda,
    __args_2: *mut ArbitraryImpl<i32>,
    __args_3: *mut ArbitraryImpl<i32>,
    __args_4: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    __args_5: *mut ArbitraryImpl_bool,
) {
    AggregateOfImpl_a415_Init_Lambda::call_1a29(ret, __args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_Lambda_2b4d(
    ret: *mut tuple_i32_i32_vector_u8,
    __args: *mut AggregateOfImpl_daa3_Init_Lambda,
    __args_2: *mut ArbitraryImpl<i32>,
    __args_3: *mut ArbitraryImpl<i32>,
    __args_4: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
) {
    AggregateOfImpl_daa3_Init_Lambda::call_5a85(ret, __args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_d990(
    ret: *mut tuple_string_CopyableAny,
    __args: *mut AggregateOfImpl_22b7_Init_Lambda,
    __args_2: *mut ArbitraryImpl_string,
    __args_3: *mut Domain<crate::lib::json::value::Value>,
) {
    AggregateOfImpl_22b7_Init_Lambda::call_a576(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArbitraryImpl_string_ref_Lambda_ref_ArbitraryImpl_string_ref_88_19f53(
    ret: *mut __Cr_tuple_39ed7<string>,
    __args: *mut AggregateOfImpl_tuple_string_0_cf4a_Init_Lambda,
    __args_2: *mut ArbitraryImpl_string,
) {
    AggregateOfImpl_tuple_string_0_cf4a_Init_Lambda::call_ArbitraryImpl_string(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_83de(
    __args: *mut AggregateOfImpl_EdgeSpec_1_4dbe_Init_Lambda,
    __args_2: *mut ArbitraryImpl<u8>,
    __args_3: *mut ElementOfImpl_EdgeKind,
) -> __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842> {
    AggregateOfImpl_EdgeSpec_1_4dbe_Init_Lambda::call_ArbitraryImpl_u8_484a(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_41e3(
    ret: *mut tuple_list_i32_list_i32,
    __args: *mut AggregateOfImpl_0700_Init_Lambda,
    __args_2: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    __args_3: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
) {
    AggregateOfImpl_0700_Init_Lambda::call_c024(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_6aaa(
    __args: *mut AggregateOfImpl_DriverActionSpec_3f17_Init_Lambda,
    __args_2: *mut ElementOfImpl_DriverActionKind,
    __args_3: *mut ArbitraryImpl<u8>,
) -> tuple_ElementOfImplCorpusType_u8 {
    AggregateOfImpl_DriverActionSpec_3f17_Init_Lambda::call_8699(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_a742(
    __args: *mut AggregateOfImpl_ThenExportSpec_1_e32b_Init_Lambda,
    __args_2: *mut ElementOfImpl_ThenSettleKind,
    __args_3: *mut ElementOfImpl_OpKind,
    __args_4: *mut ArbitraryImpl<u8>,
) -> tuple_225c {
    AggregateOfImpl_ThenExportSpec_1_e32b_Init_Lambda::call_f89a(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_f29f(
    __args: *mut AggregateOfImpl_StmtSpec_1_041e_Init_Lambda,
    __args_2: *mut ElementOfImpl_WrapperKind,
    __args_3: *mut ElementOfImpl_OpKind,
    __args_4: *mut ElementOfImpl_OpKind,
    __args_5: *mut ArbitraryImpl<u8>,
) -> tuple_59c5 {
    AggregateOfImpl_StmtSpec_1_041e_Init_Lambda::call_9e40(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_Lambda_c635(
    __args: *mut AggregateOfImpl_NumType_1_7ad2_Init_Lambda,
    __args_2: *mut ElementOfImpl<ValueType, vector_ValueType>,
) -> __Cr_tuple_39ed7<usize> {
    AggregateOfImpl_NumType_1_7ad2_Init_Lambda::call_ElementOfImpl_ValueType(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_4ec1(
    ret: *mut tuple_b38f,
    __args: *mut AggregateOfImpl_fdc7_Init_Lambda,
    __args_2: *mut ElementOfImpl_WasmOpcode,
    __args_3: *mut Domain<Float32>,
    __args_4: *mut Domain<Float32>,
) {
    AggregateOfImpl_fdc7_Init_Lambda::call_1cee(ret, __args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_7ee0(
    ret: *mut tuple_1705,
    __args: *mut AggregateOfImpl_501d_Init_Lambda,
    __args_2: *mut ElementOfImpl_WasmOpcode,
    __args_3: *mut Domain<Float32>,
) {
    AggregateOfImpl_501d_Init_Lambda::call_ea08(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_5067(
    ret: *mut tuple_292b,
    __args: *mut AggregateOfImpl_a0e1_Init_Lambda,
    __args_2: *mut ElementOfImpl_WasmOpcode,
    __args_3: *mut AggregateOfImpl_array_Simd128_3_fe02,
    __args_4: *mut InRangeImpl<i32>,
    __args_5: *mut ArbitraryImpl_bool,
) {
    AggregateOfImpl_a0e1_Init_Lambda::call_0930(ret, __args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_Lambda_06dd(
    ret: *mut tuple_c20e,
    __args: *mut AggregateOfImpl_860a_Init_Lambda,
    __args_2: *mut ElementOfImpl_WasmOpcode,
    __args_3: *mut ElementOfImpl_WasmOpcode,
    __args_4: *mut Domain<Simd128>,
    __args_5: *mut FilterImpl<vector_FuzzBinopOp>,
) {
    AggregateOfImpl_860a_Init_Lambda::call_bd28(ret, __args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_Lambda_0387(
    ret: *mut tuple_8723,
    __args: *mut AggregateOfImpl_aa58_Init_Lambda,
    __args_2: *mut ElementOfImpl_WasmOpcode,
    __args_3: *mut ElementOfImpl_WasmOpcode,
    __args_4: *mut ElementOfImpl_WasmOpcode,
    __args_5: *mut AggregateOfImpl_array_Simd128_4_f915,
    __args_6: *mut AggregateOfImpl_array_u8_16_0_89f1,
    __args_7: *mut AggregateOfImpl_array_u8_16_0_89f1,
    __args_8: *mut AggregateOfImpl_array_u8_16_0_89f1,
    __args_9: *mut AggregateOfImpl_array_u8_16_0_89f1,
    __args_10: *mut AggregateOfImpl_array_u8_16_0_89f1,
    __args_11: *mut AggregateOfImpl_array_u8_16_0_89f1,
    __args_12: *mut InRangeImpl<i32>,
    __args_13: *mut ArbitraryImpl_bool,
) {
    AggregateOfImpl_aa58_Init_Lambda::call_cd39(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_d7fb(
    ret: *mut tuple_5abf,
    __args: *mut AggregateOfImpl_0be6_Init_Lambda,
    __args_2: *mut ElementOfImpl_WasmOpcode,
    __args_3: *mut ElementOfImpl_WasmOpcode,
    __args_4: *mut ElementOfImpl_WasmOpcode,
    __args_5: *mut ElementOfImpl_WasmOpcode,
    __args_6: *mut AggregateOfImpl_array_Simd128_2_fa4c,
    __args_7: *mut OneOfImpl_2538,
    __args_8: *mut InRangeImpl<u8>,
    __args_9: *mut InRangeImpl<i32>,
    __args_10: *mut ArbitraryImpl_bool,
) {
    AggregateOfImpl_0be6_Init_Lambda::call_ad5f(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_InRangeImpl_i32_ref_Lambda_ref_InRangeImpl_i32_ref_88_cce9e(
    __args: *mut AggregateOfImpl_tuple_i32_0_InRangeImpl_i32_Init_Lambda,
    __args_2: *mut InRangeImpl<i32>,
) -> __Cr_tuple_39ed7<i32> {
    AggregateOfImpl_tuple_i32_0_InRangeImpl_i32_Init_Lambda::call_InRangeImpl_i32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_0f2b(
    __args: *mut AggregateOfImpl_array_u8_16_0_89f1_Init_Lambda,
    __args_2: *mut InRangeImpl<u8>,
    __args_3: *mut InRangeImpl<u8>,
    __args_4: *mut InRangeImpl<u8>,
    __args_5: *mut InRangeImpl<u8>,
    __args_6: *mut InRangeImpl<u8>,
    __args_7: *mut InRangeImpl<u8>,
    __args_8: *mut InRangeImpl<u8>,
    __args_9: *mut InRangeImpl<u8>,
    __args_10: *mut InRangeImpl<u8>,
    __args_11: *mut InRangeImpl<u8>,
    __args_12: *mut InRangeImpl<u8>,
    __args_13: *mut InRangeImpl<u8>,
    __args_14: *mut InRangeImpl<u8>,
    __args_15: *mut InRangeImpl<u8>,
    __args_16: *mut InRangeImpl<u8>,
    __args_17: *mut InRangeImpl<u8>,
) -> __Cr_array_b7f31<u8, 16> {
    AggregateOfImpl_array_u8_16_0_89f1_Init_Lambda::call_InRangeImpl_u8_7c8f(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_adbd(
    ret: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __args: *mut AggregateOfImpl_tuple_string_0_4be0_Init_Lambda,
    __args_2: *mut MapImpl_fn_Domain_Value,
) {
    AggregateOfImpl_tuple_string_0_4be0_Init_Lambda::call_MapImpl_fn_Domain_Value(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_a035(
    __args: *mut AggregateOfImpl_FieldType_1_661c_Init_Lambda,
    __args_2: *mut OneOfImpl_a0e3,
    __args_3: *mut ArbitraryImpl_bool,
) -> tuple_f893 {
    AggregateOfImpl_FieldType_1_661c_Init_Lambda::call_5386(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_aa89(
    ret: *mut tuple_string_string,
    __args: *mut AggregateOfImpl_ef16_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
    __args_3: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
) {
    AggregateOfImpl_ef16_Init_Lambda::call_eae8(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_1ce2(
    ret: *mut tuple_vector_i32_i32,
    __args: *mut AggregateOfImpl_85b5_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    __args_3: *mut InRangeImpl<i32>,
) {
    AggregateOfImpl_85b5_Init_Lambda::call_aa1d(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_e0a8(
    ret: *mut tuple_5bd2,
    __args: *mut AggregateOfImpl_SourceModuleSpec_d111_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    __args_3: *mut ElementOfImpl<DefaultExportKind, vector_JsType>,
    __args_4: *mut InRangeImpl<u8>,
    __args_5: *mut AggregateOfImpl_ThenExportSpec_1_e32b,
    __args_6: *mut SequenceContainerOfImpl_vector_StmtSpec_3667,
) {
    AggregateOfImpl_SourceModuleSpec_d111_Init_Lambda::call_7ba1(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_f943(
    ret: *mut tuple_fff1,
    __args: *mut AggregateOfImpl_ModuleGraphSpec_b23a_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_4edc,
    __args_3: *mut SequenceContainerOfImpl_0fef,
    __args_4: *mut SequenceContainerOfImpl_cccd,
) {
    AggregateOfImpl_ModuleGraphSpec_b23a_Init_Lambda::call_133d(ret, __args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_5efe(
    ret: *mut __Cr_tuple_39ed7<list_c801>,
    __args: *mut AggregateOfImpl_StructType_1_323a_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_vector_FieldType_ad7d,
) {
    AggregateOfImpl_StructType_1_323a_Init_Lambda::call_ab71(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_1139(
    ret: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    __args: *mut AggregateOfImpl_0512_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_vector_Module_Domain_Module,
) {
    AggregateOfImpl_0512_Init_Lambda::call_ee58(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_227c(
    ret: *mut __Cr_tuple_39ed7<list_24c3>,
    __args: *mut AggregateOfImpl_Module_1_7774_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_6df2,
) {
    AggregateOfImpl_Module_1_7774_Init_Lambda::call_9f6d(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_5a0a(
    ret: *mut tuple_7018,
    __args: *mut AggregateOfImpl_RecursionGroup_1_5817_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_vector_SubType_db79,
    __args_3: *mut ElementOfImpl<bool, vector_bool>,
) {
    AggregateOfImpl_RecursionGroup_1_5817_Init_Lambda::call_caea(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_c7c3(
    ret: *mut tuple_4b37,
    __args: *mut AggregateOfImpl_FunctionType_1_8b68_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_vector_ValType_dc8a,
    __args_3: *mut SequenceContainerOfImpl_vector_ValType_dc8a,
) {
    AggregateOfImpl_FunctionType_1_8b68_Init_Lambda::call_dc78(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_1d0d4(
    __args: *mut GroupElementByASTType_Lambda,
    __args_2: *mut vector_ASTNode,
) {
    GroupElementByASTType_Lambda::call_vector_ASTNode_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_vector_ASTNode_ref_Lambda_ref_vector_ASTNode_ref_88_7e0f3(
    __args: *mut ASTNode_NodeCount_Lambda,
    __args_2: *const vector_ASTNode,
) -> usize {
    ASTNode_NodeCount_Lambda::call_vector_ASTNode_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3bb96(
    __args: *mut InRangeImpl_Init_Lambda_96<i8>,
    __args_2: i8,
) -> bool {
    InRangeImpl_Init_Lambda_96::<i8>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_5afeb(
    __args: *mut InRangeImpl_Init_Lambda_96<i32>,
    __args_2: i32,
) -> bool {
    InRangeImpl_Init_Lambda_96::<i32>::call_i32_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_u8_ref(__args: *mut InRangeImpl_Init_Lambda_96<u8>, __args_2: u8) -> bool {
    InRangeImpl_Init_Lambda_96::<u8>::call_u8_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_a8f87(
    __args: *mut InRangeImpl_Init_Lambda_96<u32>,
    __args_2: u32,
) -> bool {
    InRangeImpl_Init_Lambda_96::<u32>::call_u32_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_7818(
    __args: *mut ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda,
    __args_2: *mut AggregateOfImpl_array_i32_4_0_8b08,
) -> tuple_array_i32_4 {
    ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda::call_fecc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ArbitraryImpl_u32_ref(
    __args: *mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda,
    __args_2: *mut ArbitraryImpl<u32>,
) -> __Cr_tuple_39ed7<u32> {
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda::call_ArbitraryImpl_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_Domain_Value_ref(
    ret: *mut __Cr_tuple_39ed7<CopyableAny>,
    __args: *mut MapImpl_fn_Domain_Value_Init_Lambda,
    __args_2: *mut Domain<crate::lib::json::value::Value>,
) {
    MapImpl_fn_Domain_Value_Init_Lambda::call_Domain_Value(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_a166(
    __args: *mut MapImpl_Lambda_e38c_Init_Lambda,
    __args_2: *mut AggregateOfImpl_NumType_1_7ad2,
) -> __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
    MapImpl_Lambda_e38c_Init_Lambda::call_6456(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ArbitraryImpl_bool_ref(
    __args: *mut MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda,
    __args_2: *mut ArbitraryImpl_bool,
) -> __Cr_tuple_39ed7<bool> {
    MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda::call_ArbitraryImpl_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ArbitraryImpl_f64_ref(
    __args: *mut MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda,
    __args_2: *mut ArbitraryImpl_f64,
) -> __Cr_tuple_39ed7<f64> {
    MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda::call_ArbitraryImpl_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ArbitraryImpl_string_ref_Lambda_ref_ArbitraryImpl_string_ref_88_8cd0f(
    ret: *mut __Cr_tuple_39ed7<string>,
    __args: *mut MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda,
    __args_2: *mut ArbitraryImpl_string,
) {
    MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda::call_ArbitraryImpl_string(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_aed6(
    ret: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __args: *mut MapImpl_fn_9d1d_Init_Lambda,
    __args_2: *mut AssociativeContainerOfImpl_map_string_Value_0029,
) {
    MapImpl_fn_9d1d_Init_Lambda::call_084d(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_15c3(
    __args: *mut MapImpl_Lambda_e246_Init_Lambda,
    __args_2: *mut ElementOfImpl_WasmOpcode,
    __args_3: *mut ElementOfImpl_WasmOpcode,
    __args_4: *mut InRangeImpl<u8>,
    __args_5: *mut InRangeImpl<u8>,
    __args_6: *mut ElementOfImpl_WasmOpcode,
    __args_7: *mut ElementOfImpl_WasmOpcode,
    __args_8: *mut InRangeImpl<u8>,
    __args_9: *mut InRangeImpl<u8>,
    __args_10: *mut ElementOfImpl_WasmOpcode,
    __args_11: *mut InRangeImpl<u8>,
    __args_12: *mut ArbitraryImpl_bool,
    __args_13: *mut ElementOfImpl_WasmOpcode,
    __args_14: *mut ArbitraryImpl_bool,
) -> tuple_cefd {
    MapImpl_Lambda_e246_Init_Lambda::call_16fd(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_e999(
    __args: *mut MapImpl_Lambda_8872_Init_Lambda,
    __args_2: *mut InRangeImpl<i32>,
    __args_3: *mut InRangeImpl<i32>,
    __args_4: *mut MapImpl_Lambda_InRangeImpl_i32,
) -> tuple_i32_i32_tuple_i32 {
    MapImpl_Lambda_8872_Init_Lambda::call_InRangeImpl_i32_68ce(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_InRangeImpl_i32_ref_Lambda_ref_InRangeImpl_i32_ref_88_05539(
    __args: *mut MapImpl_Lambda_InRangeImpl_i32_Init_Lambda,
    __args_2: *mut InRangeImpl<i32>,
) -> __Cr_tuple_39ed7<i32> {
    MapImpl_Lambda_InRangeImpl_i32_Init_Lambda::call_InRangeImpl_i32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_5894(
    __args: *mut internal_MapImpl_Init_Lambda_57_9959f<ArbitraryFlags_Lambda_54, OneOfImpl_9ab7>,
    __args_2: *mut OneOfImpl_9ab7,
) -> __Cr_tuple_39ed7<variant_ExitCodeT_SignalT> {
    internal_MapImpl_Init_Lambda_57_9959f::<ArbitraryFlags_Lambda_54, OneOfImpl_9ab7>::call_31a9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_3770(
    ret: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    __args: *mut MapImpl_fn_fb3d_Init_Lambda,
    __args_2: *mut SequenceContainerOfImpl_vector_Value_Domain_Value,
) {
    MapImpl_fn_fb3d_Init_Lambda::call_613a(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_2728(
    __args: *mut MapImpl_Lambda_3383_Init_Lambda,
    __args_2: *mut VariantOfImpl_53a7,
    __args_3: *mut ElementOfImpl_SharedFlag,
    __args_4: *mut ElementOfImpl<Nullability, vector_Nullability>,
) -> tuple_7caf {
    MapImpl_Lambda_3383_Init_Lambda::call_4a4f(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_016f(
    ret: *mut tuple_d73d,
    __args: *mut MapImpl_Lambda_4042_Init_Lambda,
    __args_2: *mut VariantOfImpl_fd79,
    __args_3: *mut ArbitraryImpl_bool,
    __args_4: *mut OneOfImpl_bebd,
) {
    MapImpl_Lambda_4042_Init_Lambda::call_8c92(ret, __args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_794a(
    __args: *mut MapImpl_Lambda_5faa_Init_Lambda,
    __args_2: *mut VariantOfImpl_8c94,
) -> __Cr_tuple_39ed7<variant_09ab> {
    MapImpl_Lambda_5faa_Init_Lambda::call_992b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_96a4(
    __args: *mut RegexpDFA_NextState_Lambda,
    __args_2: *const RegexpDFA_State_StateTransition,
    __args_3: *const vector_i16,
) -> bool {
    RegexpDFA_NextState_Lambda::call_StateTransition(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_const_i32_ptr_bool(
    __args: *mut RegexpDFA_BuildEntireDFA_Lambda_277,
    __args_2: *const i32,
    __args_3: bool,
) {
    RegexpDFA_BuildEntireDFA_Lambda_277::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref_e57b(
    __args: *mut FixtureDriver_Test_Lambda_267<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>,
    __args_2: *mut i32,
    __args_3: *mut i32,
    __args_4: *mut vector_JsType,
    __args_5: *mut bool,
) {
    FixtureDriver_Test_Lambda_267::<ModuleGenerationTest, tuple_i32_i32_vector_u8_bool>::call_i32_ref_i32_ref_7b82(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref_5091(
    __args: *mut FixtureDriver_Test_Lambda_267<ModuleGenerationTest, tuple_i32_i32_vector_u8>,
    __args_2: *mut i32,
    __args_3: *mut i32,
    __args_4: *mut vector_JsType,
) {
    FixtureDriver_Test_Lambda_267::<ModuleGenerationTest, tuple_i32_i32_vector_u8>::call_i32_ref_i32_ref_vector_u8_ref(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_9693d(
    __args: *mut FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda,
    __args_2: *mut i32,
) {
    FixtureDriver_Domain_tuple_i32_e2f4_Test_Lambda::call_i32_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_set_i32_ref_set_i32_ref(
    __args: *mut FixtureDriver_Test_Lambda_267<SafepointTableFuzzTest, tuple_set_i32_set_i32>,
    __args_2: *mut set_i32,
    __args_3: *mut set_i32,
) {
    FixtureDriver_Test_Lambda_267::<SafepointTableFuzzTest, tuple_set_i32_set_i32>::call_set_i32_ref_set_i32_ref(
        __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ModuleGraphSpec_ref(
    __args: *mut FixtureDriver_1281_Test_Lambda,
    __args_2: *mut ModuleGraphSpec,
) {
    FixtureDriver_1281_Test_Lambda::call_ModuleGraphSpec_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_bab2(
    __args: *mut FixtureDriver_Test_Lambda_267<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>,
    __args_2: *mut WasmOpcode,
    __args_3: *mut Float32,
    __args_4: *mut Float32,
) {
    FixtureDriver_Test_Lambda_267::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32_Float32>::call_WasmOpcode_ref_d537(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_647b(
    __args: *mut FixtureDriver_Test_Lambda_267<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>,
    __args_2: *mut WasmOpcode,
    __args_3: *mut Float32,
) {
    FixtureDriver_Test_Lambda_267::<Float32CrossCompilerDeterminismTest, tuple_WasmOpcode_Float32>::call_WasmOpcode_ref_Float32_ref(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_60da(
    __args: *mut FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>,
    __args_2: *mut WasmOpcode,
    __args_3: *mut WasmOpcode,
    __args_4: *mut Simd128,
    __args_5: *mut vector_FuzzBinopOp,
) {
    FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_ca5a>::call_WasmOpcode_ref_fc9b(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_55d0(
    __args: *mut FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>,
    __args_2: *mut WasmOpcode,
    __args_3: *mut WasmOpcode,
    __args_4: *mut WasmOpcode,
    __args_5: *mut __Cr_array_b7f31<Simd128, 4>,
    __args_6: *mut __Cr_array_b7f31<u8, 16>,
    __args_7: *mut __Cr_array_b7f31<u8, 16>,
    __args_8: *mut __Cr_array_b7f31<u8, 16>,
    __args_9: *mut __Cr_array_b7f31<u8, 16>,
    __args_10: *mut __Cr_array_b7f31<u8, 16>,
    __args_11: *mut __Cr_array_b7f31<u8, 16>,
    __args_12: *mut i32,
    __args_13: *mut bool,
) {
    FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_913c>::call_WasmOpcode_ref_7644(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_4e22(
    __args: *mut FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>,
    __args_2: *mut WasmOpcode,
    __args_3: *mut WasmOpcode,
    __args_4: *mut WasmOpcode,
    __args_5: *mut WasmOpcode,
    __args_6: *mut __Cr_array_b7f31<Simd128, 2>,
    __args_7: *mut i32,
    __args_8: *mut u8,
    __args_9: *mut i32,
    __args_10: *mut bool,
) {
    FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, tuple_WasmOpcode_25df>::call_WasmOpcode_ref_31d2(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_string_ref_string_ref_Lambda_ref_string_ref_string_ref_88_64828(
    __args: *mut FixtureDriver_fb50_Test_Lambda,
    __args_2: *mut string,
    __args_3: *mut string,
) {
    FixtureDriver_fb50_Test_Lambda::call_string_ref_string_ref(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_string_ref_Lambda_ref_string_ref_88_bd4cc(
    __args: *mut FixtureDriver_7529_Test_Lambda,
    __args_2: *mut string,
) {
    FixtureDriver_7529_Test_Lambda::call_string_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_vector_i32_ref_i32_ref_Lambda_ref_vector_i32_ref_i32_ref_88_c6731(
    __args: *mut FixtureDriver_1bca_Test_Lambda,
    __args_2: *mut vector_i32,
    __args_3: *mut i32,
) {
    FixtureDriver_1bca_Test_Lambda::call_vector_i32_ref_i32_ref(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9dd82(
    __args: *mut RegisterFuzzTestsAsGoogleTests_Lambda,
    __args_2: *mut FuzzTest,
) {
    RegisterFuzzTestsAsGoogleTests_Lambda::call_FuzzTest(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f485e(__args: *mut GTest_TestAdaptor_TestBody_Lambda) {
    GTest_TestAdaptor_TestBody_Lambda::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4b8b(
    __args: *mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda::call(
        __args,
        __args_2,
        __args_3,
        &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__args_4)).0,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5f12(
    __args: *mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda::call(
        __args,
        __args_2,
        __args_3,
        &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__args_4)).0,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c781c(__args: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076) {
    FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_dcb74(__args: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda) {
    FuzzTestFuzzerImpl_RunOneInput_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a0979(__args: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245) {
    FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4362(
    __args: *mut Runtime_PrintReport_Lambda_327,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    Runtime_PrintReport_Lambda_327::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_58eb(
    __args: *mut Runtime_PrintReport_Lambda_345,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    Runtime_PrintReport_Lambda_345::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_OldSignalHandler_ref(
    __args: *mut HandleCrash_Lambda,
    __args_2: *mut OldSignalHandler,
) -> bool {
    HandleCrash_Lambda::call_OldSignalHandler(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f804(
    __args: *mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda::call(
        __args,
        __args_2,
        __args_3,
        &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__args_4)).0,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7d26(
    ret: *mut Status,
    __args: *mut FuzzTestFuzzerImpl_ForEachInput_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut string,
) {
    {
        rt::temp!(t_1, string);
        FuzzTestFuzzerImpl_ForEachInput_Lambda::call(ret, __args, __args_2, __args_3, {
            string::__Cr_ctor_string_ref_c350e(t_1.p(), __args_4);
            t_1.live()
        });
    }
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_29ce(
    __args: *mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda::call(
        __args,
        __args_2,
        __args_3,
        &mut rt::scoped(FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__args_4)).0,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref_30f5(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_array_i32_4_Lambda,
    __args_2: *const i32,
    __args_3: *const i32,
    __args_4: *const i32,
    __args_5: *const i32,
) {
    IRObject_FromCorpus_array_i32_4_Lambda::call_i32_i32_i32_i32(ret, __args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref_f1e3(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_Lambda<tuple_i32_i32_vector_u8_bool>,
    __args_2: *const i32,
    __args_3: *const i32,
    __args_4: *const vector_JsType,
    __args_5: *const bool,
) {
    IRObject_FromCorpus_Lambda::<tuple_i32_i32_vector_u8_bool>::call_i32_i32_vector_u8_bool(
        ret, __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref_18ef(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_Lambda<tuple_i32_i32_vector_u8>,
    __args_2: *const i32,
    __args_3: *const i32,
    __args_4: *const vector_JsType,
) {
    IRObject_FromCorpus_Lambda::<tuple_i32_i32_vector_u8>::call_i32_i32_vector_u8(
        ret, __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_17172(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_Lambda<__Cr_tuple_39ed7<i32>>,
    __args_2: *const i32,
) {
    IRObject_FromCorpus_Lambda::<__Cr_tuple_39ed7<i32>>::call_i32(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_string_ref_string_ref_Lambda_ref_string_ref_string_ref_88_190be(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_Lambda<tuple_string_string>,
    __args_2: *const string,
    __args_3: *const string,
) {
    IRObject_FromCorpus_Lambda::<tuple_string_string>::call_string_string(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_string_ref_Lambda_ref_string_ref_88_e1d65(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_Lambda<__Cr_tuple_39ed7<string>>,
    __args_2: *const string,
) {
    IRObject_FromCorpus_Lambda::<__Cr_tuple_39ed7<string>>::call_string(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_vector_i32_ref_i32_ref_Lambda_ref_vector_i32_ref_i32_ref_88_228a9(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_Lambda<tuple_vector_i32_i32>,
    __args_2: *const vector_i32,
    __args_3: *const i32,
) {
    IRObject_FromCorpus_Lambda::<tuple_vector_i32_i32>::call_vector_i32_i32(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_u8_ref_37c3(
    ret: *mut IRObject,
    __args: *mut IRObject_FromCorpus_array_u8_16_Lambda,
    __args_2: *const u8,
    __args_3: *const u8,
    __args_4: *const u8,
    __args_5: *const u8,
    __args_6: *const u8,
    __args_7: *const u8,
    __args_8: *const u8,
    __args_9: *const u8,
    __args_10: *const u8,
    __args_11: *const u8,
    __args_12: *const u8,
    __args_13: *const u8,
    __args_14: *const u8,
    __args_15: *const u8,
    __args_16: *const u8,
    __args_17: *const u8,
) {
    IRObject_FromCorpus_array_u8_16_Lambda::call_u8_u8_u8_u8_u8_91e4(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_2282(
    __args: *mut IRObject_ToCorpus_array_i32_4_Lambda_315,
    __args_2: *mut __Cr_optional_15d95<i32>,
    __args_3: *mut __Cr_optional_15d95<i32>,
    __args_4: *mut __Cr_optional_15d95<i32>,
    __args_5: *mut __Cr_optional_15d95<i32>,
) -> optional_array_i32_4 {
    IRObject_ToCorpus_array_i32_4_Lambda_315::call_optional_i32_07a4(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_Lambda_216f(
    ret: *mut __Cr_optional_695cf<tuple_i32_i32_vector_u8_bool, __optional_move_base_tuple_i32_i32_vector_u8_bool_0>,
    __args: *mut IRObject_ToCorpus_Lambda_315<tuple_i32_i32_vector_u8_bool>,
    __args_2: *mut __Cr_optional_15d95<i32>,
    __args_3: *mut __Cr_optional_15d95<i32>,
    __args_4: *mut __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>,
    __args_5: *mut __Cr_optional_15d95<bool>,
) {
    IRObject_ToCorpus_Lambda_315::<tuple_i32_i32_vector_u8_bool>::call_optional_i32_bff8(
        ret, __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_613a(
    ret: *mut __Cr_optional_695cf<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>,
    __args: *mut IRObject_ToCorpus_Lambda_315<tuple_i32_i32_vector_u8>,
    __args_2: *mut __Cr_optional_15d95<i32>,
    __args_3: *mut __Cr_optional_15d95<i32>,
    __args_4: *mut __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>,
) {
    IRObject_ToCorpus_Lambda_315::<tuple_i32_i32_vector_u8>::call_optional_i32_542a(
        ret, __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_optional_i32_ref(
    __args: *mut IRObject_ToCorpus_Lambda_315<__Cr_tuple_39ed7<i32>>,
    __args_2: *mut __Cr_optional_15d95<i32>,
) -> optional_tuple_i32 {
    IRObject_ToCorpus_Lambda_315::<__Cr_tuple_39ed7<i32>>::call_optional_i32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_2830(
    ret: *mut __Cr_optional_695cf<tuple_string_string, __optional_move_base_tuple_string_string_0>,
    __args: *mut IRObject_ToCorpus_Lambda_315<tuple_string_string>,
    __args_2: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __args_3: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
) {
    IRObject_ToCorpus_Lambda_315::<tuple_string_string>::call_optional_string_optional_string(
        ret, __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_optional_string_ref(
    ret: *mut optional_tuple_string,
    __args: *mut IRObject_ToCorpus_Lambda_315<__Cr_tuple_39ed7<string>>,
    __args_2: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
) {
    IRObject_ToCorpus_Lambda_315::<__Cr_tuple_39ed7<string>>::call_optional_string(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_de2b(
    ret: *mut __Cr_optional_695cf<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>,
    __args: *mut IRObject_ToCorpus_Lambda_315<tuple_vector_i32_i32>,
    __args_2: *mut __Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>,
    __args_3: *mut __Cr_optional_15d95<i32>,
) {
    IRObject_ToCorpus_Lambda_315::<tuple_vector_i32_i32>::call_optional_vector_i32_optional_i32(
        ret, __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_e621(
    __args: *mut IRObject_ToCorpus_array_u8_16_Lambda_315,
    __args_2: *mut __Cr_optional_15d95<u8>,
    __args_3: *mut __Cr_optional_15d95<u8>,
    __args_4: *mut __Cr_optional_15d95<u8>,
    __args_5: *mut __Cr_optional_15d95<u8>,
    __args_6: *mut __Cr_optional_15d95<u8>,
    __args_7: *mut __Cr_optional_15d95<u8>,
    __args_8: *mut __Cr_optional_15d95<u8>,
    __args_9: *mut __Cr_optional_15d95<u8>,
    __args_10: *mut __Cr_optional_15d95<u8>,
    __args_11: *mut __Cr_optional_15d95<u8>,
    __args_12: *mut __Cr_optional_15d95<u8>,
    __args_13: *mut __Cr_optional_15d95<u8>,
    __args_14: *mut __Cr_optional_15d95<u8>,
    __args_15: *mut __Cr_optional_15d95<u8>,
    __args_16: *mut __Cr_optional_15d95<u8>,
    __args_17: *mut __Cr_optional_15d95<u8>,
) -> optional_array_u8_16 {
    IRObject_ToCorpus_array_u8_16_Lambda_315::call_optional_u8_af65(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_view_Cord_ref(
    __args: *mut SetMessage_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: *const Cord,
) {
    SetMessage_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_1c8da(
    __args: *mut RunCommand_Lambda_351,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    RunCommand_Lambda_351::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_4d863(
    __args: *mut RunCommand_Lambda_352,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    RunCommand_Lambda_352::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c85ff(__args: *mut RunCommand_Lambda_353) -> bool {
    RunCommand_Lambda_353::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_415c(
    __args: *mut AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    AggregatePrinter_9d32_PrintCorpusValue_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_63c8(
    __args: *mut AggregatePrinter_4064_PrintCorpusValue_Lambda,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    AggregatePrinter_4064_PrintCorpusValue_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0b7f(
    __args: *mut AggregatePrinter_fd57_PrintCorpusValue_Lambda,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    AggregatePrinter_fd57_PrintCorpusValue_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_a2bec(
    __args: *mut __all_of_const_i32_ptr_e180_Lambda,
    __args_2: i32,
) -> bool {
    __all_of_const_i32_ptr_e180_Lambda::call_i32_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_04107(
    __args: *mut __all_of_Lambda<*const Float32, AllResultsEqual_Lambda>,
    __args_2: Float32,
) -> bool {
    __all_of_Lambda::<*const Float32, AllResultsEqual_Lambda>::call_Float32_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_61856(
    __args: *mut __all_of_f1f7_Lambda,
    __args_2: Simd128,
) -> bool {
    __all_of_f1f7_Lambda::call_Simd128_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Regexp_ptr_ref(
    __args: *mut __all_of_Regexp_ptr_ptr_6527_Lambda,
    __args_2: *mut Regexp,
) -> bool {
    __all_of_Regexp_ptr_ptr_6527_Lambda::call_Regexp_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_9dd07(
    __args: *mut __all_of_5988_Lambda,
    __args_2: *mut WasmCode,
) -> bool {
    __all_of_5988_Lambda::call_WasmCode_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6c2d(
    __args: *mut __find_generic_Lambda<*const BasicMember_const_GCed_a77d, *const GCed>,
    __args_2: *const BasicMember_const_GCed_a77d,
) -> bool {
    __find_generic_Lambda::<*const BasicMember_const_GCed_a77d, *const GCed>::call_352f(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_740b1(
    __args: *mut generate___wrap_iter_u32_ptr_Lambda_Lambda,
    __args_2: *mut u32,
) {
    generate___wrap_iter_u32_ptr_Lambda_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_3953(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_i8, *mut tuple_IntervalClosedClosedTag_i8_i8>,
    __args_2: IntervalClosedClosedTag,
    __args_3: i8,
    __args_4: i8,
) -> UniformDistributionWrapper_i8 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_i8, *mut tuple_IntervalClosedClosedTag_i8_i8>::call_b972(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_3049(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_i32, *mut tuple_IntervalClosedClosedTag_i32_i32>,
    __args_2: IntervalClosedClosedTag,
    __args_3: i32,
    __args_4: i32,
) -> UniformDistributionWrapper_i32 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_i32, *mut tuple_IntervalClosedClosedTag_i32_i32>::call_5c75(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_13cb(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u8, *mut tuple_IntervalClosedClosedTag_u8_u8>,
    __args_2: IntervalClosedClosedTag,
    __args_3: u8,
    __args_4: u8,
) -> UniformDistributionWrapper_u8 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u8, *mut tuple_IntervalClosedClosedTag_u8_u8>::call_4980(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_2fa8(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u32, *mut tuple_IntervalClosedClosedTag_u32_u32>,
    __args_2: IntervalClosedClosedTag,
    __args_3: u32,
    __args_4: u32,
) -> UniformDistributionWrapper_u32 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u32, *mut tuple_IntervalClosedClosedTag_u32_u32>::call_2451(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_887f(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_usize, *mut tuple_7de6>,
    __args_2: IntervalClosedClosedTag,
    __args_3: usize,
    __args_4: usize,
) -> UniformDistributionWrapper_usize {
    make_from_tuple_Lambda::<UniformDistributionWrapper_usize, *mut tuple_7de6>::call_d06d(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_e373(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u16, *mut tuple_IntervalClosedClosedTag_u16_u16>,
    __args_2: IntervalClosedClosedTag,
    __args_3: u16,
    __args_4: u16,
) -> UniformDistributionWrapper_u16 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u16, *mut tuple_IntervalClosedClosedTag_u16_u16>::call_2aef(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_66b3(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_i8, *mut tuple_IntervalClosedOpenTag_i8_i8>,
    __args_2: IntervalClosedOpenTag,
    __args_3: i8,
    __args_4: i8,
) -> UniformDistributionWrapper_i8 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_i8, *mut tuple_IntervalClosedOpenTag_i8_i8>::call_a430(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_0090(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_f64, *mut tuple_IntervalClosedOpenTag_f64_f64>,
    __args_2: IntervalClosedOpenTag,
    __args_3: f64,
    __args_4: f64,
) -> UniformDistributionWrapper_f64 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_f64, *mut tuple_IntervalClosedOpenTag_f64_f64>::call_8723(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_96f9(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_i32, *mut tuple_IntervalClosedOpenTag_i32_i32>,
    __args_2: IntervalClosedOpenTag,
    __args_3: i32,
    __args_4: i32,
) -> UniformDistributionWrapper_i32 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_i32, *mut tuple_IntervalClosedOpenTag_i32_i32>::call_39b5(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_690b(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u8, *mut tuple_IntervalClosedOpenTag_u8_u8>,
    __args_2: IntervalClosedOpenTag,
    __args_3: u8,
    __args_4: u8,
) -> UniformDistributionWrapper_u8 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u8, *mut tuple_IntervalClosedOpenTag_u8_u8>::call_b48d(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_953c(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u32, *mut tuple_IntervalClosedOpenTag_u32_u32>,
    __args_2: IntervalClosedOpenTag,
    __args_3: u32,
    __args_4: u32,
) -> UniformDistributionWrapper_u32 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u32, *mut tuple_IntervalClosedOpenTag_u32_u32>::call_83b7(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_0354(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u16, *mut tuple_IntervalClosedOpenTag_u16_u16>,
    __args_2: IntervalClosedOpenTag,
    __args_3: u16,
    __args_4: u16,
) -> UniformDistributionWrapper_u16 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u16, *mut tuple_IntervalClosedOpenTag_u16_u16>::call_9cca(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_bc1f(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_i8, *mut tuple_IntervalOpenClosedTag_i8_i8>,
    __args_2: IntervalOpenClosedTag,
    __args_3: i8,
    __args_4: i8,
) -> UniformDistributionWrapper_i8 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_i8, *mut tuple_IntervalOpenClosedTag_i8_i8>::call_bc42(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_7b49(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_f64, *mut tuple_IntervalOpenClosedTag_f64_f64>,
    __args_2: IntervalOpenClosedTag,
    __args_3: f64,
    __args_4: f64,
) -> UniformDistributionWrapper_f64 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_f64, *mut tuple_IntervalOpenClosedTag_f64_f64>::call_11d3(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_2897(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_i32, *mut tuple_IntervalOpenClosedTag_i32_i32>,
    __args_2: IntervalOpenClosedTag,
    __args_3: i32,
    __args_4: i32,
) -> UniformDistributionWrapper_i32 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_i32, *mut tuple_IntervalOpenClosedTag_i32_i32>::call_520d(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_2d3c(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u8, *mut tuple_IntervalOpenClosedTag_u8_u8>,
    __args_2: IntervalOpenClosedTag,
    __args_3: u8,
    __args_4: u8,
) -> UniformDistributionWrapper_u8 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u8, *mut tuple_IntervalOpenClosedTag_u8_u8>::call_d3ff(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_d235(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u32, *mut tuple_IntervalOpenClosedTag_u32_u32>,
    __args_2: IntervalOpenClosedTag,
    __args_3: u32,
    __args_4: u32,
) -> UniformDistributionWrapper_u32 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u32, *mut tuple_IntervalOpenClosedTag_u32_u32>::call_fad0(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_930f(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_u16, *mut tuple_IntervalOpenClosedTag_u16_u16>,
    __args_2: IntervalOpenClosedTag,
    __args_3: u16,
    __args_4: u16,
) -> UniformDistributionWrapper_u16 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_u16, *mut tuple_IntervalOpenClosedTag_u16_u16>::call_fa2f(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_f64_ref_f64_ref(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_f64, *mut tuple_f64_f64>,
    __args_2: f64,
    __args_3: f64,
) -> UniformDistributionWrapper_f64 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_f64, *mut tuple_f64_f64>::call_f64_ref_f64_ref(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_f64_ref_Lambda_ref_f64_ref_88_9397e(
    __args: *mut make_from_tuple_fdb5_Lambda,
    __args_2: f64,
) -> bernoulli_distribution {
    make_from_tuple_fdb5_Lambda::__Cr_call_f64_ref_f64_ref_const_1399_ec1ab(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_f64_ref_Lambda_ref_f64_ref_88_5ae96(
    __args: *mut make_from_tuple_aae8_Lambda,
    __args_2: f64,
) -> poisson_distribution<i32> {
    make_from_tuple_aae8_Lambda::__Cr_call_f64_ref_f64_ref_const_1399_dd428(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref_f64_ref_f64_ref(
    __args: *mut make_from_tuple_f8c2_Lambda,
    __args_2: i32,
    __args_3: f64,
    __args_4: f64,
) -> zipf_distribution<i32> {
    make_from_tuple_f8c2_Lambda::call_i32_ref_f64_ref_f64_ref(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref_i32_ref(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_i32, *mut tuple_i32_i32>,
    __args_2: i32,
    __args_3: i32,
) -> UniformDistributionWrapper_i32 {
    make_from_tuple_Lambda::<UniformDistributionWrapper_i32, *mut tuple_i32_i32>::call_i32_ref_i32_ref(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_usize_ref_f64_ref_f64_ref(
    __args: *mut make_from_tuple_1ded_Lambda,
    __args_2: usize,
    __args_3: f64,
    __args_4: f64,
) -> zipf_distribution<usize> {
    make_from_tuple_1ded_Lambda::call_usize_ref_f64_ref_f64_ref(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_usize_ref_usize_ref(
    __args: *mut make_from_tuple_Lambda<UniformDistributionWrapper_usize, *mut tuple_usize_usize>,
    __args_2: usize,
    __args_3: usize,
) -> UniformDistributionWrapper_usize {
    make_from_tuple_Lambda::<UniformDistributionWrapper_usize, *mut tuple_usize_usize>::call_usize_ref_usize_ref(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_125d(
    __args: *mut __dtor___destroy_Lambda<__traits_e027>,
    __args_2: *mut __alt<0, tuple_4b37>,
) {
    __dtor___destroy_Lambda::<__traits_e027>::call_5f17(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_0761d(
    __args: *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
    __args_2: *mut __alt<0, FunctionType>,
) {
    __dtor___destroy_Lambda::<__traits_FunctionType_17e1>::call___alt_0_FunctionType(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_74b2(
    __args: *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
    __args_2: *mut __alt_1_tuple_list_CopyableAny,
) {
    __dtor___destroy_Lambda::<__traits_CopyableAny_afc7>::call___alt_1_tuple_list_CopyableAny(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_2149(__args: *mut __dtor___destroy_Lambda<__traits_e027>, __args_2: *mut __alt_1_67f6) {
    __dtor___destroy_Lambda::<__traits_e027>::call_f640(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_b48b8(
    __args: *mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>,
    __args_2: *mut __alt<1, StructType>,
) {
    __dtor___destroy_Lambda::<__traits_FunctionType_17e1>::call___alt_1_StructType(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_28a3(
    __args: *mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>,
    __args_2: *mut __alt_2_81b2,
) {
    __dtor___destroy_Lambda::<__traits_CopyableAny_afc7>::call_c583(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_34fd(
    __args: *mut __dtor___destroy_Lambda<__traits_monostate_25bd>,
    __args_2: *mut __alt<2, vector_ASTNode>,
) {
    __dtor___destroy_Lambda::<__traits_monostate_25bd>::call___alt_2_vector_ASTNode(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_c6b0(
    __args: *mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>,
    __args_2: *mut __alt<4, vector_IRObject>,
) {
    __dtor___destroy_Lambda::<__traits_monostate_usize_26d2>::call___alt_4_vector_IRObject(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_8ec8e(
    __args: *mut __ctor_5be1___generic_construct_7c08_Lambda,
    __args_2: *const __alt<0, CopyableAny>,
) {
    __ctor_5be1___generic_construct_7c08_Lambda::__variant_detail_call___alt_0_CopyableAny_ref___alt_0_CopyableAny_ref_const_834_7385f(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_0_CopyableAny_ref_Lambda_ref___alt_0_CopyableAny_ref_88_e4cd6(
    __args: *mut __ctor_7157___generic_construct_05c6_Lambda,
    __args_2: *const __alt<0, CopyableAny>,
) {
    __ctor_7157___generic_construct_05c6_Lambda::__variant_detail_call___alt_0_CopyableAny_ref___alt_0_CopyableAny_ref_const_834_212ed(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_e16a(
    __args: *mut __ctor_659e___generic_construct_db0e_Lambda,
    __args_2: *const __alt<0, tuple_4b37>,
) {
    __ctor_659e___generic_construct_db0e_Lambda::call_f6ff(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_75ce(
    __args: *mut __ctor_9bd8___generic_construct_38be_Lambda,
    __args_2: *const __alt<0, tuple_7018>,
) {
    __ctor_9bd8___generic_construct_38be_Lambda::call_3b62(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_0_FunctionType_ref_Lambda_ref___alt_0_FunctionType_ref_88_5e97a(
    __args: *mut __ctor_c3ab___generic_construct_f304_Lambda,
    __args_2: *const __alt<0, FunctionType>,
) {
    __ctor_c3ab___generic_construct_f304_Lambda::call___alt_0_FunctionType_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_1_CopyableAny_ref(
    __args: *mut __ctor_7157___generic_construct_05c6_Lambda,
    __args_2: *const __alt<1, CopyableAny>,
) {
    __ctor_7157___generic_construct_05c6_Lambda::call___alt_1_CopyableAny_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_23b7(
    __args: *mut __ctor_5be1___generic_construct_7c08_Lambda,
    __args_2: *const __alt_1_tuple_list_CopyableAny,
) {
    __ctor_5be1___generic_construct_7c08_Lambda::call_8785(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_785e(
    __args: *mut __ctor_9bd8___generic_construct_38be_Lambda,
    __args_2: *const __alt<1, tuple_7018>,
) {
    __ctor_9bd8___generic_construct_38be_Lambda::call_c125(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_a086(
    __args: *mut __ctor_659e___generic_construct_db0e_Lambda,
    __args_2: *const __alt_1_67f6,
) {
    __ctor_659e___generic_construct_db0e_Lambda::call_61e1(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_1_vector_Edge_ref(
    __args: *mut __ctor_aca6___generic_construct_9479_Lambda,
    __args_2: *const __alt<1, __Cr_vector_Edge_d92ad>,
) {
    __ctor_aca6___generic_construct_9479_Lambda::call___alt_1_vector_Edge_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_1_StructType_ref_Lambda_ref___alt_1_StructType_ref_88_d1cb8(
    __args: *mut __ctor_c3ab___generic_construct_f304_Lambda,
    __args_2: *const __alt<1, StructType>,
) {
    __ctor_c3ab___generic_construct_f304_Lambda::call___alt_1_StructType_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_2_CopyableAny_ref(
    __args: *mut __ctor_7157___generic_construct_05c6_Lambda,
    __args_2: *const __alt<2, CopyableAny>,
) {
    __ctor_7157___generic_construct_05c6_Lambda::call___alt_2_CopyableAny_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_efe4(
    __args: *mut __ctor_5be1___generic_construct_7c08_Lambda,
    __args_2: *const __alt_2_81b2,
) {
    __ctor_5be1___generic_construct_7c08_Lambda::call_9f66(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_714c(
    __args: *mut __ctor_659e___generic_construct_db0e_Lambda,
    __args_2: *const __alt_2_56a9,
) {
    __ctor_659e___generic_construct_db0e_Lambda::call_c52e(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_fcdf(
    __args: *mut __ctor_aca6___generic_construct_9479_Lambda,
    __args_2: *const __alt<2, vector_ASTNode>,
) {
    __ctor_aca6___generic_construct_9479_Lambda::call___alt_2_vector_ASTNode_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_2_ArrayType_ref(
    __args: *mut __ctor_c3ab___generic_construct_f304_Lambda,
    __args_2: *const __alt<2, ArrayType>,
) {
    __ctor_c3ab___generic_construct_f304_Lambda::call___alt_2_ArrayType_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_3_CopyableAny_ref(
    __args: *mut __ctor_7157___generic_construct_05c6_Lambda,
    __args_2: *const __alt<3, CopyableAny>,
) {
    __ctor_7157___generic_construct_05c6_Lambda::call___alt_3_CopyableAny_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_3_string_ref(
    __args: *mut __ctor_fefc___generic_construct_9641_Lambda,
    __args_2: *const __alt<3, string>,
) {
    __ctor_fefc___generic_construct_9641_Lambda::call___alt_3_string_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ef1c(
    __args: *mut __ctor_fefc___generic_construct_9641_Lambda,
    __args_2: *const __alt<4, vector_IRObject>,
) {
    __ctor_fefc___generic_construct_9641_Lambda::call___alt_4_vector_IRObject_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_0_CopyableAny_Lambda_ref___alt_0_CopyableAny_ref_88_a679d(
    __args: *mut __ctor_5be1___generic_construct_2e81_Lambda,
    __args_2: *mut __alt<0, CopyableAny>,
) {
    __ctor_5be1___generic_construct_2e81_Lambda::__variant_detail_call___alt_0_CopyableAny___alt_0_CopyableAny_ref_const_834_f8089(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda___alt_0_CopyableAny_Lambda_ref___alt_0_CopyableAny_ref_88_f7927(
    __args: *mut __ctor_7157___generic_construct_bcd9_Lambda,
    __args_2: *mut __alt<0, CopyableAny>,
) {
    __ctor_7157___generic_construct_bcd9_Lambda::__variant_detail_call___alt_0_CopyableAny___alt_0_CopyableAny_ref_const_834_f3248(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_924b(
    __args: *mut __ctor_659e___generic_construct_e9f4_Lambda,
    __args_2: *mut __alt<0, tuple_4b37>,
) {
    __ctor_659e___generic_construct_e9f4_Lambda::call_2b2a(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_b2ce(
    __args: *mut __ctor_9bd8___generic_construct_0fa4_Lambda,
    __args_2: *mut __alt<0, tuple_7018>,
) {
    __ctor_9bd8___generic_construct_0fa4_Lambda::call_3c2b(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_0_FunctionType(
    __args: *mut __ctor_c3ab___generic_construct_7013_Lambda,
    __args_2: *mut __alt<0, FunctionType>,
) {
    __ctor_c3ab___generic_construct_7013_Lambda::call___alt_0_FunctionType(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_1_CopyableAny(
    __args: *mut __ctor_7157___generic_construct_bcd9_Lambda,
    __args_2: *mut __alt<1, CopyableAny>,
) {
    __ctor_7157___generic_construct_bcd9_Lambda::call___alt_1_CopyableAny(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_92dc(
    __args: *mut __ctor_5be1___generic_construct_2e81_Lambda,
    __args_2: *mut __alt_1_tuple_list_CopyableAny,
) {
    __ctor_5be1___generic_construct_2e81_Lambda::call___alt_1_tuple_list_CopyableAny(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_e3be(
    __args: *mut __ctor_9bd8___generic_construct_0fa4_Lambda,
    __args_2: *mut __alt<1, tuple_7018>,
) {
    __ctor_9bd8___generic_construct_0fa4_Lambda::call_7cd8(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_2e77(
    __args: *mut __ctor_659e___generic_construct_e9f4_Lambda,
    __args_2: *mut __alt_1_67f6,
) {
    __ctor_659e___generic_construct_e9f4_Lambda::call_f9c0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_1_vector_Edge(
    __args: *mut __ctor_aca6___generic_construct_1a17_Lambda,
    __args_2: *mut __alt<1, __Cr_vector_Edge_d92ad>,
) {
    __ctor_aca6___generic_construct_1a17_Lambda::call___alt_1_vector_Edge(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_1_StructType(
    __args: *mut __ctor_c3ab___generic_construct_7013_Lambda,
    __args_2: *mut __alt<1, StructType>,
) {
    __ctor_c3ab___generic_construct_7013_Lambda::call___alt_1_StructType(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_2_CopyableAny(
    __args: *mut __ctor_7157___generic_construct_bcd9_Lambda,
    __args_2: *mut __alt<2, CopyableAny>,
) {
    __ctor_7157___generic_construct_bcd9_Lambda::call___alt_2_CopyableAny(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_e4ff(
    __args: *mut __ctor_5be1___generic_construct_2e81_Lambda,
    __args_2: *mut __alt_2_81b2,
) {
    __ctor_5be1___generic_construct_2e81_Lambda::call_6d1c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_138a(
    __args: *mut __ctor_659e___generic_construct_e9f4_Lambda,
    __args_2: *mut __alt_2_56a9,
) {
    __ctor_659e___generic_construct_e9f4_Lambda::call_5ee3(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_2_vector_ASTNode(
    __args: *mut __ctor_aca6___generic_construct_1a17_Lambda,
    __args_2: *mut __alt<2, vector_ASTNode>,
) {
    __ctor_aca6___generic_construct_1a17_Lambda::call___alt_2_vector_ASTNode(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_2_ArrayType(
    __args: *mut __ctor_c3ab___generic_construct_7013_Lambda,
    __args_2: *mut __alt<2, ArrayType>,
) {
    __ctor_c3ab___generic_construct_7013_Lambda::call___alt_2_ArrayType(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_3_CopyableAny(
    __args: *mut __ctor_7157___generic_construct_bcd9_Lambda,
    __args_2: *mut __alt<3, CopyableAny>,
) {
    __ctor_7157___generic_construct_bcd9_Lambda::call___alt_3_CopyableAny(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_3_string(
    __args: *mut __ctor_fefc___generic_construct_30a9_Lambda,
    __args_2: *mut __alt<3, string>,
) {
    __ctor_fefc___generic_construct_30a9_Lambda::call___alt_3_string(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_4_vector_IRObject(
    __args: *mut __ctor_fefc___generic_construct_30a9_Lambda,
    __args_2: *mut __alt<4, vector_IRObject>,
) {
    __ctor_fefc___generic_construct_30a9_Lambda::call___alt_4_vector_IRObject(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_3bdb(
    __args: *mut __assignment_a117___generic_assign_5ec1_Lambda,
    __args_2: *mut __alt<0, monostate>,
    __args_3: *const __alt<0, monostate>,
) {
    __assignment_a117___generic_assign_5ec1_Lambda::call_1033(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_c0e8(
    __args: *mut __assignment_a117___generic_assign_d70a_Lambda,
    __args_2: *mut __alt<0, monostate>,
    __args_3: *mut __alt<0, monostate>,
) {
    __assignment_a117___generic_assign_d70a_Lambda::call_7236(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_f9aa(
    __args: *mut __assignment_5254___generic_assign_dbd6_Lambda,
    __args_2: *mut __alt<0, FunctionType>,
    __args_3: *mut __alt<0, FunctionType>,
) {
    __assignment_5254___generic_assign_dbd6_Lambda::call_5b07(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_f1b4(
    __args: *mut __assignment_a117___generic_assign_5ec1_Lambda,
    __args_2: *mut __alt<1, __Cr_vector_Edge_d92ad>,
    __args_3: *const __alt<1, __Cr_vector_Edge_d92ad>,
) {
    __assignment_a117___generic_assign_5ec1_Lambda::call_83f6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_0ab0(
    __args: *mut __assignment_a117___generic_assign_d70a_Lambda,
    __args_2: *mut __alt<1, __Cr_vector_Edge_d92ad>,
    __args_3: *mut __alt<1, __Cr_vector_Edge_d92ad>,
) {
    __assignment_a117___generic_assign_d70a_Lambda::call_ac26(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_d597(
    __args: *mut __assignment_5254___generic_assign_dbd6_Lambda,
    __args_2: *mut __alt<1, StructType>,
    __args_3: *mut __alt<1, StructType>,
) {
    __assignment_5254___generic_assign_dbd6_Lambda::call_d86c(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_f22a(
    __args: *mut __assignment_a117___generic_assign_5ec1_Lambda,
    __args_2: *mut __alt<2, vector_ASTNode>,
    __args_3: *const __alt<2, vector_ASTNode>,
) {
    __assignment_a117___generic_assign_5ec1_Lambda::call_e134(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_1526(
    __args: *mut __assignment_a117___generic_assign_d70a_Lambda,
    __args_2: *mut __alt<2, vector_ASTNode>,
    __args_3: *mut __alt<2, vector_ASTNode>,
) {
    __assignment_a117___generic_assign_d70a_Lambda::call_b793(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_feac(
    __args: *mut __assignment_5254___generic_assign_dbd6_Lambda,
    __args_2: *mut __alt<2, ArrayType>,
    __args_3: *mut __alt<2, ArrayType>,
) {
    __assignment_5254___generic_assign_dbd6_Lambda::call_1d58(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_84ffe(
    __args: *mut Prog_GetDFA_Lambda_1810,
    __args_2: *mut Prog,
) {
    Prog_GetDFA_Lambda_1810::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_40751(
    __args: *mut Prog_GetDFA_Lambda_1815,
    __args_2: *mut Prog,
) {
    Prog_GetDFA_Lambda_1815::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_e7125(
    __args: *mut Prog_GetDFA_Lambda_1820,
    __args_2: *mut Prog,
) {
    Prog_GetDFA_Lambda_1820::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_pair_i32_i32_ref(
    __args: *mut ByteMapBuilder_Recolor_Lambda,
    __args_2: pair<i32, i32>,
) -> bool {
    ByteMapBuilder_Recolor_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_fd5b6(__args: *mut RE2_Init_Lambda) { RE2_Init_Lambda::call(__args); }

#[inline]
pub unsafe fn __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_8a934(
    __args: *mut RE2_ReverseProg_Lambda,
    __args_2: *const RE2,
) {
    RE2_ReverseProg_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_5a642(
    __args: *mut RE2_NamedCapturingGroups_Lambda,
    __args_2: *const RE2,
) {
    RE2_NamedCapturingGroups_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_911f8(
    __args: *mut RE2_CapturingGroupNames_Lambda,
    __args_2: *const RE2,
) {
    RE2_CapturingGroupNames_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_6ec70(__args: *mut Regexp_Incref_Lambda) {
    Regexp_Incref_Lambda::call(__args);
}

#[inline]
pub unsafe fn __invoke_35d6(__args: *mut HashKey_e643, __args_2: usize) -> usize {
    HashKey_e643::container_internal_call_usize_const_26a09(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9ff7(__args: *mut HashKey_864a, __args_2: usize) -> usize {
    HashKey_864a::container_internal_call_usize_const_ecfed(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fda5(__args: *mut HashKey_d8e6, __args_2: usize) -> usize {
    HashKey_d8e6::container_internal_call_usize_const_4c61a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_HashKey_Hash_u8_i8_1_0_ref_usize(__args: *mut HashKey_Hash_u8_i8_1_0, __args_2: usize) -> usize {
    HashKey_Hash_u8_i8_1_0::container_internal_call_usize_const_27350(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_HashKey_Hash_u8_u8_1_0_ref_usize(__args: *mut HashKey_Hash_u8_u8_1_0, __args_2: usize) -> usize {
    HashKey_Hash_u8_u8_1_0::container_internal_call_usize_const_c9dc3(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_80b9(__args: *mut HashKey_Hash_u32_i32_1_0, __args_2: usize) -> usize {
    HashKey_Hash_u32_i32_1_0::container_internal_call_usize_const_77dcf(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_88ea(__args: *mut HashKey_Hash_u16_u16_1_0, __args_2: usize) -> usize {
    HashKey_Hash_u16_u16_1_0::container_internal_call_usize_const_5d486(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7e8c(__args: *mut HashKey_ef0b, __args_2: usize) -> usize {
    HashKey_ef0b::container_internal_call_usize_const_8836d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b4ee(__args: *mut HashKey_StateHash_State_ptr_0_8, __args_2: usize) -> usize {
    HashKey_StateHash_State_ptr_0_8::container_internal_call_usize_const_46056(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_11b5(__args: *mut HashKey_PrefilterHash_Prefilter_ptr_0_8, __args_2: usize) -> usize {
    HashKey_PrefilterHash_Prefilter_ptr_0_8::container_internal_call_usize_const_530c5(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_f3b4c(
    __args: *const ArbitraryFloat32_Lambda_279,
    __args_2: Float32,
) -> optional_tuple_u32 {
    ArbitraryFloat32_Lambda_279::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_8cb74(
    __args: *const ArbitrarySimd_Lambda_653,
    __args_2: Simd128,
) -> __Cr_optional_695cf<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1> {
    ArbitrarySimd_Lambda_653::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ea8c8(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda::internal_call_FuzzTest_ref_const_0bcb8(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_2f4ed(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda::internal_call_FuzzTest_ref_const_a5aa6(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_486a7(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda::internal_call_FuzzTest_ref_const_699e9(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_76089(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda::internal_call_FuzzTest_ref_const_4a05c(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ba632(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda::internal_call_FuzzTest_ref_const_53c0d(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_4d706(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda::internal_call_FuzzTest_ref_const_6d525(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ba2ea(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda::internal_call_FuzzTest_ref_const_50951(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_57099(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda::internal_call_FuzzTest_ref_const_92a9c(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9ef98(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda::internal_call_FuzzTest_ref_const_2fc74(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_4269f(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda::internal_call_FuzzTest_ref_const_9198e(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_a0424(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda::internal_call_FuzzTest_ref_const_c18fc(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_dcbde(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda::internal_call_FuzzTest_ref_const_d7ef8(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_16f8f(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda::internal_call_FuzzTest_ref_const_64eab(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_a72d2(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda::internal_call_FuzzTest_ref_const_c7d46(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_94a31(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda::internal_call_FuzzTest_ref_const_647b5(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9c727(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda::internal_call_FuzzTest_ref_const_8dba7(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_7cc67(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda::internal_call_FuzzTest_ref_const_1e386(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d5975(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda::internal_call_FuzzTest_ref_const_45bef(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_cf5ca(
    __args: *const RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    __args_2: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda::internal_call_FuzzTest_ref_const_0eeb1(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ac3f(
    __args: *const Runtime_ctor_Lambda_244,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: Span<string, *const string>,
) {
    Runtime_ctor_Lambda_244::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_358e(
    __args: *const AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: Span<string, *const string>,
) {
    Impl::<CoreImpl_0_void_ce91>::call_string_view(__args as *const Impl<CoreImpl_0_void_ce91>, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_BinaryOutputVisitor_f64_ref(__args: *mut BinaryOutputVisitor, __args_2: f64) {
    BinaryOutputVisitor::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_d655(__args: *mut BinaryOutputVisitor, __args_2: monostate) {
    BinaryOutputVisitor::call_monostate(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_BinaryOutputVisitor_string_ref(__args: *mut BinaryOutputVisitor, __args_2: *const string) {
    BinaryOutputVisitor::call_string_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_fddd(__args: *mut BinaryOutputVisitor, __args_2: *const vector_IRObject) {
    BinaryOutputVisitor::call_vector_IRObject_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_BinaryOutputVisitor_usize_ref(__args: *mut BinaryOutputVisitor, __args_2: usize) {
    BinaryOutputVisitor::call_usize(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_ImplBernoulli_ref_f64_ref(__args: *mut ImplBernoulli, __args_2: f64) -> bool {
    ImplBernoulli::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplBeta_f64_ref_f64_ref_f64_ref(
    __args: *mut ImplBeta<f64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    ImplBeta::<f64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ImplBeta_f32_ref_f32_ref_f32_ref(
    __args: *mut ImplBeta<f32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    ImplBeta::<f32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ImplExponential_f64_ref_f64_ref(__args: *mut ImplExponential<f64>, __args_2: f64) -> f64 {
    ImplExponential::<f64>::call_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplExponential_f32_ref_f32_ref(__args: *mut ImplExponential<f32>, __args_2: f32) -> f32 {
    ImplExponential::<f32>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_25f6(__args: *mut ImplGaussian<f64>, __args_2: f64, __args_3: f64) -> f64 {
    ImplGaussian::<f64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_c552(__args: *mut ImplGaussian<f32>, __args_2: f32, __args_3: f32) -> f32 {
    ImplGaussian::<f32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_c241(__args: *mut ImplLogUniform<i32>, __args_2: i32, __args_3: i32, __args_4: i32) -> i32 {
    ImplLogUniform::<i32>::call_i32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_8155(__args: *mut ImplLogUniform<i64>, __args_2: i64, __args_3: i64, __args_4: i64) -> i64 {
    ImplLogUniform::<i64>::call_i64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_8c42(
    __args: *mut ImplLogUniform<isize>,
    __args_2: isize,
    __args_3: isize,
    __args_4: isize,
) -> isize {
    ImplLogUniform::<isize>::call_isize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_6174(__args: *mut ImplLogUniform<i16>, __args_2: i16, __args_3: i16, __args_4: i16) -> i16 {
    ImplLogUniform::<i16>::call_i16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ece9(__args: *mut ImplLogUniform<u8>, __args_2: u8, __args_3: u8, __args_4: u8) -> u8 {
    ImplLogUniform::<u8>::call_u8(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_37cf(__args: *mut ImplLogUniform<u32>, __args_2: u32, __args_3: u32, __args_4: u32) -> u32 {
    ImplLogUniform::<u32>::call_u32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_4b4b(__args: *mut ImplLogUniform<u64>, __args_2: u64, __args_3: u64, __args_4: u64) -> u64 {
    ImplLogUniform::<u64>::call_u64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_13bf(
    __args: *mut ImplLogUniform<usize>,
    __args_2: usize,
    __args_3: usize,
    __args_4: usize,
) -> usize {
    ImplLogUniform::<usize>::call_usize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_76bc(__args: *mut ImplLogUniform<u16>, __args_2: u16, __args_3: u16, __args_4: u16) -> u16 {
    ImplLogUniform::<u16>::call_u16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_i32_ref_f64_ref(__args: *mut ImplPoisson<i32>, __args_2: f64) -> i32 {
    ImplPoisson::<i32>::local_call_f64_c704b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_i64_ref_f64_ref(__args: *mut ImplPoisson<i64>, __args_2: f64) -> i64 {
    ImplPoisson::<i64>::local_call_f64_3b0e5(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_isize_ref_f64_ref(__args: *mut ImplPoisson<isize>, __args_2: f64) -> isize {
    ImplPoisson::<isize>::local_call_f64_6230d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_i16_ref_f64_ref(__args: *mut ImplPoisson<i16>, __args_2: f64) -> i16 {
    ImplPoisson::<i16>::local_call_f64_584f8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_u8_ref_f64_ref(__args: *mut ImplPoisson<u8>, __args_2: f64) -> u8 {
    ImplPoisson::<u8>::local_call_f64_5a9e2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_u32_ref_f64_ref(__args: *mut ImplPoisson<u32>, __args_2: f64) -> u32 {
    ImplPoisson::<u32>::local_call_f64_b757b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_u64_ref_f64_ref(__args: *mut ImplPoisson<u64>, __args_2: f64) -> u64 {
    ImplPoisson::<u64>::local_call_f64_3c648(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_usize_ref_f64_ref(__args: *mut ImplPoisson<usize>, __args_2: f64) -> usize {
    ImplPoisson::<usize>::local_call_f64_baccb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ImplPoisson_u16_ref_f64_ref(__args: *mut ImplPoisson<u16>, __args_2: f64) -> u16 {
    ImplPoisson::<u16>::local_call_f64_d1a2f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bfd8(
    __args: *mut ImplUniform<f64>,
    __args_2: IntervalClosedClosedTag,
    __args_3: f64,
    __args_4: f64,
) -> f64 {
    ImplUniform::<f64>::call_IntervalClosedClosedTag_f64_f64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_6a88(
    __args: *mut ImplUniform<f64>,
    __args_2: IntervalClosedOpenTag,
    __args_3: f64,
    __args_4: f64,
) -> f64 {
    ImplUniform::<f64>::call_IntervalClosedOpenTag_f64_f64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_7b67(
    __args: *mut ImplUniform<f64>,
    __args_2: IntervalOpenClosedTag,
    __args_3: f64,
    __args_4: f64,
) -> f64 {
    ImplUniform::<f64>::call_IntervalOpenClosedTag_f64_f64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_010b(
    __args: *mut ImplUniform<f64>,
    __args_2: IntervalOpenOpenTag,
    __args_3: f64,
    __args_4: f64,
) -> f64 {
    ImplUniform::<f64>::call_IntervalOpenOpenTag_f64_f64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_aebd(__args: *mut ImplUniform<f64>, __args_2: f64, __args_3: f64) -> f64 {
    ImplUniform::<f64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_9b11(
    __args: *mut ImplUniform<f32>,
    __args_2: IntervalClosedClosedTag,
    __args_3: f32,
    __args_4: f32,
) -> f32 {
    ImplUniform::<f32>::call_IntervalClosedClosedTag_f32_f32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ace3(
    __args: *mut ImplUniform<f32>,
    __args_2: IntervalClosedOpenTag,
    __args_3: f32,
    __args_4: f32,
) -> f32 {
    ImplUniform::<f32>::call_IntervalClosedOpenTag_f32_f32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_cda4(
    __args: *mut ImplUniform<f32>,
    __args_2: IntervalOpenClosedTag,
    __args_3: f32,
    __args_4: f32,
) -> f32 {
    ImplUniform::<f32>::call_IntervalOpenClosedTag_f32_f32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ff4e(
    __args: *mut ImplUniform<f32>,
    __args_2: IntervalOpenOpenTag,
    __args_3: f32,
    __args_4: f32,
) -> f32 {
    ImplUniform::<f32>::call_IntervalOpenOpenTag_f32_f32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_f882(__args: *mut ImplUniform<f32>, __args_2: f32, __args_3: f32) -> f32 {
    ImplUniform::<f32>::call_f32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_031c(
    __args: *mut ImplUniform<i32>,
    __args_2: IntervalClosedClosedTag,
    __args_3: i32,
    __args_4: i32,
) -> i32 {
    ImplUniform::<i32>::call_IntervalClosedClosedTag_i32_i32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_0bcd(
    __args: *mut ImplUniform<i32>,
    __args_2: IntervalClosedOpenTag,
    __args_3: i32,
    __args_4: i32,
) -> i32 {
    ImplUniform::<i32>::call_IntervalClosedOpenTag_i32_i32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_a45e(
    __args: *mut ImplUniform<i32>,
    __args_2: IntervalOpenClosedTag,
    __args_3: i32,
    __args_4: i32,
) -> i32 {
    ImplUniform::<i32>::call_IntervalOpenClosedTag_i32_i32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_e743(
    __args: *mut ImplUniform<i32>,
    __args_2: IntervalOpenOpenTag,
    __args_3: i32,
    __args_4: i32,
) -> i32 {
    ImplUniform::<i32>::call_IntervalOpenOpenTag_i32_i32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_10c8(__args: *mut ImplUniform<i32>, __args_2: i32, __args_3: i32) -> i32 {
    ImplUniform::<i32>::call_i32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_e19f(
    __args: *mut ImplUniform<i64>,
    __args_2: IntervalClosedClosedTag,
    __args_3: i64,
    __args_4: i64,
) -> i64 {
    ImplUniform::<i64>::call_IntervalClosedClosedTag_i64_i64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_443a(
    __args: *mut ImplUniform<i64>,
    __args_2: IntervalClosedOpenTag,
    __args_3: i64,
    __args_4: i64,
) -> i64 {
    ImplUniform::<i64>::call_IntervalClosedOpenTag_i64_i64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_4553(
    __args: *mut ImplUniform<i64>,
    __args_2: IntervalOpenClosedTag,
    __args_3: i64,
    __args_4: i64,
) -> i64 {
    ImplUniform::<i64>::call_IntervalOpenClosedTag_i64_i64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_afa9(
    __args: *mut ImplUniform<i64>,
    __args_2: IntervalOpenOpenTag,
    __args_3: i64,
    __args_4: i64,
) -> i64 {
    ImplUniform::<i64>::call_IntervalOpenOpenTag_i64_i64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_9106(__args: *mut ImplUniform<i64>, __args_2: i64, __args_3: i64) -> i64 {
    ImplUniform::<i64>::call_i64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_d20b(
    __args: *mut ImplUniform<isize>,
    __args_2: IntervalClosedClosedTag,
    __args_3: isize,
    __args_4: isize,
) -> isize {
    ImplUniform::<isize>::call_IntervalClosedClosedTag_isize_isize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_5df9(
    __args: *mut ImplUniform<isize>,
    __args_2: IntervalClosedOpenTag,
    __args_3: isize,
    __args_4: isize,
) -> isize {
    ImplUniform::<isize>::call_IntervalClosedOpenTag_isize_isize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_0fca(
    __args: *mut ImplUniform<isize>,
    __args_2: IntervalOpenClosedTag,
    __args_3: isize,
    __args_4: isize,
) -> isize {
    ImplUniform::<isize>::call_IntervalOpenClosedTag_isize_isize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_31ca(
    __args: *mut ImplUniform<isize>,
    __args_2: IntervalOpenOpenTag,
    __args_3: isize,
    __args_4: isize,
) -> isize {
    ImplUniform::<isize>::call_IntervalOpenOpenTag_isize_isize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_cebc(__args: *mut ImplUniform<isize>, __args_2: isize, __args_3: isize) -> isize {
    ImplUniform::<isize>::call_isize(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_46d6(
    __args: *mut ImplUniform<i16>,
    __args_2: IntervalClosedClosedTag,
    __args_3: i16,
    __args_4: i16,
) -> i16 {
    ImplUniform::<i16>::call_IntervalClosedClosedTag_i16_i16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_f33b(
    __args: *mut ImplUniform<i16>,
    __args_2: IntervalClosedOpenTag,
    __args_3: i16,
    __args_4: i16,
) -> i16 {
    ImplUniform::<i16>::call_IntervalClosedOpenTag_i16_i16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_777b(
    __args: *mut ImplUniform<i16>,
    __args_2: IntervalOpenClosedTag,
    __args_3: i16,
    __args_4: i16,
) -> i16 {
    ImplUniform::<i16>::call_IntervalOpenClosedTag_i16_i16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_d3dd(
    __args: *mut ImplUniform<i16>,
    __args_2: IntervalOpenOpenTag,
    __args_3: i16,
    __args_4: i16,
) -> i16 {
    ImplUniform::<i16>::call_IntervalOpenOpenTag_i16_i16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_8e05(__args: *mut ImplUniform<i16>, __args_2: i16, __args_3: i16) -> i16 {
    ImplUniform::<i16>::call_i16(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_0196(
    __args: *mut ImplUniform<u8>,
    __args_2: IntervalClosedClosedTag,
    __args_3: u8,
    __args_4: u8,
) -> u8 {
    ImplUniform::<u8>::call_IntervalClosedClosedTag_u8_u8(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_b7d3(
    __args: *mut ImplUniform<u8>,
    __args_2: IntervalClosedOpenTag,
    __args_3: u8,
    __args_4: u8,
) -> u8 {
    ImplUniform::<u8>::call_IntervalClosedOpenTag_u8_u8(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ce04(
    __args: *mut ImplUniform<u8>,
    __args_2: IntervalOpenClosedTag,
    __args_3: u8,
    __args_4: u8,
) -> u8 {
    ImplUniform::<u8>::call_IntervalOpenClosedTag_u8_u8(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_9663(
    __args: *mut ImplUniform<u8>,
    __args_2: IntervalOpenOpenTag,
    __args_3: u8,
    __args_4: u8,
) -> u8 {
    ImplUniform::<u8>::call_IntervalOpenOpenTag_u8_u8(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplUniform_u8_ref_u8_ref_u8_ref(
    __args: *mut ImplUniform<u8>,
    __args_2: u8,
    __args_3: u8,
) -> u8 {
    ImplUniform::<u8>::call_u8(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ImplUniform_u8_ref(__args: *mut ImplUniform<u8>) -> u8 {
    ImplUniform::<u8>::local_call_73e0b(__args)
}

#[inline]
pub unsafe fn __invoke_a953(
    __args: *mut ImplUniform<u32>,
    __args_2: IntervalClosedClosedTag,
    __args_3: u32,
    __args_4: u32,
) -> u32 {
    ImplUniform::<u32>::call_IntervalClosedClosedTag_u32_u32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_822e(
    __args: *mut ImplUniform<u32>,
    __args_2: IntervalClosedOpenTag,
    __args_3: u32,
    __args_4: u32,
) -> u32 {
    ImplUniform::<u32>::call_IntervalClosedOpenTag_u32_u32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_9740(
    __args: *mut ImplUniform<u32>,
    __args_2: IntervalOpenClosedTag,
    __args_3: u32,
    __args_4: u32,
) -> u32 {
    ImplUniform::<u32>::call_IntervalOpenClosedTag_u32_u32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_9553(
    __args: *mut ImplUniform<u32>,
    __args_2: IntervalOpenOpenTag,
    __args_3: u32,
    __args_4: u32,
) -> u32 {
    ImplUniform::<u32>::call_IntervalOpenOpenTag_u32_u32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_8d16(__args: *mut ImplUniform<u32>, __args_2: u32, __args_3: u32) -> u32 {
    ImplUniform::<u32>::call_u32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ImplUniform_u32_ref(__args: *mut ImplUniform<u32>) -> u32 {
    ImplUniform::<u32>::local_call_a1ea7(__args)
}

#[inline]
pub unsafe fn __invoke_c3c7(
    __args: *mut ImplUniform<u64>,
    __args_2: IntervalClosedClosedTag,
    __args_3: u64,
    __args_4: u64,
) -> u64 {
    ImplUniform::<u64>::call_IntervalClosedClosedTag_u64_u64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_fdce(
    __args: *mut ImplUniform<u64>,
    __args_2: IntervalClosedOpenTag,
    __args_3: u64,
    __args_4: u64,
) -> u64 {
    ImplUniform::<u64>::call_IntervalClosedOpenTag_u64_u64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_168e(
    __args: *mut ImplUniform<u64>,
    __args_2: IntervalOpenClosedTag,
    __args_3: u64,
    __args_4: u64,
) -> u64 {
    ImplUniform::<u64>::call_IntervalOpenClosedTag_u64_u64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_41e3(
    __args: *mut ImplUniform<u64>,
    __args_2: IntervalOpenOpenTag,
    __args_3: u64,
    __args_4: u64,
) -> u64 {
    ImplUniform::<u64>::call_IntervalOpenOpenTag_u64_u64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_7485(__args: *mut ImplUniform<u64>, __args_2: u64, __args_3: u64) -> u64 {
    ImplUniform::<u64>::call_u64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ImplUniform_u64_ref(__args: *mut ImplUniform<u64>) -> u64 {
    ImplUniform::<u64>::local_call_cdd27(__args)
}

#[inline]
pub unsafe fn __invoke_63a4(
    __args: *mut ImplUniform<usize>,
    __args_2: IntervalClosedClosedTag,
    __args_3: usize,
    __args_4: usize,
) -> usize {
    ImplUniform::<usize>::call_IntervalClosedClosedTag_usize_usize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_7def(
    __args: *mut ImplUniform<usize>,
    __args_2: IntervalClosedOpenTag,
    __args_3: usize,
    __args_4: usize,
) -> usize {
    ImplUniform::<usize>::call_IntervalClosedOpenTag_usize_usize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_cd52(
    __args: *mut ImplUniform<usize>,
    __args_2: IntervalOpenClosedTag,
    __args_3: usize,
    __args_4: usize,
) -> usize {
    ImplUniform::<usize>::call_IntervalOpenClosedTag_usize_usize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_b309(
    __args: *mut ImplUniform<usize>,
    __args_2: IntervalOpenOpenTag,
    __args_3: usize,
    __args_4: usize,
) -> usize {
    ImplUniform::<usize>::call_IntervalOpenOpenTag_usize_usize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_a45f(__args: *mut ImplUniform<usize>, __args_2: usize, __args_3: usize) -> usize {
    ImplUniform::<usize>::call_usize(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ImplUniform_usize_ref(__args: *mut ImplUniform<usize>) -> usize {
    ImplUniform::<usize>::local_call_6fa8c(__args)
}

#[inline]
pub unsafe fn __invoke_523d(
    __args: *mut ImplUniform<u16>,
    __args_2: IntervalClosedClosedTag,
    __args_3: u16,
    __args_4: u16,
) -> u16 {
    ImplUniform::<u16>::call_IntervalClosedClosedTag_u16_u16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_68b4(
    __args: *mut ImplUniform<u16>,
    __args_2: IntervalClosedOpenTag,
    __args_3: u16,
    __args_4: u16,
) -> u16 {
    ImplUniform::<u16>::call_IntervalClosedOpenTag_u16_u16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_b5f8(
    __args: *mut ImplUniform<u16>,
    __args_2: IntervalOpenClosedTag,
    __args_3: u16,
    __args_4: u16,
) -> u16 {
    ImplUniform::<u16>::call_IntervalOpenClosedTag_u16_u16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_b60b(
    __args: *mut ImplUniform<u16>,
    __args_2: IntervalOpenOpenTag,
    __args_3: u16,
    __args_4: u16,
) -> u16 {
    ImplUniform::<u16>::call_IntervalOpenOpenTag_u16_u16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_a966(__args: *mut ImplUniform<u16>, __args_2: u16, __args_3: u16) -> u16 {
    ImplUniform::<u16>::call_u16(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ImplUniform_u16_ref(__args: *mut ImplUniform<u16>) -> u16 {
    ImplUniform::<u16>::local_call_ef767(__args)
}

#[inline]
pub unsafe fn __invoke_ImplZipf_i32_ref_d9ad(
    __args: *mut ImplZipf<i32>,
    __args_2: i32,
    __args_3: f64,
    __args_4: f64,
) -> i32 {
    ImplZipf::<i32>::call_i32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplZipf_i64_ref_f3e8(
    __args: *mut ImplZipf<i64>,
    __args_2: i64,
    __args_3: f64,
    __args_4: f64,
) -> i64 {
    ImplZipf::<i64>::call_i64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_3285(__args: *mut ImplZipf<isize>, __args_2: isize, __args_3: f64, __args_4: f64) -> isize {
    ImplZipf::<isize>::call_isize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplZipf_i16_ref_5624(
    __args: *mut ImplZipf<i16>,
    __args_2: i16,
    __args_3: f64,
    __args_4: f64,
) -> i16 {
    ImplZipf::<i16>::call_i16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplZipf_u8_ref_4bff(
    __args: *mut ImplZipf<u8>,
    __args_2: u8,
    __args_3: f64,
    __args_4: f64,
) -> u8 {
    ImplZipf::<u8>::call_u8(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplZipf_u32_ref_9ca2(
    __args: *mut ImplZipf<u32>,
    __args_2: u32,
    __args_3: f64,
    __args_4: f64,
) -> u32 {
    ImplZipf::<u32>::call_u32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplZipf_u64_ref_18c1(
    __args: *mut ImplZipf<u64>,
    __args_2: u64,
    __args_3: f64,
    __args_4: f64,
) -> u64 {
    ImplZipf::<u64>::call_u64(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_e447(__args: *mut ImplZipf<usize>, __args_2: usize, __args_3: f64, __args_4: f64) -> usize {
    ImplZipf::<usize>::call_usize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ImplZipf_u16_ref_4e51(
    __args: *mut ImplZipf<u16>,
    __args_2: u16,
    __args_3: f64,
    __args_4: f64,
) -> u16 {
    ImplZipf::<u16>::call_u16(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_OutputVisitor_f64_ref(__args: *mut OutputVisitor, __args_2: f64) {
    OutputVisitor::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_OutputVisitor_string_ref(__args: *mut OutputVisitor, __args_2: *const string) {
    OutputVisitor::call_string_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_OutputVisitor_3d38(__args: *mut OutputVisitor, __args_2: *const vector_IRObject) {
    OutputVisitor::call_vector_IRObject_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_OutputVisitor_usize_ref(__args: *mut OutputVisitor, __args_2: usize) {
    OutputVisitor::call_usize(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_3730(
    __args: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __perfect_forward_impl::<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>::call_string_view_ec29(
        __args as *mut __perfect_forward_impl<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>,
        __args_2,
        __args_3,
        __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_d232(__args: *mut __bind_front_t<*mut Runtime_Watchdog, __tuple_impl_ca8d>) {
    __perfect_forward_impl::<*mut Runtime_Watchdog, __tuple_impl_ca8d>::call_void(
        __args as *mut __perfect_forward_impl<*mut Runtime_Watchdog, __tuple_impl_ca8d>,
    );
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_afd1(
    __args: __equal_to,
    __args_2: *const pair<InterpreterState_Key, InterpreterState_Key>,
    __args_3: *const pair<InterpreterState_Key, InterpreterState_Key>,
) -> bool {
    __args.call_81d5(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_8da0(__args: __equal_to, __args_2: TestClass1, __args_3: TestClass1) -> bool {
    __args.call_TestClass1_TestClass1(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_7572(
    __args: __equal_to,
    __args_2: *const NumberFormatSpan,
    __args_3: *const NumberFormatSpan,
) -> bool {
    __args.call_NumberFormatSpan_8f6c(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_ebfc(
    __args: __equal_to,
    __args_2: Tagged_Object,
    __args_3: Tagged_Object,
) -> bool {
    __args.call_Tagged_Object_Tagged_Object(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_2dea(
    __args: __equal_to,
    __args_2: *const DebugSideTableEntry,
    __args_3: *const DebugSideTableEntry,
) -> bool {
    __args.call_a18d(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_8573(
    __args: __equal_to,
    __args_2: *const DebugSideTable_Entry_Value,
    __args_3: *const DebugSideTable_Entry_Value,
) -> bool {
    __args.call_Value_Value(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_f4e7(__args: __equal_to, __args_2: *mut string, __args_3: *mut string) -> bool {
    __args.call_string_string(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_plus_u32_ref_u32_u32(__args: plus<u32>, __args_2: u32, __args_3: u32) -> u32 {
    __args.call_u32_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_plus_u16_ref_u16_u16(__args: plus<u16>, __args_2: u16, __args_3: u16) -> u16 {
    __args.call_u16_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_55e6(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_1495c(__args_2)
}

#[inline]
pub unsafe fn __invoke_2456(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_212fa(__args_2)
}

#[inline]
pub unsafe fn __invoke_aa08(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_ee7a3(__args_2)
}

#[inline]
pub unsafe fn __invoke_fbdc(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_79d6e(__args_2)
}

#[inline]
pub unsafe fn __invoke_51c0(__args: OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize) -> usize {
    __args.testing_call_const_538_b3a62()
}

#[inline]
pub unsafe fn __invoke_8112(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_83e5b(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_3f6b(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_bf5f3(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fb2d(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_86b20(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_1648(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __args.testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_a7a94(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_669e(
    __args: OnceAction_StdFunctionAdaptor<
        OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    >,
    __args_2: *mut *mut Isolate,
    __args_3: *mut Local<SharedArrayBuffer>,
) -> Maybe<u32> {
    __args.call_Isolate_ptr_8788(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_c78e(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    >,
    __args_2: *mut Isolate,
) -> Local<Object> {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_da2ce(__args_2)
}

#[inline]
pub unsafe fn __invoke_7122(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    >,
    __args_2: *mut Isolate,
) -> Local<Object> {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_a82b5(__args_2)
}

#[inline]
pub unsafe fn __invoke_e8eb(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    >,
    __args_2: *mut Isolate,
) -> Local<Object> {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_7cff6(__args_2)
}

#[inline]
pub unsafe fn __invoke_4ace(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    >,
    __args_2: *mut Isolate,
) -> Local<Object> {
    __args.testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_328b4(__args_2)
}

#[inline]
pub unsafe fn __invoke_d9b7(
    __args: OnceAction_StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>,
    __args_2: *mut Isolate,
    __args_3: u32,
) -> MaybeLocal<SharedArrayBuffer> {
    __args.call_Isolate_ptr_u32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_7ea8(
    __args: OnceAction_StdFunctionAdaptor<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
    __args_2: *mut *mut Node,
) -> Reduction {
    __args.call_Node_ptr(__args_2)
}

#[inline]
pub unsafe fn __invoke_StdFunctionAdaptor_Lambda_ref(
    __args: OnceAction_StdFunctionAdaptor<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
) {
    __args.testing_call_const_538_baaca();
}

#[inline]
pub unsafe fn __invoke_Impl_usize_ref(__args: ReturnAction_Impl<i32, usize>) -> usize { __args.call() }

#[inline]
pub unsafe fn __Cr___invoke_ActionAdaptor_ref_ActionAdaptor_ref_88_ff8ce(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_7c2b3<usize>>,
) -> usize {
    __args.internal_call_const_df51f()
}

#[inline]
pub unsafe fn __invoke_0720(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_fn_3eedd>,
    __args_2: *mut Isolate,
    __args_3: u32,
) -> MaybeLocal<SharedArrayBuffer> {
    __args.call_Isolate_ptr_ref_u32_ref_const(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_ActionAdaptor_ref_ActionAdaptor_ref_88_31af8(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_fn_d0930>,
) {
    __args.internal_call_const_4a500();
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_54cd(__args: *mut Lambda, __args_2: *const vector_FuzzBinopOp) -> bool {
    Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_member_ref_1ba4(
    __args: *mut rt::MemberFn,
    __args_2: *mut FuzzTestFuzzerImpl,
    __args_3: basic_string_view<i8, char_traits_i8>,
    __args_4: __Cr_optional_15d95<i32>,
    __args_5: *mut FuzzTestFuzzerImpl_Input,
) {
    (*__args).get::<unsafe fn(
        *mut FuzzTestFuzzerImpl,
        basic_string_view<i8, char_traits_i8>,
        usize,
        *const FuzzTestFuzzerImpl_Input,
    ), _>(__args_2)((*__args).adjust(__args_2), __args_3, rt::same_bytes(__args_4), __args_5);
}

impl __invoke_void_return_wrapper<bool> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_e60d1(
        __args: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3054,
        __args_2: *mut Isolate,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_168f5(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_Flags_ref(
        __args: *mut ArbitraryFlags_Lambda_58,
        __args_2: Flags<i32, i32>,
    ) -> bool {
        __invoke_Lambda_ref_Flags_ref(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_341_0e28c(
        __args: *mut RunWasmSimdTest_RunWasmTurbofan_RegressStoreInfoCompareCollision_Test_TestBody_Lambda,
        __args_2: *const Graph,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_88_cb5dd(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_341_024d2(
        __args: *mut RunWasmSimdTest_RunWasmTurbofan_ShuffleToS256Load8x8U_Test_TestBody_Lambda,
        __args_2: *const Graph,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_88_19a76(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_654fa(
        __args: *mut ReadFilesFromDirectory_Lambda,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_d2c66(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_cecb(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        >,
        __args_2: *mut Isolate,
    ) -> bool {
        __invoke_55e6(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_8254(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
        >,
        __args_2: *mut Isolate,
    ) -> bool {
        __invoke_2456(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_e74c(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        >,
        __args_2: *mut Isolate,
    ) -> bool {
        __invoke_aa08(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_cf4a(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        >,
        __args_2: *mut Isolate,
    ) -> bool {
        __invoke_fbdc(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3381(__args: *mut Lambda, __args_2: *const vector_FuzzBinopOp) -> bool {
        __invoke_Lambda_ref_54cd(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<f64> {
    #[inline]
    pub unsafe fn __call_Lambda_ref_isize(
        __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda,
        __args_2: isize,
    ) -> f64 {
        __invoke_Lambda_ref_isize(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f32(
        __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda,
        __args_2: f32,
    ) -> f64 {
        __invoke_Lambda_ref_f32(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_b68b2(
        __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __invoke_Lambda_ref_f64_f64(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_i32_isize_f32_f64(
        __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda,
        __args_2: i32,
        __args_3: isize,
        __args_4: f32,
        __args_5: f64,
    ) -> f64 {
        __invoke_Lambda_ref_i32_isize_f32_f64(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

impl __invoke_void_return_wrapper<i32> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_Lambda_ref_i32_ref_341_7b7f0(
        __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda,
        __args_2: i32,
    ) -> i32 {
        __invoke_Lambda_ref_i32(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_3ba11(
        __args: *mut RunWasm_I32AddOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_68b92(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_08e0f(
        __args: *mut RunWasm_I32SubOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_d0150(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_7ba60(
        __args: *mut RunWasm_I32MulOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_3502a(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_e562c(
        __args: *mut RunWasm_I32ShlOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_14353(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_56175(
        __args: *mut RunWasm_I32ShrSOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_5741c(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_9d3f6(
        __args: *mut RunWasm_I32ShrUOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_f1d29(
            __args, __args_2, __args_3, __args_4,
        ) as i32
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_ee29f(
        __args: *mut RunWasm_I32DivSOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_c31ae(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_55669(
        __args: *mut RunWasm_I32DivUOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_198bd(
            __args, __args_2, __args_3, __args_4,
        ) as i32
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_63dbb(
        __args: *mut RunWasm_I32RemSOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_9dcdd(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_afd4a(
        __args: *mut RunWasm_I32RemUOnDifferentRegisters_Lambda,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __Cr___invoke_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_88_7977c(
            __args, __args_2, __args_3, __args_4,
        ) as i32
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9b54(
        __args: *mut CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35,
        __args_2: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        __invoke_Lambda_ref_ac18(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5c47(
        __args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_49,
        __args_2: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        __invoke_Lambda_ref_e97d(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d338(
        __args: *mut VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42,
        __args_2: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        __invoke_Lambda_ref_94c1(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<isize> {
    #[inline]
    pub unsafe fn __call_Lambda_ref_f64(
        __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda,
        __args_2: f64,
    ) -> isize {
        __invoke_Lambda_ref_f64(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_db512(
        __args: *mut RunWasm_I64AddOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_ddaca(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_863c0(
        __args: *mut RunWasm_I64SubOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_ecb8d(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_28cf2(
        __args: *mut RunWasm_I64MulOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_3db63(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_0b755(
        __args: *mut RunWasm_I64ShlOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_fdd2d(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_5c72b(
        __args: *mut RunWasm_I64ShrSOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_f1ef1(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_1e8f5(
        __args: *mut RunWasm_I64ShrUOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_12936(
            __args, __args_2, __args_3, __args_4,
        ) as isize
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_5fb5a(
        __args: *mut RunWasm_I64DivSOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_d4c50(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_1c0e3(
        __args: *mut RunWasm_I64DivUOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_6eded(
            __args, __args_2, __args_3, __args_4,
        ) as isize
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_009cb(
        __args: *mut RunWasm_I64RemSOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_ea868(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_7c4d4(
        __args: *mut RunWasm_I64RemUOnDifferentRegisters_Lambda,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __Cr___invoke_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_88_674b2(
            __args, __args_2, __args_3, __args_4,
        ) as isize
    }
}

impl __invoke_void_return_wrapper<u32> {
    #[inline]
    pub unsafe fn __call_plus_u32_ref_u32_u32(__args: plus<u32>, __args_2: u32, __args_3: u32) -> u32 {
        __invoke_plus_u32_ref_u32_u32(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<usize> {
    #[inline]
    pub unsafe fn __call_c3c9(__args: OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize) -> usize {
        __invoke_51c0(__args)
    }

    #[inline]
    pub unsafe fn __call_Impl_usize_ref(__args: ReturnAction_Impl<i32, usize>) -> usize {
        __invoke_Impl_usize_ref(__args)
    }

    #[inline]
    pub unsafe fn __call_ActionAdaptor_ref_ActionAdaptor_ref_341(
        __args: TypedExpectation_ActionAdaptor<__Cr_function_7c2b3<usize>>,
    ) -> usize {
        __Cr___invoke_ActionAdaptor_ref_ActionAdaptor_ref_88_ff8ce(__args)
    }
}

impl __invoke_void_return_wrapper<u16> {
    #[inline]
    pub unsafe fn __call_plus_u16_ref_u16_u16(__args: plus<u16>, __args_2: u16, __args_3: u16) -> u16 {
        __invoke_plus_u16_ref_u16_u16(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<Maybe<bool>> {
    #[inline]
    pub unsafe fn __call_Lambda_ref_2d16(
        __args: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3059,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_5146(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_acd0(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_23aa(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_db75(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_caa4(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_33cd(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_f068(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_132a(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_174e(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1d19(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_e671(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_52f7(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_2ca2(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_86b2(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_1be7(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7f95(
        __args: *mut ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_Lambda_ref_3f89(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_7468(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
        >,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_8112(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_952d(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
        >,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_3f6b(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_97f4(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        >,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_fb2d(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_8c4d(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        >,
        __args_2: *mut Isolate,
        __args_3: Local<Object>,
    ) -> Maybe<bool> {
        __invoke_1648(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<Maybe<u32>> {
    #[inline]
    pub unsafe fn __call_9d47(
        __args: OnceAction_StdFunctionAdaptor<
            OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
        >,
        __args_2: *mut *mut Isolate,
        __args_3: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        __invoke_669e(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<MaybeLocal<Object>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_33bee(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(
            __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_5c3ea(__args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_3dbdc(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(
            __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_aa8c8(__args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_bc0ae(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(
            __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_7522c(__args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_845f8(
        __args: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(
            __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_287dd(__args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_30c4e(
        __args: *mut ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(
            __Cr___invoke_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_88_58a38(__args, __args_2),
        )
    }

    #[inline]
    pub unsafe fn __call_f20b(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
        >,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(__invoke_c78e(__args, __args_2))
    }

    #[inline]
    pub unsafe fn __call_5635(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
        >,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(__invoke_7122(__args, __args_2))
    }

    #[inline]
    pub unsafe fn __call_faef(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        >,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(__invoke_e8eb(__args, __args_2))
    }

    #[inline]
    pub unsafe fn __call_8e1a(
        __args: OnceAction_StdFunctionAdaptor<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        >,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<Object> {
        MaybeLocal::<Object>::v8_new_T_741_65e77(__invoke_4ace(__args, __args_2))
    }
}

impl __invoke_void_return_wrapper<MaybeLocal<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn __call_a225(
        __args: OnceAction_StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>,
        __args_2: *mut Isolate,
        __args_3: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        __invoke_d9b7(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_ab82(
        __args: TypedExpectation_ActionAdaptor<__Cr_function_fn_3eedd>,
        __args_2: *mut Isolate,
        __args_3: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        __invoke_0720(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<MaybeLocal<Value>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0a528(
        __args: *mut IndexedIterableToListCallback_Lambda,
    ) -> MaybeLocal<Value> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_86577(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<BoolT>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2db08(
        __args: *mut CodeStubAssembler_LogicalOr_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f919c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bd0fc(
        __args: *mut CodeStubAssembler_LogicalAnd_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3da72(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_adda7(
        __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_38ec6(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_74900(
        __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_34073(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6a3ba(
        __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_09148(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_502f8(
        __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f09ce(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0ef59(
        __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5bdea(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b3107(
        __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda,
    ) -> TNode<BoolT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_51010(__args)
    }
}

impl __invoke_void_return_wrapper<*mut CallDescriptor> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_d2bf2(
        __args: *mut CodeAssemblerTester_ctor_Lambda_67,
        __args_2: *mut Zone,
    ) -> *mut CallDescriptor {
        __invoke_Lambda_ref_Zone_ptr(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<Reduction> {
    #[inline]
    pub unsafe fn __call_2ec2(
        __args: OnceAction_StdFunctionAdaptor<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
        __args_2: *mut *mut Node,
    ) -> Reduction {
        __invoke_7ea8(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<Type> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_96ec9(
        __args: *mut TyperTest_TestUnaryMonotonicity_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_68bb2(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_469b2(
        __args: *mut TyperTest_TestBinaryMonotonicity_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_8a5fe(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_36690(
        __args: *mut TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_cb9f3(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_08b23(
        __args: *mut TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_4e3c5(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_070e3(
        __args: *mut TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_95262(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_eeb61(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_fb3ce(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_57466(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_1cab6(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_29bf3(
        __args: *mut TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_adca3(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d63ad(
        __args: *mut TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_a4990(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_0f596(
        __args: *mut TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_28646(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_ab5fb(
        __args: *mut TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_50194(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_b0e45(
        __args: *mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_d6070(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_3a573(
        __args: *mut TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_8a9f2(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_8e838(
        __args: *mut TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_4bc12(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_eda35(
        __args: *mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_3166e(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_dac8c(
        __args: *mut TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_c36bd(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_115b3(
        __args: *mut TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_d91c1(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_55cc3(
        __args: *mut TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_a79e1(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_541fd(
        __args: *mut TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_ca82e(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_2ec0c(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_9751b(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_5168b(
        __args: *mut TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_e6b0e(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_817d3(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_48b23(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_8ee35(
        __args: *mut TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_26e32(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_5bb58(
        __args: *mut TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_2ee2c(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_87832(
        __args: *mut TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_c4200(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_32cf3(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_cf152(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d68b2(
        __args: *mut TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_8ff9e(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d71d6(
        __args: *mut TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_5b246(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_e88be(
        __args: *mut TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_78e2d(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_7de11(
        __args: *mut TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_ab509(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d0479(
        __args: *mut TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_993fc(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_897f0(
        __args: *mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_84d26(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_9d26d(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_f1b2b(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_5e07a(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_4343a(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_0d871(
        __args: *mut TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_2945e(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_15bb4(
        __args: *mut TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_8cf52(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_e1f1c(
        __args: *mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda,
        __args_2: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Lambda_ref_Type_ref_88_eeb68(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_c3667(
        __args: *mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_fc24e(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_ccf3a(
        __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_39a00(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_6d449(
        __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_19a73(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_ecbfb(
        __args: *mut TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_db598(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_85342(
        __args: *mut TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_84f1b(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_bf17f(
        __args: *mut TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_c08ab(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_0d940(
        __args: *mut TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_c7ac6(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_fdcb1(
        __args: *mut TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_552c4(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_d88fe(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_a2509(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_655a0(
        __args: *mut TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_e722b(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_26928(
        __args: *mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_528df(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_3c3c9(
        __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_f4dd7(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_21933(
        __args: *mut TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_fa5b6(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_dc8da(
        __args: *mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_e7029(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_ac0fd(
        __args: *mut TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_45492(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_5dc2a(
        __args: *mut TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_66d38(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_5cbff(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_dce0a(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_fcce0(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_bf8f8(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_1aecf(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_c7c67(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_da292(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_ce588(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_1579a(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_e24bc(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_b3c85(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_7dbc1(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_db2f9(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_00948(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_05f01(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_3ad0a(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_04958(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_8c4c0(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_87134(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_fcc09(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_dbd9c(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_ecb7b(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_f7ab5(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_2cb1e(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_a7819(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_4b470(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_fed19(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_d8f4c(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_2c958(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_697b4(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_1e441(
        __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_41565(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_5fa49(
        __args: *mut TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_81573(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_d7ef3(
        __args: *mut TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda,
        __args_2: Type,
        __args_3: Type,
    ) -> Type {
        __Cr___invoke_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_88_a81a5(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_V_Word32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b825c(
        __args: *mut MachineLoweringReducer_ReduceNewArray_Lambda<
            EmitProjectionReducer_4497,
            Assembler_GraphVisitor_04bb,
        >,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_abc96(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e348c(
        __args: *mut MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda<
            EmitProjectionReducer_4497,
            Assembler_GraphVisitor_04bb,
        >,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_51ca5(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3939d(
        __args: *mut MachineLoweringReducer_CreateSubstring_Lambda_2904<
            EmitProjectionReducer_4497,
            Assembler_GraphVisitor_04bb,
        >,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d6f77(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_19ec2(
        __args: *mut MachineLoweringReducer_CreateSubstring_Lambda_2915<
            EmitProjectionReducer_4497,
            Assembler_GraphVisitor_04bb,
        >,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_69070(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_da287(
        __args: *mut MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259<
            EmitProjectionReducer_4497,
            Assembler_GraphVisitor_04bb,
        >,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_152e6(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_362b8(
        __args: *mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_33547(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9cca9(
        __args: *mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b08b2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d913f(
        __args: *mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_399fc(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_af263(
        __args: *mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f2de8(__args)
    }
}

impl __invoke_void_return_wrapper<*mut rt::c_void> {
    #[inline]
    pub unsafe fn __call_Lambda_ref_1a77(
        __args: *mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373,
        __args_2: *const i8,
        __args_3: CrashKeySize,
    ) -> *mut rt::c_void {
        __invoke_Lambda_ref_3374(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_341_b2d68(
        __args: *mut TestWithHeapInternals_AllocateExternalBackingStore_Test_TestBody_Lambda,
        __args_2: usize,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_5c023(
        __args: *mut CodeAssemblerTester_ctor_Lambda_66,
        __args_2: Builtin,
        __args_3: Handle<Code>,
    ) {
        __invoke_Lambda_ref_Builtin_Handle_Code(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_CompiledWasmModule(
        __args: *mut WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda,
        __args_2: *mut CompiledWasmModule,
    ) {
        __invoke_Lambda_ref_CompiledWasmModule(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_2b26(
        __args: *mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277,
        __args_2: *mut WasmStreaming_ModuleCachingInterface,
    ) {
        __invoke_Lambda_ref_fd4b(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_881b(
        __args: *mut ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda,
        __args_2: variant_5f3a,
    ) {
        __invoke_Lambda_ref_2be0(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d58e(
        __args: *mut ApiWasmTest_FinishModuleCompilation_Lambda,
        __args_2: variant_5f3a,
    ) {
        __invoke_Lambda_ref_ffcf(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7c04(
        __args: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786,
        __args_2: variant_5f3a,
    ) {
        __invoke_Lambda_ref_0f52(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8359(
        __args: *mut GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        __invoke_Lambda_ref_3040(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_23a8(
        __args: *mut GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        __invoke_Lambda_ref_2011(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ceca(
        __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        __invoke_Lambda_ref_edd0(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5981(
        __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        __invoke_Lambda_ref_a8ad(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_51a3(
        __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        __invoke_Lambda_ref_7312(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5b40(
        __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: GCCallbackFlags,
    ) {
        __invoke_Lambda_ref_d71e(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_void_ptr_string_view(
        __args: *mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378,
        __args_2: *mut rt::c_void,
        __args_3: basic_string_view<i8, char_traits_i8>,
    ) {
        __invoke_Lambda_ref_void_ptr_string_view(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_3a56c(
        __args: *mut CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32,
        __args_2: *const Node,
    ) {
        __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_fe596(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_a8e71(
        __args: *mut TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
        __args_2: *const Node,
    ) {
        __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_321d6(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_b16a1(
        __args: *mut TestSloppyEqualityFactory_JSEqual_Lambda,
        __args_2: *const Node,
    ) {
        __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_f58ad(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_ae990(
        __args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_46,
        __args_2: *const Node,
    ) {
        __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_6cb74(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_b99e4(
        __args: *mut VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37,
        __args_2: *const Node,
    ) {
        __Cr___invoke_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_88_c1a4d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_be438(
        __args: *mut MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a0673(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_e76de(
        __args: *mut MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_05dd1(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_8562c(
        __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9dae8(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_31735(
        __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_979df(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_db82a(
        __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_741eb(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_1124d(
        __args: *mut MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e61e4(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_30b99(
        __args: *mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fa596(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_e39a8(
        __args: *mut CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c636b(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_35b2b(
        __args: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_30d49(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_6c159(
        __args: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_81c9a(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_6320c(
        __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a609c(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_c175b(
        __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_22b40(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_8648a(
        __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_61567(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_f9083(
        __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_32186(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_fffe1(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5d297(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_c2b7d(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_11403(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_bf188(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e3df4(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_d864c(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b1cd7(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_9d42f(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f00e1(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_171d2(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c76bf(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_21eff(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e3847(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_6a1b7(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_54c51(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_be865(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6eaf6(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_6cd73(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_55d29(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_29657(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0cfee(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_e7dea(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b9785(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_a456c(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9f5ef(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_1d222(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6ec8f(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_60d89(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_366f6(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_8a40f(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_39feb(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_e56ce(
        __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_63196(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_595d2(
        __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_53f2b(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_349_4fbe9(
        __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57,
        __args_2: usize,
    ) {
        __Cr___invoke_Lambda_ref_usize_Lambda_ref_usize_ref_88_a979a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_349_69bec(
        __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61,
        __args_2: usize,
    ) {
        __Cr___invoke_Lambda_ref_usize_Lambda_ref_usize_ref_88_232f1(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_375e(
        __args: *mut SharedSwissTableTests_TestAllocation_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_1297(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_860d(
        __args: *mut SharedSwissTableTests_TestAllocation_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_caa8(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5147(
        __args: *mut SharedSwissTableTests_TestSimpleAdd_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_71fe(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_052c(
        __args: *mut SharedSwissTableTests_TestSimpleAdd_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_832b(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b607(
        __args: *mut SharedSwissTableTests_TestSimpleUpdate_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_160e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9a8d(
        __args: *mut SharedSwissTableTests_TestSimpleUpdate_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_18db(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8029(
        __args: *mut SharedSwissTableTests_TestSimpleDelete_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_e6c4(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_74f1(
        __args: *mut SharedSwissTableTests_TestSimpleDelete_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_9b75(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9749(
        __args: *mut SharedSwissTableTests_TestAddAtBoundaries_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_0f29(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ee2c(
        __args: *mut SharedSwissTableTests_TestAddAtBoundaries_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_d5ea(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f0dc(
        __args: *mut SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_398e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d9fe(
        __args: *mut SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_c593(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_c4c1(
        __args: *mut SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_d3b9(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5175(
        __args: *mut SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_a846(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9cbd(
        __args: *mut SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_032a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_c7c9(
        __args: *mut SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_e8ab(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1a7f(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_457<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_1cd9(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_2a8d(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_457<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_8ded(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a1bb(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_462<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_cc86(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_93bb(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_462<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_9d75(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8555(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_473<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_7b3b(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9654(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_473<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_1533(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_2fd9(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_477<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_1b56(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4fbe(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_477<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_8805(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7f91(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_483<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_c681(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_6737(
        __args: *mut SharedSwissTableTests_TestEmpty_Lambda_483<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_91fc(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0ace(
        __args: *mut SharedSwissTableTests_TestResize1_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_fb2c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_af21(
        __args: *mut SharedSwissTableTests_TestResize1_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_c9e8(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_22ac(
        __args: *mut SharedSwissTableTests_TestResize2_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_931a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_77b2(
        __args: *mut SharedSwissTableTests_TestResize2_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_24a1(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0b85(
        __args: *mut SharedSwissTableTests_TestAtFullCapacity_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_300f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1fea(
        __args: *mut SharedSwissTableTests_TestAtFullCapacity_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_b36a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ec78(
        __args: *mut SharedSwissTableTests_TestSameH2_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_e0dc(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0a34(
        __args: *mut SharedSwissTableTests_TestSameH2_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_6c90(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_82ca(
        __args: *mut SharedSwissTableTests_TestReAddSameKey_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_a53e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d49d(
        __args: *mut SharedSwissTableTests_TestReAddSameKey_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_c526(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d3b2(
        __args: *mut SharedSwissTableTests_TestBeyondInitialGroup_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_6ee5(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f432(
        __args: *mut SharedSwissTableTests_TestBeyondInitialGroup_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_11cd(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f0f3(
        __args: *mut SharedSwissTableTests_TestRehashInplace_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_9dc5(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ab88(
        __args: *mut SharedSwissTableTests_TestRehashInplace_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_0245(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8511(
        __args: *mut SharedSwissTableTests_TestShrink_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_4ce9(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1b44(
        __args: *mut SharedSwissTableTests_TestShrink_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_94c6(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0d40(
        __args: *mut SharedSwissTableTests_TestShrinkToInitial_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_d50c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_fe58(
        __args: *mut SharedSwissTableTests_TestShrinkToInitial_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_38f1(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3fe4(
        __args: *mut SharedSwissTableTests_TestShrinkOnDelete_Lambda<CSATestRunner>,
        __args_2: *mut TestSequence<CSATestRunner>,
    ) {
        __invoke_Lambda_ref_b3c0(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_242d(
        __args: *mut SharedSwissTableTests_TestShrinkOnDelete_Lambda<RuntimeTestRunner>,
        __args_2: *mut TestSequence<RuntimeTestRunner>,
    ) {
        __invoke_Lambda_ref_747c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_75e4(
        __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13007,
        __args_2: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        __invoke_Lambda_ref_e805(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_52c0(
        __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13041,
        __args_2: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        __invoke_Lambda_ref_af95(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e555(
        __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13085,
        __args_2: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        __invoke_Lambda_ref_e2a2(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_87e5(
        __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13128,
        __args_2: *const ParseInfo,
        __args_3: *mut DeclarationScope,
    ) {
        __invoke_Lambda_ref_a397(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_1dc6b(
        __args: *mut LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_e200c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_2e23d(
        __args: *mut LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_8fb27(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_b8577(
        __args: *mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_7e426(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_682bd(
        __args: *mut LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_9f5e1(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_cfe27(
        __args: *mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_5e0b2(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_ec26b(
        __args: *mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_cdd25(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_3d6bb(
        __args: *mut LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_903ea(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_85cbc(
        __args: *mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_fbec0(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_9fcf0(
        __args: *mut LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda,
        __args_2: *mut JsonValue,
    ) {
        __Cr___invoke_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_88_53c25(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_c189(
        __args: *mut TestModuleSharingBetweenIsolates_Lambda,
        __args_2: *mut shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_c834(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_dbf9(
        __args: *mut RunStream_TestIncrementalCaching_Lambda,
        __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_25a4(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a510(
        __args: *mut RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda,
        __args_2: shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_2cfe(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_c302(
        __args: *mut RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625,
        __args_2: shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_12e9(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ec2b(
        __args: *mut RunStream_TestHardCachingThreshold_Lambda,
        __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_e524(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0d28(
        __args: *mut RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834,
        __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_dc8c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8778(
        __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312,
        __args_2: *mut WasmStreaming_ModuleCachingInterface,
    ) {
        __invoke_Lambda_ref_1a31(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_485f(
        __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316,
        __args_2: variant_5f3a,
    ) {
        __invoke_Lambda_ref_0d7e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a8a5(
        __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410,
        __args_2: *mut WasmStreaming_ModuleCachingInterface,
    ) {
        __invoke_Lambda_ref_9baf(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_14fa(
        __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414,
        __args_2: variant_5f3a,
    ) {
        __invoke_Lambda_ref_d989(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9443(
        __args: *mut RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439,
        __args_2: *mut WasmStreaming_ModuleCachingInterface,
    ) {
        __invoke_Lambda_ref_4882(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_c0bb(
        __args: *mut RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448,
        __args_2: variant_5f3a,
    ) {
        __invoke_Lambda_ref_55ec(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3049(
        __args: *mut StreamTester_FinishStreamWithCachedModuleBytes_Lambda,
        __args_2: *mut WasmStreaming_ModuleCachingInterface,
    ) {
        __invoke_Lambda_ref_4c73(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_9bf47(__args: *mut RunWasm_WasmRemoveBreakPoint_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_672e8(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_57956(__args: *mut RunWasm_WasmRemoveLastBreakPoint_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_70803(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_d9407(__args: *mut RunWasm_WasmRemoveAllBreakPoint_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d3750(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_80319(
        __args: *mut WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_8f6af(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_371a5(
        __args: *mut WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_91cbb(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_2650a(
        __args: *mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_82c45(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_49333(
        __args: *mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_6b5f1(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_4f497(
        __args: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_9ca36(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_5f255(
        __args: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_0e65e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_d2f87(
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_93efc(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_84a63(
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
        __args_2: *mut NewIsolateScope,
    ) {
        __Cr___invoke_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_88_406b5(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_Graph_ref(__args: *mut TSSimd256VerifyScope_ctor_Lambda, __args_2: *const Graph) {
        __Cr___invoke_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_88_cd09c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_const_i32_ptr_bool(
        __args: *mut RegexpDFA_BuildEntireDFA_Lambda_277,
        __args_2: *const i32,
        __args_3: bool,
    ) {
        __invoke_Lambda_ref_const_i32_ptr_bool(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_874d8(__args: *mut GTest_TestAdaptor_TestBody_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f485e(__args);
    }

    #[inline]
    pub unsafe fn __call_StdFunctionAdaptor_Lambda_ref(
        __args: OnceAction_StdFunctionAdaptor<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
    ) {
        __invoke_StdFunctionAdaptor_Lambda_ref(__args);
    }

    #[inline]
    pub unsafe fn __call_ActionAdaptor_ref(__args: TypedExpectation_ActionAdaptor<__Cr_function_fn_d0930>) {
        __Cr___invoke_ActionAdaptor_ref_ActionAdaptor_ref_88_31af8(__args);
    }
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_Isolate_ptr(
    __args: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3054,
    __args_2: *mut Isolate,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_e60d1(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_Flags_ref(
    __args: *mut ArbitraryFlags_Lambda_58,
    __args_2: Flags<i32, i32>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_Flags_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_355_c7f86(
    __args: *mut RunWasmSimdTest_RunWasmTurbofan_RegressStoreInfoCompareCollision_Test_TestBody_Lambda,
    __args_2: *const Graph,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_341_0e28c(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_355_c8744(
    __args: *mut RunWasmSimdTest_RunWasmTurbofan_ShuffleToS256Load8x8U_Test_TestBody_Lambda,
    __args_2: *const Graph,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Graph_ref_Lambda_ref_Graph_ref_341_024d2(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_string_view(
    __args: *mut ReadFilesFromDirectory_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_654fa(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_7ea5(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_cecb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_8d5e(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_8254(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_3aed(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_e74c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_a2f6(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    >,
    __args_2: *mut Isolate,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_cf4a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_6941(__args: *mut Lambda, __args_2: *const vector_FuzzBinopOp) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_3381(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_f64_Lambda_ref_isize(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda,
    __args_2: isize,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__call_Lambda_ref_isize(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_f64_Lambda_ref_f32(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda,
    __args_2: f32,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__call_Lambda_ref_f32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_f64_Lambda_ref_f64_f64(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_b68b2(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_r_f64_Lambda_ref_i32_isize_f32_f64(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda,
    __args_2: i32,
    __args_3: isize,
    __args_4: f32,
    __args_5: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__call_Lambda_ref_i32_isize_f32_f64(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __invoke_r_i32_Lambda_ref_i32(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda,
    __args_2: i32,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_Lambda_ref_i32_ref_341_7b7f0(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_6f835(
    __args: *mut RunWasm_I32AddOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_3ba11(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_27d66(
    __args: *mut RunWasm_I32SubOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_08e0f(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_d99eb(
    __args: *mut RunWasm_I32MulOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_7ba60(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_30c4e(
    __args: *mut RunWasm_I32ShlOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_e562c(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_9e4cc(
    __args: *mut RunWasm_I32ShrSOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_56175(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_2b23b(
    __args: *mut RunWasm_I32ShrUOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_9d3f6(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_24708(
    __args: *mut RunWasm_I32DivSOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_ee29f(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_ef777(
    __args: *mut RunWasm_I32DivUOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_55669(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_50675(
    __args: *mut RunWasm_I32RemSOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_63dbb(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_355_4c90a(
    __args: *mut RunWasm_I32RemUOnDifferentRegisters_Lambda,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__Cr___call_Lambda_ref_i32_i32_bool_ptr_Lambda_ref_i32_ref_i32_ref_bool_ptr_ref_341_afd4a(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_f64(
    __args: *mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda,
    __args_2: f64,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__call_Lambda_ref_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_78a5(
    __args: *mut RunWasm_I64AddOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_db512(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_78d7(
    __args: *mut RunWasm_I64SubOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_863c0(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_be22(
    __args: *mut RunWasm_I64MulOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_28cf2(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_4dfd(
    __args: *mut RunWasm_I64ShlOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_0b755(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_4e36(
    __args: *mut RunWasm_I64ShrSOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_5c72b(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_c829(
    __args: *mut RunWasm_I64ShrUOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_1e8f5(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_06ea(
    __args: *mut RunWasm_I64DivSOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_5fb5a(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_d94e(
    __args: *mut RunWasm_I64DivUOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_1c0e3(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_7746(
    __args: *mut RunWasm_I64RemSOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_009cb(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize_Lambda_ref_93e6(
    __args: *mut RunWasm_I64RemUOnDifferentRegisters_Lambda,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__Cr___call_Lambda_ref_isize_isize_bool_ptr_Lambda_ref_isize_ref_isize_ref_bool_ptr_ref_341_7c4d4(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_u32_plus_u32_ref_u32_u32(__args: plus<u32>, __args_2: u32, __args_3: u32) -> u32 {
    __invoke_void_return_wrapper::<u32>::__call_plus_u32_ref_u32_u32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_usize_940d(__args: OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize) -> usize {
    __invoke_void_return_wrapper::<usize>::__call_c3c9(__args)
}

#[inline]
pub unsafe fn __invoke_r_usize_Impl_usize_ref(__args: ReturnAction_Impl<i32, usize>) -> usize {
    __invoke_void_return_wrapper::<usize>::__call_Impl_usize_ref(__args)
}

#[inline]
pub unsafe fn __invoke_r_usize_ActionAdaptor_ref(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_7c2b3<usize>>,
) -> usize {
    __invoke_void_return_wrapper::<usize>::__call_ActionAdaptor_ref_ActionAdaptor_ref_341(__args)
}

#[inline]
pub unsafe fn __invoke_r_u16_plus_u16_ref_u16_u16(__args: plus<u16>, __args_2: u16, __args_3: u16) -> u16 {
    __invoke_void_return_wrapper::<u16>::__call_plus_u16_ref_u16_u16(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_0c7e(
    __args: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3059,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_2d16(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_826f(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_acd0(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_4171(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_db75(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_2229(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_33cd(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_ff2c(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_132a(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_a74e(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_1d19(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_ba41(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_52f7(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_a083(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_86b2(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_6977(
    __args: *mut ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_Lambda_ref_7f95(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_80b2(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_7468(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_19bc(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_952d(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_4e35(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_97f4(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_bool_a8fd(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    >,
    __args_2: *mut Isolate,
    __args_3: Local<Object>,
) -> Maybe<bool> {
    __invoke_void_return_wrapper::<Maybe<bool>>::__call_8c4d(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Maybe_u32_26f2(
    __args: OnceAction_StdFunctionAdaptor<
        OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    >,
    __args_2: *mut *mut Isolate,
    __args_3: *mut Local<SharedArrayBuffer>,
) -> Maybe<u32> {
    __invoke_void_return_wrapper::<Maybe<u32>>::__call_9d47(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_8615(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_33bee(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_252a(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_3dbdc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_c5b1(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_bc0ae(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_7582(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_845f8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_a535(
    __args: *mut ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__Cr___call_Lambda_ref_Isolate_ptr_Lambda_ref_Isolate_ptr_ref_341_30c4e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_c752(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    >,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__call_f20b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_4678(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    >,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__call_5635(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_3e21(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    >,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__call_faef(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_3dd8(
    __args: OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    >,
    __args_2: *mut Isolate,
) -> MaybeLocal<Object> {
    __invoke_void_return_wrapper::<MaybeLocal<Object>>::__call_8e1a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_eed0(
    __args: OnceAction_StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>,
    __args_2: *mut Isolate,
    __args_3: u32,
) -> MaybeLocal<SharedArrayBuffer> {
    __invoke_void_return_wrapper::<MaybeLocal<SharedArrayBuffer>>::__call_a225(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_841f(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_fn_3eedd>,
    __args_2: *mut Isolate,
    __args_3: u32,
) -> MaybeLocal<SharedArrayBuffer> {
    __invoke_void_return_wrapper::<MaybeLocal<SharedArrayBuffer>>::__call_ab82(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_MaybeLocal_Value_Lambda_ref(
    __args: *mut IndexedIterableToListCallback_Lambda,
) -> MaybeLocal<Value> {
    __invoke_void_return_wrapper::<MaybeLocal<Value>>::__Cr___call_Lambda_ref_Lambda_ref_341_0a528(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_79b25(
    __args: *mut CodeStubAssembler_LogicalOr_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_2db08(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_34675(
    __args: *mut CodeStubAssembler_LogicalAnd_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_bd0fc(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_3f859(
    __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_adda7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_376a2(
    __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_74900(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_bfd3c(
    __args: *mut CodeStubAssembler_LogicalAny_TNode_BoolT_Lambda_Lambda_Lambda_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_6a3ba(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_e1a43(
    __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_170,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_502f8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_99351(
    __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_173,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_0ef59(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_BoolT_Lambda_ref_Lambda_ref_355_083e0(
    __args: *mut CodeStubAssemblerTest_ShortCircuitLogicalOps_Test_TestBody_Lambda_call_Lambda,
) -> TNode<BoolT> {
    __invoke_void_return_wrapper::<TNode<BoolT>>::__Cr___call_Lambda_ref_Lambda_ref_341_b3107(__args)
}

#[inline]
pub unsafe fn __invoke_r_f052(
    __args: *mut CodeAssemblerTester_ctor_Lambda_67,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper::<*mut CallDescriptor>::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_d2bf2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_Observation_3572(
    __args: *mut CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_35,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    __invoke_void_return_wrapper::<i32>::__call_Lambda_ref_9b54(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Observation_dcae(
    __args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_49,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    __invoke_void_return_wrapper::<i32>::__call_Lambda_ref_5c47(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Observation_8c5e(
    __args: *mut VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_42,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    __invoke_void_return_wrapper::<i32>::__call_Lambda_ref_d338(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_Reduction_d261(
    __args: OnceAction_StdFunctionAdaptor<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
    __args_2: *mut *mut Node,
) -> Reduction {
    __invoke_void_return_wrapper::<Reduction>::__call_2ec2(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_667ee(
    __args: *mut TyperTest_TestUnaryMonotonicity_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_96ec9(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_4c3e1(
    __args: *mut TyperTest_TestBinaryMonotonicity_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_469b2(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_8fc69(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSign_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_36690(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_57c32(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCos_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_08b23(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_7379c(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToUint32_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_070e3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_4b0e4(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAbs_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_eeb61(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_55d50(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAsinh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_57466(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_ed2a5(
    __args: *mut TyperTest_Monotonicity_Operation_NumberFloor_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_29bf3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_7c89f(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSqrt_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d63ad(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_d6094(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToString_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_0f596(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_b3b58(
    __args: *mut TyperTest_Monotonicity_Operation_NumberFround_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_ab5fb(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_9ffce(
    __args: *mut TyperTest_Monotonicity_Operation_Integral32OrMinusZeroToBigInt_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_b0e45(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_adc92(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSinh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_3a573(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_93a11(
    __args: *mut TyperTest_Monotonicity_Operation_NumberTan_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_8e838(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_385fb(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToBoolean_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_eda35(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_3192a(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog10_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_dac8c(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_2049c(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_115b3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_75666(
    __args: *mut TyperTest_Monotonicity_Operation_NumberTrunc_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_55cc3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_c18fa(
    __args: *mut TyperTest_Monotonicity_Operation_NumberExp_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_541fd(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_30f15(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAcosh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_2ec0c(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_7bc46(
    __args: *mut TyperTest_Monotonicity_Operation_NumberRound_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_5168b(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_8de6b(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAtan_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_817d3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_97a84(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog1p_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_8ee35(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_5921a(
    __args: *mut TyperTest_Monotonicity_Operation_NumberTanh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_5bb58(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_93c00(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCbrt_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_87832(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_bf21a(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAsin_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_32cf3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_36897(
    __args: *mut TyperTest_Monotonicity_Operation_NumberExpm1_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d68b2(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_03f9d(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToInt32_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d71d6(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_5633a(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSin_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_e88be(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_78e85(
    __args: *mut TyperTest_Monotonicity_Operation_NumberLog2_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_7de11(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_162e1(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCosh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_d0479(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_1f4bf(
    __args: *mut TyperTest_Monotonicity_Operation_NumberToUint8Clamped_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_897f0(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_d44d4(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAcos_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_9d26d(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_38912(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAtanh_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_5e07a(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_8de1b(
    __args: *mut TyperTest_Monotonicity_Operation_NumberClz32_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_0d871(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_cd956(
    __args: *mut TyperTest_Monotonicity_Operation_NumberCeil_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_15bb4(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Lambda_ref_Type_ref_355_85b8c(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSilenceNaN_Test_TestBody_Lambda,
    __args_2: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Lambda_ref_Type_ref_341_e1f1c(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_97eb4(
    __args: *mut TyperTest_Monotonicity_Operation_NumberShiftRightLogical_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_c3667(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_330a8(
    __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseAnd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_ccf3a(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_7f4bc(
    __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseXor_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_6d449(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_5460d(
    __args: *mut TyperTest_Monotonicity_Operation_NumberSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_ecbfb(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_a4a4f(
    __args: *mut TyperTest_Monotonicity_Operation_NumberImul_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_85342(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_7313b(
    __args: *mut TyperTest_Monotonicity_Operation_NumberDivide_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_bf17f(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_b6a8e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberMin_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_0d940(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_93f5a(
    __args: *mut TyperTest_Monotonicity_Operation_NumberMax_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_fdcb1(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_efe2c(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAtan2_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_d88fe(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_07b4c(
    __args: *mut TyperTest_Monotonicity_Operation_NumberModulus_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_655a0(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_4b176(
    __args: *mut TyperTest_Monotonicity_Operation_NumberShiftLeft_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_26928(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_88722(
    __args: *mut TyperTest_Monotonicity_Operation_NumberBitwiseOr_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_3c3c9(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_e938e(
    __args: *mut TyperTest_Monotonicity_Operation_NumberPow_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_21933(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_d1af3(
    __args: *mut TyperTest_Monotonicity_Operation_NumberShiftRight_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_dc8da(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_b8c37(
    __args: *mut TyperTest_Monotonicity_Operation_NumberMultiply_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_ac0fd(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_4e5fe(
    __args: *mut TyperTest_Monotonicity_Operation_NumberAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_5dc2a(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_9feea(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_5cbff(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_d9625(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseAnd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_fcce0(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_08aa2(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_1aecf(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_8fbe6(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseXor_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_da292(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_4012e(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_1579a(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_222ce(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberBitwiseOr_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_b3c85(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_04566(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberPow_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_db2f9(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_c1872(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeSmallIntegerSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_05f01(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_b9796(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberAdd_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_04958(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_a7e2b(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRight_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_87134(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_1bbc2(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftLeft_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_dbd9c(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_90056(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberDivide_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_f7ab5(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_60edb(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberMultiply_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_a7819(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_92169(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberModulus_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_fed19(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_3637a(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeAdditiveSafeIntegerSubtract_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_2c958(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_8ed21(
    __args: *mut TyperTest_Monotonicity_Operation_SpeculativeNumberShiftRightLogical_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_1e441(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_8db6b(
    __args: *mut TyperTest_Manual_Operation_NumberMax_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_5fa49(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_355_41559(
    __args: *mut TyperTest_Manual_Operation_NumberMin_Test_TestBody_Lambda,
    __args_2: Type,
    __args_3: Type,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_Type_Type_Lambda_ref_Type_ref_Type_ref_341_d7ef3(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_60017(
    __args: *mut MachineLoweringReducer_ReduceNewArray_Lambda<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb>,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_b825c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_f5fb6(
    __args: *mut MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_e348c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_45bfe(
    __args: *mut MachineLoweringReducer_CreateSubstring_Lambda_2904<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_3939d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_b1b95(
    __args: *mut MachineLoweringReducer_CreateSubstring_Lambda_2915<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_19ec2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_a3065(
    __args: *mut MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_da287(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_77b6e(
    __args: *mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_362b8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_ca4bc(
    __args: *mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_9cca9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_5d346(
    __args: *mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_d913f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_622d6(
    __args: *mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_af263(__args)
}

#[inline]
pub unsafe fn __invoke_r_void_ptr_63a6(
    __args: *mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373,
    __args_2: *const i8,
    __args_3: CrashKeySize,
) -> *mut rt::c_void {
    __invoke_void_return_wrapper::<*mut rt::c_void>::__call_Lambda_ref_1a77(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_void_ptr_Lambda_ref_usize(
    __args: *mut TestWithHeapInternals_AllocateExternalBackingStore_Test_TestBody_Lambda,
    __args_2: usize,
) -> *mut rt::c_void {
    __invoke_void_return_wrapper::<*mut rt::c_void>::__Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_341_b2d68(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8dd1(
    __args: *mut CodeAssemblerTester_ctor_Lambda_66,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_5c023(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4da8(
    __args: *mut WasmStreamingMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: *mut CompiledWasmModule,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_CompiledWasmModule(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_9d3b(
    __args: *mut ApiWasmTest_WasmStreamingFinishDefersJsCallbacks_Test_TestBody_Lambda_277,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_2b26(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c7c7(
    __args: *mut ApiWasmTest_WasmModuleCompilation_Basic_Test_TestBody_Lambda,
    __args_2: variant_5f3a,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_881b(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_da62(
    __args: *mut ApiWasmTest_FinishModuleCompilation_Lambda,
    __args_2: variant_5f3a,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d58e(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3bec(
    __args: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_786,
    __args_2: variant_5f3a,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7c04(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6703(
    __args: *mut GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_204,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8359(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4067(
    __args: *mut GCCallbacksTest_DisallowJSObjectModification_Test_TestBody_Lambda_230,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_23a8(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_11ed(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_302,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ceca(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7602(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbage_Test_TestBody_Lambda_308,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_5981(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_77bb(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_329,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_51a3(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_05f8(
    __args: *mut GCCallbackFlagsTest_CollectAllAvailableGarbageAndLastResort_Test_TestBody_Lambda_335,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: GCCallbackFlags,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_5b40(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c3c9(
    __args: *mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378,
    __args_2: *mut rt::c_void,
    __args_3: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_void_ptr_string_view(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_355_ee3b9(
    __args: *mut CallsWithArrayLikeOrSpreadTest_CompileRunWithNodeObserver_Lambda_32,
    __args_2: *const Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_3a56c(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_355_c5993(
    __args: *mut TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
    __args_2: *const Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_a8e71(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_355_c05bd(
    __args: *mut TestSloppyEqualityFactory_JSEqual_Lambda,
    __args_2: *const Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_b16a1(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_355_08912(
    __args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_46,
    __args_2: *const Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_ae990(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_355_a3f44(
    __args: *mut VerifyTypeTest_TestVerifyType_Test_TestBody_Lambda_37,
    __args_2: *const Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_b99e4(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_d57b8(
    __args: *mut MicrotaskQueueTest_EnqueueAndRun_Test_TestBody_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_be438(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_6fbe5(
    __args: *mut MicrotaskQueueTest_SetMicrotasksPolicy_Test_TestBody_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_e76de(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f796d(
    __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_237,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_8562c(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_a8a5b(
    __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_246,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_31735(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f8a03(
    __args: *mut MicrotaskQueueTest_BufferGrowth_Test_TestBody_Lambda_252,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_db82a(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_718c4(
    __args: *mut MicrotaskQueueTest_MicrotasksScope_Test_TestBody_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_1124d(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_db29a(
    __args: *mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_30b99(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_213a9(
    __args: *mut CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_e39a8(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_97929(
    __args: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_556,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_35b2b(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_4071c(
    __args: *mut GlobalHandlesTest_GCFromWeakCallbacks_Test_TestBody_Lambda_557,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_6c159(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f5457(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1953,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_6320c(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_e744c(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1963,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_c175b(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_59261(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1973,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_8648a(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_5c9c7(
    __args: *mut InspectorTest_SteppingAndContinueToLocationExitInstrumentationPause_Test_TestBody_Lambda_1983,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_f9083(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_da12b(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_144,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_fffe1(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_03177(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_149,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_c2b7d(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_174a6(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder_Test_TestBody_Lambda_150,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_bf188(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f53d2(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_185,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_d864c(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_e8087(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_189,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_9d42f(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_842d8(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostDelayedTaskOrder2_Test_TestBody_Lambda_193,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_171d2(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0e85c(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_234,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_21eff(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_d7181(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_238,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_6a1b7(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_54ae1(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostAfterTerminate_Test_TestBody_Lambda_242,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_be865(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_62ad7(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_41,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_6cd73(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f44a8(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_43,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_29657(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_6c9f5(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrder_Test_TestBody_Lambda_44,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_e7dea(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02600(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_69,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_a456c(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_7f00f(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_74,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_1d222(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_91bcb(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_79,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_60d89(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_78cb2(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_84,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_8a40f(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_21036(
    __args: *mut DefaultWorkerThreadsTaskRunnerUnittest_PostTaskOrderMultipleWorkers_Test_TestBody_Lambda_89,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_e56ce(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0ebf6(
    __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_595d2(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_usize_Lambda_ref_usize_ref_355_eeade(
    __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57,
    __args_2: usize,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_349_4fbe9(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_usize_Lambda_ref_usize_ref_355_7b32f(
    __args: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61,
    __args_2: usize,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_349_69bec(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5882(
    __args: *mut SharedSwissTableTests_TestAllocation_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_375e(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fe43(
    __args: *mut SharedSwissTableTests_TestAllocation_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_860d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_751e(
    __args: *mut SharedSwissTableTests_TestSimpleAdd_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_5147(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_58dd(
    __args: *mut SharedSwissTableTests_TestSimpleAdd_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_052c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0943(
    __args: *mut SharedSwissTableTests_TestSimpleUpdate_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b607(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_cde0(
    __args: *mut SharedSwissTableTests_TestSimpleUpdate_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9a8d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d39c(
    __args: *mut SharedSwissTableTests_TestSimpleDelete_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8029(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_907c(
    __args: *mut SharedSwissTableTests_TestSimpleDelete_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_74f1(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8996(
    __args: *mut SharedSwissTableTests_TestAddAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9749(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_26dc(
    __args: *mut SharedSwissTableTests_TestAddAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ee2c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_002c(
    __args: *mut SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f0dc(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8472(
    __args: *mut SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d9fe(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_aff0(
    __args: *mut SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_c4c1(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_e559(
    __args: *mut SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_5175(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_63bf(
    __args: *mut SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9cbd(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a354(
    __args: *mut SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_c7c9(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1263(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_457<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1a7f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0028(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_457<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_2a8d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_45f0(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_462<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_a1bb(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c66d(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_462<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_93bb(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d1ae(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_473<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8555(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a34c(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_473<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9654(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1be2(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_477<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_2fd9(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6ad0(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_477<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4fbe(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_03b3(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_483<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7f91(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2595(
    __args: *mut SharedSwissTableTests_TestEmpty_Lambda_483<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_6737(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1539(
    __args: *mut SharedSwissTableTests_TestResize1_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0ace(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2d5d(
    __args: *mut SharedSwissTableTests_TestResize1_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_af21(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c63d(
    __args: *mut SharedSwissTableTests_TestResize2_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_22ac(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_178d(
    __args: *mut SharedSwissTableTests_TestResize2_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_77b2(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3e5f(
    __args: *mut SharedSwissTableTests_TestAtFullCapacity_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0b85(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2bc8(
    __args: *mut SharedSwissTableTests_TestAtFullCapacity_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1fea(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_84b8(
    __args: *mut SharedSwissTableTests_TestSameH2_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ec78(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4f9c(
    __args: *mut SharedSwissTableTests_TestSameH2_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0a34(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f395(
    __args: *mut SharedSwissTableTests_TestReAddSameKey_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_82ca(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_71f7(
    __args: *mut SharedSwissTableTests_TestReAddSameKey_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d49d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2b7c(
    __args: *mut SharedSwissTableTests_TestBeyondInitialGroup_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d3b2(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c615(
    __args: *mut SharedSwissTableTests_TestBeyondInitialGroup_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f432(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1442(
    __args: *mut SharedSwissTableTests_TestRehashInplace_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f0f3(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d3d5(
    __args: *mut SharedSwissTableTests_TestRehashInplace_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ab88(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_cbd4(
    __args: *mut SharedSwissTableTests_TestShrink_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8511(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_af4c(
    __args: *mut SharedSwissTableTests_TestShrink_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1b44(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_190e(
    __args: *mut SharedSwissTableTests_TestShrinkToInitial_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0d40(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3343(
    __args: *mut SharedSwissTableTests_TestShrinkToInitial_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_fe58(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f79a(
    __args: *mut SharedSwissTableTests_TestShrinkOnDelete_Lambda<CSATestRunner>,
    __args_2: *mut TestSequence<CSATestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_3fe4(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8875(
    __args: *mut SharedSwissTableTests_TestShrinkOnDelete_Lambda<RuntimeTestRunner>,
    __args_2: *mut TestSequence<RuntimeTestRunner>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_242d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_905b(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13007,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_75e4(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b050(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13041,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_52c0(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f264(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13085,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_e555(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a26f(
    __args: *mut ParsingTest_LexicalLoopVariable_Test_TestBody_Lambda_13128,
    __args_2: *const ParseInfo,
    __args_3: *mut DeclarationScope,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_87e5(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_3b2ec(
    __args: *mut LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_1dc6b(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_28fe7(
    __args: *mut LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_2e23d(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_369c3(
    __args: *mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_b8577(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_979a4(
    __args: *mut LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_682bd(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_3477d(
    __args: *mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_cfe27(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_da073(
    __args: *mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_ec26b(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_8baa4(
    __args: *mut LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_3d6bb(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_7038b(
    __args: *mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_85cbc(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_355_b7e11(
    __args: *mut LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda,
    __args_2: *mut JsonValue,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_JsonValue_Lambda_ref_JsonValue_ref_349_9fcf0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b5fd(
    __args: *mut TestModuleSharingBetweenIsolates_Lambda,
    __args_2: *mut shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_c189(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_59c3(
    __args: *mut RunStream_TestIncrementalCaching_Lambda,
    __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_dbf9(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7811(
    __args: *mut RunStream_TestMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_a510(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6bf9(
    __args: *mut RunStream_TestMoreFunctionsCanBeSerializedCallbackWithTimeout_Lambda_1625,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_c302(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d108(
    __args: *mut RunStream_TestHardCachingThreshold_Lambda,
    __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ec2b(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8c4b(
    __args: *mut RunStream_RegressCachingTimeoutStuckAfterHardThreshold_Lambda_1834,
    __args_2: *const shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0d28(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6ae5(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2312,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8778(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ae01(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_call_Lambda_2316,
    __args_2: variant_5f3a,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_485f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_be62(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2410,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_a8a5(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_47b4(
    __args: *mut RunStream_FinishStreamInApiInterruptIsDeferred_Lambda_2414,
    __args_2: variant_5f3a,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_14fa(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1a2c(
    __args: *mut RunStream_TestDestroyDuringDeserializationFinish_Lambda_2439,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9443(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_bde1(
    __args: *mut RunStream_TestDestroyDuringDeserializationFinish_Lambda_2448,
    __args_2: variant_5f3a,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_c0bb(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_174d(
    __args: *mut StreamTester_FinishStreamWithCachedModuleBytes_Lambda,
    __args_2: *mut WasmStreaming_ModuleCachingInterface,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_3049(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_ded8a(__args: *mut RunWasm_WasmRemoveBreakPoint_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_9bf47(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_79850(
    __args: *mut RunWasm_WasmRemoveLastBreakPoint_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_57956(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_d145f(
    __args: *mut RunWasm_WasmRemoveAllBreakPoint_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_d9407(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0c64(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_80319(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b589(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_371a5(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b9e6(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_2650a(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d9cf(
    __args: *mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_49333(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1410(
    __args: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_4f497(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7d4d(
    __args: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_5f255(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2de2(
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_d2f87(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f5b7(
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    __args_2: *mut NewIsolateScope,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_NewIsolateScope_ptr_Lambda_ref_NewIsolateScope_ptr_ref_349_84a63(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_Graph_ref(
    __args: *mut TSSimd256VerifyScope_ctor_Lambda,
    __args_2: *const Graph,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_Graph_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_bd26(
    __args: *mut RegexpDFA_BuildEntireDFA_Lambda_277,
    __args_2: *const i32,
    __args_3: bool,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_const_i32_ptr_bool(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_b9782(__args: *mut GTest_TestAdaptor_TestBody_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_874d8(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_81ea(
    __args: OnceAction_StdFunctionAdaptor<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
) {
    __invoke_void_return_wrapper_void_1::__call_StdFunctionAdaptor_Lambda_ref(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_ActionAdaptor_ref(__args: TypedExpectation_ActionAdaptor<__Cr_function_fn_d0930>) {
    __invoke_void_return_wrapper_void_1::__call_ActionAdaptor_ref(__args);
}
