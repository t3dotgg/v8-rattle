// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::lib::__algorithm::copy::{
    __Cr_copy_T_T_T_128_5be59, __Cr_copy_T_T_T_128_8e2cf, __Cr_copy_T_T_T_128_abaf9, __Cr_copy_T_T_T_128_b6f65,
    __Cr_copy_T_T_T_128_e7d7b,
};
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__algorithm::move_::{__Cr_move__T_T_T_118_aa873, __Cr_move__T_T_T_118_c728d};
use crate::lib::__algorithm::move_backward::__Cr_move_backward_T_T_T_128_95c83;
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__iterator::access::{
    __Cr_begin_T_42_275bd, __Cr_begin_T_42_2d1ad, __Cr_begin_T_42_7ba89, __Cr_end_T_57_2fee9, __Cr_end_T_57_d37cf,
    __Cr_end_T_57_dd621,
};
use crate::lib::__iterator::distance::{
    __Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d, __Cr_distance_T_T_73_f178b,
};
use crate::lib::__iterator::reverse_iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{allocator, allocator_pair_InstanceType_MapRef};
use crate::lib::__memory::destroy::{
    destroy_FrameSummary_ptr, destroy_ScriptData_ptr, destroy_TranslatedFrame_ptr, destroy_n_FrameSummary_ptr_usize,
};
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr_uninitialized_copy_T_T_T_71_1a273, __Cr_uninitialized_copy_T_T_T_71_e50c7,
    __Cr_uninitialized_move_T_T_T_263_771b5, __Cr_uninitialized_move_T_T_T_263_ec7d7, uninitialized_default_construct,
    uninitialized_fill,
};
use crate::lib::__utility::pair::pair;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_b7f31};
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_InstanceType_MapRef};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{FatalOOM, oom_type};
use crate::src::base::memcopy::MemCopy;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::TNode;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, FloatWithBits, OpIndex, V, V_4d42, V_Number, V_Union_HeapNumber_Undefined, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadOp, Operation, PhiOp, Simd128LoadPairDeinterleaveOp_Kind, Simd128ShuffleOp, SwitchOp_Case,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTable_Snapshot};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    WasmShuffleAnalyzer_DeinterleaveLoadCandidate, WasmShuffleAnalyzer_DotCandidate,
    WasmShuffleAnalyzer_NarrowShuffleCandidate, WasmShuffleAnalyzer_ShuffleWindow,
    WasmShuffleReducer_c6d1_DeinterleaveLoad, WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle,
};
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImpl_Value;
use crate::src::copies::lib::__algorithm::copy::copy_V_Object_ptr_OpIndex_ptr;
use crate::src::copies::lib::__algorithm::move_::{move__4720, move__FrameSummary_ptr_23cb};
use crate::src::copies::lib::__memory::uninitialized_algorithms::{
    uninitialized_default_construct_Handle_Object_ptr, uninitialized_default_construct_Interval_ptr,
    uninitialized_default_construct_JsonProperty_ptr, uninitialized_default_construct_Name_ptr,
    uninitialized_default_construct_OpIndex_ptr, uninitialized_default_construct_ValueType_ptr,
    uninitialized_default_construct_Vector_const_u8_ptr, uninitialized_move_0aff,
    uninitialized_move_ScriptData_ptr_ScriptData_ptr,
};
use crate::src::deoptimizer::translated_state::{TranslatedFrame, TranslatedValue};
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle};
use crate::src::heap::gc_callbacks::GCRootsProvider;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::ParallelItem;
use crate::src::json::json_parser::{JsonProperty, JsonString};
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_ir::{ControlNode, Field, InlinedAllocation, ValueNode};
use crate::src::maglev::maglev_kna_map::{
    KnaMap_0f6e_LeafNode, KnaMap_0f6e_TreeNodeBase, KnaMap_58f6_LeafNode, KnaMap_58f6_TreeNodeBase,
    KnaMap_PropertyKey_959f_LeafNode, KnaMap_PropertyKey_959f_TreeNodeBase, KnaMap_ValueNode_ptr_NodeInfo_LeafNode,
    KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode,
    KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode, KnaMap_i32_i32_4_TreeNodeBase,
    KnaMap_i32_i32_LeafNode, KnaMap_i32_i32_TreeNodeBase, KnaMap_u32_AvailableExpression_LeafNode,
    KnaMap_u32_AvailableExpression_TreeNodeBase,
};
use crate::src::maglev::maglev_regalloc_node_info::ValueLocation;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_Undefined};
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_Name;
use crate::src::parsing::parser::Parser_ExportClauseData;
use crate::src::regexp::regexp_ast::{CharacterRange, Interval, Tree};
use crate::src::runtime::runtime_regexp::CompiledReplacement_ReplacementPart;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlots_Slot;
use crate::src::wasm::baseline::liftoff_register::{LiftoffRegister, RegPairHalf};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::decoder::{Decoder_FullValidationTag, Decoder_NoValidationTag};
use crate::src::wasm::function_body_decoder_impl::WasmDecoder_DecodeLocals_DecodedLocalEntry;
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::{ValueKind, ValueType};
use crate::src::wasm::wasm_engine::WasmEngine_LogOutstandingCodesForIsolate_ScriptData;
use crate::src::wasm::wasm_module::CallTarget;
use crate::src::wasm::wasm_objects::WasmFuncRef;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::SmallZoneVector;
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::TaskRunner;
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::{
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__algorithm::copy::{copy_1018, copy_27d7, copy_aa30};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__algorithm::fill_n::fill_n_e446;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__algorithm::move_::move__49fa;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__algorithm::move_backward::move_backward_63c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__iterator::access::{begin_array_u8_0, end_array_u8_0};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__memory::destroy::{
    destroy_NonTrivial_i32_ptr, destroy_n_NonTrivial_i32_ptr_usize,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::{
    uninitialized_copy_c1fb, uninitialized_copy_d539, uninitialized_default_construct_9030,
    uninitialized_default_construct_NonTrivial_i32_ptr, uninitialized_fill_2e3e, uninitialized_move_f2a0,
};

/// Minimal SmallVector implementation. Uses inline storage first, switches to
/// dynamic storage when it overflows.
/// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
/// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
/// unless we specify alignment here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_fb147<T, const kSize: usize, const N: usize> {
    // Invariants:
    // 1. The elements in the range between `begin_` (included) and `end_` (not
    //    included) will be initialized at all times.
    // 2. All other elements outside the range, both in the inline storage and in
    //    the dynamic storage (if it exists), will be uninitialized at all times.
    pub begin_: *mut T,
    pub end_: *mut T,
    pub end_of_storage_: *mut T,
    pub inline_storage_: [i8; N],
}

pub type base_SmallVector_DecodedLocalEntry_8_1336a =
    base_SmallVector_fb147<WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_FullValidationTag>, 8, 64>;

pub type base_SmallVector_DecodedLocalEntry_8_c8635 =
    base_SmallVector_fb147<WasmDecoder_DecodeLocals_DecodedLocalEntry<Decoder_NoValidationTag>, 8, 64>;

impl rt::Destroy for base_SmallVector_DecodedLocalEntry_8_c8635 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_DecodedLocalEntry_8_c8635) {
        base_SmallVector_DecodedLocalEntry_8_c8635::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_DecodedLocalEntry_8_1336a {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_DecodedLocalEntry_8_1336a) {
        base_SmallVector_DecodedLocalEntry_8_1336a::base_dtor_3888b(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_cb3a9<T, const kSize: usize, const N: usize> {
    pub allocator_: ZoneAllocator<T>,
    // Invariants:
    // 1. The elements in the range between `begin_` (included) and `end_` (not
    //    included) will be initialized at all times.
    // 2. All other elements outside the range, both in the inline storage and in
    //    the dynamic storage (if it exists), will be uninitialized at all times.
    pub begin_: *mut T,
    pub end_: *mut T,
    pub end_of_storage_: *mut T,
    pub inline_storage_: [i8; N],
}

pub type SmallVector_RangeUseCount_16_169c =
    base_SmallVector_cb3a9<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16, 256>;

pub type SmallVector_ScriptData_2 = base_SmallVector_fb147<WasmEngine_LogOutstandingCodesForIsolate_ScriptData, 2, 48>;

impl rt::Destroy for SmallVector_ScriptData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ScriptData_2) { SmallVector_ScriptData_2::base_dtor_49036(this) }
}

pub type SmallVector_bool_32_ZoneBoolAllocator = base_SmallVector_cb3a9<bool, 32, 32>;

pub type SmallVector_bool_8 = base_SmallVector_fb147<bool, 8, 8>;

impl rt::Destroy for SmallVector_bool_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_bool_8) { SmallVector_bool_8::base_dtor_3888b(this) }
}

pub type SmallVector_i8_128 = base_SmallVector_fb147<i8, 128, 128>;

impl rt::Destroy for SmallVector_i8_128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i8_128) { SmallVector_i8_128::base_dtor_3888b(this) }
}

pub type SmallVector_const_Block_ptr_128 = base_SmallVector_fb147<*const Block, 128, 1024>;

impl rt::Destroy for SmallVector_const_Block_ptr_128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_Block_ptr_128) {
        SmallVector_const_Block_ptr_128::base_dtor_3888b(this)
    }
}

pub type SmallVector_const_Block_ptr_16 = base_SmallVector_fb147<*const Block, 16, 128>;

impl rt::Destroy for SmallVector_const_Block_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_Block_ptr_16) {
        SmallVector_const_Block_ptr_16::base_dtor_3888b(this)
    }
}

pub type SmallVector_const_Block_ptr_4 = base_SmallVector_fb147<*const Block, 4, 32>;

pub type SmallVector_const_FrameStateOp_ptr_32 = base_SmallVector_fb147<*const FrameStateOp, 32, 256>;

impl rt::Destroy for SmallVector_const_FrameStateOp_ptr_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_FrameStateOp_ptr_32) {
        SmallVector_const_FrameStateOp_ptr_32::base_dtor_3888b(this)
    }
}

pub type SmallVector_const_Operation_ptr_16 = base_SmallVector_fb147<*const Operation, 16, 128>;

impl rt::Destroy for SmallVector_const_Operation_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_Operation_ptr_16) {
        SmallVector_const_Operation_ptr_16::base_dtor_3888b(this)
    }
}

pub type SmallVector_ab9d = base_SmallVector_cb3a9<*const Simd128ShuffleOp, 8, 64>;

pub type SmallVector_const_BasicBlock_ptr_16 = base_SmallVector_fb147<*const BasicBlock, 16, 128>;

impl rt::Destroy for SmallVector_const_BasicBlock_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_const_BasicBlock_ptr_16) {
        SmallVector_const_BasicBlock_ptr_16::base_dtor_3888b(this)
    }
}

pub type SmallVector_f64_16 = base_SmallVector_fb147<f64, 16, 128>;

impl rt::Destroy for SmallVector_f64_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_f64_16) { SmallVector_f64_16::base_dtor_3888b(this) }
}

pub type SmallVector_f64_64 = base_SmallVector_fb147<f64, 64, 512>;

pub type SmallVector_f32_16 = base_SmallVector_fb147<f32, 16, 64>;

impl rt::Destroy for SmallVector_f32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_f32_16) { SmallVector_f32_16::base_dtor_3888b(this) }
}

pub type SmallVector_i32_0 = base_SmallVector_fb147<i32, 0, 0>;

pub type SmallVector_i32_1 = base_SmallVector_fb147<i32, 1, 4>;

pub type SmallVector_i32_10 = base_SmallVector_fb147<i32, 10, 40>;

pub type SmallVector_i32_16 = base_SmallVector_fb147<i32, 16, 64>;

impl rt::Destroy for SmallVector_i32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_16) { SmallVector_i32_16::base_dtor_3888b(this) }
}

pub type SmallVector_i32_2 = base_SmallVector_fb147<i32, 2, 8>;

impl rt::Destroy for SmallVector_i32_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_2) { SmallVector_i32_2::base_dtor_3888b(this) }
}

pub type SmallVector_i32_32 = base_SmallVector_fb147<i32, 32, 128>;

impl rt::Destroy for SmallVector_i32_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_32) { SmallVector_i32_32::base_dtor_3888b(this) }
}

pub type SmallVector_i32_4 = base_SmallVector_fb147<i32, 4, 16>;

impl rt::Destroy for SmallVector_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_4) { SmallVector_i32_4::base_dtor_3888b(this) }
}

pub type SmallVector_i32_64 = base_SmallVector_fb147<i32, 64, 256>;

pub type SmallVector_i32_8 = base_SmallVector_fb147<i32, 8, 32>;

impl rt::Destroy for SmallVector_i32_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_8) { SmallVector_i32_8::base_dtor_3888b(this) }
}

pub type SmallVector_65d3 = base_SmallVector_fb147<pair<*const PhiOp, OpIndex>, 16, 256>;

impl rt::Destroy for SmallVector_65d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_65d3) { SmallVector_65d3::base_dtor_3888b(this) }
}

pub type SmallVector_pair_InstanceType_MapRef_3 = base_SmallVector_fb147<pair<InstanceType, MapRef>, 3, 48>;

impl rt::Destroy for SmallVector_pair_InstanceType_MapRef_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_pair_InstanceType_MapRef_3) {
        SmallVector_pair_InstanceType_MapRef_3::base_dtor_5d24f(this)
    }
}

pub type SmallVector_4fdb = base_SmallVector_cb3a9<pair<*mut ValueNode, Field>, 8, 192>;

pub type SmallVector_8e18 = base_SmallVector_cb3a9<tuple_ValueNode_ptr_i32, 8, 128>;

pub type SmallVector_u8_10 = base_SmallVector_fb147<u8, 10, 10>;

pub type SmallVector_u8_16 = base_SmallVector_fb147<u8, 16, 16>;

pub type SmallVector_u8_220 = base_SmallVector_fb147<u8, 220, 220>;

pub type SmallVector_u8_232 = base_SmallVector_fb147<u8, 232, 232>;

pub type SmallVector_u8_255 = base_SmallVector_fb147<u8, 255, 255>;

pub type SmallVector_u8_32 = base_SmallVector_fb147<u8, 32, 32>;

impl rt::Destroy for SmallVector_u8_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_32) { SmallVector_u8_32::base_dtor_3888b(this) }
}

pub type SmallVector_u8_402 = base_SmallVector_fb147<u8, 402, 402>;

pub type SmallVector_u8_64 = base_SmallVector_fb147<u8, 64, 64>;

impl rt::Destroy for SmallVector_u8_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_64) { SmallVector_u8_64::base_dtor_3888b(this) }
}

pub type SmallVector_u8_652 = base_SmallVector_fb147<u8, 652, 652>;

pub type SmallVector_u8_8 = base_SmallVector_fb147<u8, 8, 8>;

pub type SmallVector_u32_16 = base_SmallVector_fb147<u32, 16, 64>;

impl rt::Destroy for SmallVector_u32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u32_16) { SmallVector_u32_16::base_dtor_3888b(this) }
}

pub type SmallVector_u32_8 = base_SmallVector_fb147<u32, 8, 32>;

impl rt::Destroy for SmallVector_u32_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u32_8) { SmallVector_u32_8::base_dtor_3888b(this) }
}

pub type SmallVector_usize_16 = base_SmallVector_fb147<usize, 16, 128>;

impl rt::Destroy for SmallVector_usize_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_usize_16) { SmallVector_usize_16::base_dtor_3888b(this) }
}

pub type SmallVector_usize_32 = base_SmallVector_fb147<usize, 32, 256>;

impl rt::Destroy for SmallVector_usize_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_usize_32) { SmallVector_usize_32::base_dtor_3888b(this) }
}

pub type SmallVector_usize_8 = base_SmallVector_fb147<usize, 8, 64>;

impl rt::Destroy for SmallVector_usize_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_usize_8) { SmallVector_usize_8::base_dtor_3888b(this) }
}

pub type SmallVector_UseCounterFeature_26 = base_SmallVector_fb147<Isolate_UseCounterFeature, 26, 104>;

impl rt::Destroy for SmallVector_UseCounterFeature_26 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_UseCounterFeature_26) {
        SmallVector_UseCounterFeature_26::base_dtor_3888b(this)
    }
}

#[cfg(feature = "unittests")]
pub type SmallVector_e194 = base_SmallVector_fb147<ImplicitLifetimeNonTrivialConstructor, 0, 0>;

#[cfg(feature = "unittests")]
pub type SmallVector_e044 = base_SmallVector_fb147<ImplicitLifetimeNonTrivialConstructor, 4, 16>;

#[cfg(feature = "unittests")]
pub type SmallVector_NonTrivial_i32_0 = base_SmallVector_fb147<NonTrivial_i32, 0, 0>;

#[cfg(feature = "unittests")]
pub type SmallVector_NonTrivial_i32_10 = base_SmallVector_fb147<NonTrivial_i32, 10, 80>;

pub type SmallVector_AddressRegion_1 = base_SmallVector_fb147<AddressRegion, 1, 16>;

impl rt::Destroy for SmallVector_AddressRegion_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_AddressRegion_1) { SmallVector_AddressRegion_1::base_dtor_3888b(this) }
}

pub type SmallVector_Vector_const_u8_16 = base_SmallVector_fb147<base_Vector_d161b<u8>, 16, 256>;

impl rt::Destroy for SmallVector_Vector_const_u8_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Vector_const_u8_16) {
        SmallVector_Vector_const_u8_16::base_dtor_3888b(this)
    }
}

pub type SmallVector_ParallelItem_ptr_4 = base_SmallVector_fb147<*mut ParallelItem, 4, 32>;

impl rt::Destroy for SmallVector_ParallelItem_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ParallelItem_ptr_4) {
        SmallVector_ParallelItem_ptr_4::base_dtor_3888b(this)
    }
}

pub type SmallVector_ReplacementPart_8 = base_SmallVector_fb147<CompiledReplacement_ReplacementPart, 8, 64>;

pub type SmallVector_ContinuationRecord_16 = base_SmallVector_fb147<ContinuationRecord, 16, 512>;

pub type SmallVector_cae6 = base_SmallVector_fb147<DirectHandleUnchecked<HeapNumber>, 10, 80>;

pub type SmallVector_119f = base_SmallVector_fb147<DirectHandleUnchecked<JSGeneratorObject>, 4, 32>;

pub type SmallVector_DirectHandleUnchecked_Map_4 = base_SmallVector_fb147<DirectHandleUnchecked<Map>, 4, 32>;

pub type SmallVector_DirectHandleUnchecked_Object_4 = base_SmallVector_fb147<DirectHandleUnchecked<Object>, 4, 32>;

pub type SmallVector_DirectHandleUnchecked_Object_8 = base_SmallVector_fb147<DirectHandleUnchecked<Object>, 8, 64>;

pub type SmallVector_DirectHandleUnchecked_String__10 = base_SmallVector_fb147<DirectHandleUnchecked<String_>, 10, 80>;

pub type SmallVector_DirectHandleUnchecked_String__8 = base_SmallVector_fb147<DirectHandleUnchecked<String_>, 8, 64>;

pub type SmallVector_DirectHandleUnchecked_JSAny_8 = base_SmallVector_fb147<DirectHandleUnchecked<JSAny>, 8, 64>;

pub type SmallVector_Float32_5 = base_SmallVector_fb147<Float32, 5, 20>;

pub type SmallVector_Float32_9 = base_SmallVector_fb147<Float32, 9, 36>;

pub type SmallVector_FrameSummary_3 = base_SmallVector_fb147<FrameSummary, 3, 144>;

pub type SmallVector_Name_8 = base_SmallVector_fb147<FuncNameInferrer_Name, 8, 64>;

pub type SmallVector_GCRootsProvider_ptr_4 = base_SmallVector_fb147<*mut GCRootsProvider, 4, 32>;

pub type SmallVector_Handle_Map_8 = base_SmallVector_fb147<Handle<Map>, 8, 64>;

impl rt::Destroy for SmallVector_Handle_Map_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Handle_Map_8) { SmallVector_Handle_Map_8::base_dtor_3888b(this) }
}

pub type SmallVector_Handle_Object_128 = base_SmallVector_fb147<Handle<Object>, 128, 1024>;

pub type SmallVector_Handle_Object_16 = base_SmallVector_fb147<Handle<Object>, 16, 128>;

impl rt::Destroy for SmallVector_Handle_Object_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Handle_Object_16) { SmallVector_Handle_Object_16::base_dtor_3888b(this) }
}

pub type SmallVector_Handle_Object_4 = base_SmallVector_fb147<Handle<Object>, 4, 32>;

pub type SmallVector_JsonProperty_32 = base_SmallVector_fb147<JsonProperty, 32, 768>;

pub type SmallVector_Label_ptr_64 = base_SmallVector_fb147<*mut Label, 64, 512>;

impl rt::Destroy for SmallVector_Label_ptr_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Label_ptr_64) { SmallVector_Label_ptr_64::base_dtor_3888b(this) }
}

pub type SmallVector_LocalHeap_ptr_4 = base_SmallVector_fb147<*mut LocalHeap, 4, 32>;

impl rt::Destroy for SmallVector_LocalHeap_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_LocalHeap_ptr_4) { SmallVector_LocalHeap_ptr_4::base_dtor_3888b(this) }
}

pub type SmallVector_MachineRepresentation_4 = base_SmallVector_fb147<MachineRepresentation, 4, 4>;

impl rt::Destroy for SmallVector_MachineRepresentation_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MachineRepresentation_4) {
        SmallVector_MachineRepresentation_4::base_dtor_3888b(this)
    }
}

pub type SmallVector_MachineType_32 = base_SmallVector_fb147<MachineType, 32, 64>;

pub type SmallVector_ExportClauseData_d8f1 = base_SmallVector_cb3a9<Parser_ExportClauseData, 8, 192>;

pub type SmallVector_Tagged_HeapObject_1 = base_SmallVector_fb147<Tagged_HeapObject, 1, 8>;

pub type SmallVector_Tagged_Map_16 = base_SmallVector_fb147<internal_Tagged_c3d49<Map, Tagged_HeapObject>, 16, 128>;

impl rt::Destroy for SmallVector_Tagged_Map_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Tagged_Map_16) { SmallVector_Tagged_Map_16::base_dtor_3888b(this) }
}

pub type SmallVector_Tagged_Map_64 = base_SmallVector_fb147<internal_Tagged_c3d49<Map, Tagged_HeapObject>, 64, 512>;

impl rt::Destroy for SmallVector_Tagged_Map_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Tagged_Map_64) { SmallVector_Tagged_Map_64::base_dtor_3888b(this) }
}

pub type SmallVector_Tagged_String__32 =
    base_SmallVector_fb147<internal_Tagged_c3d49<String_, Tagged_HeapObject>, 32, 256>;

impl rt::Destroy for SmallVector_Tagged_String__32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Tagged_String__32) { SmallVector_Tagged_String__32::base_dtor_3888b(this) }
}

#[cfg(feature = "testing")]
pub type SmallVector_TaskRunner_ptr_2 = base_SmallVector_fb147<*mut TaskRunner, 2, 16>;

pub type SmallVector_TranslatedFrame_3 = base_SmallVector_fb147<TranslatedFrame, 3, 1200>;

pub type SmallVector_TranslatedValue_8 = base_SmallVector_fb147<TranslatedValue, 8, 320>;

pub type SmallVector_Value_4 = base_SmallVector_fb147<WasmIntoJSInlinerImpl_Value, 4, 64>;

impl rt::Destroy for SmallVector_Value_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Value_4) { SmallVector_Value_4::base_dtor_3888b(this) }
}

pub type SmallVector_Edge_4 = base_SmallVector_fb147<Edge, 4, 64>;

impl rt::Destroy for SmallVector_Edge_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Edge_4) { SmallVector_Edge_4::base_dtor_3888b(this) }
}

pub type SmallVector_Instruction_ptr_1df9 = base_SmallVector_cb3a9<*mut Instruction, 8, 64>;

pub type SmallVector_InstructionOperand_3 = base_SmallVector_fb147<InstructionOperand, 3, 24>;

impl rt::Destroy for SmallVector_InstructionOperand_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_InstructionOperand_3) {
        SmallVector_InstructionOperand_3::base_dtor_3888b(this)
    }
}

pub type SmallVector_aa5e = base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 16, 128>;

pub type SmallVector_ScheduleGraphNode_ptr_8 =
    base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8, 64>;

impl rt::Destroy for SmallVector_ScheduleGraphNode_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ScheduleGraphNode_ptr_8) {
        SmallVector_ScheduleGraphNode_ptr_8::base_dtor_3888b(this)
    }
}

pub type SmallVector_d51e = base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8, 64>;

pub type SmallVector_MapRef_1 = base_SmallVector_fb147<MapRef, 1, 8>;

impl rt::Destroy for SmallVector_MapRef_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MapRef_1) { SmallVector_MapRef_1::base_dtor_3888b(this) }
}

pub type SmallVector_MapRef_2_ZoneAllocator_MapRef = base_SmallVector_cb3a9<MapRef, 2, 16>;

pub type SmallVector_MapRef_3 = base_SmallVector_fb147<MapRef, 3, 24>;

impl rt::Destroy for SmallVector_MapRef_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MapRef_3) { SmallVector_MapRef_3::base_dtor_3888b(this) }
}

pub type SmallVector_MapRef_4_ZoneAllocator_MapRef = base_SmallVector_cb3a9<MapRef, 4, 32>;

pub type SmallVector_MapRef_8 = base_SmallVector_fb147<MapRef, 8, 64>;

impl rt::Destroy for SmallVector_MapRef_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MapRef_8) { SmallVector_MapRef_8::base_dtor_3888b(this) }
}

pub type SmallVector_MapRef_8_ZoneAllocator_MapRef = base_SmallVector_cb3a9<MapRef, 8, 64>;

pub type SmallVector_Node_ptr_1 = base_SmallVector_fb147<*mut Node, 1, 8>;

impl rt::Destroy for SmallVector_Node_ptr_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_1) { SmallVector_Node_ptr_1::base_dtor_3888b(this) }
}

pub type SmallVector_Node_ptr_10 = base_SmallVector_fb147<*mut Node, 10, 80>;

impl rt::Destroy for SmallVector_Node_ptr_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_10) { SmallVector_Node_ptr_10::base_dtor_3888b(this) }
}

pub type SmallVector_Node_ptr_16 = base_SmallVector_fb147<*mut Node, 16, 128>;

impl rt::Destroy for SmallVector_Node_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_16) { SmallVector_Node_ptr_16::base_dtor_3888b(this) }
}

pub type SmallVector_Node_ptr_19 = base_SmallVector_fb147<*mut Node, 19, 152>;

impl rt::Destroy for SmallVector_Node_ptr_19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_19) { SmallVector_Node_ptr_19::base_dtor_3888b(this) }
}

pub type SmallVector_Node_ptr_2 = base_SmallVector_fb147<*mut Node, 2, 16>;

impl rt::Destroy for SmallVector_Node_ptr_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_2) { SmallVector_Node_ptr_2::base_dtor_3888b(this) }
}

pub type SmallVector_Node_ptr_4 = base_SmallVector_fb147<*mut Node, 4, 32>;

impl rt::Destroy for SmallVector_Node_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_4) { SmallVector_Node_ptr_4::base_dtor_3888b(this) }
}

pub type SmallVector_Node_ptr_8 = base_SmallVector_fb147<*mut Node, 8, 64>;

impl rt::Destroy for SmallVector_Node_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Node_ptr_8) { SmallVector_Node_ptr_8::base_dtor_3888b(this) }
}

pub type SmallVector_Block_ptr_16_6aec = base_SmallVector_cb3a9<*mut Block, 16, 128>;

pub type SmallVector_Block_ptr_32 = base_SmallVector_fb147<*mut Block, 32, 256>;

impl rt::Destroy for SmallVector_Block_ptr_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_32) { SmallVector_Block_ptr_32::base_dtor_3888b(this) }
}

pub type SmallVector_Block_ptr_4 = base_SmallVector_fb147<*mut Block, 4, 32>;

impl rt::Destroy for SmallVector_Block_ptr_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_4) { SmallVector_Block_ptr_4::base_dtor_3888b(this) }
}

pub type SmallVector_Block_ptr_5 = base_SmallVector_fb147<*mut Block, 5, 40>;

impl rt::Destroy for SmallVector_Block_ptr_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_5) { SmallVector_Block_ptr_5::base_dtor_3888b(this) }
}

pub type SmallVector_Block_ptr_8 = base_SmallVector_fb147<*mut Block, 8, 64>;

impl rt::Destroy for SmallVector_Block_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Block_ptr_8) { SmallVector_Block_ptr_8::base_dtor_3888b(this) }
}

pub type SmallVector_MemoryRepresentation_4 = base_SmallVector_fb147<MemoryRepresentation, 4, 4>;

impl rt::Destroy for SmallVector_MemoryRepresentation_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MemoryRepresentation_4) {
        SmallVector_MemoryRepresentation_4::base_dtor_3888b(this)
    }
}

pub type SmallVector_MemoryRepresentation_5 = base_SmallVector_fb147<MemoryRepresentation, 5, 5>;

impl rt::Destroy for SmallVector_MemoryRepresentation_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_MemoryRepresentation_5) {
        SmallVector_MemoryRepresentation_5::base_dtor_3888b(this)
    }
}

pub type SmallVector_OpIndex_1 = base_SmallVector_fb147<OpIndex, 1, 4>;

impl rt::Destroy for SmallVector_OpIndex_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_1) { SmallVector_OpIndex_1::base_dtor_3888b(this) }
}

pub type SmallVector_OpIndex_16 = base_SmallVector_fb147<OpIndex, 16, 64>;

impl rt::Destroy for SmallVector_OpIndex_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_16) { SmallVector_OpIndex_16::base_dtor_3888b(this) }
}

pub type SmallVector_OpIndex_16_ZoneAllocator_OpIndex = base_SmallVector_cb3a9<OpIndex, 16, 64>;

pub type SmallVector_OpIndex_2 = base_SmallVector_fb147<OpIndex, 2, 8>;

pub type SmallVector_OpIndex_32 = base_SmallVector_fb147<OpIndex, 32, 128>;

impl rt::Destroy for SmallVector_OpIndex_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_32) { SmallVector_OpIndex_32::base_dtor_3888b(this) }
}

pub type SmallVector_OpIndex_4 = base_SmallVector_fb147<OpIndex, 4, 16>;

impl rt::Destroy for SmallVector_OpIndex_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_4) { SmallVector_OpIndex_4::base_dtor_3888b(this) }
}

pub type SmallVector_OpIndex_4_ZoneAllocator_OpIndex = base_SmallVector_cb3a9<OpIndex, 4, 16>;

pub type SmallVector_OpIndex_6 = base_SmallVector_fb147<OpIndex, 6, 24>;

impl rt::Destroy for SmallVector_OpIndex_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_6) { SmallVector_OpIndex_6::base_dtor_3888b(this) }
}

pub type SmallVector_OpIndex_64 = base_SmallVector_fb147<OpIndex, 64, 256>;

impl rt::Destroy for SmallVector_OpIndex_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_64) { SmallVector_OpIndex_64::base_dtor_3888b(this) }
}

pub type SmallVector_OpIndex_8 = base_SmallVector_fb147<OpIndex, 8, 32>;

impl rt::Destroy for SmallVector_OpIndex_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_OpIndex_8) { SmallVector_OpIndex_8::base_dtor_3888b(this) }
}

pub type SmallVector_RegisterRepresentation_1 = base_SmallVector_fb147<RegisterRepresentation, 1, 1>;

pub type SmallVector_RegisterRepresentation_2 = base_SmallVector_fb147<RegisterRepresentation, 2, 2>;

impl rt::Destroy for SmallVector_RegisterRepresentation_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_2) {
        SmallVector_RegisterRepresentation_2::base_dtor_3888b(this)
    }
}

pub type SmallVector_RegisterRepresentation_3 = base_SmallVector_fb147<RegisterRepresentation, 3, 3>;

pub type SmallVector_RegisterRepresentation_9 = base_SmallVector_fb147<RegisterRepresentation, 9, 9>;

pub type SmallVector_Snapshot_4 = base_SmallVector_fb147<SnapshotTable_Snapshot<*mut ValueNode, ObjectField>, 4, 32>;

impl rt::Destroy for SmallVector_Snapshot_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Snapshot_4) { SmallVector_Snapshot_4::base_dtor_3888b(this) }
}

pub type SmallVector_Snapshot_8 = base_SmallVector_fb147<SnapshotTable_Snapshot<ValueType, NoKeyData>, 8, 64>;

impl rt::Destroy for SmallVector_Snapshot_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Snapshot_8) { SmallVector_Snapshot_8::base_dtor_3888b(this) }
}

pub type SmallVector_Case_16 = base_SmallVector_fb147<SwitchOp_Case, 16, 256>;

impl rt::Destroy for SmallVector_Case_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Case_16) { SmallVector_Case_16::base_dtor_3888b(this) }
}

pub type SmallVector_Type_4 = base_SmallVector_fb147<Type, 4, 96>;

impl rt::Destroy for SmallVector_Type_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Type_4) { SmallVector_Type_4::base_dtor_3888b(this) }
}

pub type SmallVector_V_BigInt_2 = base_SmallVector_fb147<V<BigInt>, 2, 8>;

pub type SmallVector_V_Boolean_2 = base_SmallVector_fb147<V<Boolean>, 2, 8>;

pub type SmallVector_V_HeapObject_2 = base_SmallVector_fb147<V<HeapObject>, 2, 8>;

pub type SmallVector_V_InternalizedString_2 = base_SmallVector_fb147<V<InternalizedString>, 2, 8>;

pub type SmallVector_V_Map_2 = base_SmallVector_fb147<V<Map>, 2, 8>;

pub type SmallVector_V_Object_16 = base_SmallVector_fb147<V<Object>, 16, 64>;

impl rt::Destroy for SmallVector_V_Object_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_V_Object_16) { SmallVector_V_Object_16::base_dtor_3888b(this) }
}

pub type SmallVector_V_Object_2 = base_SmallVector_fb147<V<Object>, 2, 8>;

pub type SmallVector_V_Smi_2 = base_SmallVector_fb147<V<Smi>, 2, 8>;

pub type SmallVector_V_String__2 = base_SmallVector_fb147<V<String_>, 2, 8>;

pub type SmallVector_8784 = base_SmallVector_fb147<V_4d42, 2, 8>;

pub type SmallVector_V_Union_HeapNumber_Undefined_2 = base_SmallVector_fb147<V_Union_HeapNumber_Undefined, 2, 8>;

pub type SmallVector_223d = base_SmallVector_fb147<V<Union_Smi_HeapNumber_Undefined>, 2, 8>;

pub type SmallVector_V_Number_2 = base_SmallVector_fb147<V_Number, 2, 8>;

pub type SmallVector_V_WasmFuncRef_2 = base_SmallVector_fb147<V<WasmFuncRef>, 2, 8>;

pub type SmallVector_V_Any_8 = base_SmallVector_fb147<V<Any>, 8, 32>;

impl rt::Destroy for SmallVector_V_Any_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_V_Any_8) { SmallVector_V_Any_8::base_dtor_3888b(this) }
}

pub type SmallVector_V_Float64_2 = base_SmallVector_fb147<V<FloatWithBits<64>>, 2, 8>;

pub type SmallVector_V_Word32_2 = base_SmallVector_fb147<V<WordWithBits<32>>, 2, 8>;

pub type SmallVector_V_Word64_2 = base_SmallVector_fb147<V<WordWithBits<64>>, 2, 8>;

pub type SmallVector_DeinterleaveLoadCandidate_8 =
    base_SmallVector_fb147<WasmShuffleAnalyzer_DeinterleaveLoadCandidate, 8, 320>;

pub type SmallVector_DotCandidate_2 = base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 2, 24>;

pub type SmallVector_DotCandidate_4 = base_SmallVector_fb147<WasmShuffleAnalyzer_DotCandidate, 4, 48>;

pub type SmallVector_NarrowShuffleCandidate_4 =
    base_SmallVector_fb147<WasmShuffleAnalyzer_NarrowShuffleCandidate, 4, 112>;

pub type SmallVector_ShuffleWindow_8_c37c = base_SmallVector_cb3a9<WasmShuffleAnalyzer_ShuffleWindow, 8, 128>;

pub type SmallVector_DeinterleaveLoad_8 = base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoad, 8, 128>;

pub type SmallVector_DeinterleaveLoadShuffle_8 =
    base_SmallVector_fb147<WasmShuffleReducer_c6d1_DeinterleaveLoadShuffle, 8, 128>;

pub type SmallVector_Move_16 = base_SmallVector_fb147<ExceptionHandlerTrampolineBuilder_Move, 16, 256>;

impl rt::Destroy for SmallVector_Move_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Move_16) { SmallVector_Move_16::base_dtor_3888b(this) }
}

pub type SmallVector_BasicBlock_ptr_2 = base_SmallVector_fb147<*mut BasicBlock, 2, 16>;

impl rt::Destroy for SmallVector_BasicBlock_ptr_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_BasicBlock_ptr_2) { SmallVector_BasicBlock_ptr_2::base_dtor_3888b(this) }
}

pub type SmallVector_BasicBlock_ptr_8427 = base_SmallVector_cb3a9<*mut BasicBlock, 32, 256>;

pub type SmallVector_ControlNode_ptr_16 = base_SmallVector_fb147<*mut ControlNode, 16, 128>;

impl rt::Destroy for SmallVector_ControlNode_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ControlNode_ptr_16) {
        SmallVector_ControlNode_ptr_16::base_dtor_3888b(this)
    }
}

pub type SmallVector_5b23 = base_SmallVector_cb3a9<*mut InlinedAllocation, 2, 16>;

pub type base_SmallVector_LeafNode_ptr_64_b6966 = base_SmallVector_fb147<*mut KnaMap_i32_i32_4_LeafNode, 64, 512>;

pub type base_SmallVector_TreeNodeBase_ptr_64_d8f32 =
    base_SmallVector_fb147<*mut KnaMap_i32_i32_4_TreeNodeBase, 64, 512>;

pub type base_SmallVector_LeafNode_ptr_64_24642 = base_SmallVector_fb147<*mut KnaMap_i32_i32_LeafNode, 64, 512>;

pub type base_SmallVector_TreeNodeBase_ptr_64_eb64c = base_SmallVector_fb147<*mut KnaMap_i32_i32_TreeNodeBase, 64, 512>;

#[cfg(feature = "unittests")]
pub type base_SmallVector_LeafNode_ptr_64_3618c =
    base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_LeafNode, 64, 512>;

#[cfg(feature = "unittests")]
pub type base_SmallVector_TreeNodeBase_ptr_64_05fec =
    base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase, 64, 512>;

pub type base_SmallVector_LeafNode_ptr_64_b2964 =
    base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, 64, 512>;

pub type base_SmallVector_TreeNodeBase_ptr_64_2ee1f =
    base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, 64, 512>;

pub type base_SmallVector_LeafNode_ptr_64_7c312 = base_SmallVector_fb147<*mut KnaMap_58f6_LeafNode, 64, 512>;

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_7c312 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_7c312) {
        base_SmallVector_LeafNode_ptr_64_7c312::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_TreeNodeBase_ptr_64_fd2e3 = base_SmallVector_fb147<*mut KnaMap_58f6_TreeNodeBase, 64, 512>;

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_fd2e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_fd2e3) {
        base_SmallVector_TreeNodeBase_ptr_64_fd2e3::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_LeafNode_ptr_64_b908c = base_SmallVector_fb147<*mut KnaMap_0f6e_LeafNode, 64, 512>;

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_b908c {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_b908c) {
        base_SmallVector_LeafNode_ptr_64_b908c::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_TreeNodeBase_ptr_64_24358 = base_SmallVector_fb147<*mut KnaMap_0f6e_TreeNodeBase, 64, 512>;

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_24358 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_24358) {
        base_SmallVector_TreeNodeBase_ptr_64_24358::base_dtor_3888b(this)
    }
}

#[cfg(feature = "unittests")]
pub type base_SmallVector_LeafNode_ptr_64_e3e59 =
    base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode, 64, 512>;

#[cfg(feature = "unittests")]
pub type base_SmallVector_TreeNodeBase_ptr_64_f4281 =
    base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase, 64, 512>;

pub type base_SmallVector_LeafNode_ptr_64_007d7 =
    base_SmallVector_fb147<*mut KnaMap_u32_AvailableExpression_LeafNode, 64, 512>;

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_007d7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_007d7) {
        base_SmallVector_LeafNode_ptr_64_007d7::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_TreeNodeBase_ptr_64_02e35 =
    base_SmallVector_fb147<*mut KnaMap_u32_AvailableExpression_TreeNodeBase, 64, 512>;

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_02e35 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_02e35) {
        base_SmallVector_TreeNodeBase_ptr_64_02e35::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_LeafNode_ptr_64_7b5b8 =
    base_SmallVector_fb147<*mut KnaMap_PropertyKey_959f_LeafNode, 64, 512>;

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_7b5b8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_7b5b8) {
        base_SmallVector_LeafNode_ptr_64_7b5b8::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_TreeNodeBase_ptr_64_3a761 =
    base_SmallVector_fb147<*mut KnaMap_PropertyKey_959f_TreeNodeBase, 64, 512>;

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_3a761 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_3a761) {
        base_SmallVector_TreeNodeBase_ptr_64_3a761::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_LeafNode_ptr_64_f7774 =
    base_SmallVector_fb147<*mut KnaMap_ValueNode_ptr_NodeInfo_LeafNode, 64, 512>;

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_f7774 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_f7774) {
        base_SmallVector_LeafNode_ptr_64_f7774::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_TreeNodeBase_ptr_64_d5c1a =
    base_SmallVector_fb147<*mut KnaMap_ValueNode_ptr_NodeInfo_TreeNodeBase, 64, 512>;

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_d5c1a {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_d5c1a) {
        base_SmallVector_TreeNodeBase_ptr_64_d5c1a::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_LeafNode_ptr_64_c9620 =
    base_SmallVector_fb147<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_LeafNode, 64, 512>;

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_c9620 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_c9620) {
        base_SmallVector_LeafNode_ptr_64_c9620::base_dtor_3888b(this)
    }
}

pub type base_SmallVector_TreeNodeBase_ptr_64_f7c3b =
    base_SmallVector_fb147<*mut KnaMap_ValueNode_ptr_ValueNode_ptr_TreeNodeBase, 64, 512>;

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_f7c3b {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_f7c3b) {
        base_SmallVector_TreeNodeBase_ptr_64_f7c3b::base_dtor_3888b(this)
    }
}

impl rt::Destroy for SmallVector_u8_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_8) { SmallVector_u8_8::base_dtor_3888b(this) }
}

pub type SmallVector_ValueNode_ptr_16 = base_SmallVector_fb147<*mut ValueNode, 16, 128>;

impl rt::Destroy for SmallVector_ValueNode_ptr_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueNode_ptr_16) { SmallVector_ValueNode_ptr_16::base_dtor_3888b(this) }
}

pub type SmallVector_ValueNode_ptr_8 = base_SmallVector_fb147<*mut ValueNode, 8, 64>;

impl rt::Destroy for SmallVector_ValueNode_ptr_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueNode_ptr_8) { SmallVector_ValueNode_ptr_8::base_dtor_3888b(this) }
}

pub type SmallVector_CharacterRange_8 = base_SmallVector_fb147<CharacterRange, 8, 64>;

pub type SmallVector_Interval_1_bd67 = base_SmallVector_cb3a9<Interval, 1, 8>;

pub type SmallVector_Tree_ptr_8_76db = base_SmallVector_cb3a9<*mut Tree, 8, 64>;

pub type SmallVector_Value_16_ZoneAllocator_Value = base_SmallVector_cb3a9<Value, 16, 128>;

pub type SmallVector_Value_4_ZoneAllocator_Value = base_SmallVector_cb3a9<Value, 4, 32>;

pub type base_SmallVector_Value_8_9a684 = base_SmallVector_fb147<Value, 8, 64>;

impl rt::Destroy for base_SmallVector_Value_8_9a684 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_Value_8_9a684) {
        base_SmallVector_Value_8_9a684::base_dtor_3888b(this)
    }
}

pub type CallTargetVector = base_SmallVector_fb147<CallTarget, 4, 32>;

impl rt::Destroy for CallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallTargetVector) { CallTargetVector::base_dtor_3888b(this) }
}

pub type base_SmallVector_Value_8_1d1bc = base_SmallVector_fb147<ConstantExpressionInterface_Value, 8, 256>;

impl rt::Destroy for base_SmallVector_Value_8_1d1bc {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_Value_8_1d1bc) {
        base_SmallVector_Value_8_1d1bc::base_dtor_3888b(this)
    }
}

pub type SmallVector_LiftoffRegister_8 = base_SmallVector_fb147<LiftoffRegister, 8, 8>;

pub type SmallVector_Slot_8 = base_SmallVector_fb147<LiftoffStackSlots_Slot, 8, 192>;

pub type SmallVector_LiftoffVarState_be21 = base_SmallVector_cb3a9<LiftoffVarState, 16, 192>;

pub type SmallVector_ValueType_32 = base_SmallVector_fb147<ValueType, 32, 128>;

impl rt::Destroy for SmallVector_ValueType_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueType_32) { SmallVector_ValueType_32::base_dtor_3888b(this) }
}

pub type SmallVector_ValueType_8 = base_SmallVector_fb147<ValueType, 8, 32>;

impl rt::Destroy for SmallVector_ValueType_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_ValueType_8) { SmallVector_ValueType_8::base_dtor_3888b(this) }
}

pub const base_kInlineSize_ff5f3: usize = 8;

pub const base_kInlineSize_d7631: usize = 16;

pub const base_kInlineSize_be768: usize = 2;

pub const base_kInlineSize_ac348: usize = 32;

pub const base_kInlineSize_2d434: usize = 128;

pub const base_kInlineSize_b0ac7: usize = 4;

pub const base_kInlineSize_092cb: usize = 64;

pub const base_kInlineSize_d423a: usize = 1;

pub const base_kInlineSize_ce903: usize = 10;

pub const base_kInlineSize_c63ae: usize = 3;

impl SmallVector_UseCounterFeature_26 {
    pub const base_kInlineSize_0eba9: usize = 26;
}

pub const base_kInlineSize_fe6e9: usize = 5;

impl SmallVector_Node_ptr_19 {
    pub const base_kInlineSize_246c4: usize = 19;
}

impl SmallVector_OpIndex_6 {
    pub const base_kInlineSize_86540: usize = 6;
}

impl<T: Copy, const kSize: usize, const N: usize> base_SmallVector_fb147<T, kSize, N> {
    #[inline]
    pub unsafe fn ctor<const M: usize>(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
    }

    /// Constructs a SmallVector with `size` elements. These elements will be
    /// default-initialized(!), differently to e.g. `std::vector`. If
    /// value-initialization is desired, use the constructor overload with an
    /// explicit `initial_value` instead.
    #[inline(always)]
    pub unsafe fn ctor_usize_T<const M: usize>(this: *mut Self, size: usize, allocator: allocator<T>) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        Self::base_resize_usize_0a733(this, size);
    }

    #[inline(always)]
    pub unsafe fn ctor_usize_T_T<const M: usize>(
        this: *mut Self,
        size: usize,
        initial_value: *const T,
        allocator: allocator<T>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        Self::resize_T(this, size, initial_value);
    }

    #[inline]
    pub unsafe fn base_ctor_T_2eba1<const M: usize>(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        Self::base_op_assign_T_c2471(this, other);
    }

    #[inline]
    pub unsafe fn base_ctor_T_d3893<const M: usize>(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        Self::base_op_assign_T_3ce05::<M>(this, other);
    }

    #[inline]
    pub unsafe fn base_ctor_T_7725f<const M: usize>(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        Self::base_op_assign_T_50da1::<M>(this, other);
    }

    #[inline(always)]
    pub unsafe fn base_ctor_T_T_d881b<const M: usize>(
        this: *mut Self,
        init: initializer_list<T>,
        allocator: allocator<T>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        if init.size() > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, init.size());
        }
        __Cr_uninitialized_move_T_T_T_263_771b5::<T>(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }

    #[inline(always)]
    pub unsafe fn base_ctor_T_T_5ce51<const M: usize>(
        this: *mut Self,
        init: __Cr_span_af3c9<T, *const T>,
        allocator: allocator<T>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        if init.size() > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, init.size());
        }
        __Cr_uninitialized_copy_T_T_T_71_1a273::<T>(init.begin(), init.__Cr_end_const_2c54d(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }

    #[inline]
    pub unsafe fn base_dtor_3888b(this: *mut Self) { Self::base_FreeStorage_974df(this); }

    #[inline]
    pub unsafe fn base_op_assign_T_c2471(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::base_FreeStorage_974df(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            __Cr_uninitialized_copy_T_T_T_71_e50c7::<T>((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            __Cr_copy_T_T_T_128_8e2cf::<T>((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }

    #[inline]
    pub unsafe fn base_op_assign_T_3ce05<const M: usize>(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::base_FreeStorage_974df(this);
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
                size_of::<[i8; N]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::base_reset_to_inline_storage_12dc3::<M>(other);
        this
    }

    #[inline]
    pub unsafe fn base_op_assign_T_50da1<const M: usize>(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::base_FreeStorage_974df(this);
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
                other_size.wrapping_mul(size_of::<T>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::base_reset_to_inline_storage_12dc3::<M>(other);
        this
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { (*this).begin_ }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const T { (*this).begin_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).begin_ }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).end_ }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).end_ }

    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut T> { make_reverse_iterator::<*mut T>((*this).end_) }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut T> { make_reverse_iterator::<*mut T>((*this).begin_) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { (*this).begin_.add(0) }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut T { (*this).end_.offset(-1) }

    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut T { (*this).begin_.add(index) }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut T { (*this).begin_.add(index) }

    #[inline]
    pub unsafe fn at_const(this: *const Self, index: usize) -> *const T { (*this).begin_.add(index) }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const T { Self::at_const(this, index) }

    #[inline]
    pub unsafe fn base_emplace_back_T_219_b70d1(this: *mut Self, args: *mut T) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::base_grow_and_emplace_back_T_355_81dbd(this, args);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_68b5d(this, args);
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: T) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_68b5d(this, &raw mut x);
    }

    #[inline]
    pub unsafe fn base_pop_back_usize_7af63(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut T, value: *const T) -> *mut T {
        Self::insert_usize(this, pos, 1, value)
    }

    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, mut pos: *mut T, count: usize, value: *const T) -> *mut T {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_0a733(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<T>(pos, old_end, (*this).end_);
        fill_n_T_usize_T_67::<T>(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn base_insert_T_T_T_255_82bd3(
        this: *mut Self,
        mut pos: *mut T,
        begin: *const T,
        end: *const T,
    ) -> *mut T {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = __Cr_distance_T_T_73_8171f::<T>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_0a733(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<T>(pos, old_end, (*this).end_);
        __Cr_copy_T_T_T_128_abaf9::<T>(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn base_insert_T_T_T_255_2b079(
        this: *mut Self,
        mut pos: *mut T,
        begin: __wrap_iter<*mut T>,
        end: __wrap_iter<*mut T>,
    ) -> *mut T {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = __Cr_distance_T_T_73_d2a2d::<T>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_0a733(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<T>(pos, old_end, (*this).end_);
        __Cr_copy_T_T_T_128_b6f65::<T>(begin, end, pos);
        pos
    }

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will not be default-initialized,
    /// (meaning the objects will only be allocated, not constructed.)
    /// This is only valid if `T` is an implicit lifetime type.
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        (*this).end_ = (*this).begin_.add(new_size);
    }

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will be default-initialized.
    #[inline]
    pub unsafe fn base_resize_usize_0a733(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn resize_T(this: *mut Self, new_size: usize, initial_value: *const T) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill::<T>((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn base_reserve_usize_1a041(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_capacity);
        }
    }

    /// Clear without reverting back to inline storage.
    #[inline]
    pub unsafe fn base_clear_85319(this: *mut Self) { (*this).end_ = (*this).begin_; }

    /// Grows the backing store by a factor of two. Returns the new end of the used
    /// storage (this reduces binary size).
    #[inline(never)]
    pub unsafe fn base_Grow_afb2b(this: *mut Self) { Self::base_Grow_usize_1e227(this, 0); }

    #[inline(always)]
    pub unsafe fn base_emplace_back_unchecked_T_348_68b5d(this: *mut Self, args: *mut T) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut T, *args);
    }

    #[inline(never)]
    pub unsafe fn base_grow_and_emplace_back_T_355_81dbd(this: *mut Self, args: *mut T) {
        Self::base_Grow_afb2b(this);
        Self::base_emplace_back_unchecked_T_348_68b5d(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: T) {
        Self::base_Grow_afb2b(this);
        Self::base_emplace_back_unchecked_T_348_68b5d(this, &raw mut x);
    }

    /// Grows the backing store by a factor of two, and at least to {min_capacity}.
    #[inline(never)]
    pub unsafe fn base_Grow_usize_1e227(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_T_T_T_263_ec7d7::<T>((*this).begin_, (*this).end_, new_storage);
        Self::base_FreeStorage_974df(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut T {
        allocator::<T>::__Cr_allocate_usize_4c8a3(this as *mut allocator<T>, number_of_elements)
    }

    /// Mostly there is nothing to do, so the test isn't worth a call.
    #[inline(always)]
    pub unsafe fn base_FreeStorage_974df(this: *mut Self) {
        if Self::is_big(this) {
            Self::base_FreeStorageSlow_af32d(this);
        }
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorageSlow_af32d(this: *mut Self) {
        if Self::is_big(this) {
            allocator::<T>::__Cr_deallocate_T_usize_9d1a1(
                this as *mut allocator<T>,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }

    /// Clear and go back to inline storage. Dynamic storage is *not* freed. For
    /// internal use only.
    #[inline]
    pub unsafe fn base_reset_to_inline_storage_12dc3<const M: usize>(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
    }

    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const T != Self::inline_storage_begin_const(this)
    }

    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut T { &raw mut (*this).inline_storage_ as *mut T }

    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const T {
        &raw const (*this).inline_storage_ as *const T
    }
}

impl<T: Copy, const kSize: usize, const N: usize> base_SmallVector_cb3a9<T, kSize, N> {
    #[inline]
    pub unsafe fn ctor<const M: usize>(this: *mut Self, allocator: ZoneAllocator<T>) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { (*this).begin_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).begin_ }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).end_ }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).end_ }

    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut T> { make_reverse_iterator::<*mut T>((*this).end_) }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut T> { make_reverse_iterator::<*mut T>((*this).begin_) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut T { (*this).end_.offset(-1) }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const T { (*this).end_.offset(-1) }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut T { (*this).begin_.add(index) }

    #[inline]
    pub unsafe fn base_emplace_back_T_219_08e09(this: *mut Self, args: *mut T) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::base_grow_and_emplace_back_T_355_b1c5f(this, args);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_eeb95(this, args);
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: T) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_eeb95(this, &raw mut x);
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        (*this).end_ = (*this).begin_.add(new_size);
    }

    #[inline]
    pub unsafe fn base_resize_usize_a7c51(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        (*this).end_ = new_end;
    }

    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }

    #[inline(always)]
    pub unsafe fn base_emplace_back_unchecked_T_348_eeb95(this: *mut Self, args: *mut T) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut T, *args);
    }

    #[inline(never)]
    pub unsafe fn base_grow_and_emplace_back_T_355_b1c5f(this: *mut Self, args: *mut T) {
        Self::Grow(this);
        Self::base_emplace_back_unchecked_T_348_eeb95(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: T) {
        Self::Grow(this);
        Self::base_emplace_back_unchecked_T_348_eeb95(this, &raw mut x);
    }

    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_T_T_T_263_ec7d7::<T>((*this).begin_, (*this).end_, new_storage);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut T {
        ZoneAllocator::<T>::allocate(&raw mut (*this).allocator_, number_of_elements)
    }

    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const T != Self::inline_storage_begin_const(this)
    }

    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut T { &raw mut (*this).inline_storage_ as *mut T }

    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const T {
        &raw const (*this).inline_storage_ as *const T
    }
}

impl<T: Copy> base_SmallVector_fb147<WasmDecoder_DecodeLocals_DecodedLocalEntry<T>, 8, 64> {
    #[inline(always)]
    pub unsafe fn ctor_usize_allocator_DecodedLocalEntry_ref(
        this: *mut Self,
        size: usize,
        allocator: allocator<WasmDecoder_DecodeLocals_DecodedLocalEntry<T>>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ff5f3);
        Self::base_resize_usize_f4a35(this, size);
    }

    #[inline]
    pub unsafe fn base_resize_usize_f4a35(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct::<T>((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_bool_32_ZoneBoolAllocator {
    #[inline(always)]
    pub unsafe fn ctor_usize_ZoneBoolAllocator_ref(this: *mut Self, size: usize, allocator: ZoneAllocator<bool>) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ac348);
        Self::base_resize_usize_a7c51(this, size);
    }
}

#[cfg(feature = "unittests")]
impl<const kSize: usize, const N: usize> base_SmallVector_fb147<ImplicitLifetimeNonTrivialConstructor, kSize, N> {
    #[inline(always)]
    pub unsafe fn ctor_usize_allocator_7622_ref<const M: usize>(
        this: *mut Self,
        size: usize,
        allocator: allocator<ImplicitLifetimeNonTrivialConstructor>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        Self::base_resize_usize_8f29d(this, size);
    }

    #[inline]
    pub unsafe fn base_resize_usize_8f29d(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_9030((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl<const kSize: usize, const N: usize> base_SmallVector_fb147<OpIndex, kSize, N> {
    #[inline(always)]
    pub unsafe fn ctor_usize_allocator_OpIndex_ref<const M: usize>(
        this: *mut Self,
        size: usize,
        allocator: allocator<OpIndex>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        Self::base_resize_usize_32333(this, size);
    }

    #[inline]
    pub unsafe fn base_resize_usize_32333(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_OpIndex_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_OpIndex_16_ZoneAllocator_OpIndex {
    #[inline(always)]
    pub unsafe fn ctor_usize_ZoneAllocator_OpIndex_ref(
        this: *mut Self,
        size: usize,
        allocator: ZoneAllocator<OpIndex>,
    ) {
        (*this).allocator_ = allocator;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_d7631);
        Self::base_resize_usize_56696(this, size);
    }

    #[inline]
    pub unsafe fn base_resize_usize_56696(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_OpIndex_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_ValueType_8 {
    #[inline(always)]
    pub unsafe fn ctor_usize_allocator_ValueType_ref(this: *mut Self, size: usize, allocator: allocator<ValueType>) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ff5f3);
        Self::base_resize_usize_e9f3f(this, size);
    }
}

impl SmallVector_ShuffleWindow_8_c37c {
    #[inline]
    pub unsafe fn ctor_SmallVector_ShuffleWindow_8_c37c_ref(this: *mut Self, other: *const Self) {
        (*this).allocator_ = (*other).allocator_;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ff5f3);
        Self::op_assign_SmallVector_ShuffleWindow_8_c37c_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_SmallVector_ShuffleWindow_8_c37c_ref(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            __Cr_uninitialized_copy_T_T_T_71_e50c7::<WasmShuffleAnalyzer_ShuffleWindow>(
                (*other).begin_,
                (*other).end_,
                (*this).begin_,
            );
        } else {
            __Cr_copy_T_T_T_128_5be59::<WasmShuffleAnalyzer_ShuffleWindow, 10>(
                (*other).begin_,
                (*other).end_,
                (*this).begin_,
            );
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_8e18 {
    #[inline]
    pub unsafe fn ctor_SmallVector_8e18_ref(this: *mut Self, other: *mut Self) {
        (*this).allocator_ = (*other).allocator_;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ff5f3);
        Self::op_assign(this, other);
    }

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
            let to_move = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__4720((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                __Cr_uninitialized_move_T_T_T_263_ec7d7::<tuple_ValueNode_ptr_i32>(
                    (*other).begin_.offset(to_move),
                    (*other).end_,
                    (*this).begin_.offset(to_move),
                );
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::base_reset_to_inline_storage_ef7a3(other);
        this
    }

    #[inline]
    pub unsafe fn base_reset_to_inline_storage_ef7a3(this: *mut Self) {
        if !Self::is_big(this) {}
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ff5f3);
    }
}

impl SmallVector_FrameSummary_3 {
    #[inline]
    pub unsafe fn ctor_SmallVector_FrameSummary_3_ref(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_c63ae);
        Self::op_assign_SmallVector_FrameSummary_3_ref(this, other);
    }

    #[inline]
    pub unsafe fn base_dtor_2cf46(this: *mut Self) { Self::base_FreeStorage_75899(this); }

    #[inline]
    pub unsafe fn op_assign_SmallVector_FrameSummary_3_ref(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::base_FreeStorage_75899(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__FrameSummary_ptr_23cb((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                __Cr_uninitialized_move_T_T_T_263_ec7d7::<FrameSummary>(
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
        Self::base_reset_to_inline_storage_e9e33(other);
        this
    }

    #[inline]
    pub unsafe fn push_back_FrameSummary(this: *mut Self, x: *mut FrameSummary) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back_FrameSummary(this, &mut rt::scoped(*x).0);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_68b5d(this, x);
    }

    #[inline]
    pub unsafe fn base_clear_d3e4b(this: *mut Self) {
        destroy_FrameSummary_ptr((*this).begin_, (*this).end_);
        (*this).end_ = (*this).begin_;
    }

    #[inline(never)]
    pub unsafe fn base_Grow_b54a3(this: *mut Self) { Self::base_Grow_usize_4e98a(this, 0); }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_FrameSummary(this: *mut Self, x: *mut FrameSummary) {
        Self::base_Grow_b54a3(this);
        Self::base_emplace_back_unchecked_T_348_68b5d(this, x);
    }

    #[inline(never)]
    pub unsafe fn base_Grow_usize_4e98a(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_T_T_T_263_ec7d7::<FrameSummary>((*this).begin_, (*this).end_, new_storage);
        Self::base_FreeStorage_75899(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline(always)]
    pub unsafe fn base_FreeStorage_75899(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::base_FreeStorageSlow_c181e(this);
        }
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorageSlow_c181e(this: *mut Self) {
        destroy_FrameSummary_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator::<FrameSummary>::__Cr_deallocate_T_usize_9d1a1(
                this as *mut allocator<FrameSummary>,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn base_reset_to_inline_storage_e9e33(this: *mut Self) {
        if !Self::is_big(this) {
            destroy_FrameSummary_ptr((*this).begin_, (*this).end_);
        }
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_c63ae);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn ctor_SmallVector_LiftoffVarState_be21_ref(this: *mut Self, other: *mut Self) {
        (*this).allocator_ = (*other).allocator_;
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_d7631);
        Self::base_op_assign_SmallVector_LiftoffVarState_be21_ref_ffe73(this, other);
    }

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
            __Cr_uninitialized_copy_T_T_T_71_e50c7::<LiftoffVarState>((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            __Cr_copy_T_T_T_128_8e2cf::<LiftoffVarState>((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }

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
        Self::base_reset_to_inline_storage_cb395(other);
        this
    }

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
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator<LiftoffVarState> { (*this).allocator_ }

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

    #[inline]
    pub unsafe fn base_reset_to_inline_storage_cb395(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_d7631);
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
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_c63ae);
        if init.size() > Self::capacity(this) {
            Self::base_Grow_usize_49d7f(this, init.size());
        }
        __Cr_uninitialized_move_T_T_T_263_771b5::<pair<InstanceType, MapRef>>(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }

    #[inline]
    pub unsafe fn base_dtor_5d24f(this: *mut Self) { Self::base_FreeStorage_38a43(this); }

    #[inline]
    pub unsafe fn op_assign_SmallVector_pair_InstanceType_MapRef_3_ref(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::base_FreeStorage_38a43(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            __Cr_move__T_T_T_118_c728d::<InstanceType, MapRef>(
                (*other).begin_,
                (*other).begin_.offset(to_move),
                (*this).begin_,
            );
            if (*other).begin_.offset(to_move) < (*other).end_ {
                __Cr_uninitialized_move_T_T_T_263_ec7d7::<pair<InstanceType, MapRef>>(
                    (*other).begin_.offset(to_move),
                    (*other).end_,
                    (*this).begin_.offset(to_move),
                );
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::base_reset_to_inline_storage_53601(other);
        this
    }

    #[inline(never)]
    pub unsafe fn base_Grow_usize_49d7f(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        __Cr_uninitialized_move_T_T_T_263_ec7d7::<pair<InstanceType, MapRef>>(
            (*this).begin_,
            (*this).end_,
            new_storage,
        );
        Self::base_FreeStorage_38a43(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline(always)]
    pub unsafe fn base_FreeStorage_38a43(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::base_FreeStorageSlow_af32d(this);
        }
    }

    #[inline]
    pub unsafe fn base_reset_to_inline_storage_53601(this: *mut Self) {
        if !Self::is_big(this) {}
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_c63ae);
    }
}

#[cfg(feature = "unittests")]
impl<const kSize: usize, const N: usize> base_SmallVector_fb147<NonTrivial_i32, kSize, N> {
    #[inline(always)]
    pub unsafe fn ctor_span_const_NonTrivial_i32<const M: usize>(
        this: *mut Self,
        init: __Cr_span_af3c9<NonTrivial_i32, *const NonTrivial_i32>,
        allocator: allocator<NonTrivial_i32>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
        if init.size() > Self::capacity(this) {
            Self::base_Grow_usize_87519(this, init.size());
        }
        uninitialized_copy_d539(init.begin(), init.__Cr_end_const_2c54d(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }

    #[inline]
    pub unsafe fn base_dtor_835f5(this: *mut Self) { Self::base_FreeStorage_3571b(this); }

    #[inline]
    pub unsafe fn base_op_assign_T_d1e65(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::base_FreeStorage_3571b(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_c1fb((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            let to_copy = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            copy_1018((*other).begin_, (*other).begin_.offset(to_copy), (*this).begin_);
            if (*other).begin_.offset(to_copy) < (*other).end_ {
                uninitialized_copy_c1fb((*other).begin_.offset(to_copy), (*other).end_, (*this).begin_.offset(to_copy));
            } else {
                destroy_n_NonTrivial_i32_ptr_usize(
                    (*this).begin_.offset(to_copy),
                    Self::size(this).wrapping_sub(to_copy as usize),
                );
            }
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }

    #[inline]
    pub unsafe fn base_op_assign_T_fa7a7<const M: usize>(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::base_FreeStorage_3571b(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__49fa((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                uninitialized_move_f2a0((*other).begin_.offset(to_move), (*other).end_, (*this).begin_.offset(to_move));
            } else {
                destroy_n_NonTrivial_i32_ptr_usize(
                    (*this).begin_.offset(to_move),
                    Self::size(this).wrapping_sub(to_move as usize),
                );
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::base_reset_to_inline_storage_2740b::<M>(other);
        this
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref_219(this: *mut Self, args: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32_ref_355(this, args);
            return;
        }
        Self::emplace_back_unchecked_i32_ref_348(this, args);
    }

    #[inline]
    pub unsafe fn push_back_NonTrivial_i32(this: *mut Self, x: *mut NonTrivial_i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back_NonTrivial_i32(
                this,
                &mut rt::scoped(NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(x)).0,
            );
            return;
        }
        Self::emplace_back_unchecked_NonTrivial_i32_ref(this, x);
    }

    #[inline]
    pub unsafe fn base_pop_back_usize_5f851(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        destroy_n_NonTrivial_i32_ptr_usize((*this).end_, count);
    }

    #[inline]
    pub unsafe fn insert_NonTrivial_i32_ptr_NonTrivial_i32_ref(
        this: *mut Self,
        pos: *mut NonTrivial_i32,
        value: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        Self::insert_NonTrivial_i32_ptr_usize_NonTrivial_i32_ref(this, pos, 1, value)
    }

    #[inline]
    pub unsafe fn insert_NonTrivial_i32_ptr_usize_NonTrivial_i32_ref(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        count: usize,
        value: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_ffa9d(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        fill_n_e446(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_NonTrivial_i32_ptr_NonTrivial_i32_ptr_NonTrivia(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        begin: *const NonTrivial_i32,
        end: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = __Cr_distance_T_T_73_8171f::<NonTrivial_i32>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_ffa9d(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        copy_aa30(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_NonTrivial_i32_ptr___wrap_iter_NonTrivial_i32_p(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        begin: __wrap_iter<*mut NonTrivial_i32>,
        end: __wrap_iter<*mut NonTrivial_i32>,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = __Cr_distance_T_T_73_d2a2d::<NonTrivial_i32>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_ffa9d(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        copy_27d7(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_NonTrivial_i32_ptr_initializer_list_NonTrivial_(
        this: *mut Self,
        pos: *mut NonTrivial_i32,
        values: initializer_list<NonTrivial_i32>,
    ) -> *mut NonTrivial_i32 {
        Self::insert_NonTrivial_i32_ptr_NonTrivial_i32_ptr_NonTrivia(
            this,
            pos,
            __Cr_begin_T_42_2d1ad::<NonTrivial_i32>(values),
            __Cr_end_T_57_dd621::<NonTrivial_i32>(values),
        )
    }

    #[inline]
    pub unsafe fn erase_NonTrivial_i32_ptr(
        this: *mut Self,
        erase_start: *mut NonTrivial_i32,
        erase_end: *mut NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let new_end = move__49fa(erase_end, (*this).end_, erase_start);
        destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        (*this).end_ = new_end;
        erase_start
    }

    #[inline]
    pub unsafe fn base_resize_usize_ffa9d(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_87519(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_NonTrivial_i32_ptr((*this).end_, new_end);
        } else {
            destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn resize_NonTrivial_i32_ref(this: *mut Self, new_size: usize, initial_value: *const NonTrivial_i32) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_87519(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_2e3e((*this).end_, new_end, initial_value);
        } else {
            destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn base_reserve_usize_8c839(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::base_Grow_usize_87519(this, new_capacity);
        }
    }

    #[inline]
    pub unsafe fn base_clear_70ba7(this: *mut Self) {
        destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        (*this).end_ = (*this).begin_;
    }

    #[inline(never)]
    pub unsafe fn base_Grow_a0d2f(this: *mut Self) { Self::base_Grow_usize_87519(this, 0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32_ref_348(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut NonTrivial_i32, NonTrivial_i32::new_i32_ref(*args));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_NonTrivial_i32_ref(this: *mut Self, args: *mut NonTrivial_i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut NonTrivial_i32, NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(args));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32_ref_355(this: *mut Self, args: *mut i32) {
        Self::base_Grow_a0d2f(this);
        Self::emplace_back_unchecked_i32_ref_348(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_NonTrivial_i32(this: *mut Self, x: *mut NonTrivial_i32) {
        Self::base_Grow_a0d2f(this);
        Self::emplace_back_unchecked_NonTrivial_i32_ref(this, x);
    }

    #[inline(never)]
    pub unsafe fn base_Grow_usize_87519(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f2a0((*this).begin_, (*this).end_, new_storage);
        Self::base_FreeStorage_3571b(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline(always)]
    pub unsafe fn base_FreeStorage_3571b(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::base_FreeStorageSlow_bcdbd(this);
        }
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorageSlow_bcdbd(this: *mut Self) {
        destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator::<NonTrivial_i32>::__Cr_deallocate_T_usize_9d1a1(
                this as *mut allocator<NonTrivial_i32>,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }

    #[inline]
    pub unsafe fn base_reset_to_inline_storage_2740b<const M: usize>(this: *mut Self) {
        if !Self::is_big(this) {
            destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        }
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(M);
    }
}

impl SmallVector_ScriptData_2 {
    #[inline]
    pub unsafe fn base_dtor_49036(this: *mut Self) { Self::base_FreeStorage_a3ff6(this); }

    #[inline]
    pub unsafe fn push_back_ScriptData(this: *mut Self, mut x: WasmEngine_LogOutstandingCodesForIsolate_ScriptData) {
        let _x = rt::guard(&raw mut x);
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back_ScriptData(
                this,
                WasmEngine_LogOutstandingCodesForIsolate_ScriptData::new(&raw mut x),
            );
            return;
        }
        Self::emplace_back_unchecked_ScriptData(this, &raw mut x);
    }

    #[inline(never)]
    pub unsafe fn base_Grow_b7177(this: *mut Self) { Self::base_Grow_usize_c096d(this, 0); }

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

    #[inline(never)]
    pub unsafe fn grow_and_push_back_ScriptData(
        this: *mut Self,
        mut x: WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    ) {
        let _x = rt::guard(&raw mut x);
        Self::base_Grow_b7177(this);
        Self::emplace_back_unchecked_ScriptData(this, &raw mut x);
    }

    #[inline(never)]
    pub unsafe fn base_Grow_usize_c096d(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_ScriptData_ptr_ScriptData_ptr((*this).begin_, (*this).end_, new_storage);
        Self::base_FreeStorage_a3ff6(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline(always)]
    pub unsafe fn base_FreeStorage_a3ff6(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::base_FreeStorageSlow_4d672(this);
        }
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorageSlow_4d672(this: *mut Self) {
        destroy_ScriptData_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator::<WasmEngine_LogOutstandingCodesForIsolate_ScriptData>::__Cr_deallocate_T_usize_9d1a1(
                this as *mut allocator<WasmEngine_LogOutstandingCodesForIsolate_ScriptData>,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_TranslatedFrame_3 {
    #[inline]
    pub unsafe fn base_dtor_be05c(this: *mut Self) { Self::base_FreeStorage_a0f82(this); }

    #[inline]
    pub unsafe fn push_back_TranslatedFrame(this: *mut Self, x: *mut TranslatedFrame) {
        if (*this).end_ == (*this).end_of_storage_ {
            {
                rt::temp!(t_1, TranslatedFrame);
                TranslatedFrame::ctor(t_1.p(), x);
                Self::grow_and_push_back_TranslatedFrame(this, t_1.live());
            }
            return;
        }
        Self::emplace_back_unchecked_TranslatedFrame(this, x);
    }

    #[inline]
    pub unsafe fn base_reserve_usize_ea7f2(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::base_Grow_usize_19550(this, new_capacity);
        }
    }

    #[inline(never)]
    pub unsafe fn base_Grow_c7f9d(this: *mut Self) { Self::base_Grow_usize_19550(this, 0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TranslatedFrame(this: *mut Self, args: *mut TranslatedFrame) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        TranslatedFrame::ctor(storage as *mut TranslatedFrame, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_TranslatedFrame(this: *mut Self, x: *mut TranslatedFrame) {
        Self::base_Grow_c7f9d(this);
        Self::emplace_back_unchecked_TranslatedFrame(this, x);
    }

    #[inline(never)]
    pub unsafe fn base_Grow_usize_19550(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_0aff((*this).begin_, (*this).end_, new_storage);
        Self::base_FreeStorage_a0f82(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline(always)]
    pub unsafe fn base_FreeStorage_a0f82(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::base_FreeStorageSlow_987e5(this);
        }
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorageSlow_987e5(this: *mut Self) {
        destroy_TranslatedFrame_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator::<TranslatedFrame>::__Cr_deallocate_T_usize_9d1a1(
                this as *mut allocator<TranslatedFrame>,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Move_16 {
    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilder_Move> {
        make_reverse_iterator::<*mut ExceptionHandlerTrampolineBuilder_Move>((*this).end_)
    }

    #[inline]
    pub unsafe fn rend_const(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilder_Move> {
        make_reverse_iterator::<*mut ExceptionHandlerTrampolineBuilder_Move>((*this).begin_)
    }

    #[inline]
    pub unsafe fn emplace_back_35a5(this: *mut Self, args: *const ValueLocation, args_2: *mut *mut ValueNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_5034(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_0dda(this, args, args_2);
    }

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

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_5034(this: *mut Self, args: *const ValueLocation, args_2: *mut *mut ValueNode) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_0dda(this, args, args_2);
    }
}

impl SmallVector_i32_64 {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const i32 { (*this).end_.offset(-1) }
}

impl SmallVector_MapRef_2_ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const MapRef { (*this).begin_.add(index) }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const MapRef { Self::at(this, index) }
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

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_usize_ref_usize(this: *mut Self, args: *mut usize, args_2: *mut usize) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut AddressRegion, AddressRegion::new_usize(*args, *args_2));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_usize_ref_usize(this: *mut Self, args: *mut usize, args_2: *mut usize) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_usize_ref_usize(this, args, args_2);
    }
}

impl<T: Copy> base_SmallVector_fb147<DirectHandleUnchecked<T>, 8, 64> {
    #[inline]
    pub unsafe fn base_emplace_back_T_219_ecff9(this: *mut Self, args: *mut DirectHandle<T>) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::base_grow_and_emplace_back_T_355_bbb21(this, args);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_296f7(this, args);
    }

    #[inline(always)]
    pub unsafe fn base_emplace_back_unchecked_T_348_296f7(this: *mut Self, args: *mut DirectHandle<T>) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut DirectHandleUnchecked<T>, DirectHandleUnchecked::<T>::new_T(*args));
    }

    #[inline(never)]
    pub unsafe fn base_grow_and_emplace_back_T_355_bbb21(this: *mut Self, args: *mut DirectHandle<T>) {
        Self::base_Grow_afb2b(this);
        Self::base_emplace_back_unchecked_T_348_296f7(this, args);
    }
}

impl SmallVector_DirectHandleUnchecked_Object_8 {
    #[inline]
    pub unsafe fn emplace_back_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle<String_>) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_DirectHandle_String__ref(this, args);
            return;
        }
        Self::emplace_back_unchecked_DirectHandle_String__ref(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle<String_>) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(
            storage as *mut DirectHandleUnchecked<Object>,
            DirectHandleUnchecked::<Object>::new_T(DirectHandle::<Object>::new_T_669::<String_>(*args)),
        );
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_DirectHandle_String__ref(this: *mut Self, args: *mut DirectHandle<String_>) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_DirectHandle_String__ref(this, args);
    }
}

impl SmallVector_Handle_Object_128 {
    #[inline]
    pub unsafe fn base_emplace_back_T_219_5c1ff<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::base_grow_and_emplace_back_T_355_f5ca9::<T>(this, args);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_28131::<T>(this, args);
    }

    #[inline(always)]
    pub unsafe fn base_emplace_back_unchecked_T_348_28131<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Handle<Object>, Handle::<Object>::new_T_172::<T>(*args));
    }

    #[inline(never)]
    pub unsafe fn base_grow_and_emplace_back_T_355_f5ca9<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        Self::base_Grow_afb2b(this);
        Self::base_emplace_back_unchecked_T_348_28131::<T>(this, args);
    }
}

impl SmallVector_JsonProperty_32 {
    #[inline]
    pub unsafe fn emplace_back_JsonString_ref_Handle_Object_ref(
        this: *mut Self,
        args: *const JsonString,
        args_2: *mut Handle<Object>,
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

    #[inline]
    pub unsafe fn base_resize_usize_bca72(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_JsonProperty_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_JsonString_ref_Handle_Object_ref(
        this: *mut Self,
        args: *const JsonString,
        args_2: *mut Handle<Object>,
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

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_JsonString_ref_Handle_Object_ref(
        this: *mut Self,
        args: *const JsonString,
        args_2: *mut Handle<Object>,
    ) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_JsonString_ref_Handle_Object_ref(this, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_JsonString(this: *mut Self, args: *mut JsonString) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_JsonString(this, args);
    }
}

impl SmallVector_Node_ptr_2 {
    #[inline]
    pub unsafe fn emplace_back_TNode_Boolean(this: *mut Self, args: *mut TNode<Boolean>) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_TNode_Boolean(this, args);
            return;
        }
        Self::emplace_back_unchecked_TNode_Boolean(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TNode_Boolean(this: *mut Self, args: *mut TNode<Boolean>) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Node, (*args).to_Node_ptr());
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_TNode_Boolean(this: *mut Self, args: *mut TNode<Boolean>) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_TNode_Boolean(this, args);
    }
}

impl SmallVector_OpIndex_4_ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn base_emplace_back_T_219_cc30f<T: Copy>(this: *mut Self, args: *mut V<T>) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::base_grow_and_emplace_back_T_355_3e6fd::<T>(this, args);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_4f01d::<T>(this, args);
    }

    #[inline(always)]
    pub unsafe fn base_emplace_back_unchecked_T_348_4f01d<T: Copy>(this: *mut Self, args: *mut V<T>) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut OpIndex, (*args).base);
    }

    #[inline(never)]
    pub unsafe fn base_grow_and_emplace_back_T_355_3e6fd<T: Copy>(this: *mut Self, args: *mut V<T>) {
        Self::Grow(this);
        Self::base_emplace_back_unchecked_T_348_4f01d::<T>(this, args);
    }
}

impl SmallVector_Case_16 {
    #[inline]
    pub unsafe fn emplace_back_i32_ref_Block_ptr_ref_BranchHint_ref_219(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32_ref_Block_ptr_ref_BranchHint_ref_355(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_i32_ref_Block_ptr_ref_BranchHint_ref_348(this, args, args_2, args_3);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32_ref_Block_ptr_ref_BranchHint_ref_348(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut SwitchOp_Case, SwitchOp_Case::new(*args, *args_2, *args_3));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32_ref_Block_ptr_ref_BranchHint_ref_355(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_i32_ref_Block_ptr_ref_BranchHint_ref_348(this, args, args_2, args_3);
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

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_u32_ref_Block_ptr_BranchHint_ref(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        Self::base_Grow_afb2b(this);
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

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_Kind_ref_7758(
        this: *mut Self,
        args: *mut Simd128LoadPairDeinterleaveOp_Kind,
        args_2: *const LoadOp,
        args_3: *const LoadOp,
        args_4: *const Simd128ShuffleOp,
        args_5: *const Simd128ShuffleOp,
    ) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_Kind_ref_f462(this, args, args_2, args_3, args_4, args_5);
    }
}

impl SmallVector_DotCandidate_2 {
    #[inline]
    pub unsafe fn emplace_back_OpIndex_V_Simd128_V_Simd128(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V<WordWithBits<128>>,
        args_3: *mut V<WordWithBits<128>>,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_OpIndex_V_Simd128_V_Simd128(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_OpIndex_V_Simd128_V_Simd128(this, args, args_2, args_3);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_OpIndex_V_Simd128_V_Simd128(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V<WordWithBits<128>>,
        args_3: *mut V<WordWithBits<128>>,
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

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_OpIndex_V_Simd128_V_Simd128(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V<WordWithBits<128>>,
        args_3: *mut V<WordWithBits<128>>,
    ) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_OpIndex_V_Simd128_V_Simd128(this, args, args_2, args_3);
    }
}

impl SmallVector_Tree_ptr_8_76db {
    #[inline]
    pub unsafe fn base_emplace_back_T_219_3beb1<T: Copy>(this: *mut Self, args: *mut *mut T) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::base_grow_and_emplace_back_T_355_3e221::<T>(this, args);
            return;
        }
        Self::base_emplace_back_unchecked_T_348_e2403::<T>(this, args);
    }

    #[inline(always)]
    pub unsafe fn base_emplace_back_unchecked_T_348_e2403<T: Copy>(this: *mut Self, args: *mut *mut T) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut Tree, *args as *mut Tree);
    }

    #[inline(never)]
    pub unsafe fn base_grow_and_emplace_back_T_355_3e221<T: Copy>(this: *mut Self, args: *mut *mut T) {
        Self::Grow(this);
        Self::base_emplace_back_unchecked_T_348_e2403::<T>(this, args);
    }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn emplace_back_u32_ref(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_u32_ref(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_u32_ref(this, args, args_2);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32_ref(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut CallTarget, {
            let mut v_2 = rt::room!(CallTarget);
            v_2.function_index = *args;
            v_2.call_frequency_percent = *args_2;
            v_2
        });
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_u32_ref(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_u32_ref(this, args, args_2);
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

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_db90(
        this: *mut Self,
        args: *const LiftoffVarState,
        args_2: *mut u32,
        args_3: *mut RegPairHalf,
        args_4: *mut i32,
    ) {
        Self::base_Grow_afb2b(this);
        Self::emplace_back_unchecked_5cd6(this, args, args_2, args_3, args_4);
    }
}

impl SmallVector_LiftoffVarState_be21 {
    #[inline]
    pub unsafe fn emplace_back_ValueKind_ref_i32_ref_219(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ValueKind_ref_i32_ref_355(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_ValueKind_ref_i32_ref_348(this, args, args_2);
    }

    #[inline]
    pub unsafe fn emplace_back_ValueKind_ref_LiftoffRegister_ref_i32_ref_219(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_ValueKind_ref_LiftoffRegister_ref_i32_ref_355(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_ValueKind_ref_LiftoffRegister_ref_i32_ref_348(this, args, args_2, args_3);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueKind_ref_i32_ref_348(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut i32,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new(*args, *args_2));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ValueKind_ref_LiftoffRegister_ref_i32_ref_348(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new_LiftoffRegister(*args, *args_2, *args_3));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ValueKind_ref_i32_ref_355(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut i32,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueKind_ref_i32_ref_348(this, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ValueKind_ref_LiftoffRegister_ref_i32_ref_355(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut LiftoffRegister,
        args_3: *mut i32,
    ) {
        Self::Grow(this);
        Self::emplace_back_unchecked_ValueKind_ref_LiftoffRegister_ref_i32_ref_348(this, args, args_2, args_3);
    }
}

impl SmallVector_Vector_const_u8_16 {
    #[inline]
    pub unsafe fn insert_Vector_const_u8_ptr_Vector_const_u8_ref(
        this: *mut Self,
        pos: *mut base_Vector_d161b<u8>,
        value: *const base_Vector_d161b<u8>,
    ) -> *mut base_Vector_d161b<u8> {
        Self::insert_Vector_const_u8_ptr_usize_Vector_const_u8_ref(this, pos, 1, value)
    }

    #[inline]
    pub unsafe fn insert_Vector_const_u8_ptr_usize_Vector_const_u8_ref(
        this: *mut Self,
        mut pos: *mut base_Vector_d161b<u8>,
        count: usize,
        value: *const base_Vector_d161b<u8>,
    ) -> *mut base_Vector_d161b<u8> {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_c4cfc(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<base_Vector_d161b<u8>>(pos, old_end, (*this).end_);
        fill_n_T_usize_T_67::<base_Vector_d161b<u8>>(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn base_resize_usize_c4cfc(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Vector_const_u8_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_OpIndex_16 {
    #[inline]
    pub unsafe fn insert_OpIndex_ptr(
        this: *mut Self,
        mut pos: *mut OpIndex,
        count: usize,
        value: *const OpIndex,
    ) -> *mut OpIndex {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_32333(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<OpIndex>(pos, old_end, (*this).end_);
        fill_n_T_usize_T_67::<OpIndex>(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_V_Object_ptr(
        this: *mut Self,
        mut pos: *mut OpIndex,
        begin: *mut V<Object>,
        end: *mut V<Object>,
    ) -> *mut OpIndex {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = __Cr_distance_T_T_73_f178b::<V<Object>>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_32333(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<OpIndex>(pos, old_end, (*this).end_);
        copy_V_Object_ptr_OpIndex_ptr(begin, end, pos);
        pos
    }
}

impl<const kSize: usize> base_SmallVector_fb147<u8, kSize, kSize> {
    #[inline]
    pub unsafe fn insert_u8_ptr___wrap_iter_const_u8_ptr___wrap_iter_con(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter<*const u8>,
        end: __wrap_iter<*const u8>,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = __Cr_distance_T_T_73_c1179::<u8>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_0a733(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<u8>(pos, old_end, (*this).end_);
        __Cr_copy_T_T_T_128_e7d7b::<u8>(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_u8_ptr_initializer_list_const_u8(
        this: *mut Self,
        pos: *mut u8,
        values: initializer_list<u8>,
    ) -> *mut u8 {
        Self::base_insert_T_T_T_255_82bd3(this, pos, values.begin(), values.end())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_u8_ptr_array_u8_0_ref_277(
        this: *mut Self,
        pos: *mut u8,
        values: __Cr_array_8103f<u8, 1>,
    ) -> *mut u8 {
        Self::insert_u8_ptr___wrap_iter_const_u8_ptr___wrap_iter_con(
            this,
            pos,
            begin_array_u8_0(values),
            end_array_u8_0(values),
        )
    }

    #[inline]
    pub unsafe fn insert_u8_ptr_T_277<const N: usize>(
        this: *mut Self,
        pos: *mut u8,
        values: *const __Cr_array_b7f31<u8, N>,
    ) -> *mut u8 {
        Self::insert_u8_ptr___wrap_iter_const_u8_ptr___wrap_iter_con(
            this,
            pos,
            __Cr_begin_T_42_275bd::<u8, N>(values),
            __Cr_end_T_57_d37cf::<u8, N>(values),
        )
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
        let count = __Cr_distance_T_T_73_f178b::<*mut InstructionScheduler_ScheduleGraphNode>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_a7c51(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<*mut InstructionScheduler_ScheduleGraphNode>(pos, old_end, (*this).end_);
        __Cr_copy_T_T_T_128_8e2cf::<*mut InstructionScheduler_ScheduleGraphNode>(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        pos: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        Self::erase_ScheduleGraphNode_ptr_ptr(this, pos, pos.add(1))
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
        let count = __Cr_distance_T_T_73_8171f::<Interval>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_4ab3a(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<Interval>(pos, old_end, (*this).end_);
        __Cr_copy_T_T_T_128_abaf9::<Interval>(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_SmallZoneVector_Interval_1(
        this: *mut Self,
        pos: *mut Interval,
        values: *const SmallZoneVector<Interval, 1, 8>,
    ) -> *mut Interval {
        Self::insert_const_Interval_ptr(
            this,
            pos,
            __Cr_begin_T_42_7ba89::<Interval, 1, 8>(values),
            __Cr_end_T_57_2fee9::<Interval, 1, 8>(values),
        )
    }

    #[inline]
    pub unsafe fn base_resize_usize_4ab3a(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Interval_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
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
        let count = __Cr_distance_T_T_73_8171f::<ValueType>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_e9f3f(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_95c83::<ValueType>(pos, old_end, (*this).end_);
        __Cr_copy_T_T_T_128_abaf9::<ValueType>(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_ValueType_ptr(
        this: *mut Self,
        pos: *mut ValueType,
        values: initializer_list<ValueType>,
    ) -> *mut ValueType {
        Self::insert_const_ValueType_ptr(this, pos, values.begin(), values.end())
    }
}

impl<const kSize: usize, const N: usize> base_SmallVector_fb147<i32, kSize, N> {
    #[inline]
    pub unsafe fn insert_i32_ptr(this: *mut Self, pos: *mut i32, values: initializer_list<i32>) -> *mut i32 {
        Self::base_insert_T_T_T_255_82bd3(
            this,
            pos,
            __Cr_begin_T_42_2d1ad::<i32>(values),
            __Cr_end_T_57_dd621::<i32>(values),
        )
    }

    #[inline]
    pub unsafe fn erase_i32_ptr(this: *mut Self, erase_start: *mut i32, erase_end: *mut i32) -> *mut i32 {
        let new_end = __Cr_move__T_T_T_118_aa873::<i32>(erase_end, (*this).end_, erase_start);
        (*this).end_ = new_end;
        erase_start
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *mut i32) -> *mut i32 { Self::erase_i32_ptr(this, pos, pos.add(1)) }
}

impl<const kSize: usize, const N: usize> base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, kSize, N> {
    #[inline]
    pub unsafe fn erase_ScheduleGraphNode_ptr_ptr(
        this: *mut Self,
        erase_start: *mut *mut InstructionScheduler_ScheduleGraphNode,
        erase_end: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        let new_end = __Cr_move__T_T_T_118_aa873::<*mut InstructionScheduler_ScheduleGraphNode>(
            erase_end,
            (*this).end_,
            erase_start,
        );
        (*this).end_ = new_end;
        erase_start
    }
}

impl SmallVector_Name_8 {
    #[inline]
    pub unsafe fn base_resize_usize_12041(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Name_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl<const kSize: usize, const N: usize> base_SmallVector_fb147<Handle<Object>, kSize, N> {
    #[inline]
    pub unsafe fn base_resize_usize_5d183(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_Handle_Object_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl<const kSize: usize, const N: usize> base_SmallVector_fb147<ValueType, kSize, N> {
    #[inline]
    pub unsafe fn base_resize_usize_e9f3f(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::base_Grow_usize_1e227(this, new_size);
        }
        let new_end = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_ValueType_ptr((*this).end_, new_end);
        }
        (*this).end_ = new_end;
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

impl<T: Copy> base_SmallVector_cb3a9<*mut T, 8, 64> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}
