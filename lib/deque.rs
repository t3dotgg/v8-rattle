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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_destructor::__allocator_destructor;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_b539b,
    unique_ptr_IdleTask,
};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_1b0b7, __Cr___split_buffer_pointer_layout_dd893, __split_buffer__ConstructTransaction,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::string::string;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::vector_ArgSpec;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncContext;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_Info;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::AllocationProfile_Node;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_DelayedEventBase, unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage,
};
#[cfg(feature = "v8")]
use crate::lib::__split_buffer::{__Cr___split_buffer_f8d29, __Cr___split_buffer_pointer_layout_422cf};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{__Cr_pair_fn_void_ptr_77475, pair_Tagged_String__i32};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::vector_DeserializationUnit;
#[cfg(feature = "v8")]
use crate::lib::regex::__state_i8;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_console::Formatter_State;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_0c7b9, turboshaft_SnapshotTableEntry_13633,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
#[cfg(feature = "v8")]
use crate::src::objects::module::Module_InState_SourceTextModule_5_6;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::CpuProfile_SampleInfo;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator<_ValueType, _Pointer, _MapPointer> {
    pub __m_iter_: *const *mut _ValueType,
    pub __ptr_: _Pointer,
    pub _of: std::marker::PhantomData<_MapPointer>,
}

#[cfg(feature = "v8")]
pub type __deque_iterator_State_State_ptr_e94e =
    __deque_iterator<Formatter_State, *mut Formatter_State, *mut *mut Formatter_State>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_FuzzTest_8b07 = __deque_iterator<FuzzTest, *mut FuzzTest, *mut *mut FuzzTest>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_Input_Input_ptr_e4fd =
    __deque_iterator<FuzzTestFuzzerImpl_Input, *mut FuzzTestFuzzerImpl_Input, *mut *mut FuzzTestFuzzerImpl_Input>;

pub type __deque_iterator_i32_i32_ptr_4e4a = __deque_iterator<i32, *mut i32, *mut *mut i32>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_State_ptr_231e =
    __deque_iterator<*mut DFA_State, *mut *mut DFA_State, *mut *mut *mut DFA_State>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_Thread_b3fa = __deque_iterator<NFA_Thread, *mut NFA_Thread, *mut *mut NFA_Thread>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_WalkState_bool_74e8 =
    __deque_iterator<WalkState<bool>, *mut WalkState<bool>, *mut *mut WalkState<bool>>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_WalkState_i32_20d0 =
    __deque_iterator<WalkState<i32>, *mut WalkState<i32>, *mut *mut WalkState<i32>>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_WalkState_Frag_bb85 =
    __deque_iterator<WalkState<Frag>, *mut WalkState<Frag>, *mut *mut WalkState<Frag>>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_07c5 = __deque_iterator<
    WalkState<*mut Prefilter_Info>,
    *mut WalkState<*mut Prefilter_Info>,
    *mut *mut WalkState<*mut Prefilter_Info>,
>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_12c9 =
    __deque_iterator<WalkState<*mut Regexp>, *mut WalkState<*mut Regexp>, *mut *mut WalkState<*mut Regexp>>;

#[cfg(feature = "redline")]
pub type __deque_iterator_Binding_76a0 = __deque_iterator<Binding, *mut Binding, *mut *mut Binding>;

#[cfg(feature = "redline")]
pub type __deque_iterator_Scope_Scope_ptr_326b = __deque_iterator<Scope, *mut Scope, *mut *mut Scope>;

#[cfg(feature = "v8")]
pub type __deque_iterator___state_i8_f415 = __deque_iterator<__state_i8, *mut __state_i8, *mut *mut __state_i8>;

#[cfg(feature = "v8")]
pub type __deque_iterator_ed4f = __deque_iterator<
    pair<*const PendingAssessment, i32>,
    *mut pair<*const PendingAssessment, i32>,
    *mut *mut pair<*const PendingAssessment, i32>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_437e = __deque_iterator<
    pair<i32, V8StackTraceId>,
    *const pair<i32, V8StackTraceId>,
    *const *const pair<i32, V8StackTraceId>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_7987 =
    __deque_iterator<pair<i32, V8StackTraceId>, *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

pub type __deque_iterator_pair_usize_usize_b982 =
    __deque_iterator<pair<usize, usize>, *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __deque_iterator_d6ff =
    __deque_iterator<pair_Tagged_String__i32, *mut pair_Tagged_String__i32, *mut *mut pair_Tagged_String__i32>;

#[cfg(feature = "v8")]
pub type __deque_iterator_eb47 = __deque_iterator<
    pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *const pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *const *const pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_fe89 = __deque_iterator<
    pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    *mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_pair_fn_void_ptr_705c = __deque_iterator<
    __Cr_pair_fn_void_ptr_77475,
    *mut __Cr_pair_fn_void_ptr_77475,
    *mut *mut __Cr_pair_fn_void_ptr_77475,
>;

pub type __deque_iterator_string_8526 = __deque_iterator<string, *mut string, *mut *mut string>;

pub type __deque_iterator_172a =
    __deque_iterator<unique_ptr_IdleTask, *mut unique_ptr_IdleTask, *mut *mut unique_ptr_IdleTask>;

pub type __deque_iterator_unique_ptr_Task_9da9 =
    __deque_iterator<__Cr_unique_ptr_Task_abff1, *mut __Cr_unique_ptr_Task_abff1, *mut *mut __Cr_unique_ptr_Task_abff1>;

#[cfg(feature = "v8")]
pub type __deque_iterator_09fb = __deque_iterator<
    unique_ptr_TurbofanCompilationJob,
    *mut unique_ptr_TurbofanCompilationJob,
    *mut *mut unique_ptr_TurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_2c75 = __deque_iterator<
    unique_ptr_DelayedEventBase,
    *mut unique_ptr_DelayedEventBase,
    *mut *mut unique_ptr_DelayedEventBase,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_3129 = __deque_iterator<
    unique_ptr_V8ConsoleMessage,
    *mut unique_ptr_V8ConsoleMessage,
    *mut *mut unique_ptr_V8ConsoleMessage,
>;

#[cfg(feature = "redline")]
pub type __deque_iterator_vector_ArgSpec_881b =
    __deque_iterator<vector_ArgSpec, *mut vector_ArgSpec, *mut *mut vector_ArgSpec>;

#[cfg(feature = "v8")]
pub type __deque_iterator_167a =
    __deque_iterator<vector_DeserializationUnit, *mut vector_DeserializationUnit, *mut *mut vector_DeserializationUnit>;

pub type __deque_iterator_usize_usize_ptr_d898 = __deque_iterator<usize, *mut usize, *mut *mut usize>;

#[cfg(feature = "v8")]
pub type __deque_iterator_Node_Node_ptr_95e4 =
    __deque_iterator<AllocationProfile_Node, *mut AllocationProfile_Node, *mut *mut AllocationProfile_Node>;

#[cfg(feature = "shell")]
pub type __deque_iterator_AsyncContext_363c = __deque_iterator<AsyncContext, *mut AsyncContext, *mut *mut AsyncContext>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SampleInfo_a0b5 =
    __deque_iterator<CpuProfile_SampleInfo, *mut CpuProfile_SampleInfo, *mut *mut CpuProfile_SampleInfo>;

#[cfg(feature = "v8")]
pub type __deque_iterator_f71c =
    __deque_iterator<DeoptimizationLiteral, *const DeoptimizationLiteral, *const *const DeoptimizationLiteral>;

#[cfg(feature = "v8")]
pub type __deque_iterator_d353 =
    __deque_iterator<DeoptimizationLiteral, *mut DeoptimizationLiteral, *mut *mut DeoptimizationLiteral>;

#[cfg(feature = "v8")]
pub type __deque_iterator_793f = __deque_iterator<
    Handle<Module_InState_SourceTextModule_5_6>,
    *mut Handle<Module_InState_SourceTextModule_5_6>,
    *mut *mut Handle<Module_InState_SourceTextModule_5_6>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_5e80 =
    __deque_iterator<Handle<TrustedObject>, *mut Handle<TrustedObject>, *mut *mut Handle<TrustedObject>>;

#[cfg(feature = "v8")]
pub type __deque_iterator_HeapEntry_feb1 = __deque_iterator<HeapEntry, *const HeapEntry, *const *const HeapEntry>;

#[cfg(feature = "v8")]
pub type __deque_iterator_HeapEntry_f72d = __deque_iterator<HeapEntry, *mut HeapEntry, *mut *mut HeapEntry>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_HeapGraphEdge_df9b =
    __deque_iterator<HeapGraphEdge, *const HeapGraphEdge, *const *const HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type __deque_iterator_HeapGraphEdge_2df6 =
    __deque_iterator<HeapGraphEdge, *mut HeapGraphEdge, *mut *mut HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type __deque_iterator_CompressedEntry_701e = __deque_iterator<
    SafepointTableBuilder_CompressedEntry,
    *mut SafepointTableBuilder_CompressedEntry,
    *mut *mut SafepointTableBuilder_CompressedEntry,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_31f5 = __deque_iterator<
    *mut TurbofanCompilationJob,
    *mut *mut TurbofanCompilationJob,
    *mut *mut *mut TurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_3904 = __deque_iterator<
    *mut TurbofanCompilationJob,
    *const *mut TurbofanCompilationJob,
    *const *const *mut TurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_BasicBlock_ptr_027f =
    __deque_iterator<*mut BasicBlock, *mut *mut BasicBlock, *mut *mut *mut BasicBlock>;

#[cfg(feature = "v8")]
pub type __deque_iterator_LoopStackEntry_be88 = __deque_iterator<
    BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_ExceptionHandler_d6bb = __deque_iterator<
    BytecodeGraphBuilder_ExceptionHandler,
    *mut BytecodeGraphBuilder_ExceptionHandler,
    *mut *mut BytecodeGraphBuilder_ExceptionHandler,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_IteratorsStates_7924 = __deque_iterator<
    BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_DFSStackEntry_f5a4 = __deque_iterator<
    ControlEquivalence_DFSStackEntry,
    *mut ControlEquivalence_DFSStackEntry,
    *mut *mut ControlEquivalence_DFSStackEntry,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_933d =
    __deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit>;

#[cfg(feature = "v8")]
pub type __deque_iterator_NodeState_ee58 = __deque_iterator<
    EffectGraphReducer_NodeState,
    *mut EffectGraphReducer_NodeState,
    *mut *mut EffectGraphReducer_NodeState,
>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_f9e0 =
    __deque_iterator<*mut FrameStateDescriptor, *mut *mut FrameStateDescriptor, *mut *mut *mut FrameStateDescriptor>;

#[cfg(feature = "v8")]
pub type __deque_iterator_NodeState_361e =
    __deque_iterator<GraphReducer_NodeState, *mut GraphReducer_NodeState, *mut *mut GraphReducer_NodeState>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_Instruction_ptr_b783 =
    __deque_iterator<*mut Instruction, *mut *mut Instruction, *mut *mut *mut Instruction>;

#[cfg(feature = "v8")]
pub type __deque_iterator_Node_ptr_a0e4 = __deque_iterator<*mut Node, *mut *mut Node, *mut *mut *mut Node>;

#[cfg(feature = "v8")]
pub type __deque_iterator_NodeState_3f3b = __deque_iterator<
    RepresentationSelector_NodeState,
    *mut RepresentationSelector_NodeState,
    *mut *mut RepresentationSelector_NodeState,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_RpoNumber_1b21 = __deque_iterator<RpoNumber, *mut RpoNumber, *mut *mut RpoNumber>;

#[cfg(feature = "v8")]
pub type __deque_iterator_OpIndex_db94 = __deque_iterator<OpIndex, *mut OpIndex, *mut *mut OpIndex>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_SnapshotData_4107 = __deque_iterator<
    SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_e307 = __deque_iterator<
    SnapshotTable_SnapshotData<bool, NoKeyData>,
    *mut SnapshotTable_SnapshotData<bool, NoKeyData>,
    *mut *mut SnapshotTable_SnapshotData<bool, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_fded = __deque_iterator<
    SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>,
    *mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>,
    *mut *mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>,
>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_SnapshotData_0c08 = __deque_iterator<
    SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_SnapshotData_2065 = __deque_iterator<
    SnapshotTable_SnapshotData<i32, NoKeyData>,
    *mut SnapshotTable_SnapshotData<i32, NoKeyData>,
    *mut *mut SnapshotTable_SnapshotData<i32, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_da26 = __deque_iterator<
    SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>,
    *mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>,
    *mut *mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_98d7 = __deque_iterator<
    SnapshotTable_SnapshotData<OpIndex, KeyData>,
    *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
    *mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_0d3c = __deque_iterator<
    SnapshotTable_SnapshotData<OpIndex, VariableData>,
    *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_50f2 = __deque_iterator<
    SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_129a = __deque_iterator<
    SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_e80b = __deque_iterator<
    SnapshotTable_SnapshotData<Type, NoKeyData>,
    *mut SnapshotTable_SnapshotData<Type, NoKeyData>,
    *mut *mut SnapshotTable_SnapshotData<Type, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_c561 = __deque_iterator<
    SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>,
    *mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>,
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_8deb = __deque_iterator<
    SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
    *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_SnapshotData_bd7e = __deque_iterator<
    SnapshotTable_SnapshotData<ValueType, NoKeyData>,
    *mut SnapshotTable_SnapshotData<ValueType, NoKeyData>,
    *mut *mut SnapshotTable_SnapshotData<ValueType, NoKeyData>,
>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_24c3 = __deque_iterator<
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_af81 = __deque_iterator<
    turboshaft_SnapshotTableEntry_0c7b9<bool>,
    *mut turboshaft_SnapshotTableEntry_0c7b9<bool>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<bool>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_4931 = __deque_iterator<
    turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
    *mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_d856 = __deque_iterator<
    turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type __deque_iterator_b4d5 = __deque_iterator<
    turboshaft_SnapshotTableEntry_0c7b9<i32>,
    *mut turboshaft_SnapshotTableEntry_0c7b9<i32>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<i32>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_a664 = __deque_iterator<
    turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
    *mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_6d1a = __deque_iterator<
    turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
    *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_9951 = __deque_iterator<
    turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
    *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_fcbb = __deque_iterator<
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_9e94 = __deque_iterator<
    turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_d9b0 = __deque_iterator<
    turboshaft_SnapshotTableEntry_0c7b9<Type>,
    *mut turboshaft_SnapshotTableEntry_0c7b9<Type>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<Type>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_6457 = __deque_iterator<
    turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
    *mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_8b19 = __deque_iterator<
    turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
    *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
    *mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_03c9 = __deque_iterator<
    turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
    *mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
    *mut *mut turboshaft_SnapshotTableEntry_0c7b9<ValueType>,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_RegisterInfo_ptr_a931 = __deque_iterator<
    *mut BytecodeRegisterOptimizer_RegisterInfo,
    *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
>;

#[cfg(feature = "v8")]
pub type __deque_iterator_LoopEffects_ptr_20a1 =
    __deque_iterator<*mut LoopEffects, *mut *mut LoopEffects, *mut *mut *mut LoopEffects>;

#[cfg(feature = "v8")]
pub type __deque_iterator_4b3e = __deque_iterator<
    MaglevGraphBuilder_HandlerTableEntry,
    *mut MaglevGraphBuilder_HandlerTableEntry,
    *mut *mut MaglevGraphBuilder_HandlerTableEntry,
>;

#[cfg(feature = "torque_base")]
pub type __deque_iterator_Block_ptr_582e = __deque_iterator<*mut Block, *mut *mut Block, *mut *mut *mut Block>;

#[cfg(feature = "v8")]
pub type __deque_iterator_State_State_ptr_4d3b = __deque_iterator<State, *mut State, *mut *mut State>;

#[cfg(feature = "v8")]
pub type __deque_iterator_CachedScript_11ce = __deque_iterator<
    V8DebuggerAgentImpl_CachedScript,
    *mut V8DebuggerAgentImpl_CachedScript,
    *mut *mut V8DebuggerAgentImpl_CachedScript,
>;

impl<_ValueType: Copy> __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType> {
    #[inline]
    pub unsafe fn new_331(__it: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>) -> Self {
        Self { __m_iter_: __it.__m_iter_, __ptr_: __it.__ptr_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_7c36d<const N: isize>(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == N {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl<_ValueType: Copy, _Pointer: Copy, _MapPointer: Copy> __deque_iterator<_ValueType, _Pointer, _MapPointer> {
    #[inline]
    pub unsafe fn op_deref(self) -> _Pointer { self.__ptr_ }

    #[inline]
    pub unsafe fn op_arrow(self) -> _Pointer { self.__ptr_ }

    #[inline]
    pub unsafe fn new(__m: *const *mut _ValueType, __p: _Pointer) -> Self {
        Self { __m_iter_: __m, __ptr_: __p, _of: std::marker::PhantomData }
    }
}

impl<_ValueType: Copy> __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType> {
    #[inline]
    pub unsafe fn __Cr_op_inc_f0405<const N: isize>(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == N {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }

    #[inline]
    pub unsafe fn op_dec<const N: usize>(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(N);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }

    #[inline]
    pub unsafe fn op_add_assign<const N: isize>(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            // (__n < 0)
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / N);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % N);
            } else {
                let z: isize = (N - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / N).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((N - 1).wrapping_sub(z % N));
            }
        }
        this
    }

    #[inline]
    pub unsafe fn op_add<const N: isize>(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign::<N>(&raw mut t, __n);
        t
    }
}

impl<T: Copy> __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::op_add_assign::<64>(this, __n.wrapping_neg())
    }

    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_sub_assign(&raw mut t, __n);
        t
    }

    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut T { self.op_add::<64>(__n).op_deref() }
}

#[inline]
pub unsafe fn __Cr_op_sub_T_T_f510f<_ValueType: Copy, const N: isize>(
    __x: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
    __y: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
) -> isize {
    if !__Cr_op_eq_T_T_4611b::<_ValueType>(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(N)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

#[inline]
pub unsafe fn __Cr_op_sub_T_T_80411<_ValueType: Copy, const N: isize>(
    __x: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
    __y: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
) -> isize {
    if !__Cr_op_eq_T_T_74c59::<_ValueType>(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(N)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_4611b<_ValueType: Copy>(
    __x: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
    __y: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_74c59<_ValueType: Copy>(
    __x: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
    __y: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_cmp<T: Copy>(
    __x: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __y: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
) -> strong_ordering {
    if __x.__m_iter_ < __y.__m_iter_ {
        return strong_ordering::less;
    }
    if __x.__m_iter_ == __y.__m_iter_ {
        return if __x.__ptr_ < __y.__ptr_ {
            strong_ordering::less
        } else if __x.__ptr_ > __y.__ptr_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
    }
    strong_ordering::greater
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __segmented_iterator_traits<_Iterator> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Iterator>,
}

impl<T: Copy> __segmented_iterator_traits<__deque_iterator<T, *mut T, *mut *mut T>> {
    #[inline]
    pub unsafe fn __segment(__iter: __deque_iterator<T, *mut T, *mut *mut T>) -> *const *mut T { __iter.__m_iter_ }

    #[inline]
    pub unsafe fn __local(__iter: __deque_iterator<T, *mut T, *mut *mut T>) -> *mut T { __iter.__ptr_ }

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
            return __deque_iterator::<T, *mut T, *mut *mut T>::new(__segment, *__segment);
        }
        __deque_iterator::<T, *mut T, *mut *mut T>::new(__segment, __local)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_deque_04573<_Tp> {
    pub __map_: __Cr___split_buffer_1b0b7<*mut _Tp>,
    pub __start_: usize,
    pub __size_: usize,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_deque_ed089<_Tp> {
    pub __map_: __Cr___split_buffer_f8d29<*mut _Tp>,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator<_Tp>,
}

#[cfg(feature = "v8")]
pub type deque_56e4 = __Cr_deque_ed089<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type deque_pair_i32_V8StackTraceId = __Cr_deque_04573<pair<i32, V8StackTraceId>>;

pub type deque_pair_usize_usize = __Cr_deque_04573<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type deque_pair_Nestability_unique_ptr_Task =
    __Cr_deque_04573<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type deque_SnapshotData_8e98 = __Cr_deque_ed089<
    SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_afd0 = __Cr_deque_ed089<SnapshotTable_SnapshotData<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_7069 = __Cr_deque_ed089<SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type deque_SnapshotData_5e71 =
    __Cr_deque_ed089<SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "unittests")]
pub type deque_SnapshotData_c5c1 = __Cr_deque_ed089<SnapshotTable_SnapshotData<i32, NoKeyData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_a200 = __Cr_deque_ed089<SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_c65f = __Cr_deque_ed089<SnapshotTable_SnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_bcc7 = __Cr_deque_ed089<SnapshotTable_SnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_50f3 = __Cr_deque_ed089<
    SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_881b =
    __Cr_deque_ed089<SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_46ac = __Cr_deque_ed089<SnapshotTable_SnapshotData<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_e104 = __Cr_deque_ed089<SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_5019 = __Cr_deque_ed089<SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type deque_SnapshotData_be82 = __Cr_deque_ed089<SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type deque_64c9 = __Cr_deque_ed089<
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type deque_fa0c =
    __Cr_deque_ed089<turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "v8")]
pub type deque_180c = __Cr_deque_ed089<turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type deque_b10c = __Cr_deque_ed089<turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type deque_d7d8 = __Cr_deque_ed089<
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type deque_93ed =
    __Cr_deque_ed089<turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type deque_3aec = __Cr_deque_ed089<turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type deque_State = __Cr_deque_04573<State>;

impl<_Tp: Copy> __Cr_deque_04573<_Tp> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __map_: __Cr___split_buffer_1b0b7::<*mut _Tp>::new(), __start_: 0, __size_: 0 }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9932f<const N: usize, const M: isize>(this: *mut Self) {
        Self::__Cr_clear_e5b53::<N, M>(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator<_Tp> { this as *mut allocator<_Tp> }

    // iterators:

    #[inline]
    pub unsafe fn __Cr_begin_a401d<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let mp = __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base)
            .add((*this).__start_ / N);
        __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::new(
            mp,
            if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start_ % N)
            },
        )
    }

    #[inline]
    pub unsafe fn begin_const<const N: usize>(
        this: *const Self,
    ) -> __deque_iterator<_Tp, *const _Tp, *const *const _Tp> {
        let mp = __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin_const(&raw const (*this).__map_.base)
            .add((*this).__start_ / N);
        __deque_iterator::<_Tp, *const _Tp, *const *const _Tp>::new(
            mp,
            if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start_ % N)
            },
        )
    }

    #[inline]
    pub unsafe fn __Cr_end_062c3<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start_);
        let mp = __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base).add(p / N);
        __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::new(
            mp,
            if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn __Cr_end_aa23d<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut _Tp =
            __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base).add(p / N);
        __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::new(
            mp,
            if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end_const<const N: usize>(this: *const Self) -> __deque_iterator<_Tp, *const _Tp, *const *const _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start_);
        let mp = __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin_const(&raw const (*this).__map_.base)
            .add(p / N);
        __deque_iterator::<_Tp, *const _Tp, *const *const _Tp>::new(
            mp,
            if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::empty(&raw const (*this).__map_.base) {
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
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(this: *const Self) -> usize {
        if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base)
                .wrapping_mul(N)
                .wrapping_sub(1)
        }
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__front_spare(this) / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(this: *const Self) -> usize {
        Self::__capacity::<N>(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__back_spare::<N>(this) / N }

    #[inline]
    pub unsafe fn __Cr___maybe_remove_front_spare_bool_95cb7<const N: usize>(
        this: *mut Self,
        __keep_one: bool,
    ) -> bool {
        if Self::__front_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<N>(this) != 0) {
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *__Cr___split_buffer_1b0b7::<*mut _Tp>::front(&raw mut (*this).__map_),
                N,
            );
            __Cr___split_buffer_1b0b7::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __Cr___maybe_remove_back_spare_bool_da0c9<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<N>(this) != 0) {
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::back(&raw mut (*this).__map_.base),
                N,
            );
            __Cr___split_buffer_1b0b7::<*mut _Tp>::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }

    /// element access:
    #[inline]
    pub unsafe fn op_index<const N: usize>(this: *mut Self, __i: usize) -> *mut _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start_.wrapping_add(__i);
        (*__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base).add(p / N))
            .add(p % N)
    }

    #[inline]
    pub unsafe fn op_index_const<const N: usize>(this: *const Self, __i: usize) -> *const _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start_.wrapping_add(__i);
        (*__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin_const(&raw const (*this).__map_.base).add(p / N))
            .add(p % N)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base)
            .add((*this).__start_ / N))
        .add((*this).__start_ % N)
    }

    #[inline]
    pub unsafe fn __Cr_back_9931f<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base).add(p / N))
            .add(p % N)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_push_back_T_8d4f9<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *a,
            Self::__Cr_end_062c3::<N>(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_push_back_T_c3cdb<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *a,
            Self::__Cr_end_062c3::<N>(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_push_back_T_27f41<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
            *a,
            Self::__Cr_end_062c3::<N>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    /// Create back capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    #[cfg(feature = "v8")]
    pub unsafe fn __Cr___add_back_capacity_e283d<const N: usize>(this: *mut Self)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start_ = (*this).__start_.wrapping_sub(N);
            let mut pt = *__Cr___split_buffer_1b0b7::<*mut _Tp>::front(&raw mut (*this).__map_);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_48ad5(&raw mut (*this).__map_, &raw mut pt);
        } else if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base)
            < __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::capacity(&raw const (*this).__map_.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::__back_spare(&raw const (*this).__map_.base) != 0 {
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_48ad5(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<_Tp>>::__Cr_allocate_T_usize_1ae15(a, N),
                );
            } else {
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_front_T_919_f8ecf(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<_Tp>>::__Cr_allocate_T_usize_1ae15(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__Cr___split_buffer_1b0b7::<*mut _Tp>::front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_48ad5(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            rt::local!(buf, __Cr___split_buffer_1b0b7<*mut _Tp>);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_ctor_usize_usize_T_facd5(
                buf,
                2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::capacity(
                        &raw const (*this).__map_.base,
                    ))
                    .max(1),
                __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base),
                *__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::__get_allocator(&raw mut (*this).__map_.base),
            );
            let _buf = rt::guard(buf);
            let mut hold = __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::new_T_T_176(
                allocator_traits::<allocator<_Tp>>::__Cr_allocate_T_usize_1ae15(a, N),
                __allocator_destructor::<allocator<_Tp>>::new(a, N),
            );
            let _hold = rt::guard(&raw mut hold);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_48ad5(buf, &mut __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::__Cr_get_const_01239(&raw const hold));
            __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::end(&raw mut (*this).__map_.base);
            while i != __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_front_T_919_f8ecf(buf, i);
            }
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map_, buf);
        }
    }

    pub unsafe fn __Cr___add_back_capacity_f35dd<const N: usize>(this: *mut Self)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a: *mut allocator<_Tp> = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start_ = (*this).__start_.wrapping_sub(N);
            let mut pt = *__Cr___split_buffer_1b0b7::<*mut _Tp>::front(&raw mut (*this).__map_);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_54143(&raw mut (*this).__map_, &raw mut pt);
        } else if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base)
            < __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::capacity(&raw const (*this).__map_.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::__back_spare(&raw const (*this).__map_.base) != 0 {
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_54143(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<_Tp>>::__Cr_allocate_T_usize_3aed9(a, N),
                );
            } else {
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_front_T_919_05d1d(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<allocator<_Tp>>::__Cr_allocate_T_usize_3aed9(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__Cr___split_buffer_1b0b7::<*mut _Tp>::front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_54143(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            rt::local!(buf, __Cr___split_buffer_1b0b7<*mut _Tp>);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_ctor_usize_usize_T_769f1(
                buf,
                2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::capacity(
                        &raw const (*this).__map_.base,
                    ))
                    .max(1),
                __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base),
                *__Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::__get_allocator(&raw mut (*this).__map_.base),
            );
            let _buf = rt::guard(buf);
            let mut hold: __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp> =
                __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::new_T_T_176(
                    allocator_traits::<allocator<_Tp>>::__Cr_allocate_T_usize_3aed9(a, N),
                    __allocator_destructor::<allocator<_Tp>>::new(a, N),
                );
            let _hold = rt::guard(&raw mut hold);
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_back_T_943_54143(buf, &mut __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::__Cr_get_const_01239(&raw const hold));
            __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i: *mut *mut _Tp =
                __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::end(&raw mut (*this).__map_.base);
            while i != __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __Cr___split_buffer_1b0b7::<*mut _Tp>::__Cr_emplace_front_T_919_05d1d(buf, i);
            }
            __Cr___split_buffer_1b0b7::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map_, buf);
        }
    }

    pub unsafe fn __Cr_pop_front_def4d<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<N>(this, true);
    }

    pub unsafe fn __Cr_pop_back_bd85d<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__Cr___maybe_remove_back_spare_bool_da0c9::<N>(this, true);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __c: *mut Self) {
        __Cr___split_buffer_1b0b7::<*mut _Tp>::swap(&raw mut (*this).__map_, &raw mut (*__c).__map_);
        __Cr_swap_T_T_41_4e003::<usize>(&raw mut (*this).__start_, &raw mut (*__c).__start_);
        __Cr_swap_T_T_41_4e003::<usize>(Self::__size(this), Self::__size(__c));
    }

    #[inline]
    pub unsafe fn __Cr_clear_e5b53<const N: usize, const M: isize>(this: *mut Self) {
        let a = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut _Tp>::front(&raw mut (*this).__map_),
                N,
            );
            __Cr___split_buffer_1b0b7::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut _Tp>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (M / 2) as usize;
            }
            2 => {
                (*this).__start_ = N;
            }
            _ => {}
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_deque_ed089<_Tp> {
    #[inline]
    pub unsafe fn dtor<const N: usize, const M: isize>(this: *mut Self) {
        Self::clear::<N, M>(this);
        let mut i = __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_deallocate_T_T_usize_8f731(
                Self::__alloc(this),
                *i,
                N,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_f8d29::<*mut _Tp>::dtor(&raw mut (*this).__map_);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_85f6d(this: *mut Self, __a: RecyclingZoneAllocator<_Tp>) {
        (*this).__map_ = __Cr___split_buffer_f8d29::<*mut _Tp>::__Cr_new_T_640af(
            RecyclingZoneAllocator::<*mut _Tp>::new_T::<_Tp>(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator<_Tp> { &raw mut (*this).__alloc_ }

    #[inline]
    pub unsafe fn begin<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let mp = __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::begin(&raw mut (*this).__map_.base)
            .add((*this).__start_ / N);
        __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::new(
            mp,
            if __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start_ % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start_);
        let mp = __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::begin(&raw mut (*this).__map_.base).add(p / N);
        __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::new(
            mp,
            if __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }

    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(this: *const Self) -> usize {
        if __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::size(&raw const (*this).__map_.base)
                .wrapping_mul(N)
                .wrapping_sub(1)
        }
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__front_spare(this) / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(this: *const Self) -> usize {
        Self::__capacity::<N>(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__back_spare::<N>(this) / N }

    #[inline]
    pub unsafe fn __maybe_remove_front_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<N>(this) != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_deallocate_T_T_usize_8f731(
                Self::__alloc(this),
                *__Cr___split_buffer_f8d29::<*mut _Tp>::front(&raw mut (*this).__map_),
                N,
            );
            __Cr___split_buffer_f8d29::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<N>(this) != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_deallocate_T_T_usize_8f731(
                Self::__alloc(this),
                *__Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::back(&raw mut (*this).__map_.base),
                N,
            );
            __Cr___split_buffer_f8d29::<*mut _Tp>::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_cf5d3(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __Cr___split_buffer_f8d29::<*mut _Tp>::__Cr_new_T_a1085(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }

    #[inline]
    pub unsafe fn op_index<const N: usize>(this: *mut Self, __i: usize) -> *mut _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start_.wrapping_add(__i);
        (*__Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::begin(&raw mut (*this).__map_.base).add(p / N))
            .add(p % N)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::begin(&raw mut (*this).__map_.base)
            .add((*this).__start_ / N))
        .add((*this).__start_ % N)
    }

    #[inline]
    pub unsafe fn back<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::begin(&raw mut (*this).__map_.base).add(p / N))
            .add(p % N)
    }

    pub unsafe fn __Cr_push_back_T_5aedd<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<
            *mut RecyclingZoneAllocator<_Tp>,
            _Tp,
        >(a, Self::end::<N>(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_T_2488f<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<
            *mut RecyclingZoneAllocator<_Tp>,
            _Tp,
        >(a, Self::end::<N>(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn __Cr_push_back_T_061c9<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<
            *mut RecyclingZoneAllocator<_Tp>,
            _Tp,
        >(a, Self::end::<N>(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn __Cr_emplace_back_T_1636_fe345<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<
            *mut RecyclingZoneAllocator<_Tp>,
            _Tp,
        >(a, Self::end::<N>(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::op_dec::<N>(&mut Self::end::<N>(this))).op_deref()
    }

    pub unsafe fn __Cr_emplace_back_T_1636_b7905<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<
            *mut RecyclingZoneAllocator<_Tp>,
            _Tp,
        >(a, Self::end::<N>(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::op_dec::<N>(&mut Self::end::<N>(this))).op_deref()
    }

    pub unsafe fn __add_back_capacity<const N: usize>(this: *mut Self)
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start_ = (*this).__start_.wrapping_sub(N);
            let mut pt = *__Cr___split_buffer_f8d29::<*mut _Tp>::front(&raw mut (*this).__map_);
            __Cr___split_buffer_f8d29::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
            __Cr___split_buffer_f8d29::<*mut _Tp>::emplace_back(&raw mut (*this).__map_, &raw mut pt);
        } else if __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::size(&raw const (*this).__map_.base)
            < __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::capacity(&raw const (*this).__map_.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::__back_spare(&raw const (*this).__map_.base) != 0 {
                __Cr___split_buffer_f8d29::<*mut _Tp>::emplace_back(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_allocate_T_usize_5cf85(a, N),
                );
            } else {
                __Cr___split_buffer_f8d29::<*mut _Tp>::emplace_front(
                    &raw mut (*this).__map_,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_allocate_T_usize_5cf85(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__Cr___split_buffer_f8d29::<*mut _Tp>::front(&raw mut (*this).__map_);
                __Cr___split_buffer_f8d29::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
                __Cr___split_buffer_f8d29::<*mut _Tp>::emplace_back(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            rt::local!(buf, __Cr___split_buffer_f8d29<*mut _Tp>);
            __Cr___split_buffer_f8d29::<*mut _Tp>::ctor(
                buf,
                2usize
                    .wrapping_mul(__Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::capacity(
                        &raw const (*this).__map_.base,
                    ))
                    .max(1),
                __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::size(&raw const (*this).__map_.base),
                *__Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::__get_allocator(&raw mut (*this).__map_.base),
            );
            let _buf = rt::guard(buf);
            let mut hold = __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::new_T_T_176(allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_allocate_T_usize_5cf85(a, N), __allocator_destructor::<RecyclingZoneAllocator<_Tp>>::new(a, N));
            let _hold = rt::guard(&raw mut hold);
            __Cr___split_buffer_f8d29::<*mut _Tp>::emplace_back(buf, &mut __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::__Cr_get_const_01239(&raw const hold));
            __Cr_unique_ptr_b539b::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::release(
                &raw mut hold,
            );
            let mut i = __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::end(&raw mut (*this).__map_.base);
            while i != __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __Cr___split_buffer_f8d29::<*mut _Tp>::emplace_front(buf, i);
            }
            __Cr___split_buffer_f8d29::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map_, buf);
        }
    }

    pub unsafe fn pop_front<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    pub unsafe fn pop_back<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<N>(this, true);
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(this: *mut Self) {
        let a = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::__Cr_deallocate_T_T_usize_8f731(
                a,
                *__Cr___split_buffer_f8d29::<*mut _Tp>::front(&raw mut (*this).__map_),
                N,
            );
            __Cr___split_buffer_f8d29::<*mut _Tp>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_422cf::<*mut _Tp>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (M / 2) as usize;
            }
            2 => {
                (*this).__start_ = N;
            }
            _ => {}
        }
    }
}

impl<T: Copy> __Cr_deque_04573<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_push_back_T_92217(
        this: *mut Self,
        __v: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) where
        __split_buffer__ConstructTransaction<
            *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<*mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr___split_buffer_1b0b7<*mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >: rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __allocator_destructor<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<64>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<64>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_T_361_827cb::<T>(*a, Self::__Cr_end_062c3::<64>(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __Cr_deque_ed089<SnapshotTable_SnapshotData<T, U>> {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_SnapshotData<T, U>,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_SnapshotData<T, U>
    where
        __split_buffer__ConstructTransaction<
            *mut SnapshotTable_SnapshotData<T, U>,
            RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<T, U>>,
            __Cr___split_buffer_f8d29<*mut SnapshotTable_SnapshotData<T, U>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut SnapshotTable_SnapshotData<T, U>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<T, U>>>,
            SnapshotTable_SnapshotData<T, U>,
        >: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<16>(this) == 0 {
            Self::__add_back_capacity::<16>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<SnapshotTable_SnapshotData<T, U>>>::construct_RecyclingZoneAllocator_SnapshotData_ref(a, Self::end::<16>(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator::<
            SnapshotTable_SnapshotData<T, U>,
            *mut SnapshotTable_SnapshotData<T, U>,
            *mut *mut SnapshotTable_SnapshotData<T, U>,
        >::op_dec::<16>(&mut Self::end::<16>(this)))
        .op_deref()
    }
}

#[inline]
pub unsafe fn swap<T: Copy>(
    __x: *mut __Cr_deque_04573<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __y: *mut __Cr_deque_04573<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) {
    __Cr_deque_04573::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::swap(__x, __y);
}
