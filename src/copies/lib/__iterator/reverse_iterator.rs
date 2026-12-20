// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::lib::__ranges::transform_view::{
    ranges_op_eq___iterator_0_ref___iterator_0_ref_16395, ranges_op_eq___iterator_0_ref___iterator_0_ref_66558,
    ranges_op_eq___iterator_0_ref___iterator_0_ref_787f6, ranges_op_eq___iterator_0_ref___iterator_0_ref_8aa53,
    ranges_op_eq___iterator_0_ref___iterator_0_ref_9a7d9, ranges_op_eq___iterator_0_ref___iterator_0_ref_a86ac,
    ranges_op_eq___iterator_0_ref___iterator_0_ref_ae39b, ranges_op_eq___iterator_0_ref___iterator_0_ref_afdb8,
    ranges_op_eq___iterator_0_ref___iterator_0_ref_b66ee, ranges_op_eq___iterator_0_ref___iterator_0_ref_b9e51,
    ranges_op_eq___iterator_0_ref___iterator_0_ref_f2d6c,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
};
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::backend::instruction::{Instruction, InstructionBlock, MoveOperands};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector::PushParameter;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::{
    Block, Graph_OpIndexIterator, Graph_OperationIterator_Operation_Graph,
    Graph_OperationIterator_const_Operation_const_Graph,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Operation, SwitchOp_Case};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_LogEntry, FieldValuesTable_SnapshotData, SnapshotTable_8e6a_LogEntry,
    SnapshotTable_8e6a_SnapshotData, SnapshotTable_MapMaskAndOr_LogEntry, SnapshotTable_MapMaskAndOr_SnapshotData,
    SnapshotTable_OpIndex_VariableData_LogEntry, SnapshotTable_OpIndex_VariableData_SnapshotData,
    SnapshotTable_Type_LogEntry, SnapshotTable_Type_SnapshotData, SnapshotTable_ValueNode_ptr_LogEntry,
    SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_LogEntry, SnapshotTable_ValueType_SnapshotData,
    SnapshotTable_bool_LogEntry, SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_LogEntry,
    SnapshotTable_const_ValueNode_ptr_SnapshotData, turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
    turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
};
use crate::src::copies::base::iterator::{DerefPtrIterator_Block, DerefPtrIterator_const_Block};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_Chunk_ptr_0c112, __Cr___wrap_iter_Chunk_ptr_407ac, __Cr___wrap_iter_Chunk_ptr_68dd6,
    __Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_c486d,
    __Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_e4cb2,
    __Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_fff64, __wrap_iter_0d59, __wrap_iter_CaseInfo_ptr,
    __wrap_iter_ContextChainElement_ptr, __wrap_iter_Handle_SharedFunctionInfo_ptr,
    __wrap_iter_NewCompiledDataForCachedSfi_ptr, __wrap_iter_PreFinalizer_ptr,
    __wrap_iter_Tagged_SharedFunctionInfo_ptr, __wrap_iter_WasmExport_ptr, __wrap_iter_const_CodeEntryAndPosition_ptr,
    __wrap_iter_const_CodeEntry_ptr_ptr, __wrap_iter_const_VirtualMemory_ptr, __wrap_iter_ed40,
    __wrap_iter_unique_ptr_CpuProfile_ptr, op_eq___wrap_iter_0d59_ref, op_eq___wrap_iter_CaseInfo_ptr_ref,
    op_eq___wrap_iter_ContextChainElement_ptr_ref, op_eq___wrap_iter_Handle_SharedFunctionInfo_ptr_ref,
    op_eq___wrap_iter_NewCompiledDataForCachedSfi_ptr_ref, op_eq___wrap_iter_PreFinalizer_ptr_ref,
    op_eq___wrap_iter_Tagged_SharedFunctionInfo_ptr_ref, op_eq___wrap_iter_WasmExport_ptr_ref,
    op_eq___wrap_iter_const_CodeEntryAndPosition_ptr_ref, op_eq___wrap_iter_const_CodeEntry_ptr_ptr_ref,
    op_eq___wrap_iter_const_VirtualMemory_ptr_ref, op_eq___wrap_iter_ed40_ref,
    op_eq___wrap_iter_unique_ptr_CpuProfile_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_CpuProfile;
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_Segment_007c, __tree_const_iterator_Segment_0c68, __tree_const_iterator_Segment_0f25,
    __tree_const_iterator_Segment_12e2, op_ne___tree_const_iterator_Segment_007c_ref,
    op_ne___tree_const_iterator_Segment_0c68_ref, op_ne___tree_const_iterator_Segment_0f25_ref,
    op_ne___tree_const_iterator_Segment_12e2_ref,
};
use crate::src::copies::lib::__utility::pair::{
    pair_const_i32_CaseClause_ptr, pair_const_usize_JitAllocation, pair_i32_Node_ptr, pair_span_const_u8_f2cd,
    pair_span_const_u8_span_const_u8,
};
use crate::src::copies::lib::map::{__map_const_iterator_ac2a, __map_iterator_ea85};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::Handle_SharedFunctionInfo;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::maglev::maglev_assembler::RepeatIterator_Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_ir::Input;
use crate::src::maglev::turbolev_escape_analysis::EscapeAnalysisData_LoopHeader;
use crate::src::objects::tagged::Tagged_SharedFunctionInfo;
use crate::src::parsing::scanner_character_streams::{ChunkedStream_u16_Chunk, ChunkedStream_u8_Chunk};
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_Segment, SegmentedTable_6649_Segment, SegmentedTable_6649_WriteIterator,
    SegmentedTable_JSDispatchEntry_536870912_Segment, SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
    SegmentedTable_f810_Segment,
};
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmExport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_const_i32_ptr {
    pub current: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_const_OpIndex_ptr {
    pub current: *const OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_const_ValueType_ptr {
    pub current: *const ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_bbe3 {
    pub current: __map_const_iterator_ac2a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_2772 {
    pub current: __map_iterator_ea85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_311c {
    pub current: __tree_const_iterator_Segment_0c68,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_6fff {
    pub current: __tree_const_iterator_Segment_007c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_d50b {
    pub current: __tree_const_iterator_Segment_0f25,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_d629 {
    pub current: __tree_const_iterator_Segment_12e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_6574 {
    pub current: __wrap_iter_const_CodeEntryAndPosition_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_3fe6 {
    pub current: __wrap_iter_const_VirtualMemory_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_PreFinalizer_ptr {
    pub current: __wrap_iter_PreFinalizer_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_542c {
    pub current: __wrap_iter_0d59,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_f23d {
    pub current: __wrap_iter_ed40,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_29da {
    pub current: __wrap_iter_unique_ptr_CpuProfile_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f {
    pub current: __Cr___wrap_iter_Chunk_ptr_407ac,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_4e78 {
    pub current: __wrap_iter_NewCompiledDataForCachedSfi_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 {
    pub current: __Cr___wrap_iter_Chunk_ptr_0c112,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde {
    pub current: __Cr___wrap_iter_Chunk_ptr_68dd6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_a732 {
    pub current: __wrap_iter_const_CodeEntry_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_9038 {
    pub current: __wrap_iter_ContextChainElement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_80b1 {
    pub current: __wrap_iter_Handle_SharedFunctionInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_a57e {
    pub current: __wrap_iter_Tagged_SharedFunctionInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_CaseInfo_ptr {
    pub current: __wrap_iter_CaseInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_WasmExport_ptr {
    pub current: __wrap_iter_WasmExport_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_pair_i32_Node_ptr_ptr {
    pub current: *mut pair_i32_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_1bb5 {
    pub current: *mut pair_span_const_u8_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_ca97 {
    pub current: *mut pair_span_const_u8_f2cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_6e30a {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_51cba {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_55d60 {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_660d0 {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_d6a9d {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_98e4b {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_91708 {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_70b00 {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_df85a {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_1dca0 {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator___iterator_0_9fa39 {
    pub current: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_DerefPtrIterator_const_Block {
    pub current: DerefPtrIterator_const_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_DerefPtrIterator_Block {
    pub current: DerefPtrIterator_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_FrameSummary_ptr {
    pub current: *mut FrameSummary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_WriteIterator_0a7da {
    pub current: SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_WriteIterator_1bd15 {
    pub current: SegmentedTable_6649_WriteIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_CaseInfo_ptr {
    pub current: *mut CaseInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Instruction_ptr_ptr {
    pub current: *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_const_InstructionBlock_ptr_ptr {
    pub current: *const *mut InstructionBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_ScheduleGraphNode_ptr_ptr {
    pub current: *mut *mut InstructionScheduler_ScheduleGraphNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_MoveOperands_ptr_ptr {
    pub current: *mut *mut MoveOperands,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    pub current: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_PushParameter_ptr {
    pub current: *mut PushParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Block_ptr_ptr {
    pub current: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_OpIndexIterator {
    pub current: Graph_OpIndexIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_1501 {
    pub current: Graph_OperationIterator_const_Operation_const_Graph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_21fe {
    pub current: Graph_OperationIterator_Operation_Graph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    pub current: *mut SnapshotTable_bool_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    pub current: *mut *mut SnapshotTable_bool_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    pub current: *mut SnapshotTable_const_ValueNode_ptr_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    pub current: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    pub current: *mut SnapshotTable_MapMaskAndOr_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    pub current: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    pub current: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    pub current: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    pub current: *mut SnapshotTable_OpIndex_VariableData_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    pub current: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    pub current: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    pub current: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_562bf {
    pub current: *mut SnapshotTable_8e6a_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    pub current: *mut *mut SnapshotTable_8e6a_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    pub current: *mut SnapshotTable_Type_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    pub current: *mut *mut SnapshotTable_Type_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    pub current: *mut SnapshotTable_ValueNode_ptr_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    pub current: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    pub current: *mut FieldValuesTable_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    pub current: *mut *mut FieldValuesTable_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_LogEntry_ptr_db257 {
    pub current: *mut SnapshotTable_ValueType_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    pub current: *mut *mut SnapshotTable_ValueType_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Case_ptr {
    pub current: *mut SwitchOp_Case,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Move_ptr {
    pub current: *mut ExceptionHandlerTrampolineBuilder_Move,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_BasicBlock_ptr_ptr {
    pub current: *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_const_BasicBlock_ptr_ptr {
    pub current: *const *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_LoopHeader_ptr {
    pub current: *mut EscapeAnalysisData_LoopHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    pub current: *mut *mut crate::src::maglev::maglev_ir::Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_RepeatIterator_Register {
    pub current: RepeatIterator_Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Tree_ptr_ptr {
    pub current: *mut *mut Tree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_LiftoffVarState_ptr {
    pub current: *mut LiftoffVarState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_ValueType_ptr {
    pub current: *mut ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_WasmExport_ptr {
    pub current: *mut WasmExport,
}

impl reverse_iterator_const_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const i32) -> Self { Self { current: __x } }
}

impl reverse_iterator_const_OpIndex_ptr {
    #[inline]
    pub unsafe fn new(__x: *const OpIndex) -> Self { Self { current: __x } }
}

impl reverse_iterator_const_ValueType_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ValueType) -> Self { Self { current: __x } }
}

impl reverse_iterator_bbe3 {
    #[inline]
    pub unsafe fn new(__x: __map_const_iterator_ac2a) -> Self { Self { current: __x } }
}

impl reverse_iterator_2772 {
    #[inline]
    pub unsafe fn new(__x: __map_iterator_ea85) -> Self { Self { current: __x } }
}

impl reverse_iterator_311c {
    #[inline]
    pub unsafe fn new(__x: __tree_const_iterator_Segment_0c68) -> Self { Self { current: __x } }
}

impl reverse_iterator_6fff {
    #[inline]
    pub unsafe fn new(__x: __tree_const_iterator_Segment_007c) -> Self { Self { current: __x } }
}

impl reverse_iterator_d50b {
    #[inline]
    pub unsafe fn new(__x: __tree_const_iterator_Segment_0f25) -> Self { Self { current: __x } }
}

impl reverse_iterator_d629 {
    #[inline]
    pub unsafe fn new(__x: __tree_const_iterator_Segment_12e2) -> Self { Self { current: __x } }
}

impl reverse_iterator_6574 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_CodeEntryAndPosition_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_3fe6 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_VirtualMemory_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_PreFinalizer_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_542c {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_0d59) -> Self { Self { current: __x } }
}

impl reverse_iterator_f23d {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_ed40) -> Self { Self { current: __x } }
}

impl reverse_iterator_29da {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_unique_ptr_CpuProfile_ptr) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f {
    #[inline]
    pub unsafe fn new(__x: __Cr___wrap_iter_Chunk_ptr_407ac) -> Self { Self { current: __x } }
}

impl reverse_iterator_4e78 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_NewCompiledDataForCachedSfi_ptr) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 {
    #[inline]
    pub unsafe fn new(__x: __Cr___wrap_iter_Chunk_ptr_0c112) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde {
    #[inline]
    pub unsafe fn new(__x: __Cr___wrap_iter_Chunk_ptr_68dd6) -> Self { Self { current: __x } }
}

impl reverse_iterator_a732 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_CodeEntry_ptr_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_9038 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_ContextChainElement_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_80b1 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_Handle_SharedFunctionInfo_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_a57e {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_Tagged_SharedFunctionInfo_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_CaseInfo_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_WasmExport_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_pair_i32_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_i32_Node_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_1bb5 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_span_const_u8_span_const_u8) -> Self { Self { current: __x } }
}

impl reverse_iterator_ca97 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_span_const_u8_f2cd) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator___iterator_0_6e30a {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_51cba {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_55d60 {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_660d0 {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_d6a9d {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_98e4b {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_91708 {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_70b00 {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_df85a {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_1dca0 {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator___iterator_0_9fa39 {
    #[inline]
    pub unsafe fn new(__x: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95) -> Self {
        Self { current: __x }
    }
}

impl reverse_iterator_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn new(__x: DerefPtrIterator_const_Block) -> Self { Self { current: __x } }
}

impl reverse_iterator_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn new(__x: DerefPtrIterator_Block) -> Self { Self { current: __x } }
}

impl reverse_iterator_FrameSummary_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut FrameSummary) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_WriteIterator_0a7da {
    #[inline]
    pub unsafe fn new(__x: SegmentedTable_JSDispatchEntry_536870912_WriteIterator) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_WriteIterator_1bd15 {
    #[inline]
    pub unsafe fn new(__x: SegmentedTable_6649_WriteIterator) -> Self { Self { current: __x } }
}

impl reverse_iterator_CaseInfo_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut CaseInfo) -> Self { Self { current: __x } }
}

impl reverse_iterator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Instruction) -> Self { Self { current: __x } }
}

impl reverse_iterator_const_InstructionBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut InstructionBlock) -> Self { Self { current: __x } }
}

impl reverse_iterator_ScheduleGraphNode_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut InstructionScheduler_ScheduleGraphNode) -> Self { Self { current: __x } }
}

impl reverse_iterator_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut MoveOperands) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Node) -> Self { Self { current: __x } }
}

impl reverse_iterator_PushParameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut PushParameter) -> Self { Self { current: __x } }
}

impl reverse_iterator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Block) -> Self { Self { current: __x } }
}

impl reverse_iterator_OpIndexIterator {
    #[inline]
    pub unsafe fn new(__x: Graph_OpIndexIterator) -> Self { Self { current: __x } }
}

impl reverse_iterator_1501 {
    #[inline]
    pub unsafe fn new(__x: Graph_OperationIterator_const_Operation_const_Graph) -> Self { Self { current: __x } }
}

impl reverse_iterator_21fe {
    #[inline]
    pub unsafe fn new(__x: Graph_OperationIterator_Operation_Graph) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_bool_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_bool_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_const_ValueNode_ptr_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_MapMaskAndOr_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    #[inline]
    pub unsafe fn new(__x: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    #[inline]
    pub unsafe fn new(__x: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_OpIndex_VariableData_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    #[inline]
    pub unsafe fn new(__x: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    #[inline]
    pub unsafe fn new(__x: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db) -> Self {
        Self { current: __x }
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_562bf {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_8e6a_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_8e6a_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_Type_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_Type_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_ValueNode_ptr_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    #[inline]
    pub unsafe fn new(__x: *mut FieldValuesTable_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut FieldValuesTable_SnapshotData) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_LogEntry_ptr_db257 {
    #[inline]
    pub unsafe fn new(__x: *mut SnapshotTable_ValueType_LogEntry) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    #[inline]
    pub unsafe fn new(__x: *mut *mut SnapshotTable_ValueType_SnapshotData) -> Self { Self { current: __x } }
}

impl reverse_iterator_Case_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SwitchOp_Case) -> Self { Self { current: __x } }
}

impl reverse_iterator_Move_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ExceptionHandlerTrampolineBuilder_Move) -> Self { Self { current: __x } }
}

impl reverse_iterator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut BasicBlock) -> Self { Self { current: __x } }
}

impl reverse_iterator_const_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut BasicBlock) -> Self { Self { current: __x } }
}

impl reverse_iterator_LoopHeader_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EscapeAnalysisData_LoopHeader) -> Self { Self { current: __x } }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    #[inline]
    pub unsafe fn new(__x: *mut *mut crate::src::maglev::maglev_ir::Node) -> Self { Self { current: __x } }
}

impl reverse_iterator_RepeatIterator_Register {
    #[inline]
    pub unsafe fn new(__x: RepeatIterator_Register) -> Self { Self { current: __x } }
}

impl reverse_iterator_Tree_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Tree) -> Self { Self { current: __x } }
}

impl reverse_iterator_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LiftoffVarState) -> Self { Self { current: __x } }
}

impl reverse_iterator_ValueType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ValueType) -> Self { Self { current: __x } }
}

impl reverse_iterator_WasmExport_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut WasmExport) -> Self { Self { current: __x } }
}

impl reverse_iterator_const_i32_ptr {
    #[inline]
    pub unsafe fn base(self) -> *const i32 { self.current }
}

impl reverse_iterator_const_OpIndex_ptr {
    #[inline]
    pub unsafe fn base(self) -> *const OpIndex { self.current }
}

impl reverse_iterator_const_ValueType_ptr {
    #[inline]
    pub unsafe fn base(self) -> *const ValueType { self.current }
}

impl reverse_iterator_311c {
    #[inline]
    pub unsafe fn base(self) -> __tree_const_iterator_Segment_0c68 { self.current }
}

impl reverse_iterator_6fff {
    #[inline]
    pub unsafe fn base(self) -> __tree_const_iterator_Segment_007c { self.current }
}

impl reverse_iterator_d50b {
    #[inline]
    pub unsafe fn base(self) -> __tree_const_iterator_Segment_0f25 { self.current }
}

impl reverse_iterator_d629 {
    #[inline]
    pub unsafe fn base(self) -> __tree_const_iterator_Segment_12e2 { self.current }
}

impl reverse_iterator_6574 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_const_CodeEntryAndPosition_ptr { self.current }
}

impl reverse_iterator_3fe6 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_const_VirtualMemory_ptr { self.current }
}

impl reverse_iterator___wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_PreFinalizer_ptr { self.current }
}

impl reverse_iterator_542c {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_0d59 { self.current }
}

impl reverse_iterator_f23d {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_ed40 { self.current }
}

impl reverse_iterator_29da {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_unique_ptr_CpuProfile_ptr { self.current }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f {
    #[inline]
    pub unsafe fn base(self) -> __Cr___wrap_iter_Chunk_ptr_407ac { self.current }
}

impl reverse_iterator_4e78 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_NewCompiledDataForCachedSfi_ptr { self.current }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 {
    #[inline]
    pub unsafe fn base(self) -> __Cr___wrap_iter_Chunk_ptr_0c112 { self.current }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde {
    #[inline]
    pub unsafe fn base(self) -> __Cr___wrap_iter_Chunk_ptr_68dd6 { self.current }
}

impl reverse_iterator_a732 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_const_CodeEntry_ptr_ptr { self.current }
}

impl reverse_iterator_9038 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_ContextChainElement_ptr { self.current }
}

impl reverse_iterator_80b1 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_Handle_SharedFunctionInfo_ptr { self.current }
}

impl reverse_iterator_a57e {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_Tagged_SharedFunctionInfo_ptr { self.current }
}

impl reverse_iterator___wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_CaseInfo_ptr { self.current }
}

impl reverse_iterator___wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_WasmExport_ptr { self.current }
}

impl reverse_iterator_pair_i32_Node_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_i32_Node_ptr { self.current }
}

impl reverse_iterator_1bb5 {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_span_const_u8_span_const_u8 { self.current }
}

impl reverse_iterator_ca97 {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_span_const_u8_f2cd { self.current }
}

impl __Cr_reverse_iterator___iterator_0_6e30a {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_51cba {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe { self.current }
}

impl __Cr_reverse_iterator___iterator_0_55d60 {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_660d0 {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_d6a9d {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_98e4b {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_91708 {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_70b00 {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_df85a {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_1dca0 {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2 { self.current }
}

impl __Cr_reverse_iterator___iterator_0_9fa39 {
    #[inline]
    pub unsafe fn base(self) -> ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95 { self.current }
}

impl reverse_iterator_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn base(self) -> DerefPtrIterator_const_Block { self.current }
}

impl reverse_iterator_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn base(self) -> DerefPtrIterator_Block { self.current }
}

impl reverse_iterator_FrameSummary_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut FrameSummary { self.current }
}

impl __Cr_reverse_iterator_WriteIterator_0a7da {
    #[inline]
    pub unsafe fn base(self) -> SegmentedTable_JSDispatchEntry_536870912_WriteIterator { self.current }
}

impl __Cr_reverse_iterator_WriteIterator_1bd15 {
    #[inline]
    pub unsafe fn base(self) -> SegmentedTable_6649_WriteIterator { self.current }
}

impl reverse_iterator_CaseInfo_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut CaseInfo { self.current }
}

impl reverse_iterator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut Instruction { self.current }
}

impl reverse_iterator_const_InstructionBlock_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *const *mut InstructionBlock { self.current }
}

impl reverse_iterator_ScheduleGraphNode_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut InstructionScheduler_ScheduleGraphNode { self.current }
}

impl reverse_iterator_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut MoveOperands { self.current }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut Node { self.current }
}

impl reverse_iterator_PushParameter_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut PushParameter { self.current }
}

impl reverse_iterator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut Block { self.current }
}

impl reverse_iterator_OpIndexIterator {
    #[inline]
    pub unsafe fn base(self) -> Graph_OpIndexIterator { self.current }
}

impl reverse_iterator_1501 {
    #[inline]
    pub unsafe fn base(self) -> Graph_OperationIterator_const_Operation_const_Graph { self.current }
}

impl reverse_iterator_21fe {
    #[inline]
    pub unsafe fn base(self) -> Graph_OperationIterator_Operation_Graph { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_bool_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_bool_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_const_ValueNode_ptr_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_MapMaskAndOr_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    #[inline]
    pub unsafe fn base(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_OpIndex_VariableData_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    #[inline]
    pub unsafe fn base(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_562bf {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_8e6a_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_8e6a_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_Type_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_Type_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_ValueNode_ptr_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    #[inline]
    pub unsafe fn base(self) -> *mut FieldValuesTable_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut FieldValuesTable_SnapshotData { self.current }
}

impl __Cr_reverse_iterator_LogEntry_ptr_db257 {
    #[inline]
    pub unsafe fn base(self) -> *mut SnapshotTable_ValueType_LogEntry { self.current }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut SnapshotTable_ValueType_SnapshotData { self.current }
}

impl reverse_iterator_Case_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut SwitchOp_Case { self.current }
}

impl reverse_iterator_Move_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut ExceptionHandlerTrampolineBuilder_Move { self.current }
}

impl reverse_iterator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut BasicBlock { self.current }
}

impl reverse_iterator_const_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *const *mut BasicBlock { self.current }
}

impl reverse_iterator_LoopHeader_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut EscapeAnalysisData_LoopHeader { self.current }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut crate::src::maglev::maglev_ir::Node { self.current }
}

impl reverse_iterator_RepeatIterator_Register {
    #[inline]
    pub unsafe fn base(self) -> RepeatIterator_Register { self.current }
}

impl reverse_iterator_Tree_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut Tree { self.current }
}

impl reverse_iterator_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut LiftoffVarState { self.current }
}

impl reverse_iterator_ValueType_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut ValueType { self.current }
}

impl reverse_iterator_WasmExport_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut WasmExport { self.current }
}

impl reverse_iterator_const_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const i32 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_const_OpIndex_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const OpIndex {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_const_ValueType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const ValueType {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_311c {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SegmentedTable_f810_Segment {
        let mut tmp = self.current;
        __tree_const_iterator_Segment_0c68::op_deref(__tree_const_iterator_Segment_0c68::op_dec(&raw mut tmp))
    }
}

impl reverse_iterator_6fff {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SegmentedTable_63dc_Segment {
        let mut tmp = self.current;
        __tree_const_iterator_Segment_007c::op_deref(__tree_const_iterator_Segment_007c::op_dec(&raw mut tmp))
    }
}

impl reverse_iterator_d50b {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SegmentedTable_JSDispatchEntry_536870912_Segment {
        let mut tmp = self.current;
        __tree_const_iterator_Segment_0f25::op_deref(__tree_const_iterator_Segment_0f25::op_dec(&raw mut tmp))
    }
}

impl reverse_iterator_d629 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const SegmentedTable_6649_Segment {
        let mut tmp = self.current;
        __tree_const_iterator_Segment_12e2::op_deref(__tree_const_iterator_Segment_12e2::op_dec(&raw mut tmp))
    }
}

impl reverse_iterator_6574 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const CodeEntryAndPosition {
        let mut tmp = self.current;
        (*__wrap_iter_const_CodeEntryAndPosition_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_3fe6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const VirtualMemory {
        let mut tmp = self.current;
        (*__wrap_iter_const_VirtualMemory_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PreFinalizer {
        let mut tmp = self.current;
        (*__wrap_iter_PreFinalizer_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_542c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_span_const_u8_span_const_u8 {
        let mut tmp = self.current;
        (*__wrap_iter_0d59::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_f23d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_span_const_u8_f2cd {
        let mut tmp = self.current;
        (*__wrap_iter_ed40::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_29da {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_CpuProfile {
        let mut tmp = self.current;
        (*__wrap_iter_unique_ptr_CpuProfile_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        let mut tmp = self.current;
        (*__Cr___wrap_iter_Chunk_ptr_407ac::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ChunkedStream_u8_Chunk {
        let mut tmp = self.current;
        (*__Cr___wrap_iter_Chunk_ptr_0c112::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ChunkedStream_u16_Chunk {
        let mut tmp = self.current;
        (*__Cr___wrap_iter_Chunk_ptr_68dd6::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_a732 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut CodeEntry {
        let mut tmp = self.current;
        (*__wrap_iter_const_CodeEntry_ptr_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_9038 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DebugEvaluate_ContextBuilder_ContextChainElement {
        let mut tmp = self.current;
        (*__wrap_iter_ContextChainElement_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_80b1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_SharedFunctionInfo {
        let mut tmp = self.current;
        (*__wrap_iter_Handle_SharedFunctionInfo_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_a57e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Tagged_SharedFunctionInfo {
        let mut tmp = self.current;
        (*__wrap_iter_Tagged_SharedFunctionInfo_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CaseInfo {
        let mut tmp = self.current;
        (*__wrap_iter_CaseInfo_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WasmExport {
        let mut tmp = self.current;
        (*__wrap_iter_WasmExport_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_pair_i32_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_i32_Node_ptr {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_1bb5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_span_const_u8_span_const_u8 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_ca97 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_span_const_u8_f2cd {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator___iterator_0_6e30a {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_51cba {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_55d60 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_df85a {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_91708 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_1dca0 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_660d0 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_70b00 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_d6a9d {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_9fa39 {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95::op_dec(&raw mut tmp)).op_deref()
    }
}

impl __Cr_reverse_iterator___iterator_0_98e4b {
    #[inline]
    pub unsafe fn op_deref(self) -> Input {
        let mut tmp = self.current;
        (*ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Block {
        let mut tmp = self.current;
        (*DerefPtrIterator_const_Block::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Block {
        let mut tmp = self.current;
        (*DerefPtrIterator_Block::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_FrameSummary_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut FrameSummary {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_WriteIterator_0a7da {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut JSDispatchEntry {
        let mut tmp = self.current;
        (*SegmentedTable_JSDispatchEntry_536870912_WriteIterator::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CaseInfo {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Instruction {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_const_InstructionBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut InstructionBlock {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_ScheduleGraphNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut MoveOperands {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Node {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_PushParameter_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PushParameter {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Block {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_OpIndexIterator {
    #[inline]
    pub unsafe fn op_deref(self) -> OpIndex {
        let mut tmp = self.current;
        (*Graph_OpIndexIterator::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_1501 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Operation {
        let mut tmp = self.current;
        Graph_OperationIterator_const_Operation_const_Graph::op_deref(
            Graph_OperationIterator_const_Operation_const_Graph::op_dec(&raw mut tmp),
        )
    }
}

impl reverse_iterator_21fe {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Operation {
        let mut tmp = self.current;
        Graph_OperationIterator_Operation_Graph::op_deref(Graph_OperationIterator_Operation_Graph::op_dec(&raw mut tmp))
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_bool_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_bool_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_const_ValueNode_ptr_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_MapMaskAndOr_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_OpIndex_VariableData_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_562bf {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_8e6a_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_Type_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_Type_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_ValueNode_ptr_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut FieldValuesTable_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut FieldValuesTable_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_db257 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_ValueType_LogEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Case_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SwitchOp_Case {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Move_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ExceptionHandlerTrampolineBuilder_Move {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut BasicBlock {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_const_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut BasicBlock {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_LoopHeader_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut EscapeAnalysisData_LoopHeader {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut crate::src::maglev::maglev_ir::Node {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_RepeatIterator_Register {
    #[inline]
    pub unsafe fn op_deref(self) -> Register {
        let mut tmp = self.current;
        (*RepeatIterator_Register::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_Tree_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Tree {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut LiftoffVarState {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_ValueType_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ValueType {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WasmExport {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_bbe3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_CaseClause_ptr {
        let mut tmp = self.current;
        __map_const_iterator_ac2a::op_dec(&raw mut tmp);
        __map_const_iterator_ac2a::op_arrow(&raw const tmp)
    }
}

impl reverse_iterator_2772 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_JitAllocation {
        let mut tmp = self.current;
        __map_iterator_ea85::op_dec(&raw mut tmp);
        __map_iterator_ea85::op_arrow(&raw const tmp)
    }
}

impl reverse_iterator_29da {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut unique_ptr_CpuProfile {
        let mut tmp = self.current;
        __wrap_iter_unique_ptr_CpuProfile_ptr::op_dec(&raw mut tmp);
        tmp.op_arrow()
    }
}

impl reverse_iterator_4e78 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BackgroundMergeTask_NewCompiledDataForCachedSfi {
        let mut tmp = self.current;
        __wrap_iter_NewCompiledDataForCachedSfi_ptr::op_dec(&raw mut tmp);
        tmp.op_arrow()
    }
}

impl __Cr_reverse_iterator_WriteIterator_0a7da {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut JSDispatchEntry {
        let mut tmp = self.current;
        SegmentedTable_JSDispatchEntry_536870912_WriteIterator::op_dec(&raw mut tmp);
        tmp.op_arrow()
    }
}

impl __Cr_reverse_iterator_WriteIterator_1bd15 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TrustedPointerTableEntry {
        let mut tmp = self.current;
        SegmentedTable_6649_WriteIterator::op_dec(&raw mut tmp);
        tmp.op_arrow()
    }
}

impl reverse_iterator_const_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_const_OpIndex_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_const_ValueType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_311c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_Segment_0c68::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_d50b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_Segment_0f25::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_d629 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_Segment_12e2::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_6574 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_const_CodeEntryAndPosition_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_3fe6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_const_VirtualMemory_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_PreFinalizer_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_PreFinalizer_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_542c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_0d59::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_f23d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_ed40::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_29da {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_unique_ptr_CpuProfile_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __Cr___wrap_iter_Chunk_ptr_407ac::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __Cr___wrap_iter_Chunk_ptr_0c112::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __Cr___wrap_iter_Chunk_ptr_68dd6::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_a732 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_const_CodeEntry_ptr_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_9038 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_ContextChainElement_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_80b1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_Handle_SharedFunctionInfo_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_a57e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_Tagged_SharedFunctionInfo_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_CaseInfo_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_WasmExport_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_pair_i32_Node_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_1bb5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_ca97 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_6e30a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_51cba {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_55d60 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_d6a9d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_98e4b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_df85a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_91708 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_70b00 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_1dca0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_9fa39 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator___iterator_0_660d0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        DerefPtrIterator_const_Block::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        DerefPtrIterator_Block::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_FrameSummary_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_WriteIterator_0a7da {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        SegmentedTable_JSDispatchEntry_536870912_WriteIterator::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator_WriteIterator_1bd15 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        SegmentedTable_6649_WriteIterator::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_CaseInfo_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_const_InstructionBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_ScheduleGraphNode_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_MoveOperands_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_PushParameter_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_OpIndexIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Graph_OpIndexIterator::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_1501 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Graph_OperationIterator_const_Operation_const_Graph::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_21fe {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        Graph_OperationIterator_Operation_Graph::op_dec(&raw mut (*this).current);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_562bf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_LogEntry_ptr_db257 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Case_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Move_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_const_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_LoopHeader_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_RepeatIterator_Register {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        RepeatIterator_Register::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_Tree_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_LiftoffVarState_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_ValueType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_WasmExport_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_6fff {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        __tree_const_iterator_Segment_007c::op_dec(&raw mut (*this).current);
        tmp
    }
}

impl reverse_iterator_4e78 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        __wrap_iter_NewCompiledDataForCachedSfi_ptr::op_dec(&raw mut (*this).current);
        tmp
    }
}

impl reverse_iterator_const_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

#[inline]
pub unsafe fn op_eq_579b(__x: reverse_iterator_542c, __y: reverse_iterator_542c) -> bool {
    op_eq___wrap_iter_0d59_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_eq_4d1e(__x: reverse_iterator_f23d, __y: reverse_iterator_f23d) -> bool {
    op_eq___wrap_iter_ed40_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_eq_5fd2(
    __x: reverse_iterator___wrap_iter_CaseInfo_ptr,
    __y: reverse_iterator___wrap_iter_CaseInfo_ptr,
) -> bool {
    op_eq___wrap_iter_CaseInfo_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_eq_959d(
    __x: reverse_iterator___wrap_iter_WasmExport_ptr,
    __y: reverse_iterator___wrap_iter_WasmExport_ptr,
) -> bool {
    op_eq___wrap_iter_WasmExport_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_eq_4988(
    __x: reverse_iterator_pair_i32_Node_ptr_ptr,
    __y: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn op_eq_Case_ptr_Case_ptr(__x: reverse_iterator_Case_ptr, __y: reverse_iterator_Case_ptr) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn op_eq_Tree_ptr_ptr_Tree_ptr_ptr(
    __x: reverse_iterator_Tree_ptr_ptr,
    __y: reverse_iterator_Tree_ptr_ptr,
) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn op_ne_const_i32_ptr_const_i32_ptr(
    __x: reverse_iterator_const_i32_ptr,
    __y: reverse_iterator_const_i32_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_9357(__x: reverse_iterator_const_OpIndex_ptr, __y: reverse_iterator_const_OpIndex_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_27e2(__x: reverse_iterator_const_ValueType_ptr, __y: reverse_iterator_const_ValueType_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_6a13(__x: reverse_iterator_311c, __y: reverse_iterator_311c) -> bool {
    op_ne___tree_const_iterator_Segment_0c68_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_213d(__x: reverse_iterator_6fff, __y: reverse_iterator_6fff) -> bool {
    op_ne___tree_const_iterator_Segment_007c_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_a03a(__x: reverse_iterator_d50b, __y: reverse_iterator_d50b) -> bool {
    op_ne___tree_const_iterator_Segment_0f25_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_b235(__x: reverse_iterator_d629, __y: reverse_iterator_d629) -> bool {
    op_ne___tree_const_iterator_Segment_12e2_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_cf2f(__x: reverse_iterator_6574, __y: reverse_iterator_6574) -> bool {
    !op_eq___wrap_iter_const_CodeEntryAndPosition_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_6191(__x: reverse_iterator_3fe6, __y: reverse_iterator_3fe6) -> bool {
    !op_eq___wrap_iter_const_VirtualMemory_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_a78c(
    __x: reverse_iterator___wrap_iter_PreFinalizer_ptr,
    __y: reverse_iterator___wrap_iter_PreFinalizer_ptr,
) -> bool {
    !op_eq___wrap_iter_PreFinalizer_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_8ef3(__x: reverse_iterator_29da, __y: reverse_iterator_29da) -> bool {
    !op_eq___wrap_iter_unique_ptr_CpuProfile_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_f23d(
    __x: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
    __y: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
) -> bool {
    !__Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_fff64(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_11bb(__x: reverse_iterator_4e78, __y: reverse_iterator_4e78) -> bool {
    !op_eq___wrap_iter_NewCompiledDataForCachedSfi_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_eefb(
    __x: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
    __y: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
) -> bool {
    !__Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_c486d(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_89d7(
    __x: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
    __y: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
) -> bool {
    !__Cr_op_eq___wrap_iter_Chunk_ptr_ref___wrap_iter_Chunk_ptr_e4cb2(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_6cac(__x: reverse_iterator_a732, __y: reverse_iterator_a732) -> bool {
    !op_eq___wrap_iter_const_CodeEntry_ptr_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_2722(__x: reverse_iterator_9038, __y: reverse_iterator_9038) -> bool {
    !op_eq___wrap_iter_ContextChainElement_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_1c7e(__x: reverse_iterator_80b1, __y: reverse_iterator_80b1) -> bool {
    !op_eq___wrap_iter_Handle_SharedFunctionInfo_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_3708(__x: reverse_iterator_a57e, __y: reverse_iterator_a57e) -> bool {
    !op_eq___wrap_iter_Tagged_SharedFunctionInfo_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_7ef1(
    __x: reverse_iterator_pair_i32_Node_ptr_ptr,
    __y: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_4cbc(__x: reverse_iterator_1bb5, __y: reverse_iterator_1bb5) -> bool { __x.base() != __y.base() }

#[inline]
pub unsafe fn op_ne_91af(__x: reverse_iterator_ca97, __y: reverse_iterator_ca97) -> bool { __x.base() != __y.base() }

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_37028(
    __x: __Cr_reverse_iterator___iterator_0_6e30a,
    __y: __Cr_reverse_iterator___iterator_0_6e30a,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_b9e51(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_30d43(
    __x: __Cr_reverse_iterator___iterator_0_51cba,
    __y: __Cr_reverse_iterator___iterator_0_51cba,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_afdb8(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_f905c(
    __x: __Cr_reverse_iterator___iterator_0_55d60,
    __y: __Cr_reverse_iterator___iterator_0_55d60,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_66558(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_a542b(
    __x: __Cr_reverse_iterator___iterator_0_d6a9d,
    __y: __Cr_reverse_iterator___iterator_0_d6a9d,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_f2d6c(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_89eb9(
    __x: __Cr_reverse_iterator___iterator_0_98e4b,
    __y: __Cr_reverse_iterator___iterator_0_98e4b,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_8aa53(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_2b004(
    __x: __Cr_reverse_iterator___iterator_0_df85a,
    __y: __Cr_reverse_iterator___iterator_0_df85a,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_787f6(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_445b4(
    __x: __Cr_reverse_iterator___iterator_0_91708,
    __y: __Cr_reverse_iterator___iterator_0_91708,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_a86ac(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_f96a5(
    __x: __Cr_reverse_iterator___iterator_0_70b00,
    __y: __Cr_reverse_iterator___iterator_0_70b00,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_ae39b(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_4aafa(
    __x: __Cr_reverse_iterator___iterator_0_1dca0,
    __y: __Cr_reverse_iterator___iterator_0_1dca0,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_16395(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_63a8d(
    __x: __Cr_reverse_iterator___iterator_0_9fa39,
    __y: __Cr_reverse_iterator___iterator_0_9fa39,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_b66ee(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne___iterator_0___iterator_0_reverse_iterator___iterator_0_ref_reverse_itera_e5c2e(
    __x: __Cr_reverse_iterator___iterator_0_660d0,
    __y: __Cr_reverse_iterator___iterator_0_660d0,
) -> bool {
    !ranges_op_eq___iterator_0_ref___iterator_0_ref_9a7d9(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_b63c(
    __x: reverse_iterator_DerefPtrIterator_const_Block,
    __y: reverse_iterator_DerefPtrIterator_const_Block,
) -> bool {
    !__x.base().op_eq(__y.base())
}

#[inline]
pub unsafe fn op_ne_7eee(
    __x: reverse_iterator_DerefPtrIterator_Block,
    __y: reverse_iterator_DerefPtrIterator_Block,
) -> bool {
    !__x.base().op_eq(__y.base())
}

#[inline]
pub unsafe fn op_ne_FrameSummary_ptr_ac80(
    __x: reverse_iterator_FrameSummary_ptr,
    __y: reverse_iterator_FrameSummary_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_WriteIterator_WriteIterator_reverse_iterator_WriteIterator_ref_reverse_iter_a34f7(
    __x: __Cr_reverse_iterator_WriteIterator_0a7da,
    __y: __Cr_reverse_iterator_WriteIterator_0a7da,
) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne_WriteIterator_WriteIterator_reverse_iterator_WriteIterator_ref_reverse_iter_7f4be(
    __x: __Cr_reverse_iterator_WriteIterator_1bd15,
    __y: __Cr_reverse_iterator_WriteIterator_1bd15,
) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn op_ne_CaseInfo_ptr_CaseInfo_ptr(
    __x: reverse_iterator_CaseInfo_ptr,
    __y: reverse_iterator_CaseInfo_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_e634(__x: reverse_iterator_Instruction_ptr_ptr, __y: reverse_iterator_Instruction_ptr_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_a240(
    __x: reverse_iterator_const_InstructionBlock_ptr_ptr,
    __y: reverse_iterator_const_InstructionBlock_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_63ba(
    __x: reverse_iterator_ScheduleGraphNode_ptr_ptr,
    __y: reverse_iterator_ScheduleGraphNode_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_a6fa(
    __x: reverse_iterator_MoveOperands_ptr_ptr,
    __y: reverse_iterator_MoveOperands_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_Node_ptr_ptr_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_ref_reverse_itera_a1886(
    __x: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
    __y: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_6ceb(__x: reverse_iterator_PushParameter_ptr, __y: reverse_iterator_PushParameter_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Block_ptr_ptr_Block_ptr_ptr(
    __x: reverse_iterator_Block_ptr_ptr,
    __y: reverse_iterator_Block_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_OpIndexIterator_OpIndexIterator(
    __x: reverse_iterator_OpIndexIterator,
    __y: reverse_iterator_OpIndexIterator,
) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn op_ne_b269(__x: reverse_iterator_1501, __y: reverse_iterator_1501) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn op_ne_cc4d(__x: reverse_iterator_21fe, __y: reverse_iterator_21fe) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9c959(
    __x: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
    __y: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_0734(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_c191d(
    __x: __Cr_reverse_iterator_LogEntry_ptr_6a734,
    __y: __Cr_reverse_iterator_LogEntry_ptr_6a734,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_5c5d(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_77b56(
    __x: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
    __y: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_0986(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_63a6c(
    __x: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
    __y: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_bb2e(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_6f406(
    __x: __Cr_reverse_iterator_LogEntry_ptr_6c167,
    __y: __Cr_reverse_iterator_LogEntry_ptr_6c167,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_5d13(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_9404a(
    __x: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
    __y: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_31a8(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_2b18a(
    __x: __Cr_reverse_iterator_LogEntry_ptr_562bf,
    __y: __Cr_reverse_iterator_LogEntry_ptr_562bf,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_12c8(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_d4de5(
    __x: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
    __y: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_48ea(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_a4c87(
    __x: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
    __y: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_7f70(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_17221(
    __x: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
    __y: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_242d(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_LogEntry_ptr_LogEntry_ptr_reverse_iterator_LogEntry_ptr_ref_reverse_itera_ba155(
    __x: __Cr_reverse_iterator_LogEntry_ptr_db257,
    __y: __Cr_reverse_iterator_LogEntry_ptr_db257,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_f294(
    __x: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
    __y: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Case_ptr_Case_ptr(__x: reverse_iterator_Case_ptr, __y: reverse_iterator_Case_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Move_ptr_Move_ptr(__x: reverse_iterator_Move_ptr, __y: reverse_iterator_Move_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_38e0(__x: reverse_iterator_BasicBlock_ptr_ptr, __y: reverse_iterator_BasicBlock_ptr_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_a3aa(
    __x: reverse_iterator_const_BasicBlock_ptr_ptr,
    __y: reverse_iterator_const_BasicBlock_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_LoopHeader_ptr_LoopHeader_ptr(
    __x: reverse_iterator_LoopHeader_ptr,
    __y: reverse_iterator_LoopHeader_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_Node_ptr_ptr_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_ref_reverse_itera_9827b(
    __x: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
    __y: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_3a39(
    __x: reverse_iterator_RepeatIterator_Register,
    __y: reverse_iterator_RepeatIterator_Register,
) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn op_ne_Tree_ptr_ptr_Tree_ptr_ptr(
    __x: reverse_iterator_Tree_ptr_ptr,
    __y: reverse_iterator_Tree_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_0bf3(__x: reverse_iterator_LiftoffVarState_ptr, __y: reverse_iterator_LiftoffVarState_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_ValueType_ptr_ValueType_ptr(
    __x: reverse_iterator_ValueType_ptr,
    __y: reverse_iterator_ValueType_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_WasmExport_ptr_WasmExport_ptr(
    __x: reverse_iterator_WasmExport_ptr,
    __y: reverse_iterator_WasmExport_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn make_reverse_iterator_const_i32_ptr(__i: *const i32) -> reverse_iterator_const_i32_ptr {
    reverse_iterator_const_i32_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_const_OpIndex_ptr(__i: *const OpIndex) -> reverse_iterator_const_OpIndex_ptr {
    reverse_iterator_const_OpIndex_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_const_ValueType_ptr(__i: *const ValueType) -> reverse_iterator_const_ValueType_ptr {
    reverse_iterator_const_ValueType_ptr::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_84695(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
) -> __Cr_reverse_iterator___iterator_0_6e30a {
    __Cr_reverse_iterator___iterator_0_6e30a::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d90a1(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
) -> __Cr_reverse_iterator___iterator_0_51cba {
    __Cr_reverse_iterator___iterator_0_51cba::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_31be1(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
) -> __Cr_reverse_iterator___iterator_0_55d60 {
    __Cr_reverse_iterator___iterator_0_55d60::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_8380c(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
) -> __Cr_reverse_iterator___iterator_0_660d0 {
    __Cr_reverse_iterator___iterator_0_660d0::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d81f0(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
) -> __Cr_reverse_iterator___iterator_0_d6a9d {
    __Cr_reverse_iterator___iterator_0_d6a9d::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_1e76e(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
) -> __Cr_reverse_iterator___iterator_0_98e4b {
    __Cr_reverse_iterator___iterator_0_98e4b::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f16f4(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
) -> __Cr_reverse_iterator___iterator_0_91708 {
    __Cr_reverse_iterator___iterator_0_91708::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f9e8b(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
) -> __Cr_reverse_iterator___iterator_0_70b00 {
    __Cr_reverse_iterator___iterator_0_70b00::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_bdc7f(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
) -> __Cr_reverse_iterator___iterator_0_df85a {
    __Cr_reverse_iterator___iterator_0_df85a::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_29d19(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
) -> __Cr_reverse_iterator___iterator_0_1dca0 {
    __Cr_reverse_iterator___iterator_0_1dca0::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator___iterator_0___iterator_0_306_68f5c(
    __i: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
) -> __Cr_reverse_iterator___iterator_0_9fa39 {
    __Cr_reverse_iterator___iterator_0_9fa39::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_DerefPtrIterator_const_Block(
    __i: DerefPtrIterator_const_Block,
) -> reverse_iterator_DerefPtrIterator_const_Block {
    reverse_iterator_DerefPtrIterator_const_Block::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_DerefPtrIterator_Block(
    __i: DerefPtrIterator_Block,
) -> reverse_iterator_DerefPtrIterator_Block {
    reverse_iterator_DerefPtrIterator_Block::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_FrameSummary_ptr(__i: *mut FrameSummary) -> reverse_iterator_FrameSummary_ptr {
    reverse_iterator_FrameSummary_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_Instruction_ptr_ptr(
    __i: *mut *mut Instruction,
) -> reverse_iterator_Instruction_ptr_ptr {
    reverse_iterator_Instruction_ptr_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_const_InstructionBlock_ptr_ptr(
    __i: *const *mut InstructionBlock,
) -> reverse_iterator_const_InstructionBlock_ptr_ptr {
    reverse_iterator_const_InstructionBlock_ptr_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_ScheduleGraphNode_ptr_ptr(
    __i: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> reverse_iterator_ScheduleGraphNode_ptr_ptr {
    reverse_iterator_ScheduleGraphNode_ptr_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_MoveOperands_ptr_ptr(
    __i: *mut *mut MoveOperands,
) -> reverse_iterator_MoveOperands_ptr_ptr {
    reverse_iterator_MoveOperands_ptr_ptr::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_Node_ptr_ptr_Node_ptr_ptr_306_7f271(
    __i: *mut *mut Node,
) -> __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    __Cr_reverse_iterator_Node_ptr_ptr_ada73::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_PushParameter_ptr(__i: *mut PushParameter) -> reverse_iterator_PushParameter_ptr {
    reverse_iterator_PushParameter_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_Block_ptr_ptr(__i: *mut *mut Block) -> reverse_iterator_Block_ptr_ptr {
    reverse_iterator_Block_ptr_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_OpIndexIterator(__i: Graph_OpIndexIterator) -> reverse_iterator_OpIndexIterator {
    reverse_iterator_OpIndexIterator::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_01b2(
    __i: Graph_OperationIterator_const_Operation_const_Graph,
) -> reverse_iterator_1501 {
    reverse_iterator_1501::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_b631(__i: Graph_OperationIterator_Operation_Graph) -> reverse_iterator_21fe {
    reverse_iterator_21fe::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_18db0(
    __i: *mut SnapshotTable_bool_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    __Cr_reverse_iterator_LogEntry_ptr_d0c3c::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_4cb43(
    __i: *mut *mut SnapshotTable_bool_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_2befe(
    __i: *mut SnapshotTable_const_ValueNode_ptr_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    __Cr_reverse_iterator_LogEntry_ptr_6a734::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_4618c(
    __i: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_64b4c(
    __i: *mut SnapshotTable_MapMaskAndOr_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    __Cr_reverse_iterator_LogEntry_ptr_2cbdd::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_b9417(
    __i: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_74ff3(
    __i: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_a86e3,
) -> __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    __Cr_reverse_iterator_LogEntry_ptr_da5d8::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_1a2c1(
    __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_5076d(
    __i: *mut SnapshotTable_OpIndex_VariableData_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    __Cr_reverse_iterator_LogEntry_ptr_6c167::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_dc0c8(
    __i: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_8ab2c(
    __i: *mut turboshaft_SnapshotTable_OpIndex_KeyData_LogEntry_4b86c,
) -> __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    __Cr_reverse_iterator_LogEntry_ptr_a85ba::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_066c9(
    __i: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_35e61(
    __i: *mut SnapshotTable_8e6a_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_562bf {
    __Cr_reverse_iterator_LogEntry_ptr_562bf::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_bb490(
    __i: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_232b0(
    __i: *mut SnapshotTable_Type_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    __Cr_reverse_iterator_LogEntry_ptr_b48ea::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_06972(
    __i: *mut *mut SnapshotTable_Type_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_a8bd8(
    __i: *mut SnapshotTable_ValueNode_ptr_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    __Cr_reverse_iterator_LogEntry_ptr_9e59e::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_03279(
    __i: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_67443(
    __i: *mut FieldValuesTable_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    __Cr_reverse_iterator_LogEntry_ptr_8ceda::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_9c5ac(
    __i: *mut *mut FieldValuesTable_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_1611c(
    __i: *mut SnapshotTable_ValueType_LogEntry,
) -> __Cr_reverse_iterator_LogEntry_ptr_db257 {
    __Cr_reverse_iterator_LogEntry_ptr_db257::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_44665(
    __i: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_Move_ptr(
    __i: *mut ExceptionHandlerTrampolineBuilder_Move,
) -> reverse_iterator_Move_ptr {
    reverse_iterator_Move_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_BasicBlock_ptr_ptr(
    __i: *mut *mut BasicBlock,
) -> reverse_iterator_BasicBlock_ptr_ptr {
    reverse_iterator_BasicBlock_ptr_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_const_BasicBlock_ptr_ptr(
    __i: *const *mut BasicBlock,
) -> reverse_iterator_const_BasicBlock_ptr_ptr {
    reverse_iterator_const_BasicBlock_ptr_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_LoopHeader_ptr(
    __i: *mut EscapeAnalysisData_LoopHeader,
) -> reverse_iterator_LoopHeader_ptr {
    reverse_iterator_LoopHeader_ptr::new(__i)
}

#[inline]
pub unsafe fn __Cr_make_reverse_iterator_Node_ptr_ptr_Node_ptr_ptr_306_f5f10(
    __i: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    __Cr_reverse_iterator_Node_ptr_ptr_c649c::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_RepeatIterator_Register(
    __i: RepeatIterator_Register,
) -> reverse_iterator_RepeatIterator_Register {
    reverse_iterator_RepeatIterator_Register::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_LiftoffVarState_ptr(
    __i: *mut LiftoffVarState,
) -> reverse_iterator_LiftoffVarState_ptr {
    reverse_iterator_LiftoffVarState_ptr::new(__i)
}

#[inline]
pub unsafe fn make_reverse_iterator_ValueType_ptr(__i: *mut ValueType) -> reverse_iterator_ValueType_ptr {
    reverse_iterator_ValueType_ptr::new(__i)
}
