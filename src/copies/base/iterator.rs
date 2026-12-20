// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::__ranges::transform_view::{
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
use crate::src::base::bits_iterator::BitsIterator_usize;
use crate::src::base::small_vector::{SmallVector_Block_ptr_32, SmallVector_FrameSummary_3, SmallVector_Move_16};
use crate::src::base::unique_array::UniqueArray_ValueType;
use crate::src::base::vector::{
    Vector_const_OpIndex, Vector_const_ValueType, base_Vector_LogEntry_004ae, base_Vector_LogEntry_09994,
    base_Vector_LogEntry_1c4ff, base_Vector_LogEntry_4080d, base_Vector_LogEntry_77ca8, base_Vector_LogEntry_7e473,
    base_Vector_LogEntry_7f1f9, base_Vector_LogEntry_bf215, base_Vector_LogEntry_c2350, base_Vector_LogEntry_e5094,
    base_Vector_LogEntry_f0939,
};
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_Register_ReverseIterator};
use crate::src::compiler::heap_refs::{MapRef, OptionalObjectRef};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::{
    Block, Graph_OpIndexIterator, Graph_OperationIterator_Operation_Graph,
    Graph_OperationIterator_const_Operation_const_Graph,
};
use crate::src::copies::lib::__hash_table::__hash_const_iterator_8a8b;
use crate::src::copies::lib::__iterator::access::{
    begin_3c60, begin_ZoneVector_Entry, begin_iterator_range_OpIndexIterator, end_ZoneVector_Entry, end_e8ac,
    end_iterator_range_OpIndexIterator,
};
use crate::src::copies::lib::__iterator::reverse_access::{
    __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_07e74, __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_0925c,
    __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_0a794, __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_2caea,
    __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_70dd9, __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_7b675,
    __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_a1897, __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_a3614,
    __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_aacee, __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_b49e2,
    __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_b69f0,
    __Cr_rbegin_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_50_6257e,
    __Cr_rbegin_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_50_8283c,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_0f248,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7323a,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_79ccd,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7e115,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7ef6a,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_87d6b,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_8dc1c,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_a8f9c,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_abe84,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_b7530,
    __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_ec76c,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_15c36,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_1c985,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_2a82f,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_3e096,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_4ddc0,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_5d7ea,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_5ddbe,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_6170a,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_79492,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_8dd68,
    __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_99ae5,
    __Cr_rbegin_set_Segment_set_Segment_ref_50_3299c, __Cr_rbegin_set_Segment_set_Segment_ref_50_94dde,
    __Cr_rbegin_set_Segment_set_Segment_ref_50_ad7d0, __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_7b052,
    __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_90eb4, __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_f5c2e,
    __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_01509, __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_019a5,
    __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_10c0b, __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_2765b,
    __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_2a5f4, __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_3e6dd,
    __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_59caa, __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_61535,
    __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_698dc, __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_7e16d,
    __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_dae92,
    __Cr_rend_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_64_49a49,
    __Cr_rend_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_64_89524,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_17815,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_20b99,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_2b540,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_3297a,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_41afc,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_7f8d3,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_809ba,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_8bcda,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_8c2c9,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_c35de,
    __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_f5d59,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_5df47,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_5f1ca,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_8690e,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9306e,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_98eee,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9d5ad,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9e06d,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_b03b8,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_bef85,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_d23cc,
    __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_dbaf7,
    __Cr_rend_set_Segment_set_Segment_ref_64_2e238, __Cr_rend_set_Segment_set_Segment_ref_64_bbf02,
    __Cr_rend_set_Segment_set_Segment_ref_64_eb144, __Cr_rend_vector_Chunk_vector_Chunk_ref_64_64507,
    __Cr_rend_vector_Chunk_vector_Chunk_ref_64_a5db5, __Cr_rend_vector_Chunk_vector_Chunk_ref_64_f6b8d, rbegin_0193,
    rbegin_3a3a, rbegin_6b63, rbegin_Graph, rbegin_ProfileStackTrace, rbegin_RegListBase_Register,
    rbegin_RegListBase_Register_57, rbegin_SmallVector_Block_ptr_32, rbegin_SmallVector_FrameSummary_3,
    rbegin_SmallVector_Move_16, rbegin_UniqueArray_ValueType, rbegin_Vector_const_OpIndex,
    rbegin_Vector_const_ValueType, rbegin_ZoneVector_BasicBlock_ptr, rbegin_ZoneVector_Block_ptr,
    rbegin_ZoneVector_InstructionBlock_ptr, rbegin_ZoneVector_LoopHeader, rbegin_ZoneVector_MoveOperands_ptr,
    rbegin_ZoneVector_PushParameter, rbegin_ZoneVector_ScheduleGraphNode_ptr, rbegin_c40c, rbegin_edc4, rbegin_f4f1,
    rbegin_iterator_range_OpIndexIterator, rbegin_iterator_range_OpIndexIterator_57, rbegin_vector_CodeEntry_ptr,
    rbegin_vector_ContextChainElement, rbegin_vector_Handle_SharedFunctionInfo,
    rbegin_vector_Tagged_SharedFunctionInfo, rbegin_vector_VirtualMemory, rend_09ac, rend_142a, rend_3575, rend_49e3,
    rend_95c9, rend_Graph, rend_ProfileStackTrace, rend_RegListBase_Register, rend_RegListBase_Register_71,
    rend_SmallVector_Block_ptr_32, rend_SmallVector_FrameSummary_3, rend_SmallVector_Move_16,
    rend_UniqueArray_ValueType, rend_Vector_const_OpIndex, rend_Vector_const_ValueType, rend_ZoneVector_BasicBlock_ptr,
    rend_ZoneVector_Block_ptr, rend_ZoneVector_InstructionBlock_ptr, rend_ZoneVector_LoopHeader,
    rend_ZoneVector_MoveOperands_ptr, rend_ZoneVector_PushParameter, rend_ZoneVector_ScheduleGraphNode_ptr, rend_f67a,
    rend_iterator_range_OpIndexIterator, rend_iterator_range_OpIndexIterator_71, rend_vector_CodeEntry_ptr,
    rend_vector_ContextChainElement, rend_vector_Handle_SharedFunctionInfo, rend_vector_Tagged_SharedFunctionInfo,
    rend_vector_VirtualMemory,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_1e76e,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_29d19,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_31be1,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_68f5c,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_8380c,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_84695,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_bdc7f,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d81f0,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d90a1,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f16f4,
    __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f9e8b, __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
    __Cr_reverse_iterator_LogEntry_ptr_562bf, __Cr_reverse_iterator_LogEntry_ptr_6a734,
    __Cr_reverse_iterator_LogEntry_ptr_6c167, __Cr_reverse_iterator_LogEntry_ptr_8ceda,
    __Cr_reverse_iterator_LogEntry_ptr_9e59e, __Cr_reverse_iterator_LogEntry_ptr_a85ba,
    __Cr_reverse_iterator_LogEntry_ptr_b48ea, __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
    __Cr_reverse_iterator_LogEntry_ptr_da5d8, __Cr_reverse_iterator_LogEntry_ptr_db257,
    __Cr_reverse_iterator_Node_ptr_ptr_ada73, __Cr_reverse_iterator_Node_ptr_ptr_c649c,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df, __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2, __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168, __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89, __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d, __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9, __Cr_reverse_iterator___iterator_0_1dca0,
    __Cr_reverse_iterator___iterator_0_51cba, __Cr_reverse_iterator___iterator_0_55d60,
    __Cr_reverse_iterator___iterator_0_660d0, __Cr_reverse_iterator___iterator_0_6e30a,
    __Cr_reverse_iterator___iterator_0_70b00, __Cr_reverse_iterator___iterator_0_91708,
    __Cr_reverse_iterator___iterator_0_98e4b, __Cr_reverse_iterator___iterator_0_9fa39,
    __Cr_reverse_iterator___iterator_0_d6a9d, __Cr_reverse_iterator___iterator_0_df85a,
    __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde, __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
    __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4, make_reverse_iterator_01b2,
    make_reverse_iterator_DerefPtrIterator_Block, make_reverse_iterator_DerefPtrIterator_const_Block,
    make_reverse_iterator_OpIndexIterator, make_reverse_iterator_RepeatIterator_Register, make_reverse_iterator_b631,
    reverse_iterator_1501, reverse_iterator_21fe, reverse_iterator_311c, reverse_iterator_3fe6, reverse_iterator_6574,
    reverse_iterator_80b1, reverse_iterator_9038, reverse_iterator_BasicBlock_ptr_ptr, reverse_iterator_Block_ptr_ptr,
    reverse_iterator_DerefPtrIterator_Block, reverse_iterator_DerefPtrIterator_const_Block,
    reverse_iterator_FrameSummary_ptr, reverse_iterator_LiftoffVarState_ptr, reverse_iterator_LoopHeader_ptr,
    reverse_iterator_MoveOperands_ptr_ptr, reverse_iterator_Move_ptr, reverse_iterator_OpIndexIterator,
    reverse_iterator_PushParameter_ptr, reverse_iterator_RepeatIterator_Register,
    reverse_iterator_ScheduleGraphNode_ptr_ptr, reverse_iterator_ValueType_ptr, reverse_iterator_a57e,
    reverse_iterator_a732, reverse_iterator_const_BasicBlock_ptr_ptr, reverse_iterator_const_InstructionBlock_ptr_ptr,
    reverse_iterator_const_OpIndex_ptr, reverse_iterator_const_ValueType_ptr, reverse_iterator_d50b,
    reverse_iterator_d629,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_const_Block_ptr_9e07, op_ne___tree_const_iterator_const_Block_ptr_9e07_ref,
};
use crate::src::copies::lib::__utility::integer_sequence::integer_sequence_usize_0_1;
use crate::src::copies::lib::__vector::vector::{
    ProfileStackTrace, __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, vector_CodeEntry_ptr,
    vector_ContextChainElement, vector_Handle_SharedFunctionInfo, vector_Tagged_SharedFunctionInfo,
    vector_VirtualMemory,
};
use crate::src::copies::lib::set::{
    __Cr_set_Segment_8024b, __Cr_set_Segment_918ac, __Cr_set_Segment_bc791, set_const_Block_ptr_0a45,
};
use crate::src::copies::lib::tuple::{
    apply_Lambda_0c81, apply_Lambda_38b3, apply_Lambda_ac2a, apply_Lambda_e1df, get_0_3906, get_0_db43, get_1_778c,
    get_1_a6d4, tuple_208d, tuple_Block_ptr_ref_Block_ptr_ref, tuple_MapRef_ref_OptionalObjectRef_ref,
    tuple_const_MapRef_ptr_e1c7,
};
use crate::src::interpreter::bytecode_generator::BytecodeGenerator_ControlScope_DeferredCommands_Entry;
use crate::src::maglev::maglev_assembler::RepeatIterator_Register;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::zone::zone_containers::{
    SmallZoneVector_LiftoffVarState_16, ZoneSet_const_Block_ptr_BlockCmp, ZoneVector_Block_ptr,
    ZoneVector_InstructionBlock_ptr, ZoneVector_LoopHeader, ZoneVector_MapRef, ZoneVector_MoveOperands_ptr,
    ZoneVector_OptionalObjectRef, ZoneVector_PushParameter, ZoneVector_ScheduleGraphNode_ptr,
    internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Entry_94e18, internal_ZoneVector_Node_ptr_45226,
    internal_ZoneVector_Node_ptr_61005, internal_ZoneVector_SnapshotData_ptr_1bd21,
    internal_ZoneVector_SnapshotData_ptr_37c1f, internal_ZoneVector_SnapshotData_ptr_43f88,
    internal_ZoneVector_SnapshotData_ptr_4be35, internal_ZoneVector_SnapshotData_ptr_64c37,
    internal_ZoneVector_SnapshotData_ptr_9144b, internal_ZoneVector_SnapshotData_ptr_a275e,
    internal_ZoneVector_SnapshotData_ptr_bbcaf, internal_ZoneVector_SnapshotData_ptr_de3f9,
    internal_ZoneVector_SnapshotData_ptr_e5b56, internal_ZoneVector_SnapshotData_ptr_ec6e5,
};

// The intention of the base::iterator_range class is to encapsulate two
// iterators so that the range defined by the iterators can be used like
// a regular STL container (actually only a subset of the full container
// functionality is available usually).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_const_bool_ptr {
    pub begin_: *const bool,
    pub end_: *const bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_const_CanonicalValueType_ptr {
    pub begin_: *const CanonicalValueType,
    pub end_: *const CanonicalValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_const_ValueType_ptr {
    pub begin_: *const ValueType,
    pub end_: *const ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_97d6 {
    pub begin_: __hash_const_iterator_8a8b,
    pub end_: __hash_const_iterator_8a8b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_d88f0 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_77685 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_62f3c {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_1f4e4 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_10fc9 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_0fa23 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_e5073 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_0b7e2 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_3ad27 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_624ac {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range___iterator_0_eb411 {
    pub begin_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
    pub end_: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_23c2 {
    pub begin_: reverse_iterator_const_OpIndex_ptr,
    pub end_: reverse_iterator_const_OpIndex_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_54c3 {
    pub begin_: reverse_iterator_const_ValueType_ptr,
    pub end_: reverse_iterator_const_ValueType_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_d005 {
    pub begin_: reverse_iterator_311c,
    pub end_: reverse_iterator_311c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_d283 {
    pub begin_: reverse_iterator_d50b,
    pub end_: reverse_iterator_d50b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_7128 {
    pub begin_: reverse_iterator_d629,
    pub end_: reverse_iterator_d629,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_c957 {
    pub begin_: reverse_iterator_6574,
    pub end_: reverse_iterator_6574,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_ef21 {
    pub begin_: reverse_iterator_3fe6,
    pub end_: reverse_iterator_3fe6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_b42b {
    pub begin_: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
    pub end_: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_fa74 {
    pub begin_: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
    pub end_: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_aadf {
    pub begin_: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
    pub end_: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_2f0d {
    pub begin_: reverse_iterator_a732,
    pub end_: reverse_iterator_a732,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_735a {
    pub begin_: reverse_iterator_9038,
    pub end_: reverse_iterator_9038,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_99c5 {
    pub begin_: reverse_iterator_80b1,
    pub end_: reverse_iterator_80b1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_f57a {
    pub begin_: reverse_iterator_a57e,
    pub end_: reverse_iterator_a57e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_88a41 {
    pub begin_: __Cr_reverse_iterator___iterator_0_6e30a,
    pub end_: __Cr_reverse_iterator___iterator_0_6e30a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_a78be {
    pub begin_: __Cr_reverse_iterator___iterator_0_51cba,
    pub end_: __Cr_reverse_iterator___iterator_0_51cba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_c7bb1 {
    pub begin_: __Cr_reverse_iterator___iterator_0_55d60,
    pub end_: __Cr_reverse_iterator___iterator_0_55d60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_b68d9 {
    pub begin_: __Cr_reverse_iterator___iterator_0_d6a9d,
    pub end_: __Cr_reverse_iterator___iterator_0_d6a9d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_5f1b0 {
    pub begin_: __Cr_reverse_iterator___iterator_0_98e4b,
    pub end_: __Cr_reverse_iterator___iterator_0_98e4b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_93e99 {
    pub begin_: __Cr_reverse_iterator___iterator_0_df85a,
    pub end_: __Cr_reverse_iterator___iterator_0_df85a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_a266b {
    pub begin_: __Cr_reverse_iterator___iterator_0_91708,
    pub end_: __Cr_reverse_iterator___iterator_0_91708,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_6e3c0 {
    pub begin_: __Cr_reverse_iterator___iterator_0_70b00,
    pub end_: __Cr_reverse_iterator___iterator_0_70b00,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_e7f7b {
    pub begin_: __Cr_reverse_iterator___iterator_0_1dca0,
    pub end_: __Cr_reverse_iterator___iterator_0_1dca0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_98799 {
    pub begin_: __Cr_reverse_iterator___iterator_0_9fa39,
    pub end_: __Cr_reverse_iterator___iterator_0_9fa39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator___iterator_0_e6088 {
    pub begin_: __Cr_reverse_iterator___iterator_0_660d0,
    pub end_: __Cr_reverse_iterator___iterator_0_660d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_9d61 {
    pub begin_: reverse_iterator_DerefPtrIterator_const_Block,
    pub end_: reverse_iterator_DerefPtrIterator_const_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_7dfb {
    pub begin_: reverse_iterator_DerefPtrIterator_Block,
    pub end_: reverse_iterator_DerefPtrIterator_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_c1d4 {
    pub begin_: reverse_iterator_FrameSummary_ptr,
    pub end_: reverse_iterator_FrameSummary_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_dc49 {
    pub begin_: reverse_iterator_const_InstructionBlock_ptr_ptr,
    pub end_: reverse_iterator_const_InstructionBlock_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_7859 {
    pub begin_: reverse_iterator_ScheduleGraphNode_ptr_ptr,
    pub end_: reverse_iterator_ScheduleGraphNode_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_f61c {
    pub begin_: reverse_iterator_MoveOperands_ptr_ptr,
    pub end_: reverse_iterator_MoveOperands_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_Node_ptr_ptr_093e9 {
    pub begin_: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
    pub end_: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_f3a9 {
    pub begin_: reverse_iterator_PushParameter_ptr,
    pub end_: reverse_iterator_PushParameter_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_reverse_iterator_Block_ptr_ptr {
    pub begin_: reverse_iterator_Block_ptr_ptr,
    pub end_: reverse_iterator_Block_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_reverse_iterator_OpIndexIterator {
    pub begin_: reverse_iterator_OpIndexIterator,
    pub end_: reverse_iterator_OpIndexIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_91e4 {
    pub begin_: reverse_iterator_1501,
    pub end_: reverse_iterator_1501,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_94fc {
    pub begin_: reverse_iterator_21fe,
    pub end_: reverse_iterator_21fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04 {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_3a20 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4 {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_6a734,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_6a734,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_a982 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_989eb {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_d6e6 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_b8bcd {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_2e95 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_6bce0 {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_6c167,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_6c167,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_4e95 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_39f07 {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_9084 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_1a5fc {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_562bf,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_562bf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_23ca {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8 {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_7bd9 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_4318e {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_6b99 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_f02ad {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_419b {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88 {
    pub begin_: __Cr_reverse_iterator_LogEntry_ptr_db257,
    pub end_: __Cr_reverse_iterator_LogEntry_ptr_db257,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_27a2 {
    pub begin_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
    pub end_: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_reverse_iterator_Move_ptr {
    pub begin_: reverse_iterator_Move_ptr,
    pub end_: reverse_iterator_Move_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_12f8 {
    pub begin_: reverse_iterator_BasicBlock_ptr_ptr,
    pub end_: reverse_iterator_BasicBlock_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_e2ff {
    pub begin_: reverse_iterator_const_BasicBlock_ptr_ptr,
    pub end_: reverse_iterator_const_BasicBlock_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_reverse_iterator_LoopHeader_ptr {
    pub begin_: reverse_iterator_LoopHeader_ptr,
    pub end_: reverse_iterator_LoopHeader_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_iterator_range_reverse_iterator_Node_ptr_ptr_cd6fe {
    pub begin_: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
    pub end_: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_0fbe {
    pub begin_: reverse_iterator_RepeatIterator_Register,
    pub end_: reverse_iterator_RepeatIterator_Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_2123 {
    pub begin_: reverse_iterator_LiftoffVarState_ptr,
    pub end_: reverse_iterator_LiftoffVarState_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_reverse_iterator_ValueType_ptr {
    pub begin_: reverse_iterator_ValueType_ptr,
    pub end_: reverse_iterator_ValueType_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_DerefPtrIterator_const_Block {
    pub begin_: DerefPtrIterator_const_Block,
    pub end_: DerefPtrIterator_const_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_DerefPtrIterator_Block {
    pub begin_: DerefPtrIterator_Block,
    pub end_: DerefPtrIterator_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_21ef {
    pub begin_: TupleIterator_const_MapRef_ptr_33e1,
    pub end_: TupleIterator_const_MapRef_ptr_33e1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_4f37 {
    pub begin_: TupleIterator_1605,
    pub end_: TupleIterator_1605,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_BitsIterator_usize {
    pub begin_: BitsIterator_usize,
    pub end_: BitsIterator_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_ReverseIterator {
    pub begin_: RegListBase_Register_ReverseIterator,
    pub end_: RegListBase_Register_ReverseIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_Node_ptr_ptr {
    pub begin_: *mut *mut Node,
    pub end_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_OpIndexIterator {
    pub begin_: Graph_OpIndexIterator,
    pub end_: Graph_OpIndexIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_b68d {
    pub begin_: Graph_OperationIterator_const_Operation_const_Graph,
    pub end_: Graph_OperationIterator_const_Operation_const_Graph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_2d0e {
    pub begin_: Graph_OperationIterator_Operation_Graph,
    pub end_: Graph_OperationIterator_Operation_Graph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_Entry_ptr {
    pub begin_: *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry,
    pub end_: *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_RepeatIterator_Register {
    pub begin_: RepeatIterator_Register,
    pub end_: RepeatIterator_Register,
}

impl iterator_range_const_bool_ptr {
    #[inline]
    pub unsafe fn new(begin: *const bool, end: *const bool) -> Self { Self { begin_: begin, end_: end } }
}

impl iterator_range_const_CanonicalValueType_ptr {
    #[inline]
    pub unsafe fn new(begin: *const CanonicalValueType, end: *const CanonicalValueType) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_const_ValueType_ptr {
    #[inline]
    pub unsafe fn new(begin: *const ValueType, end: *const ValueType) -> Self { Self { begin_: begin, end_: end } }
}

impl iterator_range_97d6 {
    #[inline]
    pub unsafe fn new(begin: __hash_const_iterator_8a8b, end: __hash_const_iterator_8a8b) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_d88f0 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_77685 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_62f3c {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_1f4e4 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_10fc9 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_0fa23 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_e5073 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_0b7e2 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_3ad27 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_624ac {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range___iterator_0_eb411 {
    #[inline]
    pub unsafe fn new(
        begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
        end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_23c2 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_const_OpIndex_ptr, end: reverse_iterator_const_OpIndex_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_54c3 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_const_ValueType_ptr, end: reverse_iterator_const_ValueType_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_d005 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_311c, end: reverse_iterator_311c) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_d283 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_d50b, end: reverse_iterator_d50b) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_7128 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_d629, end: reverse_iterator_d629) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_c957 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_6574, end: reverse_iterator_6574) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_ef21 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_3fe6, end: reverse_iterator_3fe6) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_b42b {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
        end: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_fa74 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
        end: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_aadf {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
        end: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_2f0d {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_a732, end: reverse_iterator_a732) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_735a {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_9038, end: reverse_iterator_9038) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_99c5 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_80b1, end: reverse_iterator_80b1) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_f57a {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_a57e, end: reverse_iterator_a57e) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_88a41 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_6e30a,
        end: __Cr_reverse_iterator___iterator_0_6e30a,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_a78be {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_51cba,
        end: __Cr_reverse_iterator___iterator_0_51cba,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_c7bb1 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_55d60,
        end: __Cr_reverse_iterator___iterator_0_55d60,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_b68d9 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_d6a9d,
        end: __Cr_reverse_iterator___iterator_0_d6a9d,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_5f1b0 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_98e4b,
        end: __Cr_reverse_iterator___iterator_0_98e4b,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_93e99 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_df85a,
        end: __Cr_reverse_iterator___iterator_0_df85a,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_a266b {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_91708,
        end: __Cr_reverse_iterator___iterator_0_91708,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_6e3c0 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_70b00,
        end: __Cr_reverse_iterator___iterator_0_70b00,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_e7f7b {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_1dca0,
        end: __Cr_reverse_iterator___iterator_0_1dca0,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_98799 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_9fa39,
        end: __Cr_reverse_iterator___iterator_0_9fa39,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator___iterator_0_e6088 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator___iterator_0_660d0,
        end: __Cr_reverse_iterator___iterator_0_660d0,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_9d61 {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_DerefPtrIterator_const_Block,
        end: reverse_iterator_DerefPtrIterator_const_Block,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_7dfb {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_DerefPtrIterator_Block,
        end: reverse_iterator_DerefPtrIterator_Block,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_c1d4 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_FrameSummary_ptr, end: reverse_iterator_FrameSummary_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_dc49 {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_const_InstructionBlock_ptr_ptr,
        end: reverse_iterator_const_InstructionBlock_ptr_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_7859 {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_ScheduleGraphNode_ptr_ptr,
        end: reverse_iterator_ScheduleGraphNode_ptr_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_f61c {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_MoveOperands_ptr_ptr,
        end: reverse_iterator_MoveOperands_ptr_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_Node_ptr_ptr_093e9 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
        end: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_f3a9 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_PushParameter_ptr, end: reverse_iterator_PushParameter_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_reverse_iterator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_Block_ptr_ptr, end: reverse_iterator_Block_ptr_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_reverse_iterator_OpIndexIterator {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_OpIndexIterator, end: reverse_iterator_OpIndexIterator) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_91e4 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_1501, end: reverse_iterator_1501) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_94fc {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_21fe, end: reverse_iterator_21fe) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
        end: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_3a20 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_6a734,
        end: __Cr_reverse_iterator_LogEntry_ptr_6a734,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_a982 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_989eb {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
        end: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_d6e6 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_b8bcd {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
        end: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_2e95 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_6bce0 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_6c167,
        end: __Cr_reverse_iterator_LogEntry_ptr_6c167,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_4e95 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_39f07 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
        end: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_9084 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_1a5fc {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_562bf,
        end: __Cr_reverse_iterator_LogEntry_ptr_562bf,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_23ca {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
        end: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_7bd9 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_4318e {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
        end: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_6b99 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_f02ad {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
        end: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_419b {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_LogEntry_ptr_db257,
        end: __Cr_reverse_iterator_LogEntry_ptr_db257,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_27a2 {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
        end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_reverse_iterator_Move_ptr {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_Move_ptr, end: reverse_iterator_Move_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_12f8 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_BasicBlock_ptr_ptr, end: reverse_iterator_BasicBlock_ptr_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_e2ff {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_const_BasicBlock_ptr_ptr,
        end: reverse_iterator_const_BasicBlock_ptr_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_reverse_iterator_LoopHeader_ptr {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_LoopHeader_ptr, end: reverse_iterator_LoopHeader_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl base_iterator_range_reverse_iterator_Node_ptr_ptr_cd6fe {
    #[inline]
    pub unsafe fn new(
        begin: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
        end: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_0fbe {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator_RepeatIterator_Register,
        end: reverse_iterator_RepeatIterator_Register,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_2123 {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_LiftoffVarState_ptr, end: reverse_iterator_LiftoffVarState_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_reverse_iterator_ValueType_ptr {
    #[inline]
    pub unsafe fn new(begin: reverse_iterator_ValueType_ptr, end: reverse_iterator_ValueType_ptr) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn new(begin: DerefPtrIterator_const_Block, end: DerefPtrIterator_const_Block) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn new(begin: DerefPtrIterator_Block, end: DerefPtrIterator_Block) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_21ef {
    #[inline]
    pub unsafe fn new(begin: TupleIterator_const_MapRef_ptr_33e1, end: TupleIterator_const_MapRef_ptr_33e1) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_4f37 {
    #[inline]
    pub unsafe fn new(begin: TupleIterator_1605, end: TupleIterator_1605) -> Self { Self { begin_: begin, end_: end } }
}

impl iterator_range_BitsIterator_usize {
    #[inline]
    pub unsafe fn new(begin: BitsIterator_usize, end: BitsIterator_usize) -> Self { Self { begin_: begin, end_: end } }
}

impl iterator_range_ReverseIterator {
    #[inline]
    pub unsafe fn new(begin: RegListBase_Register_ReverseIterator, end: RegListBase_Register_ReverseIterator) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(begin: *mut *mut Node, end: *mut *mut Node) -> Self { Self { begin_: begin, end_: end } }
}

impl iterator_range_OpIndexIterator {
    #[inline]
    pub unsafe fn new(begin: Graph_OpIndexIterator, end: Graph_OpIndexIterator) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_b68d {
    #[inline]
    pub unsafe fn new(
        begin: Graph_OperationIterator_const_Operation_const_Graph,
        end: Graph_OperationIterator_const_Operation_const_Graph,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_2d0e {
    #[inline]
    pub unsafe fn new(
        begin: Graph_OperationIterator_Operation_Graph,
        end: Graph_OperationIterator_Operation_Graph,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_Entry_ptr {
    #[inline]
    pub unsafe fn new(
        begin: *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry,
        end: *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_RepeatIterator_Register {
    #[inline]
    pub unsafe fn new(begin: RepeatIterator_Register, end: RepeatIterator_Register) -> Self {
        Self { begin_: begin, end_: end }
    }
}

impl iterator_range_const_bool_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const bool { self.begin_ }
}

impl iterator_range_const_CanonicalValueType_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const CanonicalValueType { self.begin_ }
}

impl iterator_range_const_ValueType_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueType { self.begin_ }
}

impl iterator_range_97d6 {
    #[inline]
    pub unsafe fn begin(self) -> __hash_const_iterator_8a8b { self.begin_ }
}

impl iterator_range_23c2 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_const_OpIndex_ptr { self.begin_ }
}

impl iterator_range_54c3 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_const_ValueType_ptr { self.begin_ }
}

impl iterator_range_d005 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_311c { self.begin_ }
}

impl iterator_range_d283 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_d50b { self.begin_ }
}

impl iterator_range_7128 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_d629 { self.begin_ }
}

impl iterator_range_c957 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_6574 { self.begin_ }
}

impl iterator_range_ef21 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_3fe6 { self.begin_ }
}

impl iterator_range_b42b {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f { self.begin_ }
}

impl iterator_range_fa74 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 { self.begin_ }
}

impl iterator_range_aadf {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde { self.begin_ }
}

impl iterator_range_2f0d {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_a732 { self.begin_ }
}

impl iterator_range_735a {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_9038 { self.begin_ }
}

impl iterator_range_99c5 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_80b1 { self.begin_ }
}

impl iterator_range_f57a {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_a57e { self.begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_88a41 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_6e30a { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_a78be {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_51cba { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_c7bb1 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_55d60 { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_e7f7b {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_1dca0 { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_e6088 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_660d0 { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_a266b {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_91708 { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_6e3c0 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_70b00 { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_b68d9 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_d6a9d { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_93e99 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_df85a { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_5f1b0 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_98e4b { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_98799 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_9fa39 { (*this).begin_ }
}

impl iterator_range_9d61 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_DerefPtrIterator_const_Block { self.begin_ }
}

impl iterator_range_7dfb {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_DerefPtrIterator_Block { self.begin_ }
}

impl iterator_range_c1d4 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_FrameSummary_ptr { self.begin_ }
}

impl iterator_range_dc49 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_const_InstructionBlock_ptr_ptr { self.begin_ }
}

impl iterator_range_7859 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_ScheduleGraphNode_ptr_ptr { self.begin_ }
}

impl iterator_range_f61c {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_MoveOperands_ptr_ptr { self.begin_ }
}

impl base_iterator_range_reverse_iterator_Node_ptr_ptr_093e9 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_Node_ptr_ptr_ada73 { self.begin_ }
}

impl iterator_range_f3a9 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_PushParameter_ptr { self.begin_ }
}

impl iterator_range_reverse_iterator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_Block_ptr_ptr { self.begin_ }
}

impl iterator_range_reverse_iterator_OpIndexIterator {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> reverse_iterator_OpIndexIterator { (*this).begin_ }
}

impl iterator_range_91e4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> reverse_iterator_1501 { (*this).begin_ }
}

impl iterator_range_94fc {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> reverse_iterator_21fe { (*this).begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_d0c3c { self.begin_ }
}

impl iterator_range_3a20 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_6a734 { self.begin_ }
}

impl iterator_range_a982 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_989eb {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_2cbdd { self.begin_ }
}

impl iterator_range_d6e6 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_b8bcd {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_da5d8 { self.begin_ }
}

impl iterator_range_2e95 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_6bce0 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_6c167 { self.begin_ }
}

impl iterator_range_4e95 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_39f07 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_a85ba { self.begin_ }
}

impl iterator_range_9084 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_1a5fc {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_562bf { self.begin_ }
}

impl iterator_range_23ca {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_b48ea { self.begin_ }
}

impl iterator_range_7bd9 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_4318e {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_9e59e { self.begin_ }
}

impl iterator_range_6b99 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_f02ad {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_8ceda { self.begin_ }
}

impl iterator_range_419b {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 { self.begin_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_LogEntry_ptr_db257 { self.begin_ }
}

impl iterator_range_27a2 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 { self.begin_ }
}

impl iterator_range_reverse_iterator_Move_ptr {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_Move_ptr { self.begin_ }
}

impl iterator_range_12f8 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_BasicBlock_ptr_ptr { self.begin_ }
}

impl iterator_range_e2ff {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_const_BasicBlock_ptr_ptr { self.begin_ }
}

impl iterator_range_reverse_iterator_LoopHeader_ptr {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_LoopHeader_ptr { self.begin_ }
}

impl base_iterator_range_reverse_iterator_Node_ptr_ptr_cd6fe {
    #[inline]
    pub unsafe fn begin(self) -> __Cr_reverse_iterator_Node_ptr_ptr_c649c { self.begin_ }
}

impl iterator_range_0fbe {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_RepeatIterator_Register { self.begin_ }
}

impl iterator_range_2123 {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_LiftoffVarState_ptr { self.begin_ }
}

impl iterator_range_reverse_iterator_ValueType_ptr {
    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator_ValueType_ptr { self.begin_ }
}

impl iterator_range_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn begin(self) -> DerefPtrIterator_const_Block { self.begin_ }
}

impl iterator_range_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn begin(self) -> DerefPtrIterator_Block { self.begin_ }
}

impl iterator_range_21ef {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> TupleIterator_const_MapRef_ptr_33e1 { (*this).begin_ }
}

impl iterator_range_4f37 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> TupleIterator_1605 { (*this).begin_ }
}

impl iterator_range_BitsIterator_usize {
    #[inline]
    pub unsafe fn begin(self) -> BitsIterator_usize { self.begin_ }
}

impl iterator_range_ReverseIterator {
    #[inline]
    pub unsafe fn begin(self) -> RegListBase_Register_ReverseIterator { self.begin_ }
}

impl iterator_range_Node_ptr_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut Node { self.begin_ }
}

impl iterator_range_OpIndexIterator {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> Graph_OpIndexIterator { (*this).begin_ }
}

impl iterator_range_b68d {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> Graph_OperationIterator_const_Operation_const_Graph { (*this).begin_ }
}

impl iterator_range_2d0e {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> Graph_OperationIterator_Operation_Graph { (*this).begin_ }
}

impl iterator_range_Entry_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry { self.begin_ }
}

impl iterator_range_const_bool_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const bool { self.end_ }
}

impl iterator_range_const_CanonicalValueType_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const CanonicalValueType { self.end_ }
}

impl iterator_range_const_ValueType_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const ValueType { self.end_ }
}

impl iterator_range_97d6 {
    #[inline]
    pub unsafe fn end(self) -> __hash_const_iterator_8a8b { self.end_ }
}

impl iterator_range_23c2 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_const_OpIndex_ptr { self.end_ }
}

impl iterator_range_54c3 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_const_ValueType_ptr { self.end_ }
}

impl iterator_range_d005 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_311c { self.end_ }
}

impl iterator_range_d283 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_d50b { self.end_ }
}

impl iterator_range_7128 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_d629 { self.end_ }
}

impl iterator_range_c957 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_6574 { self.end_ }
}

impl iterator_range_ef21 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_3fe6 { self.end_ }
}

impl iterator_range_b42b {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f { self.end_ }
}

impl iterator_range_fa74 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 { self.end_ }
}

impl iterator_range_aadf {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde { self.end_ }
}

impl iterator_range_2f0d {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_a732 { self.end_ }
}

impl iterator_range_735a {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_9038 { self.end_ }
}

impl iterator_range_99c5 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_80b1 { self.end_ }
}

impl iterator_range_f57a {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_a57e { self.end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_88a41 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_6e30a { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_a78be {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_51cba { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_c7bb1 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_55d60 { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_e7f7b {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_1dca0 { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_e6088 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_660d0 { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_a266b {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_91708 { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_6e3c0 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_70b00 { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_b68d9 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_d6a9d { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_93e99 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_df85a { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_5f1b0 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_98e4b { (*this).end_ }
}

impl base_iterator_range_reverse_iterator___iterator_0_98799 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr_reverse_iterator___iterator_0_9fa39 { (*this).end_ }
}

impl iterator_range_9d61 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_DerefPtrIterator_const_Block { self.end_ }
}

impl iterator_range_7dfb {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_DerefPtrIterator_Block { self.end_ }
}

impl iterator_range_c1d4 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_FrameSummary_ptr { self.end_ }
}

impl iterator_range_dc49 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_const_InstructionBlock_ptr_ptr { self.end_ }
}

impl iterator_range_7859 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_ScheduleGraphNode_ptr_ptr { self.end_ }
}

impl iterator_range_f61c {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_MoveOperands_ptr_ptr { self.end_ }
}

impl base_iterator_range_reverse_iterator_Node_ptr_ptr_093e9 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_Node_ptr_ptr_ada73 { self.end_ }
}

impl iterator_range_f3a9 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_PushParameter_ptr { self.end_ }
}

impl iterator_range_reverse_iterator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_Block_ptr_ptr { self.end_ }
}

impl iterator_range_reverse_iterator_OpIndexIterator {
    #[inline]
    pub unsafe fn end(this: *const Self) -> reverse_iterator_OpIndexIterator { (*this).end_ }
}

impl iterator_range_91e4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> reverse_iterator_1501 { (*this).end_ }
}

impl iterator_range_94fc {
    #[inline]
    pub unsafe fn end(this: *const Self) -> reverse_iterator_21fe { (*this).end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_d0c3c { self.end_ }
}

impl iterator_range_3a20 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_6a734 { self.end_ }
}

impl iterator_range_a982 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_989eb {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_2cbdd { self.end_ }
}

impl iterator_range_d6e6 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_b8bcd {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_da5d8 { self.end_ }
}

impl iterator_range_2e95 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_6bce0 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_6c167 { self.end_ }
}

impl iterator_range_4e95 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_39f07 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_a85ba { self.end_ }
}

impl iterator_range_9084 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_1a5fc {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_562bf { self.end_ }
}

impl iterator_range_23ca {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_b48ea { self.end_ }
}

impl iterator_range_7bd9 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_4318e {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_9e59e { self.end_ }
}

impl iterator_range_6b99 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_f02ad {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_8ceda { self.end_ }
}

impl iterator_range_419b {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 { self.end_ }
}

impl base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_LogEntry_ptr_db257 { self.end_ }
}

impl iterator_range_27a2 {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 { self.end_ }
}

impl iterator_range_reverse_iterator_Move_ptr {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_Move_ptr { self.end_ }
}

impl iterator_range_12f8 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_BasicBlock_ptr_ptr { self.end_ }
}

impl iterator_range_e2ff {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_const_BasicBlock_ptr_ptr { self.end_ }
}

impl iterator_range_reverse_iterator_LoopHeader_ptr {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_LoopHeader_ptr { self.end_ }
}

impl base_iterator_range_reverse_iterator_Node_ptr_ptr_cd6fe {
    #[inline]
    pub unsafe fn end(self) -> __Cr_reverse_iterator_Node_ptr_ptr_c649c { self.end_ }
}

impl iterator_range_0fbe {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_RepeatIterator_Register { self.end_ }
}

impl iterator_range_2123 {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_LiftoffVarState_ptr { self.end_ }
}

impl iterator_range_reverse_iterator_ValueType_ptr {
    #[inline]
    pub unsafe fn end(self) -> reverse_iterator_ValueType_ptr { self.end_ }
}

impl iterator_range_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn end(self) -> DerefPtrIterator_const_Block { self.end_ }
}

impl iterator_range_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn end(self) -> DerefPtrIterator_Block { self.end_ }
}

impl iterator_range_21ef {
    #[inline]
    pub unsafe fn end(this: *const Self) -> TupleIterator_const_MapRef_ptr_33e1 { (*this).end_ }
}

impl iterator_range_4f37 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> TupleIterator_1605 { (*this).end_ }
}

impl iterator_range_BitsIterator_usize {
    #[inline]
    pub unsafe fn end(self) -> BitsIterator_usize { self.end_ }
}

impl iterator_range_ReverseIterator {
    #[inline]
    pub unsafe fn end(self) -> RegListBase_Register_ReverseIterator { self.end_ }
}

impl iterator_range_Node_ptr_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut Node { self.end_ }
}

impl iterator_range_OpIndexIterator {
    #[inline]
    pub unsafe fn end(this: *const Self) -> Graph_OpIndexIterator { (*this).end_ }
}

impl iterator_range_b68d {
    #[inline]
    pub unsafe fn end(this: *const Self) -> Graph_OperationIterator_const_Operation_const_Graph { (*this).end_ }
}

impl iterator_range_2d0e {
    #[inline]
    pub unsafe fn end(this: *const Self) -> Graph_OperationIterator_Operation_Graph { (*this).end_ }
}

impl iterator_range_Entry_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry { self.end_ }
}

impl base_iterator_range___iterator_0_d88f0 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_6e30a {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_84695((*this).end_)
    }
}

impl base_iterator_range___iterator_0_77685 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_51cba {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d90a1((*this).end_)
    }
}

impl base_iterator_range___iterator_0_62f3c {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_55d60 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_31be1((*this).end_)
    }
}

impl base_iterator_range___iterator_0_e5073 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_91708 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f16f4((*this).end_)
    }
}

impl base_iterator_range___iterator_0_0fa23 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_98e4b {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_1e76e((*this).end_)
    }
}

impl base_iterator_range___iterator_0_eb411 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_9fa39 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_68f5c((*this).end_)
    }
}

impl base_iterator_range___iterator_0_1f4e4 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_660d0 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_8380c((*this).end_)
    }
}

impl base_iterator_range___iterator_0_0b7e2 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_70b00 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f9e8b((*this).end_)
    }
}

impl base_iterator_range___iterator_0_624ac {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_1dca0 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_29d19((*this).end_)
    }
}

impl base_iterator_range___iterator_0_3ad27 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_df85a {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_bdc7f((*this).end_)
    }
}

impl base_iterator_range___iterator_0_10fc9 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> __Cr_reverse_iterator___iterator_0_d6a9d {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d81f0((*this).end_)
    }
}

impl iterator_range_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator_DerefPtrIterator_const_Block {
        make_reverse_iterator_DerefPtrIterator_const_Block(self.end_)
    }
}

impl iterator_range_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator_DerefPtrIterator_Block {
        make_reverse_iterator_DerefPtrIterator_Block(self.end_)
    }
}

impl iterator_range_OpIndexIterator {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_OpIndexIterator {
        make_reverse_iterator_OpIndexIterator((*this).end_)
    }
}

impl iterator_range_b68d {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_1501 { make_reverse_iterator_01b2((*this).end_) }
}

impl iterator_range_2d0e {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_21fe { make_reverse_iterator_b631((*this).end_) }
}

impl iterator_range_RepeatIterator_Register {
    #[inline]
    pub unsafe fn rbegin(self) -> reverse_iterator_RepeatIterator_Register {
        make_reverse_iterator_RepeatIterator_Register(self.end_)
    }
}

impl base_iterator_range___iterator_0_d88f0 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_6e30a {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_84695((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_77685 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_51cba {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d90a1((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_62f3c {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_55d60 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_31be1((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_e5073 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_91708 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f16f4((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_0fa23 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_98e4b {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_1e76e((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_eb411 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_9fa39 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_68f5c((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_1f4e4 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_660d0 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_8380c((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_0b7e2 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_70b00 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_f9e8b((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_624ac {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_1dca0 {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_29d19((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_3ad27 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_df85a {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_bdc7f((*this).begin_)
    }
}

impl base_iterator_range___iterator_0_10fc9 {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> __Cr_reverse_iterator___iterator_0_d6a9d {
        __Cr_make_reverse_iterator___iterator_0___iterator_0_306_d81f0((*this).begin_)
    }
}

impl iterator_range_DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator_DerefPtrIterator_const_Block {
        make_reverse_iterator_DerefPtrIterator_const_Block(self.begin_)
    }
}

impl iterator_range_DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator_DerefPtrIterator_Block {
        make_reverse_iterator_DerefPtrIterator_Block(self.begin_)
    }
}

impl iterator_range_OpIndexIterator {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_OpIndexIterator {
        make_reverse_iterator_OpIndexIterator((*this).begin_)
    }
}

impl iterator_range_b68d {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_1501 { make_reverse_iterator_01b2((*this).begin_) }
}

impl iterator_range_2d0e {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_21fe { make_reverse_iterator_b631((*this).begin_) }
}

impl iterator_range_RepeatIterator_Register {
    #[inline]
    pub unsafe fn rend(self) -> reverse_iterator_RepeatIterator_Register {
        make_reverse_iterator_RepeatIterator_Register(self.begin_)
    }
}

pub unsafe fn make_iterator_range_a7a0(
    begin: __hash_const_iterator_8a8b,
    end: __hash_const_iterator_8a8b,
) -> iterator_range_97d6 {
    iterator_range_97d6::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_d2bd2(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_06745,
) -> base_iterator_range___iterator_0_d88f0 {
    base_iterator_range___iterator_0_d88f0::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_f30bd(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_14ffe,
) -> base_iterator_range___iterator_0_77685 {
    base_iterator_range___iterator_0_77685::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_02d06(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_bb770,
) -> base_iterator_range___iterator_0_62f3c {
    base_iterator_range___iterator_0_62f3c::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_abe52(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_35626,
) -> base_iterator_range___iterator_0_1f4e4 {
    base_iterator_range___iterator_0_1f4e4::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_aeb56(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_e4867,
) -> base_iterator_range___iterator_0_10fc9 {
    base_iterator_range___iterator_0_10fc9::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_32517(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3fe80,
) -> base_iterator_range___iterator_0_0fa23 {
    base_iterator_range___iterator_0_0fa23::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_6fbe7(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_3a9d6,
) -> base_iterator_range___iterator_0_e5073 {
    base_iterator_range___iterator_0_e5073::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_155fd(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_f4b39,
) -> base_iterator_range___iterator_0_0b7e2 {
    base_iterator_range___iterator_0_0b7e2::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_34b06(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_05fc0,
) -> base_iterator_range___iterator_0_3ad27 {
    base_iterator_range___iterator_0_3ad27::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_dc2c6(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_c2ff2,
) -> base_iterator_range___iterator_0_624ac {
    base_iterator_range___iterator_0_624ac::new(begin, end)
}

pub unsafe fn base_make_iterator_range___iterator_0___iterator_0___iterator_0_66_cb71a(
    begin: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
    end: ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_6ea95,
) -> base_iterator_range___iterator_0_eb411 {
    base_iterator_range___iterator_0_eb411::new(begin, end)
}

pub unsafe fn make_iterator_range_7844(
    begin: reverse_iterator_const_OpIndex_ptr,
    end: reverse_iterator_const_OpIndex_ptr,
) -> iterator_range_23c2 {
    iterator_range_23c2::new(begin, end)
}

pub unsafe fn make_iterator_range_5400(
    begin: reverse_iterator_const_ValueType_ptr,
    end: reverse_iterator_const_ValueType_ptr,
) -> iterator_range_54c3 {
    iterator_range_54c3::new(begin, end)
}

pub unsafe fn make_iterator_range_490a(
    begin: reverse_iterator_311c,
    end: reverse_iterator_311c,
) -> iterator_range_d005 {
    iterator_range_d005::new(begin, end)
}

pub unsafe fn make_iterator_range_380c(
    begin: reverse_iterator_d50b,
    end: reverse_iterator_d50b,
) -> iterator_range_d283 {
    iterator_range_d283::new(begin, end)
}

pub unsafe fn make_iterator_range_5fd7(
    begin: reverse_iterator_d629,
    end: reverse_iterator_d629,
) -> iterator_range_7128 {
    iterator_range_7128::new(begin, end)
}

pub unsafe fn make_iterator_range_121c(
    begin: reverse_iterator_6574,
    end: reverse_iterator_6574,
) -> iterator_range_c957 {
    iterator_range_c957::new(begin, end)
}

pub unsafe fn make_iterator_range_3751(
    begin: reverse_iterator_3fe6,
    end: reverse_iterator_3fe6,
) -> iterator_range_ef21 {
    iterator_range_ef21::new(begin, end)
}

pub unsafe fn make_iterator_range_a321(
    begin: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
    end: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
) -> iterator_range_b42b {
    iterator_range_b42b::new(begin, end)
}

pub unsafe fn make_iterator_range_d600(
    begin: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
    end: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
) -> iterator_range_fa74 {
    iterator_range_fa74::new(begin, end)
}

pub unsafe fn make_iterator_range_f528(
    begin: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
    end: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
) -> iterator_range_aadf {
    iterator_range_aadf::new(begin, end)
}

pub unsafe fn make_iterator_range_1cbc(
    begin: reverse_iterator_a732,
    end: reverse_iterator_a732,
) -> iterator_range_2f0d {
    iterator_range_2f0d::new(begin, end)
}

pub unsafe fn make_iterator_range_0658(
    begin: reverse_iterator_9038,
    end: reverse_iterator_9038,
) -> iterator_range_735a {
    iterator_range_735a::new(begin, end)
}

pub unsafe fn make_iterator_range_ff03(
    begin: reverse_iterator_80b1,
    end: reverse_iterator_80b1,
) -> iterator_range_99c5 {
    iterator_range_99c5::new(begin, end)
}

pub unsafe fn make_iterator_range_fe50(
    begin: reverse_iterator_a57e,
    end: reverse_iterator_a57e,
) -> iterator_range_f57a {
    iterator_range_f57a::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__7cad2(
    begin: __Cr_reverse_iterator___iterator_0_6e30a,
    end: __Cr_reverse_iterator___iterator_0_6e30a,
) -> base_iterator_range_reverse_iterator___iterator_0_88a41 {
    base_iterator_range_reverse_iterator___iterator_0_88a41::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__b308a(
    begin: __Cr_reverse_iterator___iterator_0_51cba,
    end: __Cr_reverse_iterator___iterator_0_51cba,
) -> base_iterator_range_reverse_iterator___iterator_0_a78be {
    base_iterator_range_reverse_iterator___iterator_0_a78be::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__0e5dc(
    begin: __Cr_reverse_iterator___iterator_0_55d60,
    end: __Cr_reverse_iterator___iterator_0_55d60,
) -> base_iterator_range_reverse_iterator___iterator_0_c7bb1 {
    base_iterator_range_reverse_iterator___iterator_0_c7bb1::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__bc602(
    begin: __Cr_reverse_iterator___iterator_0_d6a9d,
    end: __Cr_reverse_iterator___iterator_0_d6a9d,
) -> base_iterator_range_reverse_iterator___iterator_0_b68d9 {
    base_iterator_range_reverse_iterator___iterator_0_b68d9::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__f966e(
    begin: __Cr_reverse_iterator___iterator_0_98e4b,
    end: __Cr_reverse_iterator___iterator_0_98e4b,
) -> base_iterator_range_reverse_iterator___iterator_0_5f1b0 {
    base_iterator_range_reverse_iterator___iterator_0_5f1b0::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__aed23(
    begin: __Cr_reverse_iterator___iterator_0_df85a,
    end: __Cr_reverse_iterator___iterator_0_df85a,
) -> base_iterator_range_reverse_iterator___iterator_0_93e99 {
    base_iterator_range_reverse_iterator___iterator_0_93e99::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__b05d8(
    begin: __Cr_reverse_iterator___iterator_0_91708,
    end: __Cr_reverse_iterator___iterator_0_91708,
) -> base_iterator_range_reverse_iterator___iterator_0_a266b {
    base_iterator_range_reverse_iterator___iterator_0_a266b::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__6058a(
    begin: __Cr_reverse_iterator___iterator_0_70b00,
    end: __Cr_reverse_iterator___iterator_0_70b00,
) -> base_iterator_range_reverse_iterator___iterator_0_6e3c0 {
    base_iterator_range_reverse_iterator___iterator_0_6e3c0::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__357e4(
    begin: __Cr_reverse_iterator___iterator_0_1dca0,
    end: __Cr_reverse_iterator___iterator_0_1dca0,
) -> base_iterator_range_reverse_iterator___iterator_0_e7f7b {
    base_iterator_range_reverse_iterator___iterator_0_e7f7b::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__46dfa(
    begin: __Cr_reverse_iterator___iterator_0_9fa39,
    end: __Cr_reverse_iterator___iterator_0_9fa39,
) -> base_iterator_range_reverse_iterator___iterator_0_98799 {
    base_iterator_range_reverse_iterator___iterator_0_98799::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__9f396(
    begin: __Cr_reverse_iterator___iterator_0_660d0,
    end: __Cr_reverse_iterator___iterator_0_660d0,
) -> base_iterator_range_reverse_iterator___iterator_0_e6088 {
    base_iterator_range_reverse_iterator___iterator_0_e6088::new(begin, end)
}

pub unsafe fn make_iterator_range_30fa(
    begin: reverse_iterator_DerefPtrIterator_const_Block,
    end: reverse_iterator_DerefPtrIterator_const_Block,
) -> iterator_range_9d61 {
    iterator_range_9d61::new(begin, end)
}

pub unsafe fn make_iterator_range_3e36(
    begin: reverse_iterator_DerefPtrIterator_Block,
    end: reverse_iterator_DerefPtrIterator_Block,
) -> iterator_range_7dfb {
    iterator_range_7dfb::new(begin, end)
}

pub unsafe fn make_iterator_range_f5cb(
    begin: reverse_iterator_FrameSummary_ptr,
    end: reverse_iterator_FrameSummary_ptr,
) -> iterator_range_c1d4 {
    iterator_range_c1d4::new(begin, end)
}

pub unsafe fn make_iterator_range_6bc0(
    begin: reverse_iterator_const_InstructionBlock_ptr_ptr,
    end: reverse_iterator_const_InstructionBlock_ptr_ptr,
) -> iterator_range_dc49 {
    iterator_range_dc49::new(begin, end)
}

pub unsafe fn make_iterator_range_0237(
    begin: reverse_iterator_ScheduleGraphNode_ptr_ptr,
    end: reverse_iterator_ScheduleGraphNode_ptr_ptr,
) -> iterator_range_7859 {
    iterator_range_7859::new(begin, end)
}

pub unsafe fn make_iterator_range_b2f9(
    begin: reverse_iterator_MoveOperands_ptr_ptr,
    end: reverse_iterator_MoveOperands_ptr_ptr,
) -> iterator_range_f61c {
    iterator_range_f61c::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_reverse_iterator__95dc9(
    begin: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
    end: __Cr_reverse_iterator_Node_ptr_ptr_ada73,
) -> base_iterator_range_reverse_iterator_Node_ptr_ptr_093e9 {
    base_iterator_range_reverse_iterator_Node_ptr_ptr_093e9::new(begin, end)
}

pub unsafe fn make_iterator_range_3dc8(
    begin: reverse_iterator_PushParameter_ptr,
    end: reverse_iterator_PushParameter_ptr,
) -> iterator_range_f3a9 {
    iterator_range_f3a9::new(begin, end)
}

pub unsafe fn make_iterator_range_reverse_iterator_Block_ptr_ptr(
    begin: reverse_iterator_Block_ptr_ptr,
    end: reverse_iterator_Block_ptr_ptr,
) -> iterator_range_reverse_iterator_Block_ptr_ptr {
    iterator_range_reverse_iterator_Block_ptr_ptr::new(begin, end)
}

pub unsafe fn make_iterator_range_reverse_iterator_OpIndexIterator(
    begin: reverse_iterator_OpIndexIterator,
    end: reverse_iterator_OpIndexIterator,
) -> iterator_range_reverse_iterator_OpIndexIterator {
    iterator_range_reverse_iterator_OpIndexIterator::new(begin, end)
}

pub unsafe fn make_iterator_range_f59a(
    begin: reverse_iterator_1501,
    end: reverse_iterator_1501,
) -> iterator_range_91e4 {
    iterator_range_91e4::new(begin, end)
}

pub unsafe fn make_iterator_range_c8f6(
    begin: reverse_iterator_21fe,
    end: reverse_iterator_21fe,
) -> iterator_range_94fc {
    iterator_range_94fc::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__6f58d(
    begin: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
    end: __Cr_reverse_iterator_LogEntry_ptr_d0c3c,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04 {
    base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04::new(begin, end)
}

pub unsafe fn make_iterator_range_5922(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040,
) -> iterator_range_3a20 {
    iterator_range_3a20::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__b2a9e(
    begin: __Cr_reverse_iterator_LogEntry_ptr_6a734,
    end: __Cr_reverse_iterator_LogEntry_ptr_6a734,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4 {
    base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4::new(begin, end)
}

pub unsafe fn make_iterator_range_aa81(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
) -> iterator_range_a982 {
    iterator_range_a982::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__fab61(
    begin: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
    end: __Cr_reverse_iterator_LogEntry_ptr_2cbdd,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_989eb {
    base_iterator_range_reverse_iterator_LogEntry_ptr_989eb::new(begin, end)
}

pub unsafe fn make_iterator_range_51d8(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127,
) -> iterator_range_d6e6 {
    iterator_range_d6e6::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__0df63(
    begin: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
    end: __Cr_reverse_iterator_LogEntry_ptr_da5d8,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_b8bcd {
    base_iterator_range_reverse_iterator_LogEntry_ptr_b8bcd::new(begin, end)
}

pub unsafe fn make_iterator_range_9181(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
) -> iterator_range_2e95 {
    iterator_range_2e95::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__fc75c(
    begin: __Cr_reverse_iterator_LogEntry_ptr_6c167,
    end: __Cr_reverse_iterator_LogEntry_ptr_6c167,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_6bce0 {
    base_iterator_range_reverse_iterator_LogEntry_ptr_6bce0::new(begin, end)
}

pub unsafe fn make_iterator_range_7416(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
) -> iterator_range_4e95 {
    iterator_range_4e95::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__fdea4(
    begin: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
    end: __Cr_reverse_iterator_LogEntry_ptr_a85ba,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_39f07 {
    base_iterator_range_reverse_iterator_LogEntry_ptr_39f07::new(begin, end)
}

pub unsafe fn make_iterator_range_f14f(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
) -> iterator_range_9084 {
    iterator_range_9084::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__76807(
    begin: __Cr_reverse_iterator_LogEntry_ptr_562bf,
    end: __Cr_reverse_iterator_LogEntry_ptr_562bf,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_1a5fc {
    base_iterator_range_reverse_iterator_LogEntry_ptr_1a5fc::new(begin, end)
}

pub unsafe fn make_iterator_range_2e25(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
) -> iterator_range_23ca {
    iterator_range_23ca::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__7805c(
    begin: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
    end: __Cr_reverse_iterator_LogEntry_ptr_b48ea,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8 {
    base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8::new(begin, end)
}

pub unsafe fn make_iterator_range_6a17(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea,
) -> iterator_range_7bd9 {
    iterator_range_7bd9::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__f24ec(
    begin: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
    end: __Cr_reverse_iterator_LogEntry_ptr_9e59e,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_4318e {
    base_iterator_range_reverse_iterator_LogEntry_ptr_4318e::new(begin, end)
}

pub unsafe fn make_iterator_range_c1a4(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de,
) -> iterator_range_6b99 {
    iterator_range_6b99::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__ef226(
    begin: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
    end: __Cr_reverse_iterator_LogEntry_ptr_8ceda,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_f02ad {
    base_iterator_range_reverse_iterator_LogEntry_ptr_f02ad::new(begin, end)
}

pub unsafe fn make_iterator_range_2404(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110,
) -> iterator_range_419b {
    iterator_range_419b::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__a801b(
    begin: __Cr_reverse_iterator_LogEntry_ptr_db257,
    end: __Cr_reverse_iterator_LogEntry_ptr_db257,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88 {
    base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88::new(begin, end)
}

pub unsafe fn make_iterator_range_2ad8(
    begin: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
    end: __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
) -> iterator_range_27a2 {
    iterator_range_27a2::new(begin, end)
}

pub unsafe fn make_iterator_range_reverse_iterator_Move_ptr(
    begin: reverse_iterator_Move_ptr,
    end: reverse_iterator_Move_ptr,
) -> iterator_range_reverse_iterator_Move_ptr {
    iterator_range_reverse_iterator_Move_ptr::new(begin, end)
}

pub unsafe fn make_iterator_range_cd98(
    begin: reverse_iterator_BasicBlock_ptr_ptr,
    end: reverse_iterator_BasicBlock_ptr_ptr,
) -> iterator_range_12f8 {
    iterator_range_12f8::new(begin, end)
}

pub unsafe fn make_iterator_range_8f18(
    begin: reverse_iterator_const_BasicBlock_ptr_ptr,
    end: reverse_iterator_const_BasicBlock_ptr_ptr,
) -> iterator_range_e2ff {
    iterator_range_e2ff::new(begin, end)
}

pub unsafe fn make_iterator_range_reverse_iterator_LoopHeader_ptr(
    begin: reverse_iterator_LoopHeader_ptr,
    end: reverse_iterator_LoopHeader_ptr,
) -> iterator_range_reverse_iterator_LoopHeader_ptr {
    iterator_range_reverse_iterator_LoopHeader_ptr::new(begin, end)
}

pub unsafe fn base_make_iterator_range_reverse_iterator_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_reverse_iterator__dc9b2(
    begin: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
    end: __Cr_reverse_iterator_Node_ptr_ptr_c649c,
) -> base_iterator_range_reverse_iterator_Node_ptr_ptr_cd6fe {
    base_iterator_range_reverse_iterator_Node_ptr_ptr_cd6fe::new(begin, end)
}

pub unsafe fn make_iterator_range_2484(
    begin: reverse_iterator_RepeatIterator_Register,
    end: reverse_iterator_RepeatIterator_Register,
) -> iterator_range_0fbe {
    iterator_range_0fbe::new(begin, end)
}

pub unsafe fn make_iterator_range_720d(
    begin: reverse_iterator_LiftoffVarState_ptr,
    end: reverse_iterator_LiftoffVarState_ptr,
) -> iterator_range_2123 {
    iterator_range_2123::new(begin, end)
}

pub unsafe fn make_iterator_range_reverse_iterator_ValueType_ptr(
    begin: reverse_iterator_ValueType_ptr,
    end: reverse_iterator_ValueType_ptr,
) -> iterator_range_reverse_iterator_ValueType_ptr {
    iterator_range_reverse_iterator_ValueType_ptr::new(begin, end)
}

pub unsafe fn make_iterator_range_f679(
    begin: TupleIterator_const_MapRef_ptr_33e1,
    end: TupleIterator_const_MapRef_ptr_33e1,
) -> iterator_range_21ef {
    iterator_range_21ef::new(begin, end)
}

pub unsafe fn make_iterator_range_a496(begin: TupleIterator_1605, end: TupleIterator_1605) -> iterator_range_4f37 {
    iterator_range_4f37::new(begin, end)
}

pub unsafe fn make_iterator_range_BitsIterator_usize(
    begin: BitsIterator_usize,
    end: BitsIterator_usize,
) -> iterator_range_BitsIterator_usize {
    iterator_range_BitsIterator_usize::new(begin, end)
}

pub unsafe fn make_iterator_range_ReverseIterator(
    begin: RegListBase_Register_ReverseIterator,
    end: RegListBase_Register_ReverseIterator,
) -> iterator_range_ReverseIterator {
    iterator_range_ReverseIterator::new(begin, end)
}

pub unsafe fn make_iterator_range_OpIndexIterator(
    begin: Graph_OpIndexIterator,
    end: Graph_OpIndexIterator,
) -> iterator_range_OpIndexIterator {
    iterator_range_OpIndexIterator::new(begin, end)
}

pub unsafe fn make_iterator_range_ef99(
    begin: Graph_OperationIterator_const_Operation_const_Graph,
    end: Graph_OperationIterator_const_Operation_const_Graph,
) -> iterator_range_b68d {
    iterator_range_b68d::new(begin, end)
}

pub unsafe fn make_iterator_range_Entry_ptr(
    begin: *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry,
    end: *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry,
) -> iterator_range_Entry_ptr {
    iterator_range_Entry_ptr::new(begin, end)
}

pub unsafe fn make_iterator_range_RepeatIterator_Register(
    begin: RepeatIterator_Register,
    end: RepeatIterator_Register,
) -> iterator_range_RepeatIterator_Register {
    iterator_range_RepeatIterator_Register::new(begin, end)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerefPtrIterator_const_Block {
    pub ptr: *const *const Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerefPtrIterator_Block {
    pub ptr: *const *mut Block,
}

impl DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn new(ptr: *const *const Block) -> Self { Self { ptr } }
}

impl DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn new(ptr: *const *mut Block) -> Self { Self { ptr } }
}

impl DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Block { *self.ptr }
}

impl DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Block { *self.ptr }
}

impl DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.add(1);
        this
    }
}

impl DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.add(1);
        this
    }
}

impl DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.sub(1);
        this
    }
}

impl DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.sub(1);
        this
    }
}

impl DerefPtrIterator_const_Block {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr == other.ptr }
}

impl DerefPtrIterator_Block {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr == other.ptr }
}

// {Reversed} returns a container adapter usable in a range-based "for"
// statement for iterating a reversible container in reverse order.
//
// Example:
//
//   std::vector<int> v = ...;
//   for (int i : base::Reversed(v)) {
//     // iterates through v from back to front
//   }
//
// The signature avoids binding to temporaries (T&& / const T&) on purpose. The
// lifetime of a temporary would not extend to a range-based for loop using it.
pub unsafe fn Reversed_const_vector_CodeEntry_ptr(t: *const vector_CodeEntry_ptr) -> iterator_range_2f0d {
    make_iterator_range_1cbc(rbegin_vector_CodeEntry_ptr(t), rend_vector_CodeEntry_ptr(t))
}

pub unsafe fn Reversed_const_ProfileStackTrace(t: *const ProfileStackTrace) -> iterator_range_c957 {
    make_iterator_range_121c(rbegin_ProfileStackTrace(t), rend_ProfileStackTrace(t))
}

pub unsafe fn Reversed_const_vector_VirtualMemory(t: *const vector_VirtualMemory) -> iterator_range_ef21 {
    make_iterator_range_3751(rbegin_vector_VirtualMemory(t), rend_vector_VirtualMemory(t))
}

pub unsafe fn Reversed_const_SmallVector_Move_16(
    t: *const SmallVector_Move_16,
) -> iterator_range_reverse_iterator_Move_ptr {
    make_iterator_range_reverse_iterator_Move_ptr(rbegin_SmallVector_Move_16(t), rend_SmallVector_Move_16(t))
}

pub unsafe fn Reversed_const_RegListBase_Register(t: RegListBase_Register) -> iterator_range_ReverseIterator {
    make_iterator_range_ReverseIterator(rbegin_RegListBase_Register_57(t), rend_RegListBase_Register_71(t))
}

pub unsafe fn Reversed_302a(t: *const ZoneVector_InstructionBlock_ptr) -> iterator_range_dc49 {
    make_iterator_range_6bc0(rbegin_ZoneVector_InstructionBlock_ptr(t), rend_ZoneVector_InstructionBlock_ptr(t))
}

pub unsafe fn base_Reversed_set_Segment_set_Segment_ref_104_1c2ba(
    t: *mut __Cr_set_Segment_bc791,
) -> iterator_range_d005 {
    make_iterator_range_490a(
        __Cr_rbegin_set_Segment_set_Segment_ref_50_94dde(t),
        __Cr_rend_set_Segment_set_Segment_ref_64_bbf02(t),
    )
}

pub unsafe fn base_Reversed_set_Segment_set_Segment_ref_104_3deef(
    t: *mut __Cr_set_Segment_8024b,
) -> iterator_range_d283 {
    make_iterator_range_380c(
        __Cr_rbegin_set_Segment_set_Segment_ref_50_ad7d0(t),
        __Cr_rend_set_Segment_set_Segment_ref_64_2e238(t),
    )
}

pub unsafe fn base_Reversed_set_Segment_set_Segment_ref_104_e0fad(
    t: *mut __Cr_set_Segment_918ac,
) -> iterator_range_7128 {
    make_iterator_range_5fd7(
        __Cr_rbegin_set_Segment_set_Segment_ref_50_3299c(t),
        __Cr_rend_set_Segment_set_Segment_ref_64_eb144(t),
    )
}

pub unsafe fn base_Reversed_vector_Chunk_vector_Chunk_ref_104_b518b(
    t: *mut __Cr_vector_Chunk_9d677,
) -> iterator_range_b42b {
    make_iterator_range_a321(
        __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_90eb4(t),
        __Cr_rend_vector_Chunk_vector_Chunk_ref_64_64507(t),
    )
}

pub unsafe fn base_Reversed_vector_Chunk_vector_Chunk_ref_104_68112(
    t: *mut __Cr_vector_Chunk_a85c2,
) -> iterator_range_fa74 {
    make_iterator_range_d600(
        __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_f5c2e(t),
        __Cr_rend_vector_Chunk_vector_Chunk_ref_64_f6b8d(t),
    )
}

pub unsafe fn base_Reversed_vector_Chunk_vector_Chunk_ref_104_bf8fa(
    t: *mut __Cr_vector_Chunk_72ce0,
) -> iterator_range_aadf {
    make_iterator_range_f528(
        __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_7b052(t),
        __Cr_rend_vector_Chunk_vector_Chunk_ref_64_a5db5(t),
    )
}

pub unsafe fn Reversed_vector_ContextChainElement(t: *mut vector_ContextChainElement) -> iterator_range_735a {
    make_iterator_range_0658(rbegin_vector_ContextChainElement(t), rend_vector_ContextChainElement(t))
}

pub unsafe fn Reversed_vector_Handle_SharedFunctionInfo(
    t: *mut vector_Handle_SharedFunctionInfo,
) -> iterator_range_99c5 {
    make_iterator_range_ff03(rbegin_vector_Handle_SharedFunctionInfo(t), rend_vector_Handle_SharedFunctionInfo(t))
}

pub unsafe fn Reversed_vector_Tagged_SharedFunctionInfo(
    t: *mut vector_Tagged_SharedFunctionInfo,
) -> iterator_range_f57a {
    make_iterator_range_fe50(rbegin_vector_Tagged_SharedFunctionInfo(t), rend_vector_Tagged_SharedFunctionInfo(t))
}

pub unsafe fn Reversed_SmallVector_FrameSummary_3(t: *mut SmallVector_FrameSummary_3) -> iterator_range_c1d4 {
    make_iterator_range_f5cb(rbegin_SmallVector_FrameSummary_3(t), rend_SmallVector_FrameSummary_3(t))
}

pub unsafe fn Reversed_SmallVector_Block_ptr_32(
    t: *mut SmallVector_Block_ptr_32,
) -> iterator_range_reverse_iterator_Block_ptr_ptr {
    make_iterator_range_reverse_iterator_Block_ptr_ptr(
        rbegin_SmallVector_Block_ptr_32(t),
        rend_SmallVector_Block_ptr_32(t),
    )
}

pub unsafe fn Reversed_UniqueArray_ValueType(
    t: *mut UniqueArray_ValueType,
) -> iterator_range_reverse_iterator_ValueType_ptr {
    make_iterator_range_reverse_iterator_ValueType_ptr(rbegin_UniqueArray_ValueType(t), rend_UniqueArray_ValueType(t))
}

pub unsafe fn Reversed_Vector_const_OpIndex(t: Vector_const_OpIndex) -> iterator_range_23c2 {
    make_iterator_range_7844(rbegin_Vector_const_OpIndex(t), rend_Vector_const_OpIndex(t))
}

pub unsafe fn Reversed_Vector_const_ValueType(t: Vector_const_ValueType) -> iterator_range_54c3 {
    make_iterator_range_5400(rbegin_Vector_const_ValueType(t), rend_Vector_const_ValueType(t))
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_e7649(
    t: base_Vector_LogEntry_7f1f9,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04 {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__6f58d(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_aacee(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_2a5f4(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_aa854(
    t: base_Vector_LogEntry_4080d,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4 {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__b2a9e(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_a1897(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_698dc(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_d7557(
    t: base_Vector_LogEntry_77ca8,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_989eb {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__fab61(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_a3614(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_dae92(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_036f3(
    t: base_Vector_LogEntry_004ae,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_b8bcd {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__0df63(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_7b675(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_59caa(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_07442(
    t: base_Vector_LogEntry_f0939,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_6bce0 {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__fc75c(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_70dd9(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_7e16d(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_872af(
    t: base_Vector_LogEntry_e5094,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_39f07 {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__fdea4(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_0a794(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_2765b(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_44892(
    t: base_Vector_LogEntry_7e473,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_1a5fc {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__76807(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_b49e2(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_3e6dd(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_f8a11(
    t: base_Vector_LogEntry_09994,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8 {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__7805c(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_0925c(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_61535(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_51389(
    t: base_Vector_LogEntry_c2350,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_4318e {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__f24ec(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_2caea(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_019a5(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_105bb(
    t: base_Vector_LogEntry_bf215,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_f02ad {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__ef226(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_b69f0(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_01509(t),
    )
}

pub unsafe fn base_Reversed_Vector_LogEntry_Vector_LogEntry_ref_104_199a0(
    t: base_Vector_LogEntry_1c4ff,
) -> base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88 {
    base_make_iterator_range_reverse_iterator_LogEntry_ptr_reverse_iterator_LogEntry_ptr_reverse_iterator__a801b(
        __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_07e74(t),
        __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_10c0b(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_e668c(
    t: *mut base_iterator_range___iterator_0_d88f0,
) -> base_iterator_range_reverse_iterator___iterator_0_88a41 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__7cad2(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_4ddc0(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_b03b8(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_1b053(
    t: *mut base_iterator_range___iterator_0_77685,
) -> base_iterator_range_reverse_iterator___iterator_0_a78be {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__b308a(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_8dd68(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_98eee(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_0ee79(
    t: *mut base_iterator_range___iterator_0_62f3c,
) -> base_iterator_range_reverse_iterator___iterator_0_c7bb1 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__0e5dc(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_15c36(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_8690e(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_eadb4(
    t: *mut base_iterator_range___iterator_0_e5073,
) -> base_iterator_range_reverse_iterator___iterator_0_a266b {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__b05d8(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_2a82f(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_5f1ca(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_d9e1c(
    t: *mut base_iterator_range___iterator_0_0fa23,
) -> base_iterator_range_reverse_iterator___iterator_0_5f1b0 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__f966e(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_99ae5(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_5df47(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_e2ba6(
    t: *mut base_iterator_range___iterator_0_eb411,
) -> base_iterator_range_reverse_iterator___iterator_0_98799 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__46dfa(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_5ddbe(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_d23cc(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_3c832(
    t: *mut base_iterator_range___iterator_0_1f4e4,
) -> base_iterator_range_reverse_iterator___iterator_0_e6088 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__9f396(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_6170a(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_dbaf7(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_93681(
    t: *mut base_iterator_range___iterator_0_0b7e2,
) -> base_iterator_range_reverse_iterator___iterator_0_6e3c0 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__6058a(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_1c985(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9e06d(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_64dd7(
    t: *mut base_iterator_range___iterator_0_624ac,
) -> base_iterator_range_reverse_iterator___iterator_0_e7f7b {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__357e4(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_5d7ea(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9306e(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_77557(
    t: *mut base_iterator_range___iterator_0_3ad27,
) -> base_iterator_range_reverse_iterator___iterator_0_93e99 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__aed23(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_3e096(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9d5ad(t),
    )
}

pub unsafe fn base_Reversed_iterator_range___iterator_0_iterator_range___iterator_0_ref_104_0249e(
    t: *mut base_iterator_range___iterator_0_10fc9,
) -> base_iterator_range_reverse_iterator___iterator_0_b68d9 {
    base_make_iterator_range_reverse_iterator___iterator_0_reverse_iterator___iterator_0_reverse_iterator__bc602(
        __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_79492(t),
        __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_bef85(t),
    )
}

pub unsafe fn Reversed_iterator_range_OpIndexIterator(
    t: *mut iterator_range_OpIndexIterator,
) -> iterator_range_reverse_iterator_OpIndexIterator {
    make_iterator_range_reverse_iterator_OpIndexIterator(
        rbegin_iterator_range_OpIndexIterator(t),
        rend_iterator_range_OpIndexIterator(t),
    )
}

pub unsafe fn Reversed_b0fc(t: iterator_range_RepeatIterator_Register) -> iterator_range_0fbe {
    make_iterator_range_2484(rbegin_f4f1(t), rend_09ac(t))
}

pub unsafe fn Reversed_RegListBase_Register(t: RegListBase_Register) -> iterator_range_ReverseIterator {
    make_iterator_range_ReverseIterator(rbegin_RegListBase_Register(t), rend_RegListBase_Register(t))
}

pub unsafe fn Reversed_970c(t: *mut SmallZoneVector_LiftoffVarState_16) -> iterator_range_2123 {
    make_iterator_range_720d(rbegin_c40c(t), rend_142a(t))
}

pub unsafe fn Reversed_ZoneVector_ScheduleGraphNode_ptr(
    t: *mut ZoneVector_ScheduleGraphNode_ptr,
) -> iterator_range_7859 {
    make_iterator_range_0237(rbegin_ZoneVector_ScheduleGraphNode_ptr(t), rend_ZoneVector_ScheduleGraphNode_ptr(t))
}

pub unsafe fn Reversed_ZoneVector_MoveOperands_ptr(t: *mut ZoneVector_MoveOperands_ptr) -> iterator_range_f61c {
    make_iterator_range_b2f9(rbegin_ZoneVector_MoveOperands_ptr(t), rend_ZoneVector_MoveOperands_ptr(t))
}

pub unsafe fn base_Reversed_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_104_84fcf(
    t: *mut internal_ZoneVector_Node_ptr_45226,
) -> base_iterator_range_reverse_iterator_Node_ptr_ptr_093e9 {
    base_make_iterator_range_reverse_iterator_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_reverse_iterator__95dc9(
        __Cr_rbegin_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_50_8283c(t),
        __Cr_rend_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_64_49a49(t),
    )
}

pub unsafe fn Reversed_ZoneVector_PushParameter(t: *mut ZoneVector_PushParameter) -> iterator_range_f3a9 {
    make_iterator_range_3dc8(rbegin_ZoneVector_PushParameter(t), rend_ZoneVector_PushParameter(t))
}

pub unsafe fn Reversed_ZoneVector_Block_ptr(
    t: *mut ZoneVector_Block_ptr,
) -> iterator_range_reverse_iterator_Block_ptr_ptr {
    make_iterator_range_reverse_iterator_Block_ptr_ptr(rbegin_ZoneVector_Block_ptr(t), rend_ZoneVector_Block_ptr(t))
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_d2113(
    t: *mut internal_ZoneVector_SnapshotData_ptr_e5b56,
) -> iterator_range_3a20 {
    make_iterator_range_5922(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_8dc1c(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_3297a(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_e4432(
    t: *mut internal_ZoneVector_SnapshotData_ptr_a275e,
) -> iterator_range_a982 {
    make_iterator_range_aa81(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_ec76c(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_c35de(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_c2c88(
    t: *mut internal_ZoneVector_SnapshotData_ptr_64c37,
) -> iterator_range_d6e6 {
    make_iterator_range_51d8(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_0f248(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_f5d59(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_62dd5(
    t: *mut internal_ZoneVector_SnapshotData_ptr_4be35,
) -> iterator_range_2e95 {
    make_iterator_range_9181(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_79ccd(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_809ba(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_f771f(
    t: *mut internal_ZoneVector_SnapshotData_ptr_37c1f,
) -> iterator_range_4e95 {
    make_iterator_range_7416(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_87d6b(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_8bcda(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_8236d(
    t: *mut internal_ZoneVector_SnapshotData_ptr_ec6e5,
) -> iterator_range_9084 {
    make_iterator_range_f14f(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7323a(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_8c2c9(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_32b3d(
    t: *mut internal_ZoneVector_SnapshotData_ptr_43f88,
) -> iterator_range_23ca {
    make_iterator_range_2e25(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_a8f9c(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_2b540(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_7513a(
    t: *mut internal_ZoneVector_SnapshotData_ptr_9144b,
) -> iterator_range_7bd9 {
    make_iterator_range_6a17(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7e115(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_17815(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_73378(
    t: *mut internal_ZoneVector_SnapshotData_ptr_bbcaf,
) -> iterator_range_6b99 {
    make_iterator_range_c1a4(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7ef6a(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_7f8d3(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_09425(
    t: *mut internal_ZoneVector_SnapshotData_ptr_1bd21,
) -> iterator_range_419b {
    make_iterator_range_2404(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_b7530(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_41afc(t),
    )
}

pub unsafe fn base_Reversed_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_104_dc0d7(
    t: *mut internal_ZoneVector_SnapshotData_ptr_de3f9,
) -> iterator_range_27a2 {
    make_iterator_range_2ad8(
        __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_abe84(t),
        __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_20b99(t),
    )
}

pub unsafe fn Reversed_ZoneVector_BasicBlock_ptr(
    t: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0,
) -> iterator_range_12f8 {
    make_iterator_range_cd98(rbegin_ZoneVector_BasicBlock_ptr(t), rend_ZoneVector_BasicBlock_ptr(t))
}

pub unsafe fn Reversed_ZoneVector_LoopHeader(
    t: *mut ZoneVector_LoopHeader,
) -> iterator_range_reverse_iterator_LoopHeader_ptr {
    make_iterator_range_reverse_iterator_LoopHeader_ptr(rbegin_ZoneVector_LoopHeader(t), rend_ZoneVector_LoopHeader(t))
}

pub unsafe fn base_Reversed_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_104_e8305(
    t: *mut internal_ZoneVector_Node_ptr_61005,
) -> base_iterator_range_reverse_iterator_Node_ptr_ptr_cd6fe {
    base_make_iterator_range_reverse_iterator_Node_ptr_ptr_reverse_iterator_Node_ptr_ptr_reverse_iterator__dc9b2(
        __Cr_rbegin_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_50_6257e(t),
        __Cr_rend_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_64_89524(t),
    )
}

pub unsafe fn Reversed_Graph(t: *mut Graph) -> iterator_range_e2ff {
    make_iterator_range_8f18(rbegin_Graph(t), rend_Graph(t))
}

// This overload of `Reversed` is safe even when the argument is a temporary,
// because we rely on the wrapped iterators instead of the `iterator_range`
// object itself.
pub unsafe fn Reversed_DerefPtrIterator_const_Block(
    t: iterator_range_DerefPtrIterator_const_Block,
) -> iterator_range_9d61 {
    make_iterator_range_30fa(rbegin_edc4(t), rend_49e3(t))
}

pub unsafe fn Reversed_DerefPtrIterator_Block(t: iterator_range_DerefPtrIterator_Block) -> iterator_range_7dfb {
    make_iterator_range_3e36(rbegin_6b63(t), rend_f67a(t))
}

pub unsafe fn Reversed_OpIndexIterator(
    t: *const iterator_range_OpIndexIterator,
) -> iterator_range_reverse_iterator_OpIndexIterator {
    make_iterator_range_reverse_iterator_OpIndexIterator(
        rbegin_iterator_range_OpIndexIterator_57(t),
        rend_iterator_range_OpIndexIterator_71(t),
    )
}

pub unsafe fn Reversed_21df(t: *const iterator_range_b68d) -> iterator_range_91e4 {
    make_iterator_range_f59a(rbegin_0193(t), rend_95c9(t))
}

pub unsafe fn Reversed_96f3(t: *const iterator_range_2d0e) -> iterator_range_94fc {
    make_iterator_range_c8f6(rbegin_3a3a(t), rend_3575(t))
}

// {IterateWithoutLast} returns a container adapter usable in a range-based
// "for" statement for iterating all elements without the last in a forward
// order. It performs a check whether the container is empty.
//
// Example:
//
//   std::vector<int> v = ...;
//   for (int i : base::IterateWithoutLast(v)) {
//     // iterates through v front to --back
//   }
//
// The signature avoids binding to temporaries, see the remark in {Reversed}.
pub unsafe fn IterateWithoutLast_iterator_range_OpIndexIterator(
    t: *mut iterator_range_OpIndexIterator,
) -> iterator_range_OpIndexIterator {
    let mut new_end = end_iterator_range_OpIndexIterator(t);
    make_iterator_range_OpIndexIterator(
        begin_iterator_range_OpIndexIterator(t),
        *Graph_OpIndexIterator::op_dec(&raw mut new_end),
    )
}

pub unsafe fn IterateWithoutLast_0203(t: *mut iterator_range_b68d) -> iterator_range_b68d {
    let mut new_end = end_e8ac(t);
    make_iterator_range_ef99(
        begin_3c60(t),
        *Graph_OperationIterator_const_Operation_const_Graph::op_dec(&raw mut new_end),
    )
}

pub unsafe fn IterateWithoutLast_OpIndexIterator(
    t: *const iterator_range_OpIndexIterator,
) -> iterator_range_OpIndexIterator {
    let mut range_copy = iterator_range_OpIndexIterator::new(
        iterator_range_OpIndexIterator::begin(t),
        iterator_range_OpIndexIterator::end(t),
    );
    IterateWithoutLast_iterator_range_OpIndexIterator(&raw mut range_copy)
}

pub unsafe fn IterateWithoutLast_9368(t: *const iterator_range_b68d) -> iterator_range_b68d {
    let mut range_copy = iterator_range_b68d::new(iterator_range_b68d::begin(t), iterator_range_b68d::end(t));
    IterateWithoutLast_0203(&raw mut range_copy)
}

// {IterateWithoutFirst} returns a container adapter usable in a range-based
// "for" statement for iterating all elements without the first in a forward
// order. It performs a check whether the container is empty.
pub unsafe fn IterateWithoutFirst_ZoneVector_Entry(
    t: *mut internal_ZoneVector_Entry_94e18,
) -> iterator_range_Entry_ptr {
    let mut new_begin = begin_ZoneVector_Entry(t);
    new_begin = new_begin.add(1);
    make_iterator_range_Entry_ptr(new_begin, end_ZoneVector_Entry(t))
}

// TupleIterator is an iterator wrapping around multiple iterators. It is use by
// the `zip` function below to iterate over multiple containers at once.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_const_MapRef_ptr_33e1 {
    pub its_: tuple_const_MapRef_ptr_e1c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_1605 {
    pub its_: tuple_208d,
}

impl TupleIterator_const_MapRef_ptr_33e1 {
    #[inline]
    pub unsafe fn new(its: *const MapRef, its_2: *const OptionalObjectRef) -> Self {
        Self { its_: tuple_const_MapRef_ptr_e1c7::new_MapRef_ptr_ref_1068(its, its_2) }
    }
}

impl TupleIterator_1605 {
    #[inline]
    pub unsafe fn new(its: __tree_const_iterator_const_Block_ptr_9e07, its_2: *mut *mut Block) -> Self {
        Self { its_: tuple_208d::new_74be(its, its_2) }
    }
}

impl TupleIterator_const_MapRef_ptr_33e1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        apply_Lambda_e1df(&mut TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda { _empty: 0 }, &raw mut (*this).its_);
        this
    }
}

impl TupleIterator_1605 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        apply_Lambda_38b3(&mut TupleIterator_1605_op_inc_Lambda { _empty: 0 }, &raw mut (*this).its_);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_1605_op_inc_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda {
    pub _empty: u8,
}

impl TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda {
    #[inline]
    pub unsafe fn call_const_MapRef_ptr_b8a1(
        this: *const Self,
        iterators: *mut *const MapRef,
        iterators_2: *mut *const OptionalObjectRef,
    ) {
        *iterators = (*iterators).add(1);
        *iterators_2 = (*iterators_2).add(1);
    }
}

impl TupleIterator_1605_op_inc_Lambda {
    #[inline]
    pub unsafe fn call_4f08(
        this: *const Self,
        iterators: *mut __tree_const_iterator_const_Block_ptr_9e07,
        iterators_2: *mut *mut *mut Block,
    ) {
        __tree_const_iterator_const_Block_ptr_9e07::op_inc(iterators);
        *iterators_2 = (*iterators_2).add(1);
    }
}

impl TupleIterator_const_MapRef_ptr_33e1 {
    #[inline]
    pub unsafe fn op_ne_bc55(this: *const Self, other: *const Self) -> bool {
        Self::not_equal_impl_90ae(this, other, integer_sequence_usize_0_1 { _empty: 0 })
    }
}

impl TupleIterator_1605 {
    #[inline]
    pub unsafe fn op_ne_b94a(this: *const Self, other: *const Self) -> bool {
        Self::not_equal_impl_421b(this, other, integer_sequence_usize_0_1 { _empty: 0 })
    }
}

impl TupleIterator_const_MapRef_ptr_33e1 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> tuple_MapRef_ref_OptionalObjectRef_ref {
        apply_Lambda_0c81(
            &mut TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda { _empty: 0 },
            &raw const (*this).its_,
        )
    }
}

impl TupleIterator_1605 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> tuple_Block_ptr_ref_Block_ptr_ref {
        apply_Lambda_ac2a(&mut TupleIterator_1605_op_deref_Lambda { _empty: 0 }, &raw const (*this).its_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_1605_op_deref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda {
    pub _empty: u8,
}

impl TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda {
    #[inline]
    pub unsafe fn call_const_MapRef_ptr_57b5(
        this: *const Self,
        this_iterators: *const MapRef,
        this_iterators_2: *const OptionalObjectRef,
    ) -> tuple_MapRef_ref_OptionalObjectRef_ref {
        tuple_MapRef_ref_OptionalObjectRef_ref::new__And_0(this_iterators, this_iterators_2)
    }
}

impl TupleIterator_1605_op_deref_Lambda {
    #[inline]
    pub unsafe fn call_5e10(
        this: *const Self,
        this_iterators: *const __tree_const_iterator_const_Block_ptr_9e07,
        this_iterators_2: *mut *mut Block,
    ) -> tuple_Block_ptr_ref_Block_ptr_ref {
        tuple_Block_ptr_ref_Block_ptr_ref::new__And_0(
            __tree_const_iterator_const_Block_ptr_9e07::op_deref(this_iterators),
            this_iterators_2,
        )
    }
}

impl TupleIterator_const_MapRef_ptr_33e1 {
    #[inline]
    pub unsafe fn not_equal_impl_90ae(this: *const Self, other: *const Self, p2: integer_sequence_usize_0_1) -> bool {
        *get_0_db43(&raw const (*this).its_) != *get_0_db43(&raw const (*other).its_)
            || *get_1_778c(&raw const (*this).its_) != *get_1_778c(&raw const (*other).its_)
    }
}

impl TupleIterator_1605 {
    #[inline]
    pub unsafe fn not_equal_impl_421b(this: *const Self, other: *const Self, p2: integer_sequence_usize_0_1) -> bool {
        op_ne___tree_const_iterator_const_Block_ptr_9e07_ref(
            *get_0_3906(&raw const (*this).its_),
            *get_0_3906(&raw const (*other).its_),
        ) || *get_1_a6d4(&raw const (*this).its_) != *get_1_a6d4(&raw const (*other).its_)
    }
}

// `zip` creates an iterator_range from multiple containers. It can be used to
// iterate over multiple containers at once. For instance:
//
//    std::vector<int> arr = { 2, 4, 6 };
//    std::set<double> set = { 3.5, 4.5, 5.5 };
//    for (auto [i, d] : base::zip(arr, set)) {
//      std::cout << i << " and " << d << std::endl;
//    }
//
// Prints "2 and 3.5", "4 and 4.5" and "6 and 5.5".
pub unsafe fn zip_1200(
    containers: *const ZoneVector_MapRef,
    containers_2: *const ZoneVector_OptionalObjectRef,
) -> iterator_range_21ef {
    make_iterator_range_f679(
        TupleIterator_const_MapRef_ptr_33e1::new(
            ZoneVector_MapRef::begin_const(containers),
            ZoneVector_OptionalObjectRef::begin(containers_2),
        ),
        TupleIterator_const_MapRef_ptr_33e1::new(
            ZoneVector_MapRef::end_const(containers),
            ZoneVector_OptionalObjectRef::end(containers_2),
        ),
    )
}

pub unsafe fn zip_0729(
    containers: *mut ZoneSet_const_Block_ptr_BlockCmp,
    containers_2: *mut ZoneVector_Block_ptr,
) -> iterator_range_4f37 {
    make_iterator_range_a496(
        TupleIterator_1605::new(
            set_const_Block_ptr_0a45::begin(containers as *mut set_const_Block_ptr_0a45),
            ZoneVector_Block_ptr::begin(containers_2),
        ),
        TupleIterator_1605::new(
            set_const_Block_ptr_0a45::end(containers as *mut set_const_Block_ptr_0a45),
            ZoneVector_Block_ptr::end(containers_2),
        ),
    )
}
