// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_local_handle::Size;
use crate::lib::compare::strong_ordering;
use crate::lib::memory::{
    AllocatorUsizePairUsize, ConstructAt, ConstructAt_7, Construct_3, UniquePtrIdleTask, UniquePtrTask,
    __allocator_destructor, allocator, allocator_traits, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferPtrAllocator, __split_buffer_pointer_layout};
use crate::lib::string::basic_string;
use crate::lib::utility::{pair, swap_ref};
use crate::src::base::small_vector::{Back, PushBack};
use crate::src::codegen::handler_table::AddAssign;
use crate::src::handles::handles::Handle;
use crate::src::zone::zone_containers::NewMove;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::lib::vector::VectorArgSpec;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncContext;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImplInput};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFAThread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::PrefilterInfo;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::AllocationProfileNode;
#[cfg(feature = "v8")]
use crate::lib::memory::{UniquePtrDelayedEventBase, UniquePtrTurbofanCompilationJob, UniquePtrV8ConsoleMessage};
#[cfg(feature = "v8")]
use crate::lib::regex::__state;
#[cfg(feature = "v8")]
use crate::lib::split_buffer::{SplitBufferPointerLayoutPtrRecyclingZoneAllocator, SplitBufferPtrRecyclingZoneAllocator};
#[cfg(feature = "v8")]
use crate::lib::utility::{PairFn_5, PairStringTagged};
#[cfg(feature = "v8")]
use crate::lib::vector::VectorDeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_console::FormatterState;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::safepoint_table::CompressedEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::DFSStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::CachedScript;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register_optimizer::RegisterInfo;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerNestability;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::HandlerTableEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
#[cfg(feature = "v8")]
use crate::src::objects::module::ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapGraphEdgeType};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::CpuProfileSampleInfo;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator<_ValueType, _Pointer, _MapPointer> {
    pub __m_iter: *const *mut _ValueType,
    pub __ptr: _Pointer,
    pub _of: std::marker::PhantomData<_MapPointer>,
}

#[cfg(feature = "v8")]
pub type DequeIteratorFormatterState = __deque_iterator<FormatterState, *mut FormatterState, *mut *mut FormatterState>;

#[cfg(feature = "unittests")]
pub type DequeIteratorFuzzTest = __deque_iterator<FuzzTest, *mut FuzzTest, *mut *mut FuzzTest>;

#[cfg(feature = "unittests")]
pub type DequeIteratorFuzzTestFuzzerImplInput =
    __deque_iterator<FuzzTestFuzzerImplInput, *mut FuzzTestFuzzerImplInput, *mut *mut FuzzTestFuzzerImplInput>;

pub type DequeIteratorI32Ref = __deque_iterator<i32, *mut i32, *mut *mut i32>;

#[cfg(feature = "unittests")]
pub type DequeIteratorDFAState = __deque_iterator<*mut DFAState, *mut *mut DFAState, *mut *mut *mut DFAState>;

#[cfg(feature = "unittests")]
pub type DequeIteratorNFAThread = __deque_iterator<NFAThread, *mut NFAThread, *mut *mut NFAThread>;

#[cfg(feature = "unittests")]
pub type DequeIteratorBoolWalkStateRef =
    __deque_iterator<WalkState<bool>, *mut WalkState<bool>, *mut *mut WalkState<bool>>;

#[cfg(feature = "unittests")]
pub type DequeIteratorI32WalkStateRef = __deque_iterator<WalkState<i32>, *mut WalkState<i32>, *mut *mut WalkState<i32>>;

#[cfg(feature = "unittests")]
pub type DequeIteratorFrag = __deque_iterator<WalkState<Frag>, *mut WalkState<Frag>, *mut *mut WalkState<Frag>>;

#[cfg(feature = "unittests")]
pub type DequeIteratorPrefilterInfo = __deque_iterator<
    WalkState<*mut PrefilterInfo>,
    *mut WalkState<*mut PrefilterInfo>,
    *mut *mut WalkState<*mut PrefilterInfo>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorRegexp =
    __deque_iterator<WalkState<*mut Regexp>, *mut WalkState<*mut Regexp>, *mut *mut WalkState<*mut Regexp>>;

#[cfg(feature = "redline")]
pub type DequeIteratorBinding = __deque_iterator<Binding, *mut Binding, *mut *mut Binding>;

#[cfg(feature = "redline")]
pub type DequeIteratorScope = __deque_iterator<Scope, *mut Scope, *mut *mut Scope>;

#[cfg(feature = "v8")]
pub type DequeIteratorI8 = __deque_iterator<__state, *mut __state, *mut *mut __state>;

#[cfg(feature = "v8")]
pub type DequeIteratorPendingAssessment = __deque_iterator<
    pair<*const PendingAssessment, i32>,
    *mut pair<*const PendingAssessment, i32>,
    *mut *mut pair<*const PendingAssessment, i32>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorI32Pair = __deque_iterator<
    pair<i32, V8StackTraceId>,
    *const pair<i32, V8StackTraceId>,
    *const *const pair<i32, V8StackTraceId>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorI32PairRef =
    __deque_iterator<pair<i32, V8StackTraceId>, *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

pub type DequeIteratorUsizePairRef =
    __deque_iterator<pair<usize, usize>, *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type DequeIteratorString = __deque_iterator<PairStringTagged, *mut PairStringTagged, *mut *mut PairStringTagged>;

#[cfg(feature = "v8")]
pub type DequeIteratorDefaultForegroundTaskRunnerNestabilityPair = __deque_iterator<
    pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
    *const pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
    *const *const pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorDefaultForegroundTaskRunnerNestabilityPairRef = __deque_iterator<
    pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
    *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
    *mut *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorFn = __deque_iterator<PairFn_5, *mut PairFn_5, *mut *mut PairFn_5>;

pub type DequeIteratorString_2 = __deque_iterator<basic_string<i8>, *mut basic_string<i8>, *mut *mut basic_string<i8>>;

pub type DequeIteratorIdleTask =
    __deque_iterator<UniquePtrIdleTask, *mut UniquePtrIdleTask, *mut *mut UniquePtrIdleTask>;

pub type DequeIteratorTask = __deque_iterator<UniquePtrTask, *mut UniquePtrTask, *mut *mut UniquePtrTask>;

#[cfg(feature = "v8")]
pub type DequeIteratorTurbofanCompilationJobUniquePtrRef = __deque_iterator<
    UniquePtrTurbofanCompilationJob,
    *mut UniquePtrTurbofanCompilationJob,
    *mut *mut UniquePtrTurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorDelayedEventBase =
    __deque_iterator<UniquePtrDelayedEventBase, *mut UniquePtrDelayedEventBase, *mut *mut UniquePtrDelayedEventBase>;

#[cfg(feature = "v8")]
pub type DequeIteratorV8ConsoleMessage =
    __deque_iterator<UniquePtrV8ConsoleMessage, *mut UniquePtrV8ConsoleMessage, *mut *mut UniquePtrV8ConsoleMessage>;

#[cfg(feature = "redline")]
pub type DequeIteratorArgSpec = __deque_iterator<VectorArgSpec, *mut VectorArgSpec, *mut *mut VectorArgSpec>;

#[cfg(feature = "v8")]
pub type DequeIteratorDeserializationUnit =
    __deque_iterator<VectorDeserializationUnit, *mut VectorDeserializationUnit, *mut *mut VectorDeserializationUnit>;

pub type DequeIteratorUsizeRef = __deque_iterator<usize, *mut usize, *mut *mut usize>;

#[cfg(feature = "v8")]
pub type DequeIteratorAllocationProfileNode =
    __deque_iterator<AllocationProfileNode, *mut AllocationProfileNode, *mut *mut AllocationProfileNode>;

#[cfg(feature = "shell")]
pub type DequeIteratorAsyncContext = __deque_iterator<AsyncContext, *mut AsyncContext, *mut *mut AsyncContext>;

#[cfg(feature = "v8")]
pub type DequeIteratorSampleInfo =
    __deque_iterator<CpuProfileSampleInfo, *mut CpuProfileSampleInfo, *mut *mut CpuProfileSampleInfo>;

#[cfg(feature = "v8")]
pub type DequeIteratorDeoptimizationLiteral =
    __deque_iterator<DeoptimizationLiteral, *const DeoptimizationLiteral, *const *const DeoptimizationLiteral>;

#[cfg(feature = "v8")]
pub type DequeIteratorDeoptimizationLiteralRef =
    __deque_iterator<DeoptimizationLiteral, *mut DeoptimizationLiteral, *mut *mut DeoptimizationLiteral>;

#[cfg(feature = "v8")]
pub type DequeIteratorSourceTextModule = __deque_iterator<
    Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
    *mut Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
    *mut *mut Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorTrustedObject =
    __deque_iterator<Handle<TrustedObject>, *mut Handle<TrustedObject>, *mut *mut Handle<TrustedObject>>;

#[cfg(feature = "v8")]
pub type DequeIteratorHeapEntry = __deque_iterator<HeapEntry, *const HeapEntry, *const *const HeapEntry>;

#[cfg(feature = "v8")]
pub type DequeIteratorHeapEntryRef = __deque_iterator<HeapEntry, *mut HeapEntry, *mut *mut HeapEntry>;

#[cfg(feature = "unittests")]
pub type DequeIteratorHeapGraphEdge =
    __deque_iterator<HeapGraphEdge, *const HeapGraphEdge, *const *const HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type DequeIteratorHeapGraphEdgeRef = __deque_iterator<HeapGraphEdge, *mut HeapGraphEdge, *mut *mut HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type DequeIteratorCompressedEntry =
    __deque_iterator<CompressedEntry, *mut CompressedEntry, *mut *mut CompressedEntry>;

#[cfg(feature = "v8")]
pub type DequeIteratorTurbofanCompilationJobPtrRef = __deque_iterator<
    *mut TurbofanCompilationJob,
    *mut *mut TurbofanCompilationJob,
    *mut *mut *mut TurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorTurbofanCompilationJobPtr = __deque_iterator<
    *mut TurbofanCompilationJob,
    *const *mut TurbofanCompilationJob,
    *const *const *mut TurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorBasicBlock = __deque_iterator<*mut BasicBlock, *mut *mut BasicBlock, *mut *mut *mut BasicBlock>;

#[cfg(feature = "v8")]
pub type DequeIteratorLoopStackEntry = __deque_iterator<LoopStackEntry, *mut LoopStackEntry, *mut *mut LoopStackEntry>;

#[cfg(feature = "v8")]
pub type DequeIteratorExceptionHandler =
    __deque_iterator<ExceptionHandler, *mut ExceptionHandler, *mut *mut ExceptionHandler>;

#[cfg(feature = "v8")]
pub type DequeIteratorIteratorsStates =
    __deque_iterator<IteratorsStates, *mut IteratorsStates, *mut *mut IteratorsStates>;

#[cfg(feature = "v8")]
pub type DequeIteratorDFSStackEntry = __deque_iterator<DFSStackEntry, *mut DFSStackEntry, *mut *mut DFSStackEntry>;

#[cfg(feature = "v8")]
pub type DequeIteratorDeoptimizationExit =
    __deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit>;

#[cfg(feature = "v8")]
pub type DequeIteratorNodeState = __deque_iterator<
    EffectGraphReducerNodeState,
    *mut EffectGraphReducerNodeState,
    *mut *mut EffectGraphReducerNodeState,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorFrameStateDescriptor =
    __deque_iterator<*mut FrameStateDescriptor, *mut *mut FrameStateDescriptor, *mut *mut *mut FrameStateDescriptor>;

#[cfg(feature = "v8")]
pub type DequeIteratorNodeState_2 =
    __deque_iterator<GraphReducerNodeState, *mut GraphReducerNodeState, *mut *mut GraphReducerNodeState>;

#[cfg(feature = "unittests")]
pub type DequeIteratorInstruction =
    __deque_iterator<*mut Instruction, *mut *mut Instruction, *mut *mut *mut Instruction>;

#[cfg(feature = "v8")]
pub type DequeIteratorNode = __deque_iterator<*mut Node, *mut *mut Node, *mut *mut *mut Node>;

#[cfg(feature = "v8")]
pub type DequeIteratorNodeState_3 = __deque_iterator<
    RepresentationSelectorNodeState,
    *mut RepresentationSelectorNodeState,
    *mut *mut RepresentationSelectorNodeState,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorRpoNumber = __deque_iterator<RpoNumber, *mut RpoNumber, *mut *mut RpoNumber>;

#[cfg(feature = "v8")]
pub type DequeIteratorOpIndexRef = __deque_iterator<OpIndex, *mut OpIndex, *mut *mut OpIndex>;

#[cfg(feature = "unittests")]
pub type DequeIteratorSnapshotData = __deque_iterator<
    SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_2 = __deque_iterator<
    SnapshotTableSnapshotData<bool>,
    *mut SnapshotTableSnapshotData<bool>,
    *mut *mut SnapshotTableSnapshotData<bool>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_3 = __deque_iterator<
    SnapshotTableSnapshotData<*const ValueNode>,
    *mut SnapshotTableSnapshotData<*const ValueNode>,
    *mut *mut SnapshotTableSnapshotData<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorSnapshotData_4 = __deque_iterator<
    SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorSnapshotData_5 = __deque_iterator<
    SnapshotTableSnapshotData<i32>,
    *mut SnapshotTableSnapshotData<i32>,
    *mut *mut SnapshotTableSnapshotData<i32>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_6 = __deque_iterator<
    SnapshotTableSnapshotData<MapMaskAndOr>,
    *mut SnapshotTableSnapshotData<MapMaskAndOr>,
    *mut *mut SnapshotTableSnapshotData<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_7 = __deque_iterator<
    SnapshotTableSnapshotData<OpIndex, KeyData>,
    *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_8 = __deque_iterator<
    SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_9 = __deque_iterator<
    SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_10 = __deque_iterator<
    SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_11 = __deque_iterator<
    SnapshotTableSnapshotData<Type>,
    *mut SnapshotTableSnapshotData<Type>,
    *mut *mut SnapshotTableSnapshotData<Type>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_12 = __deque_iterator<
    SnapshotTableSnapshotData<*mut ValueNode>,
    *mut SnapshotTableSnapshotData<*mut ValueNode>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_13 = __deque_iterator<
    SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_14 = __deque_iterator<
    SnapshotTableSnapshotData<ValueType>,
    *mut SnapshotTableSnapshotData<ValueType>,
    *mut *mut SnapshotTableSnapshotData<ValueType>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorBoolSnapshotTableEntryRefKeyData = __deque_iterator<
    SnapshotTableEntry<bool, TestBodyKeyData>,
    *mut SnapshotTableEntry<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableEntry<bool, TestBodyKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorBoolSnapshotTableEntryRefNoKeyData = __deque_iterator<
    SnapshotTableEntryNoKeyData<bool>,
    *mut SnapshotTableEntryNoKeyData<bool>,
    *mut *mut SnapshotTableEntryNoKeyData<bool>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueNodeNoKeyData = __deque_iterator<
    SnapshotTableEntryNoKeyData<*const ValueNode>,
    *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
    *mut *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorI32SnapshotTableEntryRefTestBodyData = __deque_iterator<
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorI32SnapshotTableEntryRefNoKeyData = __deque_iterator<
    SnapshotTableEntryNoKeyData<i32>,
    *mut SnapshotTableEntryNoKeyData<i32>,
    *mut *mut SnapshotTableEntryNoKeyData<i32>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorMapMaskAndOr = __deque_iterator<
    SnapshotTableEntryNoKeyData<MapMaskAndOr>,
    *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>,
    *mut *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorOpIndexSnapshotTableEntryRefKeyData = __deque_iterator<
    SnapshotTableEntry<OpIndex, KeyData>,
    *mut SnapshotTableEntry<OpIndex, KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorOpIndexSnapshotTableEntryRefVariableData = __deque_iterator<
    SnapshotTableEntry<OpIndex, VariableData>,
    *mut SnapshotTableEntry<OpIndex, VariableData>,
    *mut *mut SnapshotTableEntry<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorOpIndexSnapshotTableEntryRefKeyData_2 = __deque_iterator<
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorStoreObservability = __deque_iterator<
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorType = __deque_iterator<
    SnapshotTableEntryNoKeyData<Type>,
    *mut SnapshotTableEntryNoKeyData<Type>,
    *mut *mut SnapshotTableEntryNoKeyData<Type>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueNodeNoKeyData_2 = __deque_iterator<
    SnapshotTableEntryNoKeyData<*mut ValueNode>,
    *mut SnapshotTableEntryNoKeyData<*mut ValueNode>,
    *mut *mut SnapshotTableEntryNoKeyData<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueNodeObjectField = __deque_iterator<
    SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueType = __deque_iterator<
    SnapshotTableEntryNoKeyData<ValueType>,
    *mut SnapshotTableEntryNoKeyData<ValueType>,
    *mut *mut SnapshotTableEntryNoKeyData<ValueType>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorRegisterInfo =
    __deque_iterator<*mut RegisterInfo, *mut *mut RegisterInfo, *mut *mut *mut RegisterInfo>;

#[cfg(feature = "v8")]
pub type DequeIteratorLoopEffects =
    __deque_iterator<*mut LoopEffects, *mut *mut LoopEffects, *mut *mut *mut LoopEffects>;

#[cfg(feature = "v8")]
pub type DequeIteratorHandlerTableEntry =
    __deque_iterator<HandlerTableEntry, *mut HandlerTableEntry, *mut *mut HandlerTableEntry>;

#[cfg(feature = "torque_base")]
pub type DequeIteratorBlock = __deque_iterator<*mut Block, *mut *mut Block, *mut *mut *mut Block>;

#[cfg(feature = "v8")]
pub type DequeIteratorState = __deque_iterator<State, *mut State, *mut *mut State>;

#[cfg(feature = "v8")]
pub type DequeIteratorCachedScript = __deque_iterator<CachedScript, *mut CachedScript, *mut *mut CachedScript>;

impl<_ValueType: Copy> __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType> {
    #[inline]
    pub unsafe fn new(__it: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>) -> Self {
        Self { __m_iter: __it.__m_iter, __ptr: __it.__ptr, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn inc_2<const N: isize>(this: *mut Self) -> *mut Self {
        (*this).__ptr = (*this).__ptr.add(1);
        if rt::ptr_diff((*this).__ptr, *(*this).__m_iter) == N {
            (*this).__m_iter = (*this).__m_iter.add(1);
            (*this).__ptr = *(*this).__m_iter;
        }
        this
    }
}

impl<_ValueType: Copy, _Pointer: Copy, _MapPointer: Copy> __deque_iterator<_ValueType, _Pointer, _MapPointer> {
    #[inline]
    pub unsafe fn deref(self) -> _Pointer { self.__ptr }

    #[inline]
    pub unsafe fn arrow(self) -> _Pointer { self.__ptr }

    #[inline]
    pub unsafe fn with_m(__m: *const *mut _ValueType, __p: _Pointer) -> Self {
        Self { __m_iter: __m, __ptr: __p, _of: std::marker::PhantomData }
    }
}

impl<_ValueType: Copy> __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType> {
    #[inline]
    pub unsafe fn inc<const N: isize>(this: *mut Self) -> *mut Self {
        (*this).__ptr = (*this).__ptr.add(1);
        if rt::ptr_diff((*this).__ptr, *(*this).__m_iter) == N {
            (*this).__m_iter = (*this).__m_iter.add(1);
            (*this).__ptr = *(*this).__m_iter;
        }
        this
    }

    #[inline]
    pub unsafe fn dec<const N: usize>(this: *mut Self) -> *mut Self {
        if (*this).__ptr == *(*this).__m_iter {
            (*this).__m_iter = (*this).__m_iter.sub(1);
            (*this).__ptr = (*(*this).__m_iter).add(N);
        }
        (*this).__ptr = (*this).__ptr.sub(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign<const N: isize>(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr, *(*this).__m_iter));
            // (__n < 0)
            if __n > 0 {
                (*this).__m_iter = (*this).__m_iter.offset(__n / N);
                (*this).__ptr = (*(*this).__m_iter).offset(__n % N);
            } else {
                let z: isize = (N - 1).wrapping_sub(__n);
                (*this).__m_iter = (*this).__m_iter.offset((z / N).wrapping_neg());
                (*this).__ptr = (*(*this).__m_iter).offset(N - 1 - z % N);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn add<const N: isize>(self, __n: isize) -> Self {
        let mut t = self;
        Self::add_assign::<N>(&raw mut t, __n);
        t
    }
}

#[cfg(feature = "v8")]
impl<_Pointer: Copy, _MapPointer: Copy>
    __deque_iterator<pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>, _Pointer, _MapPointer>
{
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        Self: Inc<32>,
    {
        let tmp = *this;
        <Self as Inc<32>>::inc(this);
        tmp
    }
}

impl<T: Copy> __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> {
    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::add_assign::<64>(this, __n.wrapping_neg())
    }

    #[inline]
    pub unsafe fn sub(self, __n: isize) -> Self {
        let mut t = self;
        Self::sub_assign(&raw mut t, __n);
        t
    }

    #[inline]
    pub unsafe fn index(self, __n: isize) -> *mut *mut T { self.add::<64>(__n).deref() }
}

#[inline]
pub unsafe fn sub<_ValueType: Copy, const N: isize>(
    __x: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
    __y: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
) -> isize {
    if !eq::<_ValueType>(__x, __y) {
        return rt::ptr_diff(__x.__m_iter, __y.__m_iter)
            .wrapping_mul(N)
            .wrapping_add(rt::ptr_diff(__x.__ptr, *__x.__m_iter))
            .wrapping_sub(rt::ptr_diff(__y.__ptr, *__y.__m_iter));
    }
    0
}

#[inline]
pub unsafe fn sub_2<_ValueType: Copy, const N: isize>(
    __x: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
    __y: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
) -> isize {
    if !eq_2::<_ValueType>(__x, __y) {
        return rt::ptr_diff(__x.__m_iter, __y.__m_iter)
            .wrapping_mul(N)
            .wrapping_add(rt::ptr_diff(__x.__ptr, *__x.__m_iter))
            .wrapping_sub(rt::ptr_diff(__y.__ptr, *__y.__m_iter));
    }
    0
}

#[inline]
pub unsafe fn eq<_ValueType: Copy>(
    __x: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
    __y: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn eq_2<_ValueType: Copy>(
    __x: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
    __y: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn cmp<T: Copy>(
    __x: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __y: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
) -> strong_ordering {
    if __x.__m_iter < __y.__m_iter {
        return strong_ordering::LESS;
    }
    if __x.__m_iter == __y.__m_iter {
        return if __x.__ptr < __y.__ptr {
            strong_ordering::LESS
        } else if __x.__ptr > __y.__ptr {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        };
    }
    strong_ordering::GREATER
}

pub trait Inc<const N: isize>: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

impl<_ValueType: Copy, const N: isize> Inc<N> for __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __deque_iterator::<_ValueType, *mut _ValueType, *mut *mut _ValueType>::inc::<N>(this)
    }
}

impl<_ValueType: Copy, const N: isize> Inc<N>
    for __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __deque_iterator::<_ValueType, *const _ValueType, *const *const _ValueType>::inc_2::<N>(this)
    }
}

impl<_ValueType: Copy, const N: isize> AddAssign<N>
    for __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>
{
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __deque_iterator::<_ValueType, *mut _ValueType, *mut *mut _ValueType>::add_assign::<N>(this, __n)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __segmented_iterator_traits<_Iterator> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Iterator>,
}

impl<T: Copy> __segmented_iterator_traits<__deque_iterator<T, *mut T, *mut *mut T>> {
    #[inline]
    pub unsafe fn __segment(__iter: __deque_iterator<T, *mut T, *mut *mut T>) -> *const *mut T { __iter.__m_iter }

    #[inline]
    pub unsafe fn __local(__iter: __deque_iterator<T, *mut T, *mut *mut T>) -> *mut T { __iter.__ptr }

    #[inline]
    pub unsafe fn __begin(__iter: *const *mut T) -> *mut T { *__iter }

    #[inline]
    pub unsafe fn __end<const N: usize>(__iter: *const *mut T) -> *mut T { (*__iter).add(N) }

    #[inline]
    pub unsafe fn __compose<const N: usize>(
        mut __segment: *const *mut T,
        __local: *mut T,
    ) -> __deque_iterator<T, *mut T, *mut *mut T> {
        if !__segment.is_null() && __local == Self::__end::<N>(__segment) {
            __segment = __segment.add(1);
            return __deque_iterator::with_m(__segment, *__segment);
        }
        __deque_iterator::with_m(__segment, __local)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque<_Tp> {
    pub __map: SplitBufferPtrAllocator<*mut _Tp>,
    pub __start: usize,
    pub __size: usize,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DequeRecyclingZoneAllocator<_Tp> {
    pub __map: SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
    pub __start: usize,
    pub __size: usize,
    pub __alloc: RecyclingZoneAllocator<_Tp>,
}

#[cfg(feature = "v8")]
pub type DequePendingAssessment = DequeRecyclingZoneAllocator<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type DequeI32PairAllocator = deque<pair<i32, V8StackTraceId>>;

pub type DequeUsize = deque<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type DequeDefaultForegroundTaskRunnerNestability =
    deque<pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>>;

#[cfg(feature = "unittests")]
pub type DequeSnapshotData = DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type DequeSnapshotData_2 =
    DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type DequeSnapshotData_3 = DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type DequeSnapshotData_4 = DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type DequeSnapshotData_5 =
    DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type DequeSnapshotData_6 =
    DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type DequeSnapshotData_7 = DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type DequeBool = DequeRecyclingZoneAllocator<SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type DequeI32SnapshotTableEntryRecyclingZoneAllocator =
    DequeRecyclingZoneAllocator<SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type DequeOpIndexKeyData = DequeRecyclingZoneAllocator<SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type DequeOpIndexVariableData = DequeRecyclingZoneAllocator<SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type DequeOpIndexKeyData_2 =
    DequeRecyclingZoneAllocator<SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type DequeStoreObservability =
    DequeRecyclingZoneAllocator<SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type DequeValueNode = DequeRecyclingZoneAllocator<SnapshotTableEntry<*mut ValueNode, ObjectField>>;

impl<_Tp: Copy> deque<_Tp> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self { Self { __map: SplitBufferPtrAllocator::<*mut _Tp>::new(), __start: 0, __size: 0 } }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        Self::clear_2::<N, M>(this);
        let mut i = __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferPtrAllocator::<*mut _Tp>::destroy(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn destroy_2<const N: usize, const M: isize>(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear::<N, M>(this);
        let mut i = __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferPtrAllocator::<*mut _Tp>::destroy(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn destroy_3<const N: usize>(this: *mut Self)
    where
        Self: Clear,
    {
        <Self as Clear>::clear(this);
        let mut i: *mut *mut _Tp = __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base);
        let e: *mut *mut _Tp = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate_allocator_ref(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferPtrAllocator::<*mut _Tp>::destroy_2(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator<_Tp> { &raw mut (*this).__map as *mut allocator<_Tp> }

    // iterators:

    #[inline]
    pub unsafe fn begin<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let mp = __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base).add((*this).__start / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start % N)
            },
        )
    }

    #[inline]
    pub unsafe fn begin_const<const N: usize>(
        this: *const Self,
    ) -> __deque_iterator<_Tp, *const _Tp, *const *const _Tp> {
        let mp = __split_buffer_pointer_layout::<*mut _Tp>::begin_const(&raw const (*this).__map.base)
            .add((*this).__start / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base).add(p / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end_2<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p: usize = Self::size(this).wrapping_add((*this).__start);
        let mp: *mut *mut _Tp =
            __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base).add(p / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end_const<const N: usize>(this: *const Self) -> __deque_iterator<_Tp, *const _Tp, *const *const _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = __split_buffer_pointer_layout::<*mut _Tp>::begin_const(&raw const (*this).__map.base).add(p / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    /// capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }

    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(this: *const Self) -> usize {
        if __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base)
                .wrapping_mul(N)
                .wrapping_sub(1)
        }
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__front_spare(this) / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(this: *const Self) -> usize {
        Self::__capacity::<N>(this).wrapping_sub((*this).__start.wrapping_add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__back_spare::<N>(this) / N }

    #[inline]
    pub unsafe fn __maybe_remove_front_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<N>(this) != 0) {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *SplitBufferPtrAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferPtrAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            (*this).__start = (*this).__start.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<N>(this) != 0) {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *__split_buffer_pointer_layout::<*mut _Tp>::back(&raw mut (*this).__map.base),
                N,
            );
            SplitBufferPtrAllocator::<*mut _Tp>::pop_back(&raw mut (*this).__map);
            return true;
        }
        false
    }

    /// element access:
    #[inline]
    pub unsafe fn index<const N: usize>(this: *mut Self, __i: usize) -> *mut _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base).add(p / N)).add(p % N)
    }

    #[inline]
    pub unsafe fn index_const<const N: usize>(this: *const Self, __i: usize) -> *const _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin_const(&raw const (*this).__map.base).add(p / N)).add(p % N)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base).add((*this).__start / N))
            .add((*this).__start % N)
    }

    #[inline]
    pub unsafe fn back<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base).add(p / N)).add(p % N)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *a,
            Self::end::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *a,
            Self::end::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_move_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        _Tp: New<*mut _Tp, false, (), (), (), false>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_allocator_ref_6::<_Tp, *mut _Tp, false>(
            *a,
            Self::end::<N>(this).deref(),
            __v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_move_move_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_ref_5::<allocator<_Tp>, _Tp>(
            *a,
            Self::end::<N>(this).deref(),
            __v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn emplace_back<const N: usize>(this: *mut Self) -> *mut _Tp
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: Construct_3<allocator<_Tp>, _Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        <allocator_traits<allocator<_Tp>> as Construct_3<allocator<_Tp>, _Tp>>::construct(
            *a,
            Self::end::<N>(this).deref(),
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::dec::<N>(&mut Self::end::<N>(this))).deref()
    }

    /// Create back capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    #[cfg(feature = "v8")]
    pub unsafe fn __add_back_capacity<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferPtrAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
            SplitBufferPtrAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            SplitBufferPtrAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
        } else if __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base)
            < __split_buffer_pointer_layout::<*mut _Tp>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout::<*mut _Tp>::__back_spare(&raw const (*this).__map.base) != 0 {
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                );
            } else {
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferPtrAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::object!(
                buf = SplitBufferPtrAllocator::<*mut _Tp>::construct(
                    2usize
                        .wrapping_mul(__split_buffer_pointer_layout::<*mut _Tp>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(1),
                    __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base),
                    *__split_buffer_pointer_layout::<*mut _Tp>::__get_allocator(&raw mut (*this).__map.base)
                )
            );
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::with_p_move(
                    allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                    __allocator_destructor::<allocator<_Tp>>::new(a, N)
                )
            );
            SplitBufferPtrAllocator::<*mut _Tp>::emplace_back(
                buf,
                &mut unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::get(&raw const hold),
            );
            unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base) {
                i = i.sub(1);
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_front(buf, i);
            }
            SplitBufferPtrAllocator::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map, buf);
        }
    }

    pub unsafe fn __add_back_capacity_2<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a: *mut allocator<_Tp> = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferPtrAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
            SplitBufferPtrAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            SplitBufferPtrAllocator::<*mut _Tp>::emplace_back_2(&raw mut (*this).__map, &raw mut pt);
        } else if __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base)
            < __split_buffer_pointer_layout::<*mut _Tp>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout::<*mut _Tp>::__back_spare(&raw const (*this).__map.base) != 0 {
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_back_2(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate_allocator_ref_2(a, N),
                );
            } else {
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_front_2(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate_allocator_ref_2(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferPtrAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_back_2(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::local!(buf, SplitBufferPtrAllocator<*mut _Tp>);
            SplitBufferPtrAllocator::<*mut _Tp>::construct_2(
                buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut _Tp>::capacity(&raw const (*this).__map.base))
                    .max(1),
                __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base),
                *__split_buffer_pointer_layout::<*mut _Tp>::__get_allocator(&raw mut (*this).__map.base),
            );
            let _buf = rt::guard(buf);
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::with_p_move(
                    allocator_traits::<allocator<_Tp>>::allocate_allocator_ref_2(a, N),
                    __allocator_destructor::<allocator<_Tp>>::new(a, N)
                )
            );
            SplitBufferPtrAllocator::<*mut _Tp>::emplace_back_2(
                buf,
                &mut unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::get(&raw const hold),
            );
            unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i: *mut *mut _Tp = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base) {
                i = i.sub(1);
                SplitBufferPtrAllocator::<*mut _Tp>::emplace_front_2(buf, i);
            }
            SplitBufferPtrAllocator::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map, buf);
        }
    }

    pub unsafe fn pop_front<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    pub unsafe fn pop_front_2<const N: usize>(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), (), 0>(
            *a,
            (*__split_buffer_pointer_layout::<*mut _Tp>::begin(&raw mut (*this).__map.base).add((*this).__start / N))
                .add((*this).__start % N),
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    pub unsafe fn pop_back<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<N>(this, true);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __c: *mut Self) {
        SplitBufferPtrAllocator::<*mut _Tp>::swap(&raw mut (*this).__map, &raw mut (*__c).__map);
        swap_ref::<usize>(&raw mut (*this).__start, &raw mut (*__c).__start);
        swap_ref::<usize>(Self::__size(this), Self::__size(__c));
    }

    #[inline]
    pub unsafe fn clear_2<const N: usize, const M: isize>(this: *mut Self) {
        let a = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                a,
                *SplitBufferPtrAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferPtrAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (M / 2) as usize;
            }
            2 => {
                (*this).__start = N;
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        let a = Self::__alloc(this);
        let mut i = Self::begin::<N>(this);
        let e = Self::end::<N>(this);
        while !eq::<_Tp>(i, e) {
            allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), (), 0>(*a, i.deref());
            __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::inc::<M>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                a,
                *SplitBufferPtrAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferPtrAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (M / 2) as usize;
            }
            2 => {
                (*this).__start = N;
            }
            _ => {}
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> DequeRecyclingZoneAllocator<_Tp> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        Self::clear::<N, M>(this);
        let mut i = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin(&raw mut (*this).__map.base);
        let e = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::destroy(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: RecyclingZoneAllocator<_Tp>) {
        (*this).__map = SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::new(
            RecyclingZoneAllocator::<*mut _Tp>::from_recycling_zone_allocator::<_Tp>(__a),
        );
        (*this).__start = 0;
        (*this).__size = 0;
        (*this).__alloc = __a;
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator<_Tp> { &raw mut (*this).__alloc }

    #[inline]
    pub unsafe fn begin<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin(&raw mut (*this).__map.base)
            .add((*this).__start / N);
        __deque_iterator::with_m(
            mp,
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin(&raw mut (*this).__map.base)
            .add(p / N);
        __deque_iterator::with_m(
            mp,
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }

    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(this: *const Self) -> usize {
        if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base) == 0 {
            0
        } else {
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base)
                .wrapping_mul(N)
                .wrapping_sub(1)
        }
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__front_spare(this) / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(this: *const Self) -> usize {
        Self::__capacity::<N>(this).wrapping_sub((*this).__start.wrapping_add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__back_spare::<N>(this) / N }

    #[inline]
    pub unsafe fn __maybe_remove_front_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<N>(this) != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            (*this).__start = (*this).__start.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<N>(this) != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::back(&raw mut (*this).__map.base),
                N,
            );
            SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::pop_back(&raw mut (*this).__map);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __c: *mut Self) {
        (*this).__map = SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::new_move(&raw mut (*__c).__map);
        (*this).__start = (*__c).__start;
        (*this).__size = (*__c).__size;
        (*this).__alloc = (*__c).__alloc;
        (*__c).__start = 0;
        *Self::__size(__c) = 0;
    }

    #[inline]
    pub unsafe fn index<const N: usize>(this: *mut Self, __i: usize) -> *mut _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin(&raw mut (*this).__map.base).add(p / N))
            .add(p % N)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin(&raw mut (*this).__map.base)
            .add((*this).__start / N))
        .add((*this).__start % N)
    }

    #[inline]
    pub unsafe fn back<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin(&raw mut (*this).__map.base).add(p / N))
            .add(p % N)
    }

    pub unsafe fn push_back<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_3::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_3::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back_move_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_5::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end::<N>(this).deref(),
            __v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn emplace_back_snapshot_table_entry<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_3::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end::<N>(this).deref(),
            *__args,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::dec::<N>(&mut Self::end::<N>(this))).deref()
    }

    pub unsafe fn emplace_back_snapshot_table_entry_2<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_5::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end::<N>(this).deref(),
            __args,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::dec::<N>(&mut Self::end::<N>(this))).deref()
    }

    pub unsafe fn __add_back_capacity<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
            SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
        } else if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base)
            < SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::__back_spare(
                &raw const (*this).__map.base,
            ) != 0
            {
                SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                );
            } else {
                SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
                SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
                SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::object!(
                buf = SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::construct(
                    2usize
                        .wrapping_mul(SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(1),
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base),
                    *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::__get_allocator(
                        &raw mut (*this).__map.base
                    )
                )
            );
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::with_p_move(
                    allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                    __allocator_destructor::<RecyclingZoneAllocator<_Tp>>::new(a, N)
                )
            );
            SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::emplace_back(
                buf,
                &mut unique_ptr_2::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::get(
                    &raw const hold,
                ),
            );
            unique_ptr_2::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::end(&raw mut (*this).__map.base);
            while i != SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin(&raw mut (*this).__map.base)
            {
                i = i.sub(1);
                SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::emplace_front(buf, i);
            }
            SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map, buf);
        }
    }

    pub unsafe fn pop_front<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    pub unsafe fn pop_back<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<N>(this, true);
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(this: *mut Self) {
        let a = Self::__alloc(this);
        *Self::__size(this) = 0;
        while SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(
                a,
                *SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferPtrRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
        }
        match SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (M / 2) as usize;
            }
            2 => {
                (*this).__start = N;
            }
            _ => {}
        }
    }
}

impl<_Tp: Copy, const N: usize, const M: isize> Destroy<(), (), (), N, M, 0> for deque<_Tp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { deque::<_Tp>::destroy::<N, M>(this) }
}

impl<_Tp: Copy> Size for deque<_Tp> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { deque::<_Tp>::size(this) }
}

#[cfg(feature = "v8")]
impl NewMove for deque<PairStringTagged> {
    #[inline(always)]
    unsafe fn new_move(__c: *mut Self) -> Self { deque::<PairStringTagged>::new_move(__c) }
}

impl<_Tp: Copy, const N: usize> Back<_Tp, N> for deque<_Tp> {
    #[inline(always)]
    unsafe fn back(this: *mut Self) -> *mut _Tp { deque::<_Tp>::back::<N>(this) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, const N: usize> PushBack<*mut _Tp, N> for deque<_Tp>
where
    SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
    SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
    unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __v: *mut _Tp) { deque::<_Tp>::push_back_move_move_2::<N>(this, __v) }
}

impl DequeUsize {
    #[cfg(feature = "v8")]
    pub unsafe fn emplace_back_2<T: Copy, _Args0: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut usize,
    ) -> *mut pair<usize, usize>
    where
        *mut pair<usize, usize>: ConstructAt<T, usize, _Args0, *mut usize>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<32>(this) == 0 {
            Self::__add_back_capacity::<32>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<AllocatorUsizePairUsize>::construct::<
            AllocatorUsizePairUsize,
            pair<usize, usize>,
            T,
            usize,
            _Args0,
            *mut usize,
        >(*a, Self::end::<32>(this).deref(), *__args, *__args_2);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorUsizePairRef::dec::<32>(&mut Self::end::<32>(this))).deref()
    }
}

#[cfg(feature = "v8")]
impl deque<HeapGraphEdge> {
    pub unsafe fn emplace_back_heap_graph_edge_type<T: Copy>(
        this: *mut Self,
        __args: *mut HeapGraphEdgeType,
        __args_2: *mut T,
        __args_3: *mut *mut HeapEntry,
        __args_4: *mut *mut HeapEntry,
    ) -> *mut HeapGraphEdge
    where
        *mut HeapGraphEdge: ConstructAt_7<HeapGraphEdgeType, T, *mut HeapEntry, *mut HeapEntry, (), 0>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<HeapGraphEdge>>::construct_0_allocator_ref::<
            HeapGraphEdgeType,
            T,
            *mut HeapEntry,
            *mut HeapEntry,
            *mut HeapGraphEdgeType,
            *mut T,
            *mut HeapEntry,
            *mut *mut HeapEntry,
        >(*a, Self::end::<21>(this).deref(), *__args, *__args_2, *__args_3, *__args_4);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorHeapGraphEdgeRef::dec::<21>(&mut Self::end::<21>(this))).deref()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>> {
    pub unsafe fn emplace_back(
        this: *mut Self,
        __args: *mut *mut SnapshotTableSnapshotData<T, U>,
        __args_2: *mut usize,
    ) -> *mut SnapshotTableSnapshotData<T, U>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<T, U>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<T, U>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<T, U>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<T, U>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>>,
            SnapshotTableSnapshotData<T, U>,
        >: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<16>(this) == 0 {
            Self::__add_back_capacity::<16>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>>::construct_ptr_ref::<
            *mut RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>,
            SnapshotTableSnapshotData<T, U>,
            *mut SnapshotTableSnapshotData<T, U>,
            usize,
        >(a, Self::end::<16>(this).deref(), *__args, *__args_2);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<
            SnapshotTableSnapshotData<T, U>,
            *mut SnapshotTableSnapshotData<T, U>,
            *mut *mut SnapshotTableSnapshotData<T, U>,
        >::dec::<16>(&mut Self::end::<16>(this)))
        .deref()
    }
}

pub trait Clear: Sized {
    unsafe fn clear(this: *mut Self);
}

#[cfg(feature = "torque_base")]
impl Clear for deque<basic_string<i8>> {
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { deque::<basic_string<i8>>::clear_string(this) }
}

#[cfg(feature = "torque_base")]
impl Clear for deque<*mut Block> {
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { deque::<*mut Block>::clear_block(this) }
}

#[inline]
pub unsafe fn swap<T: Copy>(
    __x: *mut deque<unique_ptr<T, default_delete<T>>>,
    __y: *mut deque<unique_ptr<T, default_delete<T>>>,
) {
    deque::<unique_ptr<T, default_delete<T>>>::swap(__x, __y);
}
