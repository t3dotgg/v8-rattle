//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::advance::{
    advance_1698, advance_1d91, advance_1f7f, advance_2de9, advance_38af, advance_4b73, advance_4d6f, advance_54b7,
    advance_5797, advance_6a17, advance_89ac, advance_8e21, advance_9166, advance_9429, advance_Case_ptr_isize_isize_0,
    advance_Flag_ptr_isize_isize_0, advance_Iterator__isize_isize_0, advance_LiveRange_ptr_ptr_isize_isize_0,
    advance_ObjectData_ptr_ptr_isize_isize_0, advance_Tree_ptr_ptr_isize_isize_0,
    advance_UseInterval_ptr_isize_isize_0, advance_ab18, advance_b46a, advance_bb19, advance_bec4, advance_c1ad,
    advance_c7fa, advance_c92b, advance_const_Field_ptr_isize_isize_0, advance_const_i32_ptr_isize_isize_0,
    advance_const_u32_ptr_isize_isize_0, advance_d557, advance_e2a2, advance_ef45, advance_ffee,
};
use crate::lib::__iterator::distance::{
    __Cr_distance_Iterator__Iterator__Iterator__73_2cc99, distance_0652, distance_28f5, distance_303c, distance_4108,
    distance_49f9, distance_5904, distance_630a, distance_643d, distance_6aaa, distance_6e77, distance_829c,
    distance_8587, distance_8b32, distance_8c90, distance_Case_ptr, distance_Flag_ptr, distance_Instruction_ptr_ptr,
    distance_LiveRange_ptr_ptr, distance_ObjectData_ptr_ptr, distance_TopLevelLiveRange_ptr_ptr, distance_Tree_ptr_ptr,
    distance_UseInterval_ptr, distance_UsePosition_ptr_ptr, distance___wrap_iter_CaseInfo_ptr,
    distance___wrap_iter_SpillSlotInfo_ptr, distance___wrap_iter_WasmExport_ptr, distance___wrap_iter_const_Entry_ptr,
    distance___wrap_iter_const_Value_ptr, distance___wrap_iter_const_i32_ptr, distance___wrap_iter_const_usize_ptr,
    distance___wrap_iter_i32_ptr, distance_b26c, distance_const_Block_ptr_ptr, distance_const_BuiltinLookupEntry_ptr,
    distance_const_Field_ptr, distance_const_MemoryRange_ptr, distance_const_UseInterval_ptr,
    distance_const_UsePosition_ptr_ptr, distance_const_i32_ptr, distance_const_u32_ptr, distance_pair_i32_Node_ptr_ptr,
};
use crate::lib::__iterator::next::{
    next_100f, next_6b25, next_725b, next_9e0f, next_Case_ptr_0, next_Instruction_ptr_ptr_0, next_LiveRange_ptr_ptr_0,
    next_Tree_ptr_ptr_0, next_UseInterval_ptr_0, next___wrap_iter_CaseInfo_ptr_0, next___wrap_iter_SpillSlotInfo_ptr_0,
    next___wrap_iter_WasmExport_ptr_0, next___wrap_iter_const_i32_ptr_0, next___wrap_iter_const_usize_ptr_0,
    next_const_Block_ptr_ptr_0, next_const_BuiltinLookupEntry_ptr_0, next_const_MemoryRange_ptr_0,
    next_pair_i32_Node_ptr_ptr_0,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_string_ptr, __wrap_iter_usize_ptr};
use crate::lib::__memory::shared_ptr::shared_ptr_StackFrame;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::string::string;
use crate::src::api::api::FastIterateArray_Entry;
use crate::src::ast::variables::Variable;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{LiveRange, TopLevelLiveRange, UseInterval, UsePosition};
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_OpIndex_VariableData_Snapshot, SnapshotTable_Type_Snapshot, SnapshotTable_ValueType_Snapshot,
};
use crate::src::copies::lib::__algorithm::iter_swap::{
    __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_41ae5,
    __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_c4b54,
    __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_c6e33, iter_swap_007f, iter_swap_22dd,
    iter_swap_2fb8, iter_swap_3588, iter_swap_36e2, iter_swap_3e40, iter_swap_43df, iter_swap_534f, iter_swap_58e7,
    iter_swap_641d, iter_swap_65e0, iter_swap_69c0, iter_swap_7301, iter_swap_7a96, iter_swap_7d92, iter_swap_7f42,
    iter_swap_880f, iter_swap_8bbc, iter_swap_8f26, iter_swap_921f, iter_swap_93e5, iter_swap_AtomicSlot_AtomicSlot,
    iter_swap_BasePage_ptr_ptr_129a, iter_swap_Block_ptr_ptr_Block_ptr_ptr, iter_swap_Capture_ptr_ptr_Capture_ptr_ptr,
    iter_swap_Case_ptr_Case_ptr, iter_swap_Cluster_ptr_ptr_Cluster_ptr_ptr, iter_swap_Entry_ptr_Entry_ptr,
    iter_swap_FrameSummary_ptr_fe9c, iter_swap_ObjectData_ptr_ObjectData_ptr, iter_swap_OpIndex_ptr_OpIndex_ptr,
    iter_swap_RpoNumber_ptr_RpoNumber_ptr, iter_swap_Slot_ptr_Slot_ptr, iter_swap_Tree_ptr_ptr_Tree_ptr_ptr,
    iter_swap_UnalignedSlot_i8_e694, iter_swap_UnalignedSlot_u8_1687, iter_swap_Variable_ptr_ptr_d909,
    iter_swap_WasmCode_ptr_ptr_aecb, iter_swap_a6f5, iter_swap_aba3, iter_swap_b3f1, iter_swap_b540, iter_swap_b9b0,
    iter_swap_bool_ptr_bool_ptr, iter_swap_c201, iter_swap_d1fe, iter_swap_d64c, iter_swap_d990, iter_swap_ddd0,
    iter_swap_e64c, iter_swap_eaa9, iter_swap_eac7, iter_swap_ec20, iter_swap_f133, iter_swap_f32_ptr_f32_ptr,
    iter_swap_f64_ptr_f64_ptr, iter_swap_fab7, iter_swap_fb6f, iter_swap_fece, iter_swap_i16_ptr_i16_ptr,
    iter_swap_i32_ptr_i32_ptr, iter_swap_i8_ptr_i8_ptr, iter_swap_isize_ptr_isize_ptr, iter_swap_string_ptr_string_ptr,
    iter_swap_u16_ptr_u16_ptr, iter_swap_u32_ptr_u32_ptr, iter_swap_u8_ptr_u8_ptr, iter_swap_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__iterator::prev::{
    prev_Case_ptr_0, prev_Instruction_ptr_ptr_0, prev_Tree_ptr_ptr_0, prev___wrap_iter_CaseInfo_ptr_0,
    prev___wrap_iter_WasmExport_ptr_0,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_1bb5, reverse_iterator_542c, reverse_iterator_CaseInfo_ptr, reverse_iterator_Case_ptr,
    reverse_iterator_Tree_ptr_ptr, reverse_iterator_WasmExport_ptr, reverse_iterator___wrap_iter_CaseInfo_ptr,
    reverse_iterator___wrap_iter_WasmExport_ptr, reverse_iterator_ca97, reverse_iterator_f23d,
    reverse_iterator_pair_i32_Node_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __wrap_iter_0d59, __wrap_iter_1158, __wrap_iter_5547, __wrap_iter_56e2,
    __wrap_iter_6549, __wrap_iter_7cd1, __wrap_iter_90f4, __wrap_iter_93dc, __wrap_iter_9fa1, __wrap_iter_BigUnit_ptr,
    __wrap_iter_CaseInfo_ptr, __wrap_iter_DelayedEntry_ptr, __wrap_iter_InliningTree_ptr_ptr,
    __wrap_iter_NonblockingPriorityUnit_ptr, __wrap_iter_SpillSlotInfo_ptr, __wrap_iter_WasmExport_ptr,
    __wrap_iter_bf30, __wrap_iter_const_Entry_ptr, __wrap_iter_const_SourcePositionTuple_ptr,
    __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr, __wrap_iter_const_pair_u32_u32_ptr,
    __wrap_iter_const_usize_ptr, __wrap_iter_ed40, __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_i32_ptr,
    __wrap_iter_u32_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile, unique_ptr_HeapSnapshot,
    unique_ptr_Inspectable, unique_ptr_WasmCode, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, pair_InstanceType_MapRef,
    pair_Nestability_unique_ptr_Task, pair_const_void_ptr_const_void_ptr, pair_i32_Node_ptr, pair_i32_usize,
    pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8, pair_usize_NormalPage_ptr, pair_usize_u32,
};
use crate::src::copies::lib::deque::{__deque_iterator_31f5, __deque_iterator_933d};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
use crate::src::execution::frames::FrameSummary;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::Handle_String_;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::object_stats::ObjectStats_ObjectData;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::maglev::maglev_ir::ControlNode;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::slots::{
    UnalignedSlot_f32, UnalignedSlot_f32_Reference, UnalignedSlot_f64, UnalignedSlot_f64_Reference, UnalignedSlot_i16,
    UnalignedSlot_i16_Reference, UnalignedSlot_i32, UnalignedSlot_i32_Reference, UnalignedSlot_i8,
    UnalignedSlot_i8_Reference, UnalignedSlot_isize, UnalignedSlot_isize_Reference, UnalignedSlot_u16,
    UnalignedSlot_u16_Reference, UnalignedSlot_u32, UnalignedSlot_u32_Reference, UnalignedSlot_u8,
    UnalignedSlot_u8_Reference, UnalignedSlot_usize, UnalignedSlot_usize_Reference,
};
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlot_Reference};
use crate::src::regexp::regexp_ast::{Capture, Tree};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData_BuiltinLookupEntry;
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerDescriptor_Field;

impl _IterOps__ClassicAlgPolicy {
    // advance
    #[inline]
    pub unsafe fn advance_Iterator__isize(__iter: *mut HandlerTable_LookupReturn_Iterator_, __count: isize) {
        advance_Iterator__isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_const_i32_ptr_isize(__iter: *mut *const i32, __count: isize) {
        advance_const_i32_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_const_u32_ptr_isize(__iter: *mut *const u32, __count: isize) {
        advance_const_u32_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_const_UseInterval_ptr_isize(__iter: *mut *const UseInterval, __count: isize) {
        advance_38af(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_1e82(__iter: *mut *const TrappingInstructionData, __count: isize) {
        advance_1d91(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_const_Field_ptr_isize(__iter: *mut *const DeserializerDescriptor_Field, __count: isize) {
        advance_const_Field_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance___wrap_iter_const_i32_ptr_isize(__iter: *mut __wrap_iter_const_i32_ptr, __count: isize) {
        advance_bec4(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_1eda(__iter: *mut __wrap_iter_const_pair_i32_i32_ptr, __count: isize) {
        advance_1698(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_17ce(__iter: *mut __wrap_iter_6549, __count: isize) { advance_9429(__iter, __count); }

    #[inline]
    pub unsafe fn advance_a482(__iter: *mut __wrap_iter_bf30, __count: isize) { advance_ef45(__iter, __count); }

    #[inline]
    pub unsafe fn advance_3384(__iter: *mut __wrap_iter_5547, __count: isize) { advance_8e21(__iter, __count); }

    #[inline]
    pub unsafe fn advance_6c04(__iter: *mut __wrap_iter_1158, __count: isize) { advance_ffee(__iter, __count); }

    #[inline]
    pub unsafe fn advance_c435(__iter: *mut __wrap_iter_7cd1, __count: isize) { advance_9166(__iter, __count); }

    #[inline]
    pub unsafe fn advance_fbfc(__iter: *mut __wrap_iter_90f4, __count: isize) { advance_6a17(__iter, __count); }

    #[inline]
    pub unsafe fn advance_ea6f(__iter: *mut __wrap_iter_93dc, __count: isize) { advance_bb19(__iter, __count); }

    #[inline]
    pub unsafe fn advance_bcff(__iter: *mut __wrap_iter_9fa1, __count: isize) { advance_4b73(__iter, __count); }

    #[inline]
    pub unsafe fn advance_ff37(__iter: *mut __wrap_iter_const_pair_u32_u32_ptr, __count: isize) {
        advance_1f7f(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_e51c(__iter: *mut __wrap_iter_const_SourcePositionTuple_ptr, __count: isize) {
        advance_ab18(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_3545(__iter: *mut __wrap_iter_const_Entry_ptr, __count: isize) {
        advance_c7fa(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_08af(__iter: *mut __Cr___wrap_iter_const_Value_ptr_6149b, __count: isize) {
        advance_4d6f(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance___wrap_iter_i32_ptr_isize(__iter: *mut __wrap_iter_i32_ptr, __count: isize) {
        advance_c92b(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_6d20(__iter: *mut __wrap_iter_0d59, __count: isize) { advance_e2a2(__iter, __count); }

    #[inline]
    pub unsafe fn advance_b1b7(__iter: *mut __wrap_iter_ed40, __count: isize) { advance_5797(__iter, __count); }

    #[inline]
    pub unsafe fn advance___wrap_iter_CaseInfo_ptr_isize(__iter: *mut __wrap_iter_CaseInfo_ptr, __count: isize) {
        advance_89ac(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance___wrap_iter_WasmExport_ptr_isize(__iter: *mut __wrap_iter_WasmExport_ptr, __count: isize) {
        advance_d557(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_pair_i32_Node_ptr_ptr_isize(__iter: *mut *mut pair_i32_Node_ptr, __count: isize) {
        advance_b46a(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_Flag_ptr_isize(__iter: *mut *mut Flag, __count: isize) {
        advance_Flag_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_LiveRange_ptr_ptr_isize(__iter: *mut *mut *mut LiveRange, __count: isize) {
        advance_LiveRange_ptr_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_ObjectData_ptr_ptr_isize(__iter: *mut *mut *mut ObjectData, __count: isize) {
        advance_ObjectData_ptr_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_TopLevelLiveRange_ptr_ptr_isize(__iter: *mut *mut *mut TopLevelLiveRange, __count: isize) {
        advance_2de9(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_UseInterval_ptr_isize(__iter: *mut *mut UseInterval, __count: isize) {
        advance_UseInterval_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_UsePosition_ptr_ptr_isize(__iter: *mut *mut *mut UsePosition, __count: isize) {
        advance_54b7(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_const_UsePosition_ptr_ptr_isize(__iter: *mut *const *mut UsePosition, __count: isize) {
        advance_c1ad(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_Case_ptr_isize(__iter: *mut *mut SwitchOp_Case, __count: isize) {
        advance_Case_ptr_isize_isize_0(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance_Tree_ptr_ptr_isize(__iter: *mut *mut *mut Tree, __count: isize) {
        advance_Tree_ptr_ptr_isize_isize_0(__iter, __count);
    }

    // distance
    #[inline]
    pub unsafe fn distance_Iterator_(
        __first: HandlerTable_LookupReturn_Iterator_,
        __last: HandlerTable_LookupReturn_Iterator_,
    ) -> isize {
        __Cr_distance_Iterator__Iterator__Iterator__73_2cc99(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_i32_ptr(__first: *const i32, __last: *const i32) -> isize {
        distance_const_i32_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_u32_ptr(__first: *const u32, __last: *const u32) -> isize {
        distance_const_u32_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_MemoryRange_ptr(__first: *const MemoryRange, __last: *const MemoryRange) -> isize {
        distance_const_MemoryRange_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_BuiltinLookupEntry_ptr(
        __first: *const EmbeddedData_BuiltinLookupEntry,
        __last: *const EmbeddedData_BuiltinLookupEntry,
    ) -> isize {
        distance_const_BuiltinLookupEntry_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_UseInterval_ptr(__first: *const UseInterval, __last: *const UseInterval) -> isize {
        distance_const_UseInterval_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_1b49(
        __first: *const TrappingInstructionData,
        __last: *const TrappingInstructionData,
    ) -> isize {
        distance_303c(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_Field_ptr(
        __first: *const DeserializerDescriptor_Field,
        __last: *const DeserializerDescriptor_Field,
    ) -> isize {
        distance_const_Field_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_const_i32_ptr(
        __first: __wrap_iter_const_i32_ptr,
        __last: __wrap_iter_const_i32_ptr,
    ) -> isize {
        distance___wrap_iter_const_i32_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_e33e(__first: __wrap_iter_56e2, __last: __wrap_iter_56e2) -> isize {
        distance_8587(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_cb25(
        __first: __wrap_iter_const_pair_i32_i32_ptr,
        __last: __wrap_iter_const_pair_i32_i32_ptr,
    ) -> isize {
        distance_8b32(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_57fc(__first: __wrap_iter_6549, __last: __wrap_iter_6549) -> isize {
        distance_0652(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_e64b(__first: __wrap_iter_bf30, __last: __wrap_iter_bf30) -> isize {
        distance_28f5(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_491c(__first: __wrap_iter_5547, __last: __wrap_iter_5547) -> isize {
        distance_643d(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_ede6(__first: __wrap_iter_1158, __last: __wrap_iter_1158) -> isize {
        distance_5904(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_9400(__first: __wrap_iter_7cd1, __last: __wrap_iter_7cd1) -> isize {
        distance_6aaa(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_a759(__first: __wrap_iter_90f4, __last: __wrap_iter_90f4) -> isize {
        distance_829c(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_452f(__first: __wrap_iter_93dc, __last: __wrap_iter_93dc) -> isize {
        distance_b26c(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_fd18(__first: __wrap_iter_9fa1, __last: __wrap_iter_9fa1) -> isize {
        distance_49f9(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_1ae7(
        __first: __wrap_iter_const_pair_u32_u32_ptr,
        __last: __wrap_iter_const_pair_u32_u32_ptr,
    ) -> isize {
        distance_6e77(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_const_usize_ptr(
        __first: __wrap_iter_const_usize_ptr,
        __last: __wrap_iter_const_usize_ptr,
    ) -> isize {
        distance___wrap_iter_const_usize_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_a682(
        __first: __wrap_iter_const_SourcePositionTuple_ptr,
        __last: __wrap_iter_const_SourcePositionTuple_ptr,
    ) -> isize {
        distance_4108(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_const_Entry_ptr(
        __first: __wrap_iter_const_Entry_ptr,
        __last: __wrap_iter_const_Entry_ptr,
    ) -> isize {
        distance___wrap_iter_const_Entry_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_const_Value_ptr(
        __first: __Cr___wrap_iter_const_Value_ptr_6149b,
        __last: __Cr___wrap_iter_const_Value_ptr_6149b,
    ) -> isize {
        distance___wrap_iter_const_Value_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_i32_ptr(__first: __wrap_iter_i32_ptr, __last: __wrap_iter_i32_ptr) -> isize {
        distance___wrap_iter_i32_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_5c35(__first: __wrap_iter_0d59, __last: __wrap_iter_0d59) -> isize {
        distance_630a(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_ecb0(__first: __wrap_iter_ed40, __last: __wrap_iter_ed40) -> isize {
        distance_8c90(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_CaseInfo_ptr(
        __first: __wrap_iter_CaseInfo_ptr,
        __last: __wrap_iter_CaseInfo_ptr,
    ) -> isize {
        distance___wrap_iter_CaseInfo_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_SpillSlotInfo_ptr(
        __first: __wrap_iter_SpillSlotInfo_ptr,
        __last: __wrap_iter_SpillSlotInfo_ptr,
    ) -> isize {
        distance___wrap_iter_SpillSlotInfo_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_WasmExport_ptr(
        __first: __wrap_iter_WasmExport_ptr,
        __last: __wrap_iter_WasmExport_ptr,
    ) -> isize {
        distance___wrap_iter_WasmExport_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_pair_i32_Node_ptr_ptr(
        __first: *mut pair_i32_Node_ptr,
        __last: *mut pair_i32_Node_ptr,
    ) -> isize {
        distance_pair_i32_Node_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_Flag_ptr(__first: *mut Flag, __last: *mut Flag) -> isize {
        distance_Flag_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_Instruction_ptr_ptr(__first: *mut *mut Instruction, __last: *mut *mut Instruction) -> isize {
        distance_Instruction_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_LiveRange_ptr_ptr(__first: *mut *mut LiveRange, __last: *mut *mut LiveRange) -> isize {
        distance_LiveRange_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_ObjectData_ptr_ptr(__first: *mut *mut ObjectData, __last: *mut *mut ObjectData) -> isize {
        distance_ObjectData_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_TopLevelLiveRange_ptr_ptr(
        __first: *mut *mut TopLevelLiveRange,
        __last: *mut *mut TopLevelLiveRange,
    ) -> isize {
        distance_TopLevelLiveRange_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_UseInterval_ptr(__first: *mut UseInterval, __last: *mut UseInterval) -> isize {
        distance_UseInterval_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_UsePosition_ptr_ptr(__first: *mut *mut UsePosition, __last: *mut *mut UsePosition) -> isize {
        distance_UsePosition_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_UsePosition_ptr_ptr(
        __first: *const *mut UsePosition,
        __last: *const *mut UsePosition,
    ) -> isize {
        distance_const_UsePosition_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_const_Block_ptr_ptr(__first: *const *mut Block, __last: *const *mut Block) -> isize {
        distance_const_Block_ptr_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_Case_ptr(__first: *mut SwitchOp_Case, __last: *mut SwitchOp_Case) -> isize {
        distance_Case_ptr(__first, __last)
    }

    #[inline]
    pub unsafe fn distance_Tree_ptr_ptr(__first: *mut *mut Tree, __last: *mut *mut Tree) -> isize {
        distance_Tree_ptr_ptr(__first, __last)
    }

    // iter_move
    #[inline]
    pub unsafe fn __Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_718d7(
        __i: *mut FastIterateArray_Entry,
    ) -> *mut FastIterateArray_Entry {
        __i
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_Entry_ptr_0_Entry_ptr_ref_117_f96e9(
        __i: *mut FastIterateArray_Entry,
    ) -> *mut FastIterateArray_Entry {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_430c(
        __i: *mut *const TemplateHashMapEntry_d008,
    ) -> *mut *const TemplateHashMapEntry_d008 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_de64(
        __i: *mut *const TemplateHashMapEntry_d008,
    ) -> *mut *const TemplateHashMapEntry_d008 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_de32(__i: *mut *const CompilationDependency) -> *mut *const CompilationDependency { __i }

    #[inline]
    pub unsafe fn __iter_move_CompilationDependency_ptr_ptr_0(
        __i: *mut *const CompilationDependency,
    ) -> *mut *const CompilationDependency {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_BasePage_ptr_ptr_ref_0(__i: *mut *mut BasePage) -> *mut *mut BasePage { __i }

    #[inline]
    pub unsafe fn __iter_move_BasePage_ptr_ptr_0(__i: *mut *mut BasePage) -> *mut *mut BasePage { __i }

    #[inline]
    pub unsafe fn __iter_move_43ff(
        __i: *mut BasicPersistent_MicrotaskQueue_1c92,
    ) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_f64_ptr_ref_0(__i: *mut f64) -> *mut f64 { __i }

    #[inline]
    pub unsafe fn __iter_move_f64_ptr_0(__i: *mut f64) -> *mut f64 { __i }

    #[inline]
    pub unsafe fn __iter_move_f32_ptr_ref_0(__i: *mut f32) -> *mut f32 { __i }

    #[inline]
    pub unsafe fn __iter_move_f32_ptr_0(__i: *mut f32) -> *mut f32 { __i }

    #[inline]
    pub unsafe fn __iter_move_i32_ptr_ref_0(__i: *mut i32) -> *mut i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_i32_ptr_0(__i: *mut i32) -> *mut i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_isize_ptr_ref_0(__i: *mut isize) -> *mut isize { __i }

    #[inline]
    pub unsafe fn __iter_move_isize_ptr_0(__i: *mut isize) -> *mut isize { __i }

    #[inline]
    pub unsafe fn __iter_move_i16_ptr_ref_0(__i: *mut i16) -> *mut i16 { __i }

    #[inline]
    pub unsafe fn __iter_move_i16_ptr_0(__i: *mut i16) -> *mut i16 { __i }

    #[inline]
    pub unsafe fn __Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(__i: *mut i8) -> *mut i8 { __i }

    #[inline]
    pub unsafe fn __iter_move_i8_ptr_0(__i: *mut i8) -> *mut i8 { __i }

    #[inline]
    pub unsafe fn __iter_move_4577(__i: __deque_iterator_31f5) -> *mut *mut TurbofanCompilationJob { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_5097(__i: __deque_iterator_31f5) -> *mut *mut TurbofanCompilationJob { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_ca20(__i: __deque_iterator_933d) -> *mut *mut DeoptimizationExit { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_c6d5(__i: __deque_iterator_933d) -> *mut *mut DeoptimizationExit { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_f64_ptr_ref_0(__i: __wrap_iter_f64_ptr) -> *mut f64 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_f32_ptr_ref_0(__i: __wrap_iter_f32_ptr) -> *mut f32 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_i32_ptr_ref_0(__i: __wrap_iter_i32_ptr) -> *mut i32 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_7d86(__i: __wrap_iter_0d59) -> *mut pair_span_const_u8_span_const_u8 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_5e67(__i: __wrap_iter_ed40) -> *mut pair_span_const_u8_f2cd { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_u32_ptr_ref_0(__i: __wrap_iter_u32_ptr) -> *mut u32 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_u32_ptr_0(__i: __wrap_iter_u32_ptr) -> *mut u32 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_usize_ptr_ref_0(__i: __wrap_iter_usize_ptr) -> *mut usize {
        __i.__Cr_op_deref_const_74620()
    }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_CaseInfo_ptr_ref_0(__i: __wrap_iter_CaseInfo_ptr) -> *mut CaseInfo {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_BigUnit_ptr_ref_0(
        __i: __wrap_iter_BigUnit_ptr,
    ) -> *mut CompilationUnitQueues_BigUnit {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_21d4(
        __i: __wrap_iter_NonblockingPriorityUnit_ptr,
    ) -> *mut CompilationUnitQueues_NonblockingPriorityUnit {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_8b2d(__i: __wrap_iter_InliningTree_ptr_ptr) -> *mut *mut InliningTree { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_WasmExport_ptr_ref_0(__i: __wrap_iter_WasmExport_ptr) -> *mut WasmExport {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_60c4(__i: __wrap_iter_DelayedEntry_ptr) -> *mut DefaultForegroundTaskRunner_DelayedEntry {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_5fd2(
        __i: *mut pair_const_void_ptr_const_void_ptr,
    ) -> *mut pair_const_void_ptr_const_void_ptr {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_d4bc(
        __i: *mut pair_const_void_ptr_const_void_ptr,
    ) -> *mut pair_const_void_ptr_const_void_ptr {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_pair_i32_usize_ptr_ref_0(__i: *mut pair_i32_usize) -> *mut pair_i32_usize { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_i32_Node_ptr_ptr_ref_0(__i: *mut pair_i32_Node_ptr) -> *mut pair_i32_Node_ptr { __i }

    #[inline]
    pub unsafe fn __iter_move_c0ff(
        __i: *mut pair_span_const_u8_span_const_u8,
    ) -> *mut pair_span_const_u8_span_const_u8 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_1627(__i: *mut pair_span_const_u8_f2cd) -> *mut pair_span_const_u8_f2cd { __i }

    #[inline]
    pub unsafe fn __Cr___iter_move_pair_fn_void_ptr_ptr_ref_0_pair_fn_void_ptr_ptr_ref_117_d33b2(
        __i: *mut __Cr_pair_fn_void_ptr_0232b,
    ) -> *mut __Cr_pair_fn_void_ptr_0232b {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_pair_usize_u32_ptr_ref_0(__i: *mut pair_usize_u32) -> *mut pair_usize_u32 { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_usize_u32_ptr_0(__i: *mut pair_usize_u32) -> *mut pair_usize_u32 { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_usize_usize_ptr_ref_0(__i: *mut pair_usize_usize) -> *mut pair_usize_usize { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_usize_usize_ptr_0(__i: *mut pair_usize_usize) -> *mut pair_usize_usize { __i }

    #[inline]
    pub unsafe fn __iter_move_1811(__i: *mut pair_usize_NormalPage_ptr) -> *mut pair_usize_NormalPage_ptr { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_usize_NormalPage_ptr_ptr_0(
        __i: *mut pair_usize_NormalPage_ptr,
    ) -> *mut pair_usize_NormalPage_ptr {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_093a(__i: *mut pair_InstanceType_MapRef) -> *mut pair_InstanceType_MapRef { __i }

    #[inline]
    pub unsafe fn __iter_move_116c(
        __i: *mut pair_Nestability_unique_ptr_Task,
    ) -> *mut pair_Nestability_unique_ptr_Task {
        __i
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_pair_fn_void_ptr_ptr_ref_0_pair_fn_void_ptr_ptr_ref_117_07248(
        __i: *mut __Cr_pair_fn_void_ptr_b2c61,
    ) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
        __i
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_pair_fn_void_ptr_ptr_ref_0_pair_fn_void_ptr_ptr_ref_117_75e75(
        __i: *mut __Cr_pair_fn_void_ptr_77475,
    ) -> *mut __Cr_pair_fn_void_ptr_77475 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_2afe(__i: reverse_iterator_542c) -> *mut pair_span_const_u8_span_const_u8 {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_92ef(__i: reverse_iterator_f23d) -> *mut pair_span_const_u8_f2cd { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_b523(__i: reverse_iterator___wrap_iter_CaseInfo_ptr) -> *mut CaseInfo { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_02b7(__i: reverse_iterator___wrap_iter_WasmExport_ptr) -> *mut WasmExport {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_c634(__i: reverse_iterator_pair_i32_Node_ptr_ptr) -> *mut pair_i32_Node_ptr {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_db00(__i: reverse_iterator_1bb5) -> *mut pair_span_const_u8_span_const_u8 {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_fa47(__i: reverse_iterator_ca97) -> *mut pair_span_const_u8_f2cd { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_1699(__i: reverse_iterator_CaseInfo_ptr) -> *mut CaseInfo { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_reverse_iterator_Case_ptr_ref_0(__i: reverse_iterator_Case_ptr) -> *mut SwitchOp_Case {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_5974(__i: reverse_iterator_Tree_ptr_ptr) -> *mut *mut Tree { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_16fa(__i: reverse_iterator_WasmExport_ptr) -> *mut WasmExport { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_shared_ptr_StackFrame_ptr_ref_0(
        __i: *mut shared_ptr_StackFrame,
    ) -> *mut shared_ptr_StackFrame {
        __i
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(__i: *mut string) -> *mut string { __i }

    #[inline]
    pub unsafe fn __Cr___iter_move_string_ptr_0_string_ptr_ref_117_ea08c(__i: *mut string) -> *mut string { __i }

    #[inline]
    pub unsafe fn __iter_move_429f(__i: *mut tuple_ValueNode_ptr_i32) -> *mut tuple_ValueNode_ptr_i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_6c32(
        __i: *mut unique_ptr_array_PersistentNode_256,
    ) -> *mut unique_ptr_array_PersistentNode_256 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_unique_ptr_Task_ptr_ref_0(
        __i: *mut __Cr_unique_ptr_Task_abff1,
    ) -> *mut __Cr_unique_ptr_Task_abff1 {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_unique_ptr_CpuProfile_ptr_ref_0(
        __i: *mut unique_ptr_CpuProfile,
    ) -> *mut unique_ptr_CpuProfile {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_ced4(__i: *mut unique_ptr_HeapSnapshot) -> *mut unique_ptr_HeapSnapshot { __i }

    #[inline]
    pub unsafe fn __iter_move_09b9(
        __i: *mut unique_ptr_CompilationEventCallback,
    ) -> *mut unique_ptr_CompilationEventCallback {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_unique_ptr_WasmCode_ptr_ref_0(__i: *mut unique_ptr_WasmCode) -> *mut unique_ptr_WasmCode {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_unique_ptr_WasmCode_ptr_0(__i: *mut unique_ptr_WasmCode) -> *mut unique_ptr_WasmCode {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_unique_ptr_Inspectable_ptr_ref_0(
        __i: *mut unique_ptr_Inspectable,
    ) -> *mut unique_ptr_Inspectable {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_u8_ptr_ref_0(__i: *mut u8) -> *mut u8 { __i }

    #[inline]
    pub unsafe fn __iter_move_u8_ptr_0(__i: *mut u8) -> *mut u8 { __i }

    #[inline]
    pub unsafe fn __iter_move_u32_ptr_ref_0(__i: *mut u32) -> *mut u32 { __i }

    #[inline]
    pub unsafe fn __iter_move_u32_ptr_0(__i: *mut u32) -> *mut u32 { __i }

    #[inline]
    pub unsafe fn __iter_move_usize_ptr_ref_0(__i: *mut usize) -> *mut usize { __i }

    #[inline]
    pub unsafe fn __iter_move_usize_ptr_0(__i: *mut usize) -> *mut usize { __i }

    #[inline]
    pub unsafe fn __iter_move_u16_ptr_ref_0(__i: *mut u16) -> *mut u16 { __i }

    #[inline]
    pub unsafe fn __iter_move_u16_ptr_0(__i: *mut u16) -> *mut u16 { __i }

    #[inline]
    pub unsafe fn __iter_move_a8c5(__i: *mut SharedFunctionInfoAndCount) -> *mut SharedFunctionInfoAndCount { __i }

    #[inline]
    pub unsafe fn __iter_move_SharedFunctionInfoAndCount_ptr_0(
        __i: *mut SharedFunctionInfoAndCount,
    ) -> *mut SharedFunctionInfoAndCount {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_BreakLocation_ptr_ref_0(__i: *mut BreakLocation) -> *mut BreakLocation { __i }

    #[inline]
    pub unsafe fn __iter_move_BreakLocation_ptr_0(__i: *mut BreakLocation) -> *mut BreakLocation { __i }

    #[inline]
    pub unsafe fn __iter_move_BuiltinDensitySlot_ptr_ref_0(
        __i: *mut BuiltinsSorter_BuiltinDensitySlot,
    ) -> *mut BuiltinsSorter_BuiltinDensitySlot {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_BuiltinDensitySlot_ptr_0(
        __i: *mut BuiltinsSorter_BuiltinDensitySlot,
    ) -> *mut BuiltinsSorter_BuiltinDensitySlot {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_Cluster_ptr_ptr_ref_0(__i: *mut *mut Cluster) -> *mut *mut Cluster { __i }

    #[inline]
    pub unsafe fn __iter_move_Cluster_ptr_ptr_0(__i: *mut *mut Cluster) -> *mut *mut Cluster { __i }

    #[inline]
    pub unsafe fn __iter_move_CoverageBlock_ptr_ref_0(__i: *mut CoverageBlock) -> *mut CoverageBlock { __i }

    #[inline]
    pub unsafe fn __iter_move_CoverageBlock_ptr_0(__i: *mut CoverageBlock) -> *mut CoverageBlock { __i }

    #[inline]
    pub unsafe fn __iter_move_FrameSummary_ptr_ref_0(__i: *mut FrameSummary) -> *mut FrameSummary { __i }

    #[inline]
    pub unsafe fn __iter_move_Handle_String__ptr_ref_0(__i: *mut Handle_String_) -> *mut Handle_String_ { __i }

    #[inline]
    pub unsafe fn __iter_move_Handle_String__ptr_0(__i: *mut Handle_String_) -> *mut Handle_String_ { __i }

    #[inline]
    pub unsafe fn __iter_move_PooledVirtualMemory_ptr_ref_0(
        __i: *mut MemoryPool_PooledVirtualMemory,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_NormalPage_ptr_ptr_ref_0(__i: *mut *mut NormalPage) -> *mut *mut NormalPage { __i }

    #[inline]
    pub unsafe fn __iter_move_NormalPage_ptr_ptr_0(__i: *mut *mut NormalPage) -> *mut *mut NormalPage { __i }

    #[inline]
    pub unsafe fn __iter_move_NumberFormatSpan_ptr_ref_0(__i: *mut NumberFormatSpan) -> *mut NumberFormatSpan { __i }

    #[inline]
    pub unsafe fn __iter_move_NumberFormatSpan_ptr_0(__i: *mut NumberFormatSpan) -> *mut NumberFormatSpan { __i }

    #[inline]
    pub unsafe fn __iter_move_ObjectData_ptr_ref_0(__i: *mut ObjectStats_ObjectData) -> *mut ObjectStats_ObjectData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_ObjectData_ptr_0(__i: *mut ObjectStats_ObjectData) -> *mut ObjectStats_ObjectData { __i }

    #[inline]
    pub unsafe fn __iter_move_PooledPage_ptr_ref_0(__i: *mut PooledPage) -> *mut PooledPage { __i }

    #[inline]
    pub unsafe fn __iter_move_Variable_ptr_ptr_ref_0(__i: *mut *mut Variable) -> *mut *mut Variable { __i }

    #[inline]
    pub unsafe fn __iter_move_Variable_ptr_ptr_0(__i: *mut *mut Variable) -> *mut *mut Variable { __i }

    #[inline]
    pub unsafe fn __iter_move_CaseInfo_ptr_ref_0(__i: *mut CaseInfo) -> *mut CaseInfo { __i }

    #[inline]
    pub unsafe fn __iter_move_Instruction_ptr_ptr_ref_0(__i: *mut *mut Instruction) -> *mut *mut Instruction { __i }

    #[inline]
    pub unsafe fn __iter_move_LiveRange_ptr_ptr_ref_0(__i: *mut *mut LiveRange) -> *mut *mut LiveRange { __i }

    #[inline]
    pub unsafe fn __iter_move_LiveRange_ptr_ptr_0(__i: *mut *mut LiveRange) -> *mut *mut LiveRange { __i }

    #[inline]
    pub unsafe fn __iter_move_MoveOperands_ptr_ptr_ref_0(__i: *mut *mut MoveOperands) -> *mut *mut MoveOperands { __i }

    #[inline]
    pub unsafe fn __iter_move_MoveOperands_ptr_ptr_0(__i: *mut *mut MoveOperands) -> *mut *mut MoveOperands { __i }

    #[inline]
    pub unsafe fn __iter_move_ObjectData_ptr_ptr_ref_0(__i: *mut *mut ObjectData) -> *mut *mut ObjectData { __i }

    #[inline]
    pub unsafe fn __iter_move_ObjectData_ptr_ptr_0(__i: *mut *mut ObjectData) -> *mut *mut ObjectData { __i }

    #[inline]
    pub unsafe fn __iter_move_TopLevelLiveRange_ptr_ptr_ref_0(
        __i: *mut *mut TopLevelLiveRange,
    ) -> *mut *mut TopLevelLiveRange {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_TopLevelLiveRange_ptr_ptr_0(
        __i: *mut *mut TopLevelLiveRange,
    ) -> *mut *mut TopLevelLiveRange {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_Case_ptr_ref_0(__i: *mut SwitchOp_Case) -> *mut SwitchOp_Case { __i }

    #[inline]
    pub unsafe fn __iter_move_ControlNode_ptr_ptr_ref_0(__i: *mut *mut ControlNode) -> *mut *mut ControlNode { __i }

    #[inline]
    pub unsafe fn __iter_move_ControlNode_ptr_ptr_0(__i: *mut *mut ControlNode) -> *mut *mut ControlNode { __i }

    #[inline]
    pub unsafe fn __iter_move_MaglevCallSiteInfo_ptr_ptr_ref_0(
        __i: *mut *mut MaglevCallSiteInfo,
    ) -> *mut *mut MaglevCallSiteInfo {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_MaglevCallSiteInfo_ptr_ptr_0(
        __i: *mut *mut MaglevCallSiteInfo,
    ) -> *mut *mut MaglevCallSiteInfo {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_Capture_ptr_ptr_ref_0(__i: *mut *mut Capture) -> *mut *mut Capture { __i }

    #[inline]
    pub unsafe fn __iter_move_Capture_ptr_ptr_0(__i: *mut *mut Capture) -> *mut *mut Capture { __i }

    #[inline]
    pub unsafe fn __iter_move_Tree_ptr_ptr_ref_0(__i: *mut *mut Tree) -> *mut *mut Tree { __i }

    #[inline]
    pub unsafe fn __iter_move_WeakScriptHandle_ptr_ref_0(__i: *mut WeakScriptHandle) -> *mut WeakScriptHandle { __i }

    #[inline]
    pub unsafe fn __iter_move_CachedDebuggingCode_ptr_ref_0(
        __i: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> *mut DebugInfoImpl_CachedDebuggingCode {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_DeserializationUnit_ptr_ref_0(__i: *mut DeserializationUnit) -> *mut DeserializationUnit {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_Slot_ptr_ref_0(__i: *mut LiftoffStackSlots_Slot) -> *mut LiftoffStackSlots_Slot { __i }

    #[inline]
    pub unsafe fn __iter_move_Slot_ptr_0(__i: *mut LiftoffStackSlots_Slot) -> *mut LiftoffStackSlots_Slot { __i }

    #[inline]
    pub unsafe fn __iter_move_UnpublishedWasmCode_ptr_ref_0(__i: *mut UnpublishedWasmCode) -> *mut UnpublishedWasmCode {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_WasmCode_ptr_ptr_ref_0(__i: *mut *mut WasmCode) -> *mut *mut WasmCode { __i }

    #[inline]
    pub unsafe fn __iter_move_WasmCode_ptr_ptr_0(__i: *mut *mut WasmCode) -> *mut *mut WasmCode { __i }

    #[inline]
    pub unsafe fn __iter_move_WasmExport_ptr_ref_0(__i: *mut WasmExport) -> *mut WasmExport { __i }

    #[inline]
    pub unsafe fn __iter_move_String16_ptr_ref_0(__i: *mut String16) -> *mut String16 { __i }

    #[inline]
    pub unsafe fn __iter_move_ProfileDescriptor_ptr_ref_0(
        __i: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_AtomicSlot_ref_0(__i: AtomicSlot) -> AtomicSlot_Reference { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_AtomicSlot_0(__i: AtomicSlot) -> AtomicSlot_Reference { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_f64_ref_0(__i: UnalignedSlot_f64) -> UnalignedSlot_f64_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_f64_0(__i: UnalignedSlot_f64) -> UnalignedSlot_f64_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_f32_ref_0(__i: UnalignedSlot_f32) -> UnalignedSlot_f32_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_f32_0(__i: UnalignedSlot_f32) -> UnalignedSlot_f32_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_i32_ref_0(__i: UnalignedSlot_i32) -> UnalignedSlot_i32_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_i32_0(__i: UnalignedSlot_i32) -> UnalignedSlot_i32_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_isize_ref_0(__i: UnalignedSlot_isize) -> UnalignedSlot_isize_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_isize_0(__i: UnalignedSlot_isize) -> UnalignedSlot_isize_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_i16_ref_0(__i: UnalignedSlot_i16) -> UnalignedSlot_i16_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_i16_0(__i: UnalignedSlot_i16) -> UnalignedSlot_i16_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_i8_ref_0(__i: UnalignedSlot_i8) -> UnalignedSlot_i8_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_i8_0(__i: UnalignedSlot_i8) -> UnalignedSlot_i8_Reference { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_u8_ref_0(__i: UnalignedSlot_u8) -> UnalignedSlot_u8_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_u8_0(__i: UnalignedSlot_u8) -> UnalignedSlot_u8_Reference { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_u32_ref_0(__i: UnalignedSlot_u32) -> UnalignedSlot_u32_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_u32_0(__i: UnalignedSlot_u32) -> UnalignedSlot_u32_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_usize_ref_0(__i: UnalignedSlot_usize) -> UnalignedSlot_usize_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_usize_0(__i: UnalignedSlot_usize) -> UnalignedSlot_usize_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_u16_ref_0(__i: UnalignedSlot_u16) -> UnalignedSlot_u16_Reference {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_UnalignedSlot_u16_0(__i: UnalignedSlot_u16) -> UnalignedSlot_u16_Reference {
        __i.op_deref()
    }

    // iter_swap
    #[inline]
    pub unsafe fn __Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_e695a(
        __a: *mut FastIterateArray_Entry,
        __b: *mut FastIterateArray_Entry,
    ) {
        iter_swap_Entry_ptr_Entry_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_Entry_ptr_ref_Entry_ptr_Entry_ptr_ref_Entry_ptr_ref_137_6a0d2(
        __a: *mut FastIterateArray_Entry,
        __b: *mut FastIterateArray_Entry,
    ) {
        iter_swap_Entry_ptr_Entry_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_bool_ptr_ref_bool_ptr_ref(__a: *mut bool, __b: *mut bool) {
        iter_swap_bool_ptr_bool_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_dbb7(
        __a: *mut *const TemplateHashMapEntry_d008,
        __b: *mut *const TemplateHashMapEntry_d008,
    ) {
        iter_swap_a6f5(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_c407(
        __a: *mut *const TemplateHashMapEntry_d008,
        __b: *mut *const TemplateHashMapEntry_d008,
    ) {
        iter_swap_a6f5(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_ebb6(__a: *mut *const CompilationDependency, __b: *mut *const CompilationDependency) {
        iter_swap_93e5(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_7ac1(__a: *mut *const CompilationDependency, __b: *mut *const CompilationDependency) {
        iter_swap_93e5(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_d99d(__a: *mut *mut BasePage, __b: *mut *mut BasePage) {
        iter_swap_BasePage_ptr_ptr_129a(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_da00(__a: *mut *mut BasePage, __b: *mut *mut BasePage) {
        iter_swap_BasePage_ptr_ptr_129a(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_f64_ptr_ref_f64_ptr_ref(__a: *mut f64, __b: *mut f64) {
        iter_swap_f64_ptr_f64_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_f64_ptr_ref_f64_ptr(__a: *mut f64, __b: *mut f64) { iter_swap_f64_ptr_f64_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_f32_ptr_ref_f32_ptr_ref(__a: *mut f32, __b: *mut f32) {
        iter_swap_f32_ptr_f32_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_f32_ptr_ref_f32_ptr(__a: *mut f32, __b: *mut f32) { iter_swap_f32_ptr_f32_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_i32_ptr_ref_i32_ptr_ref(__a: *mut i32, __b: *mut i32) {
        iter_swap_i32_ptr_i32_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_i32_ptr_ref_i32_ptr(__a: *mut i32, __b: *mut i32) { iter_swap_i32_ptr_i32_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_isize_ptr_ref_isize_ptr_ref(__a: *mut isize, __b: *mut isize) {
        iter_swap_isize_ptr_isize_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_isize_ptr_ref_isize_ptr(__a: *mut isize, __b: *mut isize) {
        iter_swap_isize_ptr_isize_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_i16_ptr_ref_i16_ptr_ref(__a: *mut i16, __b: *mut i16) {
        iter_swap_i16_ptr_i16_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_i16_ptr_ref_i16_ptr(__a: *mut i16, __b: *mut i16) { iter_swap_i16_ptr_i16_ptr(__a, __b); }

    #[inline]
    pub unsafe fn __Cr_iter_swap_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_137_36620(__a: *mut i8, __b: *mut i8) {
        iter_swap_i8_ptr_i8_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_i8_ptr_ref_i8_ptr(__a: *mut i8, __b: *mut i8) { iter_swap_i8_ptr_i8_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_f0cb(__a: __deque_iterator_31f5, __b: __deque_iterator_31f5) { iter_swap_7a96(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_094c(__a: __deque_iterator_31f5, __b: __deque_iterator_31f5) { iter_swap_7a96(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_d567(__a: __deque_iterator_933d, __b: __deque_iterator_933d) { iter_swap_7301(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_de26(__a: __deque_iterator_933d, __b: __deque_iterator_933d) { iter_swap_7301(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_8924(__a: __wrap_iter_0d59, __b: __wrap_iter_0d59) { iter_swap_69c0(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_c381(__a: __wrap_iter_ed40, __b: __wrap_iter_ed40) { iter_swap_65e0(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_fecd(__a: __wrap_iter_string_ptr, __b: __wrap_iter_string_ptr) { iter_swap_22dd(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_a4a1(__a: __wrap_iter_u8_ptr, __b: __wrap_iter_u8_ptr) { iter_swap_921f(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_4b3b(__a: __wrap_iter_u32_ptr, __b: __wrap_iter_u32_ptr) { iter_swap_36e2(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_7416(__a: __wrap_iter_CaseInfo_ptr, __b: __wrap_iter_CaseInfo_ptr) {
        iter_swap_8f26(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_58d8(__a: __wrap_iter_WasmExport_ptr, __b: __wrap_iter_WasmExport_ptr) {
        iter_swap_534f(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_70e7(
        __a: *mut pair_const_void_ptr_const_void_ptr,
        __b: *mut pair_const_void_ptr_const_void_ptr,
    ) {
        iter_swap_8bbc(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_5f2b(
        __a: *mut pair_const_void_ptr_const_void_ptr,
        __b: *mut pair_const_void_ptr_const_void_ptr,
    ) {
        iter_swap_8bbc(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_8d17(__a: *mut pair_i32_Node_ptr, __b: *mut pair_i32_Node_ptr) { iter_swap_2fb8(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_8fc0(__a: *mut pair_usize_u32, __b: *mut pair_usize_u32) { iter_swap_ddd0(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_67d4(__a: *mut pair_usize_u32, __b: *mut pair_usize_u32) { iter_swap_ddd0(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_1fee(__a: *mut pair_usize_usize, __b: *mut pair_usize_usize) { iter_swap_eac7(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_b5ea(__a: *mut pair_usize_usize, __b: *mut pair_usize_usize) { iter_swap_eac7(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_92e1(__a: *mut pair_usize_NormalPage_ptr, __b: *mut pair_usize_NormalPage_ptr) {
        iter_swap_fb6f(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_61cc(__a: *mut pair_usize_NormalPage_ptr, __b: *mut pair_usize_NormalPage_ptr) {
        iter_swap_fb6f(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_137_4bc80(
        __a: *mut string,
        __b: *mut string,
    ) {
        iter_swap_string_ptr_string_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_string_ptr_ref_string_ptr_string_ptr_ref_string_ptr_ref_137_bae8a(
        __a: *mut string,
        __b: *mut string,
    ) {
        iter_swap_string_ptr_string_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_8c2e(__a: *mut unique_ptr_WasmCode, __b: *mut unique_ptr_WasmCode) {
        iter_swap_3e40(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_87ce(__a: *mut unique_ptr_WasmCode, __b: *mut unique_ptr_WasmCode) {
        iter_swap_3e40(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_u8_ptr_ref_u8_ptr_ref(__a: *mut u8, __b: *mut u8) { iter_swap_u8_ptr_u8_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_u8_ptr_ref_u8_ptr(__a: *mut u8, __b: *mut u8) { iter_swap_u8_ptr_u8_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_u32_ptr_ref_u32_ptr_ref(__a: *mut u32, __b: *mut u32) {
        iter_swap_u32_ptr_u32_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_u32_ptr_ref_u32_ptr(__a: *mut u32, __b: *mut u32) { iter_swap_u32_ptr_u32_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_usize_ptr_ref_usize_ptr_ref(__a: *mut usize, __b: *mut usize) {
        iter_swap_usize_ptr_usize_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_usize_ptr_ref_usize_ptr(__a: *mut usize, __b: *mut usize) {
        iter_swap_usize_ptr_usize_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_u16_ptr_ref_u16_ptr_ref(__a: *mut u16, __b: *mut u16) {
        iter_swap_u16_ptr_u16_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_u16_ptr_ref_u16_ptr(__a: *mut u16, __b: *mut u16) { iter_swap_u16_ptr_u16_ptr(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_7cdd(__a: *mut SharedFunctionInfoAndCount, __b: *mut SharedFunctionInfoAndCount) {
        iter_swap_aba3(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_4952(__a: *mut SharedFunctionInfoAndCount, __b: *mut SharedFunctionInfoAndCount) {
        iter_swap_aba3(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_AtomicSlot_ref_AtomicSlot_ref(__a: AtomicSlot, __b: AtomicSlot) {
        iter_swap_AtomicSlot_AtomicSlot(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_AtomicSlot_ref_AtomicSlot(__a: AtomicSlot, __b: AtomicSlot) {
        iter_swap_AtomicSlot_AtomicSlot(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_39c3(__a: *mut BreakLocation, __b: *mut BreakLocation) { iter_swap_43df(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_beb5(__a: *mut BreakLocation, __b: *mut BreakLocation) { iter_swap_43df(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_31f1(
        __a: *mut BuiltinsSorter_BuiltinDensitySlot,
        __b: *mut BuiltinsSorter_BuiltinDensitySlot,
    ) {
        iter_swap_fece(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_fa40(
        __a: *mut BuiltinsSorter_BuiltinDensitySlot,
        __b: *mut BuiltinsSorter_BuiltinDensitySlot,
    ) {
        iter_swap_fece(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_5173(__a: *mut *mut Cluster, __b: *mut *mut Cluster) {
        iter_swap_Cluster_ptr_ptr_Cluster_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_35ed(__a: *mut *mut Cluster, __b: *mut *mut Cluster) {
        iter_swap_Cluster_ptr_ptr_Cluster_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_189f(__a: *mut CoverageBlock, __b: *mut CoverageBlock) { iter_swap_d990(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_8df5(__a: *mut CoverageBlock, __b: *mut CoverageBlock) { iter_swap_d990(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_3cde(__a: *mut FrameSummary, __b: *mut FrameSummary) {
        iter_swap_FrameSummary_ptr_fe9c(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_6b31(__a: *mut Handle_String_, __b: *mut Handle_String_) { iter_swap_3588(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_85d6(__a: *mut Handle_String_, __b: *mut Handle_String_) { iter_swap_3588(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_d92e(__a: *mut *mut NormalPage, __b: *mut *mut NormalPage) { iter_swap_f133(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_5d4b(__a: *mut *mut NormalPage, __b: *mut *mut NormalPage) { iter_swap_f133(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_14bb(__a: *mut NumberFormatSpan, __b: *mut NumberFormatSpan) { iter_swap_d1fe(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_c46e(__a: *mut NumberFormatSpan, __b: *mut NumberFormatSpan) { iter_swap_d1fe(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_806f(__a: *mut ObjectStats_ObjectData, __b: *mut ObjectStats_ObjectData) {
        iter_swap_ObjectData_ptr_ObjectData_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_c03a(__a: *mut ObjectStats_ObjectData, __b: *mut ObjectStats_ObjectData) {
        iter_swap_ObjectData_ptr_ObjectData_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_7fa0(__a: UnalignedSlot_f64, __b: UnalignedSlot_f64) { iter_swap_7f42(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_9e26(__a: UnalignedSlot_f64, __b: UnalignedSlot_f64) { iter_swap_7f42(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_91e4(__a: UnalignedSlot_f32, __b: UnalignedSlot_f32) { iter_swap_880f(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_9c20(__a: UnalignedSlot_f32, __b: UnalignedSlot_f32) { iter_swap_880f(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_2f70(__a: UnalignedSlot_i32, __b: UnalignedSlot_i32) { iter_swap_7d92(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_87d3(__a: UnalignedSlot_i32, __b: UnalignedSlot_i32) { iter_swap_7d92(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_2fa1(__a: UnalignedSlot_isize, __b: UnalignedSlot_isize) { iter_swap_b9b0(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_546d(__a: UnalignedSlot_isize, __b: UnalignedSlot_isize) { iter_swap_b9b0(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_a1d9(__a: UnalignedSlot_i16, __b: UnalignedSlot_i16) { iter_swap_e64c(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_c949(__a: UnalignedSlot_i16, __b: UnalignedSlot_i16) { iter_swap_e64c(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_b4aa(__a: UnalignedSlot_i8, __b: UnalignedSlot_i8) {
        iter_swap_UnalignedSlot_i8_e694(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_cacb(__a: UnalignedSlot_i8, __b: UnalignedSlot_i8) {
        iter_swap_UnalignedSlot_i8_e694(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_0d41(__a: UnalignedSlot_u8, __b: UnalignedSlot_u8) {
        iter_swap_UnalignedSlot_u8_1687(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_43ad(__a: UnalignedSlot_u8, __b: UnalignedSlot_u8) {
        iter_swap_UnalignedSlot_u8_1687(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_5bea(__a: UnalignedSlot_u32, __b: UnalignedSlot_u32) { iter_swap_eaa9(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_4d14(__a: UnalignedSlot_u32, __b: UnalignedSlot_u32) { iter_swap_eaa9(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_ea4c(__a: UnalignedSlot_usize, __b: UnalignedSlot_usize) { iter_swap_b3f1(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_e2d8(__a: UnalignedSlot_usize, __b: UnalignedSlot_usize) { iter_swap_b3f1(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_0ba2(__a: UnalignedSlot_u16, __b: UnalignedSlot_u16) { iter_swap_641d(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_b670(__a: UnalignedSlot_u16, __b: UnalignedSlot_u16) { iter_swap_641d(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_93f6(__a: *mut *mut Variable, __b: *mut *mut Variable) {
        iter_swap_Variable_ptr_ptr_d909(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_5ac0(__a: *mut *mut Variable, __b: *mut *mut Variable) {
        iter_swap_Variable_ptr_ptr_d909(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_4f23(__a: *mut *mut Instruction, __b: *mut *mut Instruction) { iter_swap_b540(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_5f7c(
        __a: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __b: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) {
        iter_swap_58e7(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_3137(__a: *mut *mut LiveRange, __b: *mut *mut LiveRange) { iter_swap_fab7(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_41ef(__a: *mut *mut LiveRange, __b: *mut *mut LiveRange) { iter_swap_fab7(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_d4fa(__a: *mut *mut MoveOperands, __b: *mut *mut MoveOperands) { iter_swap_c201(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_70b6(__a: *mut *mut MoveOperands, __b: *mut *mut MoveOperands) { iter_swap_c201(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_2c8c(__a: *mut *mut ObjectData, __b: *mut *mut ObjectData) { iter_swap_ec20(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_8052(__a: *mut *mut ObjectData, __b: *mut *mut ObjectData) { iter_swap_ec20(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_afd3(__a: *mut RpoNumber, __b: *mut RpoNumber) {
        iter_swap_RpoNumber_ptr_RpoNumber_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_241c(__a: *mut *mut TopLevelLiveRange, __b: *mut *mut TopLevelLiveRange) {
        iter_swap_007f(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_430d(__a: *mut *mut TopLevelLiveRange, __b: *mut *mut TopLevelLiveRange) {
        iter_swap_007f(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_4cc9(__a: *mut *mut Block, __b: *mut *mut Block) {
        iter_swap_Block_ptr_ptr_Block_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_OpIndex_ptr_ref_OpIndex_ptr_ref(__a: *mut OpIndex, __b: *mut OpIndex) {
        iter_swap_OpIndex_ptr_OpIndex_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_Snapshot_ptr_ref_3817(
        __a: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
        __b: *mut SnapshotTable_OpIndex_VariableData_Snapshot,
    ) {
        __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_41ae5(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_Snapshot_ptr_ref_bc04(
        __a: *mut SnapshotTable_Type_Snapshot,
        __b: *mut SnapshotTable_Type_Snapshot,
    ) {
        __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_c4b54(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_Snapshot_ptr_ref_21fb(
        __a: *mut SnapshotTable_ValueType_Snapshot,
        __b: *mut SnapshotTable_ValueType_Snapshot,
    ) {
        __Cr_iter_swap_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_23_c6e33(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_Case_ptr_ref_Case_ptr_ref(__a: *mut SwitchOp_Case, __b: *mut SwitchOp_Case) {
        iter_swap_Case_ptr_Case_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_69e2(__a: *mut *mut ControlNode, __b: *mut *mut ControlNode) { iter_swap_d64c(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_90ad(__a: *mut *mut ControlNode, __b: *mut *mut ControlNode) { iter_swap_d64c(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_ca6d(__a: *mut *mut Capture, __b: *mut *mut Capture) {
        iter_swap_Capture_ptr_ptr_Capture_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_ea59(__a: *mut *mut Capture, __b: *mut *mut Capture) {
        iter_swap_Capture_ptr_ptr_Capture_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_Tree_ptr_ptr_ref_f94d(__a: *mut *mut Tree, __b: *mut *mut Tree) {
        iter_swap_Tree_ptr_ptr_Tree_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_Slot_ptr_ref_Slot_ptr_ref(
        __a: *mut LiftoffStackSlots_Slot,
        __b: *mut LiftoffStackSlots_Slot,
    ) {
        iter_swap_Slot_ptr_Slot_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_Slot_ptr_ref_Slot_ptr(__a: *mut LiftoffStackSlots_Slot, __b: *mut LiftoffStackSlots_Slot) {
        iter_swap_Slot_ptr_Slot_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_53ee(__a: *mut *mut WasmCode, __b: *mut *mut WasmCode) {
        iter_swap_WasmCode_ptr_ptr_aecb(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_8247(__a: *mut *mut WasmCode, __b: *mut *mut WasmCode) {
        iter_swap_WasmCode_ptr_ptr_aecb(__a, __b);
    }

    // next
    #[inline]
    pub unsafe fn __Cr_next_Entry_ptr_Entry_ptr_Entry_ptr_143_e009e(
        p1: *mut FastIterateArray_Entry,
        __last: *mut FastIterateArray_Entry,
    ) -> *mut FastIterateArray_Entry {
        __last
    }

    #[inline]
    pub unsafe fn __Cr_next_const_i8_ptr_i8_ptr_i8_ptr_143_9e310(p1: *const i8, __last: *const i8) -> *const i8 {
        __last
    }

    #[inline]
    pub unsafe fn next_const_u16_ptr(p1: *const u16, __last: *const u16) -> *const u16 { __last }

    #[inline]
    pub unsafe fn next_f09c(
        p1: *mut *const TemplateHashMapEntry_d008,
        __last: *mut *const TemplateHashMapEntry_d008,
    ) -> *mut *const TemplateHashMapEntry_d008 {
        __last
    }

    #[inline]
    pub unsafe fn next_CompilationDependency_ptr_ptr(
        p1: *mut *const CompilationDependency,
        __last: *mut *const CompilationDependency,
    ) -> *mut *const CompilationDependency {
        __last
    }

    #[inline]
    pub unsafe fn next_BasePage_ptr_ptr(p1: *mut *mut BasePage, __last: *mut *mut BasePage) -> *mut *mut BasePage {
        __last
    }

    #[inline]
    pub unsafe fn next_f64_ptr(p1: *mut f64, __last: *mut f64) -> *mut f64 { __last }

    #[inline]
    pub unsafe fn next_f32_ptr(p1: *mut f32, __last: *mut f32) -> *mut f32 { __last }

    #[inline]
    pub unsafe fn next_i32_ptr(p1: *mut i32, __last: *mut i32) -> *mut i32 { __last }

    #[inline]
    pub unsafe fn next_isize_ptr(p1: *mut isize, __last: *mut isize) -> *mut isize { __last }

    #[inline]
    pub unsafe fn next_i16_ptr(p1: *mut i16, __last: *mut i16) -> *mut i16 { __last }

    #[inline]
    pub unsafe fn __Cr_next_i8_ptr_i8_ptr_i8_ptr_143_eff4a(p1: *mut i8, __last: *mut i8) -> *mut i8 { __last }

    #[inline]
    pub unsafe fn next_e809(p1: __deque_iterator_31f5, __last: __deque_iterator_31f5) -> __deque_iterator_31f5 {
        __last
    }

    #[inline]
    pub unsafe fn next_d982(p1: __deque_iterator_933d, __last: __deque_iterator_933d) -> __deque_iterator_933d {
        __last
    }

    #[inline]
    pub unsafe fn next_ed4f(p1: __wrap_iter_0d59, __last: __wrap_iter_0d59) -> __wrap_iter_0d59 { __last }

    #[inline]
    pub unsafe fn next_0cb4(p1: __wrap_iter_ed40, __last: __wrap_iter_ed40) -> __wrap_iter_ed40 { __last }

    #[inline]
    pub unsafe fn next___wrap_iter_string_ptr(
        p1: __wrap_iter_string_ptr,
        __last: __wrap_iter_string_ptr,
    ) -> __wrap_iter_string_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_u32_ptr(
        p1: __wrap_iter_u32_ptr,
        __last: __wrap_iter_u32_ptr,
    ) -> __wrap_iter_u32_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_CaseInfo_ptr(
        p1: __wrap_iter_CaseInfo_ptr,
        __last: __wrap_iter_CaseInfo_ptr,
    ) -> __wrap_iter_CaseInfo_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_WasmExport_ptr(
        p1: __wrap_iter_WasmExport_ptr,
        __last: __wrap_iter_WasmExport_ptr,
    ) -> __wrap_iter_WasmExport_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_1a0a(
        p1: *mut pair_const_void_ptr_const_void_ptr,
        __last: *mut pair_const_void_ptr_const_void_ptr,
    ) -> *mut pair_const_void_ptr_const_void_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_pair_i32_Node_ptr_ptr(
        p1: *mut pair_i32_Node_ptr,
        __last: *mut pair_i32_Node_ptr,
    ) -> *mut pair_i32_Node_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_4e0a(
        p1: *mut pair_span_const_u8_span_const_u8,
        __last: *mut pair_span_const_u8_span_const_u8,
    ) -> *mut pair_span_const_u8_span_const_u8 {
        __last
    }

    #[inline]
    pub unsafe fn next_07ab(
        p1: *mut pair_span_const_u8_f2cd,
        __last: *mut pair_span_const_u8_f2cd,
    ) -> *mut pair_span_const_u8_f2cd {
        __last
    }

    #[inline]
    pub unsafe fn next_pair_usize_u32_ptr(p1: *mut pair_usize_u32, __last: *mut pair_usize_u32) -> *mut pair_usize_u32 {
        __last
    }

    #[inline]
    pub unsafe fn next_pair_usize_usize_ptr(
        p1: *mut pair_usize_usize,
        __last: *mut pair_usize_usize,
    ) -> *mut pair_usize_usize {
        __last
    }

    #[inline]
    pub unsafe fn next_pair_usize_NormalPage_ptr_ptr(
        p1: *mut pair_usize_NormalPage_ptr,
        __last: *mut pair_usize_NormalPage_ptr,
    ) -> *mut pair_usize_NormalPage_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_4f7e(
        p1: *mut pair_Nestability_unique_ptr_Task,
        __last: *mut pair_Nestability_unique_ptr_Task,
    ) -> *mut pair_Nestability_unique_ptr_Task {
        __last
    }

    #[inline]
    pub unsafe fn __Cr_next_string_ptr_string_ptr_string_ptr_143_ee44e(
        p1: *mut string,
        __last: *mut string,
    ) -> *mut string {
        __last
    }

    #[inline]
    pub unsafe fn next_unique_ptr_Task_ptr(
        p1: *mut __Cr_unique_ptr_Task_abff1,
        __last: *mut __Cr_unique_ptr_Task_abff1,
    ) -> *mut __Cr_unique_ptr_Task_abff1 {
        __last
    }

    #[inline]
    pub unsafe fn next_unique_ptr_WasmCode_ptr(
        p1: *mut unique_ptr_WasmCode,
        __last: *mut unique_ptr_WasmCode,
    ) -> *mut unique_ptr_WasmCode {
        __last
    }

    #[inline]
    pub unsafe fn next_unique_ptr_Inspectable_ptr(
        p1: *mut unique_ptr_Inspectable,
        __last: *mut unique_ptr_Inspectable,
    ) -> *mut unique_ptr_Inspectable {
        __last
    }

    #[inline]
    pub unsafe fn next_u8_ptr(p1: *mut u8, __last: *mut u8) -> *mut u8 { __last }

    #[inline]
    pub unsafe fn next_u32_ptr(p1: *mut u32, __last: *mut u32) -> *mut u32 { __last }

    #[inline]
    pub unsafe fn next_usize_ptr(p1: *mut usize, __last: *mut usize) -> *mut usize { __last }

    #[inline]
    pub unsafe fn next_u16_ptr(p1: *mut u16, __last: *mut u16) -> *mut u16 { __last }

    #[inline]
    pub unsafe fn next_SharedFunctionInfoAndCount_ptr(
        p1: *mut SharedFunctionInfoAndCount,
        __last: *mut SharedFunctionInfoAndCount,
    ) -> *mut SharedFunctionInfoAndCount {
        __last
    }

    #[inline]
    pub unsafe fn next_AtomicSlot(p1: AtomicSlot, __last: AtomicSlot) -> AtomicSlot { __last }

    #[inline]
    pub unsafe fn next_BreakLocation_ptr(p1: *mut BreakLocation, __last: *mut BreakLocation) -> *mut BreakLocation {
        __last
    }

    #[inline]
    pub unsafe fn next_BuiltinDensitySlot_ptr(
        p1: *mut BuiltinsSorter_BuiltinDensitySlot,
        __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    ) -> *mut BuiltinsSorter_BuiltinDensitySlot {
        __last
    }

    #[inline]
    pub unsafe fn next_Cluster_ptr_ptr(p1: *mut *mut Cluster, __last: *mut *mut Cluster) -> *mut *mut Cluster { __last }

    #[inline]
    pub unsafe fn next_CoverageBlock_ptr(p1: *mut CoverageBlock, __last: *mut CoverageBlock) -> *mut CoverageBlock {
        __last
    }

    #[inline]
    pub unsafe fn next_Handle_String__ptr(p1: *mut Handle_String_, __last: *mut Handle_String_) -> *mut Handle_String_ {
        __last
    }

    #[inline]
    pub unsafe fn next_PooledVirtualMemory_ptr(
        p1: *mut MemoryPool_PooledVirtualMemory,
        __last: *mut MemoryPool_PooledVirtualMemory,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        __last
    }

    #[inline]
    pub unsafe fn next_NormalPage_ptr_ptr(
        p1: *mut *mut NormalPage,
        __last: *mut *mut NormalPage,
    ) -> *mut *mut NormalPage {
        __last
    }

    #[inline]
    pub unsafe fn next_NumberFormatSpan_ptr(
        p1: *mut NumberFormatSpan,
        __last: *mut NumberFormatSpan,
    ) -> *mut NumberFormatSpan {
        __last
    }

    #[inline]
    pub unsafe fn next_ObjectData_ptr(
        p1: *mut ObjectStats_ObjectData,
        __last: *mut ObjectStats_ObjectData,
    ) -> *mut ObjectStats_ObjectData {
        __last
    }

    #[inline]
    pub unsafe fn next_PooledPage_ptr(p1: *mut PooledPage, __last: *mut PooledPage) -> *mut PooledPage { __last }

    #[inline]
    pub unsafe fn next_UnalignedSlot_f64(p1: UnalignedSlot_f64, __last: UnalignedSlot_f64) -> UnalignedSlot_f64 {
        __last
    }

    #[inline]
    pub unsafe fn next_UnalignedSlot_f32(p1: UnalignedSlot_f32, __last: UnalignedSlot_f32) -> UnalignedSlot_f32 {
        __last
    }

    #[inline]
    pub unsafe fn next_UnalignedSlot_i32(p1: UnalignedSlot_i32, __last: UnalignedSlot_i32) -> UnalignedSlot_i32 {
        __last
    }

    #[inline]
    pub unsafe fn next_UnalignedSlot_isize(
        p1: UnalignedSlot_isize,
        __last: UnalignedSlot_isize,
    ) -> UnalignedSlot_isize {
        __last
    }

    #[inline]
    pub unsafe fn next_UnalignedSlot_i16(p1: UnalignedSlot_i16, __last: UnalignedSlot_i16) -> UnalignedSlot_i16 {
        __last
    }

    #[inline]
    pub unsafe fn next_UnalignedSlot_i8(p1: UnalignedSlot_i8, __last: UnalignedSlot_i8) -> UnalignedSlot_i8 { __last }

    #[inline]
    pub unsafe fn next_UnalignedSlot_u8(p1: UnalignedSlot_u8, __last: UnalignedSlot_u8) -> UnalignedSlot_u8 { __last }

    #[inline]
    pub unsafe fn next_UnalignedSlot_u32(p1: UnalignedSlot_u32, __last: UnalignedSlot_u32) -> UnalignedSlot_u32 {
        __last
    }

    #[inline]
    pub unsafe fn next_UnalignedSlot_usize(
        p1: UnalignedSlot_usize,
        __last: UnalignedSlot_usize,
    ) -> UnalignedSlot_usize {
        __last
    }

    #[inline]
    pub unsafe fn next_UnalignedSlot_u16(p1: UnalignedSlot_u16, __last: UnalignedSlot_u16) -> UnalignedSlot_u16 {
        __last
    }

    #[inline]
    pub unsafe fn next_Variable_ptr_ptr(p1: *mut *mut Variable, __last: *mut *mut Variable) -> *mut *mut Variable {
        __last
    }

    #[inline]
    pub unsafe fn next_Instruction_ptr_ptr(
        p1: *mut *mut Instruction,
        __last: *mut *mut Instruction,
    ) -> *mut *mut Instruction {
        __last
    }

    #[inline]
    pub unsafe fn next_ScheduleGraphNode_ptr_ptr(
        p1: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        __last
    }

    #[inline]
    pub unsafe fn next_LiveRange_ptr_ptr(p1: *mut *mut LiveRange, __last: *mut *mut LiveRange) -> *mut *mut LiveRange {
        __last
    }

    #[inline]
    pub unsafe fn next_MoveOperands_ptr_ptr(
        p1: *mut *mut MoveOperands,
        __last: *mut *mut MoveOperands,
    ) -> *mut *mut MoveOperands {
        __last
    }

    #[inline]
    pub unsafe fn next_ObjectData_ptr_ptr(
        p1: *mut *mut ObjectData,
        __last: *mut *mut ObjectData,
    ) -> *mut *mut ObjectData {
        __last
    }

    #[inline]
    pub unsafe fn next_TopLevelLiveRange_ptr_ptr(
        p1: *mut *mut TopLevelLiveRange,
        __last: *mut *mut TopLevelLiveRange,
    ) -> *mut *mut TopLevelLiveRange {
        __last
    }

    #[inline]
    pub unsafe fn next_Case_ptr(p1: *mut SwitchOp_Case, __last: *mut SwitchOp_Case) -> *mut SwitchOp_Case { __last }

    #[inline]
    pub unsafe fn next_ControlNode_ptr_ptr(
        p1: *mut *mut ControlNode,
        __last: *mut *mut ControlNode,
    ) -> *mut *mut ControlNode {
        __last
    }

    #[inline]
    pub unsafe fn next_Capture_ptr_ptr(p1: *mut *mut Capture, __last: *mut *mut Capture) -> *mut *mut Capture { __last }

    #[inline]
    pub unsafe fn next_Tree_ptr_ptr(p1: *mut *mut Tree, __last: *mut *mut Tree) -> *mut *mut Tree { __last }

    #[inline]
    pub unsafe fn next_CachedDebuggingCode_ptr(
        p1: *mut DebugInfoImpl_CachedDebuggingCode,
        __last: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> *mut DebugInfoImpl_CachedDebuggingCode {
        __last
    }

    #[inline]
    pub unsafe fn next_DeserializationUnit_ptr(
        p1: *mut DeserializationUnit,
        __last: *mut DeserializationUnit,
    ) -> *mut DeserializationUnit {
        __last
    }

    #[inline]
    pub unsafe fn next_Slot_ptr(
        p1: *mut LiftoffStackSlots_Slot,
        __last: *mut LiftoffStackSlots_Slot,
    ) -> *mut LiftoffStackSlots_Slot {
        __last
    }

    #[inline]
    pub unsafe fn next_UnpublishedWasmCode_ptr(
        p1: *mut UnpublishedWasmCode,
        __last: *mut UnpublishedWasmCode,
    ) -> *mut UnpublishedWasmCode {
        __last
    }

    #[inline]
    pub unsafe fn next_WasmCode_ptr_ptr(p1: *mut *mut WasmCode, __last: *mut *mut WasmCode) -> *mut *mut WasmCode {
        __last
    }

    #[inline]
    pub unsafe fn next_MemoryRange_ptr_ref(__it: *const MemoryRange, __n: isize) -> *const MemoryRange {
        next_const_MemoryRange_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_BuiltinLookupEntry_ptr_ref(
        __it: *const EmbeddedData_BuiltinLookupEntry,
        __n: isize,
    ) -> *const EmbeddedData_BuiltinLookupEntry {
        next_const_BuiltinLookupEntry_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next___wrap_iter_const_i32_ptr_ref(
        __it: __wrap_iter_const_i32_ptr,
        __n: isize,
    ) -> __wrap_iter_const_i32_ptr {
        next___wrap_iter_const_i32_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_f264(__it: __wrap_iter_56e2, __n: isize) -> __wrap_iter_56e2 { next_725b(__it, __n) }

    #[inline]
    pub unsafe fn next_38bf(
        __it: __wrap_iter_const_pair_i32_i32_ptr,
        __n: isize,
    ) -> __wrap_iter_const_pair_i32_i32_ptr {
        next_9e0f(__it, __n)
    }

    #[inline]
    pub unsafe fn next___wrap_iter_const_usize_ptr_ref(
        __it: __wrap_iter_const_usize_ptr,
        __n: isize,
    ) -> __wrap_iter_const_usize_ptr {
        next___wrap_iter_const_usize_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_0410(__it: __wrap_iter_0d59, __n: isize) -> __wrap_iter_0d59 { next_6b25(__it, __n) }

    #[inline]
    pub unsafe fn next_f4d1(__it: __wrap_iter_ed40, __n: isize) -> __wrap_iter_ed40 { next_100f(__it, __n) }

    #[inline]
    pub unsafe fn next___wrap_iter_CaseInfo_ptr_ref(
        __it: __wrap_iter_CaseInfo_ptr,
        __n: isize,
    ) -> __wrap_iter_CaseInfo_ptr {
        next___wrap_iter_CaseInfo_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_8114(__it: __wrap_iter_SpillSlotInfo_ptr, __n: isize) -> __wrap_iter_SpillSlotInfo_ptr {
        next___wrap_iter_SpillSlotInfo_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next___wrap_iter_WasmExport_ptr_ref(
        __it: __wrap_iter_WasmExport_ptr,
        __n: isize,
    ) -> __wrap_iter_WasmExport_ptr {
        next___wrap_iter_WasmExport_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_pair_i32_Node_ptr_ptr_ref(__it: *mut pair_i32_Node_ptr, __n: isize) -> *mut pair_i32_Node_ptr {
        next_pair_i32_Node_ptr_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_Instruction_ptr_ptr_ref(__it: *mut *mut Instruction, __n: isize) -> *mut *mut Instruction {
        next_Instruction_ptr_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_LiveRange_ptr_ptr_ref(__it: *mut *mut LiveRange, __n: isize) -> *mut *mut LiveRange {
        next_LiveRange_ptr_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_UseInterval_ptr_ref(__it: *mut UseInterval, __n: isize) -> *mut UseInterval {
        next_UseInterval_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_Block_ptr_ptr_ref(__it: *const *mut Block, __n: isize) -> *const *mut Block {
        next_const_Block_ptr_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_Case_ptr_ref(__it: *mut SwitchOp_Case, __n: isize) -> *mut SwitchOp_Case {
        next_Case_ptr_0(__it, __n)
    }

    #[inline]
    pub unsafe fn next_Tree_ptr_ptr_ref(__it: *mut *mut Tree, __n: isize) -> *mut *mut Tree {
        next_Tree_ptr_ptr_0(__it, __n)
    }

    // prev
    #[inline]
    pub unsafe fn prev___wrap_iter_CaseInfo_ptr_ref(
        __iter: __wrap_iter_CaseInfo_ptr,
        __n: isize,
    ) -> __wrap_iter_CaseInfo_ptr {
        prev___wrap_iter_CaseInfo_ptr_0(__iter, __n)
    }

    #[inline]
    pub unsafe fn prev___wrap_iter_WasmExport_ptr_ref(
        __iter: __wrap_iter_WasmExport_ptr,
        __n: isize,
    ) -> __wrap_iter_WasmExport_ptr {
        prev___wrap_iter_WasmExport_ptr_0(__iter, __n)
    }

    #[inline]
    pub unsafe fn prev_Instruction_ptr_ptr_ref(__iter: *mut *mut Instruction, __n: isize) -> *mut *mut Instruction {
        prev_Instruction_ptr_ptr_0(__iter, __n)
    }

    #[inline]
    pub unsafe fn prev_Case_ptr_ref(__iter: *mut SwitchOp_Case, __n: isize) -> *mut SwitchOp_Case {
        prev_Case_ptr_0(__iter, __n)
    }

    #[inline]
    pub unsafe fn prev_Tree_ptr_ptr_ref(__iter: *mut *mut Tree, __n: isize) -> *mut *mut Tree {
        prev_Tree_ptr_ptr_0(__iter, __n)
    }

    #[inline]
    pub unsafe fn __advance_to_const_i8_ptr(__first: *mut *const i8, __last: *const i8) { *__first = __last; }
}
