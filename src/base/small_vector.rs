// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__iterator::distance::{
    distance_ScheduleGraphNode_ptr_ptr, distance_V_Object_ptr, distance_const_Interval_ptr,
    distance_const_UseCounterFeature_ptr, distance_const_ValueType_ptr, distance_const_f32_ptr, distance_const_f64_ptr,
    distance_const_u32_ptr, distance_const_usize_ptr,
};
use crate::lib::__memory::allocator::{allocator_i8, allocator_usize};
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr_uninitialized_default_construct_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_169_2ce0d,
    __Cr_uninitialized_default_construct_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_169_f4776,
    __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_aa8f8,
    __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_d4671,
    __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_263_28cb5,
    __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_263_d151e,
    __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0346d,
    __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0f6b7,
    __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_24fa2, uninitialized_copy_0c07,
    uninitialized_copy_2ab1, uninitialized_copy_7065, uninitialized_copy_8f15, uninitialized_copy_9667,
    uninitialized_copy_Block_ptr_ptr_Block_ptr_ptr, uninitialized_copy_CallTarget_ptr_CallTarget_ptr,
    uninitialized_copy_Node_ptr_ptr_Node_ptr_ptr, uninitialized_copy_OpIndex_ptr_OpIndex_ptr, uninitialized_copy_d82d,
    uninitialized_copy_e838, uninitialized_copy_fedc, uninitialized_copy_u8_ptr_u8_ptr,
    uninitialized_default_construct_Handle_Object_ptr, uninitialized_default_construct_Interval_ptr,
    uninitialized_default_construct_JsonProperty_ptr, uninitialized_default_construct_Name_ptr,
    uninitialized_default_construct_OpIndex_ptr, uninitialized_default_construct_ValueType_ptr,
    uninitialized_default_construct_Vector_const_u8_ptr, uninitialized_fill_OpIndex_ptr_OpIndex,
    uninitialized_fill_UntaggingKind_ptr_UntaggingKind, uninitialized_fill_ValueNode_ptr_ptr_ValueNode_ptr,
    uninitialized_fill_i32_ptr_i32, uninitialized_move_01c4, uninitialized_move_097e, uninitialized_move_0aff,
    uninitialized_move_12f2, uninitialized_move_130a, uninitialized_move_13d0, uninitialized_move_1bd9,
    uninitialized_move_1be6, uninitialized_move_1c34, uninitialized_move_1cfd, uninitialized_move_20f7,
    uninitialized_move_2624, uninitialized_move_266f, uninitialized_move_2999, uninitialized_move_2b53,
    uninitialized_move_2db6, uninitialized_move_3638, uninitialized_move_3947, uninitialized_move_3d3f,
    uninitialized_move_4210, uninitialized_move_42cf, uninitialized_move_4ab1, uninitialized_move_4fc4,
    uninitialized_move_547e, uninitialized_move_5b6e, uninitialized_move_5dfd, uninitialized_move_6611,
    uninitialized_move_6b38, uninitialized_move_6e55, uninitialized_move_749b, uninitialized_move_76a7,
    uninitialized_move_86a2, uninitialized_move_8713, uninitialized_move_8803, uninitialized_move_88f4,
    uninitialized_move_8d75, uninitialized_move_9307, uninitialized_move_99ed, uninitialized_move_9c27,
    uninitialized_move_CallTarget_ptr_CallTarget_ptr, uninitialized_move_Case_ptr_Case_ptr,
    uninitialized_move_DotCandidate_ptr_b792, uninitialized_move_Edge_ptr_Edge_ptr,
    uninitialized_move_FrameSummary_ptr_e2f6, uninitialized_move_Handle_Map_ptr_Handle_Map_ptr,
    uninitialized_move_Instr_ptr_Instr_ptr, uninitialized_move_Interval_ptr_Interval_ptr,
    uninitialized_move_JsonProperty_ptr_ba54, uninitialized_move_Label_ptr_ptr_Label_ptr_ptr,
    uninitialized_move_LeafNode_ptr_ptr_155c, uninitialized_move_LeafNode_ptr_ptr_2651,
    uninitialized_move_LeafNode_ptr_ptr_60a8, uninitialized_move_LeafNode_ptr_ptr_811d,
    uninitialized_move_LeafNode_ptr_ptr_93c8, uninitialized_move_LeafNode_ptr_ptr_bdcc,
    uninitialized_move_MachineType_ptr_MachineType_ptr, uninitialized_move_MapRef_ptr_MapRef_ptr,
    uninitialized_move_Move_ptr_Move_ptr, uninitialized_move_Name_ptr_Name_ptr,
    uninitialized_move_Node_ptr_ptr_Node_ptr_ptr, uninitialized_move_OpIndex_ptr_OpIndex_ptr,
    uninitialized_move_ScriptData_ptr_ScriptData_ptr, uninitialized_move_Slot_ptr_Slot_ptr,
    uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr, uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr,
    uninitialized_move_Type_ptr_Type_ptr, uninitialized_move_V_Any_ptr_V_Any_ptr,
    uninitialized_move_V_BigInt_ptr_V_BigInt_ptr, uninitialized_move_V_Boolean_ptr_V_Boolean_ptr,
    uninitialized_move_V_Float64_ptr_V_Float64_ptr, uninitialized_move_V_HeapObject_ptr_72ee,
    uninitialized_move_V_Map_ptr_V_Map_ptr, uninitialized_move_V_Number_ptr_V_Number_ptr,
    uninitialized_move_V_Object_ptr_V_Object_ptr, uninitialized_move_V_Smi_ptr_V_Smi_ptr,
    uninitialized_move_V_String__ptr_V_String__ptr, uninitialized_move_V_Word32_ptr_V_Word32_ptr,
    uninitialized_move_V_Word64_ptr_V_Word64_ptr, uninitialized_move_ValueType_ptr_ValueType_ptr,
    uninitialized_move_a067, uninitialized_move_a3e1, uninitialized_move_ac0c, uninitialized_move_ac8b,
    uninitialized_move_add5, uninitialized_move_b1a8, uninitialized_move_b3dd, uninitialized_move_b8a7,
    uninitialized_move_b912, uninitialized_move_bf48, uninitialized_move_bool_ptr_bool_ptr, uninitialized_move_c022,
    uninitialized_move_c66b, uninitialized_move_c6e0, uninitialized_move_cb8f, uninitialized_move_cf9f,
    uninitialized_move_const_MapRef_ptr_MapRef_ptr, uninitialized_move_const_OpIndex_ptr_OpIndex_ptr,
    uninitialized_move_const_i32_ptr_i32_ptr, uninitialized_move_d392, uninitialized_move_d44d,
    uninitialized_move_dc8e, uninitialized_move_de54, uninitialized_move_e007, uninitialized_move_e4cf,
    uninitialized_move_e532, uninitialized_move_ec5a, uninitialized_move_eefd, uninitialized_move_f010,
    uninitialized_move_f32_ptr_f32_ptr, uninitialized_move_f62b, uninitialized_move_f64_ptr_f64_ptr,
    uninitialized_move_fbcc, uninitialized_move_i32_ptr_i32_ptr, uninitialized_move_i8_ptr_i8_ptr,
    uninitialized_move_u32_ptr_u32_ptr, uninitialized_move_u8_ptr_u8_ptr, uninitialized_move_usize_ptr_usize_ptr,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{FatalOOM, oom_type};
use crate::src::base::memcopy::MemCopy;
use crate::src::base::vector::Vector_const_u8;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::TNode_Boolean;
use crate::src::common::globals::{BranchHint, HeapObjectReferenceType};
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_4d42, V_Any, V_BigInt, V_Boolean, V_Context, V_Float64, V_HeapObject, V_InternalizedString, V_Map,
    V_Number, V_Object, V_Simd128, V_Smi, V_String_, V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined,
    V_WasmFuncRef, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadOp, Operation, Simd128LoadPairDeinterleaveOp_Kind, Simd128ShuffleOp, SwitchOp_Case,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{FieldValuesTable_Snapshot, SnapshotTable_ValueType_Snapshot};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    WasmShuffleAnalyzer_DeinterleaveLoadCandidate, WasmShuffleAnalyzer_DotCandidate,
    WasmShuffleAnalyzer_NarrowShuffleCandidate, WasmShuffleAnalyzer_ShuffleWindow,
    WasmShuffleReducer_c6d1_DeinterleaveLoad, WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle,
};
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImpl_Value;
use crate::src::copies::lib::__algorithm::copy::{
    __Cr_copy_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_128_e5dc1,
    __Cr_copy_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_128_8f835, copy_1503, copy_3aba,
    copy_48cd, copy_66c2, copy_8dd6, copy_CallTarget_ptr_CallTarget_ptr, copy_OpIndex_ptr_OpIndex_ptr,
    copy_V_Object_ptr_OpIndex_ptr, copy_b973, copy_const_Interval_ptr_Interval_ptr, copy_const_f32_ptr_f32_ptr,
    copy_const_f64_ptr_f64_ptr, copy_const_u32_ptr_u32_ptr, copy_const_usize_ptr_usize_ptr, copy_fca7,
    copy_u8_ptr_u8_ptr,
};
use crate::src::copies::lib::__algorithm::fill_n::{fill_n_0733, fill_n_241f, fill_n_OpIndex_ptr_usize_OpIndex};
use crate::src::copies::lib::__algorithm::move_::{move__4720, move__FrameSummary_ptr_23cb, move__a58f, move__cbde};
use crate::src::copies::lib::__algorithm::move_backward::{
    move_backward_42a7, move_backward_Interval_ptr_Interval_ptr, move_backward_OpIndex_ptr_OpIndex_ptr,
    move_backward_ValueType_ptr_ValueType_ptr, move_backward_b0f6, move_backward_c019, move_backward_c2d4,
    move_backward_f32_ptr_f32_ptr, move_backward_f64_ptr_f64_ptr, move_backward_u32_ptr_u32_ptr,
    move_backward_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__iterator::access::{begin_SmallZoneVector_Interval_1, end_SmallZoneVector_Interval_1};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    make_reverse_iterator_Block_ptr_ptr, make_reverse_iterator_FrameSummary_ptr,
    make_reverse_iterator_Instruction_ptr_ptr, make_reverse_iterator_LiftoffVarState_ptr,
    make_reverse_iterator_Move_ptr, reverse_iterator_Block_ptr_ptr, reverse_iterator_FrameSummary_ptr,
    reverse_iterator_Instruction_ptr_ptr, reverse_iterator_LiftoffVarState_ptr, reverse_iterator_Move_ptr,
};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_BasicBlock_ptr_c2c1c, __Cr_allocator_Block_ptr_8552e, __Cr_allocator_DecodedLocalEntry_4b28a,
    __Cr_allocator_DecodedLocalEntry_92a36, __Cr_allocator_Edge_0b36a, __Cr_allocator_LeafNode_ptr_6f966,
    __Cr_allocator_LeafNode_ptr_96a79, __Cr_allocator_LeafNode_ptr_97afb, __Cr_allocator_LeafNode_ptr_cf861,
    __Cr_allocator_LeafNode_ptr_e4276, __Cr_allocator_LeafNode_ptr_fba1c, __Cr_allocator_Node_ptr_7b282,
    __Cr_allocator_Snapshot_1e65d, __Cr_allocator_Snapshot_f2109, __Cr_allocator_TreeNodeBase_ptr_03dd8,
    __Cr_allocator_TreeNodeBase_ptr_28a34, __Cr_allocator_TreeNodeBase_ptr_84df5,
    __Cr_allocator_TreeNodeBase_ptr_b6405, __Cr_allocator_TreeNodeBase_ptr_db114,
    __Cr_allocator_TreeNodeBase_ptr_f9663, __Cr_allocator_Type_cca13, __Cr_allocator_Value_12880,
    __Cr_allocator_Value_b2e8c, __Cr_allocator_Value_e8fa6, allocator_1afe, allocator_8dc3, allocator_9194,
    allocator_AddressRegion, allocator_CallTarget, allocator_Case, allocator_CharacterRange,
    allocator_ContinuationRecord, allocator_ControlNode_ptr, allocator_DeinterleaveLoad,
    allocator_DeinterleaveLoadCandidate, allocator_DeinterleaveLoadShuffle, allocator_DirectHandleUnchecked_JSAny,
    allocator_DirectHandleUnchecked_Map, allocator_DirectHandleUnchecked_Object,
    allocator_DirectHandleUnchecked_String_, allocator_DotCandidate, allocator_FrameSummary,
    allocator_GCRootsProvider_ptr, allocator_Handle_Map, allocator_Handle_Object, allocator_HeapObjectReferenceType,
    allocator_Instr, allocator_InstructionOperand, allocator_JsonProperty, allocator_Label_ptr,
    allocator_LiftoffRegister, allocator_LocalHeap_ptr, allocator_MachineRepresentation, allocator_MachineType,
    allocator_MapRef, allocator_MemoryRepresentation, allocator_Move, allocator_Name, allocator_NarrowShuffleCandidate,
    allocator_OpIndex, allocator_ParallelItem_ptr, allocator_RegisterRepresentation, allocator_ReplacementPart,
    allocator_ScheduleGraphNode_ptr, allocator_ScriptData, allocator_Slot, allocator_Tagged_HeapObject,
    allocator_Tagged_Map, allocator_Tagged_String_, allocator_TranslatedFrame, allocator_TranslatedValue,
    allocator_UntaggingKind, allocator_UseCounterFeature, allocator_V_Any, allocator_V_BigInt, allocator_V_Boolean,
    allocator_V_Float64, allocator_V_HeapObject, allocator_V_InternalizedString, allocator_V_Map, allocator_V_Number,
    allocator_V_Object, allocator_V_Smi, allocator_V_String_, allocator_V_Union_HeapNumber_Undefined,
    allocator_V_Union_Smi_HeapNumber_Undefined, allocator_V_WasmFuncRef, allocator_V_Word32, allocator_V_Word64,
    allocator_ValueNode_ptr, allocator_ValueType, allocator_Vector_const_u8, allocator_bool,
    allocator_const_BasicBlock_ptr, allocator_const_Block_ptr, allocator_const_FrameStateOp_ptr,
    allocator_const_Operation_ptr, allocator_f32, allocator_f64, allocator_i32, allocator_pair_InstanceType_MapRef,
    allocator_u32, allocator_u8,
};
use crate::src::copies::lib::__memory::destroy::{
    destroy_FrameSummary_ptr, destroy_ScriptData_ptr, destroy_TranslatedFrame_ptr, destroy_n_FrameSummary_ptr_usize,
};
use crate::src::copies::lib::__utility::pair::{
    pair_InstanceType_MapRef, pair_ValueNode_ptr_Field, pair_const_PhiOp_ptr_const_OpIndex,
};
use crate::src::copies::lib::initializer_list::{
    initializer_list_AddressRegion, initializer_list_BasicBlock_ptr, initializer_list_Block_ptr,
    initializer_list_MapRef, initializer_list_MemoryRepresentation, initializer_list_OpIndex,
    initializer_list_Tagged_String_, initializer_list_ValueNode_ptr, initializer_list_const_ValueType,
    initializer_list_i32, initializer_list_pair_InstanceType_MapRef,
};
use crate::src::copies::lib::span::{
    __Cr_span_const_Value_0da5d, __Cr_span_const_Value_b2848, span_const_OpIndex, span_const_ValueType,
};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::deoptimizer::translated_state::{TranslatedFrame, TranslatedValue};
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::{
    DirectHandleUnchecked_JSAny, DirectHandleUnchecked_JSGeneratorObject, DirectHandleUnchecked_Map,
    DirectHandleUnchecked_Object, DirectHandleUnchecked_String_, DirectHandle_JSAny, DirectHandle_Object,
    DirectHandle_String_, Handle_Map, Handle_Number, Handle_Object, Handle_Smi,
};
use crate::src::heap::gc_callbacks::GCRootsProvider;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::ParallelItem;
use crate::src::json::json_parser::{JsonProperty, JsonString};
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_ir::{ControlNode, InlinedAllocation, ValueNode};
use crate::src::maglev::maglev_kna_map::{
    KnaMap_0f6e_LeafNode, KnaMap_0f6e_TreeNodeBase, KnaMap_58f6_LeafNode, KnaMap_58f6_TreeNodeBase,
    KnaMap_PropertyKey_959f_LeafNode, KnaMap_PropertyKey_959f_TreeNodeBase, KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, KnaMap_u32_AvailableExpression_LeafNode,
    KnaMap_u32_AvailableExpression_TreeNodeBase,
};
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector_UntaggingKind;
use crate::src::maglev::maglev_regalloc_node_info::ValueLocation;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Map, Tagged_String_};
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_Name;
use crate::src::parsing::parser::Parser_ExportClauseData;
use crate::src::regexp::regexp_ast::{Atom, CharacterRange, Interval, Quantifier, Text, Tree};
use crate::src::runtime::runtime_regexp::CompiledReplacement_ReplacementPart;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::baseline::liftoff_register::{LiftoffRegister, RegPairHalf};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::function_body_decoder_impl::{
    WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
};
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::{ValueKind, ValueType};
use crate::src::wasm::wasm_engine::WasmEngine_LogOutstandingCodesForIsolate_ScriptData;
use crate::src::wasm::wasm_module::CallTarget;
use crate::src::zone::zone_allocator::{
    ZoneAllocator_Block_ptr, ZoneAllocator_ExportClauseData, ZoneAllocator_InlinedAllocation_ptr,
    ZoneAllocator_Instruction_ptr, ZoneAllocator_Interval, ZoneAllocator_LiftoffVarState, ZoneAllocator_MapRef,
    ZoneAllocator_OpIndex, ZoneAllocator_RangeUseCount, ZoneAllocator_ScheduleGraphNode_ptr,
    ZoneAllocator_ShuffleWindow, ZoneAllocator_Tree_ptr, ZoneAllocator_Value, ZoneAllocator_const_Simd128ShuffleOp_ptr,
    ZoneAllocator_pair_ValueNode_ptr_Field, ZoneAllocator_tuple_ValueNode_ptr_i32, ZoneBoolAllocator,
    internal_ZoneAllocator_BasicBlock_ptr_34ff7,
};
use crate::src::zone::zone_containers::SmallZoneVector_Interval_1;

// Minimal SmallVector implementation. Uses inline storage first, switches to
// dynamic storage when it overflows.
// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
// unless we specify alignment here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_DecodedLocalEntry_8_1336a {
    pub begin_: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    pub end_: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    pub end_of_storage_: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_DecodedLocalEntry_8_c8635 {
    pub begin_: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    pub end_: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    pub end_of_storage_: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_DecodedLocalEntry_8_c8635) {
        base_SmallVector_DecodedLocalEntry_8_c8635::dtor(this)
    }
}

impl rt::Destroy for base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_DecodedLocalEntry_8_1336a) {
        base_SmallVector_DecodedLocalEntry_8_1336a::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_RangeUseCount_16_169c {
    pub allocator_: ZoneAllocator_RangeUseCount,
    pub begin_: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    pub end_: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    pub end_of_storage_: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    pub inline_storage_: [i8; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ScriptData_2 {
    pub begin_: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    pub end_: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    pub end_of_storage_: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    pub inline_storage_: [i8; 48],
}

impl rt::Destroy for SmallVector_ScriptData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ScriptData_2) { SmallVector_ScriptData_2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_bool_32_ZoneBoolAllocator {
    pub allocator_: ZoneBoolAllocator,
    pub begin_: *mut bool,
    pub end_: *mut bool,
    pub end_of_storage_: *mut bool,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_bool_8 {
    pub begin_: *mut bool,
    pub end_: *mut bool,
    pub end_of_storage_: *mut bool,
    pub inline_storage_: [i8; 8],
}

impl rt::Destroy for SmallVector_bool_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_bool_8) { SmallVector_bool_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i8_128 {
    pub begin_: *mut i8,
    pub end_: *mut i8,
    pub end_of_storage_: *mut i8,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_i8_128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i8_128) { SmallVector_i8_128::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_const_Block_ptr_128 {
    pub begin_: *mut *const Block,
    pub end_: *mut *const Block,
    pub end_of_storage_: *mut *const Block,
    pub inline_storage_: [i8; 1024],
}

impl rt::Destroy for SmallVector_const_Block_ptr_128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_Block_ptr_128) { SmallVector_const_Block_ptr_128::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_const_Block_ptr_16 {
    pub begin_: *mut *const Block,
    pub end_: *mut *const Block,
    pub end_of_storage_: *mut *const Block,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_const_Block_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_Block_ptr_16) { SmallVector_const_Block_ptr_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_const_Block_ptr_4 {
    pub begin_: *mut *const Block,
    pub end_: *mut *const Block,
    pub end_of_storage_: *mut *const Block,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_const_FrameStateOp_ptr_32 {
    pub begin_: *mut *const FrameStateOp,
    pub end_: *mut *const FrameStateOp,
    pub end_of_storage_: *mut *const FrameStateOp,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_FrameStateOp_ptr_32) {
        SmallVector_const_FrameStateOp_ptr_32::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_const_Operation_ptr_16 {
    pub begin_: *mut *const Operation,
    pub end_: *mut *const Operation,
    pub end_of_storage_: *mut *const Operation,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_const_Operation_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_Operation_ptr_16) { SmallVector_const_Operation_ptr_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ab9d {
    pub allocator_: ZoneAllocator_const_Simd128ShuffleOp_ptr,
    pub begin_: *mut *const Simd128ShuffleOp,
    pub end_: *mut *const Simd128ShuffleOp,
    pub end_of_storage_: *mut *const Simd128ShuffleOp,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_const_BasicBlock_ptr_16 {
    pub begin_: *mut *const BasicBlock,
    pub end_: *mut *const BasicBlock,
    pub end_of_storage_: *mut *const BasicBlock,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_const_BasicBlock_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_BasicBlock_ptr_16) {
        SmallVector_const_BasicBlock_ptr_16::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_f64_16 {
    pub begin_: *mut f64,
    pub end_: *mut f64,
    pub end_of_storage_: *mut f64,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_f64_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_f64_16) { SmallVector_f64_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_f64_64 {
    pub begin_: *mut f64,
    pub end_: *mut f64,
    pub end_of_storage_: *mut f64,
    pub inline_storage_: [i8; 512],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_f32_16 {
    pub begin_: *mut f32,
    pub end_: *mut f32,
    pub end_of_storage_: *mut f32,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_f32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_f32_16) { SmallVector_f32_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_1 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_16 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_i32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_16) { SmallVector_i32_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_2 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 8],
}

impl rt::Destroy for SmallVector_i32_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_2) { SmallVector_i32_2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_32 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_i32_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_32) { SmallVector_i32_32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_4 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_4) { SmallVector_i32_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_64 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_8 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_i32_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_8) { SmallVector_i32_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_65d3 {
    pub begin_: *mut pair_const_PhiOp_ptr_const_OpIndex,
    pub end_: *mut pair_const_PhiOp_ptr_const_OpIndex,
    pub end_of_storage_: *mut pair_const_PhiOp_ptr_const_OpIndex,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_65d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_65d3) { SmallVector_65d3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_pair_InstanceType_MapRef_3 {
    pub begin_: *mut pair_InstanceType_MapRef,
    pub end_: *mut pair_InstanceType_MapRef,
    pub end_of_storage_: *mut pair_InstanceType_MapRef,
    pub inline_storage_: [i8; 48],
}

impl rt::Destroy for SmallVector_pair_InstanceType_MapRef_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_pair_InstanceType_MapRef_3) {
        SmallVector_pair_InstanceType_MapRef_3::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_4fdb {
    pub allocator_: ZoneAllocator_pair_ValueNode_ptr_Field,
    pub begin_: *mut pair_ValueNode_ptr_Field,
    pub end_: *mut pair_ValueNode_ptr_Field,
    pub end_of_storage_: *mut pair_ValueNode_ptr_Field,
    pub inline_storage_: [i8; 192],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_8e18 {
    pub allocator_: ZoneAllocator_tuple_ValueNode_ptr_i32,
    pub begin_: *mut tuple_ValueNode_ptr_i32,
    pub end_: *mut tuple_ValueNode_ptr_i32,
    pub end_of_storage_: *mut tuple_ValueNode_ptr_i32,
    pub inline_storage_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_32 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_u8_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_32) { SmallVector_u8_32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_64 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_u8_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_64) { SmallVector_u8_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_8 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u32_16 {
    pub begin_: *mut u32,
    pub end_: *mut u32,
    pub end_of_storage_: *mut u32,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_u32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u32_16) { SmallVector_u32_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u32_8 {
    pub begin_: *mut u32,
    pub end_: *mut u32,
    pub end_of_storage_: *mut u32,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_u32_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u32_8) { SmallVector_u32_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_usize_16 {
    pub begin_: *mut usize,
    pub end_: *mut usize,
    pub end_of_storage_: *mut usize,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_usize_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_usize_16) { SmallVector_usize_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_usize_32 {
    pub begin_: *mut usize,
    pub end_: *mut usize,
    pub end_of_storage_: *mut usize,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_usize_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_usize_32) { SmallVector_usize_32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_usize_8 {
    pub begin_: *mut usize,
    pub end_: *mut usize,
    pub end_of_storage_: *mut usize,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_usize_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_usize_8) { SmallVector_usize_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_UseCounterFeature_26 {
    pub begin_: *mut Isolate_UseCounterFeature,
    pub end_: *mut Isolate_UseCounterFeature,
    pub end_of_storage_: *mut Isolate_UseCounterFeature,
    pub inline_storage_: [i8; 104],
}

impl rt::Destroy for SmallVector_UseCounterFeature_26 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_UseCounterFeature_26) { SmallVector_UseCounterFeature_26::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_UseCounterFeature_8 {
    pub begin_: *mut Isolate_UseCounterFeature,
    pub end_: *mut Isolate_UseCounterFeature,
    pub end_of_storage_: *mut Isolate_UseCounterFeature,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_UseCounterFeature_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_UseCounterFeature_8) { SmallVector_UseCounterFeature_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_AddressRegion_1 {
    pub begin_: *mut AddressRegion,
    pub end_: *mut AddressRegion,
    pub end_of_storage_: *mut AddressRegion,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_AddressRegion_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_AddressRegion_1) { SmallVector_AddressRegion_1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Vector_const_u8_16 {
    pub begin_: *mut Vector_const_u8,
    pub end_: *mut Vector_const_u8,
    pub end_of_storage_: *mut Vector_const_u8,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_Vector_const_u8_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Vector_const_u8_16) { SmallVector_Vector_const_u8_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ParallelItem_ptr_4 {
    pub begin_: *mut *mut ParallelItem,
    pub end_: *mut *mut ParallelItem,
    pub end_of_storage_: *mut *mut ParallelItem,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_ParallelItem_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ParallelItem_ptr_4) { SmallVector_ParallelItem_ptr_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ReplacementPart_8 {
    pub begin_: *mut CompiledReplacement_ReplacementPart,
    pub end_: *mut CompiledReplacement_ReplacementPart,
    pub end_of_storage_: *mut CompiledReplacement_ReplacementPart,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ContinuationRecord_16 {
    pub begin_: *mut ContinuationRecord,
    pub end_: *mut ContinuationRecord,
    pub end_of_storage_: *mut ContinuationRecord,
    pub inline_storage_: [i8; 512],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_119f {
    pub begin_: *mut DirectHandleUnchecked_JSGeneratorObject,
    pub end_: *mut DirectHandleUnchecked_JSGeneratorObject,
    pub end_of_storage_: *mut DirectHandleUnchecked_JSGeneratorObject,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DirectHandleUnchecked_Map_4 {
    pub begin_: *mut DirectHandleUnchecked_Map,
    pub end_: *mut DirectHandleUnchecked_Map,
    pub end_of_storage_: *mut DirectHandleUnchecked_Map,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DirectHandleUnchecked_Object_4 {
    pub begin_: *mut DirectHandleUnchecked_Object,
    pub end_: *mut DirectHandleUnchecked_Object,
    pub end_of_storage_: *mut DirectHandleUnchecked_Object,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DirectHandleUnchecked_Object_8 {
    pub begin_: *mut DirectHandleUnchecked_Object,
    pub end_: *mut DirectHandleUnchecked_Object,
    pub end_of_storage_: *mut DirectHandleUnchecked_Object,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DirectHandleUnchecked_String__8 {
    pub begin_: *mut DirectHandleUnchecked_String_,
    pub end_: *mut DirectHandleUnchecked_String_,
    pub end_of_storage_: *mut DirectHandleUnchecked_String_,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DirectHandleUnchecked_JSAny_8 {
    pub begin_: *mut DirectHandleUnchecked_JSAny,
    pub end_: *mut DirectHandleUnchecked_JSAny,
    pub end_of_storage_: *mut DirectHandleUnchecked_JSAny,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_FrameSummary_3 {
    pub begin_: *mut FrameSummary,
    pub end_: *mut FrameSummary,
    pub end_of_storage_: *mut FrameSummary,
    pub inline_storage_: [i8; 144],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Name_8 {
    pub begin_: *mut FuncNameInferrer_Name,
    pub end_: *mut FuncNameInferrer_Name,
    pub end_of_storage_: *mut FuncNameInferrer_Name,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_GCRootsProvider_ptr_4 {
    pub begin_: *mut *mut GCRootsProvider,
    pub end_: *mut *mut GCRootsProvider,
    pub end_of_storage_: *mut *mut GCRootsProvider,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Handle_Map_8 {
    pub begin_: *mut Handle_Map,
    pub end_: *mut Handle_Map,
    pub end_of_storage_: *mut Handle_Map,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_Handle_Map_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Handle_Map_8) { SmallVector_Handle_Map_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Handle_Object_128 {
    pub begin_: *mut Handle_Object,
    pub end_: *mut Handle_Object,
    pub end_of_storage_: *mut Handle_Object,
    pub inline_storage_: [i8; 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Handle_Object_16 {
    pub begin_: *mut Handle_Object,
    pub end_: *mut Handle_Object,
    pub end_of_storage_: *mut Handle_Object,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_Handle_Object_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Handle_Object_16) { SmallVector_Handle_Object_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Handle_Object_4 {
    pub begin_: *mut Handle_Object,
    pub end_: *mut Handle_Object,
    pub end_of_storage_: *mut Handle_Object,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_HeapObjectReferenceType_4 {
    pub begin_: *mut HeapObjectReferenceType,
    pub end_: *mut HeapObjectReferenceType,
    pub end_of_storage_: *mut HeapObjectReferenceType,
    pub inline_storage_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_JsonProperty_32 {
    pub begin_: *mut JsonProperty,
    pub end_: *mut JsonProperty,
    pub end_of_storage_: *mut JsonProperty,
    pub inline_storage_: [i8; 768],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Label_ptr_64 {
    pub begin_: *mut *mut Label,
    pub end_: *mut *mut Label,
    pub end_of_storage_: *mut *mut Label,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for SmallVector_Label_ptr_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Label_ptr_64) { SmallVector_Label_ptr_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_LocalHeap_ptr_4 {
    pub begin_: *mut *mut LocalHeap,
    pub end_: *mut *mut LocalHeap,
    pub end_of_storage_: *mut *mut LocalHeap,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_LocalHeap_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_LocalHeap_ptr_4) { SmallVector_LocalHeap_ptr_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MachineRepresentation_4 {
    pub begin_: *mut MachineRepresentation,
    pub end_: *mut MachineRepresentation,
    pub end_of_storage_: *mut MachineRepresentation,
    pub inline_storage_: [i8; 4],
}

impl rt::Destroy for SmallVector_MachineRepresentation_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MachineRepresentation_4) {
        SmallVector_MachineRepresentation_4::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MachineType_32 {
    pub begin_: *mut MachineType,
    pub end_: *mut MachineType,
    pub end_of_storage_: *mut MachineType,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ExportClauseData_d8f1 {
    pub allocator_: ZoneAllocator_ExportClauseData,
    pub begin_: *mut Parser_ExportClauseData,
    pub end_: *mut Parser_ExportClauseData,
    pub end_of_storage_: *mut Parser_ExportClauseData,
    pub inline_storage_: [i8; 192],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Tagged_HeapObject_1 {
    pub begin_: *mut Tagged_HeapObject,
    pub end_: *mut Tagged_HeapObject,
    pub end_of_storage_: *mut Tagged_HeapObject,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Tagged_Map_16 {
    pub begin_: *mut Tagged_Map,
    pub end_: *mut Tagged_Map,
    pub end_of_storage_: *mut Tagged_Map,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_Tagged_Map_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Tagged_Map_16) { SmallVector_Tagged_Map_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Tagged_Map_64 {
    pub begin_: *mut Tagged_Map,
    pub end_: *mut Tagged_Map,
    pub end_of_storage_: *mut Tagged_Map,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for SmallVector_Tagged_Map_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Tagged_Map_64) { SmallVector_Tagged_Map_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Tagged_String__32 {
    pub begin_: *mut Tagged_String_,
    pub end_: *mut Tagged_String_,
    pub end_of_storage_: *mut Tagged_String_,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_Tagged_String__32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Tagged_String__32) { SmallVector_Tagged_String__32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_TranslatedFrame_3 {
    pub begin_: *mut TranslatedFrame,
    pub end_: *mut TranslatedFrame,
    pub end_of_storage_: *mut TranslatedFrame,
    pub inline_storage_: [i8; 1200],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_TranslatedValue_8 {
    pub begin_: *mut TranslatedValue,
    pub end_: *mut TranslatedValue,
    pub end_of_storage_: *mut TranslatedValue,
    pub inline_storage_: [i8; 320],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Value_4 {
    pub begin_: *mut WasmIntoJSInlinerImpl_Value,
    pub end_: *mut WasmIntoJSInlinerImpl_Value,
    pub end_of_storage_: *mut WasmIntoJSInlinerImpl_Value,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_Value_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Value_4) { SmallVector_Value_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Edge_4 {
    pub begin_: *mut Edge,
    pub end_: *mut Edge,
    pub end_of_storage_: *mut Edge,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_Edge_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Edge_4) { SmallVector_Edge_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Instruction_ptr_1df9 {
    pub allocator_: ZoneAllocator_Instruction_ptr,
    pub begin_: *mut *mut Instruction,
    pub end_: *mut *mut Instruction,
    pub end_of_storage_: *mut *mut Instruction,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_InstructionOperand_3 {
    pub begin_: *mut InstructionOperand,
    pub end_: *mut InstructionOperand,
    pub end_of_storage_: *mut InstructionOperand,
    pub inline_storage_: [i8; 24],
}

impl rt::Destroy for SmallVector_InstructionOperand_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_InstructionOperand_3) { SmallVector_InstructionOperand_3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_aa5e {
    pub allocator_: ZoneAllocator_ScheduleGraphNode_ptr,
    pub begin_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub end_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub end_of_storage_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub inline_storage_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ScheduleGraphNode_ptr_8 {
    pub begin_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub end_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub end_of_storage_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ScheduleGraphNode_ptr_8) {
        SmallVector_ScheduleGraphNode_ptr_8::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_d51e {
    pub allocator_: ZoneAllocator_ScheduleGraphNode_ptr,
    pub begin_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub end_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub end_of_storage_: *mut *mut InstructionScheduler_ScheduleGraphNode,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MapRef_1 {
    pub begin_: *mut MapRef,
    pub end_: *mut MapRef,
    pub end_of_storage_: *mut MapRef,
    pub inline_storage_: [i8; 8],
}

impl rt::Destroy for SmallVector_MapRef_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MapRef_1) { SmallVector_MapRef_1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MapRef_2_ZoneAllocator_MapRef {
    pub allocator_: ZoneAllocator_MapRef,
    pub begin_: *mut MapRef,
    pub end_: *mut MapRef,
    pub end_of_storage_: *mut MapRef,
    pub inline_storage_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MapRef_3 {
    pub begin_: *mut MapRef,
    pub end_: *mut MapRef,
    pub end_of_storage_: *mut MapRef,
    pub inline_storage_: [i8; 24],
}

impl rt::Destroy for SmallVector_MapRef_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MapRef_3) { SmallVector_MapRef_3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MapRef_4_ZoneAllocator_MapRef {
    pub allocator_: ZoneAllocator_MapRef,
    pub begin_: *mut MapRef,
    pub end_: *mut MapRef,
    pub end_of_storage_: *mut MapRef,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MapRef_8 {
    pub begin_: *mut MapRef,
    pub end_: *mut MapRef,
    pub end_of_storage_: *mut MapRef,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_MapRef_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MapRef_8) { SmallVector_MapRef_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MapRef_8_ZoneAllocator_MapRef {
    pub allocator_: ZoneAllocator_MapRef,
    pub begin_: *mut MapRef,
    pub end_: *mut MapRef,
    pub end_of_storage_: *mut MapRef,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Node_ptr_1 {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
    pub end_of_storage_: *mut *mut Node,
    pub inline_storage_: [i8; 8],
}

impl rt::Destroy for SmallVector_Node_ptr_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_1) { SmallVector_Node_ptr_1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Node_ptr_10 {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
    pub end_of_storage_: *mut *mut Node,
    pub inline_storage_: [i8; 80],
}

impl rt::Destroy for SmallVector_Node_ptr_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_10) { SmallVector_Node_ptr_10::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Node_ptr_16 {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
    pub end_of_storage_: *mut *mut Node,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_Node_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_16) { SmallVector_Node_ptr_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Node_ptr_19 {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
    pub end_of_storage_: *mut *mut Node,
    pub inline_storage_: [i8; 152],
}

impl rt::Destroy for SmallVector_Node_ptr_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_19) { SmallVector_Node_ptr_19::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Node_ptr_2 {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
    pub end_of_storage_: *mut *mut Node,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_Node_ptr_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_2) { SmallVector_Node_ptr_2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Node_ptr_4 {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
    pub end_of_storage_: *mut *mut Node,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_Node_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_4) { SmallVector_Node_ptr_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Node_ptr_8 {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
    pub end_of_storage_: *mut *mut Node,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_Node_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_8) { SmallVector_Node_ptr_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Block_ptr_16_6aec {
    pub allocator_: ZoneAllocator_Block_ptr,
    pub begin_: *mut *mut Block,
    pub end_: *mut *mut Block,
    pub end_of_storage_: *mut *mut Block,
    pub inline_storage_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Block_ptr_32 {
    pub begin_: *mut *mut Block,
    pub end_: *mut *mut Block,
    pub end_of_storage_: *mut *mut Block,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_Block_ptr_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_32) { SmallVector_Block_ptr_32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Block_ptr_4 {
    pub begin_: *mut *mut Block,
    pub end_: *mut *mut Block,
    pub end_of_storage_: *mut *mut Block,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_Block_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_4) { SmallVector_Block_ptr_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Block_ptr_5 {
    pub begin_: *mut *mut Block,
    pub end_: *mut *mut Block,
    pub end_of_storage_: *mut *mut Block,
    pub inline_storage_: [i8; 40],
}

impl rt::Destroy for SmallVector_Block_ptr_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_5) { SmallVector_Block_ptr_5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Block_ptr_8 {
    pub begin_: *mut *mut Block,
    pub end_: *mut *mut Block,
    pub end_of_storage_: *mut *mut Block,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_Block_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_8) { SmallVector_Block_ptr_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Instr_32 {
    pub begin_: *mut FrameStateData_Instr,
    pub end_: *mut FrameStateData_Instr,
    pub end_of_storage_: *mut FrameStateData_Instr,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MemoryRepresentation_4 {
    pub begin_: *mut MemoryRepresentation,
    pub end_: *mut MemoryRepresentation,
    pub end_of_storage_: *mut MemoryRepresentation,
    pub inline_storage_: [i8; 4],
}

impl rt::Destroy for SmallVector_MemoryRepresentation_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MemoryRepresentation_4) { SmallVector_MemoryRepresentation_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_MemoryRepresentation_5 {
    pub begin_: *mut MemoryRepresentation,
    pub end_: *mut MemoryRepresentation,
    pub end_of_storage_: *mut MemoryRepresentation,
    pub inline_storage_: [i8; 5],
}

impl rt::Destroy for SmallVector_MemoryRepresentation_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MemoryRepresentation_5) { SmallVector_MemoryRepresentation_5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_1 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 4],
}

impl rt::Destroy for SmallVector_OpIndex_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_1) { SmallVector_OpIndex_1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_16 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_OpIndex_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_16) { SmallVector_OpIndex_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    pub allocator_: ZoneAllocator_OpIndex,
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_2 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_32 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_OpIndex_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_32) { SmallVector_OpIndex_32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_4 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_OpIndex_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_4) { SmallVector_OpIndex_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    pub allocator_: ZoneAllocator_OpIndex,
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_6 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 24],
}

impl rt::Destroy for SmallVector_OpIndex_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_6) { SmallVector_OpIndex_6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_64 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_OpIndex_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_64) { SmallVector_OpIndex_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_OpIndex_8 {
    pub begin_: *mut OpIndex,
    pub end_: *mut OpIndex,
    pub end_of_storage_: *mut OpIndex,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_OpIndex_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_8) { SmallVector_OpIndex_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_RegisterRepresentation_2 {
    pub begin_: *mut RegisterRepresentation,
    pub end_: *mut RegisterRepresentation,
    pub end_of_storage_: *mut RegisterRepresentation,
    pub inline_storage_: [i8; 2],
}

impl rt::Destroy for SmallVector_RegisterRepresentation_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_2) {
        SmallVector_RegisterRepresentation_2::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Snapshot_4 {
    pub begin_: *mut FieldValuesTable_Snapshot,
    pub end_: *mut FieldValuesTable_Snapshot,
    pub end_of_storage_: *mut FieldValuesTable_Snapshot,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_Snapshot_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Snapshot_4) { SmallVector_Snapshot_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Snapshot_8 {
    pub begin_: *mut SnapshotTable_ValueType_Snapshot,
    pub end_: *mut SnapshotTable_ValueType_Snapshot,
    pub end_of_storage_: *mut SnapshotTable_ValueType_Snapshot,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_Snapshot_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Snapshot_8) { SmallVector_Snapshot_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Case_16 {
    pub begin_: *mut SwitchOp_Case,
    pub end_: *mut SwitchOp_Case,
    pub end_of_storage_: *mut SwitchOp_Case,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_Case_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Case_16) { SmallVector_Case_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Type_4 {
    pub begin_: *mut Type,
    pub end_: *mut Type,
    pub end_of_storage_: *mut Type,
    pub inline_storage_: [i8; 96],
}

impl rt::Destroy for SmallVector_Type_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Type_4) { SmallVector_Type_4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_BigInt_2 {
    pub begin_: *mut V_BigInt,
    pub end_: *mut V_BigInt,
    pub end_of_storage_: *mut V_BigInt,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Boolean_2 {
    pub begin_: *mut V_Boolean,
    pub end_: *mut V_Boolean,
    pub end_of_storage_: *mut V_Boolean,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_HeapObject_2 {
    pub begin_: *mut V_HeapObject,
    pub end_: *mut V_HeapObject,
    pub end_of_storage_: *mut V_HeapObject,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_InternalizedString_2 {
    pub begin_: *mut V_InternalizedString,
    pub end_: *mut V_InternalizedString,
    pub end_of_storage_: *mut V_InternalizedString,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Map_2 {
    pub begin_: *mut V_Map,
    pub end_: *mut V_Map,
    pub end_of_storage_: *mut V_Map,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Object_16 {
    pub begin_: *mut V_Object,
    pub end_: *mut V_Object,
    pub end_of_storage_: *mut V_Object,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_V_Object_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_V_Object_16) { SmallVector_V_Object_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Object_2 {
    pub begin_: *mut V_Object,
    pub end_: *mut V_Object,
    pub end_of_storage_: *mut V_Object,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Smi_2 {
    pub begin_: *mut V_Smi,
    pub end_: *mut V_Smi,
    pub end_of_storage_: *mut V_Smi,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_String__2 {
    pub begin_: *mut V_String_,
    pub end_: *mut V_String_,
    pub end_of_storage_: *mut V_String_,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_8784 {
    pub begin_: *mut V_4d42,
    pub end_: *mut V_4d42,
    pub end_of_storage_: *mut V_4d42,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Union_HeapNumber_Undefined_2 {
    pub begin_: *mut V_Union_HeapNumber_Undefined,
    pub end_: *mut V_Union_HeapNumber_Undefined,
    pub end_of_storage_: *mut V_Union_HeapNumber_Undefined,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_223d {
    pub begin_: *mut V_Union_Smi_HeapNumber_Undefined,
    pub end_: *mut V_Union_Smi_HeapNumber_Undefined,
    pub end_of_storage_: *mut V_Union_Smi_HeapNumber_Undefined,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Number_2 {
    pub begin_: *mut V_Number,
    pub end_: *mut V_Number,
    pub end_of_storage_: *mut V_Number,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_WasmFuncRef_2 {
    pub begin_: *mut V_WasmFuncRef,
    pub end_: *mut V_WasmFuncRef,
    pub end_of_storage_: *mut V_WasmFuncRef,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Any_8 {
    pub begin_: *mut V_Any,
    pub end_: *mut V_Any,
    pub end_of_storage_: *mut V_Any,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_V_Any_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_V_Any_8) { SmallVector_V_Any_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Float64_2 {
    pub begin_: *mut V_Float64,
    pub end_: *mut V_Float64,
    pub end_of_storage_: *mut V_Float64,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Word32_2 {
    pub begin_: *mut V_Word32,
    pub end_: *mut V_Word32,
    pub end_of_storage_: *mut V_Word32,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_V_Word64_2 {
    pub begin_: *mut V_Word64,
    pub end_: *mut V_Word64,
    pub end_of_storage_: *mut V_Word64,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DeinterleaveLoadCandidate_8 {
    pub begin_: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    pub end_: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    pub end_of_storage_: *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate,
    pub inline_storage_: [i8; 320],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DotCandidate_2 {
    pub begin_: *mut WasmShuffleAnalyzer_DotCandidate,
    pub end_: *mut WasmShuffleAnalyzer_DotCandidate,
    pub end_of_storage_: *mut WasmShuffleAnalyzer_DotCandidate,
    pub inline_storage_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DotCandidate_4 {
    pub begin_: *mut WasmShuffleAnalyzer_DotCandidate,
    pub end_: *mut WasmShuffleAnalyzer_DotCandidate,
    pub end_of_storage_: *mut WasmShuffleAnalyzer_DotCandidate,
    pub inline_storage_: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_NarrowShuffleCandidate_4 {
    pub begin_: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    pub end_: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    pub end_of_storage_: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    pub inline_storage_: [i8; 112],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ShuffleWindow_8_c37c {
    pub allocator_: ZoneAllocator_ShuffleWindow,
    pub begin_: *mut WasmShuffleAnalyzer_ShuffleWindow,
    pub end_: *mut WasmShuffleAnalyzer_ShuffleWindow,
    pub end_of_storage_: *mut WasmShuffleAnalyzer_ShuffleWindow,
    pub inline_storage_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DeinterleaveLoad_8 {
    pub begin_: *mut WasmShuffleReducer_c6d1_DeinterleaveLoad,
    pub end_: *mut WasmShuffleReducer_c6d1_DeinterleaveLoad,
    pub end_of_storage_: *mut WasmShuffleReducer_c6d1_DeinterleaveLoad,
    pub inline_storage_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DeinterleaveLoadShuffle_8 {
    pub begin_: *mut WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle,
    pub end_: *mut WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle,
    pub end_of_storage_: *mut WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle,
    pub inline_storage_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Move_16 {
    pub begin_: *mut ExceptionHandlerTrampolineBuilder_Move,
    pub end_: *mut ExceptionHandlerTrampolineBuilder_Move,
    pub end_of_storage_: *mut ExceptionHandlerTrampolineBuilder_Move,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for SmallVector_Move_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Move_16) { SmallVector_Move_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_BasicBlock_ptr_2 {
    pub begin_: *mut *mut BasicBlock,
    pub end_: *mut *mut BasicBlock,
    pub end_of_storage_: *mut *mut BasicBlock,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_BasicBlock_ptr_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_BasicBlock_ptr_2) { SmallVector_BasicBlock_ptr_2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_BasicBlock_ptr_8427 {
    pub allocator_: internal_ZoneAllocator_BasicBlock_ptr_34ff7,
    pub begin_: *mut *mut BasicBlock,
    pub end_: *mut *mut BasicBlock,
    pub end_of_storage_: *mut *mut BasicBlock,
    pub inline_storage_: [i8; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ControlNode_ptr_16 {
    pub begin_: *mut *mut ControlNode,
    pub end_: *mut *mut ControlNode,
    pub end_of_storage_: *mut *mut ControlNode,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_ControlNode_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ControlNode_ptr_16) { SmallVector_ControlNode_ptr_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_5b23 {
    pub allocator_: ZoneAllocator_InlinedAllocation_ptr,
    pub begin_: *mut *mut InlinedAllocation,
    pub end_: *mut *mut InlinedAllocation,
    pub end_of_storage_: *mut *mut InlinedAllocation,
    pub inline_storage_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_7c312 {
    pub begin_: *mut *mut KnaMap_58f6_LeafNode,
    pub end_: *mut *mut KnaMap_58f6_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_58f6_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_7c312) {
        base_SmallVector_LeafNode_ptr_64_7c312::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    pub begin_: *mut *mut KnaMap_58f6_TreeNodeBase,
    pub end_: *mut *mut KnaMap_58f6_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_58f6_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_fd2e3) {
        base_SmallVector_TreeNodeBase_ptr_64_fd2e3::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_b908c {
    pub begin_: *mut *mut KnaMap_0f6e_LeafNode,
    pub end_: *mut *mut KnaMap_0f6e_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_0f6e_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_b908c) {
        base_SmallVector_LeafNode_ptr_64_b908c::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_24358 {
    pub begin_: *mut *mut KnaMap_0f6e_TreeNodeBase,
    pub end_: *mut *mut KnaMap_0f6e_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_0f6e_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_24358) {
        base_SmallVector_TreeNodeBase_ptr_64_24358::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_007d7 {
    pub begin_: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    pub end_: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_007d7) {
        base_SmallVector_LeafNode_ptr_64_007d7::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    pub begin_: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub end_: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_02e35) {
        base_SmallVector_TreeNodeBase_ptr_64_02e35::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_7b5b8 {
    pub begin_: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    pub end_: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_7b5b8) {
        base_SmallVector_LeafNode_ptr_64_7b5b8::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    pub begin_: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    pub end_: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_3a761) {
        base_SmallVector_TreeNodeBase_ptr_64_3a761::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_f7774 {
    pub begin_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    pub end_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_f7774) {
        base_SmallVector_LeafNode_ptr_64_f7774::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    pub begin_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub end_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_d5c1a) {
        base_SmallVector_TreeNodeBase_ptr_64_d5c1a::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_c9620 {
    pub begin_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    pub end_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_c9620) {
        base_SmallVector_LeafNode_ptr_64_c9620::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    pub begin_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub end_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_f7c3b) {
        base_SmallVector_TreeNodeBase_ptr_64_f7c3b::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_UntaggingKind_8 {
    pub begin_: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    pub end_: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    pub end_of_storage_: *mut MaglevPhiRepresentationSelector_UntaggingKind,
    pub inline_storage_: [i8; 8],
}

impl rt::Destroy for SmallVector_UntaggingKind_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_UntaggingKind_8) { SmallVector_UntaggingKind_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ValueNode_ptr_16 {
    pub begin_: *mut *mut ValueNode,
    pub end_: *mut *mut ValueNode,
    pub end_of_storage_: *mut *mut ValueNode,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_ValueNode_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueNode_ptr_16) { SmallVector_ValueNode_ptr_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ValueNode_ptr_8 {
    pub begin_: *mut *mut ValueNode,
    pub end_: *mut *mut ValueNode,
    pub end_of_storage_: *mut *mut ValueNode,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for SmallVector_ValueNode_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueNode_ptr_8) { SmallVector_ValueNode_ptr_8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_CharacterRange_8 {
    pub begin_: *mut CharacterRange,
    pub end_: *mut CharacterRange,
    pub end_of_storage_: *mut CharacterRange,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Interval_1_bd67 {
    pub allocator_: ZoneAllocator_Interval,
    pub begin_: *mut Interval,
    pub end_: *mut Interval,
    pub end_of_storage_: *mut Interval,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Tree_ptr_8_76db {
    pub allocator_: ZoneAllocator_Tree_ptr,
    pub begin_: *mut *mut Tree,
    pub end_: *mut *mut Tree,
    pub end_of_storage_: *mut *mut Tree,
    pub inline_storage_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Value_16_ZoneAllocator_Value {
    pub allocator_: ZoneAllocator_Value,
    pub begin_: *mut Value,
    pub end_: *mut Value,
    pub end_of_storage_: *mut Value,
    pub inline_storage_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Value_4_ZoneAllocator_Value {
    pub allocator_: ZoneAllocator_Value,
    pub begin_: *mut Value,
    pub end_: *mut Value,
    pub end_of_storage_: *mut Value,
    pub inline_storage_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_Value_8_9a684 {
    pub begin_: *mut Value,
    pub end_: *mut Value,
    pub end_of_storage_: *mut Value,
    pub inline_storage_: [i8; 64],
}

impl rt::Destroy for base_SmallVector_Value_8_9a684 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_Value_8_9a684) { base_SmallVector_Value_8_9a684::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallTargetVector {
    pub begin_: *mut CallTarget,
    pub end_: *mut CallTarget,
    pub end_of_storage_: *mut CallTarget,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for CallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallTargetVector) { CallTargetVector::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_Value_8_1d1bc {
    pub begin_: *mut ConstantExpressionInterface_Value,
    pub end_: *mut ConstantExpressionInterface_Value,
    pub end_of_storage_: *mut ConstantExpressionInterface_Value,
    pub inline_storage_: [i8; 256],
}

impl rt::Destroy for base_SmallVector_Value_8_1d1bc {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_Value_8_1d1bc) { base_SmallVector_Value_8_1d1bc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_LiftoffRegister_8 {
    pub begin_: *mut LiftoffRegister,
    pub end_: *mut LiftoffRegister,
    pub end_of_storage_: *mut LiftoffRegister,
    pub inline_storage_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Slot_8 {
    pub begin_: *mut LiftoffStackSlots_Slot,
    pub end_: *mut LiftoffStackSlots_Slot,
    pub end_of_storage_: *mut LiftoffStackSlots_Slot,
    pub inline_storage_: [i8; 192],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_LiftoffVarState_be21 {
    pub allocator_: ZoneAllocator_LiftoffVarState,
    pub begin_: *mut LiftoffVarState,
    pub end_: *mut LiftoffVarState,
    pub end_of_storage_: *mut LiftoffVarState,
    pub inline_storage_: [i8; 192],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ValueType_32 {
    pub begin_: *mut ValueType,
    pub end_: *mut ValueType,
    pub end_of_storage_: *mut ValueType,
    pub inline_storage_: [i8; 128],
}

impl rt::Destroy for SmallVector_ValueType_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueType_32) { SmallVector_ValueType_32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_ValueType_8 {
    pub begin_: *mut ValueType,
    pub end_: *mut ValueType,
    pub end_of_storage_: *mut ValueType,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_ValueType_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueType_8) { SmallVector_ValueType_8::dtor(this) }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    pub const kInlineSize: usize = 8;
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_RangeUseCount_16_169c {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_ScriptData_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_bool_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_i8_128 {
    pub const kInlineSize: usize = 128;
}

impl SmallVector_const_Block_ptr_128 {
    pub const kInlineSize: usize = 128;
}

impl SmallVector_const_Block_ptr_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_const_Block_ptr_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_const_Operation_ptr_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_ab9d {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_const_BasicBlock_ptr_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_f64_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_f64_64 {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_f32_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_i32_1 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_i32_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_i32_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_i32_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_i32_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_i32_64 {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_i32_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_65d3 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    pub const kInlineSize: usize = 3;
}

impl SmallVector_4fdb {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_8e18 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_u8_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_u8_64 {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_u8_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_u32_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_u32_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_usize_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_usize_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_usize_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_UseCounterFeature_26 {
    pub const kInlineSize: usize = 26;
}

impl SmallVector_UseCounterFeature_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_AddressRegion_1 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_Vector_const_u8_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_ParallelItem_ptr_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_ReplacementPart_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_ContinuationRecord_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_119f {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_FrameSummary_3 {
    pub const kInlineSize: usize = 3;
}

impl SmallVector_Name_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_GCRootsProvider_ptr_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_Handle_Map_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Handle_Object_128 {
    pub const kInlineSize: usize = 128;
}

impl SmallVector_Handle_Object_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_Handle_Object_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_HeapObjectReferenceType_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_JsonProperty_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_Label_ptr_64 {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_LocalHeap_ptr_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_MachineRepresentation_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_MachineType_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_ExportClauseData_d8f1 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Tagged_HeapObject_1 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_Tagged_Map_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_Tagged_Map_64 {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_Tagged_String__32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_TranslatedFrame_3 {
    pub const kInlineSize: usize = 3;
}

impl SmallVector_TranslatedValue_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Value_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_Edge_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_Instruction_ptr_1df9 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_InstructionOperand_3 {
    pub const kInlineSize: usize = 3;
}

impl SmallVector_aa5e {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_d51e {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_MapRef_1 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_MapRef_3 {
    pub const kInlineSize: usize = 3;
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_MapRef_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Node_ptr_1 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_Node_ptr_10 {
    pub const kInlineSize: usize = 10;
}

impl SmallVector_Node_ptr_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_Node_ptr_19 {
    pub const kInlineSize: usize = 19;
}

impl SmallVector_Node_ptr_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_Node_ptr_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_Node_ptr_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Block_ptr_16_6aec {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_Block_ptr_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_Block_ptr_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_Block_ptr_5 {
    pub const kInlineSize: usize = 5;
}

impl SmallVector_Block_ptr_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Instr_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_MemoryRepresentation_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_MemoryRepresentation_5 {
    pub const kInlineSize: usize = 5;
}

impl SmallVector_OpIndex_1 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_OpIndex_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_OpIndex_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_OpIndex_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_OpIndex_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_OpIndex_6 {
    pub const kInlineSize: usize = 6;
}

impl SmallVector_OpIndex_64 {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_OpIndex_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_RegisterRepresentation_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_Snapshot_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_Snapshot_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Case_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_Type_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_V_BigInt_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Boolean_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_HeapObject_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_InternalizedString_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Map_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Object_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_V_Object_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Smi_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_String__2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_8784 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_223d {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Number_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_WasmFuncRef_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Any_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_V_Float64_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Word32_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_V_Word64_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_DotCandidate_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_NarrowShuffleCandidate_4 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_ShuffleWindow_8_c37c {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_DeinterleaveLoad_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Move_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_BasicBlock_ptr_2 {
    pub const kInlineSize: usize = 2;
}

impl SmallVector_BasicBlock_ptr_8427 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_ControlNode_ptr_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_5b23 {
    pub const kInlineSize: usize = 2;
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_UntaggingKind_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_ValueNode_ptr_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_ValueNode_ptr_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_CharacterRange_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Interval_1_bd67 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_Tree_ptr_8_76db {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    pub const kInlineSize: usize = 4;
}

impl base_SmallVector_Value_8_9a684 {
    pub const kInlineSize: usize = 8;
}

impl CallTargetVector {
    pub const kInlineSize: usize = 4;
}

impl base_SmallVector_Value_8_1d1bc {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_LiftoffRegister_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_Slot_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_LiftoffVarState_be21 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_ValueType_32 {
    pub const kInlineSize: usize = 32;
}

impl SmallVector_ValueType_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DeinterleaveLoad_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_RangeUseCount) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ab9d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_const_Simd128ShuffleOp_ptr) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_4fdb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_pair_ValueNode_ptr_Field) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_tuple_ValueNode_ptr_i32_ref(
        this: *mut Self,
        allocator: ZoneAllocator_tuple_ValueNode_ptr_i32,
    ) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_ExportClauseData) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_Instruction_ptr) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_ScheduleGraphNode_ptr) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_ScheduleGraphNode_ptr) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_MapRef) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_MapRef) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_MapRef) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_Block_ptr) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_OpIndex) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_ShuffleWindow) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: internal_ZoneAllocator_BasicBlock_ptr_34ff7) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_5b23 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_InlinedAllocation_ptr) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_Interval) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_Tree_ptr) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_Value) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_Value) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, allocator: ZoneAllocator_LiftoffVarState) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    // Constructs a SmallVector with `size` elements. These elements will be
    // default-initialized(!), differently to e.g. `std::vector`. If
    // value-initialization is desired, use the constructor overload with an
    // explicit `initial_value` instead.
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: __Cr_allocator_DecodedLocalEntry_4b28a) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: __Cr_allocator_DecodedLocalEntry_92a36) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: ZoneBoolAllocator) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_i32_16 {
    #[inline(always)]
    pub unsafe fn ctor_usize(this: *mut Self, size: usize, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_i32_8 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_u8_32 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_u8) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_u8_64 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_u8) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: __Cr_allocator_Node_ptr_7b282) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: __Cr_allocator_Node_ptr_7b282) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline(always)]
    pub unsafe fn ctor_usize(this: *mut Self, size: usize, allocator: __Cr_allocator_Node_ptr_7b282) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: __Cr_allocator_Node_ptr_7b282) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline(always)]
    pub unsafe fn ctor_usize(this: *mut Self, size: usize, allocator: __Cr_allocator_Node_ptr_7b282) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: __Cr_allocator_Node_ptr_7b282) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_OpIndex_1 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(always)]
    pub unsafe fn ctor_usize(this: *mut Self, size: usize, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: ZoneAllocator_OpIndex) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_OpIndex_8 {
    #[inline(always)]
    pub unsafe fn ctor_usize(this: *mut Self, size: usize, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_ControlNode_ptr) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(always)]
    pub unsafe fn ctor_usize(this: *mut Self, size: usize, allocator: allocator_ValueNode_ptr) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_ValueType_8 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_ValueType) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_i32_64 {
    #[inline(always)]
    pub unsafe fn ctor_usize(this: *mut Self, size: usize, initial_value: *const i32, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize_i32_ref(this, size, initial_value);
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(always)]
    pub unsafe fn ctor_usize(
        this: *mut Self,
        size: usize,
        initial_value: *const *mut ValueNode,
        allocator: allocator_ValueNode_ptr,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size, initial_value);
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_const_Block_ptr_4_ref_f880c(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_const_Block_ptr_4_ref_27a6e(this, other);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_MachineRepresentation_4_ref_b0e53(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_MachineRepresentation_4_ref_d9062(this, other);
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn ctor_SmallVector_Node_ptr_16_ref(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn ctor_SmallVector_Node_ptr_4_ref(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn ctor_SmallVector_OpIndex_16_ref(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn ctor_SmallVector_OpIndex_32_ref(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_OpIndex_32_ref_a8bb0(this, other);
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn ctor_SmallVector_ShuffleWindow_8_c37c_ref(this: *mut Self, other: *const Self) {
        (*this).allocator_ = (*other).allocator_;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn base_ctor_CallTargetVector_ref_aa7d7(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_CallTargetVector_ref_938a9(this, other);
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_const_Block_ptr_4_ref_49cb6(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_const_Block_ptr_4_ref_c7070(this, other);
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn ctor_SmallVector_i32_1_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn ctor_SmallVector_i32_32_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).allocator_ = (*other).allocator_;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn ctor_SmallVector_u8_8_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_u8_8_ref_1e8bb(this, other);
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn ctor_SmallVector_u32_16_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn ctor_SmallVector_usize_16_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn ctor_SmallVector_UseCounterFeature_8_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn ctor_SmallVector_ParallelItem_ptr_4_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn ctor_SmallVector_FrameSummary_3_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn ctor_SmallVector_LocalHeap_ptr_4_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_MachineRepresentation_4_ref_89188(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_MachineRepresentation_4_ref_6fbad(this, other);
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn ctor_SmallVector_Tagged_HeapObject_1_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn ctor_SmallVector_TranslatedValue_8_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn ctor_SmallVector_Block_ptr_4_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn ctor_SmallVector_ValueNode_ptr_8_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::op_assign(this, other);
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn base_ctor_CallTargetVector_ref_61620(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_CallTargetVector_ref_8eac4(this, other);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn ctor_SmallVector_LiftoffVarState_be21_ref(this: *mut Self, other: *mut Self) {
        (*this).allocator_ = (*other).allocator_;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_LiftoffVarState_be21_ref_ffe73(this, other);
    }
}

impl SmallVector_i32_2 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_i32(this: *mut Self, init: initializer_list_i32, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_i32_ptr_i32_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_pair_InstanceType_MapRef(
        this: *mut Self,
        init: initializer_list_pair_InstanceType_MapRef,
        allocator: allocator_pair_InstanceType_MapRef,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_a067(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_AddressRegion(
        this: *mut Self,
        init: initializer_list_AddressRegion,
        allocator: allocator_AddressRegion,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_4fc4(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, init: initializer_list_Tagged_String_, allocator: allocator_Tagged_String_) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_99ed(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_MapRef_1 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, init: initializer_list_MapRef, allocator: allocator_MapRef) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_const_MapRef_ptr_MapRef_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_Block_ptr(
        this: *mut Self,
        init: initializer_list_Block_ptr,
        allocator: __Cr_allocator_Block_ptr_8552e,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_cb8f(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_MemoryRepresentation(
        this: *mut Self,
        init: initializer_list_MemoryRepresentation,
        allocator: allocator_MemoryRepresentation,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_6611(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_MemoryRepresentation(
        this: *mut Self,
        init: initializer_list_MemoryRepresentation,
        allocator: allocator_MemoryRepresentation,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_6611(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_1 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_OpIndex(
        this: *mut Self,
        init: initializer_list_OpIndex,
        allocator: allocator_OpIndex,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_const_OpIndex_ptr_OpIndex_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_OpIndex(
        this: *mut Self,
        init: initializer_list_OpIndex,
        allocator: allocator_OpIndex,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_OpIndex_ptr_OpIndex_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_32 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_OpIndex(
        this: *mut Self,
        init: initializer_list_OpIndex,
        allocator: allocator_OpIndex,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_OpIndex_ptr_OpIndex_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_4 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_OpIndex(
        this: *mut Self,
        init: initializer_list_OpIndex,
        allocator: allocator_OpIndex,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_OpIndex_ptr_OpIndex_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_6 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_OpIndex(
        this: *mut Self,
        init: initializer_list_OpIndex,
        allocator: allocator_OpIndex,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_OpIndex_ptr_OpIndex_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_BasicBlock_ptr(
        this: *mut Self,
        init: initializer_list_BasicBlock_ptr,
        allocator: __Cr_allocator_BasicBlock_ptr_c2c1c,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_c66b(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_ValueNode_ptr(
        this: *mut Self,
        init: initializer_list_ValueNode_ptr,
        allocator: allocator_ValueNode_ptr,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_12f2(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_ValueNode_ptr(
        this: *mut Self,
        init: initializer_list_ValueNode_ptr,
        allocator: allocator_ValueNode_ptr,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_12f2(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_OpIndex(this: *mut Self, init: span_const_OpIndex, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_2ab1(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_32 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_OpIndex(this: *mut Self, init: span_const_OpIndex, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_2ab1(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_4 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_OpIndex(this: *mut Self, init: span_const_OpIndex, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_2ab1(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_64 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_OpIndex(this: *mut Self, init: span_const_OpIndex, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_2ab1(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_OpIndex_8 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_OpIndex(this: *mut Self, init: span_const_OpIndex, allocator: allocator_OpIndex) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_2ab1(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, init: __Cr_span_const_Value_0da5d, allocator: __Cr_allocator_Value_12880) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_copy_0c07(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, init: __Cr_span_const_Value_b2848, allocator: __Cr_allocator_Value_b2e8c) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_copy_9667(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_ValueType_32 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_ValueType(
        this: *mut Self,
        init: span_const_ValueType,
        allocator: allocator_ValueType,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_7065(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DeinterleaveLoad_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_const_Block_ptr_4_ref_27a6e(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_Block_ptr_ptr_Block_ptr_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            __Cr_copy_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_128_e5dc1(
                (*other).begin_,
                (*other).end_,
                (*this).begin_,
            );
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_u8_8_ref_fa6ef(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_u8_ptr_u8_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_u8_ptr_u8_ptr((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_d82d((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_b973((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_MachineRepresentation_4_ref_d9062(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_fedc((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_fca7((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_Node_ptr_ptr_Node_ptr_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            __Cr_copy_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_128_8f835(
                (*other).begin_,
                (*other).end_,
                (*this).begin_,
            );
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_Node_ptr_ptr_Node_ptr_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            __Cr_copy_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_128_8f835(
                (*other).begin_,
                (*other).end_,
                (*this).begin_,
            );
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_OpIndex_ptr_OpIndex_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_OpIndex_ptr_OpIndex_ptr((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_OpIndex_32_ref_a8bb0(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_OpIndex_ptr_OpIndex_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_OpIndex_ptr_OpIndex_ptr((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_8f15((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_3aba((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn base_op_assign_CallTargetVector_ref_938a9(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_CallTarget_ptr_CallTarget_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_CallTarget_ptr_CallTarget_ptr((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_LiftoffVarState_be21_ref_81a27(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_e838((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_48cd((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_const_Block_ptr_4_ref_c7070(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 32]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 4]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<i32>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move: isize = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__cbde((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                uninitialized_move_e007((*other).begin_.offset(to_move), (*other).end_, (*this).begin_.offset(to_move));
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move: isize = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__4720((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                uninitialized_move_6b38((*other).begin_.offset(to_move), (*other).end_, (*this).begin_.offset(to_move));
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_u8_8_ref_1e8bb(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 8]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<u32>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<usize>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 32]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 32]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move: isize = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__FrameSummary_ptr_23cb((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                uninitialized_move_FrameSummary_ptr_e2f6(
                    (*other).begin_.offset(to_move),
                    (*other).end_,
                    (*this).begin_.offset(to_move),
                );
            } else {
                destroy_n_FrameSummary_ptr_usize(
                    (*this).begin_.offset(to_move),
                    Self::size(this).wrapping_sub(to_move as usize),
                );
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<Handle_Map>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 32]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_MachineRepresentation_4_ref_6fbad(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 4]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 8]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<TranslatedValue>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 32]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 4]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 5]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_OpIndex_32_ref_43038(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<OpIndex>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 24]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_58f6_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_0f6e_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_u32_AvailableExpression_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_PropertyKey_959f_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut ValueNode>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn base_op_assign_CallTargetVector_ref_8eac4(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 32]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_LiftoffVarState_be21_ref_ffe73(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<LiftoffVarState>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut bool { (*this).begin_ }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { (*this).begin_ }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { (*this).begin_ }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { (*this).begin_ }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u32 { (*this).begin_ }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut usize { (*this).begin_ }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut usize { (*this).begin_ }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Isolate_UseCounterFeature { (*this).begin_ }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Isolate_UseCounterFeature { (*this).begin_ }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandleUnchecked_Map { (*this).begin_ }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandleUnchecked_Object { (*this).begin_ }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Handle_Map { (*this).begin_ }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Label { (*this).begin_ }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { (*this).begin_ }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut InstructionOperand { (*this).begin_ }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MapRef { (*this).begin_ }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MapRef { (*this).begin_ }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MapRef { (*this).begin_ }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { (*this).begin_ }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { (*this).begin_ }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { (*this).begin_ }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut FrameStateData_Instr { (*this).begin_ }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut RegisterRepresentation { (*this).begin_ }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut FieldValuesTable_Snapshot { (*this).begin_ }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut SnapshotTable_ValueType_Snapshot { (*this).begin_ }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut SwitchOp_Case { (*this).begin_ }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Type { (*this).begin_ }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_BigInt { (*this).begin_ }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Boolean { (*this).begin_ }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_HeapObject { (*this).begin_ }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_InternalizedString { (*this).begin_ }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Map { (*this).begin_ }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Object { (*this).begin_ }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Object { (*this).begin_ }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Smi { (*this).begin_ }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_String_ { (*this).begin_ }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_4d42 { (*this).begin_ }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Union_HeapNumber_Undefined { (*this).begin_ }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Union_Smi_HeapNumber_Undefined { (*this).begin_ }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Number { (*this).begin_ }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_WasmFuncRef { (*this).begin_ }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Any { (*this).begin_ }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Float64 { (*this).begin_ }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Word32 { (*this).begin_ }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut V_Word64 { (*this).begin_ }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { (*this).begin_ }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { (*this).begin_ }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Value { (*this).begin_ }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Value { (*this).begin_ }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Value { (*this).begin_ }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut ConstantExpressionInterface_Value { (*this).begin_ }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut LiftoffVarState { (*this).begin_ }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut ValueType { (*this).begin_ }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const f64 { (*this).begin_ }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const f32 { (*this).begin_ }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u32 { (*this).begin_ }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u32 { (*this).begin_ }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const usize { (*this).begin_ }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const usize { (*this).begin_ }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const Handle_Map { (*this).begin_ }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        (*this).begin_
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        (*this).begin_
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
        (*this).begin_
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData { (*this).begin_ }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut bool { (*this).begin_ }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut bool { (*this).begin_ }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const FrameStateOp { (*this).begin_ }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut f64 { (*this).begin_ }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut f64 { (*this).begin_ }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut f32 { (*this).begin_ }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).begin_ }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).begin_ }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).begin_ }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_const_PhiOp_ptr_const_OpIndex { (*this).begin_ }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_InstanceType_MapRef { (*this).begin_ }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut tuple_ValueNode_ptr_i32 { (*this).begin_ }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut u32 { (*this).begin_ }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut u32 { (*this).begin_ }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut usize { (*this).begin_ }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut usize { (*this).begin_ }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Isolate_UseCounterFeature { (*this).begin_ }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut AddressRegion { (*this).begin_ }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Vector_const_u8 { (*this).begin_ }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ParallelItem { (*this).begin_ }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CompiledReplacement_ReplacementPart { (*this).begin_ }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DirectHandleUnchecked_JSGeneratorObject { (*this).begin_ }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DirectHandleUnchecked_JSAny { (*this).begin_ }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut FrameSummary { (*this).begin_ }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut FuncNameInferrer_Name { (*this).begin_ }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut GCRootsProvider { (*this).begin_ }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Handle_Object { (*this).begin_ }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut JsonProperty { (*this).begin_ }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Parser_ExportClauseData { (*this).begin_ }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Tagged_HeapObject { (*this).begin_ }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Tagged_Map { (*this).begin_ }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TranslatedFrame { (*this).begin_ }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TranslatedValue { (*this).begin_ }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Edge { (*this).begin_ }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Instruction { (*this).begin_ }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode { (*this).begin_ }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode { (*this).begin_ }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode { (*this).begin_ }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MapRef { (*this).begin_ }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MapRef { (*this).begin_ }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Node { (*this).begin_ }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Node { (*this).begin_ }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Node { (*this).begin_ }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Block { (*this).begin_ }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Block { (*this).begin_ }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MemoryRepresentation { (*this).begin_ }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MemoryRepresentation { (*this).begin_ }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut OpIndex { (*this).begin_ }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SnapshotTable_ValueType_Snapshot { (*this).begin_ }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SwitchOp_Case { (*this).begin_ }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut WasmShuffleAnalyzer_DotCandidate { (*this).begin_ }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut BasicBlock { (*this).begin_ }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ControlNode { (*this).begin_ }
}

impl SmallVector_5b23 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut InlinedAllocation { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_58f6_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_0f6e_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode { (*this).begin_ }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ValueNode { (*this).begin_ }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ValueNode { (*this).begin_ }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Interval { (*this).begin_ }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Tree { (*this).begin_ }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CallTarget { (*this).begin_ }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut LiftoffRegister { (*this).begin_ }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut LiftoffStackSlots_Slot { (*this).begin_ }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut LiftoffVarState { (*this).begin_ }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ValueType { (*this).begin_ }
}

impl SmallVector_ab9d {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *const Simd128ShuffleOp { (*this).begin_ }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *const BasicBlock { (*this).begin_ }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const i32 { (*this).begin_ }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut ParallelItem { (*this).begin_ }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut LocalHeap { (*this).begin_ }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut InstructionScheduler_ScheduleGraphNode {
        (*this).begin_
    }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const MapRef { (*this).begin_ }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const WasmShuffleAnalyzer_NarrowShuffleCandidate { (*this).begin_ }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const WasmShuffleAnalyzer_ShuffleWindow { (*this).begin_ }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const ExceptionHandlerTrampolineBuilder_Move { (*this).begin_ }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const Interval { (*this).begin_ }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const LiftoffVarState { (*this).begin_ }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        (*this).end_
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        (*this).end_
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
        (*this).end_
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData { (*this).end_ }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut bool { (*this).end_ }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut bool { (*this).end_ }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const FrameStateOp { (*this).end_ }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut f64 { (*this).end_ }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut f64 { (*this).end_ }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut f32 { (*this).end_ }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).end_ }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).end_ }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).end_ }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_const_PhiOp_ptr_const_OpIndex { (*this).end_ }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_InstanceType_MapRef { (*this).end_ }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut tuple_ValueNode_ptr_i32 { (*this).end_ }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u32 { (*this).end_ }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u32 { (*this).end_ }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut usize { (*this).end_ }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut usize { (*this).end_ }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Isolate_UseCounterFeature { (*this).end_ }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut AddressRegion { (*this).end_ }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Vector_const_u8 { (*this).end_ }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ParallelItem { (*this).end_ }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CompiledReplacement_ReplacementPart { (*this).end_ }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DirectHandleUnchecked_JSAny { (*this).end_ }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut FrameSummary { (*this).end_ }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut FuncNameInferrer_Name { (*this).end_ }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut GCRootsProvider { (*this).end_ }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Handle_Object { (*this).end_ }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut JsonProperty { (*this).end_ }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Parser_ExportClauseData { (*this).end_ }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Tagged_HeapObject { (*this).end_ }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Tagged_Map { (*this).end_ }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TranslatedFrame { (*this).end_ }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TranslatedValue { (*this).end_ }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Edge { (*this).end_ }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Instruction { (*this).end_ }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode { (*this).end_ }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode { (*this).end_ }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode { (*this).end_ }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MapRef { (*this).end_ }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MapRef { (*this).end_ }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Block { (*this).end_ }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Block { (*this).end_ }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MemoryRepresentation { (*this).end_ }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MemoryRepresentation { (*this).end_ }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut OpIndex { (*this).end_ }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut OpIndex { (*this).end_ }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut OpIndex { (*this).end_ }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SnapshotTable_ValueType_Snapshot { (*this).end_ }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SwitchOp_Case { (*this).end_ }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut WasmShuffleAnalyzer_DotCandidate { (*this).end_ }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut BasicBlock { (*this).end_ }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ControlNode { (*this).end_ }
}

impl SmallVector_5b23 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut InlinedAllocation { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_58f6_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_0f6e_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode { (*this).end_ }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ValueNode { (*this).end_ }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ValueNode { (*this).end_ }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CallTarget { (*this).end_ }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut LiftoffRegister { (*this).end_ }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut LiftoffStackSlots_Slot { (*this).end_ }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut LiftoffVarState { (*this).end_ }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ValueType { (*this).end_ }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ValueType { (*this).end_ }
}

impl SmallVector_ab9d {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *const Simd128ShuffleOp { (*this).end_ }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *const BasicBlock { (*this).end_ }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const i32 { (*this).end_ }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const *mut ParallelItem { (*this).end_ }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut LocalHeap { (*this).end_ }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const *mut InstructionScheduler_ScheduleGraphNode { (*this).end_ }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const MapRef { (*this).end_ }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const WasmShuffleAnalyzer_NarrowShuffleCandidate { (*this).end_ }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const WasmShuffleAnalyzer_ShuffleWindow { (*this).end_ }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const ExceptionHandlerTrampolineBuilder_Move { (*this).end_ }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const Interval { (*this).end_ }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const LiftoffVarState { (*this).end_ }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_FrameSummary_ptr {
        make_reverse_iterator_FrameSummary_ptr((*this).end_)
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_Instruction_ptr_ptr {
        make_reverse_iterator_Instruction_ptr_ptr((*this).end_)
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_Block_ptr_ptr {
        make_reverse_iterator_Block_ptr_ptr((*this).end_)
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_LiftoffVarState_ptr {
        make_reverse_iterator_LiftoffVarState_ptr((*this).end_)
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_Move_ptr {
        make_reverse_iterator_Move_ptr((*this).end_)
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_FrameSummary_ptr {
        make_reverse_iterator_FrameSummary_ptr((*this).begin_)
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_Instruction_ptr_ptr {
        make_reverse_iterator_Instruction_ptr_ptr((*this).begin_)
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_Block_ptr_ptr {
        make_reverse_iterator_Block_ptr_ptr((*this).begin_)
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_LiftoffVarState_ptr {
        make_reverse_iterator_LiftoffVarState_ptr((*this).begin_)
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_Move_ptr {
        make_reverse_iterator_Move_ptr((*this).begin_)
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_4fdb {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ab9d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_4fdb {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_5b23 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut f64 { (*this).begin_.add(0) }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut f32 { (*this).begin_.add(0) }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut u32 { (*this).begin_.add(0) }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut usize { (*this).begin_.add(0) }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut TranslatedValue { (*this).begin_.add(0) }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *const Block { (*this).end_.offset(-1) }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *const Operation { (*this).end_.offset(-1) }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut f64 { (*this).end_.offset(-1) }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut f32 { (*this).end_.offset(-1) }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut pair_InstanceType_MapRef { (*this).end_.offset(-1) }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut u32 { (*this).end_.offset(-1) }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut usize { (*this).end_.offset(-1) }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut ContinuationRecord { (*this).end_.offset(-1) }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut FrameSummary { (*this).end_.offset(-1) }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut FuncNameInferrer_Name { (*this).end_.offset(-1) }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut GCRootsProvider { (*this).end_.offset(-1) }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Handle_Object { (*this).end_.offset(-1) }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Handle_Object { (*this).end_.offset(-1) }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut JsonProperty { (*this).end_.offset(-1) }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Tagged_Map { (*this).end_.offset(-1) }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Tagged_String_ { (*this).end_.offset(-1) }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TranslatedFrame { (*this).end_.offset(-1) }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut WasmIntoJSInlinerImpl_Value { (*this).end_.offset(-1) }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut Block { (*this).end_.offset(-1) }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut Block { (*this).end_.offset(-1) }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut OpIndex { (*this).end_.offset(-1) }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut OpIndex { (*this).end_.offset(-1) }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut RegisterRepresentation { (*this).end_.offset(-1) }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut BasicBlock { (*this).end_.offset(-1) }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut ControlNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_58f6_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_0f6e_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        (*this).end_.offset(-1)
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut ValueNode { (*this).end_.offset(-1) }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut ValueNode { (*this).end_.offset(-1) }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Interval { (*this).end_.offset(-1) }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut Tree { (*this).end_.offset(-1) }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut LiftoffVarState { (*this).end_.offset(-1) }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut ValueType { (*this).end_.offset(-1) }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *const i32 { (*this).end_.offset(-1) }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const Interval { (*this).end_.offset(-1) }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const LiftoffVarState { (*this).end_.offset(-1) }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        index: usize,
    ) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        index: usize,
    ) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        (*this).begin_.add(index)
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut bool { (*this).begin_.add(index) }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut bool { (*this).begin_.add(index) }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i8 { (*this).begin_.add(index) }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *const Block { (*this).begin_.add(index) }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *const Block { (*this).begin_.add(index) }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *const FrameStateOp { (*this).begin_.add(index) }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *const BasicBlock { (*this).begin_.add(index) }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut pair_InstanceType_MapRef { (*this).begin_.add(index) }
}

impl SmallVector_4fdb {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut pair_ValueNode_ptr_Field { (*this).begin_.add(index) }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut u32 { (*this).begin_.add(index) }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut ContinuationRecord { (*this).begin_.add(index) }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut DirectHandleUnchecked_Map {
        (*this).begin_.add(index)
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut DirectHandleUnchecked_Object {
        (*this).begin_.add(index)
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut DirectHandleUnchecked_Object {
        (*this).begin_.add(index)
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut DirectHandleUnchecked_String_ {
        (*this).begin_.add(index)
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut FrameSummary { (*this).begin_.add(index) }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut Handle_Object { (*this).begin_.add(index) }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut Handle_Object { (*this).begin_.add(index) }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut HeapObjectReferenceType { (*this).begin_.add(index) }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut JsonProperty { (*this).begin_.add(index) }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Label { (*this).begin_.add(index) }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut Tagged_Map { (*this).begin_.add(index) }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut TranslatedFrame { (*this).begin_.add(index) }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut TranslatedValue { (*this).begin_.add(index) }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut MapRef { (*this).begin_.add(index) }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut MapRef { (*this).begin_.add(index) }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Node { (*this).begin_.add(index) }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Block { (*this).begin_.add(index) }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Block { (*this).begin_.add(index) }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Block { (*this).begin_.add(index) }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Block { (*this).begin_.add(index) }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut OpIndex { (*this).begin_.add(index) }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut OpIndex { (*this).begin_.add(index) }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut OpIndex { (*this).begin_.add(index) }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut OpIndex { (*this).begin_.add(index) }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut OpIndex { (*this).begin_.add(index) }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut OpIndex { (*this).begin_.add(index) }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_BigInt { (*this).begin_.add(index) }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Boolean { (*this).begin_.add(index) }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_HeapObject { (*this).begin_.add(index) }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_InternalizedString { (*this).begin_.add(index) }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Map { (*this).begin_.add(index) }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Object { (*this).begin_.add(index) }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Smi { (*this).begin_.add(index) }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_String_ { (*this).begin_.add(index) }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_4d42 { (*this).begin_.add(index) }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Union_HeapNumber_Undefined {
        (*this).begin_.add(index)
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Union_Smi_HeapNumber_Undefined {
        (*this).begin_.add(index)
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Number { (*this).begin_.add(index) }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_WasmFuncRef { (*this).begin_.add(index) }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Float64 { (*this).begin_.add(index) }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Word32 { (*this).begin_.add(index) }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut V_Word64 { (*this).begin_.add(index) }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut BasicBlock { (*this).begin_.add(index) }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut ControlNode { (*this).begin_.add(index) }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_58f6_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_58f6_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_0f6e_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
        (*this).begin_.add(index)
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut ValueNode { (*this).begin_.add(index) }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut ValueNode { (*this).begin_.add(index) }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut Tree { (*this).begin_.add(index) }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut Value { (*this).begin_.add(index) }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut Value { (*this).begin_.add(index) }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut CallTarget { (*this).begin_.add(index) }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut LiftoffVarState { (*this).begin_.add(index) }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut ValueType { (*this).begin_.add(index) }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut ValueType { (*this).begin_.add(index) }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const i32 { (*this).begin_.add(index) }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const u8 { (*this).begin_.add(index) }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const DirectHandleUnchecked_Map { (*this).begin_.add(index) }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const DirectHandleUnchecked_Object {
        (*this).begin_.add(index)
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const FrameSummary { (*this).begin_.add(index) }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const HeapObjectReferenceType { (*this).begin_.add(index) }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const MachineRepresentation { (*this).begin_.add(index) }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const MapRef { (*this).begin_.add(index) }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const MaglevPhiRepresentationSelector_UntaggingKind {
        (*this).begin_.add(index)
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const *mut ValueNode { (*this).begin_.add(index) }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const CharacterRange { (*this).begin_.add(index) }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const i32 { Self::at(this, index) }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const i32 { Self::at(this, index) }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const i32 { Self::at(this, index) }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *const u8 { Self::at(this, index) }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const DirectHandleUnchecked_Map {
        Self::at(this, index)
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const DirectHandleUnchecked_Object {
        Self::at(this, index)
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const FrameSummary { Self::at(this, index) }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const HeapObjectReferenceType {
        Self::at(this, index)
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *const MachineRepresentation { Self::at(this, index) }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *const MapRef { Self::at(this, index) }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn op_index_const(
        this: *const Self,
        index: usize,
    ) -> *const MaglevPhiRepresentationSelector_UntaggingKind {
        Self::at(this, index)
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const *mut ValueNode { Self::at(this, index) }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn emplace_back_i32_ref(this: *mut Self, args: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_i32_ref(this, args);
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn emplace_back_i32_ref(this: *mut Self, args: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_i32_ref(this, args);
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn emplace_back_UseCounterFeature(this: *mut Self, args: *mut Isolate_UseCounterFeature) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_UseCounterFeature(this, args);
            return;
        }
        Self::emplace_back_unchecked_UseCounterFeature(this, args);
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn emplace_back_usize_ref_usize(this: *mut Self, args: *mut usize, args_2: *mut usize) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_usize_ref_usize(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_usize_ref_usize(this, args, args_2);
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn emplace_back_ReplacementPart(this: *mut Self, args: *mut CompiledReplacement_ReplacementPart) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ReplacementPart(this, args);
            return;
        }
        Self::emplace_back_unchecked_ReplacementPart(this, args);
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn emplace_back_ContinuationRecord(this: *mut Self, args: *mut ContinuationRecord) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ContinuationRecord(this, args);
            return;
        }
        Self::emplace_back_unchecked_ContinuationRecord(this, args);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn emplace_back_DirectHandle_Object_ref(this: *mut Self, args: *mut DirectHandle_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_DirectHandle_Object_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_DirectHandle_Object_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle_String_) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_DirectHandle_String__ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_DirectHandle_String__ref(this, args);
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn emplace_back_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle_String_) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_DirectHandle_String__ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_DirectHandle_String__ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_DirectHandle_String_(this: *mut Self, args: *mut DirectHandle_String_) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_DirectHandle_String_(this, args);
            return;
        }
        Self::emplace_back_unchecked_DirectHandle_String_(this, args);
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn emplace_back_DirectHandle_JSAny_ref(this: *mut Self, args: *mut DirectHandle_JSAny) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_DirectHandle_JSAny_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_DirectHandle_JSAny_ref(this, args);
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn emplace_back_Handle_Object_ref(this: *mut Self, args: *mut Handle_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Handle_Object_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Handle_Object_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Handle_Smi(this: *mut Self, args: *mut Handle_Smi) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Handle_Smi(this, args);
            return;
        }
        Self::emplace_back_unchecked_Handle_Smi(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Handle_Number(this: *mut Self, args: *mut Handle_Number) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Handle_Number(this, args);
            return;
        }
        Self::emplace_back_unchecked_Handle_Number(this, args);
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn emplace_back_Handle_Object_ref(this: *mut Self, args: *mut Handle_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Handle_Object_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Handle_Object_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Handle_Object(this: *mut Self, args: *mut Handle_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Handle_Object(this, args);
            return;
        }
        Self::emplace_back_unchecked_Handle_Object(this, args);
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn emplace_back_JsonString_ref_Handle_Object_ref(
        this: *mut Self,
        args: *const JsonString,
        args_2: *mut Handle_Object,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_JsonString_ref_Handle_Object_ref(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_JsonString_ref_Handle_Object_ref(this, args, args_2);
    }

    #[inline]
    pub unsafe fn emplace_back_JsonString(this: *mut Self, args: *mut JsonString) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_JsonString(this, args);
            return;
        }
        Self::emplace_back_unchecked_JsonString(this, args);
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn emplace_back_LocalHeap_ptr_ref(this: *mut Self, args: *mut *mut LocalHeap) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_LocalHeap_ptr_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_LocalHeap_ptr_ref(this, args);
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn emplace_back_Tagged_Map_ref(this: *mut Self, args: *mut Tagged_Map) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Tagged_Map_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Tagged_Map_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Tagged_Map(this: *mut Self, args: *mut Tagged_Map) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Tagged_Map(this, args);
            return;
        }
        Self::emplace_back_unchecked_Tagged_Map(this, args);
    }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn emplace_back_Edge_ref(this: *mut Self, args: *mut Edge) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Edge_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Edge_ref(this, args);
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn emplace_back_Node_ptr(this: *mut Self, args: *mut *mut Node) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Node_ptr(this, args);
            return;
        }
        Self::emplace_back_unchecked_Node_ptr(this, args);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn emplace_back_TNode_Boolean(this: *mut Self, args: *mut TNode_Boolean) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_TNode_Boolean(this, args);
            return;
        }
        Self::emplace_back_unchecked_TNode_Boolean(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Node_ptr_ref(this: *mut Self, args: *mut *mut Node) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Node_ptr_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Node_ptr_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Node_ptr(this: *mut Self, args: *mut *mut Node) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Node_ptr(this, args);
            return;
        }
        Self::emplace_back_unchecked_Node_ptr(this, args);
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline]
    pub unsafe fn emplace_back_Block_ptr_ref(this: *mut Self, args: *mut *mut Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Block_ptr_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Block_ptr_ref(this, args);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn emplace_back_OpIndex(this: *mut Self, args: *mut OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_OpIndex(this, args);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, args);
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn emplace_back_OpIndex_ref(this: *mut Self, args: *mut OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_OpIndex_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_OpIndex_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_OpIndex(this: *mut Self, args: *mut OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_OpIndex(this, args);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_V_Context_ref(this: *mut Self, args: *mut V_Context) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_V_Context_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_V_Context_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_V_Word32(this: *mut Self, args: *mut V_Word32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_V_Word32(this, args);
            return;
        }
        Self::emplace_back_unchecked_V_Word32(this, args);
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn emplace_back_i32_ref_Block_ptr_BranchHint_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32_ref_Block_ptr_BranchHint_ref(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_i32_ref_Block_ptr_BranchHint_ref(this, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn emplace_back_i32_Block_ptr_BranchHint(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32_Block_ptr_BranchHint(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_i32_Block_ptr_BranchHint(this, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_Block_ptr_BranchHint_ref(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_u32_ref_Block_ptr_BranchHint_ref(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_u32_ref_Block_ptr_BranchHint_ref(this, args, args_2, args_3);
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn emplace_back_Kind_ref_a845(
        this: *mut Self,
        args: *mut Simd128LoadPairDeinterleaveOp_Kind,
        args_2: *const LoadOp,
        args_3: *const LoadOp,
        args_4: *const Simd128ShuffleOp,
        args_5: *const Simd128ShuffleOp,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Kind_ref_7758(this, args, args_2, args_3, args_4, args_5);
            return;
        }
        Self::emplace_back_unchecked_Kind_ref_f462(this, args, args_2, args_3, args_4, args_5);
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline]
    pub unsafe fn emplace_back_OpIndex_V_Simd128_V_Simd128(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V_Simd128,
        args_3: *mut V_Simd128,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_OpIndex_V_Simd128_V_Simd128(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_OpIndex_V_Simd128_V_Simd128(this, args, args_2, args_3);
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn emplace_back_ShuffleWindow_ref(this: *mut Self, args: *mut WasmShuffleAnalyzer_ShuffleWindow) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ShuffleWindow_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_ShuffleWindow_ref(this, args);
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn emplace_back_35a5(this: *mut Self, args: *const ValueLocation, args_2: *mut *mut ValueNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_5034(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_0dda(this, args, args_2);
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn emplace_back_BasicBlock_ptr_ref(this: *mut Self, args: *mut *mut BasicBlock) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_BasicBlock_ptr_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_BasicBlock_ptr_ref(this, args);
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn emplace_back_CharacterRange(this: *mut Self, args: *mut CharacterRange) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_CharacterRange(this, args);
            return;
        }
        Self::emplace_back_unchecked_CharacterRange(this, args);
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn emplace_back_Atom_ptr(this: *mut Self, args: *mut *mut Atom) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Atom_ptr(this, args);
            return;
        }
        Self::emplace_back_unchecked_Atom_ptr(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Quantifier_ptr(this: *mut Self, args: *mut *mut Quantifier) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Quantifier_ptr(this, args);
            return;
        }
        Self::emplace_back_unchecked_Quantifier_ptr(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Text_ptr_ref(this: *mut Self, args: *mut *mut Text) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Text_ptr_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Text_ptr_ref(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_Tree_ptr_ref(this: *mut Self, args: *mut *mut Tree) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_Tree_ptr_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_Tree_ptr_ref(this, args);
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn emplace_back_u32_ref_u32_ref(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_u32_ref_u32_ref(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_u32_ref_u32_ref(this, args, args_2);
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_u32(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_u32_ref_u32(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_u32_ref_u32(this, args, args_2);
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn emplace_back_LiftoffRegister_ref(this: *mut Self, args: *mut LiftoffRegister) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_LiftoffRegister_ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_LiftoffRegister_ref(this, args);
    }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn emplace_back_0448(
        this: *mut Self,
        args: *const LiftoffVarState,
        args_2: *mut u32,
        args_3: *mut RegPairHalf,
        args_4: *mut i32,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_db90(this, args, args_2, args_3, args_4);
            return;
        }
        Self::emplace_back_unchecked_5cd6(this, args, args_2, args_3, args_4);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn emplace_back_ValueKind_ref_i32_ref_i32(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut i32,
        args_3: *mut i32,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ValueKind_ref_i32_ref_i32(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_ValueKind_ref_i32_ref_i32(this, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn emplace_back_ValueKind_ref_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ValueKind_ref_i32(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_ValueKind_ref_i32(this, args, args_2);
    }

    #[inline]
    pub unsafe fn emplace_back_ValueKind_ref_8246(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ValueKind_ref_1cd2(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_ValueKind_ref_c75e(this, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn emplace_back_ValueKind_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ValueKind_i32(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_ValueKind_i32(this, args, args_2);
    }

    #[inline]
    pub unsafe fn emplace_back_ValueKind_13f4(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ValueKind_7fe6(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_ValueKind_815e(this, args, args_2, args_3);
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_RangeUseCount(this, &raw mut x);
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: WasmEngine_LogOutstandingCodesForIsolate_ScriptData) {
        let _x = rt::guard(&raw mut x);
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, WasmEngine_LogOutstandingCodesForIsolate_ScriptData::new(&raw mut x));
            return;
        }
        Self::emplace_back_unchecked_ScriptData(this, &raw mut x);
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: bool) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_bool(this, &raw mut x);
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *const Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_const_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *const Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_const_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *const Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_const_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *const FrameStateOp) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_const_FrameStateOp_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *const Operation) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_const_Operation_ptr(this, &raw mut x);
    }
}

impl SmallVector_ab9d {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *const Simd128ShuffleOp) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_const_Simd128ShuffleOp_ptr(this, &raw mut x);
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: f64) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_f64(this, &raw mut x);
    }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: f64) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_f64(this, &raw mut x);
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: f32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_f32(this, &raw mut x);
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: pair_const_PhiOp_ptr_const_OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_be20(this, &raw mut x);
    }
}

impl SmallVector_4fdb {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: pair_ValueNode_ptr_Field) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_pair_ValueNode_ptr_Field(this, &raw mut x);
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: tuple_ValueNode_ptr_i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_tuple_ValueNode_ptr_i32(this, &raw mut x);
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u32(this, &raw mut x);
    }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u32(this, &raw mut x);
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: usize) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_usize(this, &raw mut x);
    }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: usize) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_usize(this, &raw mut x);
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Isolate_UseCounterFeature) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_UseCounterFeature(this, &raw mut x);
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Vector_const_u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Vector_const_u8(this, &raw mut x);
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut ParallelItem) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ParallelItem_ptr(this, &raw mut x);
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: ContinuationRecord) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ContinuationRecord(this, &raw mut x);
    }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: DirectHandleUnchecked_JSGeneratorObject) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_8380(this, &raw mut x);
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: DirectHandleUnchecked_Map) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_DirectHandleUnchecked_Map(this, &raw mut x);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: DirectHandleUnchecked_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_DirectHandleUnchecked_Object(this, &raw mut x);
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: *mut FrameSummary) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, &mut rt::scoped(*x).0);
            return;
        }
        Self::emplace_back_unchecked_FrameSummary(this, x);
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: FuncNameInferrer_Name) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Name(this, &raw mut x);
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut GCRootsProvider) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_GCRootsProvider_ptr(this, &raw mut x);
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Handle_Map) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Handle_Map(this, &raw mut x);
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Handle_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Handle_Object(this, &raw mut x);
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: HeapObjectReferenceType) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_HeapObjectReferenceType(this, &raw mut x);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: MachineRepresentation) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_MachineRepresentation(this, &raw mut x);
    }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: MachineType) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_MachineType(this, &raw mut x);
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Parser_ExportClauseData) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ExportClauseData(this, &raw mut x);
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Tagged_HeapObject) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Tagged_HeapObject(this, &raw mut x);
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Tagged_Map) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Tagged_Map(this, &raw mut x);
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Tagged_Map) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Tagged_Map(this, &raw mut x);
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Tagged_String_) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Tagged_String_(this, &raw mut x);
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: *mut TranslatedFrame) {
        if (*this).end_ == (*this).end_of_storage_ {
            {
                rt::large_temp!(t_1, TranslatedFrame);
                TranslatedFrame::ctor(t_1.p(), x);
                Self::grow_and_push_back(this, t_1.live());
            }
            return;
        }
        Self::emplace_back_unchecked_TranslatedFrame(this, x);
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: TranslatedValue) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TranslatedValue(this, &raw mut x);
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: WasmIntoJSInlinerImpl_Value) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Value(this, &raw mut x);
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut Instruction) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Instruction_ptr(this, &raw mut x);
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: InstructionOperand) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_InstructionOperand(this, &raw mut x);
    }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut InstructionScheduler_ScheduleGraphNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ScheduleGraphNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut InstructionScheduler_ScheduleGraphNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ScheduleGraphNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut InstructionScheduler_ScheduleGraphNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ScheduleGraphNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: MapRef) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: MapRef) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: MapRef) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: MapRef) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: MapRef) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut Node) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Node_ptr(this, &raw mut x);
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut Node) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Node_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut Block) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: FrameStateData_Instr) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Instr(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: OpIndex) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: RegisterRepresentation) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_RegisterRepresentation(this, &raw mut x);
    }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: FieldValuesTable_Snapshot) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Snapshot(this, &raw mut x);
    }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: SnapshotTable_ValueType_Snapshot) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Snapshot(this, &raw mut x);
    }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Type) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Type(this, &raw mut x);
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_BigInt) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_BigInt(this, &raw mut x);
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Boolean) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Boolean(this, &raw mut x);
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_HeapObject) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_HeapObject(this, &raw mut x);
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_InternalizedString) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_InternalizedString(this, &raw mut x);
    }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Map) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Map(this, &raw mut x);
    }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Object(this, &raw mut x);
    }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Object) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Object(this, &raw mut x);
    }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Smi) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Smi(this, &raw mut x);
    }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_String_) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_String_(this, &raw mut x);
    }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_4d42) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_b86f(this, &raw mut x);
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Union_HeapNumber_Undefined) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Union_HeapNumber_Undefined(this, &raw mut x);
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Union_Smi_HeapNumber_Undefined) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Union_Smi_HeapNumber_Undefined(this, &raw mut x);
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Number) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Number(this, &raw mut x);
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_WasmFuncRef) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_WasmFuncRef(this, &raw mut x);
    }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Any) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Any(this, &raw mut x);
    }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Float64) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Float64(this, &raw mut x);
    }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Word32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Word32(this, &raw mut x);
    }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: V_Word64) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_V_Word64(this, &raw mut x);
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: WasmShuffleAnalyzer_NarrowShuffleCandidate) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_NarrowShuffleCandidate(this, &raw mut x);
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut BasicBlock) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_BasicBlock_ptr(this, &raw mut x);
    }
}

impl SmallVector_5b23 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut InlinedAllocation) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_InlinedAllocation_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_58f6_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_58f6_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_0f6e_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_0f6e_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_u32_AvailableExpression_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_u32_AvailableExpression_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_PropertyKey_959f_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_PropertyKey_959f_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut ValueNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ValueNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut ValueNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ValueNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Interval) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Interval(this, &raw mut x);
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: ValueType) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_ValueType(this, &raw mut x);
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *mut Vector_const_u8,
        value: *const Vector_const_u8,
    ) -> *mut Vector_const_u8 {
        Self::insert_usize(this, pos, 1, value)
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *mut *mut ValueNode,
        value: *const *mut ValueNode,
    ) -> *mut *mut ValueNode {
        Self::insert_usize(this, pos, 1, value)
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn insert_usize(
        this: *mut Self,
        mut pos: *mut Vector_const_u8,
        count: usize,
        value: *const Vector_const_u8,
    ) -> *mut Vector_const_u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut Vector_const_u8 = (*this).begin_.add(old_size);
        move_backward_b0f6(pos, old_end, (*this).end_);
        fill_n_241f(pos, count, value);
        pos
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, mut pos: *mut OpIndex, count: usize, value: *const OpIndex) -> *mut OpIndex {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut OpIndex = (*this).begin_.add(old_size);
        move_backward_OpIndex_ptr_OpIndex_ptr(pos, old_end, (*this).end_);
        fill_n_OpIndex_ptr_usize_OpIndex(pos, count, value);
        pos
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn insert_usize(
        this: *mut Self,
        mut pos: *mut *mut ValueNode,
        count: usize,
        value: *const *mut ValueNode,
    ) -> *mut *mut ValueNode {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut *mut ValueNode = (*this).begin_.add(old_size);
        move_backward_42a7(pos, old_end, (*this).end_);
        fill_n_0733(pos, count, value);
        pos
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn insert_const_f64_ptr(
        this: *mut Self,
        mut pos: *mut f64,
        begin: *const f64,
        end: *const f64,
    ) -> *mut f64 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_f64_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut f64 = (*this).begin_.add(old_size);
        move_backward_f64_ptr_f64_ptr(pos, old_end, (*this).end_);
        copy_const_f64_ptr_f64_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn insert_const_f32_ptr(
        this: *mut Self,
        mut pos: *mut f32,
        begin: *const f32,
        end: *const f32,
    ) -> *mut f32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_f32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut f32 = (*this).begin_.add(old_size);
        move_backward_f32_ptr_f32_ptr(pos, old_end, (*this).end_);
        copy_const_f32_ptr_f32_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn insert_const_u32_ptr(
        this: *mut Self,
        mut pos: *mut u32,
        begin: *const u32,
        end: *const u32,
    ) -> *mut u32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_u32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u32 = (*this).begin_.add(old_size);
        move_backward_u32_ptr_u32_ptr(pos, old_end, (*this).end_);
        copy_const_u32_ptr_u32_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn insert_const_usize_ptr(
        this: *mut Self,
        mut pos: *mut usize,
        begin: *const usize,
        end: *const usize,
    ) -> *mut usize {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_usize_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut usize = (*this).begin_.add(old_size);
        move_backward_usize_ptr_usize_ptr(pos, old_end, (*this).end_);
        copy_const_usize_ptr_usize_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn insert_const_UseCounterFeature_ptr(
        this: *mut Self,
        mut pos: *mut Isolate_UseCounterFeature,
        begin: *const Isolate_UseCounterFeature,
        end: *const Isolate_UseCounterFeature,
    ) -> *mut Isolate_UseCounterFeature {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_UseCounterFeature_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut Isolate_UseCounterFeature = (*this).begin_.add(old_size);
        move_backward_c019(pos, old_end, (*this).end_);
        copy_8dd6(begin, end, pos);
        pos
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn insert_ScheduleGraphNode_ptr_ptr(
        this: *mut Self,
        mut pos: *mut *mut InstructionScheduler_ScheduleGraphNode,
        begin: *mut *mut InstructionScheduler_ScheduleGraphNode,
        end: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_ScheduleGraphNode_ptr_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut *mut InstructionScheduler_ScheduleGraphNode = (*this).begin_.add(old_size);
        move_backward_c2d4(pos, old_end, (*this).end_);
        copy_1503(begin, end, pos);
        pos
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn insert_V_Object_ptr(
        this: *mut Self,
        mut pos: *mut OpIndex,
        begin: *mut V_Object,
        end: *mut V_Object,
    ) -> *mut OpIndex {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_V_Object_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut OpIndex = (*this).begin_.add(old_size);
        move_backward_OpIndex_ptr_OpIndex_ptr(pos, old_end, (*this).end_);
        copy_V_Object_ptr_OpIndex_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn insert_const_Interval_ptr(
        this: *mut Self,
        mut pos: *mut Interval,
        begin: *const Interval,
        end: *const Interval,
    ) -> *mut Interval {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_Interval_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut Interval = (*this).begin_.add(old_size);
        move_backward_Interval_ptr_Interval_ptr(pos, old_end, (*this).end_);
        copy_const_Interval_ptr_Interval_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn insert_const_ValueType_ptr(
        this: *mut Self,
        mut pos: *mut ValueType,
        begin: *const ValueType,
        end: *const ValueType,
    ) -> *mut ValueType {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_ValueType_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut ValueType = (*this).begin_.add(old_size);
        move_backward_ValueType_ptr_ValueType_ptr(pos, old_end, (*this).end_);
        copy_66c2(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *mut ValueType,
        values: initializer_list_const_ValueType,
    ) -> *mut ValueType {
        Self::insert_const_ValueType_ptr(this, pos, values.begin(), values.end())
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn insert_SmallZoneVector_Interval_1(
        this: *mut Self,
        pos: *mut Interval,
        values: *const SmallZoneVector_Interval_1,
    ) -> *mut Interval {
        Self::insert_const_Interval_ptr(
            this,
            pos,
            begin_SmallZoneVector_Interval_1(values),
            end_SmallZoneVector_Interval_1(values),
        )
    }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        erase_start: *mut *mut InstructionScheduler_ScheduleGraphNode,
        erase_end: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        let new_end = move__a58f(erase_end, (*this).end_, erase_start);
        (*this).end_ = new_end;
        erase_start
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn erase_ScheduleGraphNode_ptr_ptr(
        this: *mut Self,
        erase_start: *mut *mut InstructionScheduler_ScheduleGraphNode,
        erase_end: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        let new_end = move__a58f(erase_end, (*this).end_, erase_start);
        (*this).end_ = new_end;
        erase_start
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        pos: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        Self::erase_ScheduleGraphNode_ptr_ptr(this, pos, pos.add(1))
    }
}

impl SmallVector_i8_128 {
    // Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    // than the current size, the new elements will not be default-initialized,
    // (meaning the objects will only be allocated, not constructed.)
    // This is only valid if `T` is an implicit lifetime type.
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        (*this).end_ = (*this).begin_.add(new_size);
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        (*this).end_ = (*this).begin_.add(new_size);
    }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        (*this).end_ = (*this).begin_.add(new_size);
    }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        (*this).end_ = (*this).begin_.add(new_size);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        (*this).end_ = (*this).begin_.add(new_size);
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    // Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    // than the current size, the new elements will be default-initialized.
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            __Cr_uninitialized_default_construct_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_169_2ce0d((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            __Cr_uninitialized_default_construct_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_DecodedLocalEntry_ptr_169_f4776((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut bool = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut i8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut *const BasicBlock = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut f64 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut f64 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut f32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut usize = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut usize = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut Isolate_UseCounterFeature = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut Vector_const_u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Vector_const_u8_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut FuncNameInferrer_Name = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Name_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut Handle_Object = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Handle_Object_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut Handle_Object = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Handle_Object_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut JsonProperty = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_JsonProperty_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut *mut InstructionScheduler_ScheduleGraphNode = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut *mut Node = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut *mut Node = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut *mut Node = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut *mut Node = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut *mut Node = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut *mut Node = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut OpIndex = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_OpIndex_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut OpIndex = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_OpIndex_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut OpIndex = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_OpIndex_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut OpIndex = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_OpIndex_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut *mut ControlNode = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut *mut ValueNode = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut Interval = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Interval_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut ValueType = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_ValueType_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut ValueType = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_ValueType_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn resize_i32_ref(this: *mut Self, new_size: usize, initial_value: *const i32) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_i32_ptr_i32((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn resize_i32_ref(this: *mut Self, new_size: usize, initial_value: *const i32) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_i32_ptr_i32((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn resize_OpIndex_ref(this: *mut Self, new_size: usize, initial_value: *const OpIndex) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut OpIndex = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_OpIndex_ptr_OpIndex((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn resize(
        this: *mut Self,
        new_size: usize,
        initial_value: *const MaglevPhiRepresentationSelector_UntaggingKind,
    ) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut MaglevPhiRepresentationSelector_UntaggingKind = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_UntaggingKind_ptr_UntaggingKind((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize, initial_value: *const *mut ValueNode) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut *mut ValueNode = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_ValueNode_ptr_ptr_ValueNode_ptr((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_i32_16 {
    // Clear without reverting back to inline storage.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        destroy_FrameSummary_ptr((*this).begin_, (*this).end_);
        (*this).end_ = (*this).begin_;
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_DotCandidate_2 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator_LiftoffVarState { (*this).allocator_ }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ScriptData_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_bool_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ab9d {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_f64_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_f64_64 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_f32_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_64 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_65d3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_4fdb {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_8e18 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u32_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u32_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_usize_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_usize_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_AddressRegion_1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ReplacementPart_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_119f {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_FrameSummary_3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Name_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Handle_Map_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Handle_Object_128 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Handle_Object_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Handle_Object_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_JsonProperty_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_MachineType_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Tagged_Map_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Tagged_Map_64 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Tagged_String__32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_TranslatedValue_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Value_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Edge_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_InstructionOperand_3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_aa5e {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_d51e {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_MapRef_3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_MapRef_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Node_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Node_ptr_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Node_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Block_ptr_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Block_ptr_5 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Block_ptr_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Instr_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_6 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_64 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_OpIndex_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Snapshot_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Snapshot_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Case_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Type_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_BigInt_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Boolean_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_HeapObject_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Map_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Object_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Object_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Smi_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_String__2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_8784 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_223d {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Number_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Any_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Float64_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Word32_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_V_Word64_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DotCandidate_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Move_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_5b23 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_CharacterRange_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Interval_1_bd67 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl CallTargetVector {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Slot_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_ValueType_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_RangeUseCount(
        this: *mut Self,
        args: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, *args);
    }
}

impl SmallVector_ScriptData_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ScriptData(
        this: *mut Self,
        args: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
            WasmEngine_LogOutstandingCodesForIsolate_ScriptData::new(args),
        );
    }
}

impl SmallVector_bool_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_bool(this: *mut Self, args: *mut bool) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut bool, *args);
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_const_Block_ptr(this: *mut Self, args: *mut *const Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *const Block, *args);
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_const_Block_ptr(this: *mut Self, args: *mut *const Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *const Block, *args);
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_const_Block_ptr(this: *mut Self, args: *mut *const Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *const Block, *args);
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_const_FrameStateOp_ptr(this: *mut Self, args: *mut *const FrameStateOp) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *const FrameStateOp, *args);
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_const_Operation_ptr(this: *mut Self, args: *mut *const Operation) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *const Operation, *args);
    }
}

impl SmallVector_ab9d {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_const_Simd128ShuffleOp_ptr(
        this: *mut Self,
        args: *mut *const Simd128ShuffleOp,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *const Simd128ShuffleOp, *args);
    }
}

impl SmallVector_f64_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_f64(this: *mut Self, args: *mut f64) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut f64, *args);
    }
}

impl SmallVector_f64_64 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_f64(this: *mut Self, args: *mut f64) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut f64, *args);
    }
}

impl SmallVector_f32_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_f32(this: *mut Self, args: *mut f32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut f32, *args);
    }
}

impl SmallVector_i32_1 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_i32_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_i32_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32_ref(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_i32_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_i32_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_i32_64 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32_ref(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_65d3 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_be20(this: *mut Self, args: *mut pair_const_PhiOp_ptr_const_OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut pair_const_PhiOp_ptr_const_OpIndex, *args);
    }
}

impl SmallVector_4fdb {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_pair_ValueNode_ptr_Field(
        this: *mut Self,
        args: *mut pair_ValueNode_ptr_Field,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut pair_ValueNode_ptr_Field, *args);
    }
}

impl SmallVector_8e18 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_tuple_ValueNode_ptr_i32(this: *mut Self, args: *mut tuple_ValueNode_ptr_i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut tuple_ValueNode_ptr_i32, *args);
    }
}

impl SmallVector_u8_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_u32_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32(this: *mut Self, args: *mut u32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u32, *args);
    }
}

impl SmallVector_u32_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32(this: *mut Self, args: *mut u32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u32, *args);
    }
}

impl SmallVector_usize_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_usize(this: *mut Self, args: *mut usize) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut usize, *args);
    }
}

impl SmallVector_usize_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_usize(this: *mut Self, args: *mut usize) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut usize, *args);
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_UseCounterFeature(this: *mut Self, args: *mut Isolate_UseCounterFeature) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Isolate_UseCounterFeature, *args);
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_UseCounterFeature(this: *mut Self, args: *mut Isolate_UseCounterFeature) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Isolate_UseCounterFeature, *args);
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_usize_ref_usize(this: *mut Self, args: *mut usize, args_2: *mut usize) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut AddressRegion, AddressRegion::new_usize(*args, *args_2));
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Vector_const_u8(this: *mut Self, args: *mut Vector_const_u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Vector_const_u8, *args);
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ParallelItem_ptr(this: *mut Self, args: *mut *mut ParallelItem) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut ParallelItem, *args);
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ReplacementPart(
        this: *mut Self,
        args: *mut CompiledReplacement_ReplacementPart,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut CompiledReplacement_ReplacementPart, *args);
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ContinuationRecord(this: *mut Self, args: *mut ContinuationRecord) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut ContinuationRecord, *args);
    }
}

impl SmallVector_119f {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_8380(this: *mut Self, args: *mut DirectHandleUnchecked_JSGeneratorObject) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut DirectHandleUnchecked_JSGeneratorObject, *args);
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandleUnchecked_Map(
        this: *mut Self,
        args: *mut DirectHandleUnchecked_Map,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut DirectHandleUnchecked_Map, *args);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandleUnchecked_Object(
        this: *mut Self,
        args: *mut DirectHandleUnchecked_Object,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut DirectHandleUnchecked_Object, *args);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandle_Object_ref(this: *mut Self, args: *mut DirectHandle_Object) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut DirectHandleUnchecked_Object,
            DirectHandleUnchecked_Object::new_DirectHandle_Object_ref(*args),
        );
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle_String_) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut DirectHandleUnchecked_Object,
            DirectHandleUnchecked_Object::new_DirectHandle_Object_ref(
                DirectHandle_Object::new_String__DirectHandle_String_(*args),
            ),
        );
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle_String_) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut DirectHandleUnchecked_String_,
            DirectHandleUnchecked_String_::new_DirectHandle_String__ref(*args),
        );
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandle_String_(this: *mut Self, args: *mut DirectHandle_String_) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut DirectHandleUnchecked_String_,
            DirectHandleUnchecked_String_::new_DirectHandle_String__ref(*args),
        );
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandle_JSAny_ref(this: *mut Self, args: *mut DirectHandle_JSAny) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut DirectHandleUnchecked_JSAny, DirectHandleUnchecked_JSAny::new(*args));
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_FrameSummary(this: *mut Self, args: *mut FrameSummary) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut FrameSummary, *args);
    }
}

impl SmallVector_Name_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Name(this: *mut Self, args: *mut FuncNameInferrer_Name) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut FuncNameInferrer_Name, *args);
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_GCRootsProvider_ptr(this: *mut Self, args: *mut *mut GCRootsProvider) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut GCRootsProvider, *args);
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Handle_Map(this: *mut Self, args: *mut Handle_Map) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle_Map, *args);
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Handle_Object_ref(this: *mut Self, args: *mut Handle_Object) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle_Object, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Handle_Smi(this: *mut Self, args: *mut Handle_Smi) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle_Object, Handle_Object::new_Smi(*args));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Handle_Number(this: *mut Self, args: *mut Handle_Number) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle_Object, Handle_Object::new_Number(*args));
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Handle_Object_ref(this: *mut Self, args: *mut Handle_Object) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle_Object, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Handle_Object(this: *mut Self, args: *mut Handle_Object) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle_Object, *args);
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Handle_Object(this: *mut Self, args: *mut Handle_Object) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle_Object, *args);
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_HeapObjectReferenceType(this: *mut Self, args: *mut HeapObjectReferenceType) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut HeapObjectReferenceType, *args);
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_JsonString_ref_Handle_Object_ref(
        this: *mut Self,
        args: *const JsonString,
        args_2: *mut Handle_Object,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut JsonProperty, JsonProperty::new_JsonString_ref_Handle_Object(*args, *args_2));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_JsonString(this: *mut Self, args: *mut JsonString) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut JsonProperty, JsonProperty::new_JsonString_ref(*args));
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LocalHeap_ptr_ref(this: *mut Self, args: *mut *mut LocalHeap) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut LocalHeap, *args);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_MachineRepresentation(this: *mut Self, args: *mut MachineRepresentation) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut MachineRepresentation, *args);
    }
}

impl SmallVector_MachineType_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_MachineType(this: *mut Self, args: *mut MachineType) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut MachineType, *args);
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ExportClauseData(this: *mut Self, args: *mut Parser_ExportClauseData) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Parser_ExportClauseData, *args);
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Tagged_HeapObject(this: *mut Self, args: *mut Tagged_HeapObject) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Tagged_HeapObject, *args);
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Tagged_Map_ref(this: *mut Self, args: *mut Tagged_Map) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Tagged_Map, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Tagged_Map(this: *mut Self, args: *mut Tagged_Map) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Tagged_Map, *args);
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Tagged_Map(this: *mut Self, args: *mut Tagged_Map) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Tagged_Map, *args);
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Tagged_String_(this: *mut Self, args: *mut Tagged_String_) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Tagged_String_, *args);
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TranslatedFrame(this: *mut Self, args: *mut TranslatedFrame) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        let p_1 = storage as *mut TranslatedFrame;
        TranslatedFrame::ctor(p_1, args);
        p_1;
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TranslatedValue(this: *mut Self, args: *mut TranslatedValue) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut TranslatedValue, *args);
    }
}

impl SmallVector_Value_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Value(this: *mut Self, args: *mut WasmIntoJSInlinerImpl_Value) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut WasmIntoJSInlinerImpl_Value, *args);
    }
}

impl SmallVector_Edge_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Edge_ref(this: *mut Self, args: *mut Edge) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Edge, *args);
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Instruction_ptr(this: *mut Self, args: *mut *mut Instruction) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Instruction, *args);
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_InstructionOperand(this: *mut Self, args: *mut InstructionOperand) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut InstructionOperand, *args);
    }
}

impl SmallVector_aa5e {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ScheduleGraphNode_ptr(
        this: *mut Self,
        args: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut InstructionScheduler_ScheduleGraphNode, *args);
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ScheduleGraphNode_ptr(
        this: *mut Self,
        args: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut InstructionScheduler_ScheduleGraphNode, *args);
    }
}

impl SmallVector_d51e {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ScheduleGraphNode_ptr(
        this: *mut Self,
        args: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut InstructionScheduler_ScheduleGraphNode, *args);
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_MapRef(this: *mut Self, args: *mut MapRef) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut MapRef, *args);
    }
}

impl SmallVector_MapRef_3 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_MapRef(this: *mut Self, args: *mut MapRef) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut MapRef, *args);
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_MapRef(this: *mut Self, args: *mut MapRef) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut MapRef, *args);
    }
}

impl SmallVector_MapRef_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_MapRef(this: *mut Self, args: *mut MapRef) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut MapRef, *args);
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_MapRef(this: *mut Self, args: *mut MapRef) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut MapRef, *args);
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Node_ptr(this: *mut Self, args: *mut *mut Node) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Node, *args);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TNode_Boolean(this: *mut Self, args: *mut TNode_Boolean) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Node, (*args).to_Node_ptr());
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Node_ptr_ref(this: *mut Self, args: *mut *mut Node) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Node, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Node_ptr(this: *mut Self, args: *mut *mut Node) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Node, *args);
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Node_ptr(this: *mut Self, args: *mut *mut Node) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Node, *args);
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Block_ptr_ref(this: *mut Self, args: *mut *mut Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Block, *args);
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Block_ptr(this: *mut Self, args: *mut *mut Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Block, *args);
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Block_ptr(this: *mut Self, args: *mut *mut Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Block, *args);
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Block_ptr(this: *mut Self, args: *mut *mut Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Block, *args);
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Block_ptr(this: *mut Self, args: *mut *mut Block) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Block, *args);
    }
}

impl SmallVector_Instr_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Instr(this: *mut Self, args: *mut FrameStateData_Instr) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut FrameStateData_Instr, *args);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }
}

impl SmallVector_OpIndex_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }
}

impl SmallVector_OpIndex_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex_ref(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Context_ref(this: *mut Self, args: *mut V_Context) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, (*args).base);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Word32(this: *mut Self, args: *mut V_Word32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, (*args).base);
    }
}

impl SmallVector_OpIndex_6 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }
}

impl SmallVector_OpIndex_64 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }
}

impl SmallVector_OpIndex_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex(this: *mut Self, args: *mut OpIndex) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, *args);
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_RegisterRepresentation(this: *mut Self, args: *mut RegisterRepresentation) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut RegisterRepresentation, *args);
    }
}

impl SmallVector_Snapshot_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Snapshot(this: *mut Self, args: *mut FieldValuesTable_Snapshot) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut FieldValuesTable_Snapshot, *args);
    }
}

impl SmallVector_Snapshot_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Snapshot(this: *mut Self, args: *mut SnapshotTable_ValueType_Snapshot) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut SnapshotTable_ValueType_Snapshot, *args);
    }
}

impl SmallVector_Case_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32_ref_Block_ptr_BranchHint_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut SwitchOp_Case, SwitchOp_Case::new(*args, *args_2, *args_3));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32_Block_ptr_BranchHint(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut SwitchOp_Case, SwitchOp_Case::new(*args, *args_2, *args_3));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32_ref_Block_ptr_BranchHint_ref(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut SwitchOp_Case, SwitchOp_Case::new(*args as i32, *args_2, *args_3));
    }
}

impl SmallVector_Type_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Type(this: *mut Self, args: *mut Type) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Type, *args);
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_BigInt(this: *mut Self, args: *mut V_BigInt) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_BigInt, *args);
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Boolean(this: *mut Self, args: *mut V_Boolean) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Boolean, *args);
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_HeapObject(this: *mut Self, args: *mut V_HeapObject) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_HeapObject, *args);
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_InternalizedString(this: *mut Self, args: *mut V_InternalizedString) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_InternalizedString, *args);
    }
}

impl SmallVector_V_Map_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Map(this: *mut Self, args: *mut V_Map) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Map, *args);
    }
}

impl SmallVector_V_Object_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Object(this: *mut Self, args: *mut V_Object) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Object, *args);
    }
}

impl SmallVector_V_Object_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Object(this: *mut Self, args: *mut V_Object) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Object, *args);
    }
}

impl SmallVector_V_Smi_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Smi(this: *mut Self, args: *mut V_Smi) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Smi, *args);
    }
}

impl SmallVector_V_String__2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_String_(this: *mut Self, args: *mut V_String_) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_String_, *args);
    }
}

impl SmallVector_8784 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_b86f(this: *mut Self, args: *mut V_4d42) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_4d42, *args);
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Union_HeapNumber_Undefined(
        this: *mut Self,
        args: *mut V_Union_HeapNumber_Undefined,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Union_HeapNumber_Undefined, *args);
    }
}

impl SmallVector_223d {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Union_Smi_HeapNumber_Undefined(
        this: *mut Self,
        args: *mut V_Union_Smi_HeapNumber_Undefined,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Union_Smi_HeapNumber_Undefined, *args);
    }
}

impl SmallVector_V_Number_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Number(this: *mut Self, args: *mut V_Number) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Number, *args);
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_WasmFuncRef(this: *mut Self, args: *mut V_WasmFuncRef) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_WasmFuncRef, *args);
    }
}

impl SmallVector_V_Any_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Any(this: *mut Self, args: *mut V_Any) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Any, *args);
    }
}

impl SmallVector_V_Float64_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Float64(this: *mut Self, args: *mut V_Float64) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Float64, *args);
    }
}

impl SmallVector_V_Word32_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Word32(this: *mut Self, args: *mut V_Word32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Word32, *args);
    }
}

impl SmallVector_V_Word64_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_V_Word64(this: *mut Self, args: *mut V_Word64) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut V_Word64, *args);
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Kind_ref_f462(
        this: *mut Self,
        args: *mut Simd128LoadPairDeinterleaveOp_Kind,
        args_2: *const LoadOp,
        args_3: *const LoadOp,
        args_4: *const Simd128ShuffleOp,
        args_5: *const Simd128ShuffleOp,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate, {
            let mut v_2 = rt::room!(WasmShuffleAnalyzer_DeinterleaveLoadCandidate);
            v_2.kind = *args;
            v_2.left = args_2;
            v_2.right = args_3;
            v_2.even_shfop = args_4;
            v_2.odd_shfop = args_5;
            v_2
        });
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex_V_Simd128_V_Simd128(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V_Simd128,
        args_3: *mut V_Simd128,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut WasmShuffleAnalyzer_DotCandidate, {
            let mut v_2 = rt::room!(WasmShuffleAnalyzer_DotCandidate);
            v_2.dot = *args;
            v_2.left = (*args_2).base;
            v_2.right = (*args_3).base;
            v_2
        });
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_NarrowShuffleCandidate(
        this: *mut Self,
        args: *mut WasmShuffleAnalyzer_NarrowShuffleCandidate,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut WasmShuffleAnalyzer_NarrowShuffleCandidate, *args);
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ShuffleWindow_ref(
        this: *mut Self,
        args: *mut WasmShuffleAnalyzer_ShuffleWindow,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut WasmShuffleAnalyzer_ShuffleWindow, *args);
    }
}

impl SmallVector_Move_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_0dda(
        this: *mut Self,
        args: *const ValueLocation,
        args_2: *mut *mut ValueNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut ExceptionHandlerTrampolineBuilder_Move,
            ExceptionHandlerTrampolineBuilder_Move::new(args, *args_2),
        );
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_BasicBlock_ptr(this: *mut Self, args: *mut *mut BasicBlock) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut BasicBlock, *args);
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_BasicBlock_ptr_ref(this: *mut Self, args: *mut *mut BasicBlock) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut BasicBlock, *args);
    }
}

impl SmallVector_5b23 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_InlinedAllocation_ptr(this: *mut Self, args: *mut *mut InlinedAllocation) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut InlinedAllocation, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(this: *mut Self, args: *mut *mut KnaMap_58f6_LeafNode) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_58f6_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(this: *mut Self, args: *mut *mut KnaMap_58f6_TreeNodeBase) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_58f6_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(this: *mut Self, args: *mut *mut KnaMap_0f6e_LeafNode) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_0f6e_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(this: *mut Self, args: *mut *mut KnaMap_0f6e_TreeNodeBase) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_0f6e_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_u32_AvailableExpression_LeafNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_u32_AvailableExpression_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_PropertyKey_959f_LeafNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_PropertyKey_959f_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, *args);
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueNode_ptr(this: *mut Self, args: *mut *mut ValueNode) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut ValueNode, *args);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueNode_ptr(this: *mut Self, args: *mut *mut ValueNode) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut ValueNode, *args);
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_CharacterRange(this: *mut Self, args: *mut CharacterRange) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut CharacterRange, *args);
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Interval(this: *mut Self, args: *mut Interval) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Interval, *args);
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Atom_ptr(this: *mut Self, args: *mut *mut Atom) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Tree, *args as *mut Tree);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Quantifier_ptr(this: *mut Self, args: *mut *mut Quantifier) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Tree, *args as *mut Tree);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Text_ptr_ref(this: *mut Self, args: *mut *mut Text) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Tree, *args as *mut Tree);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Tree_ptr_ref(this: *mut Self, args: *mut *mut Tree) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Tree, *args);
    }
}

impl CallTargetVector {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32_ref_u32_ref(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut CallTarget, {
            let mut v_2 = rt::room!(CallTarget);
            v_2.function_index = *args;
            v_2.call_frequency_percent = *args_2;
            v_2
        });
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32_ref_u32(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut CallTarget, {
            let mut v_2 = rt::room!(CallTarget);
            v_2.function_index = *args;
            v_2.call_frequency_percent = *args_2;
            v_2
        });
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LiftoffRegister_ref(this: *mut Self, args: *mut LiftoffRegister) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffRegister, *args);
    }
}

impl SmallVector_Slot_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_5cd6(
        this: *mut Self,
        args: *const LiftoffVarState,
        args_2: *mut u32,
        args_3: *mut RegPairHalf,
        args_4: *mut i32,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut LiftoffStackSlots_Slot,
            LiftoffStackSlots_Slot::new(*args, *args_2, *args_3, *args_4),
        );
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueKind_ref_i32_ref_i32(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut i32,
        args_3: *mut i32,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new_i32(*args, *args_2, *args_3));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueKind_ref_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new(*args, *args_2));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueKind_ref_c75e(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new_LiftoffRegister(*args, *args_2, *args_3));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueKind_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new(*args, *args_2));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueKind_815e(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new_LiftoffRegister(*args, *args_2, *args_3));
    }
}

impl SmallVector_ValueType_32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueType(this: *mut Self, args: *mut ValueType) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut ValueType, *args);
    }
}

impl SmallVector_i32_2 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32_ref(this: *mut Self, args: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32_ref(this, args);
    }
}

impl SmallVector_i32_64 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32_ref(this: *mut Self, args: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32_ref(this, args);
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_UseCounterFeature(this: *mut Self, args: *mut Isolate_UseCounterFeature) {
        Self::Grow(this);
        Self::emplace_back_unchecked_UseCounterFeature(this, args);
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_usize_ref_usize(this: *mut Self, args: *mut usize, args_2: *mut usize) {
        Self::Grow(this);
        Self::emplace_back_unchecked_usize_ref_usize(this, args, args_2);
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ReplacementPart(
        this: *mut Self,
        args: *mut CompiledReplacement_ReplacementPart,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ReplacementPart(this, args);
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ContinuationRecord(this: *mut Self, args: *mut ContinuationRecord) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ContinuationRecord(this, args);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_DirectHandle_Object_ref(this: *mut Self, args: *mut DirectHandle_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandle_Object_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle_String_) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandle_String__ref(this, args);
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle_String_) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandle_String__ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_DirectHandle_String_(this: *mut Self, args: *mut DirectHandle_String_) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandle_String_(this, args);
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_DirectHandle_JSAny_ref(this: *mut Self, args: *mut DirectHandle_JSAny) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandle_JSAny_ref(this, args);
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Handle_Object_ref(this: *mut Self, args: *mut Handle_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Handle_Object_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Handle_Smi(this: *mut Self, args: *mut Handle_Smi) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Handle_Smi(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Handle_Number(this: *mut Self, args: *mut Handle_Number) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Handle_Number(this, args);
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Handle_Object_ref(this: *mut Self, args: *mut Handle_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Handle_Object_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Handle_Object(this: *mut Self, args: *mut Handle_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Handle_Object(this, args);
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_JsonString_ref_Handle_Object_ref(
        this: *mut Self,
        args: *const JsonString,
        args_2: *mut Handle_Object,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_JsonString_ref_Handle_Object_ref(this, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_JsonString(this: *mut Self, args: *mut JsonString) {
        Self::Grow(this);
        Self::emplace_back_unchecked_JsonString(this, args);
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_LocalHeap_ptr_ref(this: *mut Self, args: *mut *mut LocalHeap) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LocalHeap_ptr_ref(this, args);
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Tagged_Map_ref(this: *mut Self, args: *mut Tagged_Map) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Tagged_Map_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Tagged_Map(this: *mut Self, args: *mut Tagged_Map) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Tagged_Map(this, args);
    }
}

impl SmallVector_Edge_4 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Edge_ref(this: *mut Self, args: *mut Edge) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Edge_ref(this, args);
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Node_ptr(this: *mut Self, args: *mut *mut Node) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Node_ptr(this, args);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_TNode_Boolean(this: *mut Self, args: *mut TNode_Boolean) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TNode_Boolean(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Node_ptr_ref(this: *mut Self, args: *mut *mut Node) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Node_ptr_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Node_ptr(this: *mut Self, args: *mut *mut Node) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Node_ptr(this, args);
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Block_ptr_ref(this: *mut Self, args: *mut *mut Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Block_ptr_ref(this, args);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_OpIndex(this: *mut Self, args: *mut OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, args);
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_OpIndex_ref(this: *mut Self, args: *mut OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_OpIndex(this: *mut Self, args: *mut OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_V_Context_ref(this: *mut Self, args: *mut V_Context) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Context_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_V_Word32(this: *mut Self, args: *mut V_Word32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Word32(this, args);
    }
}

impl SmallVector_Case_16 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32_ref_Block_ptr_BranchHint_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32_ref_Block_ptr_BranchHint_ref(this, args, args_2, args_3);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32_Block_ptr_BranchHint(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32_Block_ptr_BranchHint(this, args, args_2, args_3);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_u32_ref_Block_ptr_BranchHint_ref(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u32_ref_Block_ptr_BranchHint_ref(this, args, args_2, args_3);
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Kind_ref_7758(
        this: *mut Self,
        args: *mut Simd128LoadPairDeinterleaveOp_Kind,
        args_2: *const LoadOp,
        args_3: *const LoadOp,
        args_4: *const Simd128ShuffleOp,
        args_5: *const Simd128ShuffleOp,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Kind_ref_f462(this, args, args_2, args_3, args_4, args_5);
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_OpIndex_V_Simd128_V_Simd128(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V_Simd128,
        args_3: *mut V_Simd128,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex_V_Simd128_V_Simd128(this, args, args_2, args_3);
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ShuffleWindow_ref(
        this: *mut Self,
        args: *mut WasmShuffleAnalyzer_ShuffleWindow,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ShuffleWindow_ref(this, args);
    }
}

impl SmallVector_Move_16 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_5034(this: *mut Self, args: *const ValueLocation, args_2: *mut *mut ValueNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_0dda(this, args, args_2);
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_BasicBlock_ptr_ref(this: *mut Self, args: *mut *mut BasicBlock) {
        Self::Grow(this);
        Self::emplace_back_unchecked_BasicBlock_ptr_ref(this, args);
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_CharacterRange(this: *mut Self, args: *mut CharacterRange) {
        Self::Grow(this);
        Self::emplace_back_unchecked_CharacterRange(this, args);
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Atom_ptr(this: *mut Self, args: *mut *mut Atom) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Atom_ptr(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Quantifier_ptr(this: *mut Self, args: *mut *mut Quantifier) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Quantifier_ptr(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Text_ptr_ref(this: *mut Self, args: *mut *mut Text) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Text_ptr_ref(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Tree_ptr_ref(this: *mut Self, args: *mut *mut Tree) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Tree_ptr_ref(this, args);
    }
}

impl CallTargetVector {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_u32_ref_u32_ref(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u32_ref_u32_ref(this, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_u32_ref_u32(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u32_ref_u32(this, args, args_2);
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_LiftoffRegister_ref(this: *mut Self, args: *mut LiftoffRegister) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LiftoffRegister_ref(this, args);
    }
}

impl SmallVector_Slot_8 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_db90(
        this: *mut Self,
        args: *const LiftoffVarState,
        args_2: *mut u32,
        args_3: *mut RegPairHalf,
        args_4: *mut i32,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_5cd6(this, args, args_2, args_3, args_4);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ValueKind_ref_i32_ref_i32(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut i32,
        args_3: *mut i32,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueKind_ref_i32_ref_i32(this, args, args_2, args_3);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ValueKind_ref_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueKind_ref_i32(this, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ValueKind_ref_1cd2(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueKind_ref_c75e(this, args, args_2, args_3);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ValueKind_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueKind_i32(this, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ValueKind_7fe6(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueKind_815e(this, args, args_2, args_3);
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(
        this: *mut Self,
        mut x: LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_RangeUseCount(this, &raw mut x);
    }
}

impl SmallVector_ScriptData_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: WasmEngine_LogOutstandingCodesForIsolate_ScriptData) {
        let _x = rt::guard(&raw mut x);
        Self::Grow(this);
        Self::emplace_back_unchecked_ScriptData(this, &raw mut x);
    }
}

impl SmallVector_bool_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: bool) {
        Self::Grow(this);
        Self::emplace_back_unchecked_bool(this, &raw mut x);
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *const Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_const_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *const Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_const_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *const Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_const_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *const FrameStateOp) {
        Self::Grow(this);
        Self::emplace_back_unchecked_const_FrameStateOp_ptr(this, &raw mut x);
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *const Operation) {
        Self::Grow(this);
        Self::emplace_back_unchecked_const_Operation_ptr(this, &raw mut x);
    }
}

impl SmallVector_ab9d {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *const Simd128ShuffleOp) {
        Self::Grow(this);
        Self::emplace_back_unchecked_const_Simd128ShuffleOp_ptr(this, &raw mut x);
    }
}

impl SmallVector_f64_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: f64) {
        Self::Grow(this);
        Self::emplace_back_unchecked_f64(this, &raw mut x);
    }
}

impl SmallVector_f64_64 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: f64) {
        Self::Grow(this);
        Self::emplace_back_unchecked_f64(this, &raw mut x);
    }
}

impl SmallVector_f32_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: f32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_f32(this, &raw mut x);
    }
}

impl SmallVector_i32_1 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_64 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_65d3 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: pair_const_PhiOp_ptr_const_OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_be20(this, &raw mut x);
    }
}

impl SmallVector_4fdb {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: pair_ValueNode_ptr_Field) {
        Self::Grow(this);
        Self::emplace_back_unchecked_pair_ValueNode_ptr_Field(this, &raw mut x);
    }
}

impl SmallVector_8e18 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: tuple_ValueNode_ptr_i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_tuple_ValueNode_ptr_i32(this, &raw mut x);
    }
}

impl SmallVector_u8_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u32_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u32(this, &raw mut x);
    }
}

impl SmallVector_u32_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u32(this, &raw mut x);
    }
}

impl SmallVector_usize_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: usize) {
        Self::Grow(this);
        Self::emplace_back_unchecked_usize(this, &raw mut x);
    }
}

impl SmallVector_usize_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: usize) {
        Self::Grow(this);
        Self::emplace_back_unchecked_usize(this, &raw mut x);
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Isolate_UseCounterFeature) {
        Self::Grow(this);
        Self::emplace_back_unchecked_UseCounterFeature(this, &raw mut x);
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Vector_const_u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Vector_const_u8(this, &raw mut x);
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut ParallelItem) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ParallelItem_ptr(this, &raw mut x);
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: ContinuationRecord) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ContinuationRecord(this, &raw mut x);
    }
}

impl SmallVector_119f {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: DirectHandleUnchecked_JSGeneratorObject) {
        Self::Grow(this);
        Self::emplace_back_unchecked_8380(this, &raw mut x);
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: DirectHandleUnchecked_Map) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandleUnchecked_Map(this, &raw mut x);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: DirectHandleUnchecked_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandleUnchecked_Object(this, &raw mut x);
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, x: *mut FrameSummary) {
        Self::Grow(this);
        Self::emplace_back_unchecked_FrameSummary(this, x);
    }
}

impl SmallVector_Name_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: FuncNameInferrer_Name) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Name(this, &raw mut x);
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut GCRootsProvider) {
        Self::Grow(this);
        Self::emplace_back_unchecked_GCRootsProvider_ptr(this, &raw mut x);
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Handle_Map) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Handle_Map(this, &raw mut x);
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Handle_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Handle_Object(this, &raw mut x);
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: HeapObjectReferenceType) {
        Self::Grow(this);
        Self::emplace_back_unchecked_HeapObjectReferenceType(this, &raw mut x);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: MachineRepresentation) {
        Self::Grow(this);
        Self::emplace_back_unchecked_MachineRepresentation(this, &raw mut x);
    }
}

impl SmallVector_MachineType_32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: MachineType) {
        Self::Grow(this);
        Self::emplace_back_unchecked_MachineType(this, &raw mut x);
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Parser_ExportClauseData) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ExportClauseData(this, &raw mut x);
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Tagged_HeapObject) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Tagged_HeapObject(this, &raw mut x);
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Tagged_Map) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Tagged_Map(this, &raw mut x);
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Tagged_Map) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Tagged_Map(this, &raw mut x);
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Tagged_String_) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Tagged_String_(this, &raw mut x);
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, x: *mut TranslatedFrame) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TranslatedFrame(this, x);
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: TranslatedValue) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TranslatedValue(this, &raw mut x);
    }
}

impl SmallVector_Value_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: WasmIntoJSInlinerImpl_Value) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Value(this, &raw mut x);
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut Instruction) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Instruction_ptr(this, &raw mut x);
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: InstructionOperand) {
        Self::Grow(this);
        Self::emplace_back_unchecked_InstructionOperand(this, &raw mut x);
    }
}

impl SmallVector_aa5e {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut InstructionScheduler_ScheduleGraphNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ScheduleGraphNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut InstructionScheduler_ScheduleGraphNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ScheduleGraphNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_d51e {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut InstructionScheduler_ScheduleGraphNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ScheduleGraphNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: MapRef) {
        Self::Grow(this);
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_3 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: MapRef) {
        Self::Grow(this);
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: MapRef) {
        Self::Grow(this);
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: MapRef) {
        Self::Grow(this);
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: MapRef) {
        Self::Grow(this);
        Self::emplace_back_unchecked_MapRef(this, &raw mut x);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut Node) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Node_ptr(this, &raw mut x);
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut Node) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Node_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut Block) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Block_ptr(this, &raw mut x);
    }
}

impl SmallVector_Instr_32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: FrameStateData_Instr) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Instr(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_6 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_64 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_OpIndex_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: OpIndex) {
        Self::Grow(this);
        Self::emplace_back_unchecked_OpIndex(this, &raw mut x);
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: RegisterRepresentation) {
        Self::Grow(this);
        Self::emplace_back_unchecked_RegisterRepresentation(this, &raw mut x);
    }
}

impl SmallVector_Snapshot_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: FieldValuesTable_Snapshot) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Snapshot(this, &raw mut x);
    }
}

impl SmallVector_Snapshot_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: SnapshotTable_ValueType_Snapshot) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Snapshot(this, &raw mut x);
    }
}

impl SmallVector_Type_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Type) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Type(this, &raw mut x);
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_BigInt) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_BigInt(this, &raw mut x);
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Boolean) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Boolean(this, &raw mut x);
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_HeapObject) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_HeapObject(this, &raw mut x);
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_InternalizedString) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_InternalizedString(this, &raw mut x);
    }
}

impl SmallVector_V_Map_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Map) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Map(this, &raw mut x);
    }
}

impl SmallVector_V_Object_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Object(this, &raw mut x);
    }
}

impl SmallVector_V_Object_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Object) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Object(this, &raw mut x);
    }
}

impl SmallVector_V_Smi_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Smi) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Smi(this, &raw mut x);
    }
}

impl SmallVector_V_String__2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_String_) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_String_(this, &raw mut x);
    }
}

impl SmallVector_8784 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_4d42) {
        Self::Grow(this);
        Self::emplace_back_unchecked_b86f(this, &raw mut x);
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Union_HeapNumber_Undefined) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Union_HeapNumber_Undefined(this, &raw mut x);
    }
}

impl SmallVector_223d {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Union_Smi_HeapNumber_Undefined) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Union_Smi_HeapNumber_Undefined(this, &raw mut x);
    }
}

impl SmallVector_V_Number_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Number) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Number(this, &raw mut x);
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_WasmFuncRef) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_WasmFuncRef(this, &raw mut x);
    }
}

impl SmallVector_V_Any_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Any) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Any(this, &raw mut x);
    }
}

impl SmallVector_V_Float64_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Float64) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Float64(this, &raw mut x);
    }
}

impl SmallVector_V_Word32_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Word32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Word32(this, &raw mut x);
    }
}

impl SmallVector_V_Word64_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: V_Word64) {
        Self::Grow(this);
        Self::emplace_back_unchecked_V_Word64(this, &raw mut x);
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: WasmShuffleAnalyzer_NarrowShuffleCandidate) {
        Self::Grow(this);
        Self::emplace_back_unchecked_NarrowShuffleCandidate(this, &raw mut x);
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut BasicBlock) {
        Self::Grow(this);
        Self::emplace_back_unchecked_BasicBlock_ptr(this, &raw mut x);
    }
}

impl SmallVector_5b23 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut InlinedAllocation) {
        Self::Grow(this);
        Self::emplace_back_unchecked_InlinedAllocation_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_58f6_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_58f6_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_0f6e_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_0f6e_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_u32_AvailableExpression_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_u32_AvailableExpression_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_PropertyKey_959f_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_PropertyKey_959f_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut ValueNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut ValueNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueNode_ptr(this, &raw mut x);
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Interval) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Interval(this, &raw mut x);
    }
}

impl SmallVector_ValueType_32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: ValueType) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueType(this, &raw mut x);
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_097e((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_de54((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_4210((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ScriptData_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_ScriptData_ptr_ScriptData_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_bool_ptr_bool_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_bool_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_bool_ptr_bool_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i8_128 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i8_ptr_i8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_aa8f8(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_aa8f8(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_aa8f8(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_c6e0((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_e532((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ab9d {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_1be6((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_88f4((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_f64_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f64_ptr_f64_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_f64_64 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f64_ptr_f64_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_f32_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f32_ptr_f32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_1 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_64 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_65d3 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_4ab1((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_e007((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_4fdb {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_749b((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_8e18 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_6b38((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_64 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u32_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u32_ptr_u32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u32_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u32_ptr_u32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_usize_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_usize_ptr_usize_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_usize_32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_usize_ptr_usize_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_usize_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_usize_ptr_usize_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2624((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2624((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_b3dd((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_bf48((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_ec5a((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_01c4((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_a3e1((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_119f {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_76a7((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_dc8e((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_42cf((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_42cf((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_e4cf((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_cf9f((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_FrameSummary_ptr_e2f6((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Name_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Name_ptr_Name_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_13d0((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Handle_Map_ptr_Handle_Map_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2db6((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2db6((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2db6((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f010((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_JsonProperty_ptr_ba54((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Label_ptr_ptr_Label_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_b1a8((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_86a2((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MachineType_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_MachineType_ptr_MachineType_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2b53((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_3638((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Tagged_Map_ptr_Tagged_Map_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_266f((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_0aff((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_8d75((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Value_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_24fa2(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Edge_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Edge_ptr_Edge_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_ac0c((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_5b6e((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_aa5e {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_b8a7((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_b8a7((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_d51e {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_b8a7((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MapRef_1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_MapRef_ptr_MapRef_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_MapRef_ptr_MapRef_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MapRef_3 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_MapRef_ptr_MapRef_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_MapRef_ptr_MapRef_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MapRef_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_MapRef_ptr_MapRef_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_MapRef_ptr_MapRef_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Node_ptr_ptr_Node_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Node_ptr_ptr_Node_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Node_ptr_ptr_Node_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Node_ptr_ptr_Node_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Node_ptr_ptr_Node_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Node_ptr_ptr_Node_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Node_ptr_ptr_Node_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_d4671(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_d4671(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_d4671(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_d4671(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_263_d4671(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Instr_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Instr_ptr_Instr_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_3947((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_3947((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_6 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_64 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_OpIndex_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_OpIndex_ptr_OpIndex_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_1cfd((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Snapshot_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_263_d151e(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Snapshot_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_263_28cb5(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Case_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Case_ptr_Case_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Type_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Type_ptr_Type_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_BigInt_ptr_V_BigInt_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Boolean_ptr_V_Boolean_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_HeapObject_ptr_72ee((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_1bd9((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Map_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Map_ptr_V_Map_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Object_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Object_ptr_V_Object_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Object_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Object_ptr_V_Object_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Smi_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Smi_ptr_V_Smi_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_String__2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_String__ptr_V_String__ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_8784 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_3d3f((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_5dfd((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_223d {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_8713((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Number_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Number_ptr_V_Number_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_add5((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Any_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Any_ptr_V_Any_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Float64_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Float64_ptr_V_Float64_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Word32_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Word32_ptr_V_Word32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_V_Word64_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_V_Word64_ptr_V_Word64_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_d392((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_DotCandidate_ptr_b792((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_fbcc((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_1c34((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Move_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Move_ptr_Move_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_130a((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_130a((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_8803((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_5b23 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_c022((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_155c((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_547e((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_93c8((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_b912((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_811d((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_d44d((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_60a8((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_9c27((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_2651((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2999((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_bdcc((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_eefd((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f62b((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_20f7((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_20f7((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_9307((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Interval_ptr_Interval_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Tree_ptr_ptr_Tree_ptr_ptr((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0f6b7(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0f6b7(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0f6b7(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl CallTargetVector {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_CallTarget_ptr_CallTarget_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_Value_ptr_Value_ptr_Value_ptr_Value_ptr_Value_ptr_263_0346d(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_6e55((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Slot_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Slot_ptr_Slot_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_ac8b((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ValueType_32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_ValueType_ptr_ValueType_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_ValueType_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_ValueType_ptr_ValueType_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        __Cr_allocator_DecodedLocalEntry_4b28a::allocate(
            this as *mut __Cr_allocator_DecodedLocalEntry_4b28a,
            number_of_elements,
        )
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        __Cr_allocator_DecodedLocalEntry_92a36::allocate(
            this as *mut __Cr_allocator_DecodedLocalEntry_92a36,
            number_of_elements,
        )
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
        ZoneAllocator_RangeUseCount::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
        allocator_ScriptData::allocate(this as *mut allocator_ScriptData, number_of_elements)
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut bool {
        ZoneBoolAllocator::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut bool {
        allocator_bool::allocate(this as *mut allocator_bool, number_of_elements)
    }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i8 {
        allocator_i8::__Cr_allocate_usize_c8ef6(this as *mut allocator_i8, number_of_elements)
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *const Block {
        allocator_const_Block_ptr::allocate(this as *mut allocator_const_Block_ptr, number_of_elements)
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *const Block {
        allocator_const_Block_ptr::allocate(this as *mut allocator_const_Block_ptr, number_of_elements)
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *const Block {
        allocator_const_Block_ptr::allocate(this as *mut allocator_const_Block_ptr, number_of_elements)
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *const FrameStateOp {
        allocator_const_FrameStateOp_ptr::allocate(this as *mut allocator_const_FrameStateOp_ptr, number_of_elements)
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *const Operation {
        allocator_const_Operation_ptr::allocate(this as *mut allocator_const_Operation_ptr, number_of_elements)
    }
}

impl SmallVector_ab9d {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *const Simd128ShuffleOp {
        ZoneAllocator_const_Simd128ShuffleOp_ptr::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *const BasicBlock {
        allocator_const_BasicBlock_ptr::allocate(this as *mut allocator_const_BasicBlock_ptr, number_of_elements)
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut f64 {
        allocator_f64::allocate(this as *mut allocator_f64, number_of_elements)
    }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut f64 {
        allocator_f64::allocate(this as *mut allocator_f64, number_of_elements)
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut f32 {
        allocator_f32::allocate(this as *mut allocator_f32, number_of_elements)
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut pair_const_PhiOp_ptr_const_OpIndex {
        allocator_8dc3::allocate(this as *mut allocator_8dc3, number_of_elements)
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut pair_InstanceType_MapRef {
        allocator_pair_InstanceType_MapRef::allocate(
            this as *mut allocator_pair_InstanceType_MapRef,
            number_of_elements,
        )
    }
}

impl SmallVector_4fdb {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut pair_ValueNode_ptr_Field {
        ZoneAllocator_pair_ValueNode_ptr_Field::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut tuple_ValueNode_ptr_i32 {
        ZoneAllocator_tuple_ValueNode_ptr_i32::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u32 {
        allocator_u32::allocate(this as *mut allocator_u32, number_of_elements)
    }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u32 {
        allocator_u32::allocate(this as *mut allocator_u32, number_of_elements)
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut usize {
        allocator_usize::__Cr_allocate_usize_2e870(this as *mut allocator_usize, number_of_elements)
    }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut usize {
        allocator_usize::__Cr_allocate_usize_2e870(this as *mut allocator_usize, number_of_elements)
    }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut usize {
        allocator_usize::__Cr_allocate_usize_2e870(this as *mut allocator_usize, number_of_elements)
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Isolate_UseCounterFeature {
        allocator_UseCounterFeature::allocate(this as *mut allocator_UseCounterFeature, number_of_elements)
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Isolate_UseCounterFeature {
        allocator_UseCounterFeature::allocate(this as *mut allocator_UseCounterFeature, number_of_elements)
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut AddressRegion {
        allocator_AddressRegion::allocate(this as *mut allocator_AddressRegion, number_of_elements)
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Vector_const_u8 {
        allocator_Vector_const_u8::allocate(this as *mut allocator_Vector_const_u8, number_of_elements)
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut ParallelItem {
        allocator_ParallelItem_ptr::allocate(this as *mut allocator_ParallelItem_ptr, number_of_elements)
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut CompiledReplacement_ReplacementPart {
        allocator_ReplacementPart::allocate(this as *mut allocator_ReplacementPart, number_of_elements)
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut ContinuationRecord {
        allocator_ContinuationRecord::allocate(this as *mut allocator_ContinuationRecord, number_of_elements)
    }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut DirectHandleUnchecked_JSGeneratorObject {
        allocator_9194::allocate(this as *mut allocator_9194, number_of_elements)
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut DirectHandleUnchecked_Map {
        allocator_DirectHandleUnchecked_Map::allocate(
            this as *mut allocator_DirectHandleUnchecked_Map,
            number_of_elements,
        )
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut DirectHandleUnchecked_Object {
        allocator_DirectHandleUnchecked_Object::allocate(
            this as *mut allocator_DirectHandleUnchecked_Object,
            number_of_elements,
        )
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut DirectHandleUnchecked_Object {
        allocator_DirectHandleUnchecked_Object::allocate(
            this as *mut allocator_DirectHandleUnchecked_Object,
            number_of_elements,
        )
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut DirectHandleUnchecked_String_ {
        allocator_DirectHandleUnchecked_String_::allocate(
            this as *mut allocator_DirectHandleUnchecked_String_,
            number_of_elements,
        )
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut DirectHandleUnchecked_JSAny {
        allocator_DirectHandleUnchecked_JSAny::allocate(
            this as *mut allocator_DirectHandleUnchecked_JSAny,
            number_of_elements,
        )
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut FrameSummary {
        allocator_FrameSummary::allocate(this as *mut allocator_FrameSummary, number_of_elements)
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut FuncNameInferrer_Name {
        allocator_Name::allocate(this as *mut allocator_Name, number_of_elements)
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut GCRootsProvider {
        allocator_GCRootsProvider_ptr::allocate(this as *mut allocator_GCRootsProvider_ptr, number_of_elements)
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Handle_Map {
        allocator_Handle_Map::allocate(this as *mut allocator_Handle_Map, number_of_elements)
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Handle_Object {
        allocator_Handle_Object::allocate(this as *mut allocator_Handle_Object, number_of_elements)
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Handle_Object {
        allocator_Handle_Object::allocate(this as *mut allocator_Handle_Object, number_of_elements)
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Handle_Object {
        allocator_Handle_Object::allocate(this as *mut allocator_Handle_Object, number_of_elements)
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut HeapObjectReferenceType {
        allocator_HeapObjectReferenceType::allocate(this as *mut allocator_HeapObjectReferenceType, number_of_elements)
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut JsonProperty {
        allocator_JsonProperty::allocate(this as *mut allocator_JsonProperty, number_of_elements)
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Label {
        allocator_Label_ptr::allocate(this as *mut allocator_Label_ptr, number_of_elements)
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut LocalHeap {
        allocator_LocalHeap_ptr::allocate(this as *mut allocator_LocalHeap_ptr, number_of_elements)
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MachineRepresentation {
        allocator_MachineRepresentation::allocate(this as *mut allocator_MachineRepresentation, number_of_elements)
    }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MachineType {
        allocator_MachineType::allocate(this as *mut allocator_MachineType, number_of_elements)
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Parser_ExportClauseData {
        ZoneAllocator_ExportClauseData::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Tagged_HeapObject {
        allocator_Tagged_HeapObject::allocate(this as *mut allocator_Tagged_HeapObject, number_of_elements)
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Tagged_Map {
        allocator_Tagged_Map::allocate(this as *mut allocator_Tagged_Map, number_of_elements)
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Tagged_Map {
        allocator_Tagged_Map::allocate(this as *mut allocator_Tagged_Map, number_of_elements)
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Tagged_String_ {
        allocator_Tagged_String_::allocate(this as *mut allocator_Tagged_String_, number_of_elements)
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut TranslatedFrame {
        allocator_TranslatedFrame::allocate(this as *mut allocator_TranslatedFrame, number_of_elements)
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut TranslatedValue {
        allocator_TranslatedValue::allocate(this as *mut allocator_TranslatedValue, number_of_elements)
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmIntoJSInlinerImpl_Value {
        __Cr_allocator_Value_e8fa6::allocate(this as *mut __Cr_allocator_Value_e8fa6, number_of_elements)
    }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Edge {
        __Cr_allocator_Edge_0b36a::allocate(this as *mut __Cr_allocator_Edge_0b36a, number_of_elements)
    }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Instruction {
        ZoneAllocator_Instruction_ptr::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut InstructionOperand {
        allocator_InstructionOperand::allocate(this as *mut allocator_InstructionOperand, number_of_elements)
    }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        ZoneAllocator_ScheduleGraphNode_ptr::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        allocator_ScheduleGraphNode_ptr::allocate(this as *mut allocator_ScheduleGraphNode_ptr, number_of_elements)
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        ZoneAllocator_ScheduleGraphNode_ptr::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MapRef {
        allocator_MapRef::allocate(this as *mut allocator_MapRef, number_of_elements)
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MapRef {
        ZoneAllocator_MapRef::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MapRef {
        allocator_MapRef::allocate(this as *mut allocator_MapRef, number_of_elements)
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MapRef {
        ZoneAllocator_MapRef::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MapRef {
        allocator_MapRef::allocate(this as *mut allocator_MapRef, number_of_elements)
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MapRef {
        ZoneAllocator_MapRef::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Node {
        __Cr_allocator_Node_ptr_7b282::allocate(this as *mut __Cr_allocator_Node_ptr_7b282, number_of_elements)
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Node {
        __Cr_allocator_Node_ptr_7b282::allocate(this as *mut __Cr_allocator_Node_ptr_7b282, number_of_elements)
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Node {
        __Cr_allocator_Node_ptr_7b282::allocate(this as *mut __Cr_allocator_Node_ptr_7b282, number_of_elements)
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Node {
        __Cr_allocator_Node_ptr_7b282::allocate(this as *mut __Cr_allocator_Node_ptr_7b282, number_of_elements)
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Node {
        __Cr_allocator_Node_ptr_7b282::allocate(this as *mut __Cr_allocator_Node_ptr_7b282, number_of_elements)
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Node {
        __Cr_allocator_Node_ptr_7b282::allocate(this as *mut __Cr_allocator_Node_ptr_7b282, number_of_elements)
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Node {
        __Cr_allocator_Node_ptr_7b282::allocate(this as *mut __Cr_allocator_Node_ptr_7b282, number_of_elements)
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Block {
        ZoneAllocator_Block_ptr::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Block {
        __Cr_allocator_Block_ptr_8552e::allocate(this as *mut __Cr_allocator_Block_ptr_8552e, number_of_elements)
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Block {
        __Cr_allocator_Block_ptr_8552e::allocate(this as *mut __Cr_allocator_Block_ptr_8552e, number_of_elements)
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Block {
        __Cr_allocator_Block_ptr_8552e::allocate(this as *mut __Cr_allocator_Block_ptr_8552e, number_of_elements)
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Block {
        __Cr_allocator_Block_ptr_8552e::allocate(this as *mut __Cr_allocator_Block_ptr_8552e, number_of_elements)
    }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut FrameStateData_Instr {
        allocator_Instr::allocate(this as *mut allocator_Instr, number_of_elements)
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MemoryRepresentation {
        allocator_MemoryRepresentation::allocate(this as *mut allocator_MemoryRepresentation, number_of_elements)
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut MemoryRepresentation {
        allocator_MemoryRepresentation::allocate(this as *mut allocator_MemoryRepresentation, number_of_elements)
    }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        ZoneAllocator_OpIndex::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        ZoneAllocator_OpIndex::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut OpIndex {
        allocator_OpIndex::allocate(this as *mut allocator_OpIndex, number_of_elements)
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut RegisterRepresentation {
        allocator_RegisterRepresentation::allocate(this as *mut allocator_RegisterRepresentation, number_of_elements)
    }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut FieldValuesTable_Snapshot {
        __Cr_allocator_Snapshot_1e65d::allocate(this as *mut __Cr_allocator_Snapshot_1e65d, number_of_elements)
    }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut SnapshotTable_ValueType_Snapshot {
        __Cr_allocator_Snapshot_f2109::allocate(this as *mut __Cr_allocator_Snapshot_f2109, number_of_elements)
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut SwitchOp_Case {
        allocator_Case::allocate(this as *mut allocator_Case, number_of_elements)
    }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Type {
        __Cr_allocator_Type_cca13::allocate(this as *mut __Cr_allocator_Type_cca13, number_of_elements)
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_BigInt {
        allocator_V_BigInt::allocate(this as *mut allocator_V_BigInt, number_of_elements)
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Boolean {
        allocator_V_Boolean::allocate(this as *mut allocator_V_Boolean, number_of_elements)
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_HeapObject {
        allocator_V_HeapObject::allocate(this as *mut allocator_V_HeapObject, number_of_elements)
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_InternalizedString {
        allocator_V_InternalizedString::allocate(this as *mut allocator_V_InternalizedString, number_of_elements)
    }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Map {
        allocator_V_Map::allocate(this as *mut allocator_V_Map, number_of_elements)
    }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Object {
        allocator_V_Object::allocate(this as *mut allocator_V_Object, number_of_elements)
    }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Object {
        allocator_V_Object::allocate(this as *mut allocator_V_Object, number_of_elements)
    }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Smi {
        allocator_V_Smi::allocate(this as *mut allocator_V_Smi, number_of_elements)
    }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_String_ {
        allocator_V_String_::allocate(this as *mut allocator_V_String_, number_of_elements)
    }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_4d42 {
        allocator_1afe::allocate(this as *mut allocator_1afe, number_of_elements)
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut V_Union_HeapNumber_Undefined {
        allocator_V_Union_HeapNumber_Undefined::allocate(
            this as *mut allocator_V_Union_HeapNumber_Undefined,
            number_of_elements,
        )
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut V_Union_Smi_HeapNumber_Undefined {
        allocator_V_Union_Smi_HeapNumber_Undefined::allocate(
            this as *mut allocator_V_Union_Smi_HeapNumber_Undefined,
            number_of_elements,
        )
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Number {
        allocator_V_Number::allocate(this as *mut allocator_V_Number, number_of_elements)
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_WasmFuncRef {
        allocator_V_WasmFuncRef::allocate(this as *mut allocator_V_WasmFuncRef, number_of_elements)
    }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Any {
        allocator_V_Any::allocate(this as *mut allocator_V_Any, number_of_elements)
    }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Float64 {
        allocator_V_Float64::allocate(this as *mut allocator_V_Float64, number_of_elements)
    }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Word32 {
        allocator_V_Word32::allocate(this as *mut allocator_V_Word32, number_of_elements)
    }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut V_Word64 {
        allocator_V_Word64::allocate(this as *mut allocator_V_Word64, number_of_elements)
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
        allocator_DeinterleaveLoadCandidate::allocate(
            this as *mut allocator_DeinterleaveLoadCandidate,
            number_of_elements,
        )
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmShuffleAnalyzer_DotCandidate {
        allocator_DotCandidate::allocate(this as *mut allocator_DotCandidate, number_of_elements)
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmShuffleAnalyzer_NarrowShuffleCandidate {
        allocator_NarrowShuffleCandidate::allocate(this as *mut allocator_NarrowShuffleCandidate, number_of_elements)
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
        ZoneAllocator_ShuffleWindow::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut ExceptionHandlerTrampolineBuilder_Move {
        allocator_Move::allocate(this as *mut allocator_Move, number_of_elements)
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut BasicBlock {
        __Cr_allocator_BasicBlock_ptr_c2c1c::allocate(
            this as *mut __Cr_allocator_BasicBlock_ptr_c2c1c,
            number_of_elements,
        )
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut BasicBlock {
        internal_ZoneAllocator_BasicBlock_ptr_34ff7::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut ControlNode {
        allocator_ControlNode_ptr::allocate(this as *mut allocator_ControlNode_ptr, number_of_elements)
    }
}

impl SmallVector_5b23 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut InlinedAllocation {
        ZoneAllocator_InlinedAllocation_ptr::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut KnaMap_58f6_LeafNode {
        __Cr_allocator_LeafNode_ptr_96a79::allocate(this as *mut __Cr_allocator_LeafNode_ptr_96a79, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_58f6_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_84df5::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_84df5,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut KnaMap_0f6e_LeafNode {
        __Cr_allocator_LeafNode_ptr_6f966::allocate(this as *mut __Cr_allocator_LeafNode_ptr_6f966, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_03dd8::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_03dd8,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
        __Cr_allocator_LeafNode_ptr_cf861::allocate(this as *mut __Cr_allocator_LeafNode_ptr_cf861, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_b6405::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_b6405,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
        __Cr_allocator_LeafNode_ptr_fba1c::allocate(this as *mut __Cr_allocator_LeafNode_ptr_fba1c, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_f9663::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_f9663,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        __Cr_allocator_LeafNode_ptr_97afb::allocate(this as *mut __Cr_allocator_LeafNode_ptr_97afb, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_db114::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_db114,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        __Cr_allocator_LeafNode_ptr_e4276::allocate(this as *mut __Cr_allocator_LeafNode_ptr_e4276, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_28a34::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_28a34,
            number_of_elements,
        )
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
        allocator_UntaggingKind::allocate(this as *mut allocator_UntaggingKind, number_of_elements)
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut ValueNode {
        allocator_ValueNode_ptr::allocate(this as *mut allocator_ValueNode_ptr, number_of_elements)
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut ValueNode {
        allocator_ValueNode_ptr::allocate(this as *mut allocator_ValueNode_ptr, number_of_elements)
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut CharacterRange {
        allocator_CharacterRange::allocate(this as *mut allocator_CharacterRange, number_of_elements)
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Interval {
        ZoneAllocator_Interval::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut Tree {
        ZoneAllocator_Tree_ptr::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Value {
        ZoneAllocator_Value::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Value {
        ZoneAllocator_Value::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Value {
        __Cr_allocator_Value_12880::allocate(this as *mut __Cr_allocator_Value_12880, number_of_elements)
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut CallTarget {
        allocator_CallTarget::allocate(this as *mut allocator_CallTarget, number_of_elements)
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut ConstantExpressionInterface_Value {
        __Cr_allocator_Value_b2e8c::allocate(this as *mut __Cr_allocator_Value_b2e8c, number_of_elements)
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut LiftoffRegister {
        allocator_LiftoffRegister::allocate(this as *mut allocator_LiftoffRegister, number_of_elements)
    }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut LiftoffStackSlots_Slot {
        allocator_Slot::allocate(this as *mut allocator_Slot, number_of_elements)
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut LiftoffVarState {
        ZoneAllocator_LiftoffVarState::allocate(&raw mut (*this).allocator_, number_of_elements)
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut ValueType {
        allocator_ValueType::allocate(this as *mut allocator_ValueType, number_of_elements)
    }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut ValueType {
        allocator_ValueType::allocate(this as *mut allocator_ValueType, number_of_elements)
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ScriptData_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_bool_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i8_128 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_f64_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_f64_64 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_f32_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_1 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_64 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_65d3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_64 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u32_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u32_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_usize_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_usize_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_usize_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_119f {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Name_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_MachineType_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Value_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Edge_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_MapRef_1 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_MapRef_3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_MapRef_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Instr_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_1 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_6 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_64 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_OpIndex_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Snapshot_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Snapshot_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Case_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Type_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Map_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Object_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Object_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Smi_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_String__2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_8784 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_223d {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Number_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Any_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Float64_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Word32_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_V_Word64_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DotCandidate_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DeinterleaveLoad_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Move_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl CallTargetVector {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Slot_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ValueType_32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_ValueType_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_DecodedLocalEntry_4b28a::deallocate(
                this as *mut __Cr_allocator_DecodedLocalEntry_4b28a,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_DecodedLocalEntry_92a36::deallocate(
                this as *mut __Cr_allocator_DecodedLocalEntry_92a36,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ScriptData_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        destroy_ScriptData_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator_ScriptData::deallocate(
                this as *mut allocator_ScriptData,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_bool_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_bool::deallocate(
                this as *mut allocator_bool,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i8_128 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i8::__Cr_deallocate_i8_ptr_usize_6dfd0(
                this as *mut allocator_i8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_const_Block_ptr::deallocate(
                this as *mut allocator_const_Block_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_const_Block_ptr::deallocate(
                this as *mut allocator_const_Block_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_const_Block_ptr::deallocate(
                this as *mut allocator_const_Block_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_const_FrameStateOp_ptr::deallocate(
                this as *mut allocator_const_FrameStateOp_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_const_Operation_ptr::deallocate(
                this as *mut allocator_const_Operation_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_const_BasicBlock_ptr::deallocate(
                this as *mut allocator_const_BasicBlock_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_f64_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_f64::deallocate(
                this as *mut allocator_f64,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_f64_64 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_f64::deallocate(
                this as *mut allocator_f64,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_f32_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_f32::deallocate(
                this as *mut allocator_f32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_1 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_64 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_65d3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_8dc3::deallocate(
                this as *mut allocator_8dc3,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_pair_InstanceType_MapRef::deallocate(
                this as *mut allocator_pair_InstanceType_MapRef,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_64 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u32_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u32::deallocate(
                this as *mut allocator_u32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u32_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u32::deallocate(
                this as *mut allocator_u32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_usize_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_usize::__Cr_deallocate_usize_ptr_usize_e158a(
                this as *mut allocator_usize,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_usize_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_usize::__Cr_deallocate_usize_ptr_usize_e158a(
                this as *mut allocator_usize,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_usize_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_usize::__Cr_deallocate_usize_ptr_usize_e158a(
                this as *mut allocator_usize,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_UseCounterFeature::deallocate(
                this as *mut allocator_UseCounterFeature,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_UseCounterFeature::deallocate(
                this as *mut allocator_UseCounterFeature,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_AddressRegion::deallocate(
                this as *mut allocator_AddressRegion,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Vector_const_u8::deallocate(
                this as *mut allocator_Vector_const_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ParallelItem_ptr::deallocate(
                this as *mut allocator_ParallelItem_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ReplacementPart::deallocate(
                this as *mut allocator_ReplacementPart,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ContinuationRecord::deallocate(
                this as *mut allocator_ContinuationRecord,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_119f {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_9194::deallocate(
                this as *mut allocator_9194,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DirectHandleUnchecked_Map::deallocate(
                this as *mut allocator_DirectHandleUnchecked_Map,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DirectHandleUnchecked_Object::deallocate(
                this as *mut allocator_DirectHandleUnchecked_Object,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DirectHandleUnchecked_Object::deallocate(
                this as *mut allocator_DirectHandleUnchecked_Object,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DirectHandleUnchecked_String_::deallocate(
                this as *mut allocator_DirectHandleUnchecked_String_,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DirectHandleUnchecked_JSAny::deallocate(
                this as *mut allocator_DirectHandleUnchecked_JSAny,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        destroy_FrameSummary_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator_FrameSummary::deallocate(
                this as *mut allocator_FrameSummary,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Name_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Name::deallocate(
                this as *mut allocator_Name,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_GCRootsProvider_ptr::deallocate(
                this as *mut allocator_GCRootsProvider_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Handle_Map::deallocate(
                this as *mut allocator_Handle_Map,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Handle_Object::deallocate(
                this as *mut allocator_Handle_Object,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Handle_Object::deallocate(
                this as *mut allocator_Handle_Object,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Handle_Object::deallocate(
                this as *mut allocator_Handle_Object,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_HeapObjectReferenceType::deallocate(
                this as *mut allocator_HeapObjectReferenceType,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_JsonProperty::deallocate(
                this as *mut allocator_JsonProperty,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Label_ptr::deallocate(
                this as *mut allocator_Label_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_LocalHeap_ptr::deallocate(
                this as *mut allocator_LocalHeap_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_MachineRepresentation::deallocate(
                this as *mut allocator_MachineRepresentation,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_MachineType_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_MachineType::deallocate(
                this as *mut allocator_MachineType,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Tagged_HeapObject::deallocate(
                this as *mut allocator_Tagged_HeapObject,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Tagged_Map::deallocate(
                this as *mut allocator_Tagged_Map,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Tagged_Map::deallocate(
                this as *mut allocator_Tagged_Map,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Tagged_String_::deallocate(
                this as *mut allocator_Tagged_String_,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        destroy_TranslatedFrame_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator_TranslatedFrame::deallocate(
                this as *mut allocator_TranslatedFrame,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_TranslatedValue::deallocate(
                this as *mut allocator_TranslatedValue,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Value_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Value_e8fa6::deallocate(
                this as *mut __Cr_allocator_Value_e8fa6,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Edge_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Edge_0b36a::deallocate(
                this as *mut __Cr_allocator_Edge_0b36a,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_InstructionOperand::deallocate(
                this as *mut allocator_InstructionOperand,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ScheduleGraphNode_ptr::deallocate(
                this as *mut allocator_ScheduleGraphNode_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_MapRef_1 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_MapRef::deallocate(
                this as *mut allocator_MapRef,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_MapRef_3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_MapRef::deallocate(
                this as *mut allocator_MapRef,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_MapRef_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_MapRef::deallocate(
                this as *mut allocator_MapRef,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Node_ptr_7b282::deallocate(
                this as *mut __Cr_allocator_Node_ptr_7b282,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Node_ptr_7b282::deallocate(
                this as *mut __Cr_allocator_Node_ptr_7b282,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Node_ptr_7b282::deallocate(
                this as *mut __Cr_allocator_Node_ptr_7b282,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Node_ptr_7b282::deallocate(
                this as *mut __Cr_allocator_Node_ptr_7b282,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Node_ptr_7b282::deallocate(
                this as *mut __Cr_allocator_Node_ptr_7b282,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Node_ptr_7b282::deallocate(
                this as *mut __Cr_allocator_Node_ptr_7b282,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Node_ptr_7b282::deallocate(
                this as *mut __Cr_allocator_Node_ptr_7b282,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Block_ptr_8552e::deallocate(
                this as *mut __Cr_allocator_Block_ptr_8552e,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Block_ptr_8552e::deallocate(
                this as *mut __Cr_allocator_Block_ptr_8552e,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Block_ptr_8552e::deallocate(
                this as *mut __Cr_allocator_Block_ptr_8552e,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Block_ptr_8552e::deallocate(
                this as *mut __Cr_allocator_Block_ptr_8552e,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Instr_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Instr::deallocate(
                this as *mut allocator_Instr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_MemoryRepresentation::deallocate(
                this as *mut allocator_MemoryRepresentation,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_MemoryRepresentation::deallocate(
                this as *mut allocator_MemoryRepresentation,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_1 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_6 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_64 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_OpIndex_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_OpIndex::deallocate(
                this as *mut allocator_OpIndex,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_RegisterRepresentation::deallocate(
                this as *mut allocator_RegisterRepresentation,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Snapshot_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Snapshot_1e65d::deallocate(
                this as *mut __Cr_allocator_Snapshot_1e65d,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Snapshot_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Snapshot_f2109::deallocate(
                this as *mut __Cr_allocator_Snapshot_f2109,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Case_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Case::deallocate(
                this as *mut allocator_Case,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Type_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Type_cca13::deallocate(
                this as *mut __Cr_allocator_Type_cca13,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_BigInt::deallocate(
                this as *mut allocator_V_BigInt,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Boolean::deallocate(
                this as *mut allocator_V_Boolean,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_HeapObject::deallocate(
                this as *mut allocator_V_HeapObject,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_InternalizedString::deallocate(
                this as *mut allocator_V_InternalizedString,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Map_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Map::deallocate(
                this as *mut allocator_V_Map,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Object_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Object::deallocate(
                this as *mut allocator_V_Object,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Object_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Object::deallocate(
                this as *mut allocator_V_Object,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Smi_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Smi::deallocate(
                this as *mut allocator_V_Smi,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_String__2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_String_::deallocate(
                this as *mut allocator_V_String_,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_8784 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_1afe::deallocate(
                this as *mut allocator_1afe,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Union_HeapNumber_Undefined::deallocate(
                this as *mut allocator_V_Union_HeapNumber_Undefined,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_223d {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Union_Smi_HeapNumber_Undefined::deallocate(
                this as *mut allocator_V_Union_Smi_HeapNumber_Undefined,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Number_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Number::deallocate(
                this as *mut allocator_V_Number,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_WasmFuncRef::deallocate(
                this as *mut allocator_V_WasmFuncRef,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Any_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Any::deallocate(
                this as *mut allocator_V_Any,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Float64_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Float64::deallocate(
                this as *mut allocator_V_Float64,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Word32_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Word32::deallocate(
                this as *mut allocator_V_Word32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_V_Word64_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_V_Word64::deallocate(
                this as *mut allocator_V_Word64,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DeinterleaveLoadCandidate::deallocate(
                this as *mut allocator_DeinterleaveLoadCandidate,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DotCandidate::deallocate(
                this as *mut allocator_DotCandidate,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DotCandidate_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DotCandidate::deallocate(
                this as *mut allocator_DotCandidate,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_NarrowShuffleCandidate::deallocate(
                this as *mut allocator_NarrowShuffleCandidate,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DeinterleaveLoad_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DeinterleaveLoad::deallocate(
                this as *mut allocator_DeinterleaveLoad,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DeinterleaveLoadShuffle::deallocate(
                this as *mut allocator_DeinterleaveLoadShuffle,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Move_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Move::deallocate(
                this as *mut allocator_Move,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_BasicBlock_ptr_c2c1c::deallocate(
                this as *mut __Cr_allocator_BasicBlock_ptr_c2c1c,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ControlNode_ptr::deallocate(
                this as *mut allocator_ControlNode_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_96a79::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_96a79,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_84df5::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_84df5,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_6f966::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_6f966,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_03dd8::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_03dd8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_cf861::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_cf861,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_b6405::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_b6405,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_fba1c::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_fba1c,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_f9663::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_f9663,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_97afb::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_97afb,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_db114::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_db114,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_e4276::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_e4276,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_28a34::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_28a34,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_UntaggingKind::deallocate(
                this as *mut allocator_UntaggingKind,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ValueNode_ptr::deallocate(
                this as *mut allocator_ValueNode_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ValueNode_ptr::deallocate(
                this as *mut allocator_ValueNode_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_CharacterRange::deallocate(
                this as *mut allocator_CharacterRange,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Value_12880::deallocate(
                this as *mut __Cr_allocator_Value_12880,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl CallTargetVector {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_CallTarget::deallocate(
                this as *mut allocator_CallTarget,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_Value_b2e8c::deallocate(
                this as *mut __Cr_allocator_Value_b2e8c,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_LiftoffRegister::deallocate(
                this as *mut allocator_LiftoffRegister,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Slot_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Slot::deallocate(
                this as *mut allocator_Slot,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ValueType_32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ValueType::deallocate(
                this as *mut allocator_ValueType,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_ValueType_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_ValueType::deallocate(
                this as *mut allocator_ValueType,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_const_Block_ptr_4 {
    // Clear and go back to inline storage. Dynamic storage is *not* freed. For
    // internal use only.
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        if !Self::is_big(this) {}
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        if !Self::is_big(this) {}
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        if !Self::is_big(this) {
            destroy_FrameSummary_ptr((*this).begin_, (*this).end_);
        }
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry
            != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry
            != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmEngine_LogOutstandingCodesForIsolate_ScriptData
            != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const bool != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *const Block != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *const Block != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *const Block != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *const FrameStateOp != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *const Operation != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *const BasicBlock != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const f64 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const f64 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const f32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const pair_const_PhiOp_ptr_const_OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const pair_InstanceType_MapRef != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const tuple_ValueNode_ptr_i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const usize != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const usize != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const usize != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Isolate_UseCounterFeature != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Isolate_UseCounterFeature != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const AddressRegion != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Vector_const_u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut ParallelItem != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const CompiledReplacement_ReplacementPart != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const ContinuationRecord != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_JSGeneratorObject != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_Map != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_Object != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_Object != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_String_ != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_JSAny != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const FrameSummary != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const FuncNameInferrer_Name != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut GCRootsProvider != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Handle_Map != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Handle_Object != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Handle_Object != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Handle_Object != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const HeapObjectReferenceType != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const JsonProperty != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Label != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut LocalHeap != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MachineRepresentation != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MachineType != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Tagged_HeapObject != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Tagged_Map != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Tagged_Map != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Tagged_String_ != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const TranslatedFrame != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const TranslatedValue != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmIntoJSInlinerImpl_Value != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Edge != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const InstructionOperand != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut InstructionScheduler_ScheduleGraphNode != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MapRef != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MapRef != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MapRef != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Node != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Node != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Node != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Node != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Node != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Node != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Node != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Block != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Block != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Block != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut Block != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const FrameStateData_Instr != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MemoryRepresentation != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MemoryRepresentation != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const OpIndex != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const RegisterRepresentation != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const FieldValuesTable_Snapshot != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const SnapshotTable_ValueType_Snapshot != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const SwitchOp_Case != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Type != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_BigInt != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Boolean != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_HeapObject != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_InternalizedString != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Map != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Object != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Object != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Smi != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_String_ != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_4d42 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Union_HeapNumber_Undefined != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Union_Smi_HeapNumber_Undefined != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Number != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_WasmFuncRef != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Any != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Float64 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Word32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const V_Word64 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmShuffleAnalyzer_DeinterleaveLoadCandidate != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmShuffleAnalyzer_DotCandidate != Self::inline_storage_begin(this)
    }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmShuffleAnalyzer_DotCandidate != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmShuffleAnalyzer_NarrowShuffleCandidate != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DeinterleaveLoad_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmShuffleReducer_c6d1_DeinterleaveLoad != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle
            != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const ExceptionHandlerTrampolineBuilder_Move != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut BasicBlock != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut ControlNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_58f6_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_58f6_TreeNodeBase != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_0f6e_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_0f6e_TreeNodeBase != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_u32_AvailableExpression_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_u32_AvailableExpression_TreeNodeBase
            != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_PropertyKey_959f_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_PropertyKey_959f_TreeNodeBase != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase
            != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
            != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase
            != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const MaglevPhiRepresentationSelector_UntaggingKind != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut ValueNode != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut ValueNode != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const CharacterRange != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Value != Self::inline_storage_begin_const(this)
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const CallTarget != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const ConstantExpressionInterface_Value != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const LiftoffRegister != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const LiftoffStackSlots_Slot != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const LiftoffVarState != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const ValueType != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const ValueType != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn inline_storage_begin(
        this: *mut Self,
    ) -> *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        &raw mut (*this).inline_storage_ as *mut WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn inline_storage_begin(
        this: *mut Self,
    ) -> *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        &raw mut (*this).inline_storage_ as *mut WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry
    }
}

impl SmallVector_RangeUseCount_16_169c {
    #[inline]
    pub unsafe fn inline_storage_begin(
        this: *mut Self,
    ) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
        &raw mut (*this).inline_storage_ as *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
        &raw mut (*this).inline_storage_ as *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut bool { &raw mut (*this).inline_storage_ as *mut bool }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut bool { &raw mut (*this).inline_storage_ as *mut bool }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i8 { &raw mut (*this).inline_storage_ as *mut i8 }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *const Block {
        &raw mut (*this).inline_storage_ as *mut *const Block
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *const Block {
        &raw mut (*this).inline_storage_ as *mut *const Block
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *const Block {
        &raw mut (*this).inline_storage_ as *mut *const Block
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *const FrameStateOp {
        &raw mut (*this).inline_storage_ as *mut *const FrameStateOp
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *const Operation {
        &raw mut (*this).inline_storage_ as *mut *const Operation
    }
}

impl SmallVector_ab9d {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *const Simd128ShuffleOp {
        &raw mut (*this).inline_storage_ as *mut *const Simd128ShuffleOp
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *const BasicBlock {
        &raw mut (*this).inline_storage_ as *mut *const BasicBlock
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut f64 { &raw mut (*this).inline_storage_ as *mut f64 }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut f64 { &raw mut (*this).inline_storage_ as *mut f64 }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut f32 { &raw mut (*this).inline_storage_ as *mut f32 }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut pair_const_PhiOp_ptr_const_OpIndex {
        &raw mut (*this).inline_storage_ as *mut pair_const_PhiOp_ptr_const_OpIndex
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut pair_InstanceType_MapRef {
        &raw mut (*this).inline_storage_ as *mut pair_InstanceType_MapRef
    }
}

impl SmallVector_4fdb {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut pair_ValueNode_ptr_Field {
        &raw mut (*this).inline_storage_ as *mut pair_ValueNode_ptr_Field
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut tuple_ValueNode_ptr_i32 {
        &raw mut (*this).inline_storage_ as *mut tuple_ValueNode_ptr_i32
    }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u32 { &raw mut (*this).inline_storage_ as *mut u32 }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u32 { &raw mut (*this).inline_storage_ as *mut u32 }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut usize { &raw mut (*this).inline_storage_ as *mut usize }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut usize { &raw mut (*this).inline_storage_ as *mut usize }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut usize { &raw mut (*this).inline_storage_ as *mut usize }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Isolate_UseCounterFeature {
        &raw mut (*this).inline_storage_ as *mut Isolate_UseCounterFeature
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Isolate_UseCounterFeature {
        &raw mut (*this).inline_storage_ as *mut Isolate_UseCounterFeature
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut AddressRegion {
        &raw mut (*this).inline_storage_ as *mut AddressRegion
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Vector_const_u8 {
        &raw mut (*this).inline_storage_ as *mut Vector_const_u8
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut ParallelItem {
        &raw mut (*this).inline_storage_ as *mut *mut ParallelItem
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut CompiledReplacement_ReplacementPart {
        &raw mut (*this).inline_storage_ as *mut CompiledReplacement_ReplacementPart
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut ContinuationRecord {
        &raw mut (*this).inline_storage_ as *mut ContinuationRecord
    }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_JSGeneratorObject {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_JSGeneratorObject
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_Map {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_Map
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_Object {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_Object
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_Object {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_Object
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_String_ {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_String_
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_JSAny {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_JSAny
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut FrameSummary {
        &raw mut (*this).inline_storage_ as *mut FrameSummary
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut FuncNameInferrer_Name {
        &raw mut (*this).inline_storage_ as *mut FuncNameInferrer_Name
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut GCRootsProvider {
        &raw mut (*this).inline_storage_ as *mut *mut GCRootsProvider
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Handle_Map {
        &raw mut (*this).inline_storage_ as *mut Handle_Map
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Handle_Object {
        &raw mut (*this).inline_storage_ as *mut Handle_Object
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Handle_Object {
        &raw mut (*this).inline_storage_ as *mut Handle_Object
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Handle_Object {
        &raw mut (*this).inline_storage_ as *mut Handle_Object
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut HeapObjectReferenceType {
        &raw mut (*this).inline_storage_ as *mut HeapObjectReferenceType
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut JsonProperty {
        &raw mut (*this).inline_storage_ as *mut JsonProperty
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Label {
        &raw mut (*this).inline_storage_ as *mut *mut Label
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut LocalHeap {
        &raw mut (*this).inline_storage_ as *mut *mut LocalHeap
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MachineRepresentation {
        &raw mut (*this).inline_storage_ as *mut MachineRepresentation
    }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MachineType {
        &raw mut (*this).inline_storage_ as *mut MachineType
    }
}

impl SmallVector_ExportClauseData_d8f1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Parser_ExportClauseData {
        &raw mut (*this).inline_storage_ as *mut Parser_ExportClauseData
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Tagged_HeapObject {
        &raw mut (*this).inline_storage_ as *mut Tagged_HeapObject
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Tagged_Map {
        &raw mut (*this).inline_storage_ as *mut Tagged_Map
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Tagged_Map {
        &raw mut (*this).inline_storage_ as *mut Tagged_Map
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Tagged_String_ {
        &raw mut (*this).inline_storage_ as *mut Tagged_String_
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut TranslatedFrame {
        &raw mut (*this).inline_storage_ as *mut TranslatedFrame
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut TranslatedValue {
        &raw mut (*this).inline_storage_ as *mut TranslatedValue
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmIntoJSInlinerImpl_Value {
        &raw mut (*this).inline_storage_ as *mut WasmIntoJSInlinerImpl_Value
    }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Edge { &raw mut (*this).inline_storage_ as *mut Edge }
}

impl SmallVector_Instruction_ptr_1df9 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Instruction {
        &raw mut (*this).inline_storage_ as *mut *mut Instruction
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut InstructionOperand {
        &raw mut (*this).inline_storage_ as *mut InstructionOperand
    }
}

impl SmallVector_aa5e {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        &raw mut (*this).inline_storage_ as *mut *mut InstructionScheduler_ScheduleGraphNode
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        &raw mut (*this).inline_storage_ as *mut *mut InstructionScheduler_ScheduleGraphNode
    }
}

impl SmallVector_d51e {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        &raw mut (*this).inline_storage_ as *mut *mut InstructionScheduler_ScheduleGraphNode
    }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MapRef {
        &raw mut (*this).inline_storage_ as *mut MapRef
    }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MapRef {
        &raw mut (*this).inline_storage_ as *mut MapRef
    }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MapRef {
        &raw mut (*this).inline_storage_ as *mut MapRef
    }
}

impl SmallVector_MapRef_4_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MapRef {
        &raw mut (*this).inline_storage_ as *mut MapRef
    }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MapRef {
        &raw mut (*this).inline_storage_ as *mut MapRef
    }
}

impl SmallVector_MapRef_8_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MapRef {
        &raw mut (*this).inline_storage_ as *mut MapRef
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Node {
        &raw mut (*this).inline_storage_ as *mut *mut Node
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Node {
        &raw mut (*this).inline_storage_ as *mut *mut Node
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Node {
        &raw mut (*this).inline_storage_ as *mut *mut Node
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Node {
        &raw mut (*this).inline_storage_ as *mut *mut Node
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Node {
        &raw mut (*this).inline_storage_ as *mut *mut Node
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Node {
        &raw mut (*this).inline_storage_ as *mut *mut Node
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Node {
        &raw mut (*this).inline_storage_ as *mut *mut Node
    }
}

impl SmallVector_Block_ptr_16_6aec {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Block {
        &raw mut (*this).inline_storage_ as *mut *mut Block
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Block {
        &raw mut (*this).inline_storage_ as *mut *mut Block
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Block {
        &raw mut (*this).inline_storage_ as *mut *mut Block
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Block {
        &raw mut (*this).inline_storage_ as *mut *mut Block
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Block {
        &raw mut (*this).inline_storage_ as *mut *mut Block
    }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut FrameStateData_Instr {
        &raw mut (*this).inline_storage_ as *mut FrameStateData_Instr
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MemoryRepresentation {
        &raw mut (*this).inline_storage_ as *mut MemoryRepresentation
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MemoryRepresentation {
        &raw mut (*this).inline_storage_ as *mut MemoryRepresentation
    }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut OpIndex {
        &raw mut (*this).inline_storage_ as *mut OpIndex
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut RegisterRepresentation {
        &raw mut (*this).inline_storage_ as *mut RegisterRepresentation
    }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut FieldValuesTable_Snapshot {
        &raw mut (*this).inline_storage_ as *mut FieldValuesTable_Snapshot
    }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut SnapshotTable_ValueType_Snapshot {
        &raw mut (*this).inline_storage_ as *mut SnapshotTable_ValueType_Snapshot
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut SwitchOp_Case {
        &raw mut (*this).inline_storage_ as *mut SwitchOp_Case
    }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Type { &raw mut (*this).inline_storage_ as *mut Type }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_BigInt {
        &raw mut (*this).inline_storage_ as *mut V_BigInt
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Boolean {
        &raw mut (*this).inline_storage_ as *mut V_Boolean
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_HeapObject {
        &raw mut (*this).inline_storage_ as *mut V_HeapObject
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_InternalizedString {
        &raw mut (*this).inline_storage_ as *mut V_InternalizedString
    }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Map { &raw mut (*this).inline_storage_ as *mut V_Map }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Object {
        &raw mut (*this).inline_storage_ as *mut V_Object
    }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Object {
        &raw mut (*this).inline_storage_ as *mut V_Object
    }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Smi { &raw mut (*this).inline_storage_ as *mut V_Smi }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_String_ {
        &raw mut (*this).inline_storage_ as *mut V_String_
    }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_4d42 {
        &raw mut (*this).inline_storage_ as *mut V_4d42
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Union_HeapNumber_Undefined {
        &raw mut (*this).inline_storage_ as *mut V_Union_HeapNumber_Undefined
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Union_Smi_HeapNumber_Undefined {
        &raw mut (*this).inline_storage_ as *mut V_Union_Smi_HeapNumber_Undefined
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Number {
        &raw mut (*this).inline_storage_ as *mut V_Number
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_WasmFuncRef {
        &raw mut (*this).inline_storage_ as *mut V_WasmFuncRef
    }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Any { &raw mut (*this).inline_storage_ as *mut V_Any }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Float64 {
        &raw mut (*this).inline_storage_ as *mut V_Float64
    }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Word32 {
        &raw mut (*this).inline_storage_ as *mut V_Word32
    }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut V_Word64 {
        &raw mut (*this).inline_storage_ as *mut V_Word64
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
        &raw mut (*this).inline_storage_ as *mut WasmShuffleAnalyzer_DeinterleaveLoadCandidate
    }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmShuffleAnalyzer_DotCandidate {
        &raw mut (*this).inline_storage_ as *mut WasmShuffleAnalyzer_DotCandidate
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmShuffleAnalyzer_NarrowShuffleCandidate {
        &raw mut (*this).inline_storage_ as *mut WasmShuffleAnalyzer_NarrowShuffleCandidate
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
        &raw mut (*this).inline_storage_ as *mut WasmShuffleAnalyzer_ShuffleWindow
    }
}

impl SmallVector_DeinterleaveLoad_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmShuffleReducer_c6d1_DeinterleaveLoad {
        &raw mut (*this).inline_storage_ as *mut WasmShuffleReducer_c6d1_DeinterleaveLoad
    }
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle {
        &raw mut (*this).inline_storage_ as *mut WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut ExceptionHandlerTrampolineBuilder_Move {
        &raw mut (*this).inline_storage_ as *mut ExceptionHandlerTrampolineBuilder_Move
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut BasicBlock {
        &raw mut (*this).inline_storage_ as *mut *mut BasicBlock
    }
}

impl SmallVector_BasicBlock_ptr_8427 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut BasicBlock {
        &raw mut (*this).inline_storage_ as *mut *mut BasicBlock
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut ControlNode {
        &raw mut (*this).inline_storage_ as *mut *mut ControlNode
    }
}

impl SmallVector_5b23 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut InlinedAllocation {
        &raw mut (*this).inline_storage_ as *mut *mut InlinedAllocation
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_58f6_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_58f6_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_58f6_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_58f6_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_0f6e_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_0f6e_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_0f6e_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_0f6e_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_u32_AvailableExpression_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_u32_AvailableExpression_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_u32_AvailableExpression_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_PropertyKey_959f_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_PropertyKey_959f_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_PropertyKey_959f_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut MaglevPhiRepresentationSelector_UntaggingKind {
        &raw mut (*this).inline_storage_ as *mut MaglevPhiRepresentationSelector_UntaggingKind
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut ValueNode {
        &raw mut (*this).inline_storage_ as *mut *mut ValueNode
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut ValueNode {
        &raw mut (*this).inline_storage_ as *mut *mut ValueNode
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut CharacterRange {
        &raw mut (*this).inline_storage_ as *mut CharacterRange
    }
}

impl SmallVector_Interval_1_bd67 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Interval {
        &raw mut (*this).inline_storage_ as *mut Interval
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut Tree {
        &raw mut (*this).inline_storage_ as *mut *mut Tree
    }
}

impl SmallVector_Value_16_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Value { &raw mut (*this).inline_storage_ as *mut Value }
}

impl SmallVector_Value_4_ZoneAllocator_Value {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Value { &raw mut (*this).inline_storage_ as *mut Value }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Value { &raw mut (*this).inline_storage_ as *mut Value }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut CallTarget {
        &raw mut (*this).inline_storage_ as *mut CallTarget
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut ConstantExpressionInterface_Value {
        &raw mut (*this).inline_storage_ as *mut ConstantExpressionInterface_Value
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut LiftoffRegister {
        &raw mut (*this).inline_storage_ as *mut LiftoffRegister
    }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut LiftoffStackSlots_Slot {
        &raw mut (*this).inline_storage_ as *mut LiftoffStackSlots_Slot
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut LiftoffVarState {
        &raw mut (*this).inline_storage_ as *mut LiftoffVarState
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut ValueType {
        &raw mut (*this).inline_storage_ as *mut ValueType
    }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut ValueType {
        &raw mut (*this).inline_storage_ as *mut ValueType
    }
}

impl base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry {
        &raw const (*this).inline_storage_ as *const WasmDecoder_NoValidationTag_DecodeLocals_DecodedLocalEntry
    }
}

impl base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry {
        &raw const (*this).inline_storage_ as *const WasmDecoder_FullValidationTag_DecodeLocals_DecodedLocalEntry
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
        &raw const (*this).inline_storage_ as *const WasmEngine_LogOutstandingCodesForIsolate_ScriptData
    }
}

impl SmallVector_bool_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const bool {
        &raw const (*this).inline_storage_ as *const bool
    }
}

impl SmallVector_i8_128 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i8 {
        &raw const (*this).inline_storage_ as *const i8
    }
}

impl SmallVector_const_Block_ptr_128 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *const Block {
        &raw const (*this).inline_storage_ as *const *const Block
    }
}

impl SmallVector_const_Block_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *const Block {
        &raw const (*this).inline_storage_ as *const *const Block
    }
}

impl SmallVector_const_Block_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *const Block {
        &raw const (*this).inline_storage_ as *const *const Block
    }
}

impl SmallVector_const_FrameStateOp_ptr_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *const FrameStateOp {
        &raw const (*this).inline_storage_ as *const *const FrameStateOp
    }
}

impl SmallVector_const_Operation_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *const Operation {
        &raw const (*this).inline_storage_ as *const *const Operation
    }
}

impl SmallVector_const_BasicBlock_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *const BasicBlock {
        &raw const (*this).inline_storage_ as *const *const BasicBlock
    }
}

impl SmallVector_f64_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const f64 {
        &raw const (*this).inline_storage_ as *const f64
    }
}

impl SmallVector_f64_64 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const f64 {
        &raw const (*this).inline_storage_ as *const f64
    }
}

impl SmallVector_f32_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const f32 {
        &raw const (*this).inline_storage_ as *const f32
    }
}

impl SmallVector_i32_1 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_i32_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_i32_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_i32_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_i32_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_65d3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const pair_const_PhiOp_ptr_const_OpIndex {
        &raw const (*this).inline_storage_ as *const pair_const_PhiOp_ptr_const_OpIndex
    }
}

impl SmallVector_pair_InstanceType_MapRef_3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const pair_InstanceType_MapRef {
        &raw const (*this).inline_storage_ as *const pair_InstanceType_MapRef
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const tuple_ValueNode_ptr_i32 {
        &raw const (*this).inline_storage_ as *const tuple_ValueNode_ptr_i32
    }
}

impl SmallVector_u8_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_64 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u32_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u32 {
        &raw const (*this).inline_storage_ as *const u32
    }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u32 {
        &raw const (*this).inline_storage_ as *const u32
    }
}

impl SmallVector_usize_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const usize {
        &raw const (*this).inline_storage_ as *const usize
    }
}

impl SmallVector_usize_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const usize {
        &raw const (*this).inline_storage_ as *const usize
    }
}

impl SmallVector_usize_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const usize {
        &raw const (*this).inline_storage_ as *const usize
    }
}

impl SmallVector_UseCounterFeature_26 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Isolate_UseCounterFeature {
        &raw const (*this).inline_storage_ as *const Isolate_UseCounterFeature
    }
}

impl SmallVector_UseCounterFeature_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Isolate_UseCounterFeature {
        &raw const (*this).inline_storage_ as *const Isolate_UseCounterFeature
    }
}

impl SmallVector_AddressRegion_1 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const AddressRegion {
        &raw const (*this).inline_storage_ as *const AddressRegion
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Vector_const_u8 {
        &raw const (*this).inline_storage_ as *const Vector_const_u8
    }
}

impl SmallVector_ParallelItem_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut ParallelItem {
        &raw const (*this).inline_storage_ as *const *mut ParallelItem
    }
}

impl SmallVector_ReplacementPart_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const CompiledReplacement_ReplacementPart {
        &raw const (*this).inline_storage_ as *const CompiledReplacement_ReplacementPart
    }
}

impl SmallVector_ContinuationRecord_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const ContinuationRecord {
        &raw const (*this).inline_storage_ as *const ContinuationRecord
    }
}

impl SmallVector_119f {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_JSGeneratorObject {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_JSGeneratorObject
    }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_Map {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_Map
    }
}

impl SmallVector_DirectHandleUnchecked_Object_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_Object {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_Object
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_Object {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_Object
    }
}

impl SmallVector_DirectHandleUnchecked_String__8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_String_ {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_String_
    }
}

impl SmallVector_DirectHandleUnchecked_JSAny_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_JSAny {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_JSAny
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const FrameSummary {
        &raw const (*this).inline_storage_ as *const FrameSummary
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const FuncNameInferrer_Name {
        &raw const (*this).inline_storage_ as *const FuncNameInferrer_Name
    }
}

impl SmallVector_GCRootsProvider_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut GCRootsProvider {
        &raw const (*this).inline_storage_ as *const *mut GCRootsProvider
    }
}

impl SmallVector_Handle_Map_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Handle_Map {
        &raw const (*this).inline_storage_ as *const Handle_Map
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Handle_Object {
        &raw const (*this).inline_storage_ as *const Handle_Object
    }
}

impl SmallVector_Handle_Object_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Handle_Object {
        &raw const (*this).inline_storage_ as *const Handle_Object
    }
}

impl SmallVector_Handle_Object_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Handle_Object {
        &raw const (*this).inline_storage_ as *const Handle_Object
    }
}

impl SmallVector_HeapObjectReferenceType_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const HeapObjectReferenceType {
        &raw const (*this).inline_storage_ as *const HeapObjectReferenceType
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const JsonProperty {
        &raw const (*this).inline_storage_ as *const JsonProperty
    }
}

impl SmallVector_Label_ptr_64 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Label {
        &raw const (*this).inline_storage_ as *const *mut Label
    }
}

impl SmallVector_LocalHeap_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut LocalHeap {
        &raw const (*this).inline_storage_ as *const *mut LocalHeap
    }
}

impl SmallVector_MachineRepresentation_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const MachineRepresentation {
        &raw const (*this).inline_storage_ as *const MachineRepresentation
    }
}

impl SmallVector_MachineType_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const MachineType {
        &raw const (*this).inline_storage_ as *const MachineType
    }
}

impl SmallVector_Tagged_HeapObject_1 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Tagged_HeapObject {
        &raw const (*this).inline_storage_ as *const Tagged_HeapObject
    }
}

impl SmallVector_Tagged_Map_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Tagged_Map {
        &raw const (*this).inline_storage_ as *const Tagged_Map
    }
}

impl SmallVector_Tagged_Map_64 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Tagged_Map {
        &raw const (*this).inline_storage_ as *const Tagged_Map
    }
}

impl SmallVector_Tagged_String__32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Tagged_String_ {
        &raw const (*this).inline_storage_ as *const Tagged_String_
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const TranslatedFrame {
        &raw const (*this).inline_storage_ as *const TranslatedFrame
    }
}

impl SmallVector_TranslatedValue_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const TranslatedValue {
        &raw const (*this).inline_storage_ as *const TranslatedValue
    }
}

impl SmallVector_Value_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const WasmIntoJSInlinerImpl_Value {
        &raw const (*this).inline_storage_ as *const WasmIntoJSInlinerImpl_Value
    }
}

impl SmallVector_Edge_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Edge {
        &raw const (*this).inline_storage_ as *const Edge
    }
}

impl SmallVector_InstructionOperand_3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const InstructionOperand {
        &raw const (*this).inline_storage_ as *const InstructionOperand
    }
}

impl SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut InstructionScheduler_ScheduleGraphNode {
        &raw const (*this).inline_storage_ as *const *mut InstructionScheduler_ScheduleGraphNode
    }
}

impl SmallVector_MapRef_1 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const MapRef {
        &raw const (*this).inline_storage_ as *const MapRef
    }
}

impl SmallVector_MapRef_3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const MapRef {
        &raw const (*this).inline_storage_ as *const MapRef
    }
}

impl SmallVector_MapRef_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const MapRef {
        &raw const (*this).inline_storage_ as *const MapRef
    }
}

impl SmallVector_Node_ptr_1 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Node {
        &raw const (*this).inline_storage_ as *const *mut Node
    }
}

impl SmallVector_Node_ptr_10 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Node {
        &raw const (*this).inline_storage_ as *const *mut Node
    }
}

impl SmallVector_Node_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Node {
        &raw const (*this).inline_storage_ as *const *mut Node
    }
}

impl SmallVector_Node_ptr_19 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Node {
        &raw const (*this).inline_storage_ as *const *mut Node
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Node {
        &raw const (*this).inline_storage_ as *const *mut Node
    }
}

impl SmallVector_Node_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Node {
        &raw const (*this).inline_storage_ as *const *mut Node
    }
}

impl SmallVector_Node_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Node {
        &raw const (*this).inline_storage_ as *const *mut Node
    }
}

impl SmallVector_Block_ptr_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Block {
        &raw const (*this).inline_storage_ as *const *mut Block
    }
}

impl SmallVector_Block_ptr_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Block {
        &raw const (*this).inline_storage_ as *const *mut Block
    }
}

impl SmallVector_Block_ptr_5 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Block {
        &raw const (*this).inline_storage_ as *const *mut Block
    }
}

impl SmallVector_Block_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut Block {
        &raw const (*this).inline_storage_ as *const *mut Block
    }
}

impl SmallVector_Instr_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const FrameStateData_Instr {
        &raw const (*this).inline_storage_ as *const FrameStateData_Instr
    }
}

impl SmallVector_MemoryRepresentation_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const MemoryRepresentation {
        &raw const (*this).inline_storage_ as *const MemoryRepresentation
    }
}

impl SmallVector_MemoryRepresentation_5 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const MemoryRepresentation {
        &raw const (*this).inline_storage_ as *const MemoryRepresentation
    }
}

impl SmallVector_OpIndex_1 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_OpIndex_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_OpIndex_6 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_OpIndex_64 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_OpIndex_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const OpIndex {
        &raw const (*this).inline_storage_ as *const OpIndex
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).inline_storage_ as *const RegisterRepresentation
    }
}

impl SmallVector_Snapshot_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const FieldValuesTable_Snapshot {
        &raw const (*this).inline_storage_ as *const FieldValuesTable_Snapshot
    }
}

impl SmallVector_Snapshot_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const SnapshotTable_ValueType_Snapshot {
        &raw const (*this).inline_storage_ as *const SnapshotTable_ValueType_Snapshot
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const SwitchOp_Case {
        &raw const (*this).inline_storage_ as *const SwitchOp_Case
    }
}

impl SmallVector_Type_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Type {
        &raw const (*this).inline_storage_ as *const Type
    }
}

impl SmallVector_V_BigInt_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_BigInt {
        &raw const (*this).inline_storage_ as *const V_BigInt
    }
}

impl SmallVector_V_Boolean_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Boolean {
        &raw const (*this).inline_storage_ as *const V_Boolean
    }
}

impl SmallVector_V_HeapObject_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_HeapObject {
        &raw const (*this).inline_storage_ as *const V_HeapObject
    }
}

impl SmallVector_V_InternalizedString_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_InternalizedString {
        &raw const (*this).inline_storage_ as *const V_InternalizedString
    }
}

impl SmallVector_V_Map_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Map {
        &raw const (*this).inline_storage_ as *const V_Map
    }
}

impl SmallVector_V_Object_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Object {
        &raw const (*this).inline_storage_ as *const V_Object
    }
}

impl SmallVector_V_Object_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Object {
        &raw const (*this).inline_storage_ as *const V_Object
    }
}

impl SmallVector_V_Smi_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Smi {
        &raw const (*this).inline_storage_ as *const V_Smi
    }
}

impl SmallVector_V_String__2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_String_ {
        &raw const (*this).inline_storage_ as *const V_String_
    }
}

impl SmallVector_8784 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_4d42 {
        &raw const (*this).inline_storage_ as *const V_4d42
    }
}

impl SmallVector_V_Union_HeapNumber_Undefined_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Union_HeapNumber_Undefined {
        &raw const (*this).inline_storage_ as *const V_Union_HeapNumber_Undefined
    }
}

impl SmallVector_223d {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Union_Smi_HeapNumber_Undefined {
        &raw const (*this).inline_storage_ as *const V_Union_Smi_HeapNumber_Undefined
    }
}

impl SmallVector_V_Number_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Number {
        &raw const (*this).inline_storage_ as *const V_Number
    }
}

impl SmallVector_V_WasmFuncRef_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_WasmFuncRef {
        &raw const (*this).inline_storage_ as *const V_WasmFuncRef
    }
}

impl SmallVector_V_Any_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Any {
        &raw const (*this).inline_storage_ as *const V_Any
    }
}

impl SmallVector_V_Float64_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Float64 {
        &raw const (*this).inline_storage_ as *const V_Float64
    }
}

impl SmallVector_V_Word32_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Word32 {
        &raw const (*this).inline_storage_ as *const V_Word32
    }
}

impl SmallVector_V_Word64_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const V_Word64 {
        &raw const (*this).inline_storage_ as *const V_Word64
    }
}

impl SmallVector_DeinterleaveLoadCandidate_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const WasmShuffleAnalyzer_DeinterleaveLoadCandidate {
        &raw const (*this).inline_storage_ as *const WasmShuffleAnalyzer_DeinterleaveLoadCandidate
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *const Self) -> *const WasmShuffleAnalyzer_DotCandidate {
        &raw const (*this).inline_storage_ as *const WasmShuffleAnalyzer_DotCandidate
    }
}

impl SmallVector_DotCandidate_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const WasmShuffleAnalyzer_DotCandidate {
        &raw const (*this).inline_storage_ as *const WasmShuffleAnalyzer_DotCandidate
    }
}

impl SmallVector_NarrowShuffleCandidate_4 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const WasmShuffleAnalyzer_NarrowShuffleCandidate {
        &raw const (*this).inline_storage_ as *const WasmShuffleAnalyzer_NarrowShuffleCandidate
    }
}

impl SmallVector_DeinterleaveLoad_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const WasmShuffleReducer_c6d1_DeinterleaveLoad {
        &raw const (*this).inline_storage_ as *const WasmShuffleReducer_c6d1_DeinterleaveLoad
    }
}

impl SmallVector_DeinterleaveLoadShuffle_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle {
        &raw const (*this).inline_storage_ as *const WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const ExceptionHandlerTrampolineBuilder_Move {
        &raw const (*this).inline_storage_ as *const ExceptionHandlerTrampolineBuilder_Move
    }
}

impl SmallVector_BasicBlock_ptr_2 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut BasicBlock {
        &raw const (*this).inline_storage_ as *const *mut BasicBlock
    }
}

impl SmallVector_ControlNode_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut ControlNode {
        &raw const (*this).inline_storage_ as *const *mut ControlNode
    }
}

impl base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_58f6_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_58f6_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_58f6_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_58f6_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_0f6e_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_0f6e_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_0f6e_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_0f6e_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_u32_AvailableExpression_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_u32_AvailableExpression_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const *mut KnaMap_u32_AvailableExpression_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_u32_AvailableExpression_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_PropertyKey_959f_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_PropertyKey_959f_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_PropertyKey_959f_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_PropertyKey_959f_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase
    }
}

impl SmallVector_UntaggingKind_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const MaglevPhiRepresentationSelector_UntaggingKind {
        &raw const (*this).inline_storage_ as *const MaglevPhiRepresentationSelector_UntaggingKind
    }
}

impl SmallVector_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut ValueNode {
        &raw const (*this).inline_storage_ as *const *mut ValueNode
    }
}

impl SmallVector_ValueNode_ptr_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut ValueNode {
        &raw const (*this).inline_storage_ as *const *mut ValueNode
    }
}

impl SmallVector_CharacterRange_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const CharacterRange {
        &raw const (*this).inline_storage_ as *const CharacterRange
    }
}

impl base_SmallVector_Value_8_9a684 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Value {
        &raw const (*this).inline_storage_ as *const Value
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const CallTarget {
        &raw const (*this).inline_storage_ as *const CallTarget
    }
}

impl base_SmallVector_Value_8_1d1bc {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const ConstantExpressionInterface_Value {
        &raw const (*this).inline_storage_ as *const ConstantExpressionInterface_Value
    }
}

impl SmallVector_LiftoffRegister_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const LiftoffRegister {
        &raw const (*this).inline_storage_ as *const LiftoffRegister
    }
}

impl SmallVector_Slot_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const LiftoffStackSlots_Slot {
        &raw const (*this).inline_storage_ as *const LiftoffStackSlots_Slot
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const LiftoffVarState {
        &raw const (*this).inline_storage_ as *const LiftoffVarState
    }
}

impl SmallVector_ValueType_32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const ValueType {
        &raw const (*this).inline_storage_ as *const ValueType
    }
}

impl SmallVector_ValueType_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const ValueType {
        &raw const (*this).inline_storage_ as *const ValueType
    }
}
