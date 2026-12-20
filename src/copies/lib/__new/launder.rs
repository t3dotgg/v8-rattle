//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/launder.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::compiler::turboshaft::index::V_None_;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_0767_40767, __Cr_pair_const_AllocateOp_ptr_u32_4874b, __Cr_pair_const_AstRawString_ptr_i32_f9723,
    __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca, __Cr_pair_const_OpIndex_BaseData_24360,
    __Cr_pair_const_i32_GapMoveTargets_11e30, __Cr_pair_const_i32_GapMoveTargets_4f041,
    __Cr_pair_const_i32_GapMoveTargets_a75c9, pair_1028, pair_1880, pair_30cd, pair_36f9, pair_3fd4, pair_43c8,
    pair_48b0, pair_4984, pair_49fb, pair_5aab, pair_61f4, pair_6e77, pair_71a7, pair_8932, pair_895c,
    pair_PropertyKey_809d, pair_ValueNode_ptr_NodeInfo, pair_ValueNode_ptr_ValueNode_ptr, pair_a287, pair_a4f4,
    pair_af3d, pair_b2d4, pair_b972, pair_const_BasePage_ptr_isize, pair_const_BlockIndex_035c,
    pair_const_Block_ptr_BlockPhis, pair_const_NodeBase_ptr_Snapshot, pair_const_ObjectField_Key,
    pair_const_OpIndex_0ba2, pair_const_OpIndex_22af, pair_const_OpIndex_54da, pair_const_OpIndex_BlockIndex,
    pair_const_OpIndex_Deduplicator_ptr, pair_const_OpIndex_ZoneVector_OpIndex, pair_const_Phi_ptr_0bc8,
    pair_const_Phi_ptr_Phi_ptr, pair_const_V_String__c781, pair_const_ValueNode_ptr_isize,
    pair_const_WasmCodePointer_u32, pair_const_i32_9ae8, pair_const_i32_HeapEntry_ptr, pair_const_string_HeapEntry_ptr,
    pair_const_u32_HeapEntry_ptr, pair_const_u32_RegallocLoopInfo, pair_const_u32_SmallVector_u8_8,
    pair_const_u32_Snapshot, pair_const_u32_u32, pair_const_usize_Handle_HeapNumber, pair_d024, pair_e08c,
    pair_u32_AvailableExpression,
};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, Phi, PropertyKey, ValueNode, VirtualObject};
use crate::src::objects::tagged::{Tagged_String_, Tagged_ea67};

#[inline]
pub unsafe fn launder_const_HeapObjectHeader_ptr(__p: *mut *const HeapObjectHeader) -> *mut *const HeapObjectHeader {
    __p
}

#[inline]
pub unsafe fn launder_a640(__p: *const __Cr_pair_0767_40767) -> *const __Cr_pair_0767_40767 { __p }

#[inline]
pub unsafe fn launder_ec80(__p: *const pair_5aab) -> *const pair_5aab { __p }

#[inline]
pub unsafe fn launder_64c0(__p: *const pair_u32_AvailableExpression) -> *const pair_u32_AvailableExpression { __p }

#[inline]
pub unsafe fn launder_d40f(__p: *const pair_PropertyKey_809d) -> *const pair_PropertyKey_809d { __p }

#[inline]
pub unsafe fn launder_01e1(__p: *const pair_ValueNode_ptr_NodeInfo) -> *const pair_ValueNode_ptr_NodeInfo { __p }

#[inline]
pub unsafe fn launder_3cf4(__p: *const pair_ValueNode_ptr_ValueNode_ptr) -> *const pair_ValueNode_ptr_ValueNode_ptr {
    __p
}

#[inline]
pub unsafe fn launder_const_tuple_ValueNode_ptr_i32(
    __p: *const tuple_ValueNode_ptr_i32,
) -> *const tuple_ValueNode_ptr_i32 {
    __p
}

#[inline]
pub unsafe fn launder_const_u32(__p: *const u32) -> *const u32 { __p }

#[inline]
pub unsafe fn launder_const_AstRawString_ptr(__p: *mut *const AstRawString) -> *mut *const AstRawString { __p }

#[inline]
pub unsafe fn launder_const_Operation(__p: *const Operation) -> *const Operation { __p }

#[inline]
pub unsafe fn launder_const_PackNode_ptr(__p: *mut *const PackNode) -> *mut *const PackNode { __p }

#[inline]
pub unsafe fn launder_const_PropertyKey(__p: *const PropertyKey) -> *const PropertyKey { __p }

#[inline]
pub unsafe fn launder_HeapObjectHeader_ptr(__p: *mut *mut HeapObjectHeader) -> *mut *mut HeapObjectHeader { __p }

#[inline]
pub unsafe fn launder_i32(__p: *mut i32) -> *mut i32 { __p }

#[inline]
pub unsafe fn launder_ab25(__p: *mut pair_b2d4) -> *mut pair_b2d4 { __p }

#[inline]
pub unsafe fn launder_930f(__p: *mut pair_1880) -> *mut pair_1880 { __p }

#[inline]
pub unsafe fn launder_9be1(__p: *mut pair_e08c) -> *mut pair_e08c { __p }

#[inline]
pub unsafe fn launder_a007(__p: *mut pair_const_i32_9ae8) -> *mut pair_const_i32_9ae8 { __p }

#[inline]
pub unsafe fn launder_pair_const_i32_HeapEntry_ptr(
    __p: *mut pair_const_i32_HeapEntry_ptr,
) -> *mut pair_const_i32_HeapEntry_ptr {
    __p
}

#[inline]
pub unsafe fn __Cr_launder_pair_const_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_28_bdae3(
    __p: *mut __Cr_pair_const_i32_GapMoveTargets_a75c9,
) -> *mut __Cr_pair_const_i32_GapMoveTargets_a75c9 {
    __p
}

#[inline]
pub unsafe fn __Cr_launder_pair_const_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_28_cb4b2(
    __p: *mut __Cr_pair_const_i32_GapMoveTargets_4f041,
) -> *mut __Cr_pair_const_i32_GapMoveTargets_4f041 {
    __p
}

#[inline]
pub unsafe fn __Cr_launder_pair_const_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_28_f702c(
    __p: *mut __Cr_pair_const_i32_GapMoveTargets_11e30,
) -> *mut __Cr_pair_const_i32_GapMoveTargets_11e30 {
    __p
}

#[inline]
pub unsafe fn launder_cd58(__p: *mut pair_1028) -> *mut pair_1028 { __p }

#[inline]
pub unsafe fn launder_pair_const_string_HeapEntry_ptr(
    __p: *mut pair_const_string_HeapEntry_ptr,
) -> *mut pair_const_string_HeapEntry_ptr {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_u32_u32(__p: *mut pair_const_u32_u32) -> *mut pair_const_u32_u32 { __p }

#[inline]
pub unsafe fn launder_pair_const_u32_SmallVector_u8_8(
    __p: *mut pair_const_u32_SmallVector_u8_8,
) -> *mut pair_const_u32_SmallVector_u8_8 {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_u32_HeapEntry_ptr(
    __p: *mut pair_const_u32_HeapEntry_ptr,
) -> *mut pair_const_u32_HeapEntry_ptr {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_u32_Snapshot(__p: *mut pair_const_u32_Snapshot) -> *mut pair_const_u32_Snapshot { __p }

#[inline]
pub unsafe fn launder_pair_const_u32_RegallocLoopInfo(
    __p: *mut pair_const_u32_RegallocLoopInfo,
) -> *mut pair_const_u32_RegallocLoopInfo {
    __p
}

#[inline]
pub unsafe fn launder_bb25(__p: *mut pair_const_usize_Handle_HeapNumber) -> *mut pair_const_usize_Handle_HeapNumber {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_AstRawString_ptr_i32(
    __p: *mut __Cr_pair_const_AstRawString_ptr_i32_f9723,
) -> *mut __Cr_pair_const_AstRawString_ptr_i32_f9723 {
    __p
}

#[inline]
pub unsafe fn launder_7655(__p: *mut pair_30cd) -> *mut pair_30cd { __p }

#[inline]
pub unsafe fn launder_pair_const_WasmCodePointer_u32(
    __p: *mut pair_const_WasmCodePointer_u32,
) -> *mut pair_const_WasmCodePointer_u32 {
    __p
}

#[inline]
pub unsafe fn launder_1083(__p: *mut pair_895c) -> *mut pair_895c { __p }

#[inline]
pub unsafe fn launder_0d50(__p: *mut pair_48b0) -> *mut pair_48b0 { __p }

#[inline]
pub unsafe fn launder_pair_const_AllocateOp_ptr_u32(
    __p: *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b,
) -> *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b {
    __p
}

#[inline]
pub unsafe fn launder_ef9f(__p: *mut pair_const_BlockIndex_035c) -> *mut pair_const_BlockIndex_035c { __p }

#[inline]
pub unsafe fn launder_d5da(__p: *mut pair_af3d) -> *mut pair_af3d { __p }

#[inline]
pub unsafe fn launder_d69d(
    __p: *mut pair_const_OpIndex_ZoneVector_OpIndex,
) -> *mut pair_const_OpIndex_ZoneVector_OpIndex {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_OpIndex_BaseData(
    __p: *mut __Cr_pair_const_OpIndex_BaseData_24360,
) -> *mut __Cr_pair_const_OpIndex_BaseData_24360 {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_OpIndex_BlockIndex(
    __p: *mut pair_const_OpIndex_BlockIndex,
) -> *mut pair_const_OpIndex_BlockIndex {
    __p
}

#[inline]
pub unsafe fn launder_7bae(__p: *mut pair_const_OpIndex_22af) -> *mut pair_const_OpIndex_22af { __p }

#[inline]
pub unsafe fn launder_7508(__p: *mut pair_const_OpIndex_0ba2) -> *mut pair_const_OpIndex_0ba2 { __p }

#[inline]
pub unsafe fn launder_e812(__p: *mut pair_const_OpIndex_54da) -> *mut pair_const_OpIndex_54da { __p }

#[inline]
pub unsafe fn launder_2f2e(__p: *mut pair_const_OpIndex_Deduplicator_ptr) -> *mut pair_const_OpIndex_Deduplicator_ptr {
    __p
}

#[inline]
pub unsafe fn launder_acf5(__p: *mut pair_const_V_String__c781) -> *mut pair_const_V_String__c781 { __p }

#[inline]
pub unsafe fn launder_20b3(__p: *mut pair_3fd4) -> *mut pair_3fd4 { __p }

#[inline]
pub unsafe fn launder_pair_const_NodeBase_ptr_NodeInfo(
    __p: *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca,
) -> *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_ObjectField_Key(
    __p: *mut pair_const_ObjectField_Key,
) -> *mut pair_const_ObjectField_Key {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_BasePage_ptr_isize(
    __p: *mut pair_const_BasePage_ptr_isize,
) -> *mut pair_const_BasePage_ptr_isize {
    __p
}

#[inline]
pub unsafe fn launder_3b3a(__p: *mut __Cr_pair_0767_40767) -> *mut __Cr_pair_0767_40767 { __p }

#[inline]
pub unsafe fn launder_1723(__p: *mut pair_5aab) -> *mut pair_5aab { __p }

#[inline]
pub unsafe fn launder_pair_u32_AvailableExpression(
    __p: *mut pair_u32_AvailableExpression,
) -> *mut pair_u32_AvailableExpression {
    __p
}

#[inline]
pub unsafe fn launder_dc3f(__p: *mut pair_49fb) -> *mut pair_49fb { __p }

#[inline]
pub unsafe fn launder_55bb(__p: *mut pair_4984) -> *mut pair_4984 { __p }

#[inline]
pub unsafe fn launder_6c67(__p: *mut pair_71a7) -> *mut pair_71a7 { __p }

#[inline]
pub unsafe fn launder_pair_const_Block_ptr_BlockPhis(
    __p: *mut pair_const_Block_ptr_BlockPhis,
) -> *mut pair_const_Block_ptr_BlockPhis {
    __p
}

#[inline]
pub unsafe fn launder_7775(__p: *mut pair_b972) -> *mut pair_b972 { __p }

#[inline]
pub unsafe fn launder_6a93(__p: *mut pair_6e77) -> *mut pair_6e77 { __p }

#[inline]
pub unsafe fn launder_1b13(__p: *mut pair_61f4) -> *mut pair_61f4 { __p }

#[inline]
pub unsafe fn launder_371c(__p: *mut pair_43c8) -> *mut pair_43c8 { __p }

#[inline]
pub unsafe fn launder_6a35(__p: *mut pair_8932) -> *mut pair_8932 { __p }

#[inline]
pub unsafe fn launder_6eb4(__p: *mut pair_a287) -> *mut pair_a287 { __p }

#[inline]
pub unsafe fn launder_2e03(__p: *mut pair_d024) -> *mut pair_d024 { __p }

#[inline]
pub unsafe fn launder_pair_const_NodeBase_ptr_Snapshot(
    __p: *mut pair_const_NodeBase_ptr_Snapshot,
) -> *mut pair_const_NodeBase_ptr_Snapshot {
    __p
}

#[inline]
pub unsafe fn launder_81fd(__p: *mut pair_const_Phi_ptr_0bc8) -> *mut pair_const_Phi_ptr_0bc8 { __p }

#[inline]
pub unsafe fn launder_pair_const_Phi_ptr_Phi_ptr(
    __p: *mut pair_const_Phi_ptr_Phi_ptr,
) -> *mut pair_const_Phi_ptr_Phi_ptr {
    __p
}

#[inline]
pub unsafe fn launder_08ea(__p: *mut pair_PropertyKey_809d) -> *mut pair_PropertyKey_809d { __p }

#[inline]
pub unsafe fn launder_pair_ValueNode_ptr_NodeInfo(
    __p: *mut pair_ValueNode_ptr_NodeInfo,
) -> *mut pair_ValueNode_ptr_NodeInfo {
    __p
}

#[inline]
pub unsafe fn launder_pair_ValueNode_ptr_ValueNode_ptr(
    __p: *mut pair_ValueNode_ptr_ValueNode_ptr,
) -> *mut pair_ValueNode_ptr_ValueNode_ptr {
    __p
}

#[inline]
pub unsafe fn launder_pair_const_ValueNode_ptr_isize(
    __p: *mut pair_const_ValueNode_ptr_isize,
) -> *mut pair_const_ValueNode_ptr_isize {
    __p
}

#[inline]
pub unsafe fn launder_291b(__p: *mut pair_36f9) -> *mut pair_36f9 { __p }

#[inline]
pub unsafe fn launder_7cbd(__p: *mut pair_a4f4) -> *mut pair_a4f4 { __p }

#[inline]
pub unsafe fn launder_tuple_ValueNode_ptr_i32(__p: *mut tuple_ValueNode_ptr_i32) -> *mut tuple_ValueNode_ptr_i32 { __p }

#[inline]
pub unsafe fn launder_u32(__p: *mut u32) -> *mut u32 { __p }

#[inline]
pub unsafe fn launder_Isolate_ptr(__p: *mut *mut Isolate) -> *mut *mut Isolate { __p }

#[inline]
pub unsafe fn launder_NormalPage_ptr(__p: *mut *mut NormalPage) -> *mut *mut NormalPage { __p }

#[inline]
pub unsafe fn launder_Tagged_String_(__p: *mut Tagged_String_) -> *mut Tagged_String_ { __p }

#[inline]
pub unsafe fn launder_4f2e(__p: *mut Tagged_ea67) -> *mut Tagged_ea67 { __p }

#[inline]
pub unsafe fn launder_Operation(__p: *mut Operation) -> *mut Operation { __p }

#[inline]
pub unsafe fn launder_V_None_(__p: *mut V_None_) -> *mut V_None_ { __p }

#[inline]
pub unsafe fn launder_BasicBlock_ptr(__p: *mut *mut BasicBlock) -> *mut *mut BasicBlock { __p }

#[inline]
pub unsafe fn launder_DeoptFrame_ptr(__p: *mut *mut DeoptFrame) -> *mut *mut DeoptFrame { __p }

#[inline]
pub unsafe fn launder_Phi_ptr(__p: *mut *mut Phi) -> *mut *mut Phi { __p }

#[inline]
pub unsafe fn launder_PropertyKey(__p: *mut PropertyKey) -> *mut PropertyKey { __p }

#[inline]
pub unsafe fn launder_ValueNode_ptr(__p: *mut *mut ValueNode) -> *mut *mut ValueNode { __p }

#[inline]
pub unsafe fn launder_const_ValueNode_ptr(__p: *const *mut ValueNode) -> *const *mut ValueNode { __p }

#[inline]
pub unsafe fn launder_VirtualObject_ptr(__p: *mut *mut VirtualObject) -> *mut *mut VirtualObject { __p }
