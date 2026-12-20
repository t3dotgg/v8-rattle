//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_destructor.h

use crate::include::v8_profiler::AllocationProfile_Node;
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
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Node_ptr_7b282, __Cr_allocator_State_e6ba3, __Cr_allocator_State_f7dd1,
    __Cr_allocator_pair_fn_void_ptr_54781, allocator_8103, allocator_CachedScript, allocator_HeapEntry,
    allocator_HeapGraphEdge, allocator_Node, allocator_SampleInfo, allocator_TurbofanCompilationJob_ptr,
    allocator___state_i8, allocator_i32, allocator_pair_Nestability_unique_ptr_Task, allocator_pair_Tagged_String__i32,
    allocator_pair_i32_V8StackTraceId, allocator_pair_usize_usize, allocator_unique_ptr_DelayedEventBase,
    allocator_unique_ptr_IdleTask, allocator_unique_ptr_Task, allocator_unique_ptr_V8ConsoleMessage,
    allocator_vector_DeserializationUnit,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f,
    __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a,
    __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d, __Cr_allocator_traits_allocator_Node_ptr_8c314,
    __Cr_allocator_traits_allocator_State_19e6e, __Cr_allocator_traits_allocator_State_59a1e,
    __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f, allocator_traits_02da, allocator_traits_077e,
    allocator_traits_0d5d, allocator_traits_1574, allocator_traits_1ac4, allocator_traits_26cc, allocator_traits_2b48,
    allocator_traits_319e, allocator_traits_3414, allocator_traits_3d40, allocator_traits_414e, allocator_traits_4206,
    allocator_traits_4546, allocator_traits_4621, allocator_traits_47f2, allocator_traits_5091, allocator_traits_55c9,
    allocator_traits_6095, allocator_traits_61fb, allocator_traits_6213, allocator_traits_68e2, allocator_traits_6da9,
    allocator_traits_70e7, allocator_traits_757a, allocator_traits_7f3a, allocator_traits_8ab7, allocator_traits_8bd2,
    allocator_traits_8d80, allocator_traits_8e71, allocator_traits_8f02, allocator_traits_927a, allocator_traits_9367,
    allocator_traits_9439, allocator_traits_9b75, allocator_traits_RecyclingZoneAllocator_Node_ptr,
    allocator_traits_RecyclingZoneAllocator_OpIndex, allocator_traits_RecyclingZoneAllocator_RpoNumber,
    allocator_traits_RecyclingZoneAllocator_i32, allocator_traits_RecyclingZoneAllocator_usize, allocator_traits_a53d,
    allocator_traits_allocator_CachedScript, allocator_traits_allocator_HeapEntry,
    allocator_traits_allocator_HeapGraphEdge, allocator_traits_allocator_Node, allocator_traits_allocator_SampleInfo,
    allocator_traits_allocator___state_i8, allocator_traits_allocator_i32, allocator_traits_allocator_pair_usize_usize,
    allocator_traits_allocator_unique_ptr_IdleTask, allocator_traits_allocator_unique_ptr_Task, allocator_traits_b058,
    allocator_traits_be11, allocator_traits_c11d, allocator_traits_c927, allocator_traits_ca48, allocator_traits_cd8a,
    allocator_traits_dbb2, allocator_traits_dd0b, allocator_traits_faa3,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_DelayedEventBase, unique_ptr_IdleTask, unique_ptr_TurbofanCompilationJob,
    unique_ptr_V8ConsoleMessage,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32,
    pair_const_PendingAssessment_ptr_i32, pair_i32_V8StackTraceId,
};
use crate::src::copies::lib::__vector::vector::vector_DeserializationUnit;
use crate::src::handles::handles::{Handle_InState_SourceTextModule_5_6, Handle_TrustedObject};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::profiler::profile_generator::CpuProfile_SampleInfo;
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator_0574, RecyclingZoneAllocator_120f, RecyclingZoneAllocator_53d5, RecyclingZoneAllocator_60cc,
    RecyclingZoneAllocator_61d1, RecyclingZoneAllocator_6d78, RecyclingZoneAllocator_9251,
    RecyclingZoneAllocator_BasicBlock_ptr, RecyclingZoneAllocator_CompressedEntry,
    RecyclingZoneAllocator_DFSStackEntry, RecyclingZoneAllocator_DeoptimizationExit_ptr,
    RecyclingZoneAllocator_DeoptimizationLiteral, RecyclingZoneAllocator_ExceptionHandler,
    RecyclingZoneAllocator_Handle_TrustedObject, RecyclingZoneAllocator_HandlerTableEntry,
    RecyclingZoneAllocator_IteratorsStates, RecyclingZoneAllocator_LoopEffects_ptr,
    RecyclingZoneAllocator_LoopStackEntry, RecyclingZoneAllocator_Node_ptr, RecyclingZoneAllocator_OpIndex,
    RecyclingZoneAllocator_RegisterInfo_ptr, RecyclingZoneAllocator_RpoNumber, RecyclingZoneAllocator_b59e,
    RecyclingZoneAllocator_b8d8, RecyclingZoneAllocator_ba6a, RecyclingZoneAllocator_da3e, RecyclingZoneAllocator_f1a1,
    RecyclingZoneAllocator_f760, RecyclingZoneAllocator_i32, RecyclingZoneAllocator_usize,
    internal_RecyclingZoneAllocator_NodeState_4261c, internal_RecyclingZoneAllocator_NodeState_9628a,
    internal_RecyclingZoneAllocator_NodeState_bd13e, internal_RecyclingZoneAllocator_SnapshotData_2b7b6,
    internal_RecyclingZoneAllocator_SnapshotData_2f703, internal_RecyclingZoneAllocator_SnapshotData_4ef00,
    internal_RecyclingZoneAllocator_SnapshotData_79755, internal_RecyclingZoneAllocator_SnapshotData_8f521,
    internal_RecyclingZoneAllocator_SnapshotData_b67b5, internal_RecyclingZoneAllocator_SnapshotData_c9ef4,
    internal_RecyclingZoneAllocator_SnapshotData_d42ce, internal_RecyclingZoneAllocator_SnapshotData_dcdaa,
    internal_RecyclingZoneAllocator_SnapshotData_de640, internal_RecyclingZoneAllocator_SnapshotData_faffd,
};
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocator_destructor_allocator_State_b028e {
    pub __alloc_: *mut __Cr_allocator_State_f7dd1,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_i32 {
    pub __alloc_: *mut allocator_i32,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator___state_i8 {
    pub __alloc_: *mut allocator___state_i8,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_2012 {
    pub __alloc_: *mut allocator_pair_i32_V8StackTraceId,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_pair_usize_usize {
    pub __alloc_: *mut allocator_pair_usize_usize,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_3059 {
    pub __alloc_: *mut allocator_pair_Tagged_String__i32,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_309f {
    pub __alloc_: *mut allocator_pair_Nestability_unique_ptr_Task,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_pair_fn_void_ptr {
    pub __alloc_: *mut __Cr_allocator_pair_fn_void_ptr_54781,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_unique_ptr_IdleTask {
    pub __alloc_: *mut allocator_unique_ptr_IdleTask,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_unique_ptr_Task {
    pub __alloc_: *mut allocator_unique_ptr_Task,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_6193 {
    pub __alloc_: *mut allocator_8103,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_0c37 {
    pub __alloc_: *mut allocator_unique_ptr_DelayedEventBase,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_b2ab {
    pub __alloc_: *mut allocator_unique_ptr_V8ConsoleMessage,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_23b0 {
    pub __alloc_: *mut allocator_vector_DeserializationUnit,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Node {
    pub __alloc_: *mut allocator_Node,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_SampleInfo {
    pub __alloc_: *mut allocator_SampleInfo,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_HeapEntry {
    pub __alloc_: *mut allocator_HeapEntry,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_HeapGraphEdge {
    pub __alloc_: *mut allocator_HeapGraphEdge,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_9cdc {
    pub __alloc_: *mut allocator_TurbofanCompilationJob_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Node_ptr {
    pub __alloc_: *mut __Cr_allocator_Node_ptr_7b282,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocator_destructor_allocator_State_19437 {
    pub __alloc_: *mut __Cr_allocator_State_e6ba3,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_CachedScript {
    pub __alloc_: *mut allocator_CachedScript,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_RecyclingZoneAllocator_i32 {
    pub __alloc_: *mut RecyclingZoneAllocator_i32,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_7b21 {
    pub __alloc_: *mut RecyclingZoneAllocator_120f,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_RecyclingZoneAllocator_usize {
    pub __alloc_: *mut RecyclingZoneAllocator_usize,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_3197 {
    pub __alloc_: *mut RecyclingZoneAllocator_DeoptimizationLiteral,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_99a7 {
    pub __alloc_: *mut RecyclingZoneAllocator_0574,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_3196 {
    pub __alloc_: *mut RecyclingZoneAllocator_Handle_TrustedObject,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_fdc4 {
    pub __alloc_: *mut RecyclingZoneAllocator_CompressedEntry,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_b746 {
    pub __alloc_: *mut RecyclingZoneAllocator_BasicBlock_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_a98b {
    pub __alloc_: *mut RecyclingZoneAllocator_LoopStackEntry,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_bcb0 {
    pub __alloc_: *mut RecyclingZoneAllocator_ExceptionHandler,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_0468 {
    pub __alloc_: *mut RecyclingZoneAllocator_IteratorsStates,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_b66d {
    pub __alloc_: *mut RecyclingZoneAllocator_DFSStackEntry,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_00f3 {
    pub __alloc_: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_a5ec1 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_NodeState_4261c,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_50658 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_NodeState_bd13e,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_RecyclingZoneAllocator_Node_ptr {
    pub __alloc_: *mut RecyclingZoneAllocator_Node_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_b3d89 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_NodeState_9628a,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_RecyclingZoneAllocator_RpoNumber {
    pub __alloc_: *mut RecyclingZoneAllocator_RpoNumber,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_RecyclingZoneAllocator_OpIndex {
    pub __alloc_: *mut RecyclingZoneAllocator_OpIndex,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_9ea0 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_d42ce,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_953a {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_4ef00,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_6776 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_dcdaa,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_cbd5 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_faffd,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_27ca {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_8f521,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_ead1 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_b67b5,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_9a30 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_de640,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_f2ce {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_2b7b6,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_8fc2 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_2f703,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_2ce2 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_79755,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_187c {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_c9ef4,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_80b7 {
    pub __alloc_: *mut RecyclingZoneAllocator_9251,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_76dc {
    pub __alloc_: *mut RecyclingZoneAllocator_b8d8,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_8e95 {
    pub __alloc_: *mut RecyclingZoneAllocator_53d5,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_a292 {
    pub __alloc_: *mut RecyclingZoneAllocator_ba6a,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_58ca {
    pub __alloc_: *mut RecyclingZoneAllocator_f1a1,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_67d9 {
    pub __alloc_: *mut RecyclingZoneAllocator_6d78,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_6b16 {
    pub __alloc_: *mut RecyclingZoneAllocator_60cc,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_015f {
    pub __alloc_: *mut RecyclingZoneAllocator_da3e,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_2c8c {
    pub __alloc_: *mut RecyclingZoneAllocator_b59e,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_95ee {
    pub __alloc_: *mut RecyclingZoneAllocator_f760,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_3577 {
    pub __alloc_: *mut RecyclingZoneAllocator_61d1,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_e718 {
    pub __alloc_: *mut RecyclingZoneAllocator_RegisterInfo_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_501d {
    pub __alloc_: *mut RecyclingZoneAllocator_LoopEffects_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_3698 {
    pub __alloc_: *mut RecyclingZoneAllocator_HandlerTableEntry,
    pub __s_: usize,
}

impl __Cr___allocator_destructor_allocator_State_b028e {
    #[inline]
    pub unsafe fn new(__a: *mut __Cr_allocator_State_f7dd1, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_i32 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_i32, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator___state_i8 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator___state_i8, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_2012 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_pair_i32_V8StackTraceId, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_pair_usize_usize {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_pair_usize_usize, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_3059 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_pair_Tagged_String__i32, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_309f {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_pair_Nestability_unique_ptr_Task, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut __Cr_allocator_pair_fn_void_ptr_54781, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_unique_ptr_IdleTask, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_unique_ptr_Task {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_unique_ptr_Task, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_6193 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_8103, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_0c37 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_unique_ptr_DelayedEventBase, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_b2ab {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_unique_ptr_V8ConsoleMessage, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_23b0 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_vector_DeserializationUnit, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_Node {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_Node, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_SampleInfo {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_SampleInfo, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_HeapEntry {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_HeapEntry, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_HeapGraphEdge {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_HeapGraphEdge, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_9cdc {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_TurbofanCompilationJob_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_Node_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut __Cr_allocator_Node_ptr_7b282, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __Cr___allocator_destructor_allocator_State_19437 {
    #[inline]
    pub unsafe fn new(__a: *mut __Cr_allocator_State_e6ba3, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_CachedScript {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_CachedScript, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_i32, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_7b21 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_120f, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_RecyclingZoneAllocator_usize {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_usize, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_3197 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_DeoptimizationLiteral, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_99a7 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_0574, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_3196 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_Handle_TrustedObject, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_fdc4 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_CompressedEntry, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_b746 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_BasicBlock_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_a98b {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_LoopStackEntry, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_bcb0 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_ExceptionHandler, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_0468 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_IteratorsStates, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_b66d {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_DFSStackEntry, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_00f3 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_a5ec1 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_NodeState_4261c, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_50658 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_NodeState_bd13e, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_Node_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_b3d89 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_NodeState_9628a, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_RpoNumber, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_OpIndex, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_9ea0 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_d42ce, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_953a {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_4ef00, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_6776 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_dcdaa, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_cbd5 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_faffd, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_27ca {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_8f521, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_ead1 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_b67b5, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_9a30 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_de640, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_f2ce {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_2b7b6, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_8fc2 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_2f703, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_2ce2 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_79755, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_187c {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_c9ef4, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_80b7 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_9251, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_76dc {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_b8d8, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_8e95 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_53d5, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_a292 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_ba6a, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_58ca {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_f1a1, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_67d9 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_6d78, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_6b16 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_60cc, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_015f {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_da3e, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_2c8c {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_b59e, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_95ee {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_f760, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_3577 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_61d1, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_e718 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_RegisterInfo_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_501d {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_LoopEffects_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_3698 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_HandlerTableEntry, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __Cr___allocator_destructor_allocator_State_b028e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut Formatter_State) {
        __Cr_allocator_traits_allocator_State_19e6e::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut i32) {
        allocator_traits_allocator_i32::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator___state_i8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __state_i8) {
        allocator_traits_allocator___state_i8::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_2012 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut pair_i32_V8StackTraceId) {
        allocator_traits_4206::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_pair_usize_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut pair_usize_usize) {
        allocator_traits_allocator_pair_usize_usize::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_3059 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut pair_Tagged_String__i32) {
        allocator_traits_3d40::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_309f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut pair_Nestability_unique_ptr_Task) {
        allocator_traits_ca48::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __Cr_pair_fn_void_ptr_77475) {
        __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut unique_ptr_IdleTask) {
        allocator_traits_allocator_unique_ptr_IdleTask::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_unique_ptr_Task {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __Cr_unique_ptr_Task_abff1) {
        allocator_traits_allocator_unique_ptr_Task::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_6193 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut unique_ptr_TurbofanCompilationJob) {
        allocator_traits_c11d::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_0c37 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut unique_ptr_DelayedEventBase) {
        allocator_traits_2b48::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_b2ab {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut unique_ptr_V8ConsoleMessage) {
        allocator_traits_319e::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_23b0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut vector_DeserializationUnit) {
        allocator_traits_a53d::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_Node {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut AllocationProfile_Node) {
        allocator_traits_allocator_Node::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_SampleInfo {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut CpuProfile_SampleInfo) {
        allocator_traits_allocator_SampleInfo::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_HeapEntry {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut HeapEntry) {
        allocator_traits_allocator_HeapEntry::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_HeapGraphEdge {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut HeapGraphEdge) {
        allocator_traits_allocator_HeapGraphEdge::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_9cdc {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut TurbofanCompilationJob) {
        allocator_traits_cd8a::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_Node_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut Node) {
        __Cr_allocator_traits_allocator_Node_ptr_8c314::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __Cr___allocator_destructor_allocator_State_19437 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut State) {
        __Cr_allocator_traits_allocator_State_59a1e::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_CachedScript {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut V8DebuggerAgentImpl_CachedScript) {
        allocator_traits_allocator_CachedScript::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut i32) {
        allocator_traits_RecyclingZoneAllocator_i32::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_7b21 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut pair_const_PendingAssessment_ptr_i32) {
        allocator_traits_6213::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut usize) {
        allocator_traits_RecyclingZoneAllocator_usize::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_3197 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut DeoptimizationLiteral) {
        allocator_traits_414e::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_99a7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut Handle_InState_SourceTextModule_5_6) {
        allocator_traits_b058::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_3196 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut Handle_TrustedObject) {
        allocator_traits_5091::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_fdc4 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SafepointTableBuilder_CompressedEntry) {
        allocator_traits_6095::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_b746 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut BasicBlock) {
        allocator_traits_4621::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_a98b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry) {
        allocator_traits_55c9::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_bcb0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut BytecodeGraphBuilder_ExceptionHandler) {
        allocator_traits_8ab7::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_0468 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates) {
        allocator_traits_3414::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_b66d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut ControlEquivalence_DFSStackEntry) {
        allocator_traits_9b75::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_00f3 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut DeoptimizationExit) {
        allocator_traits_be11::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_a5ec1 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut EffectGraphReducer_NodeState) {
        __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_50658 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut GraphReducer_NodeState) {
        __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut Node) {
        allocator_traits_RecyclingZoneAllocator_Node_ptr::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_b3d89 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut RepresentationSelector_NodeState) {
        __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut RpoNumber) {
        allocator_traits_RecyclingZoneAllocator_RpoNumber::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_RecyclingZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut OpIndex) {
        allocator_traits_RecyclingZoneAllocator_OpIndex::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_9ea0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_bool_SnapshotData) {
        allocator_traits_9439::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_953a {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData) {
        allocator_traits_1ac4::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_6776 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_MapMaskAndOr_SnapshotData) {
        allocator_traits_077e::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_cbd5 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496) {
        allocator_traits_0d5d::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_27ca {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_OpIndex_VariableData_SnapshotData) {
        allocator_traits_7f3a::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_ead1 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db) {
        allocator_traits_02da::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_9a30 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_8e6a_SnapshotData) {
        allocator_traits_47f2::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_f2ce {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_Type_SnapshotData) {
        allocator_traits_9367::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_8fc2 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_ValueNode_ptr_SnapshotData) {
        allocator_traits_1574::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_2ce2 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut FieldValuesTable_SnapshotData) {
        allocator_traits_8bd2::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_187c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_ValueType_SnapshotData) {
        allocator_traits_dbb2::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_80b7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_bool_NoKeyData) {
        allocator_traits_c927::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_76dc {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData) {
        allocator_traits_927a::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_8e95 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData) {
        allocator_traits_8d80::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_a292 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1) {
        allocator_traits_68e2::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_58ca {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_OpIndex_VariableData) {
        allocator_traits_6da9::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_67d9 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b) {
        allocator_traits_4546::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_6b16 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_9c35) {
        allocator_traits_faa3::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_015f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_Type_NoKeyData) {
        allocator_traits_8e71::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_2c8c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData) {
        allocator_traits_757a::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_95ee {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField) {
        allocator_traits_70e7::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_3577 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_ValueType_NoKeyData) {
        allocator_traits_26cc::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_e718 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut BytecodeRegisterOptimizer_RegisterInfo) {
        allocator_traits_8f02::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_501d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut LoopEffects) {
        allocator_traits_61fb::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_3698 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut MaglevGraphBuilder_HandlerTableEntry) {
        allocator_traits_dd0b::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}
