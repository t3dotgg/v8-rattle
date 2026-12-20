//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__utility::swap::{__Cr_swap_i32_i32_ref_i32_ref_41_ae0a1, swap_u32, swap_usize};
use crate::lib::string::{string, swap_i8_char_traits_i8_allocator_i8};
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::variables::Variable;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::compiler::backend::instruction::{Instruction, MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::{LiveRange, SpillRange, TopLevelLiveRange};
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_OpIndex_VariableData_Snapshot, SnapshotTable_Type_Snapshot, SnapshotTable_ValueType_Snapshot,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_0d59, __wrap_iter_CachedDebuggingCode_ptr, __wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr,
    __wrap_iter_ed40, __wrap_iter_u32_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{swap_WasmCode_a2f3, unique_ptr_WasmCode};
use crate::src::copies::lib::__utility::pair::{
    pair_const_void_ptr_const_void_ptr, pair_i32_Node_ptr, pair_usize_NormalPage_ptr, pair_usize_u32,
    swap_const_void_ptr_const_void_ptr_0, swap_i32_Node_ptr_0, swap_span_const_u8_3808,
    swap_span_const_u8_span_const_u8_0, swap_usize_NormalPage_ptr_0, swap_usize_u32_0, swap_usize_usize_0,
};
use crate::src::copies::lib::__utility::swap::{
    __Cr_swap_Block_ptr_Block_ptr_ref_Block_ptr_ref_41_13189,
    __Cr_swap_ObjectData_ptr_ObjectData_ptr_ref_ObjectData_ptr_ref_41_c0821,
    __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a2811, __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a69b8,
    __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a7c7f, swap_BasePage_ptr, swap_BreakLocation,
    swap_BuiltinDensitySlot, swap_CachedDebuggingCode, swap_Capture_ptr, swap_Case, swap_CaseInfo, swap_Cluster_ptr,
    swap_ControlNode_ptr, swap_CoverageBlock, swap_DeoptimizationExit_ptr, swap_Entry, swap_FrameSummary,
    swap_Handle_String_, swap_Instruction_ptr, swap_LiveRange_ptr, swap_MoveOperands_ptr, swap_NormalPage_ptr,
    swap_NumberFormatSpan, swap_ObjectData, swap_OpIndex, swap_RpoNumber, swap_ScheduleGraphNode_ptr,
    swap_SharedFunctionInfoAndCount, swap_Slot, swap_SpillRange_ptr, swap_TopLevelLiveRange_ptr, swap_Tree_ptr,
    swap_TurbofanCompilationJob_ptr, swap_Variable_ptr, swap_WasmCode_ptr, swap_WasmExport, swap_bool,
    swap_const_CompilationDependency_ptr, swap_f096, swap_f32, swap_f64, swap_i16, swap_i8, swap_isize, swap_u16,
    swap_u8,
};
use crate::src::copies::lib::deque::{__deque_iterator_31f5, __deque_iterator_933d};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::Handle_String_;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::object_stats::ObjectStats_ObjectData;
use crate::src::maglev::maglev_ir::ControlNode;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::slots::{
    UnalignedSlot_f32, UnalignedSlot_f64, UnalignedSlot_i16, UnalignedSlot_i32, UnalignedSlot_i8, UnalignedSlot_isize,
    UnalignedSlot_u16, UnalignedSlot_u32, UnalignedSlot_u8, UnalignedSlot_usize,
    internal_swap_Reference_Reference_272d8, internal_swap_Reference_Reference_355cb,
    internal_swap_Reference_Reference_439c5, internal_swap_Reference_Reference_96f03,
    internal_swap_Reference_Reference_b717a, internal_swap_Reference_Reference_b82af,
    internal_swap_Reference_Reference_d7852, internal_swap_Reference_Reference_e67fb,
    internal_swap_Reference_Reference_ec784, internal_swap_Reference_Reference_eefc4,
};
use crate::src::objects::slots_atomic::{AtomicSlot, swap};
use crate::src::regexp::regexp_ast::{Capture, Tree};
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::wasm_code_manager::WasmCode;

#[inline]
pub unsafe fn iter_swap_Entry_ptr_Entry_ptr(__a: *mut FastIterateArray_Entry, __b: *mut FastIterateArray_Entry) {
    swap_Entry(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_bool_ptr_bool_ptr(__a: *mut bool, __b: *mut bool) { swap_bool(__a, __b); }

#[inline]
pub unsafe fn iter_swap_a6f5(__a: *mut *const TemplateHashMapEntry_d008, __b: *mut *const TemplateHashMapEntry_d008) {
    swap_f096(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_93e5(__a: *mut *const CompilationDependency, __b: *mut *const CompilationDependency) {
    swap_const_CompilationDependency_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_BasePage_ptr_ptr_129a(__a: *mut *mut BasePage, __b: *mut *mut BasePage) {
    swap_BasePage_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_f64_ptr_f64_ptr(__a: *mut f64, __b: *mut f64) { swap_f64(__a, __b); }

#[inline]
pub unsafe fn iter_swap_f32_ptr_f32_ptr(__a: *mut f32, __b: *mut f32) { swap_f32(__a, __b); }

#[inline]
pub unsafe fn iter_swap_i32_ptr_i32_ptr(__a: *mut i32, __b: *mut i32) {
    __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_isize_ptr_isize_ptr(__a: *mut isize, __b: *mut isize) { swap_isize(__a, __b); }

#[inline]
pub unsafe fn iter_swap_i16_ptr_i16_ptr(__a: *mut i16, __b: *mut i16) { swap_i16(__a, __b); }

#[inline]
pub unsafe fn iter_swap_i8_ptr_i8_ptr(__a: *mut i8, __b: *mut i8) { swap_i8(__a, __b); }

#[inline]
pub unsafe fn iter_swap_7a96(__a: __deque_iterator_31f5, __b: __deque_iterator_31f5) {
    swap_TurbofanCompilationJob_ptr(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_7301(__a: __deque_iterator_933d, __b: __deque_iterator_933d) {
    swap_DeoptimizationExit_ptr(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_69c0(__a: __wrap_iter_0d59, __b: __wrap_iter_0d59) {
    swap_span_const_u8_span_const_u8_0(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_65e0(__a: __wrap_iter_ed40, __b: __wrap_iter_ed40) {
    swap_span_const_u8_3808(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_22dd(__a: __wrap_iter_string_ptr, __b: __wrap_iter_string_ptr) {
    swap_i8_char_traits_i8_allocator_i8(__a.__Cr_op_deref_const_52dff(), __b.__Cr_op_deref_const_52dff());
}

#[inline]
pub unsafe fn iter_swap_921f(__a: __wrap_iter_u8_ptr, __b: __wrap_iter_u8_ptr) {
    swap_u8(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_36e2(__a: __wrap_iter_u32_ptr, __b: __wrap_iter_u32_ptr) {
    swap_u32(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_8f26(__a: __wrap_iter_CaseInfo_ptr, __b: __wrap_iter_CaseInfo_ptr) {
    swap_CaseInfo(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_0cf2(__a: __wrap_iter_CachedDebuggingCode_ptr, __b: __wrap_iter_CachedDebuggingCode_ptr) {
    swap_CachedDebuggingCode(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_534f(__a: __wrap_iter_WasmExport_ptr, __b: __wrap_iter_WasmExport_ptr) {
    swap_WasmExport(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_8bbc(
    __a: *mut pair_const_void_ptr_const_void_ptr,
    __b: *mut pair_const_void_ptr_const_void_ptr,
) {
    swap_const_void_ptr_const_void_ptr_0(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_2fb8(__a: *mut pair_i32_Node_ptr, __b: *mut pair_i32_Node_ptr) {
    swap_i32_Node_ptr_0(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_ddd0(__a: *mut pair_usize_u32, __b: *mut pair_usize_u32) { swap_usize_u32_0(__a, __b); }

#[inline]
pub unsafe fn iter_swap_eac7(__a: *mut pair_usize_usize, __b: *mut pair_usize_usize) { swap_usize_usize_0(__a, __b); }

#[inline]
pub unsafe fn iter_swap_fb6f(__a: *mut pair_usize_NormalPage_ptr, __b: *mut pair_usize_NormalPage_ptr) {
    swap_usize_NormalPage_ptr_0(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string_ptr_string_ptr(__a: *mut string, __b: *mut string) {
    swap_i8_char_traits_i8_allocator_i8(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_3e40(__a: *mut unique_ptr_WasmCode, __b: *mut unique_ptr_WasmCode) {
    swap_WasmCode_a2f3(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_u8_ptr_u8_ptr(__a: *mut u8, __b: *mut u8) { swap_u8(__a, __b); }

#[inline]
pub unsafe fn iter_swap_u32_ptr_u32_ptr(__a: *mut u32, __b: *mut u32) { swap_u32(__a, __b); }

#[inline]
pub unsafe fn iter_swap_usize_ptr_usize_ptr(__a: *mut usize, __b: *mut usize) { swap_usize(__a, __b); }

#[inline]
pub unsafe fn iter_swap_u16_ptr_u16_ptr(__a: *mut u16, __b: *mut u16) { swap_u16(__a, __b); }

#[inline]
pub unsafe fn iter_swap_aba3(__a: *mut SharedFunctionInfoAndCount, __b: *mut SharedFunctionInfoAndCount) {
    swap_SharedFunctionInfoAndCount(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_AtomicSlot_AtomicSlot(__a: AtomicSlot, __b: AtomicSlot) {
    swap(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_43df(__a: *mut BreakLocation, __b: *mut BreakLocation) { swap_BreakLocation(__a, __b); }

#[inline]
pub unsafe fn iter_swap_fece(__a: *mut BuiltinsSorter_BuiltinDensitySlot, __b: *mut BuiltinsSorter_BuiltinDensitySlot) {
    swap_BuiltinDensitySlot(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_Cluster_ptr_ptr_Cluster_ptr_ptr(__a: *mut *mut Cluster, __b: *mut *mut Cluster) {
    swap_Cluster_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_d990(__a: *mut CoverageBlock, __b: *mut CoverageBlock) { swap_CoverageBlock(__a, __b); }

#[inline]
pub unsafe fn iter_swap_FrameSummary_ptr_fe9c(__a: *mut FrameSummary, __b: *mut FrameSummary) {
    swap_FrameSummary(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_3588(__a: *mut Handle_String_, __b: *mut Handle_String_) { swap_Handle_String_(__a, __b); }

#[inline]
pub unsafe fn iter_swap_f133(__a: *mut *mut NormalPage, __b: *mut *mut NormalPage) { swap_NormalPage_ptr(__a, __b); }

#[inline]
pub unsafe fn iter_swap_d1fe(__a: *mut NumberFormatSpan, __b: *mut NumberFormatSpan) {
    swap_NumberFormatSpan(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_ObjectData_ptr_ObjectData_ptr(
    __a: *mut ObjectStats_ObjectData,
    __b: *mut ObjectStats_ObjectData,
) {
    swap_ObjectData(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_7f42(__a: UnalignedSlot_f64, __b: UnalignedSlot_f64) {
    internal_swap_Reference_Reference_96f03(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_880f(__a: UnalignedSlot_f32, __b: UnalignedSlot_f32) {
    internal_swap_Reference_Reference_b717a(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_7d92(__a: UnalignedSlot_i32, __b: UnalignedSlot_i32) {
    internal_swap_Reference_Reference_272d8(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_b9b0(__a: UnalignedSlot_isize, __b: UnalignedSlot_isize) {
    internal_swap_Reference_Reference_355cb(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_e64c(__a: UnalignedSlot_i16, __b: UnalignedSlot_i16) {
    internal_swap_Reference_Reference_d7852(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_UnalignedSlot_i8_e694(__a: UnalignedSlot_i8, __b: UnalignedSlot_i8) {
    internal_swap_Reference_Reference_e67fb(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_UnalignedSlot_u8_1687(__a: UnalignedSlot_u8, __b: UnalignedSlot_u8) {
    internal_swap_Reference_Reference_eefc4(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_eaa9(__a: UnalignedSlot_u32, __b: UnalignedSlot_u32) {
    internal_swap_Reference_Reference_439c5(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_b3f1(__a: UnalignedSlot_usize, __b: UnalignedSlot_usize) {
    internal_swap_Reference_Reference_b82af(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_641d(__a: UnalignedSlot_u16, __b: UnalignedSlot_u16) {
    internal_swap_Reference_Reference_ec784(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_Variable_ptr_ptr_d909(__a: *mut *mut Variable, __b: *mut *mut Variable) {
    swap_Variable_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_b540(__a: *mut *mut Instruction, __b: *mut *mut Instruction) { swap_Instruction_ptr(__a, __b); }

#[inline]
pub unsafe fn iter_swap_58e7(
    __a: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __b: *mut *mut InstructionScheduler_ScheduleGraphNode,
) {
    swap_ScheduleGraphNode_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_fab7(__a: *mut *mut LiveRange, __b: *mut *mut LiveRange) { swap_LiveRange_ptr(__a, __b); }

#[inline]
pub unsafe fn iter_swap_c201(__a: *mut *mut MoveOperands, __b: *mut *mut MoveOperands) {
    swap_MoveOperands_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_ec20(__a: *mut *mut ObjectData, __b: *mut *mut ObjectData) {
    __Cr_swap_ObjectData_ptr_ObjectData_ptr_ref_ObjectData_ptr_ref_41_c0821(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_RpoNumber_ptr_RpoNumber_ptr(__a: *mut RpoNumber, __b: *mut RpoNumber) {
    swap_RpoNumber(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_5a35(__a: *mut *mut SpillRange, __b: *mut *mut SpillRange) { swap_SpillRange_ptr(__a, __b); }

#[inline]
pub unsafe fn iter_swap_007f(__a: *mut *mut TopLevelLiveRange, __b: *mut *mut TopLevelLiveRange) {
    swap_TopLevelLiveRange_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_Block_ptr_ptr_Block_ptr_ptr(__a: *mut *mut Block, __b: *mut *mut Block) {
    __Cr_swap_Block_ptr_Block_ptr_ref_Block_ptr_ref_41_13189(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_OpIndex_ptr_OpIndex_ptr(__a: *mut OpIndex, __b: *mut OpIndex) { swap_OpIndex(__a, __b); }

#[inline]
pub unsafe fn __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_41ae5(
    __a: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    __b: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
) {
    __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a7c7f(__a, __b);
}

#[inline]
pub unsafe fn __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_c4b54(
    __a: *mut SnapshotTable_Type_Snapshot,
    __b: *mut SnapshotTable_Type_Snapshot,
) {
    __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a69b8(__a, __b);
}

#[inline]
pub unsafe fn __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_c6e33(
    __a: *mut SnapshotTable_ValueType_Snapshot,
    __b: *mut SnapshotTable_ValueType_Snapshot,
) {
    __Cr_swap_Snapshot_Snapshot_ref_Snapshot_ref_41_a2811(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_Case_ptr_Case_ptr(__a: *mut SwitchOp_Case, __b: *mut SwitchOp_Case) { swap_Case(__a, __b); }

#[inline]
pub unsafe fn iter_swap_d64c(__a: *mut *mut ControlNode, __b: *mut *mut ControlNode) { swap_ControlNode_ptr(__a, __b); }

#[inline]
pub unsafe fn iter_swap_Capture_ptr_ptr_Capture_ptr_ptr(__a: *mut *mut Capture, __b: *mut *mut Capture) {
    swap_Capture_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_Tree_ptr_ptr_Tree_ptr_ptr(__a: *mut *mut Tree, __b: *mut *mut Tree) { swap_Tree_ptr(__a, __b); }

#[inline]
pub unsafe fn iter_swap_Slot_ptr_Slot_ptr(__a: *mut LiftoffStackSlots_Slot, __b: *mut LiftoffStackSlots_Slot) {
    swap_Slot(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_WasmCode_ptr_ptr_aecb(__a: *mut *mut WasmCode, __b: *mut *mut WasmCode) {
    swap_WasmCode_ptr(__a, __b);
}
