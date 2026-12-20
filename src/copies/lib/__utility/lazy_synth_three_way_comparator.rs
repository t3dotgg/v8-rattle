//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::include::v8_isolate::Isolate;
use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::__memory::shared_ptr::shared_ptr_NativeModule;
use crate::lib::__utility::default_three_way_comparator::{
    __default_three_way_comparator_i8_array_string, __default_three_way_comparator_string_string,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_i8_array_string,
    __lazy_synth_three_way_comparator_less_string_string_string,
};
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{
    SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_AstRawStringComparer,
    SourceTextModuleDescriptor_ModuleRequestComparer,
};
use crate::src::ast::variables::Variable;
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::base::vector::Vector_const_u32;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::label::Label;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::move_optimizer::MoveKey;
use crate::src::compiler::backend::register_allocator::{
    DelayedInsertionMapCompare, LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    LinearScanAllocator_UnhandledLiveRangeOrdering, LiveRange, TopLevelLiveRange,
};
use crate::src::compiler::backend::register_allocator_verifier::OperandAsKeyLess;
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::js_inlining_heuristic::{JSInliningHeuristic_Candidate, JSInliningHeuristic_CandidateCompare};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_BlockCmp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo_StoreOp};
use crate::src::copies::lib::__functional::operations::{
    less_Builtin, less_Key, less_OpIndex, less_const_MemoryChunk_ptr, less_const_u8_ptr, less_string_view, less_u16,
    less_u32, less_usize, less_void_ptr, less_void_ptr_ptr,
};
use crate::src::copies::lib::__utility::default_three_way_comparator::{
    __default_three_way_comparator_363a, __default_three_way_comparator_5aae, __default_three_way_comparator_7439,
    __default_three_way_comparator_7e1f, __default_three_way_comparator_b5e0,
    __default_three_way_comparator_const_i8_ptr_string, __default_three_way_comparator_const_string_const_string,
    __default_three_way_comparator_f64_f64, __default_three_way_comparator_i32_i32,
    __default_three_way_comparator_isize_isize, __default_three_way_comparator_pair_isize_isize_1b46,
    __default_three_way_comparator_pair_usize_usize_c0c0, __default_three_way_comparator_string_view_const_string,
    __default_three_way_comparator_string_view_string_view, __default_three_way_comparator_u16_u16,
    __default_three_way_comparator_u32_u32, __default_three_way_comparator_u8_u8,
    __default_three_way_comparator_usize_usize,
};
use crate::src::copies::lib::__utility::pair::{
    pair_Node_ptr_usize, pair_ParallelMove_ptr_ab7a, pair_i32_String16, pair_isize_isize,
};
use crate::src::copies::lib::tuple::{tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32};
use crate::src::handles::handles::{DirectHandle_SourceTextModule, Handle_SourceTextModule};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_Struct;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_ir::{InlinedAllocation, PropertyKey, ValueNode};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::source_text_module::SourceTextModule_AsyncEvaluationOrdinalCompare;
use crate::src::objects::tagged::{Tagged_AccessorPair, Tagged_Smi};
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess};
use crate::src::regexp::regexp_parser::{
    ParserImpl_u16_0_CaptureNameLess, ParserImpl_u16_1_CaptureNameLess, ParserImpl_u8_0_CaptureNameLess,
    ParserImpl_u8_1_CaptureNameLess,
};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_Segment, SegmentedTable_6649_Segment, SegmentedTable_JSDispatchEntry_536870912_Segment,
    SegmentedTable_f810_Segment,
};
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;
use crate::src::zone::zone::{Zone, ZoneObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_676a {
    pub __comp_: *const LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    pub __lhs_: *const *mut TopLevelLiveRange,
    pub __rhs_: *const *mut TopLevelLiveRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_const_Struct_8dc3 {
    pub __comp_: *const OldToNewRememberedSet_Struct,
    pub __lhs_: *const MarkingWorklists_WeakCallbackItem,
    pub __rhs_: *const MarkingWorklists_WeakCallbackItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_d5bd {
    pub __comp_: *const less_const_u8_ptr,
    pub __lhs_: *const *const u8,
    pub __rhs_: *const *const u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_16d7 {
    pub __comp_: *const less_const_MemoryChunk_ptr,
    pub __lhs_: *const *const MemoryChunk,
    pub __rhs_: *const *const MemoryChunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_7659 {
    pub __comp_: *const less_void_ptr_ptr,
    pub __lhs_: *const *mut *const rt::c_void,
    pub __rhs_: *const *mut *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Builtin_Builtin_Builtin {
    pub __comp_: *const less_Builtin,
    pub __lhs_: *const Builtin,
    pub __rhs_: *const Builtin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_OpIndex_OpIndex_OpIndex {
    pub __comp_: *const less_OpIndex,
    pub __lhs_: *const OpIndex,
    pub __rhs_: *const OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Key_Key_Key {
    pub __comp_: *const less_Key,
    pub __lhs_: *const NativeModuleCache_Key,
    pub __rhs_: *const NativeModuleCache_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_void_ptr_void_ptr_void_ptr {
    pub __comp_: *const less_void_ptr,
    pub __lhs_: *const *mut rt::c_void,
    pub __rhs_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_const_u8_ptr_const_u8_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *const u8,
    pub __rhs_: *const *const u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_adac {
    pub __comp_: *const less,
    pub __lhs_: *const *const AstRawString,
    pub __rhs_: *const *const AstRawString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_3f41 {
    pub __comp_: *const less,
    pub __lhs_: *const *const MemoryChunk,
    pub __rhs_: *const *const MemoryChunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut *const rt::c_void,
    pub __rhs_: *const *mut *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_02a7 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut HeapObjectHeader,
    pub __rhs_: *const *mut HeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut Isolate,
    pub __rhs_: *const *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Builtin_Builtin {
    pub __comp_: *const less,
    pub __lhs_: *const Builtin,
    pub __rhs_: *const Builtin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_ElementsKind_ElementsKind {
    pub __comp_: *const less,
    pub __lhs_: *const ElementsKind,
    pub __rhs_: *const ElementsKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut crate::src::execution::isolate::Isolate,
    pub __rhs_: *const *mut crate::src::execution::isolate::Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Label_ptr_Label_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut Label,
    pub __rhs_: *const *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_RootIndex_RootIndex {
    pub __comp_: *const less,
    pub __lhs_: *const RootIndex,
    pub __rhs_: *const RootIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Segment_Segment_4fca0 {
    pub __comp_: *const less,
    pub __lhs_: *const SegmentedTable_f810_Segment,
    pub __rhs_: *const SegmentedTable_f810_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Segment_Segment_01c91 {
    pub __comp_: *const less,
    pub __lhs_: *const SegmentedTable_63dc_Segment,
    pub __rhs_: *const SegmentedTable_63dc_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Segment_Segment_b0258 {
    pub __comp_: *const less,
    pub __lhs_: *const SegmentedTable_JSDispatchEntry_536870912_Segment,
    pub __rhs_: *const SegmentedTable_JSDispatchEntry_536870912_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Segment_Segment_e7dbf {
    pub __comp_: *const less,
    pub __lhs_: *const SegmentedTable_6649_Segment,
    pub __rhs_: *const SegmentedTable_6649_Segment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_e85a {
    pub __comp_: *const less,
    pub __lhs_: *const Tagged_AccessorPair,
    pub __rhs_: *const Tagged_AccessorPair,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Tagged_Smi_Tagged_Smi {
    pub __comp_: *const less,
    pub __lhs_: *const Tagged_Smi,
    pub __rhs_: *const Tagged_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Variable_ptr_Variable_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut Variable,
    pub __rhs_: *const *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Zone_ptr_Zone_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut Zone,
    pub __rhs_: *const *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_4674 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut ZoneObject,
    pub __rhs_: *const *mut ZoneObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_MoveKey_MoveKey {
    pub __comp_: *const less,
    pub __lhs_: *const MoveKey,
    pub __rhs_: *const MoveKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_f95a {
    pub __comp_: *const less,
    pub __lhs_: *const *mut BasicBlock,
    pub __rhs_: *const *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_HeapObjectRef_HeapObjectRef {
    pub __comp_: *const less,
    pub __lhs_: *const HeapObjectRef,
    pub __rhs_: *const HeapObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_1c47 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut InstructionOperand,
    pub __rhs_: *const *mut InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_MapRef_MapRef {
    pub __comp_: *const less,
    pub __lhs_: *const MapRef,
    pub __rhs_: *const MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Node_ptr_Node_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut Node,
    pub __rhs_: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_RpoNumber_RpoNumber {
    pub __comp_: *const less,
    pub __lhs_: *const RpoNumber,
    pub __rhs_: *const RpoNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_ebbc {
    pub __comp_: *const less,
    pub __lhs_: *const *mut TopLevelLiveRange,
    pub __rhs_: *const *mut TopLevelLiveRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Variable_Variable {
    pub __comp_: *const less,
    pub __lhs_: *const crate::src::compiler::escape_analysis::Variable,
    pub __rhs_: *const crate::src::compiler::escape_analysis::Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_OpIndex_OpIndex {
    pub __comp_: *const less,
    pub __lhs_: *const OpIndex,
    pub __rhs_: *const OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_8575 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    pub __rhs_: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_ae01 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut InlinedAllocation,
    pub __rhs_: *const *mut InlinedAllocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_PropertyKey_PropertyKey {
    pub __comp_: *const less,
    pub __lhs_: *const PropertyKey,
    pub __rhs_: *const PropertyKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut ValueNode,
    pub __rhs_: *const *mut ValueNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Key_Key {
    pub __comp_: *const less,
    pub __lhs_: *const NativeModuleCache_Key,
    pub __rhs_: *const NativeModuleCache_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_String16_String16 {
    pub __comp_: *const less,
    pub __lhs_: *const String16,
    pub __rhs_: *const String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_void_ptr_void_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut rt::c_void,
    pub __rhs_: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_StartAddressLess_99ea {
    pub __comp_: *const AddressRegion_StartAddressLess,
    pub __lhs_: *const AddressRegion,
    pub __rhs_: *const AddressRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_e0fe {
    pub __comp_: *const ImportAttributesKeyComparer,
    pub __lhs_: *const *const AstRawString,
    pub __rhs_: *const *const AstRawString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_515e {
    pub __comp_: *const SourceTextModule_AsyncEvaluationOrdinalCompare,
    pub __lhs_: *const Handle_SourceTextModule,
    pub __rhs_: *const Handle_SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_0f8b {
    pub __comp_: *const SourceTextModuleDescriptor_AstRawStringComparer,
    pub __lhs_: *const *const AstRawString,
    pub __rhs_: *const *const AstRawString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_2ccb {
    pub __comp_: *const SourceTextModuleDescriptor_ModuleRequestComparer,
    pub __lhs_: *const *const SourceTextModuleDescriptor_AstModuleRequest,
    pub __rhs_: *const *const SourceTextModuleDescriptor_AstModuleRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr {
    pub __comp_: *const CodeAssemblerVariable_ImplComparator,
    pub __lhs_: *const *mut CodeAssemblerVariable_Impl,
    pub __rhs_: *const *mut CodeAssemblerVariable_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_8fee {
    pub __comp_: *const DelayedInsertionMapCompare,
    pub __lhs_: *const pair_ParallelMove_ptr_ab7a,
    pub __rhs_: *const pair_ParallelMove_ptr_ab7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_CandidateCompare_32af {
    pub __comp_: *const JSInliningHeuristic_CandidateCompare,
    pub __lhs_: *const JSInliningHeuristic_Candidate,
    pub __rhs_: *const JSInliningHeuristic_Candidate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_ce86 {
    pub __comp_: *const LinearScanAllocator_UnhandledLiveRangeOrdering,
    pub __lhs_: *const *mut LiveRange,
    pub __rhs_: *const *mut LiveRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_OperandAsKeyLess_b843 {
    pub __comp_: *const OperandAsKeyLess,
    pub __lhs_: *const InstructionOperand,
    pub __rhs_: *const InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_BlockCmp_df62 {
    pub __comp_: *const LoopFinder_BlockCmp,
    pub __lhs_: *const *const Block,
    pub __rhs_: *const *const Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_StoreInfoCompare_604e {
    pub __comp_: *const StoreInfoCompare,
    pub __lhs_: *const StoreLoadInfo_StoreOp,
    pub __rhs_: *const StoreLoadInfo_StoreOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_CaptureNameLess_b747 {
    pub __comp_: *const ParserImpl_u8_0_CaptureNameLess,
    pub __lhs_: *const *mut Capture,
    pub __rhs_: *const *mut Capture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_CaptureNameLess_2381 {
    pub __comp_: *const ParserImpl_u8_1_CaptureNameLess,
    pub __lhs_: *const *mut Capture,
    pub __rhs_: *const *mut Capture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_CaptureNameLess_f774 {
    pub __comp_: *const ParserImpl_u16_0_CaptureNameLess,
    pub __lhs_: *const *mut Capture,
    pub __rhs_: *const *mut Capture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_CaptureNameLess_b279 {
    pub __comp_: *const ParserImpl_u16_1_CaptureNameLess,
    pub __lhs_: *const *mut Capture,
    pub __rhs_: *const *mut Capture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_0b56 {
    pub __comp_: *const CharacterClassStringLess,
    pub __lhs_: *const Vector_const_u32,
    pub __rhs_: *const Vector_const_u32,
}

impl __lazy_compare_result_676a {
    #[inline]
    pub unsafe fn new(
        __comp: *const LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const *mut TopLevelLiveRange,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_const_Struct_8dc3 {
    #[inline]
    pub unsafe fn new(
        __comp: *const OldToNewRememberedSet_Struct,
        __lhs: *const MarkingWorklists_WeakCallbackItem,
        __rhs: *const MarkingWorklists_WeakCallbackItem,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_d5bd {
    #[inline]
    pub unsafe fn new(__comp: *const less_const_u8_ptr, __lhs: *const *const u8, __rhs: *const *const u8) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_16d7 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less_const_MemoryChunk_ptr,
        __lhs: *const *const MemoryChunk,
        __rhs: *const *const MemoryChunk,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_7659 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less_void_ptr_ptr,
        __lhs: *const *mut *const rt::c_void,
        __rhs: *const *mut *const rt::c_void,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Builtin_Builtin_Builtin {
    #[inline]
    pub unsafe fn new(__comp: *const less_Builtin, __lhs: *const Builtin, __rhs: *const Builtin) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_OpIndex_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn new(__comp: *const less_OpIndex, __lhs: *const OpIndex, __rhs: *const OpIndex) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Key_Key_Key {
    #[inline]
    pub unsafe fn new(
        __comp: *const less_Key,
        __lhs: *const NativeModuleCache_Key,
        __rhs: *const NativeModuleCache_Key,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(
        __comp: *const less_void_ptr,
        __lhs: *const *mut rt::c_void,
        __rhs: *const *mut rt::c_void,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_const_u8_ptr_const_u8_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *const u8, __rhs: *const *const u8) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_adac {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *const AstRawString,
        __rhs: *const *const AstRawString,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_3f41 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *const MemoryChunk, __rhs: *const *const MemoryChunk) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut *const rt::c_void,
        __rhs: *const *mut *const rt::c_void,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_02a7 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut HeapObjectHeader,
        __rhs: *const *mut HeapObjectHeader,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut Isolate, __rhs: *const *mut Isolate) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Builtin_Builtin {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const Builtin, __rhs: *const Builtin) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_ElementsKind_ElementsKind {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const ElementsKind, __rhs: *const ElementsKind) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut crate::src::execution::isolate::Isolate,
        __rhs: *const *mut crate::src::execution::isolate::Isolate,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Label_ptr_Label_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut Label, __rhs: *const *mut Label) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_RootIndex_RootIndex {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const RootIndex, __rhs: *const RootIndex) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_4fca0 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const SegmentedTable_f810_Segment,
        __rhs: *const SegmentedTable_f810_Segment,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_01c91 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const SegmentedTable_63dc_Segment,
        __rhs: *const SegmentedTable_63dc_Segment,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_b0258 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const SegmentedTable_JSDispatchEntry_536870912_Segment,
        __rhs: *const SegmentedTable_JSDispatchEntry_536870912_Segment,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_e7dbf {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const SegmentedTable_6649_Segment,
        __rhs: *const SegmentedTable_6649_Segment,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_e85a {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const Tagged_AccessorPair,
        __rhs: *const Tagged_AccessorPair,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Tagged_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const Tagged_Smi, __rhs: *const Tagged_Smi) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut Variable, __rhs: *const *mut Variable) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Zone_ptr_Zone_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut Zone, __rhs: *const *mut Zone) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_4674 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut ZoneObject, __rhs: *const *mut ZoneObject) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_MoveKey_MoveKey {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const MoveKey, __rhs: *const MoveKey) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_f95a {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut BasicBlock, __rhs: *const *mut BasicBlock) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_HeapObjectRef_HeapObjectRef {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const HeapObjectRef, __rhs: *const HeapObjectRef) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_1c47 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut InstructionOperand,
        __rhs: *const *mut InstructionOperand,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_MapRef_MapRef {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const MapRef, __rhs: *const MapRef) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut Node, __rhs: *const *mut Node) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_RpoNumber_RpoNumber {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const RpoNumber, __rhs: *const RpoNumber) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_ebbc {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const *mut TopLevelLiveRange,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Variable_Variable {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const crate::src::compiler::escape_analysis::Variable,
        __rhs: *const crate::src::compiler::escape_analysis::Variable,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const OpIndex, __rhs: *const OpIndex) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_8575 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
        __rhs: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_ae01 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut InlinedAllocation,
        __rhs: *const *mut InlinedAllocation,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_PropertyKey_PropertyKey {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const PropertyKey, __rhs: *const PropertyKey) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut ValueNode, __rhs: *const *mut ValueNode) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Key_Key {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const NativeModuleCache_Key,
        __rhs: *const NativeModuleCache_Key,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_String16_String16 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const String16, __rhs: *const String16) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut rt::c_void, __rhs: *const *mut rt::c_void) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_StartAddressLess_99ea {
    #[inline]
    pub unsafe fn new(
        __comp: *const AddressRegion_StartAddressLess,
        __lhs: *const AddressRegion,
        __rhs: *const AddressRegion,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_e0fe {
    #[inline]
    pub unsafe fn new(
        __comp: *const ImportAttributesKeyComparer,
        __lhs: *const *const AstRawString,
        __rhs: *const *const AstRawString,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_515e {
    #[inline]
    pub unsafe fn new(
        __comp: *const SourceTextModule_AsyncEvaluationOrdinalCompare,
        __lhs: *const Handle_SourceTextModule,
        __rhs: *const Handle_SourceTextModule,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_0f8b {
    #[inline]
    pub unsafe fn new(
        __comp: *const SourceTextModuleDescriptor_AstRawStringComparer,
        __lhs: *const *const AstRawString,
        __rhs: *const *const AstRawString,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_2ccb {
    #[inline]
    pub unsafe fn new(
        __comp: *const SourceTextModuleDescriptor_ModuleRequestComparer,
        __lhs: *const *const SourceTextModuleDescriptor_AstModuleRequest,
        __rhs: *const *const SourceTextModuleDescriptor_AstModuleRequest,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr {
    #[inline]
    pub unsafe fn new(
        __comp: *const CodeAssemblerVariable_ImplComparator,
        __lhs: *const *mut CodeAssemblerVariable_Impl,
        __rhs: *const *mut CodeAssemblerVariable_Impl,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_8fee {
    #[inline]
    pub unsafe fn new(
        __comp: *const DelayedInsertionMapCompare,
        __lhs: *const pair_ParallelMove_ptr_ab7a,
        __rhs: *const pair_ParallelMove_ptr_ab7a,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_CandidateCompare_32af {
    #[inline]
    pub unsafe fn new(
        __comp: *const JSInliningHeuristic_CandidateCompare,
        __lhs: *const JSInliningHeuristic_Candidate,
        __rhs: *const JSInliningHeuristic_Candidate,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_ce86 {
    #[inline]
    pub unsafe fn new(
        __comp: *const LinearScanAllocator_UnhandledLiveRangeOrdering,
        __lhs: *const *mut LiveRange,
        __rhs: *const *mut LiveRange,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_OperandAsKeyLess_b843 {
    #[inline]
    pub unsafe fn new(
        __comp: *const OperandAsKeyLess,
        __lhs: *const InstructionOperand,
        __rhs: *const InstructionOperand,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_BlockCmp_df62 {
    #[inline]
    pub unsafe fn new(
        __comp: *const LoopFinder_BlockCmp,
        __lhs: *const *const Block,
        __rhs: *const *const Block,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_StoreInfoCompare_604e {
    #[inline]
    pub unsafe fn new(
        __comp: *const StoreInfoCompare,
        __lhs: *const StoreLoadInfo_StoreOp,
        __rhs: *const StoreLoadInfo_StoreOp,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_CaptureNameLess_b747 {
    #[inline]
    pub unsafe fn new(
        __comp: *const ParserImpl_u8_0_CaptureNameLess,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_CaptureNameLess_2381 {
    #[inline]
    pub unsafe fn new(
        __comp: *const ParserImpl_u8_1_CaptureNameLess,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_CaptureNameLess_f774 {
    #[inline]
    pub unsafe fn new(
        __comp: *const ParserImpl_u16_0_CaptureNameLess,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_CaptureNameLess_b279 {
    #[inline]
    pub unsafe fn new(
        __comp: *const ParserImpl_u16_1_CaptureNameLess,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_0b56 {
    #[inline]
    pub unsafe fn new(
        __comp: *const CharacterClassStringLess,
        __lhs: *const Vector_const_u32,
        __rhs: *const Vector_const_u32,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_676a {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_const_Struct_8dc3 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_d5bd {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_16d7 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_7659 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Builtin_Builtin_Builtin {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_OpIndex_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Key_Key_Key {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_const_u8_ptr_const_u8_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_u8_ptr_ref_u8_ptr_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_adac {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_bf3e(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_3f41 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_9e8d(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_void_ptr_ptr_ref_94d8(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_02a7 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e8e4(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_const_374_b859f(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_Builtin_Builtin {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Builtin_ref_Builtin_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_ElementsKind_ElementsKind {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_ElementsKind_ref_0da9(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_const_374_1eeb8(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_Label_ptr_Label_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Label_ptr_ref_Label_ptr_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_RootIndex_RootIndex {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_RootIndex_ref_RootIndex_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_4fca0 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_c6435(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_01c91 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_7dd15(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_b0258 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_3704c(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_e7dbf {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_33059(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_e85a {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_6e4e(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Tagged_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Tagged_Smi_ref_Tagged_Smi_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Variable_ptr_ref_1049(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Zone_ptr_Zone_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Zone_ptr_ref_Zone_ptr_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_4674 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_ef70(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_MoveKey_MoveKey {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_MoveKey_ref_MoveKey_ref((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_f95a {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_47f6(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_HeapObjectRef_HeapObjectRef {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_d934(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_1c47 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_565a(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_MapRef_MapRef {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_MapRef_ref_MapRef_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_const_374_d77fb(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_RpoNumber_RpoNumber {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_RpoNumber_ref_RpoNumber_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_ebbc {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_7792(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Variable_Variable {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Variable_ref_Variable_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_OpIndex_ref_OpIndex_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_8575 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e25a(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_ae01 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_35f8(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_PropertyKey_PropertyKey {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_PropertyKey_ref_PropertyKey_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_a4c4(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Key_Key {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_f9a5d((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_String16_String16 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_String16_ref_String16_ref((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_void_ptr_ref_void_ptr_ref_void_ptr_ref_void_ptr_ref_const_374_2f3dc(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __lazy_compare_result_StartAddressLess_99ea {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_e0fe {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = ImportAttributesKeyComparer::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_515e {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(
            DirectHandle_SourceTextModule::new_SourceTextModule(*(*this).__lhs_),
            DirectHandle_SourceTextModule::new_SourceTextModule(*(*this).__rhs_),
        );
        result
    }
}

impl __lazy_compare_result_0f8b {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_AstRawStringComparer::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_2ccb {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_ModuleRequestComparer::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = CodeAssemblerVariable_ImplComparator::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_8fee {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_CandidateCompare_32af {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = JSInliningHeuristic_CandidateCompare::call((*this).__comp_, (*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_ce86 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_OperandAsKeyLess_b843 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_BlockCmp_df62 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_StoreInfoCompare_604e {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_b747 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_2381 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_f774 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_b279 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_0b56 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_676a {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_const_Struct_8dc3 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_d5bd {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_16d7 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_7659 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Builtin_Builtin_Builtin {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_OpIndex_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Key_Key_Key {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_const_u8_ptr_const_u8_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_u8_ptr_ref_u8_ptr_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_adac {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_bf3e(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_3f41 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_9e8d(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_void_ptr_ptr_ref_94d8(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_02a7 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e8e4(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_const_374_b859f(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_Builtin_Builtin {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Builtin_ref_Builtin_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_ElementsKind_ElementsKind {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_ElementsKind_ref_0da9(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_const_374_1eeb8(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_Label_ptr_Label_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Label_ptr_ref_Label_ptr_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_RootIndex_RootIndex {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_RootIndex_ref_RootIndex_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_4fca0 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_c6435(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_01c91 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_7dd15(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_b0258 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_3704c(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __Cr___lazy_compare_result_less_Segment_Segment_e7dbf {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_33059(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_e85a {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_6e4e(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Tagged_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Tagged_Smi_ref_Tagged_Smi_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Variable_ptr_ref_1049(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Zone_ptr_Zone_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Zone_ptr_ref_Zone_ptr_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_4674 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_ef70(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_MoveKey_MoveKey {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_MoveKey_ref_MoveKey_ref((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_f95a {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_47f6(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_HeapObjectRef_HeapObjectRef {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_d934(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_1c47 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_565a(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_MapRef_MapRef {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_MapRef_ref_MapRef_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_const_374_d77fb(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_RpoNumber_RpoNumber {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_RpoNumber_ref_RpoNumber_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_ebbc {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_7792(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Variable_Variable {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_Variable_ref_Variable_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_OpIndex_ref_OpIndex_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_8575 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e25a(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_ae01 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_35f8(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_PropertyKey_PropertyKey {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_PropertyKey_ref_PropertyKey_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_a4c4(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Key_Key {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_f9a5d((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_String16_String16 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_String16_ref_String16_ref((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_void_ptr_ref_void_ptr_ref_void_ptr_ref_void_ptr_ref_const_374_2f3dc(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __lazy_compare_result_StartAddressLess_99ea {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_e0fe {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = ImportAttributesKeyComparer::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_515e {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(
            DirectHandle_SourceTextModule::new_SourceTextModule(*(*this).__rhs_),
            DirectHandle_SourceTextModule::new_SourceTextModule(*(*this).__lhs_),
        );
        result
    }
}

impl __lazy_compare_result_0f8b {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_AstRawStringComparer::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_2ccb {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_ModuleRequestComparer::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = CodeAssemblerVariable_ImplComparator::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_8fee {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_CandidateCompare_32af {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = JSInliningHeuristic_CandidateCompare::call((*this).__comp_, (*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_ce86 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_OperandAsKeyLess_b843 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_BlockCmp_df62 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_StoreInfoCompare_604e {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_b747 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_2381 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_f774 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_CaptureNameLess_b279 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_0b56 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7c0f {
    pub __comp_: *const LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_const_Struct_8e73 {
    pub __comp_: *const OldToNewRememberedSet_Struct,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_afde {
    pub __comp_: *const less_const_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9d4a {
    pub __comp_: *const less_const_MemoryChunk_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_875e {
    pub __comp_: *const less_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Builtin_Builtin_Builtin {
    pub __comp_: *const less_Builtin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex {
    pub __comp_: *const less_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Key_Key_Key {
    pub __comp_: *const less_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_void_ptr_void_ptr_void_ptr {
    pub __comp_: *const less_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_9755 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_cb4c {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_void_ptr_ptr_void_ptr_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_3047 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Builtin_Builtin {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_ElementsKind_ElementsKind {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_4fe99 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Label_ptr_Label_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_RootIndex_RootIndex {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_c497f {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_b1e3e {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_cac42 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_66ae2 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_3206 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Variable_ptr_Variable_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Zone_ptr_Zone_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_7421 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_MoveKey_MoveKey {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_c4b8 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_9b63 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_MapRef_MapRef {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_d65b {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Variable_Variable {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_OpIndex_OpIndex {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_0af2 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_ff97 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_PropertyKey_PropertyKey {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Key_Key {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_String16_String16 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_void_ptr_void_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_StartAddressLess_7625 {
    pub __comp_: *const AddressRegion_StartAddressLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6810 {
    pub __comp_: *const ImportAttributesKeyComparer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5f01 {
    pub __comp_: *const SourceTextModule_AsyncEvaluationOrdinalCompare,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7c33 {
    pub __comp_: *const SourceTextModuleDescriptor_AstRawStringComparer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c9a7 {
    pub __comp_: *const SourceTextModuleDescriptor_ModuleRequestComparer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr {
    pub __comp_: *const CodeAssemblerVariable_ImplComparator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cf86 {
    pub __comp_: *const DelayedInsertionMapCompare,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_CandidateCompare_0efa {
    pub __comp_: *const JSInliningHeuristic_CandidateCompare,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3459 {
    pub __comp_: *const LinearScanAllocator_UnhandledLiveRangeOrdering,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9 {
    pub __comp_: *const OperandAsKeyLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_BlockCmp_3763 {
    pub __comp_: *const LoopFinder_BlockCmp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_StoreInfoCompare_dfb1 {
    pub __comp_: *const StoreInfoCompare,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_CaptureNameLess_21b2 {
    pub __comp_: *const ParserImpl_u8_0_CaptureNameLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_CaptureNameLess_3c6d {
    pub __comp_: *const ParserImpl_u8_1_CaptureNameLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_CaptureNameLess_23a6 {
    pub __comp_: *const ParserImpl_u16_0_CaptureNameLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_CaptureNameLess_a668 {
    pub __comp_: *const ParserImpl_u16_1_CaptureNameLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e8ae {
    pub __comp_: *const CharacterClassStringLess,
}

impl __lazy_synth_three_way_comparator_7c0f {
    #[inline]
    pub unsafe fn new(
        __comp: *const LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    ) -> Self {
        Self { __comp_: __comp }
    }
}

impl __lazy_synth_three_way_comparator_const_Struct_8e73 {
    #[inline]
    pub unsafe fn new(__comp: *const OldToNewRememberedSet_Struct) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_afde {
    #[inline]
    pub unsafe fn new(__comp: *const less_const_u8_ptr) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_9d4a {
    #[inline]
    pub unsafe fn new(__comp: *const less_const_MemoryChunk_ptr) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_875e {
    #[inline]
    pub unsafe fn new(__comp: *const less_void_ptr_ptr) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Builtin_Builtin_Builtin {
    #[inline]
    pub unsafe fn new(__comp: *const less_Builtin) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn new(__comp: *const less_OpIndex) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Key_Key_Key {
    #[inline]
    pub unsafe fn new(__comp: *const less_Key) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less_void_ptr) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_9755 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_cb4c {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_void_ptr_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_3047 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Builtin_Builtin {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_ElementsKind_ElementsKind {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_4fe99 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Label_ptr_Label_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_RootIndex_RootIndex {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_c497f {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_b1e3e {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_cac42 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_66ae2 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_3206 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Zone_ptr_Zone_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_7421 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_MoveKey_MoveKey {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_c4b8 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_9b63 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_MapRef_MapRef {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_d65b {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Variable_Variable {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_0af2 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_ff97 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_PropertyKey_PropertyKey {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Key_Key {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_String16_String16 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_StartAddressLess_7625 {
    #[inline]
    pub unsafe fn new(__comp: *const AddressRegion_StartAddressLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_6810 {
    #[inline]
    pub unsafe fn new(__comp: *const ImportAttributesKeyComparer) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_5f01 {
    #[inline]
    pub unsafe fn new(__comp: *const SourceTextModule_AsyncEvaluationOrdinalCompare) -> Self {
        Self { __comp_: __comp }
    }
}

impl __lazy_synth_three_way_comparator_7c33 {
    #[inline]
    pub unsafe fn new(__comp: *const SourceTextModuleDescriptor_AstRawStringComparer) -> Self {
        Self { __comp_: __comp }
    }
}

impl __lazy_synth_three_way_comparator_c9a7 {
    #[inline]
    pub unsafe fn new(__comp: *const SourceTextModuleDescriptor_ModuleRequestComparer) -> Self {
        Self { __comp_: __comp }
    }
}

impl __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const CodeAssemblerVariable_ImplComparator) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_cf86 {
    #[inline]
    pub unsafe fn new(__comp: *const DelayedInsertionMapCompare) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_CandidateCompare_0efa {
    #[inline]
    pub unsafe fn new(__comp: *const JSInliningHeuristic_CandidateCompare) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_3459 {
    #[inline]
    pub unsafe fn new(__comp: *const LinearScanAllocator_UnhandledLiveRangeOrdering) -> Self {
        Self { __comp_: __comp }
    }
}

impl __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9 {
    #[inline]
    pub unsafe fn new(__comp: *const OperandAsKeyLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_BlockCmp_3763 {
    #[inline]
    pub unsafe fn new(__comp: *const LoopFinder_BlockCmp) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_StoreInfoCompare_dfb1 {
    #[inline]
    pub unsafe fn new(__comp: *const StoreInfoCompare) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_21b2 {
    #[inline]
    pub unsafe fn new(__comp: *const ParserImpl_u8_0_CaptureNameLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_3c6d {
    #[inline]
    pub unsafe fn new(__comp: *const ParserImpl_u8_1_CaptureNameLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_23a6 {
    #[inline]
    pub unsafe fn new(__comp: *const ParserImpl_u16_0_CaptureNameLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_a668 {
    #[inline]
    pub unsafe fn new(__comp: *const ParserImpl_u16_1_CaptureNameLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_e8ae {
    #[inline]
    pub unsafe fn new(__comp: *const CharacterClassStringLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_7c0f {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const *mut TopLevelLiveRange,
    ) -> __lazy_compare_result_676a {
        __lazy_compare_result_676a::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_const_Struct_8e73 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MarkingWorklists_WeakCallbackItem,
        __rhs: *const MarkingWorklists_WeakCallbackItem,
    ) -> __lazy_compare_result_const_Struct_8dc3 {
        __lazy_compare_result_const_Struct_8dc3::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_afde {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const u8,
        __rhs: *const *const u8,
    ) -> __lazy_compare_result_d5bd {
        __lazy_compare_result_d5bd::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_9d4a {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const MemoryChunk,
        __rhs: *const *const MemoryChunk,
    ) -> __lazy_compare_result_16d7 {
        __lazy_compare_result_16d7::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_875e {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut *const rt::c_void,
        __rhs: *const *mut *const rt::c_void,
    ) -> __lazy_compare_result_7659 {
        __lazy_compare_result_7659::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Builtin_Builtin_Builtin {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Builtin,
        __rhs: *const Builtin,
    ) -> __lazy_compare_result_less_Builtin_Builtin_Builtin {
        __lazy_compare_result_less_Builtin_Builtin_Builtin::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const OpIndex,
        __rhs: *const OpIndex,
    ) -> __lazy_compare_result_less_OpIndex_OpIndex_OpIndex {
        __lazy_compare_result_less_OpIndex_OpIndex_OpIndex::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Key_Key_Key {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const NativeModuleCache_Key,
        __rhs: *const NativeModuleCache_Key,
    ) -> __lazy_compare_result_less_Key_Key_Key {
        __lazy_compare_result_less_Key_Key_Key::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut rt::c_void,
        __rhs: *const *mut rt::c_void,
    ) -> __lazy_compare_result_less_void_ptr_void_ptr_void_ptr {
        __lazy_compare_result_less_void_ptr_void_ptr_void_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const u8,
        __rhs: *const *const u8,
    ) -> __lazy_compare_result_less_const_u8_ptr_const_u8_ptr {
        __lazy_compare_result_less_const_u8_ptr_const_u8_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_9755 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const AstRawString,
        __rhs: *const *const AstRawString,
    ) -> __lazy_compare_result_less_adac {
        __lazy_compare_result_less_adac::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_cb4c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const MemoryChunk,
        __rhs: *const *const MemoryChunk,
    ) -> __lazy_compare_result_less_3f41 {
        __lazy_compare_result_less_3f41::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_void_ptr_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut *const rt::c_void,
        __rhs: *const *mut *const rt::c_void,
    ) -> __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr {
        __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_3047 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut HeapObjectHeader,
        __rhs: *const *mut HeapObjectHeader,
    ) -> __lazy_compare_result_less_02a7 {
        __lazy_compare_result_less_02a7::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Isolate,
        __rhs: *const *mut Isolate,
    ) -> __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
        __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Builtin_Builtin {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Builtin,
        __rhs: *const Builtin,
    ) -> __lazy_compare_result_less_Builtin_Builtin {
        __lazy_compare_result_less_Builtin_Builtin::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_ElementsKind_ElementsKind {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const ElementsKind,
        __rhs: *const ElementsKind,
    ) -> __lazy_compare_result_less_ElementsKind_ElementsKind {
        __lazy_compare_result_less_ElementsKind_ElementsKind::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_4fe99 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut crate::src::execution::isolate::Isolate,
        __rhs: *const *mut crate::src::execution::isolate::Isolate,
    ) -> __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884 {
        __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Label_ptr_Label_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Label,
        __rhs: *const *mut Label,
    ) -> __lazy_compare_result_less_Label_ptr_Label_ptr {
        __lazy_compare_result_less_Label_ptr_Label_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_RootIndex_RootIndex {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const RootIndex,
        __rhs: *const RootIndex,
    ) -> __lazy_compare_result_less_RootIndex_RootIndex {
        __lazy_compare_result_less_RootIndex_RootIndex::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_c497f {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SegmentedTable_f810_Segment,
        __rhs: *const SegmentedTable_f810_Segment,
    ) -> __Cr___lazy_compare_result_less_Segment_Segment_4fca0 {
        __Cr___lazy_compare_result_less_Segment_Segment_4fca0::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_b1e3e {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SegmentedTable_63dc_Segment,
        __rhs: *const SegmentedTable_63dc_Segment,
    ) -> __Cr___lazy_compare_result_less_Segment_Segment_01c91 {
        __Cr___lazy_compare_result_less_Segment_Segment_01c91::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_cac42 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SegmentedTable_JSDispatchEntry_536870912_Segment,
        __rhs: *const SegmentedTable_JSDispatchEntry_536870912_Segment,
    ) -> __Cr___lazy_compare_result_less_Segment_Segment_b0258 {
        __Cr___lazy_compare_result_less_Segment_Segment_b0258::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Segment_Segment_66ae2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const SegmentedTable_6649_Segment,
        __rhs: *const SegmentedTable_6649_Segment,
    ) -> __Cr___lazy_compare_result_less_Segment_Segment_e7dbf {
        __Cr___lazy_compare_result_less_Segment_Segment_e7dbf::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_3206 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Tagged_AccessorPair,
        __rhs: *const Tagged_AccessorPair,
    ) -> __lazy_compare_result_less_e85a {
        __lazy_compare_result_less_e85a::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Tagged_Smi,
        __rhs: *const Tagged_Smi,
    ) -> __lazy_compare_result_less_Tagged_Smi_Tagged_Smi {
        __lazy_compare_result_less_Tagged_Smi_Tagged_Smi::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Variable,
        __rhs: *const *mut Variable,
    ) -> __lazy_compare_result_less_Variable_ptr_Variable_ptr {
        __lazy_compare_result_less_Variable_ptr_Variable_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Zone_ptr_Zone_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Zone,
        __rhs: *const *mut Zone,
    ) -> __lazy_compare_result_less_Zone_ptr_Zone_ptr {
        __lazy_compare_result_less_Zone_ptr_Zone_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_7421 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut ZoneObject,
        __rhs: *const *mut ZoneObject,
    ) -> __lazy_compare_result_less_4674 {
        __lazy_compare_result_less_4674::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_MoveKey_MoveKey {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MoveKey,
        __rhs: *const MoveKey,
    ) -> __lazy_compare_result_less_MoveKey_MoveKey {
        __lazy_compare_result_less_MoveKey_MoveKey::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_c4b8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut BasicBlock,
        __rhs: *const *mut BasicBlock,
    ) -> __lazy_compare_result_less_f95a {
        __lazy_compare_result_less_f95a::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const HeapObjectRef,
        __rhs: *const HeapObjectRef,
    ) -> __lazy_compare_result_less_HeapObjectRef_HeapObjectRef {
        __lazy_compare_result_less_HeapObjectRef_HeapObjectRef::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_9b63 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut InstructionOperand,
        __rhs: *const *mut InstructionOperand,
    ) -> __lazy_compare_result_less_1c47 {
        __lazy_compare_result_less_1c47::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_MapRef_MapRef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MapRef,
        __rhs: *const MapRef,
    ) -> __lazy_compare_result_less_MapRef_MapRef {
        __lazy_compare_result_less_MapRef_MapRef::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const *mut Node,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_compare_result_less_Node_ptr_Node_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const RpoNumber,
        __rhs: *const RpoNumber,
    ) -> __lazy_compare_result_less_RpoNumber_RpoNumber {
        __lazy_compare_result_less_RpoNumber_RpoNumber::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_d65b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const *mut TopLevelLiveRange,
    ) -> __lazy_compare_result_less_ebbc {
        __lazy_compare_result_less_ebbc::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Variable_Variable {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const crate::src::compiler::escape_analysis::Variable,
        __rhs: *const crate::src::compiler::escape_analysis::Variable,
    ) -> __lazy_compare_result_less_Variable_Variable {
        __lazy_compare_result_less_Variable_Variable::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const OpIndex,
        __rhs: *const OpIndex,
    ) -> __lazy_compare_result_less_OpIndex_OpIndex {
        __lazy_compare_result_less_OpIndex_OpIndex::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_0af2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
        __rhs: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    ) -> __lazy_compare_result_less_8575 {
        __lazy_compare_result_less_8575::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_ff97 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut InlinedAllocation,
        __rhs: *const *mut InlinedAllocation,
    ) -> __lazy_compare_result_less_ae01 {
        __lazy_compare_result_less_ae01::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_PropertyKey_PropertyKey {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const PropertyKey,
        __rhs: *const PropertyKey,
    ) -> __lazy_compare_result_less_PropertyKey_PropertyKey {
        __lazy_compare_result_less_PropertyKey_PropertyKey::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut ValueNode,
        __rhs: *const *mut ValueNode,
    ) -> __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
        __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Key_Key {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const NativeModuleCache_Key,
        __rhs: *const NativeModuleCache_Key,
    ) -> __lazy_compare_result_less_Key_Key {
        __lazy_compare_result_less_Key_Key::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_String16_String16 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const String16,
        __rhs: *const String16,
    ) -> __lazy_compare_result_less_String16_String16 {
        __lazy_compare_result_less_String16_String16::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut rt::c_void,
        __rhs: *const *mut rt::c_void,
    ) -> __lazy_compare_result_less_void_ptr_void_ptr {
        __lazy_compare_result_less_void_ptr_void_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_StartAddressLess_7625 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const AddressRegion,
        __rhs: *const AddressRegion,
    ) -> __lazy_compare_result_StartAddressLess_99ea {
        __lazy_compare_result_StartAddressLess_99ea::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_6810 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const AstRawString,
        __rhs: *const *const AstRawString,
    ) -> __lazy_compare_result_e0fe {
        __lazy_compare_result_e0fe::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_5f01 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Handle_SourceTextModule,
        __rhs: *const Handle_SourceTextModule,
    ) -> __lazy_compare_result_515e {
        __lazy_compare_result_515e::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_7c33 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const AstRawString,
        __rhs: *const *const AstRawString,
    ) -> __lazy_compare_result_0f8b {
        __lazy_compare_result_0f8b::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_c9a7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const SourceTextModuleDescriptor_AstModuleRequest,
        __rhs: *const *const SourceTextModuleDescriptor_AstModuleRequest,
    ) -> __lazy_compare_result_2ccb {
        __lazy_compare_result_2ccb::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut CodeAssemblerVariable_Impl,
        __rhs: *const *mut CodeAssemblerVariable_Impl,
    ) -> __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr {
        __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_cf86 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_ParallelMove_ptr_ab7a,
        __rhs: *const pair_ParallelMove_ptr_ab7a,
    ) -> __lazy_compare_result_8fee {
        __lazy_compare_result_8fee::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_CandidateCompare_0efa {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const JSInliningHeuristic_Candidate,
        __rhs: *const JSInliningHeuristic_Candidate,
    ) -> __lazy_compare_result_CandidateCompare_32af {
        __lazy_compare_result_CandidateCompare_32af::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_3459 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut LiveRange,
        __rhs: *const *mut LiveRange,
    ) -> __lazy_compare_result_ce86 {
        __lazy_compare_result_ce86::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const InstructionOperand,
        __rhs: *const InstructionOperand,
    ) -> __lazy_compare_result_OperandAsKeyLess_b843 {
        __lazy_compare_result_OperandAsKeyLess_b843::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_BlockCmp_3763 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const Block,
        __rhs: *const *const Block,
    ) -> __lazy_compare_result_BlockCmp_df62 {
        __lazy_compare_result_BlockCmp_df62::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_StoreInfoCompare_dfb1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const StoreLoadInfo_StoreOp,
        __rhs: *const StoreLoadInfo_StoreOp,
    ) -> __lazy_compare_result_StoreInfoCompare_604e {
        __lazy_compare_result_StoreInfoCompare_604e::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_21b2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> __lazy_compare_result_CaptureNameLess_b747 {
        __lazy_compare_result_CaptureNameLess_b747::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_3c6d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> __lazy_compare_result_CaptureNameLess_2381 {
        __lazy_compare_result_CaptureNameLess_2381::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_23a6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> __lazy_compare_result_CaptureNameLess_f774 {
        __lazy_compare_result_CaptureNameLess_f774::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_CaptureNameLess_a668 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const *mut Capture,
    ) -> __lazy_compare_result_CaptureNameLess_b279 {
        __lazy_compare_result_CaptureNameLess_b279::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_e8ae {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Vector_const_u32,
        __rhs: *const Vector_const_u32,
    ) -> __lazy_compare_result_0b56 {
        __lazy_compare_result_0b56::new((*this).__comp_, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_u16_u16_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_i32_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_string_view_d620 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_u32_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_usize_usize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_u16_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_const_i8_ptr_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_const_string_const_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_f64_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_isize_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_72ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_3ab3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_e3ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_ef18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_40fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_string_view_const_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_string_view_string_view {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_7024 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_f28c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_u8_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_usize_usize {
    pub _empty: u8,
}

impl __lazy_synth_three_way_comparator_less_u16_u16_u16 {
    #[inline]
    pub unsafe fn new(p1: less_u16) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_i32_i32_i32 {
    #[inline]
    pub unsafe fn new(p1: less_i32) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_string_string {
    #[inline]
    pub unsafe fn __Cr_new_less_string_ref_41528(p1: less_string) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_view_d620 {
    #[inline]
    pub unsafe fn new(p1: less_string_view) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_u32_u32_u32 {
    #[inline]
    pub unsafe fn new(p1: less_u32) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_usize_usize_usize {
    #[inline]
    pub unsafe fn new(p1: less_usize) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_u16_u16 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_i8_array_string {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_82a73(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_const_i8_ptr_string {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_const_string_const_string {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_f64_f64 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_i32_i32 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_isize_isize {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_72ce {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_3ab3 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_e3ed {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_ef18 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_40fe {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_view_const_string {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_string_view_string_view {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_7024 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_f28c {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_u8_u8 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_u32_u32 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_usize_usize {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_u16_u16_u16 {
    #[inline]
    pub unsafe fn call(__lhs: u16, __rhs: u16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_u16_u16::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_i32_i32_i32 {
    #[inline]
    pub unsafe fn call(__lhs: i32, __rhs: i32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_i32_i32::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_string_string_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_6e2cb(
        __lhs: *const string,
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_string_string::__Cr_call_string_ref_string_ref_36251(__lhs, __rhs),
        )
    }
}

impl __lazy_synth_three_way_comparator_less_string_view_d620 {
    #[inline]
    pub unsafe fn call(__lhs: string_view, __rhs: string_view) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_string_view_string_view::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_u32_u32_u32 {
    #[inline]
    pub unsafe fn call(__lhs: u32, __rhs: u32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_u32_u32::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_usize_usize_usize {
    #[inline]
    pub unsafe fn call(__lhs: usize, __rhs: usize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_usize_usize::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_u16_u16 {
    #[inline]
    pub unsafe fn call(__lhs: u16, __rhs: u16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_u16_u16::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_i8_array_string {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_f4840(
        __lhs: *const [i8; 3],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_i8_array_string::__Cr_call_i8_array_ref_string_ref_bc7ec(__lhs, __rhs),
        )
    }
}

impl __lazy_synth_three_way_comparator_less_const_i8_ptr_string {
    #[inline]
    pub unsafe fn call(__lhs: *const i8, __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_const_i8_ptr_string::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_const_string_const_string {
    #[inline]
    pub unsafe fn call(__lhs: *const string, __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_const_string_const_string::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_f64_f64 {
    #[inline]
    pub unsafe fn call(__lhs: f64, __rhs: f64) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_f64_f64::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_i32_i32 {
    #[inline]
    pub unsafe fn call(__lhs: i32, __rhs: i32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_i32_i32::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_isize_isize {
    #[inline]
    pub unsafe fn call(__lhs: isize, __rhs: isize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_isize_isize::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_72ce {
    #[inline]
    pub unsafe fn call(__lhs: *const pair_i32_String16, __rhs: *const pair_i32_String16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_7e1f::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_3ab3 {
    #[inline]
    pub unsafe fn call(__lhs: pair_isize_isize, __rhs: pair_isize_isize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_pair_isize_isize_1b46::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_e3ed {
    #[inline]
    pub unsafe fn call(__lhs: pair_usize_usize, __rhs: pair_usize_usize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_pair_usize_usize_c0c0::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_ef18 {
    #[inline]
    pub unsafe fn call(__lhs: pair_Node_ptr_usize, __rhs: pair_Node_ptr_usize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_363a::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_40fe {
    #[inline]
    pub unsafe fn call(__lhs: shared_ptr_NativeModule, __rhs: shared_ptr_NativeModule) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_b5e0::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_string_view_const_string {
    #[inline]
    pub unsafe fn call(__lhs: string_view, __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_string_view_const_string::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_string_view_string_view {
    #[inline]
    pub unsafe fn call(__lhs: string_view, __rhs: string_view) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_string_view_string_view::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_7024 {
    #[inline]
    pub unsafe fn call(
        __lhs: *const tuple_SlotKind_i32_const_void_ptr,
        __rhs: *const tuple_SlotKind_i32_const_void_ptr,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_7439::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_f28c {
    #[inline]
    pub unsafe fn call(
        __lhs: *const tuple_ValueNode_ptr_i32,
        __rhs: *const tuple_ValueNode_ptr_i32,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_5aae::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_u8_u8 {
    #[inline]
    pub unsafe fn call(__lhs: u8, __rhs: u8) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_u8_u8::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_u32_u32 {
    #[inline]
    pub unsafe fn call(__lhs: u32, __rhs: u32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_u32_u32::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_usize_usize {
    #[inline]
    pub unsafe fn call(__lhs: usize, __rhs: usize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_usize_usize::call(__lhs, __rhs))
    }
}
