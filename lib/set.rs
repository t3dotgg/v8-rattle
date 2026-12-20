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

use crate::lib::__functional::operations::{__Cr_less_755af, __Cr_less_8c751, less_string_view};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_07227, __Cr___tree_16ad7, __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_AddressRegion_e6d1,
    __tree_Region_ptr_83a4, __tree_Region_ptr_aff2, __tree_const_iterator, __tree_const_iterator_Region_ptr_f53d,
    __tree_const_iterator_string_3d7e, __tree_f32_less_f32_allocator_f32, __tree_f64_less_f64_allocator_f64,
    __tree_i16_less_i16_allocator_i16, __tree_i32_less_i32_allocator_i32, __tree_i64_less_i64_allocator_i64,
    __tree_i8_less_i8_allocator_i8, __tree_isize_less_isize_allocator_isize, __tree_node_destructor,
    __tree_string_f36e, __tree_string_less_allocator_string, __tree_string_view_1a31,
    __tree_u16_less_u16_allocator_u16, __tree_u32_less_u32_allocator_u32, __tree_u64_less_u64_allocator_u64,
    __tree_u8_less_u8_allocator_u8, __tree_usize_less_usize_allocator_usize, __tree_void_ptr_60f7,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::base::region_allocator::{
    RegionAllocator_AddressEndOrder, RegionAllocator_Region, RegionAllocator_SizeAddressOrder,
};
#[cfg(feature = "shell")]
use crate::lib::__functional::operations::less_shared_ptr_Worker;
#[cfg(feature = "shell")]
use crate::lib::__memory::allocator::allocator_shared_ptr_Worker;
#[cfg(feature = "shell")]
use crate::lib::__tree::__tree_1433;
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "testing")]
use crate::lib::__tree::{__tree_518b, __tree_Expectation_Less_709c};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, Expectation_Less, UntypedFunctionMockerBase,
};
#[cfg(feature = "torque_base")]
use crate::lib::__functional::operations::less_pair_TorqueMacro_ptr_SourceId;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::allocator::allocator_pair_TorqueMacro_ptr_SourceId;
#[cfg(feature = "torque_base")]
use crate::lib::__tree::{
    __tree_CppInclude_ab2b, __tree_SourceId_020c, __tree_SourcePosition_9a22, __tree_a362, __tree_const_Item_ptr_9199,
    __tree_const_Type_ptr_5ef6,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::TorqueMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Item;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::CppInclude;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{Type, TypeLess};
#[cfg(feature = "unittests")]
use crate::lib::__tree::{
    __tree_3934, __tree_3cda, __tree_8dbe, __tree_BasePage_ptr_217d, __tree_Node_ptr_6ee6, __tree_NormalPage_ptr_d5d9,
    __tree_OpIndex_6ba4, __tree_RuneRange_8d85, __tree_Tagged_Smi_480b, __tree_bb43, __tree_e354,
    __tree_i32_less_i32_b11c, __tree_string_0721, __tree_usize_less_usize_b382,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_LengthThenLex;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::{
    __Cr_less_Segment_18351, __Cr_less_Segment_1d5d8, __Cr_less_Segment_8b330, __Cr_less_Segment_c03fa,
    less_Tagged_AccessorPair, less_shared_ptr_NativeModule,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    __Cr_allocator_Segment_030b8, __Cr_allocator_Segment_15938, __Cr_allocator_Segment_396e8,
    __Cr_allocator_Segment_87a5c, allocator_Tagged_AccessorPair, allocator_shared_ptr_NativeModule,
};
#[cfg(feature = "v8")]
use crate::lib::__tree::{
    __tree_165f, __tree_16d0, __tree_3e43, __tree_40f9, __tree_6cd1, __tree_9f6d, __tree_BasicBlock_ptr_8317,
    __tree_Candidate_5708, __tree_Impl_ptr_1fa0, __tree_LiveRange_ptr_48db, __tree_Node_ptr_7bf9, __tree_Node_ptr_f7d2,
    __tree_OpIndex_3013, __tree_PropertyKey_fe47, __tree_RpoNumber_b1c7, __tree_RpoNumber_ec60, __tree_Segment_50b2,
    __tree_Segment_7d6c, __tree_Segment_c664, __tree_Segment_c8a3, __tree_String16_f71d, __tree_ValueNode_ptr_6a81,
    __tree_Variable_ptr_6773, __tree_WeakCallbackItem_8269, __tree_c6c1, __tree_const_Block_ptr_46e2, __tree_d3a8,
    __tree_f569, __tree_f9ff, __tree_i32_less_i32_ZoneIntAllocator, __tree_u32_less_u32_ZoneAllocator_u32,
};
#[cfg(feature = "v8")]
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{
    SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_ModuleRequestComparer,
};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{LinearScanAllocator_UnhandledLiveRangeOrdering, LiveRange};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::OperandAsKeyLess;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::js_inlining_heuristic::{JSInliningHeuristic_Candidate, JSInliningHeuristic_CandidateCompare};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_BlockCmp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::StoreOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo};
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_Struct;
#[cfg(feature = "v8")]
use crate::src::heap::heap::StrongRootAllocator_usize;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{InlinedAllocation, PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModule_AsyncEvaluationOrdinalCompare};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Smi, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set<_Key, _Compare, _Allocator, T> {
    pub __tree_: T,
    pub _of: std::marker::PhantomData<(_Key, _Compare, _Allocator)>,
}

pub type set_u16 = set<u16, __Cr_less_755af<u16>, allocator<u16>, __tree_u16_less_u16_allocator_u16>;

#[cfg(feature = "unittests")]
pub type set_const_CopyAssignable_ptr =
    set<*const CopyAssignable, __Cr_less_755af<*const CopyAssignable>, allocator<*const CopyAssignable>, __tree_e354>;

#[cfg(feature = "v8")]
pub type set_const_MemoryChunk_ptr =
    set<*const MemoryChunk, __Cr_less_755af<*const MemoryChunk>, allocator<*const MemoryChunk>, __tree_f569>;

#[cfg(feature = "unittests")]
pub type set_const_MoveAssignable_ptr =
    set<*const MoveAssignable, __Cr_less_755af<*const MoveAssignable>, allocator<*const MoveAssignable>, __tree_bb43>;

#[cfg(feature = "unittests")]
pub type set_const_NotAssignable_ptr =
    set<*const NotAssignable, __Cr_less_755af<*const NotAssignable>, allocator<*const NotAssignable>, __tree_3cda>;

#[cfg(feature = "v8")]
pub type set_e53c = set<
    *const SourceTextModuleDescriptor_AstModuleRequest,
    SourceTextModuleDescriptor_ModuleRequestComparer,
    ZoneAllocator<*const SourceTextModuleDescriptor_AstModuleRequest>,
    __tree_3e43,
>;

#[cfg(feature = "v8")]
pub type set_const_Block_ptr_0a45 =
    set<*const Block, LoopFinder_BlockCmp, ZoneAllocator<*const Block>, __tree_const_Block_ptr_46e2>;

#[cfg(feature = "torque_base")]
pub type set_const_Item_ptr =
    set<*const Item, __Cr_less_755af<*const Item>, allocator<*const Item>, __tree_const_Item_ptr_9199>;

#[cfg(feature = "torque_base")]
pub type set_const_Type_ptr_TypeLess = set<*const Type, TypeLess, allocator<*const Type>, __tree_const_Type_ptr_5ef6>;

#[cfg(feature = "unittests")]
pub type set_BasePage_ptr =
    set<*mut BasePage, __Cr_less_755af<*mut BasePage>, allocator<*mut BasePage>, __tree_BasePage_ptr_217d>;

#[cfg(feature = "v8")]
pub type set_HeapObjectHeader_ptr =
    set<*mut HeapObjectHeader, __Cr_less_755af<*mut HeapObjectHeader>, allocator<*mut HeapObjectHeader>, __tree_6cd1>;

#[cfg(feature = "v8")]
pub type set_WeakCallbackItem_const_Struct = set<
    MarkingWorklists_WeakCallbackItem,
    OldToNewRememberedSet_Struct,
    allocator<MarkingWorklists_WeakCallbackItem>,
    __tree_WeakCallbackItem_8269,
>;

pub type set_f64 = set<f64, __Cr_less_755af<f64>, allocator<f64>, __tree_f64_less_f64_allocator_f64>;

pub type set_f32 = set<f32, __Cr_less_755af<f32>, allocator<f32>, __tree_f32_less_f32_allocator_f32>;

pub type set_i32 = set<i32, __Cr_less_755af<i32>, allocator<i32>, __tree_i32_less_i32_allocator_i32>;

#[cfg(feature = "unittests")]
pub type set_i32_less_i32_0a0e = set<i32, __Cr_less_755af<i32>, RecyclingZoneAllocator<i32>, __tree_i32_less_i32_b11c>;

#[cfg(feature = "v8")]
pub type set_i32_less_i32_ZoneIntAllocator =
    set<i32, __Cr_less_755af<i32>, ZoneAllocator<i32>, __tree_i32_less_i32_ZoneIntAllocator>;

pub type set_i64 = set<i64, __Cr_less_755af<i64>, allocator<i64>, __tree_i64_less_i64_allocator_i64>;

pub type set_isize = set<isize, __Cr_less_755af<isize>, allocator<isize>, __tree_isize_less_isize_allocator_isize>;

#[cfg(feature = "unittests")]
pub type RuneRangeSet = set<RuneRange, RuneRangeLess, allocator<RuneRange>, __tree_RuneRange_8d85>;

pub type set_i16 = set<i16, __Cr_less_755af<i16>, allocator<i16>, __tree_i16_less_i16_allocator_i16>;

pub type set_i8 = set<i8, __Cr_less_755af<i8>, allocator<i8>, __tree_i8_less_i8_allocator_i8>;

#[cfg(feature = "torque_base")]
pub type set_pair_TorqueMacro_ptr_SourceId = set<
    pair<*mut TorqueMacro, SourceId>,
    less_pair_TorqueMacro_ptr_SourceId,
    allocator_pair_TorqueMacro_ptr_SourceId,
    __tree_a362,
>;

#[cfg(feature = "shell")]
pub type set_shared_ptr_Worker =
    set<shared_ptr<Worker, *mut Worker>, less_shared_ptr_Worker, allocator_shared_ptr_Worker, __tree_1433>;

#[cfg(feature = "v8")]
pub type set_shared_ptr_NativeModule = set<
    shared_ptr<NativeModule, *mut NativeModule>,
    less_shared_ptr_NativeModule,
    allocator_shared_ptr_NativeModule,
    __tree_9f6d,
>;

#[cfg(feature = "unittests")]
pub type set_string_LengthThenLex = set<string, Prefilter_LengthThenLex, allocator<string>, __tree_string_0721>;

pub type set_string = set<string, __Cr_less_755af<string>, allocator<string>, __tree_string_f36e>;

impl rt::Destroy for set_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_string) { set_string::__Cr_dtor_c3e43(this) }
}

pub type set_string_less = set<string, __Cr_less_8c751, allocator<string>, __tree_string_less_allocator_string>;

pub type set_string_view =
    set<basic_string_view<i8, char_traits_i8>, less_string_view, allocator_string_view, __tree_string_view_1a31>;

#[cfg(feature = "v8")]
pub type set_3e82 = set<
    tuple_ValueNode_ptr_i32,
    __Cr_less_755af<tuple_ValueNode_ptr_i32>,
    ZoneAllocator<tuple_ValueNode_ptr_i32>,
    __tree_40f9,
>;

#[cfg(feature = "testing")]
pub type set_Expectation_Less =
    set<Expectation, Expectation_Less, allocator<Expectation>, __tree_Expectation_Less_709c>;

#[cfg(feature = "testing")]
pub type set_UntypedFunctionMockerBase_ptr = set<
    *mut UntypedFunctionMockerBase,
    __Cr_less_755af<*mut UntypedFunctionMockerBase>,
    allocator<*mut UntypedFunctionMockerBase>,
    __tree_518b,
>;

pub type set_u8 = set<u8, __Cr_less_755af<u8>, allocator<u8>, __tree_u8_less_u8_allocator_u8>;

pub type set_u32 = set<u32, __Cr_less_755af<u32>, allocator<u32>, __tree_u32_less_u32_allocator_u32>;

#[cfg(feature = "v8")]
pub type set_u32_less_u32_ZoneAllocator_u32 =
    set<u32, __Cr_less_755af<u32>, ZoneAllocator<u32>, __tree_u32_less_u32_ZoneAllocator_u32>;

pub type set_u64 = set<u64, __Cr_less_755af<u64>, allocator<u64>, __tree_u64_less_u64_allocator_u64>;

pub type set_usize = set<usize, __Cr_less_755af<usize>, allocator<usize>, __tree_usize_less_usize_allocator_usize>;

#[cfg(feature = "unittests")]
pub type set_usize_less_usize_85da =
    set<usize, __Cr_less_755af<usize>, StrongRootAllocator_usize, __tree_usize_less_usize_b382>;

pub type set_AddressRegion_StartAddressLess =
    set<AddressRegion, AddressRegion_StartAddressLess, allocator<AddressRegion>, __tree_AddressRegion_e6d1>;

pub type set_Region_ptr_AddressEndOrder = set<
    *mut RegionAllocator_Region,
    RegionAllocator_AddressEndOrder,
    allocator<*mut RegionAllocator_Region>,
    __tree_Region_ptr_aff2,
>;

pub type set_Region_ptr_SizeAddressOrder = set<
    *mut RegionAllocator_Region,
    RegionAllocator_SizeAddressOrder,
    allocator<*mut RegionAllocator_Region>,
    __tree_Region_ptr_83a4,
>;

#[cfg(feature = "v8")]
pub type set_bdbb = set<
    Handle<SourceTextModule>,
    SourceTextModule_AsyncEvaluationOrdinalCompare,
    ZoneAllocator<Handle<SourceTextModule>>,
    __tree_165f,
>;

#[cfg(feature = "unittests")]
pub type set_NormalPage_ptr =
    set<*mut NormalPage, __Cr_less_755af<*mut NormalPage>, allocator<*mut NormalPage>, __tree_NormalPage_ptr_d5d9>;

#[cfg(feature = "unittests")]
pub type set_3e78 = set<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>, __tree_3934>;

#[cfg(feature = "v8")]
pub type __Cr_set_Segment_bc791 = set<
    SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
    __Cr_less_Segment_1d5d8,
    __Cr_allocator_Segment_396e8,
    __tree_Segment_c664,
>;

#[cfg(feature = "v8")]
pub type __Cr_set_Segment_6c00f = set<
    SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    __Cr_less_Segment_8b330,
    __Cr_allocator_Segment_030b8,
    __tree_Segment_7d6c,
>;

#[cfg(feature = "v8")]
pub type __Cr_set_Segment_8024b = set<
    SegmentedTable_Segment<JSDispatchEntry, 536870912>,
    __Cr_less_Segment_c03fa,
    __Cr_allocator_Segment_87a5c,
    __tree_Segment_c8a3,
>;

#[cfg(feature = "v8")]
pub type __Cr_set_Segment_918ac = set<
    SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
    __Cr_less_Segment_18351,
    __Cr_allocator_Segment_15938,
    __tree_Segment_50b2,
>;

#[cfg(feature = "v8")]
pub type set_Tagged_AccessorPair = set<
    internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject>,
    less_Tagged_AccessorPair,
    allocator_Tagged_AccessorPair,
    __tree_16d0,
>;

#[cfg(feature = "unittests")]
pub type set_Tagged_Smi = set<Tagged_Smi, __Cr_less_755af<Tagged_Smi>, allocator<Tagged_Smi>, __tree_Tagged_Smi_480b>;

#[cfg(feature = "v8")]
pub type set_Variable_ptr =
    set<*mut Variable, __Cr_less_755af<*mut Variable>, allocator<*mut Variable>, __tree_Variable_ptr_6773>;

#[cfg(feature = "v8")]
pub type set_Impl_ptr_7e4c = set<
    *mut CodeAssemblerVariable_Impl,
    CodeAssemblerVariable_ImplComparator,
    ZoneAllocator<*mut CodeAssemblerVariable_Impl>,
    __tree_Impl_ptr_1fa0,
>;

#[cfg(feature = "unittests")]
pub type set_425b = set<InstructionOperand, CompareOperandModuloType, allocator<InstructionOperand>, __tree_8dbe>;

#[cfg(feature = "v8")]
pub type set_84e0 = set<InstructionOperand, OperandAsKeyLess, ZoneAllocator<InstructionOperand>, __tree_d3a8>;

#[cfg(feature = "v8")]
pub type set_Candidate_04dc = set<
    JSInliningHeuristic_Candidate,
    JSInliningHeuristic_CandidateCompare,
    ZoneAllocator<JSInliningHeuristic_Candidate>,
    __tree_Candidate_5708,
>;

#[cfg(feature = "v8")]
pub type __Cr_set_Node_ptr_b0570 =
    set<*mut Node, __Cr_less_755af<*mut Node>, allocator<*mut Node>, __tree_Node_ptr_7bf9>;

#[cfg(feature = "v8")]
pub type set_Node_ptr_085b = set<*mut Node, __Cr_less_755af<*mut Node>, ZoneAllocator<*mut Node>, __tree_Node_ptr_f7d2>;

#[cfg(feature = "v8")]
pub type set_RpoNumber = set<RpoNumber, __Cr_less_755af<RpoNumber>, allocator<RpoNumber>, __tree_RpoNumber_ec60>;

#[cfg(feature = "v8")]
pub type set_RpoNumber_271b =
    set<RpoNumber, __Cr_less_755af<RpoNumber>, ZoneAllocator<RpoNumber>, __tree_RpoNumber_b1c7>;

#[cfg(feature = "unittests")]
pub type set_OpIndex = set<OpIndex, __Cr_less_755af<OpIndex>, allocator<OpIndex>, __tree_OpIndex_6ba4>;

#[cfg(feature = "v8")]
pub type set_OpIndex_c1e0 = set<OpIndex, __Cr_less_755af<OpIndex>, ZoneAllocator<OpIndex>, __tree_OpIndex_3013>;

#[cfg(feature = "v8")]
pub type set_9a49 = set<StoreLoadInfo<StoreOp>, StoreInfoCompare, ZoneAllocator<StoreLoadInfo<StoreOp>>, __tree_c6c1>;

#[cfg(feature = "v8")]
pub type set_BasicBlock_ptr =
    set<*mut BasicBlock, __Cr_less_755af<*mut BasicBlock>, allocator<*mut BasicBlock>, __tree_BasicBlock_ptr_8317>;

#[cfg(feature = "v8")]
pub type set_0747 = set<
    *mut InlinedAllocation,
    __Cr_less_755af<*mut InlinedAllocation>,
    ZoneAllocator<*mut InlinedAllocation>,
    __tree_f9ff,
>;

#[cfg(feature = "v8")]
pub type set_PropertyKey_060a =
    set<PropertyKey, __Cr_less_755af<PropertyKey>, ZoneAllocator<PropertyKey>, __tree_PropertyKey_fe47>;

#[cfg(feature = "v8")]
pub type set_ValueNode_ptr_02b1 =
    set<*mut ValueNode, __Cr_less_755af<*mut ValueNode>, ZoneAllocator<*mut ValueNode>, __tree_ValueNode_ptr_6a81>;

#[cfg(feature = "unittests")]
pub type __Cr_set_Node_ptr_85d80 = set<
    *mut crate::src::regexp::regexp_nodes::Node,
    __Cr_less_755af<*mut crate::src::regexp::regexp_nodes::Node>,
    allocator<*mut crate::src::regexp::regexp_nodes::Node>,
    __tree_Node_ptr_6ee6,
>;

#[cfg(feature = "torque_base")]
pub type set_CppInclude = set<CppInclude, __Cr_less_755af<CppInclude>, allocator<CppInclude>, __tree_CppInclude_ab2b>;

#[cfg(feature = "torque_base")]
pub type set_SourceId = set<SourceId, __Cr_less_755af<SourceId>, allocator<SourceId>, __tree_SourceId_020c>;

#[cfg(feature = "torque_base")]
pub type set_SourcePosition =
    set<SourcePosition, __Cr_less_755af<SourcePosition>, allocator<SourcePosition>, __tree_SourcePosition_9a22>;

#[cfg(feature = "v8")]
pub type set_String16 = set<String16, __Cr_less_755af<String16>, allocator<String16>, __tree_String16_f71d>;

pub type set_void_ptr =
    set<*mut rt::c_void, __Cr_less_755af<*mut rt::c_void>, allocator<*mut rt::c_void>, __tree_void_ptr_60f7>;

impl<_Key: Copy, _Compare: Copy>
    set<_Key, _Compare, allocator<_Key>, __Cr___tree_16ad7<_Key, _Compare, allocator<_Key>>>
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_ctor_T_fc3e7(
            &raw mut (*this).__tree_,
            rt::zeroed::<_Compare>(),
        );
    }

    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, __s: *mut Self) {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_ctor_T_6d7f5(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_92975(this: *mut Self) {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_dtor_d0fa1(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_573f9(this: *mut Self) {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_dtor_13655(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_335df(this: *mut Self) {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_dtor_f52cd(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_begin_23251<T: Copy>(this: *mut Self) -> __tree_const_iterator<_Key, *mut T> {
        __tree_const_iterator::<_Key, *mut T>::__Cr_new_T_f762f(
            __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::begin::<T>(&raw mut (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn __Cr_begin_const_c3da7<T: Copy>(this: *const Self) -> __tree_const_iterator<_Key, *mut T> {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::begin_const::<T>(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn __Cr_end_f4c17<T: Copy>(this: *mut Self) -> __tree_const_iterator<_Key, *mut T> {
        __tree_const_iterator::<_Key, *mut T>::__Cr_new_T_f762f(
            __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::end::<T>(&raw mut (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn __Cr_end_const_3a711<T: Copy>(this: *const Self) -> __tree_const_iterator<_Key, *mut T> {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::end_const::<T>(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_bcfa1(this: *const Self) -> bool {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::size(&raw const (*this).__tree_) == 0
    }

    #[inline]
    pub unsafe fn __Cr_size_const_35003(this: *const Self) -> usize {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::size(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_56d1d<T: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut T>,
    ) -> __tree_const_iterator<_Key, *mut T> {
        __tree_const_iterator::<_Key, *mut T>::__Cr_new_T_f762f(
            __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_erase_T_fe707::<T>(
                &raw mut (*this).__tree_,
                __p,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_097b9(this: *mut Self) {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_clear_48415(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_clear_28c37(this: *mut Self) {
        __Cr___tree_16ad7::<_Key, _Compare, allocator<_Key>>::__Cr_clear_73883(&raw mut (*this).__tree_);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy, T: Copy>
    set<_Key, _Compare, ZoneAllocator<_Key>, __Cr___tree_07227<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>>
{
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_f3749(this: *mut Self, __comp: _Compare, __a: ZoneAllocator<_Key>) {
        __Cr___tree_07227::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<T>>::ctor_T_T(
            &raw mut (*this).__tree_,
            __comp,
            __a,
        );
    }
}

impl<T: Copy>
    set<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_e1afd(this: *mut Self, __il: initializer_list<*mut T>, __comp: __Cr_less_755af<*mut T>)
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*mut T, *mut T>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
            __Cr___tree_node_c55ed<*mut T, *mut T>,
        >: rt::Destroy,
    {
        __Cr___tree_16ad7::<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>::__Cr_ctor_T_fc3e7(
            &raw mut (*this).__tree_,
            __comp,
        );
        Self::__Cr_insert_T_T_783_29397(this, __il.begin(), __il.end());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_986d1(
        this: *mut Self,
        __v: *const *mut T,
    ) -> pair<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*mut T, *mut T>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
            __Cr___tree_node_c55ed<*mut T, *mut T>,
        >: rt::Destroy,
    {
        pair::<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>::__Cr_new_T_185_989d9(
            __Cr___tree_16ad7::<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>::__Cr___emplace_unique_T_1076_b4b1b(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_783_29397(this: *mut Self, __first: *const *mut T, __last: *const *mut T)
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*mut T, *mut T>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
            __Cr___tree_node_c55ed<*mut T, *mut T>,
        >: rt::Destroy,
    {
        __Cr___tree_16ad7::<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>::__insert_range_unique(
            &raw mut (*this).__tree_,
            __first,
            __last,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_c100b(
        this: *mut Self,
        __v: *mut *mut T,
    ) -> pair<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*mut T, *mut T>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
            __Cr___tree_node_c55ed<*mut T, *mut T>,
        >: rt::Destroy,
    {
        pair::<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>::__Cr_new_T_185_989d9(
            __Cr___tree_16ad7::<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>::__Cr___emplace_unique_T_1076_6d19f(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_10817(this: *mut Self, __k: *const *mut T) -> usize {
        __Cr___tree_16ad7::<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>::__Cr___erase_unique_T_2222_1ed91(
            &raw mut (*this).__tree_,
            __k,
        )
    }

    /// set operations:
    #[inline]
    pub unsafe fn __Cr_find_T_1d1a9(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>> {
        __tree_const_iterator::<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>::__Cr_new_T_f762f(
            __Cr___tree_16ad7::<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>::__Cr_find_T_1259_d183d(
                &raw mut (*this).__tree_,
                __k,
            ),
        )
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut T) -> usize {
        __Cr___tree_16ad7::<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>::__count_unique(
            &raw const (*this).__tree_,
            __k,
        )
    }
}

impl<_Key: Copy>
    set<_Key, __Cr_less_755af<_Key>, allocator<_Key>, __Cr___tree_16ad7<_Key, __Cr_less_755af<_Key>, allocator<_Key>>>
{
    #[inline]
    pub unsafe fn __Cr_op_assign_T_15021(this: *mut Self, __s: *mut Self) -> *mut Self {
        __Cr___tree_16ad7::<_Key, __Cr_less_755af<_Key>, allocator<_Key>>::__Cr_op_assign_T_b4cdf(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e3105(this: *mut Self) {
        __Cr___tree_16ad7::<_Key, __Cr_less_755af<_Key>, allocator<_Key>>::__Cr_dtor_a2117(&raw mut (*this).__tree_);
    }
}

impl<_Compare: Copy> set<string, _Compare, allocator<string>, __Cr___tree_16ad7<string, _Compare, allocator<string>>> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_027f1(this: *mut Self, __s: *mut Self) -> *mut Self {
        __Cr___tree_16ad7::<string, _Compare, allocator<string>>::__Cr_op_assign_T_64923(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f64a5(this: *mut Self) {
        __Cr___tree_16ad7::<string, _Compare, allocator<string>>::__Cr_dtor_ebee7(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn find_string_ref(this: *mut Self, __k: *const string) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new_T_f762f(
            __Cr___tree_16ad7::<string, _Compare, allocator<string>>::__Cr_find_string_ref_1259_ef441(
                &raw mut (*this).__tree_,
                __k,
            ),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Compare: Copy>
    set<
        _Key,
        _Compare,
        ZoneAllocator<_Key>,
        __Cr___tree_07227<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__Cr___tree_node_c55ed<_Key, _Key>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_b76b3(this: *mut Self) {
        __Cr___tree_07227::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__Cr___tree_node_c55ed<_Key, _Key>>>::__Cr_dtor_e0539(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_begin_const_02dad(
        this: *const Self,
    ) -> __tree_const_iterator<_Key, *mut __Cr___tree_node_c55ed<_Key, _Key>> {
        __Cr___tree_07227::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__Cr___tree_node_c55ed<_Key, _Key>>>::begin_const(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn __Cr_end_const_c1a97(
        this: *const Self,
    ) -> __tree_const_iterator<_Key, *mut __Cr___tree_node_c55ed<_Key, _Key>> {
        __Cr___tree_07227::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__Cr___tree_node_c55ed<_Key, _Key>>>::end_const(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn __Cr_cbegin_const_20719(
        this: *const Self,
    ) -> __tree_const_iterator<_Key, *mut __Cr___tree_node_c55ed<_Key, _Key>> {
        Self::__Cr_begin_const_02dad(this)
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_455a9(this: *const Self) -> bool {
        __Cr___tree_07227::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__Cr___tree_node_c55ed<_Key, _Key>>>::size(&raw const (*this).__tree_) == 0
    }

    #[inline]
    pub unsafe fn __Cr_size_const_bb77d(this: *const Self) -> usize {
        __Cr___tree_07227::<_Key, _Compare, ZoneAllocator<_Key>, ZoneAllocator<__Cr___tree_node_c55ed<_Key, _Key>>>::size(&raw const (*this).__tree_)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy>
    set<
        _Key,
        __Cr_less_755af<_Key>,
        ZoneAllocator<_Key>,
        __Cr___tree_07227<
            _Key,
            __Cr_less_755af<_Key>,
            ZoneAllocator<_Key>,
            ZoneAllocator<__Cr___tree_node_51565<_Key, _Key>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_8fd71(this: *mut Self) {
        __Cr___tree_07227::<
            _Key,
            __Cr_less_755af<_Key>,
            ZoneAllocator<_Key>,
            ZoneAllocator<__Cr___tree_node_51565<_Key, _Key>>,
        >::__Cr_dtor_db405(&raw mut (*this).__tree_);
    }
}

impl<T: Copy>
    set<
        shared_ptr<T, *mut T>,
        __Cr_less_755af<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        __Cr___tree_16ad7<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_c13f5(this: *mut Self) {
        __Cr___tree_16ad7::<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >::__Cr_dtor_5eed5(&raw mut (*this).__tree_);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_b7615(
        this: *mut Self,
        __v: *mut shared_ptr<T, *mut T>,
    ) -> pair<
        __tree_const_iterator<
            shared_ptr<T, *mut T>,
            *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>>,
            __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
        >: rt::Destroy,
    {
        pair::<
            __tree_const_iterator<
                shared_ptr<T, *mut T>,
                *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
            >,
            bool,
        >::__Cr_new_T_185_989d9(__Cr___tree_16ad7::<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >::__Cr___emplace_unique_T_1076_7ecb9(&raw mut (*this).__tree_, __v))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_dtor_c3e43(this: *mut Self) { __tree_string_f36e::__Cr_dtor_4c8de(&raw mut (*this).__tree_); }
}

impl<_Key: Copy, _Compare: Copy, _Allocator: Copy, T: Copy>
    set<_Key, _Compare, _Allocator, __Cr___tree_07227<_Key, _Compare, _Allocator, T>>
{
    #[inline]
    pub unsafe fn __Cr_begin_7a6e7<U: Copy>(this: *mut Self) -> __tree_const_iterator<_Key, *mut U> {
        __tree_const_iterator::<_Key, *mut U>::__Cr_new_T_f762f(
            __Cr___tree_07227::<_Key, _Compare, _Allocator, T>::begin::<U>(&raw mut (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn __Cr_end_fab3b<U: Copy>(this: *mut Self) -> __tree_const_iterator<_Key, *mut U> {
        __tree_const_iterator::<_Key, *mut U>::__Cr_new_T_f762f(
            __Cr___tree_07227::<_Key, _Compare, _Allocator, T>::end::<U>(&raw mut (*this).__tree_),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    set<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >
{
    #[inline]
    pub unsafe fn rbegin(
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >,
    > {
        reverse_iterator::<
            __tree_const_iterator<
                SegmentedTable_Segment<T, N>,
                *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
            >,
        >::new(Self::__Cr_end_f4c17::<
            __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >(this))
    }

    #[inline]
    pub unsafe fn rend(
        this: *mut Self,
    ) -> reverse_iterator<
        __tree_const_iterator<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >,
    > {
        reverse_iterator::<
            __tree_const_iterator<
                SegmentedTable_Segment<T, N>,
                *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
            >,
        >::new(Self::__Cr_begin_23251::<
            __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >(this))
    }

    #[inline]
    pub unsafe fn insert_Segment_ref(
        this: *mut Self,
        __v: *const SegmentedTable_Segment<T, N>,
    ) -> pair<
        __tree_const_iterator<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
            __tree_node_destructor<
                allocator<__Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>>,
            >,
            __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >: rt::Destroy,
    {
        pair::<
            __tree_const_iterator<
                SegmentedTable_Segment<T, N>,
                *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
            >,
            bool,
        >::__Cr_new_T_185_989d9(__Cr___tree_16ad7::<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >::__emplace_unique_Segment_ref(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn erase_Segment_ref(this: *mut Self, __k: *const SegmentedTable_Segment<T, N>) -> usize {
        __Cr___tree_16ad7::<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >::__erase_unique_Segment_ref(&raw mut (*this).__tree_, __k)
    }
}

impl<T: Copy>
    set<
        *const T,
        __Cr_less_755af<*const T>,
        allocator<*const T>,
        __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_insert_T_710c3(
        this: *mut Self,
        __v: *const *const T,
    ) -> pair<__tree_const_iterator<*const T, *mut __Cr___tree_node_c55ed<*const T, *const T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*const T, *const T>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*const T, *const T>>>,
            __Cr___tree_node_c55ed<*const T, *const T>,
        >: rt::Destroy,
    {
        pair::<__tree_const_iterator<*const T, *mut __Cr___tree_node_c55ed<*const T, *const T>>, bool>::__Cr_new_T_185_989d9(__Cr___tree_16ad7::<*const T, __Cr_less_755af<*const T>, allocator<*const T>>::__Cr___emplace_unique_T_1076_004dd(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_49d91(this: *mut Self, __k: *const *const T) -> usize {
        __Cr___tree_16ad7::<*const T, __Cr_less_755af<*const T>, allocator<*const T>>::__Cr___erase_unique_T_2222_10c4f(
            &raw mut (*this).__tree_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_T_88119(
        this: *mut Self,
        __k: *const *const T,
    ) -> __tree_const_iterator<*const T, *mut __Cr___tree_node_c55ed<*const T, *const T>> {
        __tree_const_iterator::<*const T, *mut __Cr___tree_node_c55ed<*const T, *const T>>::__Cr_new_T_f762f(
            __Cr___tree_16ad7::<*const T, __Cr_less_755af<*const T>, allocator<*const T>>::__Cr_find_T_1259_7b101(
                &raw mut (*this).__tree_,
                __k,
            ),
        )
    }
}

impl set_Region_ptr_AddressEndOrder {
    #[inline]
    pub unsafe fn __Cr_insert_Region_ptr_ref_66372(
        this: *mut Self,
        __v: *const *mut RegionAllocator_Region,
    ) -> pair<__tree_const_iterator_Region_ptr_f53d, bool> {
        pair::<__tree_const_iterator_Region_ptr_f53d, bool>::__Cr_new_T_185_989d9(
            __tree_Region_ptr_aff2::__Cr___emplace_unique_Region_ptr_ref_Region_ptr_ref_1076_3ee80(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn upper_bound(
        this: *mut Self,
        __k: *const *mut RegionAllocator_Region,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::__Cr_new_T_f762f(
            __tree_Region_ptr_aff2::__upper_bound_unique_Region_ptr(&raw mut (*this).__tree_, __k),
        )
    }
}

impl set_Region_ptr_SizeAddressOrder {
    #[inline]
    pub unsafe fn __Cr_insert_Region_ptr_ref_e100e(
        this: *mut Self,
        __v: *const *mut RegionAllocator_Region,
    ) -> pair<__tree_const_iterator_Region_ptr_f53d, bool> {
        pair::<__tree_const_iterator_Region_ptr_f53d, bool>::__Cr_new_T_185_989d9(
            __tree_Region_ptr_83a4::__Cr___emplace_unique_Region_ptr_ref_Region_ptr_ref_1076_920fe(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn find_Region_ptr_ref(
        this: *mut Self,
        __k: *const *mut RegionAllocator_Region,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::__Cr_new_T_f762f(__tree_Region_ptr_83a4::find_Region_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound_Region_ptr_ref(
        this: *mut Self,
        __k: *const *mut RegionAllocator_Region,
    ) -> __tree_const_iterator_Region_ptr_f53d {
        __tree_const_iterator_Region_ptr_f53d::__Cr_new_T_f762f(
            __tree_Region_ptr_83a4::__lower_bound_unique_Region_ptr(&raw mut (*this).__tree_, __k),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    set<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_insert_T_15317(
        this: *mut Self,
        __v: *const *mut T,
    ) -> pair<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*mut T, *mut T>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
            __Cr___tree_node_c55ed<*mut T, *mut T>,
        >: rt::Destroy,
    {
        pair::<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>::__Cr_new_T_185_989d9(
            __Cr___tree_07227::<
                *mut T,
                __Cr_less_755af<*mut T>,
                ZoneAllocator<*mut T>,
                ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
            >::__Cr___emplace_unique_T_1076_9fa91(&raw mut (*this).__tree_, __v),
        )
    }

    #[inline]
    pub unsafe fn __Cr_insert_T_T_783_3ed4f(
        this: *mut Self,
        __first: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
        __last: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    ) where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*mut T, *mut T>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
            __Cr___tree_node_c55ed<*mut T, *mut T>,
        >: rt::Destroy,
    {
        __Cr___tree_07227::<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >::__insert_range_unique(&raw mut (*this).__tree_, __first, __last);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiset<_Key, _Compare, _Allocator, T> {
    pub __tree_: T,
    pub _of: std::marker::PhantomData<(_Key, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type multiset_LiveRange_ptr_9b38 = multiset<
    *mut LiveRange,
    LinearScanAllocator_UnhandledLiveRangeOrdering,
    ZoneAllocator<*mut LiveRange>,
    __tree_LiveRange_ptr_48db,
>;

#[cfg(feature = "unittests")]
pub type multiset_Node_ptr =
    multiset<*mut Node, __Cr_less_755af<*mut Node>, allocator<*mut Node>, __tree_Node_ptr_7bf9>;
