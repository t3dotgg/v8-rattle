// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/move_iterator.h

use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__iterator::iter_move::iter_move;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::regex::__state_i8;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_SnapshotData, SnapshotTableEntry_9c35, SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    SnapshotTableEntry_OpIndex_VariableData, SnapshotTableEntry_Type_NoKeyData,
    SnapshotTableEntry_ValueNode_ptr_NoKeyData, SnapshotTableEntry_ValueNode_ptr_ObjectField,
    SnapshotTableEntry_ValueType_NoKeyData, SnapshotTableEntry_bool_NoKeyData,
    SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, SnapshotTable_8e6a_SnapshotData,
    SnapshotTable_MapMaskAndOr_SnapshotData, SnapshotTable_OpIndex_VariableData_SnapshotData,
    SnapshotTable_Type_SnapshotData, SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_SnapshotData,
    SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_SnapshotData,
    turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_DeserializationUnit_ptr, __wrap_iter_PooledPage_ptr, __wrap_iter_PooledVirtualMemory_ptr,
    __wrap_iter_UnpublishedWasmCode_ptr, __wrap_iter_unique_ptr_Task_ptr,
    op_eq___wrap_iter_DeserializationUnit_ptr_ref, op_eq___wrap_iter_PooledPage_ptr_ref,
    op_eq___wrap_iter_PooledVirtualMemory_ptr_ref, op_eq___wrap_iter_UnpublishedWasmCode_ptr_ref,
    op_eq___wrap_iter_unique_ptr_Task_ptr_ref, op_sub_DeserializationUnit_ptr, op_sub_PooledPage_ptr,
    op_sub_PooledVirtualMemory_ptr, op_sub_UnpublishedWasmCode_ptr, op_sub_unique_ptr_Task_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_DelayedEventBase, unique_ptr_IdleTask, unique_ptr_Inspectable,
    unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32,
    pair_const_PendingAssessment_ptr_i32, pair_i32_V8StackTraceId, pair_span_const_u8_f2cd,
};
use crate::src::copies::lib::__vector::vector::vector_DeserializationUnit;
use crate::src::handles::handles::{Handle_InState_SourceTextModule_5_6, Handle_TrustedObject};
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::profiler::profile_generator::CpuProfile_SampleInfo;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_State_ptr_ptr_03b58 {
    pub __current_: *mut *mut Formatter_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_i32_ptr_ptr {
    pub __current_: *mut *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_i32_ptr {
    pub __current_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator___state_i8_ptr_ptr {
    pub __current_: *mut *mut __state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator___wrap_iter_unique_ptr_Task_ptr {
    pub __current_: __wrap_iter_unique_ptr_Task_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_1808 {
    pub __current_: __wrap_iter_PooledVirtualMemory_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator___wrap_iter_PooledPage_ptr {
    pub __current_: __wrap_iter_PooledPage_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_9eee {
    pub __current_: __wrap_iter_DeserializationUnit_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_02cd {
    pub __current_: __wrap_iter_UnpublishedWasmCode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_8d64 {
    pub __current_: *mut *mut pair_const_PendingAssessment_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_pair_i32_V8StackTraceId_ptr_ptr {
    pub __current_: *mut *mut pair_i32_V8StackTraceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_678b {
    pub __current_: *mut pair_span_const_u8_f2cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_pair_usize_usize_ptr_ptr {
    pub __current_: *mut *mut pair_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_pair_Tagged_String__i32_ptr_ptr {
    pub __current_: *mut *mut pair_Tagged_String__i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_7035 {
    pub __current_: *mut *mut pair_Nestability_unique_ptr_Task,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_pair_fn_void_ptr_ptr_ptr {
    pub __current_: *mut *mut __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_unique_ptr_IdleTask_ptr_ptr {
    pub __current_: *mut *mut unique_ptr_IdleTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_unique_ptr_Task_ptr_ptr {
    pub __current_: *mut *mut __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_b878 {
    pub __current_: *mut *mut unique_ptr_TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_3753 {
    pub __current_: *mut *mut unique_ptr_DelayedEventBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_dd43 {
    pub __current_: *mut *mut unique_ptr_V8ConsoleMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_unique_ptr_Inspectable_ptr {
    pub __current_: *mut unique_ptr_Inspectable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_5d9c {
    pub __current_: *mut *mut vector_DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_usize_ptr_ptr {
    pub __current_: *mut *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Node_ptr_ptr {
    pub __current_: *mut *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_SampleInfo_ptr_ptr {
    pub __current_: *mut *mut CpuProfile_SampleInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_DeoptimizationLiteral_ptr_ptr {
    pub __current_: *mut *mut DeoptimizationLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_c940 {
    pub __current_: *mut *mut Handle_InState_SourceTextModule_5_6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Handle_TrustedObject_ptr_ptr {
    pub __current_: *mut *mut Handle_TrustedObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_HeapEntry_ptr_ptr {
    pub __current_: *mut *mut HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_HeapGraphEdge_ptr_ptr {
    pub __current_: *mut *mut HeapGraphEdge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_CompressedEntry_ptr_ptr {
    pub __current_: *mut *mut SafepointTableBuilder_CompressedEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_5685 {
    pub __current_: *mut *mut *mut TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_BasicBlock_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_LoopStackEntry_ptr_ptr {
    pub __current_: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_ExceptionHandler_ptr_ptr {
    pub __current_: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_IteratorsStates_ptr_ptr {
    pub __current_: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_DFSStackEntry_ptr_ptr {
    pub __current_: *mut *mut ControlEquivalence_DFSStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_DeoptimizationExit_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut DeoptimizationExit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_NodeState_ptr_ptr_835d9 {
    pub __current_: *mut *mut EffectGraphReducer_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_NodeState_ptr_ptr_ecaaf {
    pub __current_: *mut *mut GraphReducer_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Node_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_NodeState_ptr_ptr_7b30a {
    pub __current_: *mut *mut RepresentationSelector_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_RpoNumber_ptr_ptr {
    pub __current_: *mut *mut RpoNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_OpIndex_ptr_ptr {
    pub __current_: *mut *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_52377 {
    pub __current_: *mut *mut SnapshotTable_bool_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26 {
    pub __current_: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_22235 {
    pub __current_: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_4d193 {
    pub __current_: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_54be6 {
    pub __current_: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_4a394 {
    pub __current_: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8 {
    pub __current_: *mut *mut SnapshotTable_8e6a_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47 {
    pub __current_: *mut *mut SnapshotTable_Type_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd {
    pub __current_: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff {
    pub __current_: *mut *mut FieldValuesTable_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0 {
    pub __current_: *mut *mut SnapshotTable_ValueType_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_7501 {
    pub __current_: *mut *mut SnapshotTableEntry_bool_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_b4a0 {
    pub __current_: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_3cf1 {
    pub __current_: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_048d {
    pub __current_: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_27bf {
    pub __current_: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_232d {
    pub __current_: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_c613 {
    pub __current_: *mut *mut SnapshotTableEntry_9c35,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_9b04 {
    pub __current_: *mut *mut SnapshotTableEntry_Type_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_1e01 {
    pub __current_: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_f688 {
    pub __current_: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_b91f {
    pub __current_: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_RegisterInfo_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_LoopEffects_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut LoopEffects,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_HandlerTableEntry_ptr_ptr {
    pub __current_: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_CachedDebuggingCode_ptr {
    pub __current_: *mut DebugInfoImpl_CachedDebuggingCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_State_ptr_ptr_7f617 {
    pub __current_: *mut *mut State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_CachedScript_ptr_ptr {
    pub __current_: *mut *mut V8DebuggerAgentImpl_CachedScript,
}

impl __Cr_move_iterator_State_ptr_ptr_03b58 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Formatter_State) -> Self { Self { __current_: __i } }
}

impl move_iterator_i32_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut i32) -> Self { Self { __current_: __i } }
}

impl move_iterator_i32_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut i32) -> Self { Self { __current_: __i } }
}

impl move_iterator___state_i8_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut __state_i8) -> Self { Self { __current_: __i } }
}

impl move_iterator___wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn new(__i: __wrap_iter_unique_ptr_Task_ptr) -> Self { Self { __current_: __i } }
}

impl move_iterator_1808 {
    #[inline]
    pub unsafe fn new(__i: __wrap_iter_PooledVirtualMemory_ptr) -> Self { Self { __current_: __i } }
}

impl move_iterator___wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn new(__i: __wrap_iter_PooledPage_ptr) -> Self { Self { __current_: __i } }
}

impl move_iterator_9eee {
    #[inline]
    pub unsafe fn new(__i: __wrap_iter_DeserializationUnit_ptr) -> Self { Self { __current_: __i } }
}

impl move_iterator_02cd {
    #[inline]
    pub unsafe fn new(__i: __wrap_iter_UnpublishedWasmCode_ptr) -> Self { Self { __current_: __i } }
}

impl move_iterator_8d64 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut pair_const_PendingAssessment_ptr_i32) -> Self { Self { __current_: __i } }
}

impl move_iterator_pair_i32_V8StackTraceId_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut pair_i32_V8StackTraceId) -> Self { Self { __current_: __i } }
}

impl move_iterator_678b {
    #[inline]
    pub unsafe fn new(__i: *mut pair_span_const_u8_f2cd) -> Self { Self { __current_: __i } }
}

impl move_iterator_pair_usize_usize_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut pair_usize_usize) -> Self { Self { __current_: __i } }
}

impl move_iterator_pair_Tagged_String__i32_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut pair_Tagged_String__i32) -> Self { Self { __current_: __i } }
}

impl move_iterator_7035 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut pair_Nestability_unique_ptr_Task) -> Self { Self { __current_: __i } }
}

impl move_iterator_pair_fn_void_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut __Cr_pair_fn_void_ptr_77475) -> Self { Self { __current_: __i } }
}

impl move_iterator_unique_ptr_IdleTask_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut unique_ptr_IdleTask) -> Self { Self { __current_: __i } }
}

impl move_iterator_unique_ptr_Task_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut __Cr_unique_ptr_Task_abff1) -> Self { Self { __current_: __i } }
}

impl move_iterator_b878 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut unique_ptr_TurbofanCompilationJob) -> Self { Self { __current_: __i } }
}

impl move_iterator_3753 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut unique_ptr_DelayedEventBase) -> Self { Self { __current_: __i } }
}

impl move_iterator_dd43 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut unique_ptr_V8ConsoleMessage) -> Self { Self { __current_: __i } }
}

impl move_iterator_unique_ptr_Inspectable_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut unique_ptr_Inspectable) -> Self { Self { __current_: __i } }
}

impl move_iterator_5d9c {
    #[inline]
    pub unsafe fn new(__i: *mut *mut vector_DeserializationUnit) -> Self { Self { __current_: __i } }
}

impl move_iterator_usize_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut usize) -> Self { Self { __current_: __i } }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut AllocationProfile_Node) -> Self { Self { __current_: __i } }
}

impl move_iterator_SampleInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut CpuProfile_SampleInfo) -> Self { Self { __current_: __i } }
}

impl move_iterator_DeoptimizationLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut DeoptimizationLiteral) -> Self { Self { __current_: __i } }
}

impl move_iterator_c940 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Handle_InState_SourceTextModule_5_6) -> Self { Self { __current_: __i } }
}

impl move_iterator_Handle_TrustedObject_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut Handle_TrustedObject) -> Self { Self { __current_: __i } }
}

impl move_iterator_HeapEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut HeapEntry) -> Self { Self { __current_: __i } }
}

impl move_iterator_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut HeapGraphEdge) -> Self { Self { __current_: __i } }
}

impl move_iterator_CompressedEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SafepointTableBuilder_CompressedEntry) -> Self { Self { __current_: __i } }
}

impl move_iterator_5685 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut TurbofanCompilationJob) -> Self { Self { __current_: __i } }
}

impl move_iterator_BasicBlock_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut BasicBlock) -> Self { Self { __current_: __i } }
}

impl move_iterator_LoopStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry) -> Self {
        Self { __current_: __i }
    }
}

impl move_iterator_ExceptionHandler_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut BytecodeGraphBuilder_ExceptionHandler) -> Self { Self { __current_: __i } }
}

impl move_iterator_IteratorsStates_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates) -> Self {
        Self { __current_: __i }
    }
}

impl move_iterator_DFSStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut ControlEquivalence_DFSStackEntry) -> Self { Self { __current_: __i } }
}

impl move_iterator_DeoptimizationExit_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut DeoptimizationExit) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_835d9 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut EffectGraphReducer_NodeState) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_ecaaf {
    #[inline]
    pub unsafe fn new(__i: *mut *mut GraphReducer_NodeState) -> Self { Self { __current_: __i } }
}

impl move_iterator_Node_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut Node) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_7b30a {
    #[inline]
    pub unsafe fn new(__i: *mut *mut RepresentationSelector_NodeState) -> Self { Self { __current_: __i } }
}

impl move_iterator_RpoNumber_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut RpoNumber) -> Self { Self { __current_: __i } }
}

impl move_iterator_OpIndex_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut OpIndex) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_52377 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_bool_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData) -> Self {
        Self { __current_: __i }
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_22235 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d193 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496) -> Self {
        Self { __current_: __i }
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_54be6 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData) -> Self {
        Self { __current_: __i }
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4a394 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db) -> Self {
        Self { __current_: __i }
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_8e6a_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_Type_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff {
    #[inline]
    pub unsafe fn new(__i: *mut *mut FieldValuesTable_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_ValueType_SnapshotData) -> Self { Self { __current_: __i } }
}

impl move_iterator_7501 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_bool_NoKeyData) -> Self { Self { __current_: __i } }
}

impl move_iterator_b4a0 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData) -> Self {
        Self { __current_: __i }
    }
}

impl move_iterator_3cf1 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData) -> Self { Self { __current_: __i } }
}

impl move_iterator_048d {
    #[inline]
    pub unsafe fn new(__i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1) -> Self {
        Self { __current_: __i }
    }
}

impl move_iterator_27bf {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_OpIndex_VariableData) -> Self { Self { __current_: __i } }
}

impl move_iterator_232d {
    #[inline]
    pub unsafe fn new(__i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b) -> Self {
        Self { __current_: __i }
    }
}

impl move_iterator_c613 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_9c35) -> Self { Self { __current_: __i } }
}

impl move_iterator_9b04 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_Type_NoKeyData) -> Self { Self { __current_: __i } }
}

impl move_iterator_1e01 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData) -> Self { Self { __current_: __i } }
}

impl move_iterator_f688 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField) -> Self { Self { __current_: __i } }
}

impl move_iterator_b91f {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_ValueType_NoKeyData) -> Self { Self { __current_: __i } }
}

impl move_iterator_RegisterInfo_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo) -> Self { Self { __current_: __i } }
}

impl move_iterator_LoopEffects_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut LoopEffects) -> Self { Self { __current_: __i } }
}

impl move_iterator_HandlerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut MaglevGraphBuilder_HandlerTableEntry) -> Self { Self { __current_: __i } }
}

impl move_iterator_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut DebugInfoImpl_CachedDebuggingCode) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_State_ptr_ptr_7f617 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut State) -> Self { Self { __current_: __i } }
}

impl move_iterator_CachedScript_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut V8DebuggerAgentImpl_CachedScript) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_State_ptr_ptr_03b58 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_i32_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator___state_i8_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator___wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_unique_ptr_Task_ptr::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl move_iterator_1808 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_PooledVirtualMemory_ptr::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl move_iterator___wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_PooledPage_ptr::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl move_iterator_9eee {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_DeserializationUnit_ptr::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl move_iterator_02cd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_UnpublishedWasmCode_ptr::op_inc(&raw mut (*this).__current_);
        this
    }
}

impl move_iterator_8d64 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_pair_i32_V8StackTraceId_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_678b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_pair_usize_usize_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_pair_Tagged_String__i32_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_7035 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_pair_fn_void_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_unique_ptr_IdleTask_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_unique_ptr_Task_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_b878 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_3753 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_dd43 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_unique_ptr_Inspectable_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_5d9c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_usize_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_SampleInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_DeoptimizationLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_c940 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Handle_TrustedObject_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_HeapEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_CompressedEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_5685 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_BasicBlock_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_LoopStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_ExceptionHandler_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_IteratorsStates_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_DFSStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_DeoptimizationExit_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_835d9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_ecaaf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Node_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_7b30a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_RpoNumber_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_OpIndex_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_52377 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_22235 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d193 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_54be6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4a394 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_7501 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_b4a0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_3cf1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_048d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_27bf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_232d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_c613 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_9b04 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_1e01 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_f688 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_b91f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_RegisterInfo_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_LoopEffects_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_HandlerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_State_ptr_ptr_7f617 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_CachedScript_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_State_ptr_ptr_03b58 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Formatter_State { &raw const (*this).__current_ }
}

impl move_iterator_i32_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut i32 { &raw const (*this).__current_ }
}

impl move_iterator_i32_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut i32 { &raw const (*this).__current_ }
}

impl move_iterator___state_i8_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut __state_i8 { &raw const (*this).__current_ }
}

impl move_iterator___wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_unique_ptr_Task_ptr { &raw const (*this).__current_ }
}

impl move_iterator_1808 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_PooledVirtualMemory_ptr {
        &raw const (*this).__current_
    }
}

impl move_iterator___wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_PooledPage_ptr { &raw const (*this).__current_ }
}

impl move_iterator_9eee {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_DeserializationUnit_ptr {
        &raw const (*this).__current_
    }
}

impl move_iterator_02cd {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_UnpublishedWasmCode_ptr {
        &raw const (*this).__current_
    }
}

impl move_iterator_8d64 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut pair_const_PendingAssessment_ptr_i32 {
        &raw const (*this).__current_
    }
}

impl move_iterator_pair_i32_V8StackTraceId_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut pair_i32_V8StackTraceId { &raw const (*this).__current_ }
}

impl move_iterator_678b {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut pair_span_const_u8_f2cd { &raw const (*this).__current_ }
}

impl move_iterator_pair_usize_usize_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut pair_usize_usize { &raw const (*this).__current_ }
}

impl move_iterator_pair_Tagged_String__i32_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut pair_Tagged_String__i32 { &raw const (*this).__current_ }
}

impl move_iterator_7035 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut pair_Nestability_unique_ptr_Task {
        &raw const (*this).__current_
    }
}

impl move_iterator_pair_fn_void_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut __Cr_pair_fn_void_ptr_77475 {
        &raw const (*this).__current_
    }
}

impl move_iterator_unique_ptr_IdleTask_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut unique_ptr_IdleTask { &raw const (*this).__current_ }
}

impl move_iterator_unique_ptr_Task_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut __Cr_unique_ptr_Task_abff1 {
        &raw const (*this).__current_
    }
}

impl move_iterator_b878 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut unique_ptr_TurbofanCompilationJob {
        &raw const (*this).__current_
    }
}

impl move_iterator_3753 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut unique_ptr_DelayedEventBase {
        &raw const (*this).__current_
    }
}

impl move_iterator_dd43 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut unique_ptr_V8ConsoleMessage {
        &raw const (*this).__current_
    }
}

impl move_iterator_unique_ptr_Inspectable_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut unique_ptr_Inspectable { &raw const (*this).__current_ }
}

impl move_iterator_5d9c {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut vector_DeserializationUnit {
        &raw const (*this).__current_
    }
}

impl move_iterator_usize_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut usize { &raw const (*this).__current_ }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut AllocationProfile_Node { &raw const (*this).__current_ }
}

impl move_iterator_SampleInfo_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut CpuProfile_SampleInfo { &raw const (*this).__current_ }
}

impl move_iterator_DeoptimizationLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut DeoptimizationLiteral { &raw const (*this).__current_ }
}

impl move_iterator_c940 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Handle_InState_SourceTextModule_5_6 {
        &raw const (*this).__current_
    }
}

impl move_iterator_Handle_TrustedObject_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut Handle_TrustedObject { &raw const (*this).__current_ }
}

impl move_iterator_HeapEntry_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut HeapEntry { &raw const (*this).__current_ }
}

impl move_iterator_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut HeapGraphEdge { &raw const (*this).__current_ }
}

impl move_iterator_CompressedEntry_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SafepointTableBuilder_CompressedEntry {
        &raw const (*this).__current_
    }
}

impl move_iterator_5685 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut TurbofanCompilationJob {
        &raw const (*this).__current_
    }
}

impl move_iterator_BasicBlock_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut BasicBlock { &raw const (*this).__current_ }
}

impl move_iterator_LoopStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        &raw const (*this).__current_
    }
}

impl move_iterator_ExceptionHandler_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut BytecodeGraphBuilder_ExceptionHandler {
        &raw const (*this).__current_
    }
}

impl move_iterator_IteratorsStates_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        &raw const (*this).__current_
    }
}

impl move_iterator_DFSStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut ControlEquivalence_DFSStackEntry {
        &raw const (*this).__current_
    }
}

impl move_iterator_DeoptimizationExit_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut DeoptimizationExit { &raw const (*this).__current_ }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_835d9 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut EffectGraphReducer_NodeState {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_ecaaf {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut GraphReducer_NodeState { &raw const (*this).__current_ }
}

impl move_iterator_Node_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut Node { &raw const (*this).__current_ }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_7b30a {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut RepresentationSelector_NodeState {
        &raw const (*this).__current_
    }
}

impl move_iterator_RpoNumber_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut RpoNumber { &raw const (*this).__current_ }
}

impl move_iterator_OpIndex_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut OpIndex { &raw const (*this).__current_ }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_52377 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_bool_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_22235 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d193 {
    #[inline]
    pub unsafe fn base(
        this: *const Self,
    ) -> *const *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_54be6 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4a394 {
    #[inline]
    pub unsafe fn base(
        this: *const Self,
    ) -> *const *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_8e6a_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_Type_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut FieldValuesTable_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_ValueType_SnapshotData {
        &raw const (*this).__current_
    }
}

impl move_iterator_7501 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_bool_NoKeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_b4a0 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_3cf1 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_048d {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        &raw const (*this).__current_
    }
}

impl move_iterator_27bf {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_OpIndex_VariableData {
        &raw const (*this).__current_
    }
}

impl move_iterator_232d {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        &raw const (*this).__current_
    }
}

impl move_iterator_c613 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_9c35 { &raw const (*this).__current_ }
}

impl move_iterator_9b04 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_Type_NoKeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_1e01 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_f688 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        &raw const (*this).__current_
    }
}

impl move_iterator_b91f {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_RegisterInfo_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        &raw const (*this).__current_
    }
}

impl move_iterator_LoopEffects_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut LoopEffects { &raw const (*this).__current_ }
}

impl move_iterator_HandlerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut MaglevGraphBuilder_HandlerTableEntry {
        &raw const (*this).__current_
    }
}

impl move_iterator_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut DebugInfoImpl_CachedDebuggingCode {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_State_ptr_ptr_7f617 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut State { &raw const (*this).__current_ }
}

impl move_iterator_CachedScript_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut V8DebuggerAgentImpl_CachedScript {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_State_ptr_ptr_03b58 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Formatter_State {
        iter_move.__iter_move_call_State_ptr_ptr_ref_State_ptr_ptr_ref_const_73_5127d((*this).__current_)
    }
}

impl move_iterator_i32_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut i32 { iter_move.call_i32_ptr_ptr_ref((*this).__current_) }
}

impl move_iterator_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut i32 {
        iter_move.__iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_e2adf((*this).__current_)
    }
}

impl move_iterator___state_i8_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut __state_i8 {
        iter_move.call___state_i8_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator___wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut __Cr_unique_ptr_Task_abff1 {
        iter_move.call_b4ce((*this).__current_)
    }
}

impl move_iterator_1808 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut MemoryPool_PooledVirtualMemory {
        iter_move.call_5006((*this).__current_)
    }
}

impl move_iterator___wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut PooledPage {
        iter_move.call___wrap_iter_PooledPage_ptr_ref((*this).__current_)
    }
}

impl move_iterator_9eee {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut DeserializationUnit { iter_move.call_8cbd((*this).__current_) }
}

impl move_iterator_02cd {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut UnpublishedWasmCode { iter_move.call_e9cf((*this).__current_) }
}

impl move_iterator_8d64 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
        iter_move.call_fae1((*this).__current_)
    }
}

impl move_iterator_pair_i32_V8StackTraceId_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut pair_i32_V8StackTraceId {
        iter_move.call_0013((*this).__current_)
    }
}

impl move_iterator_678b {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_span_const_u8_f2cd {
        iter_move.call_4531((*this).__current_)
    }
}

impl move_iterator_pair_usize_usize_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut pair_usize_usize {
        iter_move.call_pair_usize_usize_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_pair_Tagged_String__i32_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut pair_Tagged_String__i32 {
        iter_move.call_e08f((*this).__current_)
    }
}

impl move_iterator_7035 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut pair_Nestability_unique_ptr_Task {
        iter_move.call_01a6((*this).__current_)
    }
}

impl move_iterator_pair_fn_void_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
        iter_move.call_pair_fn_void_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_unique_ptr_IdleTask_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut unique_ptr_IdleTask {
        iter_move.call_unique_ptr_IdleTask_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_unique_ptr_Task_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
        iter_move.call_unique_ptr_Task_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_b878 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut unique_ptr_TurbofanCompilationJob {
        iter_move.call_8692((*this).__current_)
    }
}

impl move_iterator_3753 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut unique_ptr_DelayedEventBase {
        iter_move.call_9569((*this).__current_)
    }
}

impl move_iterator_dd43 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut unique_ptr_V8ConsoleMessage {
        iter_move.call_aeb8((*this).__current_)
    }
}

impl move_iterator_unique_ptr_Inspectable_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut unique_ptr_Inspectable {
        iter_move.call_unique_ptr_Inspectable_ptr_ref((*this).__current_)
    }
}

impl move_iterator_5d9c {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut vector_DeserializationUnit {
        iter_move.call_c45e((*this).__current_)
    }
}

impl move_iterator_usize_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut usize {
        iter_move.call_usize_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut AllocationProfile_Node {
        iter_move.__iter_move_call_Node_ptr_ptr_ref_Node_ptr_ptr_ref_const_73_8ae89((*this).__current_)
    }
}

impl move_iterator_SampleInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut CpuProfile_SampleInfo {
        iter_move.call_SampleInfo_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_DeoptimizationLiteral_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut DeoptimizationLiteral {
        iter_move.call_ece5((*this).__current_)
    }
}

impl move_iterator_c940 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
        iter_move.call_96ec((*this).__current_)
    }
}

impl move_iterator_Handle_TrustedObject_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut Handle_TrustedObject {
        iter_move.call_Handle_TrustedObject_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_HeapEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut HeapEntry {
        iter_move.call_HeapEntry_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_HeapGraphEdge_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut HeapGraphEdge {
        iter_move.call_HeapGraphEdge_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_CompressedEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SafepointTableBuilder_CompressedEntry {
        iter_move.call_CompressedEntry_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_5685 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut TurbofanCompilationJob {
        iter_move.call_14c6((*this).__current_)
    }
}

impl move_iterator_BasicBlock_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut BasicBlock {
        iter_move.call_BasicBlock_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_LoopStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        iter_move.call_LoopStackEntry_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_ExceptionHandler_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
        iter_move.call_ExceptionHandler_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_IteratorsStates_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        iter_move.call_IteratorsStates_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_DFSStackEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut ControlEquivalence_DFSStackEntry {
        iter_move.call_DFSStackEntry_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_DeoptimizationExit_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut DeoptimizationExit {
        iter_move.call_2f03((*this).__current_)
    }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_835d9 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut EffectGraphReducer_NodeState {
        iter_move.__iter_move_call_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_const_73_d4698((*this).__current_)
    }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_ecaaf {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut GraphReducer_NodeState {
        iter_move.__iter_move_call_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_const_73_c2b30((*this).__current_)
    }
}

impl move_iterator_Node_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut Node {
        iter_move.call_Node_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl __Cr_move_iterator_NodeState_ptr_ptr_7b30a {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut RepresentationSelector_NodeState {
        iter_move.__iter_move_call_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_const_73_d8119((*this).__current_)
    }
}

impl move_iterator_RpoNumber_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut RpoNumber {
        iter_move.call_RpoNumber_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_OpIndex_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut OpIndex {
        iter_move.call_OpIndex_ptr_ptr_ref((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_52377 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_bool_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_861a0((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_70a85((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_22235 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_5349a((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d193 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_a91ec((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_54be6 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_cb373((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4a394 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_bf17d((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_977d7((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_Type_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_27696((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_83676((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut FieldValuesTable_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_17656((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_33070((*this).__current_)
    }
}

impl move_iterator_7501 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
        iter_move.call_68dd((*this).__current_)
    }
}

impl move_iterator_b4a0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        iter_move.call_6f2e((*this).__current_)
    }
}

impl move_iterator_3cf1 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        iter_move.call_dbd5((*this).__current_)
    }
}

impl move_iterator_048d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        iter_move.call_40dd((*this).__current_)
    }
}

impl move_iterator_27bf {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
        iter_move.call_afbf((*this).__current_)
    }
}

impl move_iterator_232d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        iter_move.call_7ac8((*this).__current_)
    }
}

impl move_iterator_c613 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_9c35 {
        iter_move.call_ab4b((*this).__current_)
    }
}

impl move_iterator_9b04 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
        iter_move.call_7bd6((*this).__current_)
    }
}

impl move_iterator_1e01 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        iter_move.call_bbd9((*this).__current_)
    }
}

impl move_iterator_f688 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        iter_move.call_9632((*this).__current_)
    }
}

impl move_iterator_b91f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
        iter_move.call_be85((*this).__current_)
    }
}

impl move_iterator_RegisterInfo_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        iter_move.call_RegisterInfo_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_LoopEffects_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut LoopEffects {
        iter_move.call_LoopEffects_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_HandlerTableEntry_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
        iter_move.call_HandlerTableEntry_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_CachedDebuggingCode_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut DebugInfoImpl_CachedDebuggingCode {
        iter_move.call_CachedDebuggingCode_ptr_ref((*this).__current_)
    }
}

impl __Cr_move_iterator_State_ptr_ptr_7f617 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut State {
        iter_move.__iter_move_call_State_ptr_ptr_ref_State_ptr_ptr_ref_const_73_1e7d0((*this).__current_)
    }
}

impl move_iterator_CachedScript_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
        iter_move.call_CachedScript_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator___wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.__current_.op_add(__n)) }
}

impl move_iterator_1808 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.__current_.op_add(__n)) }
}

impl move_iterator___wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.__current_.op_add(__n)) }
}

impl move_iterator_9eee {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.__current_.op_add(__n)) }
}

impl move_iterator_02cd {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.__current_.op_add(__n)) }
}

impl move_iterator___wrap_iter_unique_ptr_Task_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter_unique_ptr_Task_ptr::op_add_assign(&raw mut (*this).__current_, __n);
        this
    }
}

impl move_iterator_1808 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter_PooledVirtualMemory_ptr::op_add_assign(&raw mut (*this).__current_, __n);
        this
    }
}

impl move_iterator___wrap_iter_PooledPage_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter_PooledPage_ptr::op_add_assign(&raw mut (*this).__current_, __n);
        this
    }
}

impl move_iterator_9eee {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter_DeserializationUnit_ptr::op_add_assign(&raw mut (*this).__current_, __n);
        this
    }
}

impl move_iterator_02cd {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter_UnpublishedWasmCode_ptr::op_add_assign(&raw mut (*this).__current_, __n);
        this
    }
}

#[inline]
pub unsafe fn op_eq_8d87(
    __x: *const move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __y: *const move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> bool {
    op_eq___wrap_iter_unique_ptr_Task_ptr_ref(
        *move_iterator___wrap_iter_unique_ptr_Task_ptr::base(__x),
        *move_iterator___wrap_iter_unique_ptr_Task_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_eq_4abf(__x: *const move_iterator_1808, __y: *const move_iterator_1808) -> bool {
    op_eq___wrap_iter_PooledVirtualMemory_ptr_ref(*move_iterator_1808::base(__x), *move_iterator_1808::base(__y))
}

#[inline]
pub unsafe fn op_eq_6d72(
    __x: *const move_iterator___wrap_iter_PooledPage_ptr,
    __y: *const move_iterator___wrap_iter_PooledPage_ptr,
) -> bool {
    op_eq___wrap_iter_PooledPage_ptr_ref(
        *move_iterator___wrap_iter_PooledPage_ptr::base(__x),
        *move_iterator___wrap_iter_PooledPage_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_eq_076d(__x: *const move_iterator_9eee, __y: *const move_iterator_9eee) -> bool {
    op_eq___wrap_iter_DeserializationUnit_ptr_ref(*move_iterator_9eee::base(__x), *move_iterator_9eee::base(__y))
}

#[inline]
pub unsafe fn op_eq_79b8(__x: *const move_iterator_02cd, __y: *const move_iterator_02cd) -> bool {
    op_eq___wrap_iter_UnpublishedWasmCode_ptr_ref(*move_iterator_02cd::base(__x), *move_iterator_02cd::base(__y))
}

#[inline]
pub unsafe fn __Cr_op_sub_State_ptr_ptr_State_ptr_ptr_move_iterator_State_ptr_ptr_ref_move_iterator_S_c2419(
    __x: *const __Cr_move_iterator_State_ptr_ptr_03b58,
    __y: *const __Cr_move_iterator_State_ptr_ptr_03b58,
) -> isize {
    rt::ptr_diff(*__Cr_move_iterator_State_ptr_ptr_03b58::base(__x), *__Cr_move_iterator_State_ptr_ptr_03b58::base(__y))
}

#[inline]
pub unsafe fn op_sub_i32_ptr_ptr_i32_ptr_ptr(
    __x: *const move_iterator_i32_ptr_ptr,
    __y: *const move_iterator_i32_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_i32_ptr_ptr::base(__x), *move_iterator_i32_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_i32_ptr_i32_ptr(__x: *const move_iterator_i32_ptr, __y: *const move_iterator_i32_ptr) -> isize {
    rt::ptr_diff(*move_iterator_i32_ptr::base(__x), *move_iterator_i32_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_8293(
    __x: *const move_iterator___state_i8_ptr_ptr,
    __y: *const move_iterator___state_i8_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator___state_i8_ptr_ptr::base(__x), *move_iterator___state_i8_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_b6fb(
    __x: *const move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __y: *const move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> isize {
    op_sub_unique_ptr_Task_ptr(
        *move_iterator___wrap_iter_unique_ptr_Task_ptr::base(__x),
        *move_iterator___wrap_iter_unique_ptr_Task_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_e134(__x: *const move_iterator_1808, __y: *const move_iterator_1808) -> isize {
    op_sub_PooledVirtualMemory_ptr(*move_iterator_1808::base(__x), *move_iterator_1808::base(__y))
}

#[inline]
pub unsafe fn op_sub_f1c2(
    __x: *const move_iterator___wrap_iter_PooledPage_ptr,
    __y: *const move_iterator___wrap_iter_PooledPage_ptr,
) -> isize {
    op_sub_PooledPage_ptr(
        *move_iterator___wrap_iter_PooledPage_ptr::base(__x),
        *move_iterator___wrap_iter_PooledPage_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_32a7(__x: *const move_iterator_9eee, __y: *const move_iterator_9eee) -> isize {
    op_sub_DeserializationUnit_ptr(*move_iterator_9eee::base(__x), *move_iterator_9eee::base(__y))
}

#[inline]
pub unsafe fn op_sub_46a0(__x: *const move_iterator_02cd, __y: *const move_iterator_02cd) -> isize {
    op_sub_UnpublishedWasmCode_ptr(*move_iterator_02cd::base(__x), *move_iterator_02cd::base(__y))
}

#[inline]
pub unsafe fn op_sub_f1ad(__x: *const move_iterator_8d64, __y: *const move_iterator_8d64) -> isize {
    rt::ptr_diff(*move_iterator_8d64::base(__x), *move_iterator_8d64::base(__y))
}

#[inline]
pub unsafe fn op_sub_f22f(
    __x: *const move_iterator_pair_i32_V8StackTraceId_ptr_ptr,
    __y: *const move_iterator_pair_i32_V8StackTraceId_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_pair_i32_V8StackTraceId_ptr_ptr::base(__x),
        *move_iterator_pair_i32_V8StackTraceId_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_3152(__x: *const move_iterator_678b, __y: *const move_iterator_678b) -> isize {
    rt::ptr_diff(*move_iterator_678b::base(__x), *move_iterator_678b::base(__y))
}

#[inline]
pub unsafe fn op_sub_535f(
    __x: *const move_iterator_pair_usize_usize_ptr_ptr,
    __y: *const move_iterator_pair_usize_usize_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_pair_usize_usize_ptr_ptr::base(__x), *move_iterator_pair_usize_usize_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_bca4(
    __x: *const move_iterator_pair_Tagged_String__i32_ptr_ptr,
    __y: *const move_iterator_pair_Tagged_String__i32_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_pair_Tagged_String__i32_ptr_ptr::base(__x),
        *move_iterator_pair_Tagged_String__i32_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_585f(__x: *const move_iterator_7035, __y: *const move_iterator_7035) -> isize {
    rt::ptr_diff(*move_iterator_7035::base(__x), *move_iterator_7035::base(__y))
}

#[inline]
pub unsafe fn op_sub_ff5c(
    __x: *const move_iterator_pair_fn_void_ptr_ptr_ptr,
    __y: *const move_iterator_pair_fn_void_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_pair_fn_void_ptr_ptr_ptr::base(__x), *move_iterator_pair_fn_void_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_8334(
    __x: *const move_iterator_unique_ptr_IdleTask_ptr_ptr,
    __y: *const move_iterator_unique_ptr_IdleTask_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_unique_ptr_IdleTask_ptr_ptr::base(__x),
        *move_iterator_unique_ptr_IdleTask_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_5ac0(
    __x: *const move_iterator_unique_ptr_Task_ptr_ptr,
    __y: *const move_iterator_unique_ptr_Task_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_unique_ptr_Task_ptr_ptr::base(__x), *move_iterator_unique_ptr_Task_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_f5bd(__x: *const move_iterator_b878, __y: *const move_iterator_b878) -> isize {
    rt::ptr_diff(*move_iterator_b878::base(__x), *move_iterator_b878::base(__y))
}

#[inline]
pub unsafe fn op_sub_563d(__x: *const move_iterator_3753, __y: *const move_iterator_3753) -> isize {
    rt::ptr_diff(*move_iterator_3753::base(__x), *move_iterator_3753::base(__y))
}

#[inline]
pub unsafe fn op_sub_93dd(__x: *const move_iterator_dd43, __y: *const move_iterator_dd43) -> isize {
    rt::ptr_diff(*move_iterator_dd43::base(__x), *move_iterator_dd43::base(__y))
}

#[inline]
pub unsafe fn op_sub_3ff8(
    __x: *const move_iterator_unique_ptr_Inspectable_ptr,
    __y: *const move_iterator_unique_ptr_Inspectable_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_unique_ptr_Inspectable_ptr::base(__x),
        *move_iterator_unique_ptr_Inspectable_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_f277(__x: *const move_iterator_5d9c, __y: *const move_iterator_5d9c) -> isize {
    rt::ptr_diff(*move_iterator_5d9c::base(__x), *move_iterator_5d9c::base(__y))
}

#[inline]
pub unsafe fn op_sub_usize_ptr_ptr_usize_ptr_ptr(
    __x: *const move_iterator_usize_ptr_ptr,
    __y: *const move_iterator_usize_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_usize_ptr_ptr::base(__x), *move_iterator_usize_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Node_ptr_ptr_Node_ptr_ptr(
    __x: *const move_iterator_Node_ptr_ptr,
    __y: *const move_iterator_Node_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Node_ptr_ptr::base(__x), *move_iterator_Node_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_6b31(
    __x: *const move_iterator_SampleInfo_ptr_ptr,
    __y: *const move_iterator_SampleInfo_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_SampleInfo_ptr_ptr::base(__x), *move_iterator_SampleInfo_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_dedd(
    __x: *const move_iterator_DeoptimizationLiteral_ptr_ptr,
    __y: *const move_iterator_DeoptimizationLiteral_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_DeoptimizationLiteral_ptr_ptr::base(__x),
        *move_iterator_DeoptimizationLiteral_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_abb1(__x: *const move_iterator_c940, __y: *const move_iterator_c940) -> isize {
    rt::ptr_diff(*move_iterator_c940::base(__x), *move_iterator_c940::base(__y))
}

#[inline]
pub unsafe fn op_sub_55ec(
    __x: *const move_iterator_Handle_TrustedObject_ptr_ptr,
    __y: *const move_iterator_Handle_TrustedObject_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_Handle_TrustedObject_ptr_ptr::base(__x),
        *move_iterator_Handle_TrustedObject_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_c126(
    __x: *const move_iterator_HeapEntry_ptr_ptr,
    __y: *const move_iterator_HeapEntry_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_HeapEntry_ptr_ptr::base(__x), *move_iterator_HeapEntry_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_ad88(
    __x: *const move_iterator_HeapGraphEdge_ptr_ptr,
    __y: *const move_iterator_HeapGraphEdge_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_HeapGraphEdge_ptr_ptr::base(__x), *move_iterator_HeapGraphEdge_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_b868(
    __x: *const move_iterator_CompressedEntry_ptr_ptr,
    __y: *const move_iterator_CompressedEntry_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_CompressedEntry_ptr_ptr::base(__x), *move_iterator_CompressedEntry_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_bf43(__x: *const move_iterator_5685, __y: *const move_iterator_5685) -> isize {
    rt::ptr_diff(*move_iterator_5685::base(__x), *move_iterator_5685::base(__y))
}

#[inline]
pub unsafe fn op_sub_f050(
    __x: *const move_iterator_BasicBlock_ptr_ptr_ptr,
    __y: *const move_iterator_BasicBlock_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_BasicBlock_ptr_ptr_ptr::base(__x), *move_iterator_BasicBlock_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_3061(
    __x: *const move_iterator_LoopStackEntry_ptr_ptr,
    __y: *const move_iterator_LoopStackEntry_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_LoopStackEntry_ptr_ptr::base(__x), *move_iterator_LoopStackEntry_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_d12b(
    __x: *const move_iterator_ExceptionHandler_ptr_ptr,
    __y: *const move_iterator_ExceptionHandler_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_ExceptionHandler_ptr_ptr::base(__x), *move_iterator_ExceptionHandler_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_3fd7(
    __x: *const move_iterator_IteratorsStates_ptr_ptr,
    __y: *const move_iterator_IteratorsStates_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_IteratorsStates_ptr_ptr::base(__x), *move_iterator_IteratorsStates_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_4559(
    __x: *const move_iterator_DFSStackEntry_ptr_ptr,
    __y: *const move_iterator_DFSStackEntry_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_DFSStackEntry_ptr_ptr::base(__x), *move_iterator_DFSStackEntry_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_8f7c(
    __x: *const move_iterator_DeoptimizationExit_ptr_ptr_ptr,
    __y: *const move_iterator_DeoptimizationExit_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_DeoptimizationExit_ptr_ptr_ptr::base(__x),
        *move_iterator_DeoptimizationExit_ptr_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_1608(
    __x: *const __Cr_move_iterator_NodeState_ptr_ptr_835d9,
    __y: *const __Cr_move_iterator_NodeState_ptr_ptr_835d9,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_NodeState_ptr_ptr_835d9::base(__x),
        *__Cr_move_iterator_NodeState_ptr_ptr_835d9::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_31b4(
    __x: *const __Cr_move_iterator_NodeState_ptr_ptr_ecaaf,
    __y: *const __Cr_move_iterator_NodeState_ptr_ptr_ecaaf,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_NodeState_ptr_ptr_ecaaf::base(__x),
        *__Cr_move_iterator_NodeState_ptr_ptr_ecaaf::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_Node_ptr_ptr_ptr_352a(
    __x: *const move_iterator_Node_ptr_ptr_ptr,
    __y: *const move_iterator_Node_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Node_ptr_ptr_ptr::base(__x), *move_iterator_Node_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_3e28(
    __x: *const __Cr_move_iterator_NodeState_ptr_ptr_7b30a,
    __y: *const __Cr_move_iterator_NodeState_ptr_ptr_7b30a,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_NodeState_ptr_ptr_7b30a::base(__x),
        *__Cr_move_iterator_NodeState_ptr_ptr_7b30a::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_1dee(
    __x: *const move_iterator_RpoNumber_ptr_ptr,
    __y: *const move_iterator_RpoNumber_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_RpoNumber_ptr_ptr::base(__x), *move_iterator_RpoNumber_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_OpIndex_ptr_ptr_OpIndex_ptr_ptr(
    __x: *const move_iterator_OpIndex_ptr_ptr,
    __y: *const move_iterator_OpIndex_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_OpIndex_ptr_ptr::base(__x), *move_iterator_OpIndex_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_60a4(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_52377,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_52377,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_52377::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_52377::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_ca90(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_d4b26::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_d4b26::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_6681(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_22235,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_22235,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_22235::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_22235::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_a8f0(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_4d193,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_4d193,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_4d193::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_4d193::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_4c89(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_54be6,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_54be6,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_54be6::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_54be6::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_7245(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_4a394,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_4a394,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_4a394::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_4a394::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_cd8e(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_7878(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_f9d47::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_f9d47::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_e729(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_b54bd::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_b54bd::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_a457(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_2c9f(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_e1a2(__x: *const move_iterator_7501, __y: *const move_iterator_7501) -> isize {
    rt::ptr_diff(*move_iterator_7501::base(__x), *move_iterator_7501::base(__y))
}

#[inline]
pub unsafe fn op_sub_feb4(__x: *const move_iterator_b4a0, __y: *const move_iterator_b4a0) -> isize {
    rt::ptr_diff(*move_iterator_b4a0::base(__x), *move_iterator_b4a0::base(__y))
}

#[inline]
pub unsafe fn op_sub_4346(__x: *const move_iterator_3cf1, __y: *const move_iterator_3cf1) -> isize {
    rt::ptr_diff(*move_iterator_3cf1::base(__x), *move_iterator_3cf1::base(__y))
}

#[inline]
pub unsafe fn op_sub_606c(__x: *const move_iterator_048d, __y: *const move_iterator_048d) -> isize {
    rt::ptr_diff(*move_iterator_048d::base(__x), *move_iterator_048d::base(__y))
}

#[inline]
pub unsafe fn op_sub_3222(__x: *const move_iterator_27bf, __y: *const move_iterator_27bf) -> isize {
    rt::ptr_diff(*move_iterator_27bf::base(__x), *move_iterator_27bf::base(__y))
}

#[inline]
pub unsafe fn op_sub_2443(__x: *const move_iterator_232d, __y: *const move_iterator_232d) -> isize {
    rt::ptr_diff(*move_iterator_232d::base(__x), *move_iterator_232d::base(__y))
}

#[inline]
pub unsafe fn op_sub_0272(__x: *const move_iterator_c613, __y: *const move_iterator_c613) -> isize {
    rt::ptr_diff(*move_iterator_c613::base(__x), *move_iterator_c613::base(__y))
}

#[inline]
pub unsafe fn op_sub_da15(__x: *const move_iterator_9b04, __y: *const move_iterator_9b04) -> isize {
    rt::ptr_diff(*move_iterator_9b04::base(__x), *move_iterator_9b04::base(__y))
}

#[inline]
pub unsafe fn op_sub_5f30(__x: *const move_iterator_1e01, __y: *const move_iterator_1e01) -> isize {
    rt::ptr_diff(*move_iterator_1e01::base(__x), *move_iterator_1e01::base(__y))
}

#[inline]
pub unsafe fn op_sub_d6c8(__x: *const move_iterator_f688, __y: *const move_iterator_f688) -> isize {
    rt::ptr_diff(*move_iterator_f688::base(__x), *move_iterator_f688::base(__y))
}

#[inline]
pub unsafe fn op_sub_66d7(__x: *const move_iterator_b91f, __y: *const move_iterator_b91f) -> isize {
    rt::ptr_diff(*move_iterator_b91f::base(__x), *move_iterator_b91f::base(__y))
}

#[inline]
pub unsafe fn op_sub_cda6(
    __x: *const move_iterator_RegisterInfo_ptr_ptr_ptr,
    __y: *const move_iterator_RegisterInfo_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_RegisterInfo_ptr_ptr_ptr::base(__x), *move_iterator_RegisterInfo_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_ae10(
    __x: *const move_iterator_LoopEffects_ptr_ptr_ptr,
    __y: *const move_iterator_LoopEffects_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_LoopEffects_ptr_ptr_ptr::base(__x), *move_iterator_LoopEffects_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_2870(
    __x: *const move_iterator_HandlerTableEntry_ptr_ptr,
    __y: *const move_iterator_HandlerTableEntry_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_HandlerTableEntry_ptr_ptr::base(__x),
        *move_iterator_HandlerTableEntry_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_2b73(
    __x: *const move_iterator_CachedDebuggingCode_ptr,
    __y: *const move_iterator_CachedDebuggingCode_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_CachedDebuggingCode_ptr::base(__x), *move_iterator_CachedDebuggingCode_ptr::base(__y))
}

#[inline]
pub unsafe fn __Cr_op_sub_State_ptr_ptr_State_ptr_ptr_move_iterator_State_ptr_ptr_ref_move_iterator_S_ff6ac(
    __x: *const __Cr_move_iterator_State_ptr_ptr_7f617,
    __y: *const __Cr_move_iterator_State_ptr_ptr_7f617,
) -> isize {
    rt::ptr_diff(*__Cr_move_iterator_State_ptr_ptr_7f617::base(__x), *__Cr_move_iterator_State_ptr_ptr_7f617::base(__y))
}

#[inline]
pub unsafe fn op_sub_e227(
    __x: *const move_iterator_CachedScript_ptr_ptr,
    __y: *const move_iterator_CachedScript_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_CachedScript_ptr_ptr::base(__x), *move_iterator_CachedScript_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn make_move_iterator___wrap_iter_unique_ptr_Task_ptr(
    __i: __wrap_iter_unique_ptr_Task_ptr,
) -> move_iterator___wrap_iter_unique_ptr_Task_ptr {
    move_iterator___wrap_iter_unique_ptr_Task_ptr::new(__i)
}

#[inline]
pub unsafe fn make_move_iterator_846e(__i: __wrap_iter_PooledVirtualMemory_ptr) -> move_iterator_1808 {
    move_iterator_1808::new(__i)
}

#[inline]
pub unsafe fn make_move_iterator___wrap_iter_PooledPage_ptr(
    __i: __wrap_iter_PooledPage_ptr,
) -> move_iterator___wrap_iter_PooledPage_ptr {
    move_iterator___wrap_iter_PooledPage_ptr::new(__i)
}

#[inline]
pub unsafe fn make_move_iterator_fca9(__i: __wrap_iter_DeserializationUnit_ptr) -> move_iterator_9eee {
    move_iterator_9eee::new(__i)
}

#[inline]
pub unsafe fn make_move_iterator_9bff(__i: __wrap_iter_UnpublishedWasmCode_ptr) -> move_iterator_02cd {
    move_iterator_02cd::new(__i)
}
