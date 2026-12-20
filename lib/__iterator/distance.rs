// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_profiler::{AllocationProfile_Sample, CpuProfileDeoptFrame};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, __wrap_iter_i8_ptr, __wrap_iter_string_ptr,
    __wrap_iter_usize_ptr,
};
use crate::lib::__ranges::iota_view::{iota_view_i32_i32___iterator, op_sub};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::regex::csub_match;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::src::base::threaded_list::ThreadedListBase_Variable_EmptyBase_Iterator_;
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{LiveRange, TopLevelLiveRange, UseInterval, UsePosition};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Object};
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_fc21, op_ne___hash_const_iterator_fc21_ref};
use crate::src::copies::lib::__iterator::move_iterator::{
    __Cr_move_iterator_NodeState_ptr_ptr_7b30a, __Cr_move_iterator_NodeState_ptr_ptr_835d9,
    __Cr_move_iterator_NodeState_ptr_ptr_ecaaf, __Cr_move_iterator_SnapshotData_ptr_ptr_22235,
    __Cr_move_iterator_SnapshotData_ptr_ptr_4a394, __Cr_move_iterator_SnapshotData_ptr_ptr_4d193,
    __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0, __Cr_move_iterator_SnapshotData_ptr_ptr_52377,
    __Cr_move_iterator_SnapshotData_ptr_ptr_54be6, __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd,
    __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff, __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26,
    __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8, __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47,
    __Cr_move_iterator_State_ptr_ptr_03b58, __Cr_move_iterator_State_ptr_ptr_7f617,
    __Cr_op_sub_State_ptr_ptr_State_ptr_ptr_move_iterator_State_ptr_ptr_ref_move_iterator_S_c2419,
    __Cr_op_sub_State_ptr_ptr_State_ptr_ptr_move_iterator_State_ptr_ptr_ref_move_iterator_S_ff6ac, move_iterator_02cd,
    move_iterator_048d, move_iterator_1808, move_iterator_1e01, move_iterator_232d, move_iterator_27bf,
    move_iterator_3753, move_iterator_3cf1, move_iterator_5685, move_iterator_5d9c, move_iterator_678b,
    move_iterator_7035, move_iterator_7501, move_iterator_8d64, move_iterator_9b04, move_iterator_9eee,
    move_iterator_BasicBlock_ptr_ptr_ptr, move_iterator_CachedDebuggingCode_ptr, move_iterator_CachedScript_ptr_ptr,
    move_iterator_CompressedEntry_ptr_ptr, move_iterator_DFSStackEntry_ptr_ptr,
    move_iterator_DeoptimizationExit_ptr_ptr_ptr, move_iterator_DeoptimizationLiteral_ptr_ptr,
    move_iterator_ExceptionHandler_ptr_ptr, move_iterator_Handle_TrustedObject_ptr_ptr,
    move_iterator_HandlerTableEntry_ptr_ptr, move_iterator_HeapEntry_ptr_ptr, move_iterator_HeapGraphEdge_ptr_ptr,
    move_iterator_IteratorsStates_ptr_ptr, move_iterator_LoopEffects_ptr_ptr_ptr, move_iterator_LoopStackEntry_ptr_ptr,
    move_iterator_Node_ptr_ptr, move_iterator_Node_ptr_ptr_ptr, move_iterator_OpIndex_ptr_ptr,
    move_iterator_RegisterInfo_ptr_ptr_ptr, move_iterator_RpoNumber_ptr_ptr, move_iterator_SampleInfo_ptr_ptr,
    move_iterator___state_i8_ptr_ptr, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr, move_iterator_b4a0, move_iterator_b878, move_iterator_b91f,
    move_iterator_c613, move_iterator_c940, move_iterator_dd43, move_iterator_f688, move_iterator_i32_ptr,
    move_iterator_i32_ptr_ptr, move_iterator_pair_Tagged_String__i32_ptr_ptr, move_iterator_pair_fn_void_ptr_ptr_ptr,
    move_iterator_pair_i32_V8StackTraceId_ptr_ptr, move_iterator_pair_usize_usize_ptr_ptr,
    move_iterator_unique_ptr_IdleTask_ptr_ptr, move_iterator_unique_ptr_Inspectable_ptr,
    move_iterator_unique_ptr_Task_ptr_ptr, move_iterator_usize_ptr_ptr, op_sub_0272, op_sub_1608, op_sub_1dee,
    op_sub_2443, op_sub_2870, op_sub_2b73, op_sub_2c9f, op_sub_3061, op_sub_3152, op_sub_31b4, op_sub_3222,
    op_sub_32a7, op_sub_3e28, op_sub_3fd7, op_sub_3ff8, op_sub_4346, op_sub_4559, op_sub_46a0, op_sub_4c89,
    op_sub_535f, op_sub_55ec, op_sub_563d, op_sub_585f, op_sub_5ac0, op_sub_5f30, op_sub_606c, op_sub_60a4,
    op_sub_6681, op_sub_66d7, op_sub_6b31, op_sub_7245, op_sub_7878, op_sub_8293, op_sub_8334, op_sub_8f7c,
    op_sub_93dd, op_sub_Node_ptr_ptr_Node_ptr_ptr, op_sub_Node_ptr_ptr_ptr_352a,
    op_sub_OpIndex_ptr_ptr_OpIndex_ptr_ptr, op_sub_a457, op_sub_a8f0, op_sub_abb1, op_sub_ad88, op_sub_ae10,
    op_sub_b6fb, op_sub_b868, op_sub_bca4, op_sub_bf43, op_sub_c126, op_sub_ca90, op_sub_cd8e, op_sub_cda6,
    op_sub_d12b, op_sub_d6c8, op_sub_da15, op_sub_dedd, op_sub_e134, op_sub_e1a2, op_sub_e227, op_sub_e729,
    op_sub_f050, op_sub_f1ad, op_sub_f1c2, op_sub_f22f, op_sub_f277, op_sub_f5bd, op_sub_feb4, op_sub_ff5c,
    op_sub_i32_ptr_i32_ptr, op_sub_i32_ptr_ptr_i32_ptr_ptr, op_sub_usize_ptr_ptr_usize_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_0d59, __wrap_iter_1158,
    __wrap_iter_545b, __wrap_iter_5547, __wrap_iter_56e2, __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_7cd1,
    __wrap_iter_90f4, __wrap_iter_93dc, __wrap_iter_9fa1, __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr,
    __wrap_iter_CaseInfo_ptr, __wrap_iter_SpillSlotInfo_ptr, __wrap_iter_Tagged_HeapObject_ptr,
    __wrap_iter_WasmCompilationUnit_ptr, __wrap_iter_WasmExport_ptr, __wrap_iter_bf30, __wrap_iter_const_Entry_ptr,
    __wrap_iter_const_SourcePositionTuple_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_pair_u32_u32_ptr, __wrap_iter_const_string_view_ptr, __wrap_iter_const_u8_ptr,
    __wrap_iter_const_usize_ptr, __wrap_iter_ed40, __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_i32_ptr,
    __wrap_iter_u8_ptr, op_sub_0e55, op_sub_2801, op_sub_3062, op_sub_381e, op_sub_6dc1, op_sub_78d2, op_sub_7f13,
    op_sub_98d6, op_sub_AddressRegion_ptr, op_sub_BasePage_ptr_ptr, op_sub_CaseInfo_ptr, op_sub_SpillSlotInfo_ptr,
    op_sub_Tagged_HeapObject_ptr, op_sub_WasmCompilationUnit_ptr, op_sub_WasmExport_ptr, op_sub_b512,
    op_sub_const_Entry_ptr, op_sub_const_SourcePositionTuple_ptr, op_sub_const_Value_ptr, op_sub_const_i32_ptr,
    op_sub_const_i8_ptr, op_sub_const_pair_i32_i32_ptr, op_sub_const_pair_u32_u32_ptr, op_sub_const_string_ptr,
    op_sub_const_string_view_ptr, op_sub_const_u16_ptr, op_sub_const_u8_ptr, op_sub_const_usize_ptr, op_sub_e343,
    op_sub_ea75, op_sub_f224, op_sub_f32_ptr, op_sub_f64_ptr, op_sub_fef2, op_sub_i32_ptr, op_sub_i8_ptr,
    op_sub_string_ptr, op_sub_u8_ptr, op_sub_usize_ptr,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_3e30, __tree_const_iterator_i32_50d3, op_ne___tree_const_iterator_3e30_ref,
    op_ne___tree_const_iterator_i32_50d3_ref,
};
use crate::src::copies::lib::__utility::pair::{pair_Tagged_String__i32, pair_i32_Node_ptr, pair_usize_const_i8_ptr};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::map::{__map_iterator_3409, op_ne___map_iterator_3409_ref};
use crate::src::flags::flags_impl::Flag;
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::heap::spaces::ConstPageIterator;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::regexp::regexp_ast::{Interval, Tree};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData_BuiltinLookupEntry;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerDescriptor_Field;

#[inline]
pub unsafe fn __distance_Iterator__0(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
) -> isize {
    __last.op_sub(__first)
}

#[inline]
pub unsafe fn __distance_i8_ptr_0(__first: *mut i8, __last: *mut i8) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_u16_ptr_0(__first: *mut u16, __last: *mut u16) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_const_FormatArgImpl_ptr_0(
    __first: *const FormatArgImpl,
    __last: *const FormatArgImpl,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_i8_ptr_0(__first: *const i8, __last: *const i8) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_const_u16_ptr_0_u16_ptr_u16_ptr_48_33c60(
    __first: *const u16,
    __last: *const u16,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_f64_ptr_0(__first: *const f64, __last: *const f64) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_f32_ptr_0(__first: *const f32, __last: *const f32) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_i32_ptr_0(__first: *const i32, __last: *const i32) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_csub_match_ptr_0(__first: *const csub_match, __last: *const csub_match) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_pair_i32_i32_ptr_0(__first: *const pair_i32_i32, __last: *const pair_i32_i32) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_c3f3(
    __first: *const pair_usize_const_i8_ptr,
    __last: *const pair_usize_const_i8_ptr,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_5d74(
    __first: *const pair_Tagged_String__i32,
    __last: *const pair_Tagged_String__i32,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_string_ptr_0(__first: *const string, __last: *const string) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_vector_u8_ptr_0(__first: *const vector_u8, __last: *const vector_u8) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_u8_ptr_0(__first: *const u8, __last: *const u8) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_u32_ptr_0(__first: *const u32, __last: *const u32) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_usize_ptr_0(__first: *const usize, __last: *const usize) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_const_u16_ptr_0_u16_ptr_u16_ptr_48_9c06f(
    __first: *const u16,
    __last: *const u16,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Sample_ptr_0(
    __first: *const AllocationProfile_Sample,
    __last: *const AllocationProfile_Sample,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_CpuProfileDeoptFrame_ptr_0(
    __first: *const CpuProfileDeoptFrame,
    __last: *const CpuProfileDeoptFrame,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_UseCounterFeature_ptr_0(
    __first: *const Isolate_UseCounterFeature,
    __last: *const Isolate_UseCounterFeature,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_MemoryRange_ptr_0(__first: *const MemoryRange, __last: *const MemoryRange) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_BuiltinLookupEntry_ptr_0(
    __first: *const EmbeddedData_BuiltinLookupEntry,
    __last: *const EmbeddedData_BuiltinLookupEntry,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_CaseInfo_ptr_0(__first: *const CaseInfo, __last: *const CaseInfo) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_MapRef_ptr_0(__first: *const MapRef, __last: *const MapRef) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_UseInterval_ptr_0(__first: *const UseInterval, __last: *const UseInterval) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_OpIndex_ptr_0(__first: *const OpIndex, __last: *const OpIndex) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_BasicBlock_ptr_ptr_0(
    __first: *const *const BasicBlock,
    __last: *const *const BasicBlock,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Interval_ptr_0(__first: *const Interval, __last: *const Interval) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_229e(
    __first: *const TrappingInstructionData,
    __last: *const TrappingInstructionData,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_ValueType_ptr_0(__first: *const ValueType, __last: *const ValueType) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_WasmCodeRange_ptr_0(
    __first: *const WasmCodeRange,
    __last: *const WasmCodeRange,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Field_ptr_0(
    __first: *const DeserializerDescriptor_Field,
    __last: *const DeserializerDescriptor_Field,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_f64_ptr_0(__first: *mut f64, __last: *mut f64) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_f32_ptr_0(__first: *mut f32, __last: *mut f32) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance___wrap_iter_i8_ptr_0(__first: __wrap_iter_i8_ptr, __last: __wrap_iter_i8_ptr) -> isize {
    op_sub_i8_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_i8_ptr_0(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
) -> isize {
    op_sub_const_i8_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_i32_ptr_0(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
) -> isize {
    op_sub_const_i32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_2750(__first: __wrap_iter_56e2, __last: __wrap_iter_56e2) -> isize {
    op_sub_f224(__last, __first)
}

#[inline]
pub unsafe fn __distance_2c10(
    __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
) -> isize {
    op_sub_const_pair_i32_i32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_595f(__first: __wrap_iter_6549, __last: __wrap_iter_6549) -> isize {
    op_sub_ea75(__last, __first)
}

#[inline]
pub unsafe fn __distance_c371(__first: __wrap_iter_bf30, __last: __wrap_iter_bf30) -> isize {
    op_sub_3062(__last, __first)
}

#[inline]
pub unsafe fn __distance_259b(__first: __wrap_iter_5547, __last: __wrap_iter_5547) -> isize {
    op_sub_fef2(__last, __first)
}

#[inline]
pub unsafe fn __distance_0f8d(__first: __wrap_iter_1158, __last: __wrap_iter_1158) -> isize {
    op_sub_7f13(__last, __first)
}

#[inline]
pub unsafe fn __distance_992e(__first: __wrap_iter_7cd1, __last: __wrap_iter_7cd1) -> isize {
    op_sub_e343(__last, __first)
}

#[inline]
pub unsafe fn __distance_0550(__first: __wrap_iter_90f4, __last: __wrap_iter_90f4) -> isize {
    op_sub_98d6(__last, __first)
}

#[inline]
pub unsafe fn __distance_8d96(__first: __wrap_iter_93dc, __last: __wrap_iter_93dc) -> isize {
    op_sub_2801(__last, __first)
}

#[inline]
pub unsafe fn __distance_48eb(__first: __wrap_iter_9fa1, __last: __wrap_iter_9fa1) -> isize {
    op_sub_0e55(__last, __first)
}

#[inline]
pub unsafe fn __distance_ef87(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
) -> isize {
    op_sub_const_pair_u32_u32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_string_ptr_0(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
) -> isize {
    op_sub_const_string_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_0fc4(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
) -> isize {
    op_sub_const_string_view_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_u8_ptr_0(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
) -> isize {
    op_sub_const_u8_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_usize_ptr_0(
    __first: __wrap_iter_const_usize_ptr,
    __last: __wrap_iter_const_usize_ptr,
) -> isize {
    op_sub_const_usize_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_u16_ptr_0(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> isize {
    op_sub_const_u16_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_f663(__first: __wrap_iter_769d, __last: __wrap_iter_769d) -> isize {
    op_sub_381e(__last, __first)
}

#[inline]
pub unsafe fn __distance_7d0b(
    __first: __wrap_iter_const_SourcePositionTuple_ptr,
    __last: __wrap_iter_const_SourcePositionTuple_ptr,
) -> isize {
    op_sub_const_SourcePositionTuple_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_Entry_ptr_0(
    __first: __wrap_iter_const_Entry_ptr,
    __last: __wrap_iter_const_Entry_ptr,
) -> isize {
    op_sub_const_Entry_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_Value_ptr_0(
    __first: __Cr___wrap_iter_const_Value_ptr_6149b,
    __last: __Cr___wrap_iter_const_Value_ptr_6149b,
) -> isize {
    op_sub_const_Value_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_BasePage_ptr_ptr_0(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
) -> isize {
    op_sub_BasePage_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_f64_ptr_0(__first: __wrap_iter_f64_ptr, __last: __wrap_iter_f64_ptr) -> isize {
    op_sub_f64_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_f32_ptr_0(__first: __wrap_iter_f32_ptr, __last: __wrap_iter_f32_ptr) -> isize {
    op_sub_f32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_i32_ptr_0(__first: __wrap_iter_i32_ptr, __last: __wrap_iter_i32_ptr) -> isize {
    op_sub_i32_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_28fa(__first: __wrap_iter_0d59, __last: __wrap_iter_0d59) -> isize {
    op_sub_6dc1(__last, __first)
}

#[inline]
pub unsafe fn __distance_7524(__first: __wrap_iter_ed40, __last: __wrap_iter_ed40) -> isize {
    op_sub_78d2(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_string_ptr_0(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
) -> isize {
    op_sub_string_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_a074(__first: __wrap_iter_545b, __last: __wrap_iter_545b) -> isize {
    op_sub_b512(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_u8_ptr_0(__first: __wrap_iter_u8_ptr, __last: __wrap_iter_u8_ptr) -> isize {
    op_sub_u8_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_usize_ptr_0(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
) -> isize {
    op_sub_usize_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_AddressRegion_ptr_0(
    __first: __wrap_iter_AddressRegion_ptr,
    __last: __wrap_iter_AddressRegion_ptr,
) -> isize {
    op_sub_AddressRegion_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_a5a6(
    __first: __wrap_iter_Tagged_HeapObject_ptr,
    __last: __wrap_iter_Tagged_HeapObject_ptr,
) -> isize {
    op_sub_Tagged_HeapObject_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_CaseInfo_ptr_0(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
) -> isize {
    op_sub_CaseInfo_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_SpillSlotInfo_ptr_0(
    __first: __wrap_iter_SpillSlotInfo_ptr,
    __last: __wrap_iter_SpillSlotInfo_ptr,
) -> isize {
    op_sub_SpillSlotInfo_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_938d(
    __first: __wrap_iter_WasmCompilationUnit_ptr,
    __last: __wrap_iter_WasmCompilationUnit_ptr,
) -> isize {
    op_sub_WasmCompilationUnit_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_WasmExport_ptr_0(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
) -> isize {
    op_sub_WasmExport_ptr(__last, __first)
}

#[inline]
pub unsafe fn __Cr___distance_move_iterator_State_ptr_ptr_0_move_iterator_State_ptr_ptr_move_iterator_State_c6a8f(
    __first: __Cr_move_iterator_State_ptr_ptr_03b58,
    __last: __Cr_move_iterator_State_ptr_ptr_03b58,
) -> isize {
    __Cr_op_sub_State_ptr_ptr_State_ptr_ptr_move_iterator_State_ptr_ptr_ref_move_iterator_S_c2419(
        &raw const __last,
        &raw const __first,
    )
}

#[inline]
pub unsafe fn __distance_move_iterator_i32_ptr_ptr_0(
    __first: move_iterator_i32_ptr_ptr,
    __last: move_iterator_i32_ptr_ptr,
) -> isize {
    op_sub_i32_ptr_ptr_i32_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_i32_ptr_0(
    __first: move_iterator_i32_ptr,
    __last: move_iterator_i32_ptr,
) -> isize {
    op_sub_i32_ptr_i32_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_7d6e(
    __first: move_iterator___state_i8_ptr_ptr,
    __last: move_iterator___state_i8_ptr_ptr,
) -> isize {
    op_sub_8293(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_2cf7(
    __first: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __last: move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> isize {
    op_sub_b6fb(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_f296(__first: move_iterator_1808, __last: move_iterator_1808) -> isize {
    op_sub_e134(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_30d0(
    __first: move_iterator___wrap_iter_PooledPage_ptr,
    __last: move_iterator___wrap_iter_PooledPage_ptr,
) -> isize {
    op_sub_f1c2(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_025d(__first: move_iterator_9eee, __last: move_iterator_9eee) -> isize {
    op_sub_32a7(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_6172(__first: move_iterator_02cd, __last: move_iterator_02cd) -> isize {
    op_sub_46a0(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_9e3e(__first: move_iterator_8d64, __last: move_iterator_8d64) -> isize {
    op_sub_f1ad(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_0fcd(
    __first: move_iterator_pair_i32_V8StackTraceId_ptr_ptr,
    __last: move_iterator_pair_i32_V8StackTraceId_ptr_ptr,
) -> isize {
    op_sub_f22f(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_c8ed(__first: move_iterator_678b, __last: move_iterator_678b) -> isize {
    op_sub_3152(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_4b19(
    __first: move_iterator_pair_usize_usize_ptr_ptr,
    __last: move_iterator_pair_usize_usize_ptr_ptr,
) -> isize {
    op_sub_535f(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_01fa(
    __first: move_iterator_pair_Tagged_String__i32_ptr_ptr,
    __last: move_iterator_pair_Tagged_String__i32_ptr_ptr,
) -> isize {
    op_sub_bca4(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_4d7e(__first: move_iterator_7035, __last: move_iterator_7035) -> isize {
    op_sub_585f(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_ea0c(
    __first: move_iterator_pair_fn_void_ptr_ptr_ptr,
    __last: move_iterator_pair_fn_void_ptr_ptr_ptr,
) -> isize {
    op_sub_ff5c(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_18fa(
    __first: move_iterator_unique_ptr_IdleTask_ptr_ptr,
    __last: move_iterator_unique_ptr_IdleTask_ptr_ptr,
) -> isize {
    op_sub_8334(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_3b29(
    __first: move_iterator_unique_ptr_Task_ptr_ptr,
    __last: move_iterator_unique_ptr_Task_ptr_ptr,
) -> isize {
    op_sub_5ac0(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_db19(__first: move_iterator_b878, __last: move_iterator_b878) -> isize {
    op_sub_f5bd(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_0b0d(__first: move_iterator_3753, __last: move_iterator_3753) -> isize {
    op_sub_563d(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_4b98(__first: move_iterator_dd43, __last: move_iterator_dd43) -> isize {
    op_sub_93dd(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_7efa(
    __first: move_iterator_unique_ptr_Inspectable_ptr,
    __last: move_iterator_unique_ptr_Inspectable_ptr,
) -> isize {
    op_sub_3ff8(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_be5b(__first: move_iterator_5d9c, __last: move_iterator_5d9c) -> isize {
    op_sub_f277(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_usize_ptr_ptr_0(
    __first: move_iterator_usize_ptr_ptr,
    __last: move_iterator_usize_ptr_ptr,
) -> isize {
    op_sub_usize_ptr_ptr_usize_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Node_ptr_ptr_0(
    __first: move_iterator_Node_ptr_ptr,
    __last: move_iterator_Node_ptr_ptr,
) -> isize {
    op_sub_Node_ptr_ptr_Node_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_1df9(
    __first: move_iterator_SampleInfo_ptr_ptr,
    __last: move_iterator_SampleInfo_ptr_ptr,
) -> isize {
    op_sub_6b31(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_7f45(
    __first: move_iterator_DeoptimizationLiteral_ptr_ptr,
    __last: move_iterator_DeoptimizationLiteral_ptr_ptr,
) -> isize {
    op_sub_dedd(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_8d92(__first: move_iterator_c940, __last: move_iterator_c940) -> isize {
    op_sub_abb1(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_dec8(
    __first: move_iterator_Handle_TrustedObject_ptr_ptr,
    __last: move_iterator_Handle_TrustedObject_ptr_ptr,
) -> isize {
    op_sub_55ec(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_751c(
    __first: move_iterator_HeapEntry_ptr_ptr,
    __last: move_iterator_HeapEntry_ptr_ptr,
) -> isize {
    op_sub_c126(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_094e(
    __first: move_iterator_HeapGraphEdge_ptr_ptr,
    __last: move_iterator_HeapGraphEdge_ptr_ptr,
) -> isize {
    op_sub_ad88(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_8e1c(
    __first: move_iterator_CompressedEntry_ptr_ptr,
    __last: move_iterator_CompressedEntry_ptr_ptr,
) -> isize {
    op_sub_b868(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_ef71(__first: move_iterator_5685, __last: move_iterator_5685) -> isize {
    op_sub_bf43(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_90e5(
    __first: move_iterator_BasicBlock_ptr_ptr_ptr,
    __last: move_iterator_BasicBlock_ptr_ptr_ptr,
) -> isize {
    op_sub_f050(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_e185(
    __first: move_iterator_LoopStackEntry_ptr_ptr,
    __last: move_iterator_LoopStackEntry_ptr_ptr,
) -> isize {
    op_sub_3061(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_d3b0(
    __first: move_iterator_ExceptionHandler_ptr_ptr,
    __last: move_iterator_ExceptionHandler_ptr_ptr,
) -> isize {
    op_sub_d12b(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_623e(
    __first: move_iterator_IteratorsStates_ptr_ptr,
    __last: move_iterator_IteratorsStates_ptr_ptr,
) -> isize {
    op_sub_3fd7(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_b6a4(
    __first: move_iterator_DFSStackEntry_ptr_ptr,
    __last: move_iterator_DFSStackEntry_ptr_ptr,
) -> isize {
    op_sub_4559(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_8022(
    __first: move_iterator_DeoptimizationExit_ptr_ptr_ptr,
    __last: move_iterator_DeoptimizationExit_ptr_ptr_ptr,
) -> isize {
    op_sub_8f7c(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_0920(
    __first: __Cr_move_iterator_NodeState_ptr_ptr_835d9,
    __last: __Cr_move_iterator_NodeState_ptr_ptr_835d9,
) -> isize {
    op_sub_1608(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_da6e(
    __first: __Cr_move_iterator_NodeState_ptr_ptr_ecaaf,
    __last: __Cr_move_iterator_NodeState_ptr_ptr_ecaaf,
) -> isize {
    op_sub_31b4(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Node_ptr_ptr_ptr_0(
    __first: move_iterator_Node_ptr_ptr_ptr,
    __last: move_iterator_Node_ptr_ptr_ptr,
) -> isize {
    op_sub_Node_ptr_ptr_ptr_352a(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_73bb(
    __first: __Cr_move_iterator_NodeState_ptr_ptr_7b30a,
    __last: __Cr_move_iterator_NodeState_ptr_ptr_7b30a,
) -> isize {
    op_sub_3e28(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_998b(
    __first: move_iterator_RpoNumber_ptr_ptr,
    __last: move_iterator_RpoNumber_ptr_ptr,
) -> isize {
    op_sub_1dee(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_OpIndex_ptr_ptr_0(
    __first: move_iterator_OpIndex_ptr_ptr,
    __last: move_iterator_OpIndex_ptr_ptr,
) -> isize {
    op_sub_OpIndex_ptr_ptr_OpIndex_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_74d6(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_52377,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_52377,
) -> isize {
    op_sub_60a4(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_d460(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26,
) -> isize {
    op_sub_ca90(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_5708(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_22235,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_22235,
) -> isize {
    op_sub_6681(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_8170(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_4d193,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_4d193,
) -> isize {
    op_sub_a8f0(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_c8d3(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_54be6,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_54be6,
) -> isize {
    op_sub_4c89(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_62e6(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_4a394,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_4a394,
) -> isize {
    op_sub_7245(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_7a64(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8,
) -> isize {
    op_sub_cd8e(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_1caa(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47,
) -> isize {
    op_sub_7878(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_f6f2(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd,
) -> isize {
    op_sub_e729(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_f1d7(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff,
) -> isize {
    op_sub_a457(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_3606(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0,
) -> isize {
    op_sub_2c9f(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_a112(__first: move_iterator_7501, __last: move_iterator_7501) -> isize {
    op_sub_e1a2(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_40c8(__first: move_iterator_b4a0, __last: move_iterator_b4a0) -> isize {
    op_sub_feb4(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_58e2(__first: move_iterator_3cf1, __last: move_iterator_3cf1) -> isize {
    op_sub_4346(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_d00a(__first: move_iterator_048d, __last: move_iterator_048d) -> isize {
    op_sub_606c(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_491d(__first: move_iterator_27bf, __last: move_iterator_27bf) -> isize {
    op_sub_3222(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_c2ce(__first: move_iterator_232d, __last: move_iterator_232d) -> isize {
    op_sub_2443(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_db5a(__first: move_iterator_c613, __last: move_iterator_c613) -> isize {
    op_sub_0272(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_bb5a(__first: move_iterator_9b04, __last: move_iterator_9b04) -> isize {
    op_sub_da15(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_8a6a(__first: move_iterator_1e01, __last: move_iterator_1e01) -> isize {
    op_sub_5f30(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_7680(__first: move_iterator_f688, __last: move_iterator_f688) -> isize {
    op_sub_d6c8(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_4597(__first: move_iterator_b91f, __last: move_iterator_b91f) -> isize {
    op_sub_66d7(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_8c44(
    __first: move_iterator_RegisterInfo_ptr_ptr_ptr,
    __last: move_iterator_RegisterInfo_ptr_ptr_ptr,
) -> isize {
    op_sub_cda6(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_0251(
    __first: move_iterator_LoopEffects_ptr_ptr_ptr,
    __last: move_iterator_LoopEffects_ptr_ptr_ptr,
) -> isize {
    op_sub_ae10(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_6fac(
    __first: move_iterator_HandlerTableEntry_ptr_ptr,
    __last: move_iterator_HandlerTableEntry_ptr_ptr,
) -> isize {
    op_sub_2870(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_d7a6(
    __first: move_iterator_CachedDebuggingCode_ptr,
    __last: move_iterator_CachedDebuggingCode_ptr,
) -> isize {
    op_sub_2b73(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __Cr___distance_move_iterator_State_ptr_ptr_0_move_iterator_State_ptr_ptr_move_iterator_State_cd1e4(
    __first: __Cr_move_iterator_State_ptr_ptr_7f617,
    __last: __Cr_move_iterator_State_ptr_ptr_7f617,
) -> isize {
    __Cr_op_sub_State_ptr_ptr_State_ptr_ptr_move_iterator_State_ptr_ptr_ref_move_iterator_S_ff6ac(
        &raw const __last,
        &raw const __first,
    )
}

#[inline]
pub unsafe fn __distance_0688(
    __first: move_iterator_CachedScript_ptr_ptr,
    __last: move_iterator_CachedScript_ptr_ptr,
) -> isize {
    op_sub_e227(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_pair_i32_Node_ptr_ptr_0(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_u8_ptr_0(__first: *mut u8, __last: *mut u8) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_u32_ptr_0(__first: *mut u32, __last: *mut u32) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_usize_ptr_0(__first: *mut usize, __last: *mut usize) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_CpuProfileDeoptFrame_ptr_0(
    __first: *mut CpuProfileDeoptFrame,
    __last: *mut CpuProfileDeoptFrame,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_Flag_ptr_0(__first: *mut Flag, __last: *mut Flag) -> isize { rt::ptr_diff(__last, __first) }

#[inline]
pub unsafe fn __distance_const_ReadOnlyPage_ptr_ptr_0(
    __first: *const *mut ReadOnlyPage,
    __last: *const *mut ReadOnlyPage,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_Instruction_ptr_ptr_0(__first: *mut *mut Instruction, __last: *mut *mut Instruction) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_ScheduleGraphNode_ptr_ptr_0(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_LiveRange_ptr_ptr_0(__first: *mut *mut LiveRange, __last: *mut *mut LiveRange) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_ObjectData_ptr_ptr_0(__first: *mut *mut ObjectData, __last: *mut *mut ObjectData) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_TopLevelLiveRange_ptr_ptr_0(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_UseInterval_ptr_0(__first: *mut UseInterval, __last: *mut UseInterval) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_UsePosition_ptr_ptr_0(__first: *mut *mut UsePosition, __last: *mut *mut UsePosition) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_UsePosition_ptr_ptr_0(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Block_ptr_ptr_0(__first: *const *mut Block, __last: *const *mut Block) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_Case_ptr_0(__first: *mut SwitchOp_Case, __last: *mut SwitchOp_Case) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_V_Object_ptr_0(__first: *mut V_Object, __last: *mut V_Object) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_BasicBlock_ptr_ptr_0(__first: *mut *mut BasicBlock, __last: *mut *mut BasicBlock) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_Tree_ptr_ptr_0(__first: *mut *mut Tree, __last: *mut *mut Tree) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_LiftoffVarState_ptr_0(__first: *mut LiftoffVarState, __last: *mut LiftoffVarState) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_WasmCode_ptr_ptr_0(__first: *mut *mut WasmCode, __last: *mut *mut WasmCode) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_52ad(mut __first: __hash_const_iterator_fc21, __last: __hash_const_iterator_fc21) -> isize {
    let mut r: isize = 0;
    while op_ne___hash_const_iterator_fc21_ref(__first, __last) {
        r = r.wrapping_add(1);
        __hash_const_iterator_fc21::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_6bb9(mut __first: __map_iterator_3409, __last: __map_iterator_3409) -> isize {
    let mut r: isize = 0;
    while op_ne___map_iterator_3409_ref(__first, __last) {
        r = r.wrapping_add(1);
        __map_iterator_3409::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_e45d(
    mut __first: __tree_const_iterator_i32_50d3,
    __last: __tree_const_iterator_i32_50d3,
) -> isize {
    let mut r: isize = 0;
    while op_ne___tree_const_iterator_i32_50d3_ref(__first, __last) {
        r = r.wrapping_add(1);
        __tree_const_iterator_i32_50d3::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_eb32(mut __first: __tree_const_iterator_3e30, __last: __tree_const_iterator_3e30) -> isize {
    let mut r: isize = 0;
    while op_ne___tree_const_iterator_3e30_ref(__first, __last) {
        r = r.wrapping_add(1);
        __tree_const_iterator_3e30::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_Iterator__Iterator_(
    mut __first: ThreadedListBase_Variable_EmptyBase_Iterator_,
    __last: ThreadedListBase_Variable_EmptyBase_Iterator_,
) -> isize {
    let mut r: isize = 0;
    while !__first.op_eq(__last) {
        r = r.wrapping_add(1);
        ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_b4e7(mut __first: ConstPageIterator, __last: ConstPageIterator) -> isize {
    let mut r: isize = 0;
    while __first.op_ne(__last) {
        r = r.wrapping_add(1);
        ConstPageIterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __Cr_distance_Iterator__Iterator__Iterator__73_2cc99(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
) -> isize {
    __distance_Iterator__0(__first, __last)
}

#[inline]
pub unsafe fn distance_i8_ptr(__first: *mut i8, __last: *mut i8) -> isize { __distance_i8_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance_u16_ptr(__first: *mut u16, __last: *mut u16) -> isize { __distance_u16_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance_const_FormatArgImpl_ptr(__first: *const FormatArgImpl, __last: *const FormatArgImpl) -> isize {
    __distance_const_FormatArgImpl_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_i8_ptr(__first: *const i8, __last: *const i8) -> isize {
    __distance_const_i8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_const_u16_ptr_u16_ptr_u16_ptr_73_250fa(__first: *const u16, __last: *const u16) -> isize {
    __Cr___distance_const_u16_ptr_0_u16_ptr_u16_ptr_48_33c60(__first, __last)
}

#[inline]
pub unsafe fn distance_const_f64_ptr(__first: *const f64, __last: *const f64) -> isize {
    __distance_const_f64_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_f32_ptr(__first: *const f32, __last: *const f32) -> isize {
    __distance_const_f32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_i32_ptr(__first: *const i32, __last: *const i32) -> isize {
    __distance_const_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_csub_match_ptr(__first: *const csub_match, __last: *const csub_match) -> isize {
    __distance_const_csub_match_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_pair_i32_i32_ptr(__first: *const pair_i32_i32, __last: *const pair_i32_i32) -> isize {
    __distance_const_pair_i32_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_5e02(__first: *const pair_usize_const_i8_ptr, __last: *const pair_usize_const_i8_ptr) -> isize {
    __distance_c3f3(__first, __last)
}

#[inline]
pub unsafe fn distance_75ef(__first: *const pair_Tagged_String__i32, __last: *const pair_Tagged_String__i32) -> isize {
    __distance_5d74(__first, __last)
}

#[inline]
pub unsafe fn distance_const_string_ptr(__first: *const string, __last: *const string) -> isize {
    __distance_const_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_vector_u8_ptr(__first: *const vector_u8, __last: *const vector_u8) -> isize {
    __distance_const_vector_u8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_u8_ptr(__first: *const u8, __last: *const u8) -> isize {
    __distance_const_u8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_u32_ptr(__first: *const u32, __last: *const u32) -> isize {
    __distance_const_u32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_usize_ptr(__first: *const usize, __last: *const usize) -> isize {
    __distance_const_usize_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_const_u16_ptr_u16_ptr_u16_ptr_73_9f463(__first: *const u16, __last: *const u16) -> isize {
    __Cr___distance_const_u16_ptr_0_u16_ptr_u16_ptr_48_9c06f(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Sample_ptr(
    __first: *const AllocationProfile_Sample,
    __last: *const AllocationProfile_Sample,
) -> isize {
    __distance_const_Sample_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_CpuProfileDeoptFrame_ptr(
    __first: *const CpuProfileDeoptFrame,
    __last: *const CpuProfileDeoptFrame,
) -> isize {
    __distance_const_CpuProfileDeoptFrame_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_UseCounterFeature_ptr(
    __first: *const Isolate_UseCounterFeature,
    __last: *const Isolate_UseCounterFeature,
) -> isize {
    __distance_const_UseCounterFeature_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_MemoryRange_ptr(__first: *const MemoryRange, __last: *const MemoryRange) -> isize {
    __distance_const_MemoryRange_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BuiltinLookupEntry_ptr(
    __first: *const EmbeddedData_BuiltinLookupEntry,
    __last: *const EmbeddedData_BuiltinLookupEntry,
) -> isize {
    __distance_const_BuiltinLookupEntry_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_CaseInfo_ptr(__first: *const CaseInfo, __last: *const CaseInfo) -> isize {
    __distance_const_CaseInfo_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_MapRef_ptr(__first: *const MapRef, __last: *const MapRef) -> isize {
    __distance_const_MapRef_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_UseInterval_ptr(__first: *const UseInterval, __last: *const UseInterval) -> isize {
    __distance_const_UseInterval_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_OpIndex_ptr(__first: *const OpIndex, __last: *const OpIndex) -> isize {
    __distance_const_OpIndex_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_BasicBlock_ptr_ptr(
    __first: *const *const BasicBlock,
    __last: *const *const BasicBlock,
) -> isize {
    __distance_const_BasicBlock_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Interval_ptr(__first: *const Interval, __last: *const Interval) -> isize {
    __distance_const_Interval_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_303c(__first: *const TrappingInstructionData, __last: *const TrappingInstructionData) -> isize {
    __distance_229e(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ValueType_ptr(__first: *const ValueType, __last: *const ValueType) -> isize {
    __distance_const_ValueType_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_WasmCodeRange_ptr(__first: *const WasmCodeRange, __last: *const WasmCodeRange) -> isize {
    __distance_const_WasmCodeRange_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Field_ptr(
    __first: *const DeserializerDescriptor_Field,
    __last: *const DeserializerDescriptor_Field,
) -> isize {
    __distance_const_Field_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_f64_ptr(__first: *mut f64, __last: *mut f64) -> isize { __distance_f64_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance_f32_ptr(__first: *mut f32, __last: *mut f32) -> isize { __distance_f32_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance_5b94(__first: __hash_const_iterator_fc21, __last: __hash_const_iterator_fc21) -> isize {
    __distance_52ad(__first, __last)
}

#[inline]
pub unsafe fn distance_d94c(__first: __map_iterator_3409, __last: __map_iterator_3409) -> isize {
    __distance_6bb9(__first, __last)
}

#[inline]
pub unsafe fn distance_81dd(__first: __tree_const_iterator_i32_50d3, __last: __tree_const_iterator_i32_50d3) -> isize {
    __distance_e45d(__first, __last)
}

#[inline]
pub unsafe fn distance_6984(__first: __tree_const_iterator_3e30, __last: __tree_const_iterator_3e30) -> isize {
    __distance_eb32(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_i8_ptr(__first: __wrap_iter_i8_ptr, __last: __wrap_iter_i8_ptr) -> isize {
    __distance___wrap_iter_i8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_i8_ptr(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
) -> isize {
    __distance___wrap_iter_const_i8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_i32_ptr(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
) -> isize {
    __distance___wrap_iter_const_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_8587(__first: __wrap_iter_56e2, __last: __wrap_iter_56e2) -> isize {
    __distance_2750(__first, __last)
}

#[inline]
pub unsafe fn distance_8b32(
    __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
) -> isize {
    __distance_2c10(__first, __last)
}

#[inline]
pub unsafe fn distance_0652(__first: __wrap_iter_6549, __last: __wrap_iter_6549) -> isize {
    __distance_595f(__first, __last)
}

#[inline]
pub unsafe fn distance_28f5(__first: __wrap_iter_bf30, __last: __wrap_iter_bf30) -> isize {
    __distance_c371(__first, __last)
}

#[inline]
pub unsafe fn distance_643d(__first: __wrap_iter_5547, __last: __wrap_iter_5547) -> isize {
    __distance_259b(__first, __last)
}

#[inline]
pub unsafe fn distance_5904(__first: __wrap_iter_1158, __last: __wrap_iter_1158) -> isize {
    __distance_0f8d(__first, __last)
}

#[inline]
pub unsafe fn distance_6aaa(__first: __wrap_iter_7cd1, __last: __wrap_iter_7cd1) -> isize {
    __distance_992e(__first, __last)
}

#[inline]
pub unsafe fn distance_829c(__first: __wrap_iter_90f4, __last: __wrap_iter_90f4) -> isize {
    __distance_0550(__first, __last)
}

#[inline]
pub unsafe fn distance_b26c(__first: __wrap_iter_93dc, __last: __wrap_iter_93dc) -> isize {
    __distance_8d96(__first, __last)
}

#[inline]
pub unsafe fn distance_49f9(__first: __wrap_iter_9fa1, __last: __wrap_iter_9fa1) -> isize {
    __distance_48eb(__first, __last)
}

#[inline]
pub unsafe fn distance_6e77(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
) -> isize {
    __distance_ef87(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_string_ptr(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
) -> isize {
    __distance___wrap_iter_const_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_2b60(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
) -> isize {
    __distance_0fc4(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_u8_ptr(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
) -> isize {
    __distance___wrap_iter_const_u8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_usize_ptr(
    __first: __wrap_iter_const_usize_ptr,
    __last: __wrap_iter_const_usize_ptr,
) -> isize {
    __distance___wrap_iter_const_usize_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_u16_ptr(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> isize {
    __distance___wrap_iter_const_u16_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_7e90(__first: __wrap_iter_769d, __last: __wrap_iter_769d) -> isize {
    __distance_f663(__first, __last)
}

#[inline]
pub unsafe fn distance_4108(
    __first: __wrap_iter_const_SourcePositionTuple_ptr,
    __last: __wrap_iter_const_SourcePositionTuple_ptr,
) -> isize {
    __distance_7d0b(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_Entry_ptr(
    __first: __wrap_iter_const_Entry_ptr,
    __last: __wrap_iter_const_Entry_ptr,
) -> isize {
    __distance___wrap_iter_const_Entry_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_Value_ptr(
    __first: __Cr___wrap_iter_const_Value_ptr_6149b,
    __last: __Cr___wrap_iter_const_Value_ptr_6149b,
) -> isize {
    __distance___wrap_iter_const_Value_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_BasePage_ptr_ptr(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
) -> isize {
    __distance___wrap_iter_BasePage_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_f64_ptr(__first: __wrap_iter_f64_ptr, __last: __wrap_iter_f64_ptr) -> isize {
    __distance___wrap_iter_f64_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_f32_ptr(__first: __wrap_iter_f32_ptr, __last: __wrap_iter_f32_ptr) -> isize {
    __distance___wrap_iter_f32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_i32_ptr(__first: __wrap_iter_i32_ptr, __last: __wrap_iter_i32_ptr) -> isize {
    __distance___wrap_iter_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_630a(__first: __wrap_iter_0d59, __last: __wrap_iter_0d59) -> isize {
    __distance_28fa(__first, __last)
}

#[inline]
pub unsafe fn distance_8c90(__first: __wrap_iter_ed40, __last: __wrap_iter_ed40) -> isize {
    __distance_7524(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_string_ptr(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
) -> isize {
    __distance___wrap_iter_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_24af(__first: __wrap_iter_545b, __last: __wrap_iter_545b) -> isize {
    __distance_a074(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_u8_ptr(__first: __wrap_iter_u8_ptr, __last: __wrap_iter_u8_ptr) -> isize {
    __distance___wrap_iter_u8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_usize_ptr(__first: __wrap_iter_usize_ptr, __last: __wrap_iter_usize_ptr) -> isize {
    __distance___wrap_iter_usize_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_AddressRegion_ptr(
    __first: __wrap_iter_AddressRegion_ptr,
    __last: __wrap_iter_AddressRegion_ptr,
) -> isize {
    __distance___wrap_iter_AddressRegion_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_5f98(
    __first: __wrap_iter_Tagged_HeapObject_ptr,
    __last: __wrap_iter_Tagged_HeapObject_ptr,
) -> isize {
    __distance_a5a6(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_CaseInfo_ptr(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
) -> isize {
    __distance___wrap_iter_CaseInfo_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_SpillSlotInfo_ptr(
    __first: __wrap_iter_SpillSlotInfo_ptr,
    __last: __wrap_iter_SpillSlotInfo_ptr,
) -> isize {
    __distance___wrap_iter_SpillSlotInfo_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_5880(
    __first: __wrap_iter_WasmCompilationUnit_ptr,
    __last: __wrap_iter_WasmCompilationUnit_ptr,
) -> isize {
    __distance_938d(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_WasmExport_ptr(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
) -> isize {
    __distance___wrap_iter_WasmExport_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_move_iterator_State_ptr_ptr_move_iterator_State_ptr_ptr_move_iterator_State_1fc25(
    __first: __Cr_move_iterator_State_ptr_ptr_03b58,
    __last: __Cr_move_iterator_State_ptr_ptr_03b58,
) -> isize {
    __Cr___distance_move_iterator_State_ptr_ptr_0_move_iterator_State_ptr_ptr_move_iterator_State_c6a8f(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_i32_ptr_ptr(
    __first: move_iterator_i32_ptr_ptr,
    __last: move_iterator_i32_ptr_ptr,
) -> isize {
    __distance_move_iterator_i32_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_i32_ptr(__first: move_iterator_i32_ptr, __last: move_iterator_i32_ptr) -> isize {
    __distance_move_iterator_i32_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator___state_i8_ptr_ptr(
    __first: move_iterator___state_i8_ptr_ptr,
    __last: move_iterator___state_i8_ptr_ptr,
) -> isize {
    __distance_7d6e(__first, __last)
}

#[inline]
pub unsafe fn distance_c55f(
    __first: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __last: move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> isize {
    __distance_2cf7(__first, __last)
}

#[inline]
pub unsafe fn distance_ae38(__first: move_iterator_1808, __last: move_iterator_1808) -> isize {
    __distance_f296(__first, __last)
}

#[inline]
pub unsafe fn distance_9298(
    __first: move_iterator___wrap_iter_PooledPage_ptr,
    __last: move_iterator___wrap_iter_PooledPage_ptr,
) -> isize {
    __distance_30d0(__first, __last)
}

#[inline]
pub unsafe fn distance_fc3d(__first: move_iterator_9eee, __last: move_iterator_9eee) -> isize {
    __distance_025d(__first, __last)
}

#[inline]
pub unsafe fn distance_ced8(__first: move_iterator_02cd, __last: move_iterator_02cd) -> isize {
    __distance_6172(__first, __last)
}

#[inline]
pub unsafe fn distance_219e(__first: move_iterator_8d64, __last: move_iterator_8d64) -> isize {
    __distance_9e3e(__first, __last)
}

#[inline]
pub unsafe fn distance_2efb(
    __first: move_iterator_pair_i32_V8StackTraceId_ptr_ptr,
    __last: move_iterator_pair_i32_V8StackTraceId_ptr_ptr,
) -> isize {
    __distance_0fcd(__first, __last)
}

#[inline]
pub unsafe fn distance_f0d0(__first: move_iterator_678b, __last: move_iterator_678b) -> isize {
    __distance_c8ed(__first, __last)
}

#[inline]
pub unsafe fn distance_e9bf(
    __first: move_iterator_pair_usize_usize_ptr_ptr,
    __last: move_iterator_pair_usize_usize_ptr_ptr,
) -> isize {
    __distance_4b19(__first, __last)
}

#[inline]
pub unsafe fn distance_fb34(
    __first: move_iterator_pair_Tagged_String__i32_ptr_ptr,
    __last: move_iterator_pair_Tagged_String__i32_ptr_ptr,
) -> isize {
    __distance_01fa(__first, __last)
}

#[inline]
pub unsafe fn distance_6407(__first: move_iterator_7035, __last: move_iterator_7035) -> isize {
    __distance_4d7e(__first, __last)
}

#[inline]
pub unsafe fn distance_e576(
    __first: move_iterator_pair_fn_void_ptr_ptr_ptr,
    __last: move_iterator_pair_fn_void_ptr_ptr_ptr,
) -> isize {
    __distance_ea0c(__first, __last)
}

#[inline]
pub unsafe fn distance_b2f8(
    __first: move_iterator_unique_ptr_IdleTask_ptr_ptr,
    __last: move_iterator_unique_ptr_IdleTask_ptr_ptr,
) -> isize {
    __distance_18fa(__first, __last)
}

#[inline]
pub unsafe fn distance_359e(
    __first: move_iterator_unique_ptr_Task_ptr_ptr,
    __last: move_iterator_unique_ptr_Task_ptr_ptr,
) -> isize {
    __distance_3b29(__first, __last)
}

#[inline]
pub unsafe fn distance_ea5f(__first: move_iterator_b878, __last: move_iterator_b878) -> isize {
    __distance_db19(__first, __last)
}

#[inline]
pub unsafe fn distance_da42(__first: move_iterator_3753, __last: move_iterator_3753) -> isize {
    __distance_0b0d(__first, __last)
}

#[inline]
pub unsafe fn distance_9fd0(__first: move_iterator_dd43, __last: move_iterator_dd43) -> isize {
    __distance_4b98(__first, __last)
}

#[inline]
pub unsafe fn distance_5d4f(
    __first: move_iterator_unique_ptr_Inspectable_ptr,
    __last: move_iterator_unique_ptr_Inspectable_ptr,
) -> isize {
    __distance_7efa(__first, __last)
}

#[inline]
pub unsafe fn distance_e48f(__first: move_iterator_5d9c, __last: move_iterator_5d9c) -> isize {
    __distance_be5b(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_usize_ptr_ptr(
    __first: move_iterator_usize_ptr_ptr,
    __last: move_iterator_usize_ptr_ptr,
) -> isize {
    __distance_move_iterator_usize_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Node_ptr_ptr(
    __first: move_iterator_Node_ptr_ptr,
    __last: move_iterator_Node_ptr_ptr,
) -> isize {
    __distance_move_iterator_Node_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_SampleInfo_ptr_ptr(
    __first: move_iterator_SampleInfo_ptr_ptr,
    __last: move_iterator_SampleInfo_ptr_ptr,
) -> isize {
    __distance_1df9(__first, __last)
}

#[inline]
pub unsafe fn distance_f87d(
    __first: move_iterator_DeoptimizationLiteral_ptr_ptr,
    __last: move_iterator_DeoptimizationLiteral_ptr_ptr,
) -> isize {
    __distance_7f45(__first, __last)
}

#[inline]
pub unsafe fn distance_225c(__first: move_iterator_c940, __last: move_iterator_c940) -> isize {
    __distance_8d92(__first, __last)
}

#[inline]
pub unsafe fn distance_f06c(
    __first: move_iterator_Handle_TrustedObject_ptr_ptr,
    __last: move_iterator_Handle_TrustedObject_ptr_ptr,
) -> isize {
    __distance_dec8(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_HeapEntry_ptr_ptr(
    __first: move_iterator_HeapEntry_ptr_ptr,
    __last: move_iterator_HeapEntry_ptr_ptr,
) -> isize {
    __distance_751c(__first, __last)
}

#[inline]
pub unsafe fn distance_bdc4(
    __first: move_iterator_HeapGraphEdge_ptr_ptr,
    __last: move_iterator_HeapGraphEdge_ptr_ptr,
) -> isize {
    __distance_094e(__first, __last)
}

#[inline]
pub unsafe fn distance_5dbc(
    __first: move_iterator_CompressedEntry_ptr_ptr,
    __last: move_iterator_CompressedEntry_ptr_ptr,
) -> isize {
    __distance_8e1c(__first, __last)
}

#[inline]
pub unsafe fn distance_475e(__first: move_iterator_5685, __last: move_iterator_5685) -> isize {
    __distance_ef71(__first, __last)
}

#[inline]
pub unsafe fn distance_a19a(
    __first: move_iterator_BasicBlock_ptr_ptr_ptr,
    __last: move_iterator_BasicBlock_ptr_ptr_ptr,
) -> isize {
    __distance_90e5(__first, __last)
}

#[inline]
pub unsafe fn distance_99d1(
    __first: move_iterator_LoopStackEntry_ptr_ptr,
    __last: move_iterator_LoopStackEntry_ptr_ptr,
) -> isize {
    __distance_e185(__first, __last)
}

#[inline]
pub unsafe fn distance_a768(
    __first: move_iterator_ExceptionHandler_ptr_ptr,
    __last: move_iterator_ExceptionHandler_ptr_ptr,
) -> isize {
    __distance_d3b0(__first, __last)
}

#[inline]
pub unsafe fn distance_f9f8(
    __first: move_iterator_IteratorsStates_ptr_ptr,
    __last: move_iterator_IteratorsStates_ptr_ptr,
) -> isize {
    __distance_623e(__first, __last)
}

#[inline]
pub unsafe fn distance_b7b6(
    __first: move_iterator_DFSStackEntry_ptr_ptr,
    __last: move_iterator_DFSStackEntry_ptr_ptr,
) -> isize {
    __distance_b6a4(__first, __last)
}

#[inline]
pub unsafe fn distance_ab01(
    __first: move_iterator_DeoptimizationExit_ptr_ptr_ptr,
    __last: move_iterator_DeoptimizationExit_ptr_ptr_ptr,
) -> isize {
    __distance_8022(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_move_iterator_NodeState_ptr_ptr_move_iterator_NodeState_ptr_ptr_move_iterator_N_acda8(
    __first: __Cr_move_iterator_NodeState_ptr_ptr_835d9,
    __last: __Cr_move_iterator_NodeState_ptr_ptr_835d9,
) -> isize {
    __distance_0920(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_move_iterator_NodeState_ptr_ptr_move_iterator_NodeState_ptr_ptr_move_iterator_N_68661(
    __first: __Cr_move_iterator_NodeState_ptr_ptr_ecaaf,
    __last: __Cr_move_iterator_NodeState_ptr_ptr_ecaaf,
) -> isize {
    __distance_da6e(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Node_ptr_ptr_ptr(
    __first: move_iterator_Node_ptr_ptr_ptr,
    __last: move_iterator_Node_ptr_ptr_ptr,
) -> isize {
    __distance_move_iterator_Node_ptr_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_move_iterator_NodeState_ptr_ptr_move_iterator_NodeState_ptr_ptr_move_iterator_N_a1b24(
    __first: __Cr_move_iterator_NodeState_ptr_ptr_7b30a,
    __last: __Cr_move_iterator_NodeState_ptr_ptr_7b30a,
) -> isize {
    __distance_73bb(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_RpoNumber_ptr_ptr(
    __first: move_iterator_RpoNumber_ptr_ptr,
    __last: move_iterator_RpoNumber_ptr_ptr,
) -> isize {
    __distance_998b(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_OpIndex_ptr_ptr(
    __first: move_iterator_OpIndex_ptr_ptr,
    __last: move_iterator_OpIndex_ptr_ptr,
) -> isize {
    __distance_move_iterator_OpIndex_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_56c3(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_52377,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_52377,
) -> isize {
    __distance_74d6(__first, __last)
}

#[inline]
pub unsafe fn distance_9bdb(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26,
) -> isize {
    __distance_d460(__first, __last)
}

#[inline]
pub unsafe fn distance_f342(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_22235,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_22235,
) -> isize {
    __distance_5708(__first, __last)
}

#[inline]
pub unsafe fn distance_7ea1(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_4d193,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_4d193,
) -> isize {
    __distance_8170(__first, __last)
}

#[inline]
pub unsafe fn distance_99f9(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_54be6,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_54be6,
) -> isize {
    __distance_c8d3(__first, __last)
}

#[inline]
pub unsafe fn distance_20d8(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_4a394,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_4a394,
) -> isize {
    __distance_62e6(__first, __last)
}

#[inline]
pub unsafe fn distance_910b(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8,
) -> isize {
    __distance_7a64(__first, __last)
}

#[inline]
pub unsafe fn distance_b7f6(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47,
) -> isize {
    __distance_1caa(__first, __last)
}

#[inline]
pub unsafe fn distance_648b(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd,
) -> isize {
    __distance_f6f2(__first, __last)
}

#[inline]
pub unsafe fn distance_455f(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff,
) -> isize {
    __distance_f1d7(__first, __last)
}

#[inline]
pub unsafe fn distance_d300(
    __first: __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0,
    __last: __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0,
) -> isize {
    __distance_3606(__first, __last)
}

#[inline]
pub unsafe fn distance_d806(__first: move_iterator_7501, __last: move_iterator_7501) -> isize {
    __distance_a112(__first, __last)
}

#[inline]
pub unsafe fn distance_32a6(__first: move_iterator_b4a0, __last: move_iterator_b4a0) -> isize {
    __distance_40c8(__first, __last)
}

#[inline]
pub unsafe fn distance_34ff(__first: move_iterator_3cf1, __last: move_iterator_3cf1) -> isize {
    __distance_58e2(__first, __last)
}

#[inline]
pub unsafe fn distance_28be(__first: move_iterator_048d, __last: move_iterator_048d) -> isize {
    __distance_d00a(__first, __last)
}

#[inline]
pub unsafe fn distance_d7e4(__first: move_iterator_27bf, __last: move_iterator_27bf) -> isize {
    __distance_491d(__first, __last)
}

#[inline]
pub unsafe fn distance_1f29(__first: move_iterator_232d, __last: move_iterator_232d) -> isize {
    __distance_c2ce(__first, __last)
}

#[inline]
pub unsafe fn distance_c1c9(__first: move_iterator_c613, __last: move_iterator_c613) -> isize {
    __distance_db5a(__first, __last)
}

#[inline]
pub unsafe fn distance_3b68(__first: move_iterator_9b04, __last: move_iterator_9b04) -> isize {
    __distance_bb5a(__first, __last)
}

#[inline]
pub unsafe fn distance_5697(__first: move_iterator_1e01, __last: move_iterator_1e01) -> isize {
    __distance_8a6a(__first, __last)
}

#[inline]
pub unsafe fn distance_804a(__first: move_iterator_f688, __last: move_iterator_f688) -> isize {
    __distance_7680(__first, __last)
}

#[inline]
pub unsafe fn distance_499e(__first: move_iterator_b91f, __last: move_iterator_b91f) -> isize {
    __distance_4597(__first, __last)
}

#[inline]
pub unsafe fn distance_9f3e(
    __first: move_iterator_RegisterInfo_ptr_ptr_ptr,
    __last: move_iterator_RegisterInfo_ptr_ptr_ptr,
) -> isize {
    __distance_8c44(__first, __last)
}

#[inline]
pub unsafe fn distance_fed4(
    __first: move_iterator_LoopEffects_ptr_ptr_ptr,
    __last: move_iterator_LoopEffects_ptr_ptr_ptr,
) -> isize {
    __distance_0251(__first, __last)
}

#[inline]
pub unsafe fn distance_fc96(
    __first: move_iterator_HandlerTableEntry_ptr_ptr,
    __last: move_iterator_HandlerTableEntry_ptr_ptr,
) -> isize {
    __distance_6fac(__first, __last)
}

#[inline]
pub unsafe fn distance_fa9d(
    __first: move_iterator_CachedDebuggingCode_ptr,
    __last: move_iterator_CachedDebuggingCode_ptr,
) -> isize {
    __distance_d7a6(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_move_iterator_State_ptr_ptr_move_iterator_State_ptr_ptr_move_iterator_State_0e039(
    __first: __Cr_move_iterator_State_ptr_ptr_7f617,
    __last: __Cr_move_iterator_State_ptr_ptr_7f617,
) -> isize {
    __Cr___distance_move_iterator_State_ptr_ptr_0_move_iterator_State_ptr_ptr_move_iterator_State_cd1e4(__first, __last)
}

#[inline]
pub unsafe fn distance_9315(
    __first: move_iterator_CachedScript_ptr_ptr,
    __last: move_iterator_CachedScript_ptr_ptr,
) -> isize {
    __distance_0688(__first, __last)
}

#[inline]
pub unsafe fn distance_pair_i32_Node_ptr_ptr(__first: *mut pair_i32_Node_ptr, __last: *mut pair_i32_Node_ptr) -> isize {
    __distance_pair_i32_Node_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_u8_ptr(__first: *mut u8, __last: *mut u8) -> isize { __distance_u8_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance_u32_ptr(__first: *mut u32, __last: *mut u32) -> isize { __distance_u32_ptr_0(__first, __last) }

#[inline]
pub unsafe fn distance_usize_ptr(__first: *mut usize, __last: *mut usize) -> isize {
    __distance_usize_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_CpuProfileDeoptFrame_ptr(
    __first: *mut CpuProfileDeoptFrame,
    __last: *mut CpuProfileDeoptFrame,
) -> isize {
    __distance_CpuProfileDeoptFrame_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn __Cr_distance_Iterator__Iterator__Iterator__73_ad7c5(
    __first: ThreadedListBase_Variable_EmptyBase_Iterator_,
    __last: ThreadedListBase_Variable_EmptyBase_Iterator_,
) -> isize {
    __distance_Iterator__Iterator_(__first, __last)
}

#[inline]
pub unsafe fn distance_Flag_ptr(__first: *mut Flag, __last: *mut Flag) -> isize {
    __distance_Flag_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_ConstPageIterator(__first: ConstPageIterator, __last: ConstPageIterator) -> isize {
    __distance_b4e7(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ReadOnlyPage_ptr_ptr(
    __first: *const *mut ReadOnlyPage,
    __last: *const *mut ReadOnlyPage,
) -> isize {
    __distance_const_ReadOnlyPage_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_Instruction_ptr_ptr(__first: *mut *mut Instruction, __last: *mut *mut Instruction) -> isize {
    __distance_Instruction_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_ScheduleGraphNode_ptr_ptr(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> isize {
    __distance_ScheduleGraphNode_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_LiveRange_ptr_ptr(__first: *mut *mut LiveRange, __last: *mut *mut LiveRange) -> isize {
    __distance_LiveRange_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_ObjectData_ptr_ptr(__first: *mut *mut ObjectData, __last: *mut *mut ObjectData) -> isize {
    __distance_ObjectData_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_TopLevelLiveRange_ptr_ptr(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
) -> isize {
    __distance_TopLevelLiveRange_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_UseInterval_ptr(__first: *mut UseInterval, __last: *mut UseInterval) -> isize {
    __distance_UseInterval_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_UsePosition_ptr_ptr(__first: *mut *mut UsePosition, __last: *mut *mut UsePosition) -> isize {
    __distance_UsePosition_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_UsePosition_ptr_ptr(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
) -> isize {
    __distance_const_UsePosition_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Block_ptr_ptr(__first: *const *mut Block, __last: *const *mut Block) -> isize {
    __distance_const_Block_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_Case_ptr(__first: *mut SwitchOp_Case, __last: *mut SwitchOp_Case) -> isize {
    __distance_Case_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_V_Object_ptr(__first: *mut V_Object, __last: *mut V_Object) -> isize {
    __distance_V_Object_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_BasicBlock_ptr_ptr(__first: *mut *mut BasicBlock, __last: *mut *mut BasicBlock) -> isize {
    __distance_BasicBlock_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_Tree_ptr_ptr(__first: *mut *mut Tree, __last: *mut *mut Tree) -> isize {
    __distance_Tree_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_LiftoffVarState_ptr(__first: *mut LiftoffVarState, __last: *mut LiftoffVarState) -> isize {
    __distance_LiftoffVarState_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_WasmCode_ptr_ptr(__first: *mut *mut WasmCode, __last: *mut *mut WasmCode) -> isize {
    __distance_WasmCode_ptr_ptr_0(__first, __last)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __distance {
    pub _empty: u8,
}

impl __distance {
    #[inline]
    pub unsafe fn call_LoopInfo_ptr_ref_4672(self, __first: *const LoopInfo, __last: *const LoopInfo) -> isize {
        rt::ptr_diff(__last, __first)
    }

    #[inline]
    pub unsafe fn call___iterator_ref___iterator(
        self,
        __first: iota_view_i32_i32___iterator,
        __last: iota_view_i32_i32___iterator,
    ) -> isize {
        op_sub(__last, __first)
    }
}

pub const distance: __distance = __distance { _empty: 0 };
