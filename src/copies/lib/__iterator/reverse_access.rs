// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_access.h

use crate::src::base::small_vector::{
    SmallVector_Block_ptr_32, SmallVector_FrameSummary_3, SmallVector_LiftoffVarState_be21, SmallVector_Move_16,
};
use crate::src::base::unique_array::UniqueArray_ValueType;
use crate::src::base::vector::{
    Vector_const_OpIndex, Vector_const_ValueType, base_Vector_LogEntry_004ae, base_Vector_LogEntry_09994,
    base_Vector_LogEntry_1c4ff, base_Vector_LogEntry_4080d, base_Vector_LogEntry_77ca8, base_Vector_LogEntry_7e473,
    base_Vector_LogEntry_7f1f9, base_Vector_LogEntry_bf215, base_Vector_LogEntry_c2350, base_Vector_LogEntry_e5094,
    base_Vector_LogEntry_f0939,
};
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_Register_ReverseIterator};
use crate::src::copies::base::iterator::{
    base_iterator_range___iterator_0_0b7e2, base_iterator_range___iterator_0_0fa23,
    base_iterator_range___iterator_0_10fc9, base_iterator_range___iterator_0_1f4e4,
    base_iterator_range___iterator_0_3ad27, base_iterator_range___iterator_0_624ac,
    base_iterator_range___iterator_0_62f3c, base_iterator_range___iterator_0_77685,
    base_iterator_range___iterator_0_d88f0, base_iterator_range___iterator_0_e5073,
    base_iterator_range___iterator_0_eb411, iterator_range_2d0e, iterator_range_DerefPtrIterator_Block,
    iterator_range_DerefPtrIterator_const_Block, iterator_range_OpIndexIterator,
    iterator_range_RepeatIterator_Register, iterator_range_b68d,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_reverse_iterator_LogEntry_ptr_2cbdd, __Cr_reverse_iterator_LogEntry_ptr_562bf,
    __Cr_reverse_iterator_LogEntry_ptr_6a734, __Cr_reverse_iterator_LogEntry_ptr_6c167,
    __Cr_reverse_iterator_LogEntry_ptr_8ceda, __Cr_reverse_iterator_LogEntry_ptr_9e59e,
    __Cr_reverse_iterator_LogEntry_ptr_a85ba, __Cr_reverse_iterator_LogEntry_ptr_b48ea,
    __Cr_reverse_iterator_LogEntry_ptr_d0c3c, __Cr_reverse_iterator_LogEntry_ptr_da5d8,
    __Cr_reverse_iterator_LogEntry_ptr_db257, __Cr_reverse_iterator_Node_ptr_ptr_ada73,
    __Cr_reverse_iterator_Node_ptr_ptr_c649c, __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127, __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110, __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea, __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de, __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040, __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9,
    __Cr_reverse_iterator___iterator_0_1dca0, __Cr_reverse_iterator___iterator_0_51cba,
    __Cr_reverse_iterator___iterator_0_55d60, __Cr_reverse_iterator___iterator_0_660d0,
    __Cr_reverse_iterator___iterator_0_6e30a, __Cr_reverse_iterator___iterator_0_70b00,
    __Cr_reverse_iterator___iterator_0_91708, __Cr_reverse_iterator___iterator_0_98e4b,
    __Cr_reverse_iterator___iterator_0_9fa39, __Cr_reverse_iterator___iterator_0_d6a9d,
    __Cr_reverse_iterator___iterator_0_df85a, __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde,
    __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f, __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4,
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
use crate::src::copies::lib::__vector::vector::{
    ProfileStackTrace, __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, vector_CodeEntry_ptr,
    vector_ContextChainElement, vector_Handle_SharedFunctionInfo, vector_Tagged_SharedFunctionInfo,
    vector_VirtualMemory,
};
use crate::src::copies::lib::set::{__Cr_set_Segment_8024b, __Cr_set_Segment_918ac, __Cr_set_Segment_bc791};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::zone::zone_containers::{
    SmallZoneVector_LiftoffVarState_16, ZoneVector_Block_ptr, ZoneVector_InstructionBlock_ptr, ZoneVector_LoopHeader,
    ZoneVector_MoveOperands_ptr, ZoneVector_PushParameter, ZoneVector_ScheduleGraphNode_ptr,
    internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Node_ptr_45226, internal_ZoneVector_Node_ptr_61005,
    internal_ZoneVector_SnapshotData_ptr_1bd21, internal_ZoneVector_SnapshotData_ptr_37c1f,
    internal_ZoneVector_SnapshotData_ptr_43f88, internal_ZoneVector_SnapshotData_ptr_4be35,
    internal_ZoneVector_SnapshotData_ptr_64c37, internal_ZoneVector_SnapshotData_ptr_9144b,
    internal_ZoneVector_SnapshotData_ptr_a275e, internal_ZoneVector_SnapshotData_ptr_bbcaf,
    internal_ZoneVector_SnapshotData_ptr_de3f9, internal_ZoneVector_SnapshotData_ptr_e5b56,
    internal_ZoneVector_SnapshotData_ptr_ec6e5,
};

#[inline]
pub unsafe fn __Cr_rbegin_set_Segment_set_Segment_ref_50_94dde(
    __c: *mut __Cr_set_Segment_bc791,
) -> reverse_iterator_311c {
    __Cr_set_Segment_bc791::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_set_Segment_set_Segment_ref_50_ad7d0(
    __c: *mut __Cr_set_Segment_8024b,
) -> reverse_iterator_d50b {
    __Cr_set_Segment_8024b::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_set_Segment_set_Segment_ref_50_3299c(
    __c: *mut __Cr_set_Segment_918ac,
) -> reverse_iterator_d629 {
    __Cr_set_Segment_918ac::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_90eb4(
    __c: *mut __Cr_vector_Chunk_9d677,
) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f {
    __Cr_vector_Chunk_9d677::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_f5c2e(
    __c: *mut __Cr_vector_Chunk_a85c2,
) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 {
    __Cr_vector_Chunk_a85c2::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_vector_Chunk_vector_Chunk_ref_50_7b052(
    __c: *mut __Cr_vector_Chunk_72ce0,
) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde {
    __Cr_vector_Chunk_72ce0::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_vector_ContextChainElement(__c: *mut vector_ContextChainElement) -> reverse_iterator_9038 {
    vector_ContextChainElement::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_vector_Handle_SharedFunctionInfo(
    __c: *mut vector_Handle_SharedFunctionInfo,
) -> reverse_iterator_80b1 {
    vector_Handle_SharedFunctionInfo::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_vector_Tagged_SharedFunctionInfo(
    __c: *mut vector_Tagged_SharedFunctionInfo,
) -> reverse_iterator_a57e {
    vector_Tagged_SharedFunctionInfo::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_SmallVector_FrameSummary_3(
    __c: *mut SmallVector_FrameSummary_3,
) -> reverse_iterator_FrameSummary_ptr {
    SmallVector_FrameSummary_3::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_SmallVector_Block_ptr_32(__c: *mut SmallVector_Block_ptr_32) -> reverse_iterator_Block_ptr_ptr {
    SmallVector_Block_ptr_32::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_UniqueArray_ValueType(__c: *mut UniqueArray_ValueType) -> reverse_iterator_ValueType_ptr {
    UniqueArray_ValueType::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_Vector_const_OpIndex(__c: Vector_const_OpIndex) -> reverse_iterator_const_OpIndex_ptr {
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_Vector_const_ValueType(__c: Vector_const_ValueType) -> reverse_iterator_const_ValueType_ptr {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_aacee(
    __c: base_Vector_LogEntry_7f1f9,
) -> __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_a1897(
    __c: base_Vector_LogEntry_4080d,
) -> __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_a3614(
    __c: base_Vector_LogEntry_77ca8,
) -> __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_7b675(
    __c: base_Vector_LogEntry_004ae,
) -> __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_70dd9(
    __c: base_Vector_LogEntry_f0939,
) -> __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_0a794(
    __c: base_Vector_LogEntry_e5094,
) -> __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_b49e2(
    __c: base_Vector_LogEntry_7e473,
) -> __Cr_reverse_iterator_LogEntry_ptr_562bf {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_0925c(
    __c: base_Vector_LogEntry_09994,
) -> __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_2caea(
    __c: base_Vector_LogEntry_c2350,
) -> __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_b69f0(
    __c: base_Vector_LogEntry_bf215,
) -> __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_Vector_LogEntry_Vector_LogEntry_ref_50_07e74(
    __c: base_Vector_LogEntry_1c4ff,
) -> __Cr_reverse_iterator_LogEntry_ptr_db257 {
    __c.rbegin()
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_4ddc0(
    __c: *mut base_iterator_range___iterator_0_d88f0,
) -> __Cr_reverse_iterator___iterator_0_6e30a {
    base_iterator_range___iterator_0_d88f0::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_8dd68(
    __c: *mut base_iterator_range___iterator_0_77685,
) -> __Cr_reverse_iterator___iterator_0_51cba {
    base_iterator_range___iterator_0_77685::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_15c36(
    __c: *mut base_iterator_range___iterator_0_62f3c,
) -> __Cr_reverse_iterator___iterator_0_55d60 {
    base_iterator_range___iterator_0_62f3c::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_2a82f(
    __c: *mut base_iterator_range___iterator_0_e5073,
) -> __Cr_reverse_iterator___iterator_0_91708 {
    base_iterator_range___iterator_0_e5073::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_99ae5(
    __c: *mut base_iterator_range___iterator_0_0fa23,
) -> __Cr_reverse_iterator___iterator_0_98e4b {
    base_iterator_range___iterator_0_0fa23::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_5ddbe(
    __c: *mut base_iterator_range___iterator_0_eb411,
) -> __Cr_reverse_iterator___iterator_0_9fa39 {
    base_iterator_range___iterator_0_eb411::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_6170a(
    __c: *mut base_iterator_range___iterator_0_1f4e4,
) -> __Cr_reverse_iterator___iterator_0_660d0 {
    base_iterator_range___iterator_0_1f4e4::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_1c985(
    __c: *mut base_iterator_range___iterator_0_0b7e2,
) -> __Cr_reverse_iterator___iterator_0_70b00 {
    base_iterator_range___iterator_0_0b7e2::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_5d7ea(
    __c: *mut base_iterator_range___iterator_0_624ac,
) -> __Cr_reverse_iterator___iterator_0_1dca0 {
    base_iterator_range___iterator_0_624ac::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_3e096(
    __c: *mut base_iterator_range___iterator_0_3ad27,
) -> __Cr_reverse_iterator___iterator_0_df85a {
    base_iterator_range___iterator_0_3ad27::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_iterator_range___iterator_0_iterator_range___iterator_0_ref_50_79492(
    __c: *mut base_iterator_range___iterator_0_10fc9,
) -> __Cr_reverse_iterator___iterator_0_d6a9d {
    base_iterator_range___iterator_0_10fc9::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_iterator_range_OpIndexIterator(
    __c: *mut iterator_range_OpIndexIterator,
) -> reverse_iterator_OpIndexIterator {
    iterator_range_OpIndexIterator::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_f4f1(__c: iterator_range_RepeatIterator_Register) -> reverse_iterator_RepeatIterator_Register {
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_RegListBase_Register(__c: RegListBase_Register) -> RegListBase_Register_ReverseIterator {
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_c40c(__c: *mut SmallZoneVector_LiftoffVarState_16) -> reverse_iterator_LiftoffVarState_ptr {
    SmallVector_LiftoffVarState_be21::rbegin(__c as *mut SmallVector_LiftoffVarState_be21)
}

#[inline]
pub unsafe fn rbegin_ZoneVector_ScheduleGraphNode_ptr(
    __c: *mut ZoneVector_ScheduleGraphNode_ptr,
) -> reverse_iterator_ScheduleGraphNode_ptr_ptr {
    ZoneVector_ScheduleGraphNode_ptr::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_ZoneVector_MoveOperands_ptr(
    __c: *mut ZoneVector_MoveOperands_ptr,
) -> reverse_iterator_MoveOperands_ptr_ptr {
    ZoneVector_MoveOperands_ptr::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_50_8283c(
    __c: *mut internal_ZoneVector_Node_ptr_45226,
) -> __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    internal_ZoneVector_Node_ptr_45226::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_ZoneVector_PushParameter(
    __c: *mut ZoneVector_PushParameter,
) -> reverse_iterator_PushParameter_ptr {
    ZoneVector_PushParameter::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_ZoneVector_Block_ptr(__c: *mut ZoneVector_Block_ptr) -> reverse_iterator_Block_ptr_ptr {
    ZoneVector_Block_ptr::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_8dc1c(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_e5b56,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    internal_ZoneVector_SnapshotData_ptr_e5b56::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_ec76c(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_a275e,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    internal_ZoneVector_SnapshotData_ptr_a275e::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_0f248(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_64c37,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    internal_ZoneVector_SnapshotData_ptr_64c37::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_79ccd(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_4be35,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    internal_ZoneVector_SnapshotData_ptr_4be35::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_87d6b(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_37c1f,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    internal_ZoneVector_SnapshotData_ptr_37c1f::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7323a(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_ec6e5,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    internal_ZoneVector_SnapshotData_ptr_ec6e5::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_a8f9c(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_43f88,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    internal_ZoneVector_SnapshotData_ptr_43f88::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7e115(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_9144b,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    internal_ZoneVector_SnapshotData_ptr_9144b::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_7ef6a(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_bbcaf,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    internal_ZoneVector_SnapshotData_ptr_bbcaf::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_b7530(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_1bd21,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    internal_ZoneVector_SnapshotData_ptr_1bd21::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_50_abe84(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_de3f9,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    internal_ZoneVector_SnapshotData_ptr_de3f9::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_ZoneVector_BasicBlock_ptr(
    __c: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0,
) -> reverse_iterator_BasicBlock_ptr_ptr {
    internal_ZoneVector_BasicBlock_ptr_8d3f0::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_ZoneVector_LoopHeader(__c: *mut ZoneVector_LoopHeader) -> reverse_iterator_LoopHeader_ptr {
    ZoneVector_LoopHeader::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rbegin_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_50_6257e(
    __c: *mut internal_ZoneVector_Node_ptr_61005,
) -> __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    internal_ZoneVector_Node_ptr_61005::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_Graph(__c: *mut Graph) -> reverse_iterator_const_BasicBlock_ptr_ptr { Graph::rbegin(__c) }

#[inline]
pub unsafe fn rbegin_vector_CodeEntry_ptr(__c: *const vector_CodeEntry_ptr) -> reverse_iterator_a732 {
    vector_CodeEntry_ptr::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_ProfileStackTrace(__c: *const ProfileStackTrace) -> reverse_iterator_6574 {
    ProfileStackTrace::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_vector_VirtualMemory(__c: *const vector_VirtualMemory) -> reverse_iterator_3fe6 {
    vector_VirtualMemory::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_SmallVector_Move_16(__c: *const SmallVector_Move_16) -> reverse_iterator_Move_ptr {
    SmallVector_Move_16::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_edc4(
    __c: iterator_range_DerefPtrIterator_const_Block,
) -> reverse_iterator_DerefPtrIterator_const_Block {
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_6b63(__c: iterator_range_DerefPtrIterator_Block) -> reverse_iterator_DerefPtrIterator_Block {
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_iterator_range_OpIndexIterator_57(
    __c: *const iterator_range_OpIndexIterator,
) -> reverse_iterator_OpIndexIterator {
    iterator_range_OpIndexIterator::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_0193(__c: *const iterator_range_b68d) -> reverse_iterator_1501 { iterator_range_b68d::rbegin(__c) }

#[inline]
pub unsafe fn rbegin_3a3a(__c: *const iterator_range_2d0e) -> reverse_iterator_21fe { iterator_range_2d0e::rbegin(__c) }

#[inline]
pub unsafe fn rbegin_RegListBase_Register_57(__c: RegListBase_Register) -> RegListBase_Register_ReverseIterator {
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_ZoneVector_InstructionBlock_ptr(
    __c: *const ZoneVector_InstructionBlock_ptr,
) -> reverse_iterator_const_InstructionBlock_ptr_ptr {
    ZoneVector_InstructionBlock_ptr::rbegin(__c)
}

#[inline]
pub unsafe fn __Cr_rend_set_Segment_set_Segment_ref_64_bbf02(
    __c: *mut __Cr_set_Segment_bc791,
) -> reverse_iterator_311c {
    __Cr_set_Segment_bc791::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_set_Segment_set_Segment_ref_64_2e238(
    __c: *mut __Cr_set_Segment_8024b,
) -> reverse_iterator_d50b {
    __Cr_set_Segment_8024b::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_set_Segment_set_Segment_ref_64_eb144(
    __c: *mut __Cr_set_Segment_918ac,
) -> reverse_iterator_d629 {
    __Cr_set_Segment_918ac::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_vector_Chunk_vector_Chunk_ref_64_64507(
    __c: *mut __Cr_vector_Chunk_9d677,
) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f {
    __Cr_vector_Chunk_9d677::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_vector_Chunk_vector_Chunk_ref_64_f6b8d(
    __c: *mut __Cr_vector_Chunk_a85c2,
) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 {
    __Cr_vector_Chunk_a85c2::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_vector_Chunk_vector_Chunk_ref_64_a5db5(
    __c: *mut __Cr_vector_Chunk_72ce0,
) -> __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde {
    __Cr_vector_Chunk_72ce0::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_ContextChainElement(__c: *mut vector_ContextChainElement) -> reverse_iterator_9038 {
    vector_ContextChainElement::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_Handle_SharedFunctionInfo(
    __c: *mut vector_Handle_SharedFunctionInfo,
) -> reverse_iterator_80b1 {
    vector_Handle_SharedFunctionInfo::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_Tagged_SharedFunctionInfo(
    __c: *mut vector_Tagged_SharedFunctionInfo,
) -> reverse_iterator_a57e {
    vector_Tagged_SharedFunctionInfo::rend(__c)
}

#[inline]
pub unsafe fn rend_SmallVector_FrameSummary_3(
    __c: *mut SmallVector_FrameSummary_3,
) -> reverse_iterator_FrameSummary_ptr {
    SmallVector_FrameSummary_3::rend(__c)
}

#[inline]
pub unsafe fn rend_SmallVector_Block_ptr_32(__c: *mut SmallVector_Block_ptr_32) -> reverse_iterator_Block_ptr_ptr {
    SmallVector_Block_ptr_32::rend(__c)
}

#[inline]
pub unsafe fn rend_UniqueArray_ValueType(__c: *mut UniqueArray_ValueType) -> reverse_iterator_ValueType_ptr {
    UniqueArray_ValueType::rend(__c)
}

#[inline]
pub unsafe fn rend_Vector_const_OpIndex(__c: Vector_const_OpIndex) -> reverse_iterator_const_OpIndex_ptr { __c.rend() }

#[inline]
pub unsafe fn rend_Vector_const_ValueType(__c: Vector_const_ValueType) -> reverse_iterator_const_ValueType_ptr {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_2a5f4(
    __c: base_Vector_LogEntry_7f1f9,
) -> __Cr_reverse_iterator_LogEntry_ptr_d0c3c {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_698dc(
    __c: base_Vector_LogEntry_4080d,
) -> __Cr_reverse_iterator_LogEntry_ptr_6a734 {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_dae92(
    __c: base_Vector_LogEntry_77ca8,
) -> __Cr_reverse_iterator_LogEntry_ptr_2cbdd {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_59caa(
    __c: base_Vector_LogEntry_004ae,
) -> __Cr_reverse_iterator_LogEntry_ptr_da5d8 {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_7e16d(
    __c: base_Vector_LogEntry_f0939,
) -> __Cr_reverse_iterator_LogEntry_ptr_6c167 {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_2765b(
    __c: base_Vector_LogEntry_e5094,
) -> __Cr_reverse_iterator_LogEntry_ptr_a85ba {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_3e6dd(
    __c: base_Vector_LogEntry_7e473,
) -> __Cr_reverse_iterator_LogEntry_ptr_562bf {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_61535(
    __c: base_Vector_LogEntry_09994,
) -> __Cr_reverse_iterator_LogEntry_ptr_b48ea {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_019a5(
    __c: base_Vector_LogEntry_c2350,
) -> __Cr_reverse_iterator_LogEntry_ptr_9e59e {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_01509(
    __c: base_Vector_LogEntry_bf215,
) -> __Cr_reverse_iterator_LogEntry_ptr_8ceda {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_Vector_LogEntry_Vector_LogEntry_ref_64_10c0b(
    __c: base_Vector_LogEntry_1c4ff,
) -> __Cr_reverse_iterator_LogEntry_ptr_db257 {
    __c.rend()
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_b03b8(
    __c: *mut base_iterator_range___iterator_0_d88f0,
) -> __Cr_reverse_iterator___iterator_0_6e30a {
    base_iterator_range___iterator_0_d88f0::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_98eee(
    __c: *mut base_iterator_range___iterator_0_77685,
) -> __Cr_reverse_iterator___iterator_0_51cba {
    base_iterator_range___iterator_0_77685::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_8690e(
    __c: *mut base_iterator_range___iterator_0_62f3c,
) -> __Cr_reverse_iterator___iterator_0_55d60 {
    base_iterator_range___iterator_0_62f3c::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_5f1ca(
    __c: *mut base_iterator_range___iterator_0_e5073,
) -> __Cr_reverse_iterator___iterator_0_91708 {
    base_iterator_range___iterator_0_e5073::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_5df47(
    __c: *mut base_iterator_range___iterator_0_0fa23,
) -> __Cr_reverse_iterator___iterator_0_98e4b {
    base_iterator_range___iterator_0_0fa23::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_d23cc(
    __c: *mut base_iterator_range___iterator_0_eb411,
) -> __Cr_reverse_iterator___iterator_0_9fa39 {
    base_iterator_range___iterator_0_eb411::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_dbaf7(
    __c: *mut base_iterator_range___iterator_0_1f4e4,
) -> __Cr_reverse_iterator___iterator_0_660d0 {
    base_iterator_range___iterator_0_1f4e4::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9e06d(
    __c: *mut base_iterator_range___iterator_0_0b7e2,
) -> __Cr_reverse_iterator___iterator_0_70b00 {
    base_iterator_range___iterator_0_0b7e2::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9306e(
    __c: *mut base_iterator_range___iterator_0_624ac,
) -> __Cr_reverse_iterator___iterator_0_1dca0 {
    base_iterator_range___iterator_0_624ac::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_9d5ad(
    __c: *mut base_iterator_range___iterator_0_3ad27,
) -> __Cr_reverse_iterator___iterator_0_df85a {
    base_iterator_range___iterator_0_3ad27::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_iterator_range___iterator_0_iterator_range___iterator_0_ref_64_bef85(
    __c: *mut base_iterator_range___iterator_0_10fc9,
) -> __Cr_reverse_iterator___iterator_0_d6a9d {
    base_iterator_range___iterator_0_10fc9::rend(__c)
}

#[inline]
pub unsafe fn rend_iterator_range_OpIndexIterator(
    __c: *mut iterator_range_OpIndexIterator,
) -> reverse_iterator_OpIndexIterator {
    iterator_range_OpIndexIterator::rend(__c)
}

#[inline]
pub unsafe fn rend_09ac(__c: iterator_range_RepeatIterator_Register) -> reverse_iterator_RepeatIterator_Register {
    __c.rend()
}

#[inline]
pub unsafe fn rend_RegListBase_Register(__c: RegListBase_Register) -> RegListBase_Register_ReverseIterator {
    __c.rend()
}

#[inline]
pub unsafe fn rend_142a(__c: *mut SmallZoneVector_LiftoffVarState_16) -> reverse_iterator_LiftoffVarState_ptr {
    SmallVector_LiftoffVarState_be21::rend(__c as *mut SmallVector_LiftoffVarState_be21)
}

#[inline]
pub unsafe fn rend_ZoneVector_ScheduleGraphNode_ptr(
    __c: *mut ZoneVector_ScheduleGraphNode_ptr,
) -> reverse_iterator_ScheduleGraphNode_ptr_ptr {
    ZoneVector_ScheduleGraphNode_ptr::rend(__c)
}

#[inline]
pub unsafe fn rend_ZoneVector_MoveOperands_ptr(
    __c: *mut ZoneVector_MoveOperands_ptr,
) -> reverse_iterator_MoveOperands_ptr_ptr {
    ZoneVector_MoveOperands_ptr::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_64_49a49(
    __c: *mut internal_ZoneVector_Node_ptr_45226,
) -> __Cr_reverse_iterator_Node_ptr_ptr_ada73 {
    internal_ZoneVector_Node_ptr_45226::rend(__c)
}

#[inline]
pub unsafe fn rend_ZoneVector_PushParameter(__c: *mut ZoneVector_PushParameter) -> reverse_iterator_PushParameter_ptr {
    ZoneVector_PushParameter::rend(__c)
}

#[inline]
pub unsafe fn rend_ZoneVector_Block_ptr(__c: *mut ZoneVector_Block_ptr) -> reverse_iterator_Block_ptr_ptr {
    ZoneVector_Block_ptr::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_3297a(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_e5b56,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 {
    internal_ZoneVector_SnapshotData_ptr_e5b56::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_c35de(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_a275e,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 {
    internal_ZoneVector_SnapshotData_ptr_a275e::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_f5d59(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_64c37,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 {
    internal_ZoneVector_SnapshotData_ptr_64c37::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_809ba(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_4be35,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d {
    internal_ZoneVector_SnapshotData_ptr_4be35::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_8bcda(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_37c1f,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 {
    internal_ZoneVector_SnapshotData_ptr_37c1f::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_8c2c9(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_ec6e5,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df {
    internal_ZoneVector_SnapshotData_ptr_ec6e5::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_2b540(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_43f88,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 {
    internal_ZoneVector_SnapshotData_ptr_43f88::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_17815(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_9144b,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea {
    internal_ZoneVector_SnapshotData_ptr_9144b::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_7f8d3(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_bbcaf,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de {
    internal_ZoneVector_SnapshotData_ptr_bbcaf::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_41afc(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_1bd21,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 {
    internal_ZoneVector_SnapshotData_ptr_1bd21::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_SnapshotData_ptr_ZoneVector_SnapshotData_ptr_ref_64_20b99(
    __c: *mut internal_ZoneVector_SnapshotData_ptr_de3f9,
) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 {
    internal_ZoneVector_SnapshotData_ptr_de3f9::rend(__c)
}

#[inline]
pub unsafe fn rend_ZoneVector_BasicBlock_ptr(
    __c: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0,
) -> reverse_iterator_BasicBlock_ptr_ptr {
    internal_ZoneVector_BasicBlock_ptr_8d3f0::rend(__c)
}

#[inline]
pub unsafe fn rend_ZoneVector_LoopHeader(__c: *mut ZoneVector_LoopHeader) -> reverse_iterator_LoopHeader_ptr {
    ZoneVector_LoopHeader::rend(__c)
}

#[inline]
pub unsafe fn __Cr_rend_ZoneVector_Node_ptr_ZoneVector_Node_ptr_ref_64_89524(
    __c: *mut internal_ZoneVector_Node_ptr_61005,
) -> __Cr_reverse_iterator_Node_ptr_ptr_c649c {
    internal_ZoneVector_Node_ptr_61005::rend(__c)
}

#[inline]
pub unsafe fn rend_Graph(__c: *mut Graph) -> reverse_iterator_const_BasicBlock_ptr_ptr { Graph::rend(__c) }

#[inline]
pub unsafe fn rend_vector_CodeEntry_ptr(__c: *const vector_CodeEntry_ptr) -> reverse_iterator_a732 {
    vector_CodeEntry_ptr::rend(__c)
}

#[inline]
pub unsafe fn rend_ProfileStackTrace(__c: *const ProfileStackTrace) -> reverse_iterator_6574 {
    ProfileStackTrace::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_VirtualMemory(__c: *const vector_VirtualMemory) -> reverse_iterator_3fe6 {
    vector_VirtualMemory::rend(__c)
}

#[inline]
pub unsafe fn rend_SmallVector_Move_16(__c: *const SmallVector_Move_16) -> reverse_iterator_Move_ptr {
    SmallVector_Move_16::rend(__c)
}

#[inline]
pub unsafe fn rend_49e3(
    __c: iterator_range_DerefPtrIterator_const_Block,
) -> reverse_iterator_DerefPtrIterator_const_Block {
    __c.rend()
}

#[inline]
pub unsafe fn rend_f67a(__c: iterator_range_DerefPtrIterator_Block) -> reverse_iterator_DerefPtrIterator_Block {
    __c.rend()
}

#[inline]
pub unsafe fn rend_iterator_range_OpIndexIterator_71(
    __c: *const iterator_range_OpIndexIterator,
) -> reverse_iterator_OpIndexIterator {
    iterator_range_OpIndexIterator::rend(__c)
}

#[inline]
pub unsafe fn rend_95c9(__c: *const iterator_range_b68d) -> reverse_iterator_1501 { iterator_range_b68d::rend(__c) }

#[inline]
pub unsafe fn rend_3575(__c: *const iterator_range_2d0e) -> reverse_iterator_21fe { iterator_range_2d0e::rend(__c) }

#[inline]
pub unsafe fn rend_RegListBase_Register_71(__c: RegListBase_Register) -> RegListBase_Register_ReverseIterator {
    __c.rend()
}

#[inline]
pub unsafe fn rend_ZoneVector_InstructionBlock_ptr(
    __c: *const ZoneVector_InstructionBlock_ptr,
) -> reverse_iterator_const_InstructionBlock_ptr_ptr {
    ZoneVector_InstructionBlock_ptr::rend(__c)
}
