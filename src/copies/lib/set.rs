// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__functional::operations::{less_i32, less_string};
use crate::lib::__memory::shared_ptr::shared_ptr_NativeModule;
use crate::lib::__tree::{__tree_const_iterator_string_3d7e, __tree_string_f36e};
use crate::lib::__utility::pair::pair_3654;
use crate::lib::initializer_list::{initializer_list_string, initializer_list_string_view};
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::ast::modules::{
    SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_ModuleRequestComparer,
};
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::register_allocator::{LinearScanAllocator_UnhandledLiveRangeOrdering, LiveRange};
use crate::src::compiler::backend::register_allocator_verifier::OperandAsKeyLess;
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
use crate::src::compiler::js_inlining_heuristic::{JSInliningHeuristic_Candidate, JSInliningHeuristic_CandidateCompare};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_BlockCmp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo_StoreOp};
use crate::src::copies::lib::__functional::operations::{
    __Cr_less_BasicBlock_ptr_adf9e, __Cr_less_Segment_18351, __Cr_less_Segment_1d5d8, __Cr_less_Segment_8b330,
    __Cr_less_Segment_c03fa, less_Builtin, less_ElementsKind, less_HeapObjectHeader_ptr, less_InlinedAllocation_ptr,
    less_Node_ptr, less_OpIndex, less_PropertyKey, less_RpoNumber, less_String16, less_Tagged_AccessorPair,
    less_ValueNode_ptr, less_Variable_ptr, less_const_MemoryChunk_ptr, less_shared_ptr_NativeModule, less_string_view,
    less_tuple_ValueNode_ptr_i32, less_u16, less_u32, less_usize, less_void_ptr,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_311c, reverse_iterator_6fff, reverse_iterator_d50b, reverse_iterator_d629,
};
use crate::src::copies::lib::__memory::allocator::{__Cr_allocator_Segment_030b8, op_eq_Segment_Segment};
use crate::src::copies::lib::__tree::{
    __tree_165f, __tree_16d0, __tree_3e43, __tree_40f9, __tree_6cd1, __tree_9f6d, __tree_AddressRegion_e6d1,
    __tree_BasicBlock_ptr_8317, __tree_Builtin_262a, __tree_Candidate_5708, __tree_ElementsKind_2161,
    __tree_Impl_ptr_1fa0, __tree_LiveRange_ptr_48db, __tree_Node_ptr_7bf9, __tree_Node_ptr_f7d2, __tree_OpIndex_3013,
    __tree_PropertyKey_fe47, __tree_RpoNumber_b1c7, __tree_RpoNumber_ec60, __tree_Segment_50b2, __tree_Segment_7d6c,
    __tree_Segment_c664, __tree_Segment_c8a3, __tree_String16_f71d, __tree_ValueNode_ptr_6a81,
    __tree_Variable_ptr_6773, __tree_WeakCallbackItem_8269, __tree_c6c1, __tree_const_Block_ptr_46e2,
    __tree_const_iterator_03b5, __tree_const_iterator_0a46, __tree_const_iterator_3e30, __tree_const_iterator_5034,
    __tree_const_iterator_6317, __tree_const_iterator_6c4e, __tree_const_iterator_9905,
    __tree_const_iterator_AddressRegion_518b, __tree_const_iterator_BasicBlock_ptr_a5df,
    __tree_const_iterator_Builtin_9e1f, __tree_const_iterator_Candidate_7836, __tree_const_iterator_ElementsKind_60fc,
    __tree_const_iterator_Impl_ptr_eb42, __tree_const_iterator_LiveRange_ptr_e887, __tree_const_iterator_Node_ptr_cf3d,
    __tree_const_iterator_PropertyKey_d7fb, __tree_const_iterator_RpoNumber_8633, __tree_const_iterator_Segment_007c,
    __tree_const_iterator_Segment_0c68, __tree_const_iterator_Segment_0f25, __tree_const_iterator_Segment_12e2,
    __tree_const_iterator_String16_d93e, __tree_const_iterator_ValueNode_ptr_3da6,
    __tree_const_iterator_Variable_ptr_38c8, __tree_const_iterator_WeakCallbackItem_59bd, __tree_const_iterator_a023,
    __tree_const_iterator_aa6b, __tree_const_iterator_const_Block_ptr_9e07, __tree_const_iterator_i32_50d3,
    __tree_const_iterator_u16_c121, __tree_const_iterator_u32_9018, __tree_const_iterator_usize_1501,
    __tree_const_iterator_void_ptr_6bc2, __tree_d3a8, __tree_f569, __tree_f9ff, __tree_i32_less_i32_ZoneIntAllocator,
    __tree_i32_less_i32_allocator_i32, __tree_string_view_1a31, __tree_u16_less_u16_allocator_u16,
    __tree_u32_less_u32_ZoneAllocator_u32, __tree_u32_less_u32_allocator_u32, __tree_usize_less_usize_allocator_usize,
    __tree_void_ptr_60f7, op_ne___tree_const_iterator_03b5_ref, op_ne___tree_const_iterator_RpoNumber_8633_ref,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_e2ed_ee2ed, pair_0469, pair_1435, pair_1444, pair_1826, pair_1dd4, pair_2176, pair_2b2e, pair_2d16,
    pair_2f3f, pair_4326, pair_5b5a, pair_5eb3, pair_5f22, pair_68f4, pair_79ba, pair_7d21, pair_8043, pair_87e5,
    pair_8e1a, pair_9c9c, pair_ae6f, pair_b217, pair_b299, pair_b6bd, pair_bfd9, pair_c45a, pair_cf8b, pair_d2d9,
    pair_e76b, pair_e8d7, pair_f626,
};
use crate::src::copies::lib::initializer_list::{
    initializer_list_BasicBlock_ptr, initializer_list_ElementsKind, initializer_list_u16,
};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::handles::handles::Handle_SourceTextModule;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_Struct;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{InlinedAllocation, PropertyKey, ValueNode};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::source_text_module::SourceTextModule_AsyncEvaluationOrdinalCompare;
use crate::src::objects::tagged::Tagged_AccessorPair;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_Segment, SegmentedTable_6649_Segment, SegmentedTable_JSDispatchEntry_536870912_Segment,
    SegmentedTable_f810_Segment,
};
use crate::src::zone::zone_allocator::{
    ZoneAllocator_Candidate, ZoneAllocator_Handle_SourceTextModule, ZoneAllocator_Impl_ptr,
    ZoneAllocator_InlinedAllocation_ptr, ZoneAllocator_InstructionOperand, ZoneAllocator_LiveRange_ptr,
    ZoneAllocator_Node_ptr, ZoneAllocator_OpIndex, ZoneAllocator_PropertyKey, ZoneAllocator_RpoNumber,
    ZoneAllocator_StoreLoadInfo_StoreOp, ZoneAllocator_ValueNode_ptr, ZoneAllocator_const_AstModuleRequest_ptr,
    ZoneAllocator_const_Block_ptr, ZoneAllocator_tuple_ValueNode_ptr_i32, ZoneAllocator_u32, ZoneIntAllocator,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_u16 {
    pub __tree_: __tree_u16_less_u16_allocator_u16,
}

impl rt::Destroy for set_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u16) { set_u16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_const_MemoryChunk_ptr {
    pub __tree_: __tree_f569,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_e53c {
    pub __tree_: __tree_3e43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_const_Block_ptr_0a45 {
    pub __tree_: __tree_const_Block_ptr_46e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_HeapObjectHeader_ptr {
    pub __tree_: __tree_6cd1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_WeakCallbackItem_const_Struct {
    pub __tree_: __tree_WeakCallbackItem_8269,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_i32 {
    pub __tree_: __tree_i32_less_i32_allocator_i32,
}

impl rt::Destroy for set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_i32) { set_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_i32_less_i32_ZoneIntAllocator {
    pub __tree_: __tree_i32_less_i32_ZoneIntAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_shared_ptr_NativeModule {
    pub __tree_: __tree_9f6d,
}

impl rt::Destroy for set_shared_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_shared_ptr_NativeModule) { set_shared_ptr_NativeModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_string_view {
    pub __tree_: __tree_string_view_1a31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_3e82 {
    pub __tree_: __tree_40f9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_u32 {
    pub __tree_: __tree_u32_less_u32_allocator_u32,
}

impl rt::Destroy for set_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_u32) { set_u32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_u32_less_u32_ZoneAllocator_u32 {
    pub __tree_: __tree_u32_less_u32_ZoneAllocator_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_usize {
    pub __tree_: __tree_usize_less_usize_allocator_usize,
}

impl rt::Destroy for set_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_usize) { set_usize::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_AddressRegion_StartAddressLess {
    pub __tree_: __tree_AddressRegion_e6d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Builtin {
    pub __tree_: __tree_Builtin_262a,
}

impl rt::Destroy for set_Builtin {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Builtin) { set_Builtin::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_ElementsKind {
    pub __tree_: __tree_ElementsKind_2161,
}

impl rt::Destroy for set_ElementsKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_ElementsKind) { set_ElementsKind::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_bdbb {
    pub __tree_: __tree_165f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_set_Segment_bc791 {
    pub __tree_: __tree_Segment_c664,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_set_Segment_6c00f {
    pub __tree_: __tree_Segment_7d6c,
}

impl rt::Destroy for __Cr_set_Segment_6c00f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_set_Segment_6c00f) { __Cr_set_Segment_6c00f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_set_Segment_8024b {
    pub __tree_: __tree_Segment_c8a3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_set_Segment_918ac {
    pub __tree_: __tree_Segment_50b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Tagged_AccessorPair {
    pub __tree_: __tree_16d0,
}

impl rt::Destroy for set_Tagged_AccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Tagged_AccessorPair) { set_Tagged_AccessorPair::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Variable_ptr {
    pub __tree_: __tree_Variable_ptr_6773,
}

impl rt::Destroy for set_Variable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Variable_ptr) { set_Variable_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Impl_ptr_7e4c {
    pub __tree_: __tree_Impl_ptr_1fa0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_84e0 {
    pub __tree_: __tree_d3a8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Candidate_04dc {
    pub __tree_: __tree_Candidate_5708,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Node_ptr {
    pub __tree_: __tree_Node_ptr_7bf9,
}

impl rt::Destroy for set_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_Node_ptr) { set_Node_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_Node_ptr_085b {
    pub __tree_: __tree_Node_ptr_f7d2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_RpoNumber {
    pub __tree_: __tree_RpoNumber_ec60,
}

impl rt::Destroy for set_RpoNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_RpoNumber) { set_RpoNumber::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_RpoNumber_271b {
    pub __tree_: __tree_RpoNumber_b1c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_OpIndex_c1e0 {
    pub __tree_: __tree_OpIndex_3013,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_9a49 {
    pub __tree_: __tree_c6c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_BasicBlock_ptr {
    pub __tree_: __tree_BasicBlock_ptr_8317,
}

impl rt::Destroy for set_BasicBlock_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_BasicBlock_ptr) { set_BasicBlock_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_0747 {
    pub __tree_: __tree_f9ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_PropertyKey_060a {
    pub __tree_: __tree_PropertyKey_fe47,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_ValueNode_ptr_02b1 {
    pub __tree_: __tree_ValueNode_ptr_6a81,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_String16 {
    pub __tree_: __tree_String16_f71d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_void_ptr {
    pub __tree_: __tree_void_ptr_60f7,
}

impl set_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_u16_less_u16_allocator_u16::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_u16));
    }
}

impl set_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f569::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_const_MemoryChunk_ptr));
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_6cd1::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_HeapObjectHeader_ptr));
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_i32_less_i32_allocator_i32::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_i32));
    }
}

impl set_shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_9f6d::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_shared_ptr_NativeModule));
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_ctor_82420(this: *mut Self) {
        __tree_string_f36e::__Cr_ctor_less_string_ref_86f9b(&raw mut (*this).__tree_, rt::zeroed!(less_string));
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_u32_less_u32_allocator_u32::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_u32));
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_usize_less_usize_allocator_usize::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_usize));
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_AddressRegion_e6d1::ctor(&raw mut (*this).__tree_, rt::zeroed!(AddressRegion_StartAddressLess));
    }
}

impl set_Builtin {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Builtin_262a::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_Builtin));
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_ElementsKind_2161::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_ElementsKind));
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Segment_c664::ctor(&raw mut (*this).__tree_, rt::zeroed!(__Cr_less_Segment_1d5d8));
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Segment_7d6c::ctor(&raw mut (*this).__tree_, rt::zeroed!(__Cr_less_Segment_8b330));
    }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Segment_c8a3::ctor(&raw mut (*this).__tree_, rt::zeroed!(__Cr_less_Segment_c03fa));
    }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Segment_50b2::ctor(&raw mut (*this).__tree_, rt::zeroed!(__Cr_less_Segment_18351));
    }
}

impl set_Tagged_AccessorPair {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_16d0::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_Tagged_AccessorPair));
    }
}

impl set_Variable_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Variable_ptr_6773::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_Variable_ptr));
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_Node_ptr_7bf9::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_Node_ptr));
    }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_RpoNumber_ec60::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_RpoNumber));
    }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_BasicBlock_ptr_8317::ctor(&raw mut (*this).__tree_, rt::zeroed!(__Cr_less_BasicBlock_ptr_adf9e));
    }
}

impl set_String16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_String16_f71d::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_String16));
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_void_ptr_60f7::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_void_ptr));
    }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: OldToNewRememberedSet_Struct) {
        __tree_WeakCallbackItem_8269::ctor(&raw mut (*this).__tree_, __comp);
    }
}

impl set_e53c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: SourceTextModuleDescriptor_ModuleRequestComparer,
        __a: ZoneAllocator_const_AstModuleRequest_ptr,
    ) {
        __tree_3e43::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn ctor_BlockCmp_ref(this: *mut Self, __comp: LoopFinder_BlockCmp, __a: ZoneAllocator_const_Block_ptr) {
        __tree_const_Block_ptr_46e2::ctor_BlockCmp_ref(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor_less_i32_ref(this: *mut Self, __comp: less_i32, __a: ZoneIntAllocator) {
        __tree_i32_less_i32_ZoneIntAllocator::ctor_less_i32_ref(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: less_tuple_ValueNode_ptr_i32,
        __a: ZoneAllocator_tuple_ValueNode_ptr_i32,
    ) {
        __tree_40f9::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u32, __a: ZoneAllocator_u32) {
        __tree_u32_less_u32_ZoneAllocator_u32::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_bdbb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: SourceTextModule_AsyncEvaluationOrdinalCompare,
        __a: ZoneAllocator_Handle_SourceTextModule,
    ) {
        __tree_165f::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_Impl_ptr_7e4c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: CodeAssemblerVariable_ImplComparator, __a: ZoneAllocator_Impl_ptr) {
        __tree_Impl_ptr_1fa0::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: OperandAsKeyLess, __a: ZoneAllocator_InstructionOperand) {
        __tree_d3a8::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: JSInliningHeuristic_CandidateCompare, __a: ZoneAllocator_Candidate) {
        __tree_Candidate_5708::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_Node_ptr_085b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Node_ptr, __a: ZoneAllocator_Node_ptr) {
        __tree_Node_ptr_f7d2::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_RpoNumber_271b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_RpoNumber, __a: ZoneAllocator_RpoNumber) {
        __tree_RpoNumber_b1c7::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_OpIndex_c1e0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_OpIndex, __a: ZoneAllocator_OpIndex) {
        __tree_OpIndex_3013::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: StoreInfoCompare, __a: ZoneAllocator_StoreLoadInfo_StoreOp) {
        __tree_c6c1::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_0747 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_InlinedAllocation_ptr, __a: ZoneAllocator_InlinedAllocation_ptr) {
        __tree_f9ff::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_PropertyKey, __a: ZoneAllocator_PropertyKey) {
        __tree_PropertyKey_fe47::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_ValueNode_ptr, __a: ZoneAllocator_ValueNode_ptr) {
        __tree_ValueNode_ptr_6a81::ctor(&raw mut (*this).__tree_, __comp, __a);
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn ctor_set_u16_ref(this: *mut Self, __s: *const Self) {
        __tree_u16_less_u16_allocator_u16::ctor___tree_u16_less_u16_allocator_u16_ref(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
    }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __s: *const Self) {
        __tree_const_Block_ptr_46e2::ctor(&raw mut (*this).__tree_, &raw const (*__s).__tree_);
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_set_usize_ref_7d405(this: *mut Self, __s: *const Self) {
        __tree_usize_less_usize_allocator_usize::__Cr_ctor___tree_usize_less_usize_allocator_usize_ref_56a88(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
    }
}

impl set_Builtin {
    #[inline]
    pub unsafe fn ctor_set_Builtin_ref(this: *mut Self, __s: *mut Self) {
        __tree_Builtin_262a::ctor___tree_Builtin_262a_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn ctor_set_ElementsKind_ref(this: *mut Self, __s: *mut Self) {
        __tree_ElementsKind_2161::ctor___tree_ElementsKind_2161_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn ctor_set_Node_ptr_ref(this: *mut Self, __s: *mut Self) {
        __tree_Node_ptr_7bf9::ctor___tree_Node_ptr_7bf9_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn ctor_initializer_list_u16(this: *mut Self, __il: initializer_list_u16, __comp: less_u16) {
        __tree_u16_less_u16_allocator_u16::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_u16_ptr(this, __il.begin(), __il.end());
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_string_less_string_ref_e0677(
        this: *mut Self,
        __il: initializer_list_string,
        __comp: less_string,
    ) {
        __tree_string_f36e::__Cr_ctor_less_string_ref_86f9b(&raw mut (*this).__tree_, __comp);
        Self::__Cr_insert_const_string_ptr_string_ptr_string_ptr_783_85d29(this, __il.begin(), __il.end());
    }
}

impl set_string_view {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_string_view, __comp: less_string_view) {
        __tree_string_view_1a31::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_string_view_ptr(this, __il.begin(), __il.end());
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn ctor_initializer_list_ElementsKind(
        this: *mut Self,
        __il: initializer_list_ElementsKind,
        __comp: less_ElementsKind,
    ) {
        __tree_ElementsKind_2161::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_ElementsKind_ptr(this, __il.begin(), __il.end());
    }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn ctor_initializer_list_BasicBlock_ptr(
        this: *mut Self,
        __il: initializer_list_BasicBlock_ptr,
        __comp: __Cr_less_BasicBlock_ptr_adf9e,
    ) {
        __tree_BasicBlock_ptr_8317::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_BasicBlock_ptr_ptr(this, __il.begin(), __il.end());
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_6cd1::op_assign(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
        this
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_set_string_ref_a9546(this: *mut Self, __s: *mut Self) -> *mut Self {
        __tree_string_f36e::__Cr_op_assign___tree_string_f36e_ref_7a37f(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
        this
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_u16_less_u16_allocator_u16::dtor(&raw mut (*this).__tree_); }
}

impl set_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f569::dtor(&raw mut (*this).__tree_); }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_const_Block_ptr_46e2::dtor(&raw mut (*this).__tree_); }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_6cd1::dtor(&raw mut (*this).__tree_); }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_WeakCallbackItem_8269::dtor(&raw mut (*this).__tree_); }
}

impl set_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_i32_less_i32_allocator_i32::dtor(&raw mut (*this).__tree_); }
}

impl set_shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_9f6d::dtor(&raw mut (*this).__tree_); }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_dtor_33749(this: *mut Self) { __tree_string_f36e::__Cr_dtor_eafdd(&raw mut (*this).__tree_); }
}

impl set_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_u32_less_u32_allocator_u32::dtor(&raw mut (*this).__tree_); }
}

impl set_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_u32_less_u32_ZoneAllocator_u32::dtor(&raw mut (*this).__tree_); }
}

impl set_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_usize_less_usize_allocator_usize::dtor(&raw mut (*this).__tree_); }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_AddressRegion_e6d1::dtor(&raw mut (*this).__tree_); }
}

impl set_Builtin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Builtin_262a::dtor(&raw mut (*this).__tree_); }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_ElementsKind_2161::dtor(&raw mut (*this).__tree_); }
}

impl set_bdbb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_165f::dtor(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Segment_c664::dtor(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Segment_7d6c::dtor(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Segment_c8a3::dtor(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Segment_50b2::dtor(&raw mut (*this).__tree_); }
}

impl set_Tagged_AccessorPair {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_16d0::dtor(&raw mut (*this).__tree_); }
}

impl set_Variable_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Variable_ptr_6773::dtor(&raw mut (*this).__tree_); }
}

impl set_Impl_ptr_7e4c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Impl_ptr_1fa0::dtor(&raw mut (*this).__tree_); }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Candidate_5708::dtor(&raw mut (*this).__tree_); }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Node_ptr_7bf9::dtor(&raw mut (*this).__tree_); }
}

impl set_Node_ptr_085b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_Node_ptr_f7d2::dtor(&raw mut (*this).__tree_); }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_RpoNumber_ec60::dtor(&raw mut (*this).__tree_); }
}

impl set_RpoNumber_271b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_RpoNumber_b1c7::dtor(&raw mut (*this).__tree_); }
}

impl set_OpIndex_c1e0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_OpIndex_3013::dtor(&raw mut (*this).__tree_); }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c6c1::dtor(&raw mut (*this).__tree_); }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_BasicBlock_ptr_8317::dtor(&raw mut (*this).__tree_); }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_ValueNode_ptr_6a81::dtor(&raw mut (*this).__tree_); }
}

impl set_String16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_String16_f71d::dtor(&raw mut (*this).__tree_); }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_void_ptr_60f7::dtor(&raw mut (*this).__tree_); }
}

impl set_u16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_u16_c121 {
        __tree_const_iterator_u16_c121::new(__tree_u16_less_u16_allocator_u16::begin(&raw mut (*this).__tree_))
    }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_const_Block_ptr_9e07 {
        __tree_const_iterator_const_Block_ptr_9e07::new(__tree_const_Block_ptr_46e2::begin(&raw mut (*this).__tree_))
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_6c4e {
        __tree_const_iterator_6c4e::new(__tree_6cd1::begin(&raw mut (*this).__tree_))
    }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_WeakCallbackItem_59bd {
        __tree_const_iterator_WeakCallbackItem_59bd::new(__tree_WeakCallbackItem_8269::begin(&raw mut (*this).__tree_))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_allocator_i32::begin(&raw mut (*this).__tree_))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_begin_f4fa9(this: *mut Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(
            __tree_string_f36e::__Cr_begin_1f424(&raw mut (*this).__tree_),
        )
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_u32_9018 {
        __tree_const_iterator_u32_9018::new(__tree_u32_less_u32_allocator_u32::begin(&raw mut (*this).__tree_))
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::new(__tree_AddressRegion_e6d1::begin(&raw mut (*this).__tree_))
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_ElementsKind_60fc {
        __tree_const_iterator_ElementsKind_60fc::new(__tree_ElementsKind_2161::begin(&raw mut (*this).__tree_))
    }
}

impl set_bdbb {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_6317 {
        __tree_const_iterator_6317::new(__tree_165f::begin(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Segment_0c68 {
        __tree_const_iterator_Segment_0c68::new(__tree_Segment_c664::begin(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Segment_007c {
        __tree_const_iterator_Segment_007c::new(__tree_Segment_7d6c::begin(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Segment_0f25 {
        __tree_const_iterator_Segment_0f25::new(__tree_Segment_c8a3::begin(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Segment_12e2 {
        __tree_const_iterator_Segment_12e2::new(__tree_Segment_50b2::begin(&raw mut (*this).__tree_))
    }
}

impl set_Impl_ptr_7e4c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Impl_ptr_eb42 {
        __tree_const_iterator_Impl_ptr_eb42::new(__tree_Impl_ptr_1fa0::begin(&raw mut (*this).__tree_))
    }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Candidate_7836 {
        __tree_const_iterator_Candidate_7836::new(__tree_Candidate_5708::begin(&raw mut (*this).__tree_))
    }
}

impl set_Node_ptr_085b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::new(__tree_Node_ptr_f7d2::begin(&raw mut (*this).__tree_))
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_u16_c121 {
        __tree_u16_less_u16_allocator_u16::begin_const(&raw const (*this).__tree_)
    }
}

impl set_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_5034 {
        __tree_f569::begin(&raw const (*this).__tree_)
    }
}

impl set_e53c {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_aa6b {
        __tree_3e43::begin(&raw const (*this).__tree_)
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_6c4e {
        __tree_6cd1::begin_const(&raw const (*this).__tree_)
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_i32_50d3 {
        __tree_i32_less_i32_allocator_i32::begin_const(&raw const (*this).__tree_)
    }
}

impl set_string {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::begin_const(&raw const (*this).__tree_)
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_9905 {
        __tree_40f9::begin(&raw const (*this).__tree_)
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_AddressRegion_518b {
        __tree_AddressRegion_e6d1::begin_const(&raw const (*this).__tree_)
    }
}

impl set_Builtin {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Builtin_9e1f {
        __tree_Builtin_262a::begin(&raw const (*this).__tree_)
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_ElementsKind_60fc {
        __tree_ElementsKind_2161::begin_const(&raw const (*this).__tree_)
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_Segment_007c {
        __tree_Segment_7d6c::begin_const(&raw const (*this).__tree_)
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_a023 {
        __tree_d3a8::begin(&raw const (*this).__tree_)
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_Node_ptr_7bf9::begin(&raw const (*this).__tree_)
    }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_RpoNumber_8633 {
        __tree_RpoNumber_ec60::begin(&raw const (*this).__tree_)
    }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_3e30 {
        __tree_c6c1::begin(&raw const (*this).__tree_)
    }
}

impl set_0747 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_03b5 {
        __tree_f9ff::begin(&raw const (*this).__tree_)
    }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_PropertyKey_d7fb {
        __tree_PropertyKey_fe47::begin(&raw const (*this).__tree_)
    }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_ValueNode_ptr_3da6 {
        __tree_ValueNode_ptr_6a81::begin(&raw const (*this).__tree_)
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_void_ptr_60f7::begin_const(&raw const (*this).__tree_)
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_u16_c121 {
        __tree_const_iterator_u16_c121::new(__tree_u16_less_u16_allocator_u16::end(&raw mut (*this).__tree_))
    }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_const_Block_ptr_9e07 {
        __tree_const_iterator_const_Block_ptr_9e07::new(__tree_const_Block_ptr_46e2::end(&raw mut (*this).__tree_))
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_6c4e {
        __tree_const_iterator_6c4e::new(__tree_6cd1::end(&raw mut (*this).__tree_))
    }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_WeakCallbackItem_59bd {
        __tree_const_iterator_WeakCallbackItem_59bd::new(__tree_WeakCallbackItem_8269::end(&raw mut (*this).__tree_))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_allocator_i32::end(&raw mut (*this).__tree_))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_end_8883c(this: *mut Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(
            __tree_string_f36e::__Cr_end_78467(&raw mut (*this).__tree_),
        )
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_u32_9018 {
        __tree_const_iterator_u32_9018::new(__tree_u32_less_u32_allocator_u32::end(&raw mut (*this).__tree_))
    }
}

impl set_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_u32_9018 {
        __tree_const_iterator_u32_9018::new(__tree_u32_less_u32_ZoneAllocator_u32::end(&raw mut (*this).__tree_))
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_usize_1501 {
        __tree_const_iterator_usize_1501::new(__tree_usize_less_usize_allocator_usize::end(&raw mut (*this).__tree_))
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::new(__tree_AddressRegion_e6d1::end(&raw mut (*this).__tree_))
    }
}

impl set_bdbb {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_6317 {
        __tree_const_iterator_6317::new(__tree_165f::end(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Segment_0c68 {
        __tree_const_iterator_Segment_0c68::new(__tree_Segment_c664::end(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Segment_007c {
        __tree_const_iterator_Segment_007c::new(__tree_Segment_7d6c::end(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Segment_0f25 {
        __tree_const_iterator_Segment_0f25::new(__tree_Segment_c8a3::end(&raw mut (*this).__tree_))
    }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Segment_12e2 {
        __tree_const_iterator_Segment_12e2::new(__tree_Segment_50b2::end(&raw mut (*this).__tree_))
    }
}

impl set_Tagged_AccessorPair {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_0a46 {
        __tree_const_iterator_0a46::new(__tree_16d0::end(&raw mut (*this).__tree_))
    }
}

impl set_Variable_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Variable_ptr_38c8 {
        __tree_const_iterator_Variable_ptr_38c8::new(__tree_Variable_ptr_6773::end(&raw mut (*this).__tree_))
    }
}

impl set_Impl_ptr_7e4c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Impl_ptr_eb42 {
        __tree_const_iterator_Impl_ptr_eb42::new(__tree_Impl_ptr_1fa0::end(&raw mut (*this).__tree_))
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_a023 {
        __tree_const_iterator_a023::new(__tree_d3a8::end(&raw mut (*this).__tree_))
    }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Candidate_7836 {
        __tree_const_iterator_Candidate_7836::new(__tree_Candidate_5708::end(&raw mut (*this).__tree_))
    }
}

impl set_Node_ptr_085b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::new(__tree_Node_ptr_f7d2::end(&raw mut (*this).__tree_))
    }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_BasicBlock_ptr_a5df {
        __tree_const_iterator_BasicBlock_ptr_a5df::new(__tree_BasicBlock_ptr_8317::end(&raw mut (*this).__tree_))
    }
}

impl set_String16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_String16_d93e {
        __tree_const_iterator_String16_d93e::new(__tree_String16_f71d::end(&raw mut (*this).__tree_))
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_u16_c121 {
        __tree_u16_less_u16_allocator_u16::end_const(&raw const (*this).__tree_)
    }
}

impl set_e53c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_aa6b { __tree_3e43::end(&raw const (*this).__tree_) }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_6c4e {
        __tree_6cd1::end_const(&raw const (*this).__tree_)
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_end_const_45ed6(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::__Cr_end_const_29ad7(&raw const (*this).__tree_)
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_9905 { __tree_40f9::end(&raw const (*this).__tree_) }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_AddressRegion_518b {
        __tree_AddressRegion_e6d1::end_const(&raw const (*this).__tree_)
    }
}

impl set_Builtin {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Builtin_9e1f {
        __tree_Builtin_262a::end(&raw const (*this).__tree_)
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_ElementsKind_60fc {
        __tree_ElementsKind_2161::end(&raw const (*this).__tree_)
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_Segment_007c {
        __tree_Segment_7d6c::end_const(&raw const (*this).__tree_)
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_a023 {
        __tree_d3a8::end_const(&raw const (*this).__tree_)
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_Node_ptr_7bf9::end(&raw const (*this).__tree_)
    }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_RpoNumber_8633 {
        __tree_RpoNumber_ec60::end(&raw const (*this).__tree_)
    }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_3e30 { __tree_c6c1::end(&raw const (*this).__tree_) }
}

impl set_0747 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_03b5 { __tree_f9ff::end(&raw const (*this).__tree_) }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_PropertyKey_d7fb {
        __tree_PropertyKey_fe47::end(&raw const (*this).__tree_)
    }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_ValueNode_ptr_3da6 {
        __tree_ValueNode_ptr_6a81::end(&raw const (*this).__tree_)
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_void_ptr_60f7::end_const(&raw const (*this).__tree_)
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_311c { reverse_iterator_311c::new(Self::end(this)) }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_d50b { reverse_iterator_d50b::new(Self::end(this)) }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_d629 { reverse_iterator_d629::new(Self::end(this)) }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_6fff {
        reverse_iterator_6fff::new(Self::end_const(this))
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_311c { reverse_iterator_311c::new(Self::begin(this)) }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_d50b { reverse_iterator_d50b::new(Self::begin(this)) }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_d629 { reverse_iterator_d629::new(Self::begin(this)) }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_6fff {
        reverse_iterator_6fff::new(Self::begin_const(this))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __tree_const_iterator_i32_50d3 { Self::begin_const(this) }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __tree_const_iterator_3e30 { Self::begin(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __tree_const_iterator_3e30 { Self::end(this) }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_6cd1::size(&raw const (*this).__tree_) == 0 }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree_WeakCallbackItem_8269::size(&raw const (*this).__tree_) == 0
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree_i32_less_i32_allocator_i32::size(&raw const (*this).__tree_) == 0
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_40f9::size(&raw const (*this).__tree_) == 0 }
}

impl set_usize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree_usize_less_usize_allocator_usize::size(&raw const (*this).__tree_) == 0
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_ElementsKind_2161::size(&raw const (*this).__tree_) == 0 }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_Segment_7d6c::size(&raw const (*this).__tree_) == 0 }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_d3a8::size(&raw const (*this).__tree_) == 0 }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_Candidate_5708::size(&raw const (*this).__tree_) == 0 }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_BasicBlock_ptr_8317::size(&raw const (*this).__tree_) == 0 }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_PropertyKey_fe47::size(&raw const (*this).__tree_) == 0 }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_ValueNode_ptr_6a81::size(&raw const (*this).__tree_) == 0 }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_void_ptr_60f7::size(&raw const (*this).__tree_) == 0 }
}

impl set_e53c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_3e43::size(&raw const (*this).__tree_) }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_const_Block_ptr_46e2::size(&raw const (*this).__tree_) }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_size_const_9580b(this: *const Self) -> usize {
        __tree_string_f36e::__Cr_size_const_31b3e(&raw const (*this).__tree_)
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_40f9::size(&raw const (*this).__tree_) }
}

impl set_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_u32_less_u32_allocator_u32::size(&raw const (*this).__tree_)
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Segment_c664::size(&raw const (*this).__tree_) }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Segment_7d6c::size(&raw const (*this).__tree_) }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Segment_c8a3::size(&raw const (*this).__tree_) }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Segment_50b2::size(&raw const (*this).__tree_) }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_Candidate_5708::size(&raw const (*this).__tree_) }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_RpoNumber_ec60::size(&raw const (*this).__tree_) }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_c6c1::size(&raw const (*this).__tree_) }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_PropertyKey_fe47::size(&raw const (*this).__tree_) }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_ValueNode_ptr_6a81::size(&raw const (*this).__tree_) }
}

impl set_u16 {
    #[inline]
    pub unsafe fn emplace_u16_ref(this: *mut Self, __args: *mut u16) -> pair_4326 {
        pair_4326::new_2b92(__tree_u16_less_u16_allocator_u16::__emplace_unique_u16_ref(
            &raw mut (*this).__tree_,
            __args,
        ))
    }
}

impl set_Builtin {
    #[inline]
    pub unsafe fn emplace_Builtin_ref(this: *mut Self, __args: *mut Builtin) -> pair_5eb3 {
        pair_5eb3::new_1f55(__tree_Builtin_262a::__emplace_unique_Builtin_ref(&raw mut (*this).__tree_, __args))
    }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *const Block) -> pair_0469 {
        pair_0469::new_5237(__tree_const_Block_ptr_46e2::__emplace_unique_Block_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const MarkingWorklists_WeakCallbackItem) -> pair_9c9c {
        pair_9c9c::new_8930(__tree_WeakCallbackItem_8269::__emplace_unique_WeakCallbackItem_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn __Cr_insert_i32_ref_4ba5f(this: *mut Self, __v: *const i32) -> pair_c45a {
        pair_c45a::new_874e(__tree_i32_less_i32_allocator_i32::__emplace_unique_i32_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const i32) -> pair_c45a {
        pair_c45a::new_874e(__tree_i32_less_i32_ZoneIntAllocator::__emplace_unique_i32_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_b454c(this: *mut Self, __v: *const string) -> pair_3654 {
        pair_3654::new_3b76(__tree_string_f36e::__Cr___emplace_unique_string_ref_string_ref_1076_27d9c(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const tuple_ValueNode_ptr_i32) -> pair_b6bd {
        pair_b6bd::new_905e(__tree_40f9::__emplace_unique_tuple_ValueNode_ptr_i32_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_u32 {
    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_cc683(this: *mut Self, __v: *const u32) -> pair_b217 {
        pair_b217::new_8724(__tree_u32_less_u32_allocator_u32::__emplace_unique_u32_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_f79f6(this: *mut Self, __v: *const u32) -> pair_b217 {
        pair_b217::new_8724(__tree_u32_less_u32_ZoneAllocator_u32::__emplace_unique_u32_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_aaf95(this: *mut Self, __v: *const usize) -> pair_5f22 {
        pair_5f22::new_e996(__tree_usize_less_usize_allocator_usize::__emplace_unique_usize_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn __Cr_insert_ElementsKind_ref_2b6bb(this: *mut Self, __v: *const ElementsKind) -> pair_7d21 {
        pair_7d21::new_d4ba(__tree_ElementsKind_2161::__emplace_unique_ElementsKind_ref(&raw mut (*this).__tree_, __v))
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const SegmentedTable_f810_Segment) -> pair_d2d9 {
        pair_d2d9::new_a0c2(__tree_Segment_c664::__emplace_unique_Segment_ref(&raw mut (*this).__tree_, __v))
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const SegmentedTable_63dc_Segment) -> pair_e76b {
        pair_e76b::new_8343(__tree_Segment_7d6c::__emplace_unique_Segment_ref(&raw mut (*this).__tree_, __v))
    }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __v: *const SegmentedTable_JSDispatchEntry_536870912_Segment,
    ) -> __Cr_pair_e2ed_ee2ed {
        __Cr_pair_e2ed_ee2ed::new_92dc(__tree_Segment_c8a3::__emplace_unique_Segment_ref(&raw mut (*this).__tree_, __v))
    }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const SegmentedTable_6649_Segment) -> pair_2f3f {
        pair_2f3f::new_0f0d(__tree_Segment_50b2::__emplace_unique_Segment_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Tagged_AccessorPair {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const Tagged_AccessorPair) -> pair_f626 {
        pair_f626::new_3d0f(__tree_16d0::__emplace_unique_Tagged_AccessorPair_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Impl_ptr_7e4c {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut CodeAssemblerVariable_Impl) -> pair_8e1a {
        pair_8e1a::new_55e5(__tree_Impl_ptr_1fa0::__emplace_unique_Impl_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const InstructionOperand) -> pair_e8d7 {
        pair_e8d7::new_a019(__tree_d3a8::__emplace_unique_InstructionOperand_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const JSInliningHeuristic_Candidate) -> pair_5b5a {
        pair_5b5a::new_2780(__tree_Candidate_5708::__emplace_unique_Candidate_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Node_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut Node) -> pair_68f4 {
        pair_68f4::new_e287(__tree_Node_ptr_7bf9::__emplace_unique_Node_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_Node_ptr_085b {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut Node) -> pair_68f4 {
        pair_68f4::new_e287(__tree_Node_ptr_f7d2::__emplace_unique_Node_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_RpoNumber_271b {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const RpoNumber) -> pair_2d16 {
        pair_2d16::new_72f8(__tree_RpoNumber_b1c7::__emplace_unique_RpoNumber_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_OpIndex_c1e0 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const OpIndex) -> pair_1444 {
        pair_1444::new_44c7(__tree_OpIndex_3013::__emplace_unique_OpIndex_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_9a49 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const StoreLoadInfo_StoreOp) -> pair_bfd9 {
        pair_bfd9::new_3505(__tree_c6c1::__emplace_unique_StoreLoadInfo_StoreOp_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_0747 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut InlinedAllocation) -> pair_87e5 {
        pair_87e5::new_2b7e(__tree_f9ff::__emplace_unique_InlinedAllocation_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn __Cr_insert_PropertyKey_ref_d104d(this: *mut Self, __v: *const PropertyKey) -> pair_cf8b {
        pair_cf8b::new_1e51(__tree_PropertyKey_fe47::__emplace_unique_PropertyKey_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn __Cr_insert_ValueNode_ptr_ref_bba91(this: *mut Self, __v: *const *mut ValueNode) -> pair_1435 {
        pair_1435::new_fe83(__tree_ValueNode_ptr_6a81::__emplace_unique_ValueNode_ptr_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn __Cr_insert_void_ptr_ref_716d2(this: *mut Self, __v: *const *mut rt::c_void) -> pair_ae6f {
        pair_ae6f::new_e891(__tree_void_ptr_60f7::__emplace_unique_void_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn insert___tree_const_iterator_6c4e(
        this: *mut Self,
        __p: __tree_const_iterator_6c4e,
        __v: *const *mut HeapObjectHeader,
    ) -> __tree_const_iterator_6c4e {
        __tree_const_iterator_6c4e::new(
            __tree_6cd1::__emplace_hint_unique_HeapObjectHeader_ptr_ref(&raw mut (*this).__tree_, __p, __v).first,
        )
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn __Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_cdf55(
        this: *mut Self,
        __p: __tree_const_iterator_AddressRegion_518b,
        __v: *const AddressRegion,
    ) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::new(
            __tree_AddressRegion_e6d1::__emplace_hint_unique_AddressRegion_ref(&raw mut (*this).__tree_, __p, __v)
                .first,
        )
    }
}

impl set_String16 {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __p: __tree_const_iterator_String16_d93e,
        __v: *const String16,
    ) -> __tree_const_iterator_String16_d93e {
        __tree_const_iterator_String16_d93e::new(
            __tree_String16_f71d::__emplace_hint_unique_String16_ref(&raw mut (*this).__tree_, __p, __v).first,
        )
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn insert_const_u16_ptr(this: *mut Self, __first: *const u16, __last: *const u16) {
        __tree_u16_less_u16_allocator_u16::__insert_range_unique_const_u16_ptr_const_u16_ptr(
            &raw mut (*this).__tree_,
            __first,
            __last,
        );
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_insert_const_string_ptr_string_ptr_string_ptr_783_85d29(
        this: *mut Self,
        __first: *const string,
        __last: *const string,
    ) {
        __tree_string_f36e::__insert_range_unique_const_string_ptr_eb1e(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_string_view {
    #[inline]
    pub unsafe fn insert_const_string_view_ptr(
        this: *mut Self,
        __first: *const string_view,
        __last: *const string_view,
    ) {
        __tree_string_view_1a31::__insert_range_unique_6427(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_3e82 {
    #[inline]
    pub unsafe fn insert_30ad(
        this: *mut Self,
        __first: __tree_const_iterator_9905,
        __last: __tree_const_iterator_9905,
    ) {
        __tree_40f9::__insert_range_unique_bcda(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn insert_const_ElementsKind_ptr(
        this: *mut Self,
        __first: *const ElementsKind,
        __last: *const ElementsKind,
    ) {
        __tree_ElementsKind_2161::__insert_range_unique_fe66(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn insert_69cd(
        this: *mut Self,
        __first: __tree_const_iterator_a023,
        __last: __tree_const_iterator_a023,
    ) {
        __tree_d3a8::__insert_range_unique_cb77(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn insert_const_BasicBlock_ptr_ptr(
        this: *mut Self,
        __first: *const *mut BasicBlock,
        __last: *const *mut BasicBlock,
    ) {
        __tree_BasicBlock_ptr_8317::__insert_range_unique_7a3d(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_0747 {
    #[inline]
    pub unsafe fn insert_0df5(
        this: *mut Self,
        __first: __tree_const_iterator_03b5,
        __last: __tree_const_iterator_03b5,
    ) {
        __tree_f9ff::__insert_range_unique_2465(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn insert_c084(
        this: *mut Self,
        __first: __tree_const_iterator_PropertyKey_d7fb,
        __last: __tree_const_iterator_PropertyKey_d7fb,
    ) {
        __tree_PropertyKey_fe47::__insert_range_unique_a88f(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn insert_17c7(
        this: *mut Self,
        __first: __tree_const_iterator_ValueNode_ptr_3da6,
        __last: __tree_const_iterator_ValueNode_ptr_3da6,
    ) {
        __tree_ValueNode_ptr_6a81::__insert_range_unique_72f4(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut u16) -> pair_4326 {
        pair_4326::new_2b92(__tree_u16_less_u16_allocator_u16::__emplace_unique_u16(&raw mut (*this).__tree_, __v))
    }
}

impl set_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut *const MemoryChunk) -> pair_b299 {
        pair_b299::new_9866(__tree_f569::__emplace_unique_const_MemoryChunk_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_e53c {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut *const SourceTextModuleDescriptor_AstModuleRequest) -> pair_79ba {
        pair_79ba::new_b1f3(__tree_3e43::__emplace_unique_const_AstModuleRequest_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut *mut HeapObjectHeader) -> pair_2176 {
        pair_2176::new_469e(__tree_6cd1::__emplace_unique_HeapObjectHeader_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut shared_ptr_NativeModule) -> pair_8043 {
        pair_8043::new_58b1(__tree_9f6d::__emplace_unique_shared_ptr_NativeModule(&raw mut (*this).__tree_, __v))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_2a76d(this: *mut Self, __v: *mut string) -> pair_3654 {
        pair_3654::new_3b76(__tree_string_f36e::__Cr___emplace_unique_string_string_ref_1076_f4709(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn __Cr_insert_u32_ref_6eb96(this: *mut Self, __v: *mut u32) -> pair_b217 {
        pair_b217::new_8724(__tree_u32_less_u32_ZoneAllocator_u32::__emplace_unique_u32(&raw mut (*this).__tree_, __v))
    }
}

impl set_ElementsKind {
    #[inline]
    pub unsafe fn __Cr_insert_ElementsKind_ref_be360(this: *mut Self, __v: *mut ElementsKind) -> pair_7d21 {
        pair_7d21::new_d4ba(__tree_ElementsKind_2161::__emplace_unique_ElementsKind(&raw mut (*this).__tree_, __v))
    }
}

impl set_bdbb {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut Handle_SourceTextModule) -> pair_2b2e {
        pair_2b2e::new_40f2(__tree_165f::__emplace_unique_Handle_SourceTextModule(&raw mut (*this).__tree_, __v))
    }
}

impl set_Variable_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut *mut Variable) -> pair_1826 {
        pair_1826::new_b16c(__tree_Variable_ptr_6773::__emplace_unique_Variable_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut RpoNumber) -> pair_2d16 {
        pair_2d16::new_72f8(__tree_RpoNumber_ec60::__emplace_unique_RpoNumber(&raw mut (*this).__tree_, __v))
    }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut *mut BasicBlock) -> pair_1dd4 {
        pair_1dd4::new_42e6(__tree_BasicBlock_ptr_8317::__emplace_unique_BasicBlock_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_PropertyKey_060a {
    #[inline]
    pub unsafe fn __Cr_insert_PropertyKey_ref_11115(this: *mut Self, __v: *mut PropertyKey) -> pair_cf8b {
        pair_cf8b::new_1e51(__tree_PropertyKey_fe47::__emplace_unique_PropertyKey(&raw mut (*this).__tree_, __v))
    }
}

impl set_ValueNode_ptr_02b1 {
    #[inline]
    pub unsafe fn __Cr_insert_ValueNode_ptr_ref_920a7(this: *mut Self, __v: *mut *mut ValueNode) -> pair_1435 {
        pair_1435::new_fe83(__tree_ValueNode_ptr_6a81::__emplace_unique_ValueNode_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn __Cr_insert___tree_const_iterator_AddressRegion_518b_Addres_f9d28(
        this: *mut Self,
        __p: __tree_const_iterator_AddressRegion_518b,
        __v: *mut AddressRegion,
    ) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::new(
            __tree_AddressRegion_e6d1::__emplace_hint_unique_AddressRegion(&raw mut (*this).__tree_, __p, __v).first,
        )
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn erase___tree_const_iterator_i32_50d3(
        this: *mut Self,
        __p: __tree_const_iterator_i32_50d3,
    ) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_allocator_i32::erase(&raw mut (*this).__tree_, __p))
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_AddressRegion_518b,
    ) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::new(__tree_AddressRegion_e6d1::erase(&raw mut (*this).__tree_, __p))
    }
}

impl set_Candidate_04dc {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_Candidate_7836,
    ) -> __tree_const_iterator_Candidate_7836 {
        __tree_const_iterator_Candidate_7836::new(__tree_Candidate_5708::erase(&raw mut (*this).__tree_, __p))
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const u16) -> usize {
        __tree_u16_less_u16_allocator_u16::__erase_unique_u16(&raw mut (*this).__tree_, __k)
    }
}

impl set_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const MemoryChunk) -> usize {
        __tree_f569::__erase_unique_const_MemoryChunk_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut HeapObjectHeader) -> usize {
        __tree_6cd1::__erase_unique_HeapObjectHeader_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const SegmentedTable_f810_Segment) -> usize {
        __tree_Segment_c664::__erase_unique_Segment(&raw mut (*this).__tree_, __k)
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const SegmentedTable_63dc_Segment) -> usize {
        __tree_Segment_7d6c::__erase_unique_Segment(&raw mut (*this).__tree_, __k)
    }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const SegmentedTable_JSDispatchEntry_536870912_Segment) -> usize {
        __tree_Segment_c8a3::__erase_unique_Segment(&raw mut (*this).__tree_, __k)
    }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const SegmentedTable_6649_Segment) -> usize {
        __tree_Segment_50b2::__erase_unique_Segment(&raw mut (*this).__tree_, __k)
    }
}

impl set_Impl_ptr_7e4c {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut CodeAssemblerVariable_Impl) -> usize {
        __tree_Impl_ptr_1fa0::__erase_unique_Impl_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const InstructionOperand) -> usize {
        __tree_d3a8::__erase_unique_InstructionOperand(&raw mut (*this).__tree_, __k)
    }
}

impl set_OpIndex_c1e0 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const OpIndex) -> usize {
        __tree_OpIndex_3013::__erase_unique_OpIndex(&raw mut (*this).__tree_, __k)
    }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut BasicBlock) -> usize {
        __tree_BasicBlock_ptr_8317::__erase_unique_BasicBlock_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __f: __tree_const_iterator_void_ptr_6bc2,
        __l: __tree_const_iterator_void_ptr_6bc2,
    ) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_const_iterator_void_ptr_6bc2::new(__tree_void_ptr_60f7::erase___tree_const_iterator_void_ptr_6bc2(
            &raw mut (*this).__tree_,
            __f,
            __l,
        ))
    }
}

impl set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_6cd1::clear(&raw mut (*this).__tree_); }
}

impl set_WeakCallbackItem_const_Struct {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_WeakCallbackItem_8269::clear(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_bc791 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_Segment_c664::clear(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_Segment_7d6c::clear(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_8024b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_Segment_c8a3::clear(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_918ac {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_Segment_50b2::clear(&raw mut (*this).__tree_); }
}

impl set_String16 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_String16_f71d::clear(&raw mut (*this).__tree_); }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_void_ptr_60f7::clear(&raw mut (*this).__tree_); }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn merge_less_Segment(this: *mut Self, __source: *mut Self) {
        rt::check!(op_eq_Segment_Segment(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"set:837: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __tree_Segment_7d6c::__node_handle_merge_unique_less_Segment(
            &raw mut (*this).__tree_,
            &raw mut (*__source).__tree_,
        );
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __s: *mut Self) {
        __tree_Segment_7d6c::swap(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> __Cr_allocator_Segment_030b8 {
        __tree_Segment_7d6c::__alloc(&raw const (*this).__tree_)
    }
}

impl set_u16 {
    // set operations:
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u16) -> __tree_const_iterator_u16_c121 {
        __tree_const_iterator_u16_c121::new(__tree_u16_less_u16_allocator_u16::find_u16(&raw mut (*this).__tree_, __k))
    }
}

impl set_const_Block_ptr_0a45 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const Block) -> __tree_const_iterator_const_Block_ptr_9e07 {
        __tree_const_iterator_const_Block_ptr_9e07::new(__tree_const_Block_ptr_46e2::find_const_Block_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new(__tree_i32_less_i32_allocator_i32::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(__tree_string_f36e::find_string(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_u32_less_u32_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __tree_const_iterator_u32_9018 {
        __tree_const_iterator_u32_9018::new(__tree_u32_less_u32_ZoneAllocator_u32::find_u32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __tree_const_iterator_usize_1501 {
        __tree_const_iterator_usize_1501::new(__tree_usize_less_usize_allocator_usize::find_usize(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_bdbb {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Handle_SourceTextModule) -> __tree_const_iterator_6317 {
        __tree_const_iterator_6317::new(__tree_165f::find_Handle_SourceTextModule(&raw mut (*this).__tree_, __k))
    }
}

impl __Cr_set_Segment_6c00f {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const SegmentedTable_63dc_Segment) -> __tree_const_iterator_Segment_007c {
        __tree_const_iterator_Segment_007c::new(__tree_Segment_7d6c::find_Segment(&raw mut (*this).__tree_, __k))
    }
}

impl set_Tagged_AccessorPair {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_AccessorPair) -> __tree_const_iterator_0a46 {
        __tree_const_iterator_0a46::new(__tree_16d0::find_Tagged_AccessorPair(&raw mut (*this).__tree_, __k))
    }
}

impl set_Variable_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Variable) -> __tree_const_iterator_Variable_ptr_38c8 {
        __tree_const_iterator_Variable_ptr_38c8::new(__tree_Variable_ptr_6773::find_Variable_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const InstructionOperand) -> __tree_const_iterator_a023 {
        __tree_const_iterator_a023::new(__tree_d3a8::find_InstructionOperand(&raw mut (*this).__tree_, __k))
    }
}

impl set_Node_ptr_085b {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Node) -> __tree_const_iterator_Node_ptr_cf3d {
        __tree_const_iterator_Node_ptr_cf3d::new(__tree_Node_ptr_f7d2::find_Node_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl set_BasicBlock_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut BasicBlock) -> __tree_const_iterator_BasicBlock_ptr_a5df {
        __tree_const_iterator_BasicBlock_ptr_a5df::new(__tree_BasicBlock_ptr_8317::find_BasicBlock_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_String16 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __tree_const_iterator_String16_d93e {
        __tree_const_iterator_String16_d93e::new(__tree_String16_f71d::find_String16(&raw mut (*this).__tree_, __k))
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const u16) -> __tree_const_iterator_u16_c121 {
        __tree_u16_less_u16_allocator_u16::find_u16_const(&raw const (*this).__tree_, __k)
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_cbb86(
        this: *const Self,
        __k: *const string,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::__Cr_find_string_string_ref_const_1267_61917(&raw const (*this).__tree_, __k)
    }
}

impl set_84e0 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const InstructionOperand) -> __tree_const_iterator_a023 {
        __tree_d3a8::find_InstructionOperand_const(&raw const (*this).__tree_, __k)
    }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const RpoNumber) -> __tree_const_iterator_RpoNumber_8633 {
        __tree_RpoNumber_ec60::find_RpoNumber(&raw const (*this).__tree_, __k)
    }
}

impl set_0747 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *mut InlinedAllocation) -> __tree_const_iterator_03b5 {
        __tree_f9ff::find_InlinedAllocation_ptr(&raw const (*this).__tree_, __k)
    }
}

impl set_string {
    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0(
        this: *mut Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_60cae(
            __tree_string_f36e::find_const_i8_ptr(&raw mut (*this).__tree_, __k),
        )
    }

    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0_const(
        this: *const Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::find_const_i8_ptr_const(&raw const (*this).__tree_, __k)
    }
}

impl set_u16 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const u16) -> usize {
        __tree_u16_less_u16_allocator_u16::__count_unique_u16(&raw const (*this).__tree_, __k)
    }
}

impl set_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const i32) -> usize {
        __tree_i32_less_i32_ZoneIntAllocator::__count_unique_i32(&raw const (*this).__tree_, __k)
    }
}

impl set_string {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const string) -> usize {
        __tree_string_f36e::__count_unique_string(&raw const (*this).__tree_, __k)
    }
}

impl set_string_view {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const string_view) -> usize {
        __tree_string_view_1a31::__count_unique_string_view(&raw const (*this).__tree_, __k)
    }
}

impl set_Builtin {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const Builtin) -> usize {
        __tree_Builtin_262a::__count_unique_Builtin(&raw const (*this).__tree_, __k)
    }
}

impl set_OpIndex_c1e0 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const OpIndex) -> usize {
        __tree_OpIndex_3013::__count_unique_OpIndex(&raw const (*this).__tree_, __k)
    }
}

impl set_RpoNumber {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const RpoNumber) -> bool {
        op_ne___tree_const_iterator_RpoNumber_8633_ref(Self::find(this, __k), Self::end(this))
    }
}

impl set_0747 {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const *mut InlinedAllocation) -> bool {
        op_ne___tree_const_iterator_03b5_ref(Self::find(this, __k), Self::end(this))
    }
}

impl set_AddressRegion_StartAddressLess {
    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const AddressRegion) -> __tree_const_iterator_AddressRegion_518b {
        __tree_const_iterator_AddressRegion_518b::new(__tree_AddressRegion_e6d1::__lower_bound_unique_AddressRegion(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_void_ptr {
    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const *mut rt::c_void) -> __tree_const_iterator_void_ptr_6bc2 {
        __tree_const_iterator_void_ptr_6bc2::new(__tree_void_ptr_60f7::__lower_bound_unique_void_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl set_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn upper_bound(this: *const Self, __k: *const *const MemoryChunk) -> __tree_const_iterator_5034 {
        __tree_f569::__upper_bound_unique_const_MemoryChunk_ptr(&raw const (*this).__tree_, __k)
    }
}

// specialized algorithms:
#[inline]
pub unsafe fn swap_Segment_92de(__x: *mut __Cr_set_Segment_6c00f, __y: *mut __Cr_set_Segment_6c00f) {
    __Cr_set_Segment_6c00f::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiset_LiveRange_ptr_9b38 {
    pub __tree_: __tree_LiveRange_ptr_48db,
}

impl multiset_LiveRange_ptr_9b38 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: LinearScanAllocator_UnhandledLiveRangeOrdering,
        __a: ZoneAllocator_LiveRange_ptr,
    ) {
        __tree_LiveRange_ptr_48db::ctor(&raw mut (*this).__tree_, __comp, __a);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_LiveRange_ptr_48db::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_LiveRange_ptr_e887 {
        __tree_const_iterator_LiveRange_ptr_e887::new(__tree_LiveRange_ptr_48db::begin(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_LiveRange_ptr_48db::size(&raw const (*this).__tree_) == 0 }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const *mut LiveRange) -> __tree_const_iterator_LiveRange_ptr_e887 {
        __tree_const_iterator_LiveRange_ptr_e887::new(__tree_LiveRange_ptr_48db::__emplace_multi_LiveRange_ptr_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn erase___tree_const_iterator_LiveRange_ptr_e887(
        this: *mut Self,
        __p: __tree_const_iterator_LiveRange_ptr_e887,
    ) -> __tree_const_iterator_LiveRange_ptr_e887 {
        __tree_const_iterator_LiveRange_ptr_e887::new(__tree_LiveRange_ptr_48db::erase(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        __tree_LiveRange_ptr_48db::__erase_multi_LiveRange_ptr(&raw mut (*this).__tree_, __k)
    }
}
