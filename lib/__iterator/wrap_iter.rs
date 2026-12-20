// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::Flags;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder_Slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "shell")]
use crate::src::d8::d8::Counter;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfo_InstantiationInfo;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::GenericCallable;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourcePosition;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool, tuple_ce01,
    tuple_d5eb, tuple_i32_TestCaseData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::SlotConstraintTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::BytecodeGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::SourcePositionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::visitor::EphemeronPair;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::BackingStore;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::JSEntryStub;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_DictionaryValue;
#[cfg(feature = "v8")]
use crate::src::ast::ast::Expression;
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::LocationOperand;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandles_Node, GlobalHandles_PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::Worklist_Local;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::HAMT_Iterator__StackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBase_Variable;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::Context;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::WeakArrayList;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::Runtime_FunctionId;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::AddressType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter<_Iter> {
    pub __i_: _Iter,
}

#[cfg(feature = "unittests")]
pub type __wrap_iter_const_AnyInvocable_fn_ptr = __wrap_iter<*const AnyInvocable<Impl<CoreImpl_0_void_ce91>>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_4e76 = __wrap_iter<*const EphemeronPair<EphemeronKey, EphemeronValue>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_0ecf = __wrap_iter<*const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

pub type __wrap_iter_const_array_i32_4_ptr = __wrap_iter<*const __Cr_array_b7f31<i32, 4>>;

pub type __wrap_iter_const_array_u8_16_ptr = __wrap_iter<*const __Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_const_array_Simd128_2_ptr = __wrap_iter<*const __Cr_array_b7f31<Simd128, 2>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_const_array_Simd128_3_ptr = __wrap_iter<*const __Cr_array_b7f31<Simd128, 3>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_const_array_Simd128_4_ptr = __wrap_iter<*const __Cr_array_b7f31<Simd128, 4>>;

pub type __wrap_iter_1dbf = __wrap_iter<*const pair<*const i8, *const i8>>;

pub type __wrap_iter_const_pair_const_i8_ptr_i32_ptr = __wrap_iter<*const pair<*const i8, i32>>;

pub type __wrap_iter_9b36 = __wrap_iter<*const pair<u32, i32>>;

pub type __wrap_iter_56e2 = __wrap_iter<*const pair<*const rt::c_void, *const rt::c_void>>;

pub type __wrap_iter_const_pair_i32_i32_ptr = __wrap_iter<*const pair<i32, i32>>;

pub type __wrap_iter_const_pair_i32_usize_ptr = __wrap_iter<*const pair<i32, usize>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_const_pair_string_Value_ptr = __wrap_iter<*const pair<string, Value>>;

pub type __wrap_iter_const_pair_string_f64_ptr = __wrap_iter<*const pair<string, f64>>;

#[cfg(feature = "redline")]
pub type __wrap_iter_const_pair_string_JsonValue_ptr = __wrap_iter<*const pair<string, JsonValue>>;

pub type __wrap_iter_const_pair_string_string_ptr = __wrap_iter<*const pair<string, string>>;

pub type __wrap_iter_const_pair_string_usize_ptr = __wrap_iter<*const pair<string, usize>>;

pub type __wrap_iter_const_pair_u32_f64_ptr = __wrap_iter<*const pair<u32, f64>>;

pub type __wrap_iter_const_pair_u32_u8_ptr = __wrap_iter<*const pair<u32, u8>>;

pub type __wrap_iter_const_pair_u32_u32_ptr = __wrap_iter<*const pair<u32, u32>>;

pub type __wrap_iter_const_pair_usize_usize_ptr = __wrap_iter<*const pair<usize, usize>>;

#[cfg(feature = "torque_base")]
pub type __wrap_iter_1bdd = __wrap_iter<*const pair<*mut GenericCallable, string>>;

#[cfg(feature = "testing")]
pub type __wrap_iter_7f91 = __wrap_iter<*const shared_ptr<ExpectationBase, *mut ExpectationBase>>;

#[cfg(feature = "shell")]
pub type __wrap_iter_7663 = __wrap_iter<*const shared_ptr<BackingStore, *mut BackingStore>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_const_shared_ptr_StackFrame_ptr = __wrap_iter<*const shared_ptr<StackFrame, *mut StackFrame>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_1b8f = __wrap_iter<*const shared_ptr<V8DebuggerScript, *mut V8DebuggerScript>>;

pub type __wrap_iter_const_string_view_ptr = __wrap_iter<*const basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_const_Matcher_Node_ptr_ptr = __wrap_iter<*const Matcher<*mut Node, *mut Node>>;

pub type __wrap_iter_const_Flags_ptr = __wrap_iter<*const Flags<i32, i32>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_const_SharedFlag_ptr = __wrap_iter<*const StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_b11f = __wrap_iter<*mut EphemeronPair<EphemeronKey, EphemeronValue>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_82f6 = __wrap_iter<*mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_674d = __wrap_iter<*mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_e18c = __wrap_iter<*mut BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_4768 = __wrap_iter<*mut BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_eba5 = __wrap_iter<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_Local_ptr = __wrap_iter<*mut Worklist_Local<Tagged_HeapObject, 64>>;

pub type __wrap_iter_array_f64_8_ptr = __wrap_iter<*mut __Cr_array_b7f31<f64, 8>>;

pub type __wrap_iter_array_f32_16_ptr = __wrap_iter<*mut __Cr_array_b7f31<f32, 16>>;

pub type __wrap_iter_array_f32_8_ptr = __wrap_iter<*mut __Cr_array_b7f31<f32, 8>>;

pub type __wrap_iter_array_i16_16_ptr = __wrap_iter<*mut __Cr_array_b7f31<i16, 16>>;

pub type __wrap_iter_array_i8_32_ptr = __wrap_iter<*mut __Cr_array_b7f31<i8, 32>>;

pub type __wrap_iter_array_u8_32_ptr = __wrap_iter<*mut __Cr_array_b7f31<u8, 32>>;

pub type __wrap_iter_array_usize_12_ptr = __wrap_iter<*mut __Cr_array_b7f31<usize, 12>>;

pub type __wrap_iter_array_usize_4_ptr = __wrap_iter<*mut __Cr_array_b7f31<usize, 4>>;

pub type __wrap_iter_array_usize_8_ptr = __wrap_iter<*mut __Cr_array_b7f31<usize, 8>>;

pub type __wrap_iter_array_u16_16_ptr = __wrap_iter<*mut __Cr_array_b7f31<u16, 16>>;

pub type __wrap_iter_14cf = __wrap_iter<*mut pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_8503 = __wrap_iter<*mut pair<*mut HeapObjectHeader, bool>>;

pub type __wrap_iter_pair_i32_i32_ptr = __wrap_iter<*mut pair<i32, i32>>;

pub type __wrap_iter_pair_i32_usize_ptr = __wrap_iter<*mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_pair_i32_ValueNode_ptr_ptr = __wrap_iter<*mut pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_pair_i32_String16_ptr = __wrap_iter<*mut pair<i32, String16>>;

#[cfg(feature = "redline")]
pub type __wrap_iter_pair_Slot_Statement_ptr_ptr = __wrap_iter<*mut pair<Builder_Slot, *mut Statement>>;

pub type __wrap_iter_pair_string_f64_ptr = __wrap_iter<*mut pair<string, f64>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_pair_string_Regexp_ptr_ptr = __wrap_iter<*mut pair<string, *mut Regexp>>;

#[cfg(feature = "redline")]
pub type __Cr___wrap_iter_pair_string_JsonValue_ptr_e37e7 = __wrap_iter<*mut pair<string, JsonValue>>;

pub type __wrap_iter_pair_string_string_ptr = __wrap_iter<*mut pair<string, string>>;

#[cfg(feature = "shell")]
pub type __wrap_iter_pair_string_Counter_ptr_ptr = __wrap_iter<*mut pair<string, *mut Counter>>;

#[cfg(feature = "torque_base")]
pub type __Cr___wrap_iter_pair_string_JsonValue_ptr_f9f35 =
    __wrap_iter<*mut pair<string, crate::src::torque::ls::json::JsonValue>>;

pub type __wrap_iter_pair_vector_i32_vector_i32_ptr = __wrap_iter<*mut pair<vector_i32, vector_i32>>;

pub type __wrap_iter_pair_u32_f64_ptr = __wrap_iter<*mut pair<u32, f64>>;

pub type __wrap_iter_pair_u32_u32_ptr = __wrap_iter<*mut pair<u32, u32>>;

pub type __wrap_iter_pair_usize_i32_ptr = __wrap_iter<*mut pair<usize, i32>>;

pub type __wrap_iter_pair_usize_u32_ptr = __wrap_iter<*mut pair<usize, u32>>;

pub type __wrap_iter_pair_usize_usize_ptr = __wrap_iter<*mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_pair_usize_NormalPage_ptr_ptr = __wrap_iter<*mut pair<usize, *mut NormalPage>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr = __wrap_iter<*mut pair<Builtin, *mut JSEntryStub>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_ee99 = __wrap_iter<*mut pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_pair_MutablePage_ptr_usize_ptr = __wrap_iter<*mut pair<*mut MutablePage, usize>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_ffc0 = __wrap_iter<*mut pair<*mut Variable, *mut Variable>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_pair_ArchInstResource_i8_ptr = __wrap_iter<*mut pair<ArchInstResource, i8>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_cf9f = __wrap_iter<*mut pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "torque_base")]
pub type __wrap_iter_4f69 = __wrap_iter<*mut pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "testing")]
pub type __wrap_iter_pair_WasmValue_WasmValue_ptr = __wrap_iter<*mut pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_2cb0 = __wrap_iter<*mut pair<String16, unique_ptr_DictionaryValue>>;

#[cfg(feature = "redline")]
pub type __wrap_iter_ProgramPtr_ptr = __wrap_iter<*mut shared_ptr<Program, *const Program>>;

#[cfg(feature = "testing")]
pub type __wrap_iter_shared_ptr_ExpectationBase_ptr =
    __wrap_iter<*mut shared_ptr<ExpectationBase, *mut ExpectationBase>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_shared_ptr_BackingStore_ptr = __wrap_iter<*mut shared_ptr<BackingStore, *mut BackingStore>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_shared_ptr_NativeModule_ptr = __wrap_iter<*mut shared_ptr<NativeModule, *mut NativeModule>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_shared_ptr_SectionBuffer_ptr =
    __wrap_iter<*mut shared_ptr<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_shared_ptr_AsyncStackTrace_ptr =
    __wrap_iter<*mut shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_shared_ptr_StackFrame_ptr = __wrap_iter<*mut shared_ptr<StackFrame, *mut StackFrame>>;

pub type __wrap_iter_string_view_ptr = __wrap_iter<*mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_Matcher_u8_ref_ptr = __wrap_iter<*mut Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_Matcher_u32_ref_ptr = __wrap_iter<*mut Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type __wrap_iter_Matcher_BasicBlock_ptr_ref_ptr =
    __wrap_iter<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_df1ff =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_2669f = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_dacfd =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_5dc8e =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_286b4 =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_6aa2a =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_1be35 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_cb708 =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_627e3 =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_3abdf =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_c25cd =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_5de56 =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_69aef = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_8bcd4 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorTestWithParam_MachineType,
        MachineType,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_560eb = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_54c88 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_f7128 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_7d9fa = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_90fb5 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_89cd5 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_53b05 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorBranchIfOverflowTest,
        OverflowBinopOp,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_082b7 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_8f9b9 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_51a40 =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_4d138 =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_2c9af = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_377b9 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_b5c60 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_fcdda = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_5e0aa =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_28d79 = __wrap_iter<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        ParameterizedMemoryProtectionTestWithSignalHandling,
        tuple_bool_bool,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_88cbd =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_InstantiationInfo_ptr_acd2c =
    __wrap_iter<*mut ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_Declaration_ptr =
    __wrap_iter<*mut ParserBase_DeclarationParsingResult_Declaration<Parser, *mut Expression>>;

#[cfg(feature = "v8")]
pub type __Cr___wrap_iter_Segment_ptr_a80e7 =
    __wrap_iter<*mut SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___wrap_iter_Segment_ptr_e5ff9 =
    __wrap_iter<*mut SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___wrap_iter_Segment_ptr_34fd3 = __wrap_iter<*mut SegmentedTable_Segment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___wrap_iter_Segment_ptr_da278 =
    __wrap_iter<*mut SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_Tagged_Context_ptr = __wrap_iter<*mut internal_Tagged_c3d49<Context, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_Tagged_SharedFunctionInfo_ptr =
    __wrap_iter<*mut internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_Tagged_WeakArrayList_ptr =
    __wrap_iter<*mut internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>>;

#[cfg(feature = "unittests")]
pub type __Cr___wrap_iter_StackEntry_ptr_50ee5 = __wrap_iter<*mut HAMT_Iterator__StackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type __Cr___wrap_iter_StackEntry_ptr_f8b2b = __wrap_iter<*mut HAMT_Iterator__StackEntry<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type __wrap_iter_const_Variable_ptr_ptr =
    __wrap_iter<*const *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>;

impl<T: Copy> __wrap_iter<*const T> {
    #[inline]
    pub unsafe fn new_T_56(__u: __wrap_iter<*mut T>) -> Self { Self { __i_: __u.__i_ } }

    #[inline]
    pub unsafe fn __Cr_op_inc_9f5ff(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_051b7(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::__Cr_op_inc_9f5ff(this);
        tmp
    }

    #[inline]
    pub unsafe fn __Cr_op_dec_48fad(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_3e81d(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_3d393(&raw mut w, __n);
        w
    }

    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_3d393(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_sub_isize_const_2c247(self, __n: isize) -> Self {
        self.__Cr_op_add_isize_const_3e81d(__n.wrapping_neg())
    }

    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_bc3c7(self, __n: isize) -> *const T { self.__i_.offset(__n) }
}

impl<_Iter: Copy> __wrap_iter<_Iter> {
    #[inline]
    pub unsafe fn op_deref(self) -> _Iter { self.__i_ }

    #[inline]
    pub unsafe fn op_arrow(self) -> _Iter { self.__i_ }

    #[inline]
    pub unsafe fn new_T(__x: _Iter) -> Self { Self { __i_: __x } }
}

impl<T: Copy> __wrap_iter<*mut T> {
    #[inline]
    pub unsafe fn __Cr_op_inc_0be8d(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_623ed(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::__Cr_op_inc_0be8d(this);
        tmp
    }

    #[inline]
    pub unsafe fn __Cr_op_dec_62b7f(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_972f5(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_e160d(&raw mut w, __n);
        w
    }

    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_e160d(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_sub_isize_const_d33c5(self, __n: isize) -> Self {
        self.__Cr_op_add_isize_const_972f5(__n.wrapping_neg())
    }

    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_5890f(self, __n: isize) -> *mut T { self.__i_.offset(__n) }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_bc68b<T: Copy>(p1: __wrap_iter<*mut T>, p2: __wrap_iter<*mut T>) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_1f82b<T: Copy>(p1: __wrap_iter<*const T>, p2: __wrap_iter<*const T>) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq_194<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*mut T>) -> bool {
    __x.__i_ == __y.__i_ as *const T
}

#[inline]
pub unsafe fn __Cr_op_cmp_T_T_200_76589<T: Copy>(
    __x: __wrap_iter<*mut T>,
    __y: __wrap_iter<*mut T>,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn __Cr_op_cmp_T_T_200_6820b<T: Copy>(
    __x: __wrap_iter<*const T>,
    __y: __wrap_iter<*const T>,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn __Cr_op_sub_T_T_218_e6543<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*mut T>) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_sub_T_T_218_cf9af<T: Copy>(__x: __wrap_iter<*mut T>, __y: __wrap_iter<*mut T>) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_sub_T_T_218_d2053<T: Copy>(__x: __wrap_iter<*const T>, __y: __wrap_iter<*const T>) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
