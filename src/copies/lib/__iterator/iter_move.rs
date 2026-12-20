// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/iter_move.h

use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__iterator::iter_move::__fn;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::regex::__state_i8;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::bytecode_analysis::{BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry, LoopInfo};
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

impl __fn {
    #[inline]
    pub unsafe fn __iter_move_call_State_ptr_ptr_ref_State_ptr_ptr_ref_const_73_5127d(
        self,
        __i: *mut *mut Formatter_State,
    ) -> *mut *mut Formatter_State {
        __i
    }

    #[inline]
    pub unsafe fn call_b4ce(self, __i: __wrap_iter_unique_ptr_Task_ptr) -> *mut __Cr_unique_ptr_Task_abff1 {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn call_5006(self, __i: __wrap_iter_PooledVirtualMemory_ptr) -> *mut MemoryPool_PooledVirtualMemory {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn call___wrap_iter_PooledPage_ptr_ref(self, __i: __wrap_iter_PooledPage_ptr) -> *mut PooledPage {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn call_8cbd(self, __i: __wrap_iter_DeserializationUnit_ptr) -> *mut DeserializationUnit {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn call_e9cf(self, __i: __wrap_iter_UnpublishedWasmCode_ptr) -> *mut UnpublishedWasmCode {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_28818(self, __i: *mut i32) -> *mut i32 { __i }

    #[inline]
    pub unsafe fn call_i32_ptr_ptr_ref(self, __i: *mut *mut i32) -> *mut *mut i32 { __i }

    #[inline]
    pub unsafe fn call_i32_ptr(self, __i: *mut i32) -> *mut i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_e2adf(self, __i: *mut i32) -> *mut i32 { __i }

    #[inline]
    pub unsafe fn call___state_i8_ptr_ptr_ref(self, __i: *mut *mut __state_i8) -> *mut *mut __state_i8 { __i }

    #[inline]
    pub unsafe fn call_fae1(
        self,
        __i: *mut *mut pair_const_PendingAssessment_ptr_i32,
    ) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
        __i
    }

    #[inline]
    pub unsafe fn call_0013(self, __i: *mut *mut pair_i32_V8StackTraceId) -> *mut *mut pair_i32_V8StackTraceId { __i }

    #[inline]
    pub unsafe fn call_4531(self, __i: *mut pair_span_const_u8_f2cd) -> *mut pair_span_const_u8_f2cd { __i }

    #[inline]
    pub unsafe fn call_pair_usize_usize_ptr_ptr_ref(
        self,
        __i: *mut *mut pair_usize_usize,
    ) -> *mut *mut pair_usize_usize {
        __i
    }

    #[inline]
    pub unsafe fn call_e08f(self, __i: *mut *mut pair_Tagged_String__i32) -> *mut *mut pair_Tagged_String__i32 { __i }

    #[inline]
    pub unsafe fn call_01a6(
        self,
        __i: *mut *mut pair_Nestability_unique_ptr_Task,
    ) -> *mut *mut pair_Nestability_unique_ptr_Task {
        __i
    }

    #[inline]
    pub unsafe fn call_pair_fn_void_ptr_ptr_ptr_ref(
        self,
        __i: *mut *mut __Cr_pair_fn_void_ptr_77475,
    ) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
        __i
    }

    #[inline]
    pub unsafe fn call_unique_ptr_IdleTask_ptr_ptr_ref(
        self,
        __i: *mut *mut unique_ptr_IdleTask,
    ) -> *mut *mut unique_ptr_IdleTask {
        __i
    }

    #[inline]
    pub unsafe fn call_unique_ptr_Task_ptr_ptr_ref(
        self,
        __i: *mut *mut __Cr_unique_ptr_Task_abff1,
    ) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
        __i
    }

    #[inline]
    pub unsafe fn call_8692(
        self,
        __i: *mut *mut unique_ptr_TurbofanCompilationJob,
    ) -> *mut *mut unique_ptr_TurbofanCompilationJob {
        __i
    }

    #[inline]
    pub unsafe fn call_9569(self, __i: *mut *mut unique_ptr_DelayedEventBase) -> *mut *mut unique_ptr_DelayedEventBase {
        __i
    }

    #[inline]
    pub unsafe fn call_aeb8(self, __i: *mut *mut unique_ptr_V8ConsoleMessage) -> *mut *mut unique_ptr_V8ConsoleMessage {
        __i
    }

    #[inline]
    pub unsafe fn call_unique_ptr_Inspectable_ptr_ref(
        self,
        __i: *mut unique_ptr_Inspectable,
    ) -> *mut unique_ptr_Inspectable {
        __i
    }

    #[inline]
    pub unsafe fn call_c45e(self, __i: *mut *mut vector_DeserializationUnit) -> *mut *mut vector_DeserializationUnit {
        __i
    }

    #[inline]
    pub unsafe fn call_usize_ptr_ptr_ref(self, __i: *mut *mut usize) -> *mut *mut usize { __i }

    #[inline]
    pub unsafe fn __iter_move_call_Node_ptr_ptr_ref_Node_ptr_ptr_ref_const_73_8ae89(
        self,
        __i: *mut *mut AllocationProfile_Node,
    ) -> *mut *mut AllocationProfile_Node {
        __i
    }

    #[inline]
    pub unsafe fn call_SampleInfo_ptr_ptr_ref(
        self,
        __i: *mut *mut CpuProfile_SampleInfo,
    ) -> *mut *mut CpuProfile_SampleInfo {
        __i
    }

    #[inline]
    pub unsafe fn call_ece5(self, __i: *mut *mut DeoptimizationLiteral) -> *mut *mut DeoptimizationLiteral { __i }

    #[inline]
    pub unsafe fn call_96ec(
        self,
        __i: *mut *mut Handle_InState_SourceTextModule_5_6,
    ) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
        __i
    }

    #[inline]
    pub unsafe fn call_Handle_TrustedObject_ptr_ptr_ref(
        self,
        __i: *mut *mut Handle_TrustedObject,
    ) -> *mut *mut Handle_TrustedObject {
        __i
    }

    #[inline]
    pub unsafe fn call_HeapEntry_ptr_ptr_ref(self, __i: *mut *mut HeapEntry) -> *mut *mut HeapEntry { __i }

    #[inline]
    pub unsafe fn call_HeapGraphEdge_ptr_ptr_ref(self, __i: *mut *mut HeapGraphEdge) -> *mut *mut HeapGraphEdge { __i }

    #[inline]
    pub unsafe fn call_CompressedEntry_ptr_ptr_ref(
        self,
        __i: *mut *mut SafepointTableBuilder_CompressedEntry,
    ) -> *mut *mut SafepointTableBuilder_CompressedEntry {
        __i
    }

    #[inline]
    pub unsafe fn call_14c6(self, __i: *mut *mut *mut TurbofanCompilationJob) -> *mut *mut *mut TurbofanCompilationJob {
        __i
    }

    #[inline]
    pub unsafe fn call_BasicBlock_ptr_ptr_ptr_ref(self, __i: *mut *mut *mut BasicBlock) -> *mut *mut *mut BasicBlock {
        __i
    }

    #[inline]
    pub unsafe fn call_LoopStackEntry_ptr_ptr_ref(
        self,
        __i: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    ) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        __i
    }

    #[inline]
    pub unsafe fn call_ExceptionHandler_ptr_ptr_ref(
        self,
        __i: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    ) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
        __i
    }

    #[inline]
    pub unsafe fn call_IteratorsStates_ptr_ptr_ref(
        self,
        __i: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    ) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        __i
    }

    #[inline]
    pub unsafe fn call_DFSStackEntry_ptr_ptr_ref(
        self,
        __i: *mut *mut ControlEquivalence_DFSStackEntry,
    ) -> *mut *mut ControlEquivalence_DFSStackEntry {
        __i
    }

    #[inline]
    pub unsafe fn call_2f03(self, __i: *mut *mut *mut DeoptimizationExit) -> *mut *mut *mut DeoptimizationExit { __i }

    #[inline]
    pub unsafe fn __iter_move_call_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_const_73_d4698(
        self,
        __i: *mut *mut EffectGraphReducer_NodeState,
    ) -> *mut *mut EffectGraphReducer_NodeState {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_const_73_c2b30(
        self,
        __i: *mut *mut GraphReducer_NodeState,
    ) -> *mut *mut GraphReducer_NodeState {
        __i
    }

    #[inline]
    pub unsafe fn call_LoopInfo_ptr_ref(self, __i: *mut LoopInfo) -> *mut LoopInfo { __i }

    #[inline]
    pub unsafe fn call_LoopInfo_ptr(self, __i: *mut LoopInfo) -> *mut LoopInfo { __i }

    #[inline]
    pub unsafe fn call_Node_ptr_ptr_ptr_ref(self, __i: *mut *mut *mut Node) -> *mut *mut *mut Node { __i }

    #[inline]
    pub unsafe fn __iter_move_call_NodeState_ptr_ptr_ref_NodeState_ptr_ptr_ref_const_73_d8119(
        self,
        __i: *mut *mut RepresentationSelector_NodeState,
    ) -> *mut *mut RepresentationSelector_NodeState {
        __i
    }

    #[inline]
    pub unsafe fn call_RpoNumber_ptr_ptr_ref(self, __i: *mut *mut RpoNumber) -> *mut *mut RpoNumber { __i }

    #[inline]
    pub unsafe fn call_OpIndex_ptr_ptr_ref(self, __i: *mut *mut OpIndex) -> *mut *mut OpIndex { __i }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_861a0(
        self,
        __i: *mut *mut SnapshotTable_bool_SnapshotData,
    ) -> *mut *mut SnapshotTable_bool_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_70a85(
        self,
        __i: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_5349a(
        self,
        __i: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_a91ec(
        self,
        __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_cb373(
        self,
        __i: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_bf17d(
        self,
        __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_977d7(
        self,
        __i: *mut *mut SnapshotTable_8e6a_SnapshotData,
    ) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_27696(
        self,
        __i: *mut *mut SnapshotTable_Type_SnapshotData,
    ) -> *mut *mut SnapshotTable_Type_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_83676(
        self,
        __i: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_17656(
        self,
        __i: *mut *mut FieldValuesTable_SnapshotData,
    ) -> *mut *mut FieldValuesTable_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_33070(
        self,
        __i: *mut *mut SnapshotTable_ValueType_SnapshotData,
    ) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn call_68dd(
        self,
        __i: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_6f2e(
        self,
        __i: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_dbd5(
        self,
        __i: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_40dd(
        self,
        __i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        __i
    }

    #[inline]
    pub unsafe fn call_afbf(
        self,
        __i: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
        __i
    }

    #[inline]
    pub unsafe fn call_7ac8(
        self,
        __i: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        __i
    }

    #[inline]
    pub unsafe fn call_ab4b(self, __i: *mut *mut SnapshotTableEntry_9c35) -> *mut *mut SnapshotTableEntry_9c35 { __i }

    #[inline]
    pub unsafe fn call_7bd6(
        self,
        __i: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_bbd9(
        self,
        __i: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_9632(
        self,
        __i: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        __i
    }

    #[inline]
    pub unsafe fn call_be85(
        self,
        __i: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_RegisterInfo_ptr_ptr_ptr_ref(
        self,
        __i: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        __i
    }

    #[inline]
    pub unsafe fn call_LoopEffects_ptr_ptr_ptr_ref(
        self,
        __i: *mut *mut *mut LoopEffects,
    ) -> *mut *mut *mut LoopEffects {
        __i
    }

    #[inline]
    pub unsafe fn call_HandlerTableEntry_ptr_ptr_ref(
        self,
        __i: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    ) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
        __i
    }

    #[inline]
    pub unsafe fn call_CachedDebuggingCode_ptr_ref(
        self,
        __i: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> *mut DebugInfoImpl_CachedDebuggingCode {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_State_ptr_ptr_ref_State_ptr_ptr_ref_const_73_1e7d0(
        self,
        __i: *mut *mut State,
    ) -> *mut *mut State {
        __i
    }

    #[inline]
    pub unsafe fn call_CachedScript_ptr_ptr_ref(
        self,
        __i: *mut *mut V8DebuggerAgentImpl_CachedScript,
    ) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
        __i
    }
}
