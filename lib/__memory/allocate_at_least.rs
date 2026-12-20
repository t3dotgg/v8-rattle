//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocation_result, allocator_traits};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7};
use crate::opaque::{JSDispatchHandleAliasTag, SharedFlagTag};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder_Slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{BuiltinFunction, BuiltinGlobal};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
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
use crate::src::torque::declarable::{GenericCallable, TorqueMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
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
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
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
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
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
use crate::include::v8_array_buffer::BackingStore;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_DictionaryValue;
#[cfg(feature = "v8")]
use crate::lib::regex::sub_match;
#[cfg(feature = "v8")]
use crate::lib::variant::{__Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32};
#[cfg(feature = "v8")]
use crate::src::ast::ast::{Expression, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::CallTargetVector;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::LocationOperand;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_13633,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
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
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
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
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::Context;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::{PreParser, PreParserExpression};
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
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::AddressType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result<_Pointer> {
    pub ptr: _Pointer,
    pub count: usize,
}

#[cfg(feature = "unittests")]
pub type __allocation_result_AnyInvocable_fn_ptr = __allocation_result<*mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_a3f8 =
    __allocation_result<*mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_8599 =
    __allocation_result<*mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_2789 = __allocation_result<*mut BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_6187 = __allocation_result<*mut BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_9c32 = __allocation_result<*mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type __allocation_result_50c3 = __allocation_result<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type __allocation_result_Local_ptr = __allocation_result<*mut Worklist_Local<Tagged_HeapObject, 64>>;

pub type __allocation_result_array_f64_8_ptr = __allocation_result<*mut __Cr_array_b7f31<f64, 8>>;

pub type __allocation_result_array_f32_16_ptr = __allocation_result<*mut __Cr_array_b7f31<f32, 16>>;

pub type __allocation_result_array_f32_8_ptr = __allocation_result<*mut __Cr_array_b7f31<f32, 8>>;

pub type __allocation_result_array_i32_4_ptr = __allocation_result<*mut __Cr_array_b7f31<i32, 4>>;

pub type __allocation_result_array_i16_16_ptr = __allocation_result<*mut __Cr_array_b7f31<i16, 16>>;

pub type __allocation_result_array_i8_32_ptr = __allocation_result<*mut __Cr_array_b7f31<i8, 32>>;

pub type __allocation_result_array_u8_16_ptr = __allocation_result<*mut __Cr_array_b7f31<u8, 16>>;

pub type __allocation_result_array_u8_32_ptr = __allocation_result<*mut __Cr_array_b7f31<u8, 32>>;

pub type __allocation_result_array_usize_12_ptr = __allocation_result<*mut __Cr_array_b7f31<usize, 12>>;

pub type __allocation_result_array_usize_4_ptr = __allocation_result<*mut __Cr_array_b7f31<usize, 4>>;

pub type __allocation_result_array_usize_8_ptr = __allocation_result<*mut __Cr_array_b7f31<usize, 8>>;

pub type __allocation_result_array_u16_16_ptr = __allocation_result<*mut __Cr_array_b7f31<u16, 16>>;

pub type __allocation_result_pair_i8_i8_ptr = __allocation_result<*mut pair<i8, i8>>;

pub type __allocation_result_5e27 = __allocation_result<*mut pair<*const i8, *const i8>>;

pub type __allocation_result_pair_const_i8_ptr_i32_ptr = __allocation_result<*mut pair<*const i8, i32>>;

#[cfg(feature = "redline")]
pub type __allocation_result_bacb = __allocation_result<*mut pair<*const BuiltinGlobal, *const BuiltinFunction>>;

pub type __allocation_result_fc3e = __allocation_result<*mut pair<u32, i32>>;

#[cfg(feature = "v8")]
pub type __allocation_result_745d = __allocation_result<*mut *mut pair<*const PendingAssessment, i32>>;

pub type __allocation_result_0388 = __allocation_result<*mut pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_8457 = __allocation_result<*mut pair<*mut HeapObjectHeader, bool>>;

pub type __allocation_result_pair_f64_usize_ptr = __allocation_result<*mut pair<f64, usize>>;

pub type __allocation_result_pair_i32_i32_ptr = __allocation_result<*mut pair<i32, i32>>;

pub type __allocation_result_pair_i32_usize_ptr = __allocation_result<*mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type __allocation_result_pair_i32_Label_ptr_ptr = __allocation_result<*mut pair<i32, *mut Label>>;

#[cfg(feature = "v8")]
pub type __allocation_result_pair_i32_ValueNode_ptr_ptr = __allocation_result<*mut pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __allocation_result_pair_i32_String16_ptr = __allocation_result<*mut pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type __allocation_result_pair_i32_V8StackTraceId_ptr_ptr = __allocation_result<*mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type __allocation_result_pair_Slot_Statement_ptr_ptr = __allocation_result<*mut pair<Builder_Slot, *mut Statement>>;

pub type __allocation_result_pair_string_f64_ptr = __allocation_result<*mut pair<string, f64>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_pair_string_Regexp_ptr_ptr = __allocation_result<*mut pair<string, *mut Regexp>>;

#[cfg(feature = "redline")]
pub type __Cr___allocation_result_pair_string_JsonValue_ptr_3e15e = __allocation_result<*mut pair<string, JsonValue>>;

pub type __allocation_result_pair_string_string_ptr = __allocation_result<*mut pair<string, string>>;

pub type __allocation_result_pair_string_usize_ptr = __allocation_result<*mut pair<string, usize>>;

#[cfg(feature = "shell")]
pub type __allocation_result_pair_string_Counter_ptr_ptr = __allocation_result<*mut pair<string, *mut Counter>>;

#[cfg(feature = "torque_base")]
pub type __Cr___allocation_result_pair_string_JsonValue_ptr_7f5bc =
    __allocation_result<*mut pair<string, crate::src::torque::ls::json::JsonValue>>;

pub type __allocation_result_pair_vector_i32_vector_i32_ptr = __allocation_result<*mut pair<vector_i32, vector_i32>>;

pub type __allocation_result_pair_u32_f64_ptr = __allocation_result<*mut pair<u32, f64>>;

pub type __allocation_result_pair_u32_string_ptr = __allocation_result<*mut pair<u32, string>>;

pub type __allocation_result_pair_u32_u8_ptr = __allocation_result<*mut pair<u32, u8>>;

pub type __allocation_result_pair_u32_u32_ptr = __allocation_result<*mut pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type __allocation_result_pair_u32_CallTargetVector_ptr = __allocation_result<*mut pair<u32, CallTargetVector>>;

pub type __allocation_result_pair_usize_const_i8_ptr_ptr = __allocation_result<*mut pair<usize, *const i8>>;

pub type __allocation_result_pair_usize_i32_ptr = __allocation_result<*mut pair<usize, i32>>;

pub type __allocation_result_pair_usize_u32_ptr = __allocation_result<*mut pair<usize, u32>>;

pub type __allocation_result_pair_usize_usize_ptr_ptr = __allocation_result<*mut *mut pair<usize, usize>>;

pub type __allocation_result_pair_usize_usize_ptr = __allocation_result<*mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __allocation_result_pair_usize_NormalPage_ptr_ptr = __allocation_result<*mut pair<usize, *mut NormalPage>>;

#[cfg(feature = "v8")]
pub type __allocation_result_8003 =
    __allocation_result<*mut pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type __allocation_result_0bfd = __allocation_result<*mut pair<ParallelWorkItem, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type __allocation_result_0ec4 = __allocation_result<*mut pair<*mut Variable, *mut Variable>>;

#[cfg(feature = "v8")]
pub type __allocation_result_pair_VariableProxy_ptr_i32_ptr = __allocation_result<*mut pair<*mut VariableProxy, i32>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_2170 = __allocation_result<*mut pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "torque_base")]
pub type __allocation_result_b425 = __allocation_result<*mut pair<*mut GenericCallable, string>>;

#[cfg(feature = "torque_base")]
pub type __allocation_result_9197 = __allocation_result<*mut pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type __allocation_result_ed0a = __allocation_result<*mut pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "testing")]
pub type __allocation_result_pair_WasmValue_WasmValue_ptr = __allocation_result<*mut pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type __allocation_result_b7e1 =
    __allocation_result<*mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "v8")]
pub type __allocation_result_910c = __allocation_result<*mut pair<String16, unique_ptr_DictionaryValue>>;

#[cfg(feature = "redline")]
pub type __allocation_result_ProgramPtr_ptr = __allocation_result<*mut shared_ptr<Program, *const Program>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_shared_ptr_ExpectationBase_ptr =
    __allocation_result<*mut shared_ptr<ExpectationBase, *mut ExpectationBase>>;

#[cfg(feature = "shell")]
pub type __allocation_result_shared_ptr_AsyncHooksWrap_ptr =
    __allocation_result<*mut shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap>>;

#[cfg(feature = "v8")]
pub type __allocation_result_shared_ptr_BackingStore_ptr =
    __allocation_result<*mut shared_ptr<BackingStore, *mut BackingStore>>;

#[cfg(feature = "v8")]
pub type __allocation_result_shared_ptr_NativeModule_ptr =
    __allocation_result<*mut shared_ptr<NativeModule, *mut NativeModule>>;

#[cfg(feature = "v8")]
pub type __allocation_result_shared_ptr_SectionBuffer_ptr =
    __allocation_result<*mut shared_ptr<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer>>;

#[cfg(feature = "v8")]
pub type __allocation_result_shared_ptr_AsyncStackTrace_ptr =
    __allocation_result<*mut shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type __allocation_result_shared_ptr_StackFrame_ptr =
    __allocation_result<*mut shared_ptr<StackFrame, *mut StackFrame>>;

#[cfg(feature = "v8")]
pub type __allocation_result_shared_ptr_V8DebuggerScript_ptr =
    __allocation_result<*mut shared_ptr<V8DebuggerScript, *mut V8DebuggerScript>>;

pub type __allocation_result_span_const_i8_ptr = __allocation_result<*mut __Cr_span_af3c9<i8, *const i8>>;

#[cfg(feature = "v8")]
pub type __allocation_result_ssub_match_ptr = __allocation_result<*mut sub_match<__wrap_iter<*const i8>>>;

pub type __allocation_result_string_view_ptr = __allocation_result<*mut basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_02d0 =
    __allocation_result<*mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_tuple_tuple_CopyableAny_ptr =
    __allocation_result<*mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

pub type __allocation_result_6254 = __allocation_result<*mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_5c17 =
    __allocation_result<*mut __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_837c =
    __allocation_result<*mut __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_Matcher_u8_ref_ptr = __allocation_result<*mut Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_Matcher_u32_ref_ptr = __allocation_result<*mut Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_Matcher_u16_ref_ptr = __allocation_result<*mut Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_Matcher_BasicBlock_ptr_ref_ptr =
    __allocation_result<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_Matcher_Node_ptr_ptr = __allocation_result<*mut Matcher<*mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_da9fa =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_a419e = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_c473e = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_6c4e9 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_c28cb =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_6bd46 =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_21bda = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_b021b =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_10e5c =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_7f8e3 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_a5ada =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_4834e = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_4572b = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_be879 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorTestWithParam_MachineType,
        MachineType,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_17527 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_b9a74 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_3fde9 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_e587e = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_a7f45 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_1432a = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_115fb = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorBranchIfOverflowTest,
        OverflowBinopOp,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_40805 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_91dbd = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_0bcae =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_39518 =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_74313 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_d38cc = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_0f3c9 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_431e4 = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_d1aec =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_a7fbe = __allocation_result<
    *mut ParameterizedTestSuiteInfo_InstantiationInfo<
        ParameterizedMemoryProtectionTestWithSignalHandling,
        tuple_bool_bool,
    >,
>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_911a5 =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_InstantiationInfo_ptr_a3aff =
    __allocation_result<*mut ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>>;

#[cfg(feature = "v8")]
pub type __allocation_result_JSDispatchHandle_ptr =
    __allocation_result<*mut StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_SharedFlag_ptr = __allocation_result<*mut StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __allocation_result_UniqueArray_i8_ptr = __allocation_result<*mut UniqueArray<i8, *mut i8>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_Declaration_ptr_364b3 =
    __allocation_result<*mut ParserBase_DeclarationParsingResult_Declaration<Parser, *mut Expression>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_Declaration_ptr_fbe94 =
    __allocation_result<*mut ParserBase_DeclarationParsingResult_Declaration<PreParser, PreParserExpression>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_Segment_ptr_cd58c =
    __allocation_result<*mut SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_Segment_ptr_079a3 =
    __allocation_result<*mut SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_Segment_ptr_be47f =
    __allocation_result<*mut SegmentedTable_Segment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_Segment_ptr_32c54 =
    __allocation_result<*mut SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type __allocation_result_Tagged_Context_ptr =
    __allocation_result<*mut internal_Tagged_c3d49<Context, Tagged_HeapObject>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_Tagged_FixedArray_ptr =
    __allocation_result<*mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __allocation_result_Tagged_SharedFunctionInfo_ptr =
    __allocation_result<*mut internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __allocation_result_Tagged_WeakArrayList_ptr =
    __allocation_result<*mut internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __allocation_result_TaggedImpl_1_usize_ptr = __allocation_result<*mut TaggedImpl<1, usize>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_d7ff2 = __allocation_result<
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_ee24f =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_cdf0a =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_e6ac0 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_aa4e4 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_7b5ed =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_de4e7 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_def95 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_c701c = __allocation_result<
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_64136 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_1bac7 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_78e24 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_e3e73 =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_SnapshotData_ptr_ptr_3d69c =
    __allocation_result<*mut *mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type __allocation_result_0a4f = __allocation_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
>;

#[cfg(feature = "unittests")]
pub type __allocation_result_7992 = __allocation_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "v8")]
pub type __allocation_result_239a =
    __allocation_result<*mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __allocation_result_b227 =
    __allocation_result<*mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __allocation_result_5fbd = __allocation_result<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __allocation_result_073b =
    __allocation_result<*mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __allocation_result_3ad0 =
    __allocation_result<*mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type __Cr___allocation_result_StackEntry_ptr_df5a9 = __allocation_result<*mut HAMT_Iterator__StackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type __Cr___allocation_result_StackEntry_ptr_0906f =
    __allocation_result<*mut HAMT_Iterator__StackEntry<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type __allocation_result_Variable_ptr_ptr =
    __allocation_result<*mut *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>;

impl<T: Copy> __allocation_result<*mut T> {
    #[inline]
    pub unsafe fn new(__ptr: *mut T, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i8(
    __alloc: *mut allocator<i8>,
    __n: usize,
) -> __allocation_result<*mut i8> {
    let res: allocation_result<*mut i8> =
        rt::ok!(allocator_traits::<allocator<i8>>::allocate_at_least_allocator_i8(__alloc, __n));
    __allocation_result::<*mut i8>::new(res.ptr, res.count)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i32(
    __alloc: *mut allocator<i32>,
    __n: usize,
) -> __allocation_result<*mut i32> {
    let res: allocation_result<*mut i32> =
        allocator_traits::<allocator<i32>>::allocate_at_least_allocator_i32(__alloc, __n);
    __allocation_result::<*mut i32>::new(res.ptr, res.count)
}

#[inline]
pub unsafe fn __Cr___allocate_at_least_T_usize_45_d375d<T: Copy>(
    __alloc: *mut allocator<T>,
    __n: usize,
) -> __allocation_result<*mut T> {
    __allocation_result::<*mut T>::new(allocator::<T>::__Cr_allocate_usize_4c8a3(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __Cr___allocate_at_least_T_usize_45_a23df<T: Copy>(
    __alloc: *mut allocator<T>,
    __n: usize,
) -> __allocation_result<*mut T> {
    __allocation_result::<*mut T>::new(allocator::<T>::__Cr_allocate_usize_a82e9(__alloc, __n), __n)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___allocate_at_least_T_usize_45_a6fd3<T: Copy>(
    __alloc: *mut RecyclingZoneAllocator<T>,
    __n: usize,
) -> __allocation_result<*mut T> {
    __allocation_result::<*mut T>::new(RecyclingZoneAllocator::<T>::allocate(__alloc, __n), __n)
}
