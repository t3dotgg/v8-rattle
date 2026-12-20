//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::FileResult;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__memory::allocator::{
    __Cr_allocator_Slot_906d2, __Cr_allocator_Slot_d3b06, allocator_Accessor, allocator_AmplifyStrategyInfo,
    allocator_AnnexBFunction, allocator_ApiGenerator, allocator_ArgSpec, allocator_Binding_ptr,
    allocator_BuiltinFunction, allocator_BuiltinGlobal, allocator_BuiltinType, allocator_Candidate,
    allocator_CaptureTrigger, allocator_Destructor, allocator_DiscoveredApi, allocator_DiscoveredMember,
    allocator_DiscoveredSignatureEntry, allocator_Entry, allocator_EnumList, allocator_ExploreArg,
    allocator_ExploreProbe, allocator_Expression_ptr, allocator_FakeComponent_ptr, allocator_FileResult,
    allocator_FunctionState, allocator_GenContext, allocator_Generator_ptr, allocator_Global, allocator_Hit,
    allocator_HostObject, allocator_Identifier_ptr, allocator_JsType, allocator_JsonValue, allocator_KnownKey,
    allocator_Member, allocator_MemberSlot, allocator_Mutator_ptr, allocator_NativeFunction, allocator_NodeSpan,
    allocator_Node_ptr, allocator_OptionKey, allocator_OptionsBag, allocator_Param, allocator_ParamSpec,
    allocator_PendingReference, allocator_PrivateName, allocator_ProgramPtr, allocator_Receiver, allocator_Reducer_ptr,
    allocator_Region, allocator_Rule, allocator_Scope_ptr, allocator_Segment, allocator_ShapesGenerator,
    allocator_Statement_ptr, allocator_SwitchCase_ptr, allocator_TargetFlagEntry, allocator_TemplateElement_ptr,
    allocator_Tunable_ptr, allocator_Variable, allocator_VariableDeclarator_ptr, allocator_ViewInfo,
    allocator_WasmSignature, allocator_WasmType, allocator_WatchRun, allocator_ab0e, allocator_const_BuiltinGlobal_ptr,
    allocator_const_Component_ptr, allocator_const_KnownKey_ptr, allocator_const_PrivateName_ptr,
    allocator_const_Program_ptr, allocator_const_Tunable_ptr, allocator_const_Variable_ptr,
    allocator_const_ViewInfo_ptr, allocator_pair_Slot_Statement_ptr, allocator_pair_string_JsonValue,
    allocator_pair_string_view_Expression_ptr, allocator_pair_string_view_bool, allocator_pair_string_view_i32,
    allocator_pair_string_view_string_view, allocator_pair_u32_f64, allocator_unique_ptr_Generator,
    allocator_unique_ptr_Mutator, allocator_unique_ptr_Reducer, allocator_unique_ptr_Worker,
    allocator_vector_Expression_ptr, allocator_vector_Statement_ptr, allocator_vector_Statement_ptr_ptr,
    allocator_vector_usize,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::__to_address_ArgSpec;
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__split_buffer::{
    __split_buffer_00c4, __split_buffer_01ce, __split_buffer_26b7, __split_buffer_359c, __split_buffer_44aa,
    __split_buffer_484a, __split_buffer_51ae, __split_buffer_65bc, __split_buffer_75cb, __split_buffer_7e43,
    __split_buffer_8fcc, __split_buffer_90fa, __split_buffer_9d20, __split_buffer_Accessor_f0ba,
    __split_buffer_AnnexBFunction_c509, __split_buffer_Binding_ptr_04d1, __split_buffer_BuiltinFunction_54f8,
    __split_buffer_BuiltinGlobal_40b5, __split_buffer_BuiltinType_b7db, __split_buffer_Candidate_73d0,
    __split_buffer_CaptureTrigger_69c2, __split_buffer_Destructor_5ecb, __split_buffer_DiscoveredApi_90db,
    __split_buffer_DiscoveredMember_74e2, __split_buffer_Entry_be79, __split_buffer_EnumList_8202,
    __split_buffer_ExploreArg_21f7, __split_buffer_ExploreProbe_039b, __split_buffer_Expression_ptr_fe4e,
    __split_buffer_FunctionState_b8b6, __split_buffer_GenContext_90cf, __split_buffer_Generator_ptr_6cab,
    __split_buffer_Global_758d, __split_buffer_Hit_883f, __split_buffer_HostObject_4fb2,
    __split_buffer_Identifier_ptr_a22b, __split_buffer_JsType_b5a1, __split_buffer_JsonValue_8b83,
    __split_buffer_KnownKey_751b, __split_buffer_MemberSlot_d1a3, __split_buffer_Member_ecce,
    __split_buffer_Mutator_ptr_aa2e, __split_buffer_NodeSpan_7642, __split_buffer_Node_ptr_19c8,
    __split_buffer_OptionsBag_a354, __split_buffer_Param_3352, __split_buffer_PendingReference_0995,
    __split_buffer_PrivateName_161a, __split_buffer_ProgramPtr_bd7f, __split_buffer_Receiver_bfb8,
    __split_buffer_Reducer_ptr_a5a6, __split_buffer_Region_4f05, __split_buffer_Rule_a08e,
    __split_buffer_Scope_ptr_f980, __split_buffer_Segment_fdfb, __split_buffer_Slot_516e, __split_buffer_Slot_83f8,
    __split_buffer_Statement_ptr_0980, __split_buffer_SwitchCase_ptr_0ac0, __split_buffer_TargetFlagEntry_6e3e,
    __split_buffer_Tunable_ptr_cfb0, __split_buffer_Variable_e2cb, __split_buffer_ViewInfo_b169,
    __split_buffer_WasmSignature_24fb, __split_buffer_WasmType_95fc, __split_buffer_WatchRun_88fc, __split_buffer_a04a,
    __split_buffer_b7eb, __split_buffer_be98, __split_buffer_c31a, __split_buffer_c3e2, __split_buffer_c3fb,
    __split_buffer_d19a, __split_buffer_d768, __split_buffer_e069, __split_buffer_f90e,
    __split_buffer_pair_u32_f64_9e20, __split_buffer_size_layout_010d, __split_buffer_size_layout_0165,
    __split_buffer_size_layout_0377, __split_buffer_size_layout_0531, __split_buffer_size_layout_0d99,
    __split_buffer_size_layout_114d, __split_buffer_size_layout_14d6, __split_buffer_size_layout_1db3,
    __split_buffer_size_layout_285a, __split_buffer_size_layout_29ac, __split_buffer_size_layout_2a23,
    __split_buffer_size_layout_2d31, __split_buffer_size_layout_331a, __split_buffer_size_layout_344a,
    __split_buffer_size_layout_41bc, __split_buffer_size_layout_42d0, __split_buffer_size_layout_4347,
    __split_buffer_size_layout_4457, __split_buffer_size_layout_4b4a, __split_buffer_size_layout_4d7e,
    __split_buffer_size_layout_54be, __split_buffer_size_layout_5696, __split_buffer_size_layout_5900,
    __split_buffer_size_layout_5c62, __split_buffer_size_layout_5f25, __split_buffer_size_layout_5f45,
    __split_buffer_size_layout_6685, __split_buffer_size_layout_66af, __split_buffer_size_layout_66ed,
    __split_buffer_size_layout_7087, __split_buffer_size_layout_7290, __split_buffer_size_layout_74ff,
    __split_buffer_size_layout_750e, __split_buffer_size_layout_7b72, __split_buffer_size_layout_7e84,
    __split_buffer_size_layout_7f9a, __split_buffer_size_layout_82e6, __split_buffer_size_layout_8342,
    __split_buffer_size_layout_87be, __split_buffer_size_layout_8802, __split_buffer_size_layout_8845,
    __split_buffer_size_layout_88dc, __split_buffer_size_layout_8968, __split_buffer_size_layout_8a17,
    __split_buffer_size_layout_916b, __split_buffer_size_layout_9627, __split_buffer_size_layout_982e,
    __split_buffer_size_layout_993c, __split_buffer_size_layout_9c88, __split_buffer_size_layout_9cc0,
    __split_buffer_size_layout_9da5, __split_buffer_size_layout_a088, __split_buffer_size_layout_a836,
    __split_buffer_size_layout_ac33, __split_buffer_size_layout_ad73, __split_buffer_size_layout_adc0,
    __split_buffer_size_layout_ae06, __split_buffer_size_layout_b612, __split_buffer_size_layout_b7b8,
    __split_buffer_size_layout_bb28, __split_buffer_size_layout_c23a, __split_buffer_size_layout_c8be,
    __split_buffer_size_layout_c989, __split_buffer_size_layout_cb09, __split_buffer_size_layout_cc84,
    __split_buffer_size_layout_cfdf, __split_buffer_size_layout_d14b, __split_buffer_size_layout_d69d,
    __split_buffer_size_layout_d8f2, __split_buffer_size_layout_d97b, __split_buffer_size_layout_dd37,
    __split_buffer_size_layout_e214, __split_buffer_size_layout_e771, __split_buffer_size_layout_ebe3,
    __split_buffer_size_layout_ece6, __split_buffer_size_layout_eda0, __split_buffer_size_layout_f287,
    __split_buffer_size_layout_f472, __split_buffer_size_layout_fee3, __split_buffer_thread_2c8b,
    __split_buffer_vector_usize_3f75,
};
use crate::experimental::redline::copies::lib::__utility::exchange::{
    __exchange_0828, __exchange_ArgSpec_ptr_mutrtcvoid, __exchange_BuiltinFunction_ptr_mutrtcvoid,
    __exchange_CaptureTrigger_ptr_mutrtcvoid, __exchange_DiscoveredMember_ptr_mutrtcvoid,
    __exchange_ExploreArg_ptr_mutrtcvoid, __exchange_Expression_ptr_ptr_mutrtcvoid, __exchange_JsType_ptr_mutrtcvoid,
    __exchange_JsonValue_ptr_mutrtcvoid, __exchange_KnownKey_ptr_mutrtcvoid, __exchange_Node_ptr_ptr_mutrtcvoid,
    __exchange_OptionKey_ptr_mutrtcvoid, __exchange_ParamSpec_ptr_mutrtcvoid, __exchange_PrivateName_ptr_mutrtcvoid,
    __exchange_Rule_ptr_mutrtcvoid, __exchange_Statement_ptr_ptr_mutrtcvoid, __exchange_SwitchCase_ptr_ptr_mutrtcvoid,
    __exchange_Variable_ptr_mutrtcvoid, __exchange_WasmType_ptr_mutrtcvoid, __exchange_c6a6,
    __exchange_pair_string_f64_ptr_mutrtcvoid, __exchange_string_view_ptr_mutrtcvoid,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_d135, pair_string_JsonValue, pair_string_view_Expression_ptr, pair_string_view_bool,
    pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Expression_ptr, vector_Statement_ptr};
use crate::experimental::redline::core_::builder::{
    Builder_MemberSlot, Builder_Slot, JsType, KnownKey, PrivateName, Variable,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, NativeFunction, OptionKey, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::exec::coverage::{CoverageMap_Region, CoverageMap_WatchRun};
use crate::experimental::redline::fast::arena::{Arena_Destructor, Arena_Segment};
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::parser::Parser_FunctionState;
use crate::experimental::redline::fast::printer::NodeSpan;
use crate::experimental::redline::fast::scope::{
    Binding, Scope, ScopeBuilder_AnnexBFunction, ScopeBuilder_PendingReference,
};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, HostObject, Param};
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::experimental::redline::generators::wasm_module::{WasmBuilder_Global, WasmSignature, WasmType};
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifier_Slot, Reducer};
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__memory::allocator::allocator_pair_string_string;
use crate::lib::__split_buffer::{__split_buffer_size_layout_9e88, __split_buffer_usize_3b9e};
use crate::lib::__utility::exchange::__exchange_usize_i32;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__utility::swap::{swap_usize, swap_usize_ptr};
use crate::lib::__vector::layout::{
    __vector_layout_3c0c, __vector_layout_string_allocator_string, __vector_layout_usize_allocator_usize,
};
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__memory::allocator::allocator_string_view;
use crate::src::copies::lib::__split_buffer::{__split_buffer_size_layout_9521, __split_buffer_u32_a8d9};
use crate::src::copies::lib::__utility::pair::{pair_string_f64, pair_string_view_string_view};
use crate::src::copies::lib::__utility::swap::swap_u32_ptr;
use crate::src::copies::lib::__vector::layout::{
    __vector_layout_f32_allocator_f32, __vector_layout_pair_string_f64_63a3, __vector_layout_string_view_eb05,
    __vector_layout_thread_allocator_thread, __vector_layout_u32_allocator_u32,
};

// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
// layout.
//
// `std::vector` can be represented in a variety of ways. Each representation strongly influences
// the codegen when calling vector operations, which can significantly impact runtime performance
// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
// one can be active for an entire binary:
//
//   * pointer-based layout (stable ABI default)
//   * size-based layout (unstable ABI alternative)
//
// We describe these layouts below. All vector representations have a pointer that points to where
// the memory is allocated (called `__begin_`).
//
// **Pointer-based layout**
//
// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
// use the pointer-based layout, by default, in order to maintain binary compatibility with
// existing software.
//
// The `__end_` pointer has three primary use-cases:
//   * to compute the size of the vector; and
//   * to construct the past-the-end iterator; and
//   * to indicate where the next element should be appended.
//
// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
// many elements can be added to the vector before a reallocation is necessary.
//
//    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
//                 0xE4FD0                             0xE4FF0           0xE5000
//                    v                                   v                 v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^                                   ^                 ^
//                __begin_                             __end_          __capacity_
//
//    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
//    four elements, with the capacity to store six. Boxes with numbers are valid elements within
//    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
//    now.
//
// This is the default layout for libc++.
//
// **Size-based layout**
//
// The size-based layout uses integers to track its size and capacity, and computes pointers to
// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
// the size-based layout have been measured to yield improved compute and memory performance over
// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
// recommend preferring the size-based layout in the absence of such ABI constraints.
//
//    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
//                 0xE4FD0
//                    v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^
//                __begin_
//
//    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
//    of the vector's allocated buffer.
//
// **Class design**
//
// __vector_layout was designed with the following goals:
//    1. to abstractly represent the buffer's boundaries; and
//    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
//    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
//
// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
// their vector's layout when libc++ is being configured, so there is no need to manage multiple
// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Accessor_allocator_Accessor {
    pub __begin_: *mut GenReturnOverride_Accessor,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Candidate_allocator_Candidate {
    pub __begin_: *mut CodeGen_BooleanMethodCall_Candidate,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Receiver_allocator_Receiver {
    pub __begin_: *mut GenReturnOverride_Receiver,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_012a {
    pub __begin_: *mut *const ViewInfo,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_8fb2 {
    pub __begin_: *mut *const BuiltinGlobal,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_180f {
    pub __begin_: *mut *const Component,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_e31c {
    pub __begin_: *mut *const KnownKey,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_3f56 {
    pub __begin_: *mut *const PrivateName,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_71cc {
    pub __begin_: *mut *const Program,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_cd4a {
    pub __begin_: *mut *const Tunable,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_c4ba {
    pub __begin_: *mut *const Variable,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___vector_layout_Slot_allocator_Slot_6966e {
    pub __begin_: *mut ExpressionSimplifier_Slot,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_1049 {
    pub __begin_: *mut *mut FakeComponent,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_FileResult_allocator_FileResult {
    pub __begin_: *mut FileResult,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Hit_allocator_Hit {
    pub __begin_: *mut Hit,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_HostObject_allocator_HostObject {
    pub __begin_: *mut HostObject,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Param_allocator_Param {
    pub __begin_: *mut Param,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Entry_allocator_Entry {
    pub __begin_: *mut RarityState_Entry,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Rule_allocator_Rule {
    pub __begin_: *mut Rule,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ViewInfo_allocator_ViewInfo {
    pub __begin_: *mut ViewInfo,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Global_allocator_Global {
    pub __begin_: *mut WasmBuilder_Global,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_6a1d {
    pub __begin_: *mut AmplifyStrategyInfo,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ApiGenerator_6f78 {
    pub __begin_: *mut ApiGenerator,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ArgSpec_allocator_ArgSpec {
    pub __begin_: *mut ArgSpec,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_MemberSlot_allocator_MemberSlot {
    pub __begin_: *mut Builder_MemberSlot,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___vector_layout_Slot_allocator_Slot_03589 {
    pub __begin_: *mut Builder_Slot,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_BuiltinFunction_9335 {
    pub __begin_: *mut BuiltinFunction,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_BuiltinGlobal_9739 {
    pub __begin_: *mut BuiltinGlobal,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_BuiltinType_e2de {
    pub __begin_: *mut BuiltinType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_CaptureTrigger_d817 {
    pub __begin_: *mut CaptureTrigger,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Member_allocator_Member {
    pub __begin_: *mut ClassMemberPlan_Member,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Region_allocator_Region {
    pub __begin_: *mut CoverageMap_Region,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_WatchRun_allocator_WatchRun {
    pub __begin_: *mut CoverageMap_WatchRun,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_DiscoveredApi_aced {
    pub __begin_: *mut DiscoveredApi,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_DiscoveredMember_52f7 {
    pub __begin_: *mut DiscoveredMember,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_EnumList_allocator_EnumList {
    pub __begin_: *mut EnumList,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ac5f {
    pub __begin_: *mut Environment_DiscoveredSignatureEntry,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ExploreArg_allocator_ExploreArg {
    pub __begin_: *mut ExploreArg,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ExploreProbe_8cef {
    pub __begin_: *mut ExploreProbe,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TargetFlagEntry_5bc5 {
    pub __begin_: *mut Fuzzer_TargetFlagEntry,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_GenContext_allocator_GenContext {
    pub __begin_: *mut GenContext,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Generator_ptr_9aaf {
    pub __begin_: *mut *mut Generator,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_JsType_allocator_JsType {
    pub __begin_: *mut JsType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_JsonValue_allocator_JsonValue {
    pub __begin_: *mut JsonValue,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_KnownKey_allocator_KnownKey {
    pub __begin_: *mut KnownKey,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Mutator_ptr_3fe1 {
    pub __begin_: *mut *mut Mutator,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_NativeFunction_a7d1 {
    pub __begin_: *mut NativeFunction,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_OptionKey_allocator_OptionKey {
    pub __begin_: *mut OptionKey,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_OptionsBag_allocator_OptionsBag {
    pub __begin_: *mut OptionsBag,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ParamSpec_allocator_ParamSpec {
    pub __begin_: *mut ParamSpec,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_PrivateName_32e1 {
    pub __begin_: *mut PrivateName,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Reducer_ptr_5e4c {
    pub __begin_: *mut *mut Reducer,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ShapesGenerator_5727 {
    pub __begin_: *mut ShapesGenerator,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Tunable_ptr_5f25 {
    pub __begin_: *mut *mut Tunable,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Variable_allocator_Variable {
    pub __begin_: *mut Variable,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_WasmSignature_46ea {
    pub __begin_: *mut WasmSignature,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_WasmType_allocator_WasmType {
    pub __begin_: *mut WasmType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Destructor_allocator_Destructor {
    pub __begin_: *mut Arena_Destructor,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Segment_allocator_Segment {
    pub __begin_: *mut Arena_Segment,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Binding_ptr_c1ff {
    pub __begin_: *mut *mut Binding,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Expression_ptr_59df {
    pub __begin_: *mut *mut Expression,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Identifier_ptr_6396 {
    pub __begin_: *mut *mut Identifier,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Node_ptr_allocator_Node_ptr {
    pub __begin_: *mut *mut Node,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_NodeSpan_allocator_NodeSpan {
    pub __begin_: *mut NodeSpan,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_FunctionState_da08 {
    pub __begin_: *mut Parser_FunctionState,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Scope_ptr_allocator_Scope_ptr {
    pub __begin_: *mut *mut Scope,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_AnnexBFunction_8f8b {
    pub __begin_: *mut ScopeBuilder_AnnexBFunction,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_PendingReference_57c8 {
    pub __begin_: *mut ScopeBuilder_PendingReference,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Statement_ptr_9d74 {
    pub __begin_: *mut *mut Statement,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_SwitchCase_ptr_df8a {
    pub __begin_: *mut *mut SwitchCase,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_8427 {
    pub __begin_: *mut *mut TemplateElement,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_5062 {
    pub __begin_: *mut *mut VariableDeclarator,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_d818 {
    pub __begin_: *mut pair_d135,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_27ac {
    pub __begin_: *mut pair_Slot_Statement_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_d615 {
    pub __begin_: *mut pair_string_JsonValue,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_8c04 {
    pub __begin_: *mut pair_string_view_bool,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_2400 {
    pub __begin_: *mut pair_string_view_i32,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_c168 {
    pub __begin_: *mut pair_string_view_Expression_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ec89 {
    pub __begin_: *mut pair_string_view_string_view,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_pair_u32_f64_08a3 {
    pub __begin_: *mut pair_u32_f64,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ProgramPtr_allocator_ProgramPtr {
    pub __begin_: *mut ProgramPtr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_4da7 {
    pub __begin_: *mut unique_ptr_Generator,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_7e36 {
    pub __begin_: *mut unique_ptr_Mutator,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_8281 {
    pub __begin_: *mut unique_ptr_Reducer,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_0178 {
    pub __begin_: *mut unique_ptr_Worker,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_b587 {
    pub __begin_: *mut vector_Expression_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_49ad {
    pub __begin_: *mut *mut vector_Statement_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_81c2 {
    pub __begin_: *mut vector_Statement_ptr,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_vector_usize_b3ff {
    pub __begin_: *mut vector_usize,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<GenReturnOverride_Accessor>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<CodeGen_BooleanMethodCall_Candidate>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<GenReturnOverride_Receiver>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const ViewInfo>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const BuiltinGlobal>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const Component>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const KnownKey>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const PrivateName>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const Program>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const Tunable>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const Variable>(), __size_: 0, __capacity_: 0 }
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ExpressionSimplifier_Slot>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut FakeComponent>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<FileResult>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Hit>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<HostObject>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Param>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<RarityState_Entry>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Rule>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ViewInfo>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<WasmBuilder_Global>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<AmplifyStrategyInfo>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ApiGenerator>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ArgSpec>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Builder_MemberSlot>(), __size_: 0, __capacity_: 0 }
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Builder_Slot>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<BuiltinFunction>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<BuiltinGlobal>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<BuiltinType>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<CaptureTrigger>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ClassMemberPlan_Member>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<CoverageMap_Region>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<CoverageMap_WatchRun>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<DiscoveredApi>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<DiscoveredMember>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<EnumList>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Environment_DiscoveredSignatureEntry>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ExploreArg>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ExploreProbe>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Fuzzer_TargetFlagEntry>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<GenContext>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Generator>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<JsType>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<JsonValue>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<KnownKey>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Mutator>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<NativeFunction>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<OptionKey>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<OptionsBag>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ParamSpec>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<PrivateName>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Reducer>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ShapesGenerator>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Tunable>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Variable>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<WasmSignature>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<WasmType>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Arena_Destructor>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<Arena_Segment>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Binding>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Expression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Identifier>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Node>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Parser_FunctionState>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut Scope>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ScopeBuilder_AnnexBFunction>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<ScopeBuilder_PendingReference>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Statement>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut SwitchCase>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TemplateElement>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut VariableDeclarator>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<pair_d135>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_Slot_Statement_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_JsonValue>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_view_bool>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_view_i32>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_view_Expression_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_view_string_view>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<pair_u32_f64>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<ProgramPtr>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Generator>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Mutator>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Reducer>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_Worker>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<vector_Expression_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut vector_Statement_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<vector_Statement_ptr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<vector_usize>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn new_allocator_BuiltinFunction_ref(__a: allocator_BuiltinFunction) -> Self {
        Self { __begin_: std::ptr::null_mut::<BuiltinFunction>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn new_allocator_CaptureTrigger_ref(__a: allocator_CaptureTrigger) -> Self {
        Self { __begin_: std::ptr::null_mut::<CaptureTrigger>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn new_allocator_Generator_ptr_ref(__a: allocator_Generator_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Generator>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn new_allocator_JsonValue_ref(__a: allocator_JsonValue) -> Self {
        Self { __begin_: std::ptr::null_mut::<JsonValue>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn new_allocator_ParamSpec_ref(__a: allocator_ParamSpec) -> Self {
        Self { __begin_: std::ptr::null_mut::<ParamSpec>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn new_allocator_PrivateName_ref(__a: allocator_PrivateName) -> Self {
        Self { __begin_: std::ptr::null_mut::<PrivateName>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn new_allocator_Variable_ref(__a: allocator_Variable) -> Self {
        Self { __begin_: std::ptr::null_mut::<Variable>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn new_allocator_WasmType_ref(__a: allocator_WasmType) -> Self {
        Self { __begin_: std::ptr::null_mut::<WasmType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn new_allocator_Expression_ptr_ref(__a: allocator_Expression_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Expression>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn new_allocator_Node_ptr_ref(__a: allocator_Node_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Node>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn new_allocator_Statement_ptr_ref(__a: allocator_Statement_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Statement>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn new_allocator_SwitchCase_ptr_ref(__a: allocator_SwitchCase_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut SwitchCase>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn new_allocator_TemplateElement_ptr_ref(__a: allocator_TemplateElement_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TemplateElement>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn new_allocator_VariableDeclarator_ptr_ref(__a: allocator_VariableDeclarator_ptr) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut VariableDeclarator>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn new_allocator_pair_string_JsonValue_ref(__a: allocator_pair_string_JsonValue) -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_JsonValue>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn new_allocator_pair_string_string_ref(__a: allocator_pair_string_string) -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_string_string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn new_allocator_ProgramPtr_ref(__a: allocator_ProgramPtr) -> Self {
        Self { __begin_: std::ptr::null_mut::<ProgramPtr>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_string_view_eb05 {
    #[inline]
    pub unsafe fn new_allocator_string_view_ref(__a: allocator_string_view) -> Self {
        Self { __begin_: std::ptr::null_mut::<string_view>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Accessor_allocator_Accessor {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Accessor { this as *mut allocator_Accessor }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Candidate { this as *mut allocator_Candidate }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Receiver { this as *mut allocator_Receiver }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_ViewInfo_ptr {
        this as *mut allocator_const_ViewInfo_ptr
    }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_BuiltinGlobal_ptr {
        this as *mut allocator_const_BuiltinGlobal_ptr
    }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_Component_ptr {
        this as *mut allocator_const_Component_ptr
    }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_KnownKey_ptr {
        this as *mut allocator_const_KnownKey_ptr
    }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_PrivateName_ptr {
        this as *mut allocator_const_PrivateName_ptr
    }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_Program_ptr {
        this as *mut allocator_const_Program_ptr
    }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_Tunable_ptr {
        this as *mut allocator_const_Tunable_ptr
    }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_Variable_ptr {
        this as *mut allocator_const_Variable_ptr
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut __Cr_allocator_Slot_906d2 { this as *mut __Cr_allocator_Slot_906d2 }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_FakeComponent_ptr {
        this as *mut allocator_FakeComponent_ptr
    }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_FileResult { this as *mut allocator_FileResult }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Hit { this as *mut allocator_Hit }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_HostObject { this as *mut allocator_HostObject }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Param { this as *mut allocator_Param }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Entry { this as *mut allocator_Entry }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Rule { this as *mut allocator_Rule }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ViewInfo { this as *mut allocator_ViewInfo }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Global { this as *mut allocator_Global }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_AmplifyStrategyInfo {
        this as *mut allocator_AmplifyStrategyInfo
    }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ApiGenerator { this as *mut allocator_ApiGenerator }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ArgSpec { this as *mut allocator_ArgSpec }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_MemberSlot { this as *mut allocator_MemberSlot }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut __Cr_allocator_Slot_d3b06 { this as *mut __Cr_allocator_Slot_d3b06 }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BuiltinFunction { this as *mut allocator_BuiltinFunction }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BuiltinGlobal { this as *mut allocator_BuiltinGlobal }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_BuiltinType { this as *mut allocator_BuiltinType }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_CaptureTrigger { this as *mut allocator_CaptureTrigger }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Member { this as *mut allocator_Member }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Region { this as *mut allocator_Region }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WatchRun { this as *mut allocator_WatchRun }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_DiscoveredApi { this as *mut allocator_DiscoveredApi }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_DiscoveredMember {
        this as *mut allocator_DiscoveredMember
    }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_EnumList { this as *mut allocator_EnumList }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_DiscoveredSignatureEntry {
        this as *mut allocator_DiscoveredSignatureEntry
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ExploreArg { this as *mut allocator_ExploreArg }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ExploreProbe { this as *mut allocator_ExploreProbe }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TargetFlagEntry { this as *mut allocator_TargetFlagEntry }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_GenContext { this as *mut allocator_GenContext }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Generator_ptr { this as *mut allocator_Generator_ptr }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_JsType { this as *mut allocator_JsType }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_JsonValue { this as *mut allocator_JsonValue }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_KnownKey { this as *mut allocator_KnownKey }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Mutator_ptr { this as *mut allocator_Mutator_ptr }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_NativeFunction { this as *mut allocator_NativeFunction }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_OptionKey { this as *mut allocator_OptionKey }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_OptionsBag { this as *mut allocator_OptionsBag }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ParamSpec { this as *mut allocator_ParamSpec }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_PrivateName { this as *mut allocator_PrivateName }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Reducer_ptr { this as *mut allocator_Reducer_ptr }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ShapesGenerator { this as *mut allocator_ShapesGenerator }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Tunable_ptr { this as *mut allocator_Tunable_ptr }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Variable { this as *mut allocator_Variable }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WasmSignature { this as *mut allocator_WasmSignature }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WasmType { this as *mut allocator_WasmType }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Destructor { this as *mut allocator_Destructor }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Segment { this as *mut allocator_Segment }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Binding_ptr { this as *mut allocator_Binding_ptr }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Expression_ptr { this as *mut allocator_Expression_ptr }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Identifier_ptr { this as *mut allocator_Identifier_ptr }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Node_ptr { this as *mut allocator_Node_ptr }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_NodeSpan { this as *mut allocator_NodeSpan }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_FunctionState { this as *mut allocator_FunctionState }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Scope_ptr { this as *mut allocator_Scope_ptr }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_AnnexBFunction { this as *mut allocator_AnnexBFunction }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_PendingReference {
        this as *mut allocator_PendingReference
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Statement_ptr { this as *mut allocator_Statement_ptr }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_SwitchCase_ptr { this as *mut allocator_SwitchCase_ptr }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TemplateElement_ptr {
        this as *mut allocator_TemplateElement_ptr
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_VariableDeclarator_ptr {
        this as *mut allocator_VariableDeclarator_ptr
    }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ab0e { this as *mut allocator_ab0e }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_Slot_Statement_ptr {
        this as *mut allocator_pair_Slot_Statement_ptr
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_string_JsonValue {
        this as *mut allocator_pair_string_JsonValue
    }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_string_view_bool {
        this as *mut allocator_pair_string_view_bool
    }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_string_view_i32 {
        this as *mut allocator_pair_string_view_i32
    }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_string_view_Expression_ptr {
        this as *mut allocator_pair_string_view_Expression_ptr
    }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_string_view_string_view {
        this as *mut allocator_pair_string_view_string_view
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_u32_f64 { this as *mut allocator_pair_u32_f64 }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ProgramPtr { this as *mut allocator_ProgramPtr }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Generator {
        this as *mut allocator_unique_ptr_Generator
    }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Mutator {
        this as *mut allocator_unique_ptr_Mutator
    }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Reducer {
        this as *mut allocator_unique_ptr_Reducer
    }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Worker {
        this as *mut allocator_unique_ptr_Worker
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_Expression_ptr {
        this as *mut allocator_vector_Expression_ptr
    }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_Statement_ptr_ptr {
        this as *mut allocator_vector_Statement_ptr_ptr
    }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_Statement_ptr {
        this as *mut allocator_vector_Statement_ptr
    }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_usize { this as *mut allocator_vector_usize }
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Accessor { this as *const allocator_Accessor }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Candidate { this as *const allocator_Candidate }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Receiver { this as *const allocator_Receiver }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_ViewInfo_ptr {
        this as *const allocator_const_ViewInfo_ptr
    }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_BuiltinGlobal_ptr {
        this as *const allocator_const_BuiltinGlobal_ptr
    }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_Component_ptr {
        this as *const allocator_const_Component_ptr
    }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_KnownKey_ptr {
        this as *const allocator_const_KnownKey_ptr
    }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_PrivateName_ptr {
        this as *const allocator_const_PrivateName_ptr
    }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_Program_ptr {
        this as *const allocator_const_Program_ptr
    }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_Tunable_ptr {
        this as *const allocator_const_Tunable_ptr
    }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_Variable_ptr {
        this as *const allocator_const_Variable_ptr
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const __Cr_allocator_Slot_906d2 {
        this as *const __Cr_allocator_Slot_906d2
    }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_FakeComponent_ptr {
        this as *const allocator_FakeComponent_ptr
    }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_FileResult {
        this as *const allocator_FileResult
    }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Hit { this as *const allocator_Hit }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_HostObject {
        this as *const allocator_HostObject
    }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Param { this as *const allocator_Param }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Entry { this as *const allocator_Entry }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Rule { this as *const allocator_Rule }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ViewInfo { this as *const allocator_ViewInfo }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Global { this as *const allocator_Global }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_AmplifyStrategyInfo {
        this as *const allocator_AmplifyStrategyInfo
    }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ApiGenerator {
        this as *const allocator_ApiGenerator
    }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ArgSpec { this as *const allocator_ArgSpec }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_MemberSlot {
        this as *const allocator_MemberSlot
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const __Cr_allocator_Slot_d3b06 {
        this as *const __Cr_allocator_Slot_d3b06
    }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BuiltinFunction {
        this as *const allocator_BuiltinFunction
    }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BuiltinGlobal {
        this as *const allocator_BuiltinGlobal
    }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_BuiltinType {
        this as *const allocator_BuiltinType
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_CaptureTrigger {
        this as *const allocator_CaptureTrigger
    }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Member { this as *const allocator_Member }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Region { this as *const allocator_Region }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_WatchRun { this as *const allocator_WatchRun }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_DiscoveredApi {
        this as *const allocator_DiscoveredApi
    }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_DiscoveredMember {
        this as *const allocator_DiscoveredMember
    }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_EnumList { this as *const allocator_EnumList }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_DiscoveredSignatureEntry {
        this as *const allocator_DiscoveredSignatureEntry
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ExploreArg {
        this as *const allocator_ExploreArg
    }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ExploreProbe {
        this as *const allocator_ExploreProbe
    }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TargetFlagEntry {
        this as *const allocator_TargetFlagEntry
    }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_GenContext {
        this as *const allocator_GenContext
    }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Generator_ptr {
        this as *const allocator_Generator_ptr
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_JsType { this as *const allocator_JsType }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_JsonValue { this as *const allocator_JsonValue }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_KnownKey { this as *const allocator_KnownKey }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Mutator_ptr {
        this as *const allocator_Mutator_ptr
    }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_NativeFunction {
        this as *const allocator_NativeFunction
    }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_OptionKey { this as *const allocator_OptionKey }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_OptionsBag {
        this as *const allocator_OptionsBag
    }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ParamSpec { this as *const allocator_ParamSpec }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_PrivateName {
        this as *const allocator_PrivateName
    }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Reducer_ptr {
        this as *const allocator_Reducer_ptr
    }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ShapesGenerator {
        this as *const allocator_ShapesGenerator
    }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Tunable_ptr {
        this as *const allocator_Tunable_ptr
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Variable { this as *const allocator_Variable }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_WasmSignature {
        this as *const allocator_WasmSignature
    }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_WasmType { this as *const allocator_WasmType }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Destructor {
        this as *const allocator_Destructor
    }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Segment { this as *const allocator_Segment }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Binding_ptr {
        this as *const allocator_Binding_ptr
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Expression_ptr {
        this as *const allocator_Expression_ptr
    }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Identifier_ptr {
        this as *const allocator_Identifier_ptr
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Node_ptr { this as *const allocator_Node_ptr }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_NodeSpan { this as *const allocator_NodeSpan }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_FunctionState {
        this as *const allocator_FunctionState
    }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Scope_ptr { this as *const allocator_Scope_ptr }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_AnnexBFunction {
        this as *const allocator_AnnexBFunction
    }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_PendingReference {
        this as *const allocator_PendingReference
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Statement_ptr {
        this as *const allocator_Statement_ptr
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_SwitchCase_ptr {
        this as *const allocator_SwitchCase_ptr
    }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TemplateElement_ptr {
        this as *const allocator_TemplateElement_ptr
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_VariableDeclarator_ptr {
        this as *const allocator_VariableDeclarator_ptr
    }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ab0e { this as *const allocator_ab0e }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_Slot_Statement_ptr {
        this as *const allocator_pair_Slot_Statement_ptr
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_string_JsonValue {
        this as *const allocator_pair_string_JsonValue
    }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_string_view_bool {
        this as *const allocator_pair_string_view_bool
    }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_string_view_i32 {
        this as *const allocator_pair_string_view_i32
    }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_string_view_Expression_ptr {
        this as *const allocator_pair_string_view_Expression_ptr
    }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_string_view_string_view {
        this as *const allocator_pair_string_view_string_view
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_u32_f64 {
        this as *const allocator_pair_u32_f64
    }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ProgramPtr {
        this as *const allocator_ProgramPtr
    }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Generator {
        this as *const allocator_unique_ptr_Generator
    }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Mutator {
        this as *const allocator_unique_ptr_Mutator
    }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Reducer {
        this as *const allocator_unique_ptr_Reducer
    }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_Worker {
        this as *const allocator_unique_ptr_Worker
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_Expression_ptr {
        this as *const allocator_vector_Expression_ptr
    }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_Statement_ptr_ptr {
        this as *const allocator_vector_Statement_ptr_ptr
    }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_Statement_ptr {
        this as *const allocator_vector_Statement_ptr
    }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_usize {
        this as *const allocator_vector_usize
    }
}

impl __vector_layout_Accessor_allocator_Accessor {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut GenReturnOverride_Accessor { (*this).__begin_ }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut CodeGen_BooleanMethodCall_Candidate { (*this).__begin_ }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut GenReturnOverride_Receiver { (*this).__begin_ }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const ViewInfo { (*this).__begin_ }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const BuiltinGlobal { (*this).__begin_ }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const Component { (*this).__begin_ }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const KnownKey { (*this).__begin_ }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const PrivateName { (*this).__begin_ }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const Program { (*this).__begin_ }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const Tunable { (*this).__begin_ }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const Variable { (*this).__begin_ }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ExpressionSimplifier_Slot { (*this).__begin_ }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut FakeComponent { (*this).__begin_ }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut FileResult { (*this).__begin_ }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Hit { (*this).__begin_ }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut HostObject { (*this).__begin_ }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Param { (*this).__begin_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut RarityState_Entry { (*this).__begin_ }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Rule { (*this).__begin_ }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ViewInfo { (*this).__begin_ }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut WasmBuilder_Global { (*this).__begin_ }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut AmplifyStrategyInfo { (*this).__begin_ }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ApiGenerator { (*this).__begin_ }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ArgSpec { (*this).__begin_ }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Builder_MemberSlot { (*this).__begin_ }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Builder_Slot { (*this).__begin_ }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BuiltinFunction { (*this).__begin_ }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BuiltinGlobal { (*this).__begin_ }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut BuiltinType { (*this).__begin_ }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut CaptureTrigger { (*this).__begin_ }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ClassMemberPlan_Member { (*this).__begin_ }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut CoverageMap_Region { (*this).__begin_ }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut CoverageMap_WatchRun { (*this).__begin_ }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut DiscoveredApi { (*this).__begin_ }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut DiscoveredMember { (*this).__begin_ }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut EnumList { (*this).__begin_ }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Environment_DiscoveredSignatureEntry { (*this).__begin_ }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ExploreArg { (*this).__begin_ }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ExploreProbe { (*this).__begin_ }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Fuzzer_TargetFlagEntry { (*this).__begin_ }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut GenContext { (*this).__begin_ }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Generator { (*this).__begin_ }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut JsType { (*this).__begin_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut JsonValue { (*this).__begin_ }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut KnownKey { (*this).__begin_ }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Mutator { (*this).__begin_ }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut NativeFunction { (*this).__begin_ }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut OptionKey { (*this).__begin_ }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut OptionsBag { (*this).__begin_ }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ParamSpec { (*this).__begin_ }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut PrivateName { (*this).__begin_ }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Reducer { (*this).__begin_ }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ShapesGenerator { (*this).__begin_ }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Tunable { (*this).__begin_ }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Variable { (*this).__begin_ }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut WasmSignature { (*this).__begin_ }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut WasmType { (*this).__begin_ }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Arena_Destructor { (*this).__begin_ }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Arena_Segment { (*this).__begin_ }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Binding { (*this).__begin_ }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Expression { (*this).__begin_ }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_ }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Node { (*this).__begin_ }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Parser_FunctionState { (*this).__begin_ }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Scope { (*this).__begin_ }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ScopeBuilder_AnnexBFunction { (*this).__begin_ }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ScopeBuilder_PendingReference { (*this).__begin_ }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Statement { (*this).__begin_ }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut SwitchCase { (*this).__begin_ }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut TemplateElement { (*this).__begin_ }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut VariableDeclarator { (*this).__begin_ }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_d135 { (*this).__begin_ }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_Slot_Statement_ptr { (*this).__begin_ }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_ }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_string_view_bool { (*this).__begin_ }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_string_view_i32 { (*this).__begin_ }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_string_view_Expression_ptr { (*this).__begin_ }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_string_view_string_view { (*this).__begin_ }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_u32_f64 { (*this).__begin_ }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut ProgramPtr { (*this).__begin_ }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Generator { (*this).__begin_ }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Mutator { (*this).__begin_ }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Reducer { (*this).__begin_ }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_Worker { (*this).__begin_ }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_Expression_ptr { (*this).__begin_ }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut vector_Statement_ptr { (*this).__begin_ }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_Statement_ptr { (*this).__begin_ }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_usize { (*this).__begin_ }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *const Component { (*this).__begin_ }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *const Program { (*this).__begin_ }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *const Variable { (*this).__begin_ }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut FakeComponent { (*this).__begin_ }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Param { (*this).__begin_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const RarityState_Entry { (*this).__begin_ }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Rule { (*this).__begin_ }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const BuiltinFunction { (*this).__begin_ }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const BuiltinGlobal { (*this).__begin_ }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const BuiltinType { (*this).__begin_ }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const CaptureTrigger { (*this).__begin_ }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ClassMemberPlan_Member { (*this).__begin_ }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const CoverageMap_Region { (*this).__begin_ }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const DiscoveredApi { (*this).__begin_ }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const DiscoveredMember { (*this).__begin_ }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const EnumList { (*this).__begin_ }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Environment_DiscoveredSignatureEntry {
        (*this).__begin_
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ExploreArg { (*this).__begin_ }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ExploreProbe { (*this).__begin_ }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Generator { (*this).__begin_ }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const JsType { (*this).__begin_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const JsonValue { (*this).__begin_ }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const KnownKey { (*this).__begin_ }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Mutator { (*this).__begin_ }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const NativeFunction { (*this).__begin_ }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const OptionKey { (*this).__begin_ }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const OptionsBag { (*this).__begin_ }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ParamSpec { (*this).__begin_ }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const PrivateName { (*this).__begin_ }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Reducer { (*this).__begin_ }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Tunable { (*this).__begin_ }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const Variable { (*this).__begin_ }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const WasmType { (*this).__begin_ }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Binding { (*this).__begin_ }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Expression { (*this).__begin_ }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Identifier { (*this).__begin_ }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Node { (*this).__begin_ }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Scope { (*this).__begin_ }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Statement { (*this).__begin_ }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut SwitchCase { (*this).__begin_ }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut TemplateElement { (*this).__begin_ }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut VariableDeclarator { (*this).__begin_ }
}

impl __vector_layout_pair_string_f64_63a3 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_string_f64 { (*this).__begin_ }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_string_JsonValue { (*this).__begin_ }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_string_view_string_view { (*this).__begin_ }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_u32_f64 { (*this).__begin_ }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const ProgramPtr { (*this).__begin_ }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_Generator { (*this).__begin_ }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_Mutator { (*this).__begin_ }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_Reducer { (*this).__begin_ }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    // Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut ArgSpec { __to_address_ArgSpec((*this).__begin_) }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn new___vector_layout_Rule_allocator_Rule_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Rule_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn new___vector_layout_ArgSpec_allocator_ArgSpec_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_ArgSpec_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn new___vector_layout_BuiltinFunction_9335_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_BuiltinFunction_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn new___vector_layout_CaptureTrigger_d817_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_CaptureTrigger_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn new___vector_layout_DiscoveredMember_52f7_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_DiscoveredMember_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn new___vector_layout_ExploreArg_allocator_ExploreArg_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_ExploreArg_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn new___vector_layout_JsType_allocator_JsType_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_JsType_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn new___vector_layout_JsonValue_allocator_JsonValue_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_JsonValue_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn new___vector_layout_KnownKey_allocator_KnownKey_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_KnownKey_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn new___vector_layout_OptionKey_allocator_OptionKey_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_OptionKey_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn new___vector_layout_ParamSpec_allocator_ParamSpec_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_ParamSpec_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn new___vector_layout_PrivateName_32e1_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_PrivateName_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn new___vector_layout_Variable_allocator_Variable_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Variable_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn new___vector_layout_WasmType_allocator_WasmType_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_WasmType_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn new___vector_layout_Expression_ptr_59df_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Expression_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn new___vector_layout_Node_ptr_allocator_Node_ptr_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Node_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn new___vector_layout_Statement_ptr_9d74_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_Statement_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn new___vector_layout_SwitchCase_ptr_df8a_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_SwitchCase_ptr_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_pair_string_f64_63a3 {
    #[inline]
    pub unsafe fn new___vector_layout_pair_string_f64_63a3_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_pair_string_f64_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn new___vector_layout_d615_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_c6a6(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn new___vector_layout_3c0c_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_0828(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_string_view_eb05 {
    #[inline]
    pub unsafe fn new___vector_layout_string_view_eb05_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_string_view_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr___remaining_capacity_const_e6f20(this: *const Self) -> usize {
        (*this).__capacity_.wrapping_sub((*this).__size_)
    }
}

impl __vector_layout_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *const Component,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *const Tunable,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut FakeComponent,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut FileResult,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut Param, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut Rule, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut AmplifyStrategyInfo,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut ApiGenerator,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut ArgSpec, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut BuiltinFunction,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut BuiltinGlobal,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut BuiltinType,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut CaptureTrigger,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Generator,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut JsType, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut JsonValue, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut KnownKey, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Mutator,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut NativeFunction,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut OptionKey, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut ParamSpec, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut PrivateName,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut ShapesGenerator,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut Variable, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut WasmType, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Binding,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Expression,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut *mut Node, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Scope,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut Statement,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut SwitchCase,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut TemplateElement,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut VariableDeclarator,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_string_JsonValue,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_string_view_i32,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_string_view_string_view,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_u32_f64,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut ProgramPtr,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_string_view_eb05 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut string_view,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut GenReturnOverride_Accessor) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut CodeGen_BooleanMethodCall_Candidate) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut GenReturnOverride_Receiver) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const ViewInfo) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const BuiltinGlobal) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const Component) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const KnownKey) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const PrivateName) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const Program) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const Tunable) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const Variable) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ExpressionSimplifier_Slot) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut FakeComponent) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut FileResult) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Hit) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut HostObject) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Param) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut RarityState_Entry) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Rule) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ViewInfo) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut WasmBuilder_Global) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut AmplifyStrategyInfo) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ApiGenerator) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ArgSpec) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Builder_MemberSlot) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Builder_Slot) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BuiltinFunction) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BuiltinGlobal) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut BuiltinType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut CaptureTrigger) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ClassMemberPlan_Member) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut CoverageMap_Region) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut CoverageMap_WatchRun) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut DiscoveredApi) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut DiscoveredMember) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut EnumList) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Environment_DiscoveredSignatureEntry) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ExploreArg) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ExploreProbe) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Fuzzer_TargetFlagEntry) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut GenContext) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Generator) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut JsType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut JsonValue) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut KnownKey) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Mutator) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut NativeFunction) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut OptionKey) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut OptionsBag) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ParamSpec) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut PrivateName) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Reducer) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ShapesGenerator) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Tunable) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Variable) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut WasmSignature) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut WasmType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Arena_Destructor) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Arena_Segment) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Binding) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Expression) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Identifier) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Node) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut NodeSpan) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Parser_FunctionState) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Scope) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ScopeBuilder_AnnexBFunction) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ScopeBuilder_PendingReference) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Statement) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut SwitchCase) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut TemplateElement) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut VariableDeclarator) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_d135) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_Slot_Statement_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_string_JsonValue) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_string_view_bool) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_string_view_i32) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_string_view_Expression_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_string_view_string_view) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_u32_f64) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut ProgramPtr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Generator) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Mutator) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Reducer) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_Worker) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_Expression_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut vector_Statement_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_Statement_ptr) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_usize) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*const BuiltinGlobal>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<f32>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut FakeComponent>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<BuiltinFunction>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<BuiltinGlobal>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<BuiltinType>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<CaptureTrigger>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<ExploreProbe>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Generator>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<JsType>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<JsonValue>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Mutator>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<NativeFunction>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<PrivateName>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<Variable>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Binding>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Expression>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Node>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Scope>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut Statement>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<*mut SwitchCase>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<pair_string_JsonValue>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<pair_string_string>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<pair_string_view_i32>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<pair_string_view_string_view>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<pair_u32_f64>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_string_view_eb05 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<string_view>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __swap(this: *mut Self, __other: *mut Self) {
        swap_u32_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
        swap_usize(&raw mut (*this).__capacity_, &raw mut (*__other).__capacity_);
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __swap(this: *mut Self, __other: *mut Self) {
        swap_usize_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
        swap_usize(&raw mut (*this).__capacity_, &raw mut (*__other).__capacity_);
    }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_3c0c {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_string_view_eb05 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Accessor_f0ba) {
        __split_buffer_size_layout_0531::__relocate(
            __buffer as *mut __split_buffer_size_layout_0531,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Candidate_73d0) {
        __split_buffer_size_layout_d14b::__relocate(
            __buffer as *mut __split_buffer_size_layout_d14b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Receiver_bfb8) {
        __split_buffer_size_layout_88dc::__relocate(
            __buffer as *mut __split_buffer_size_layout_88dc,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_be98) {
        __split_buffer_size_layout_cc84::__relocate(
            __buffer as *mut __split_buffer_size_layout_cc84,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_d19a) {
        __split_buffer_size_layout_010d::__relocate(
            __buffer as *mut __split_buffer_size_layout_010d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_b7eb) {
        __split_buffer_size_layout_9627::__relocate(
            __buffer as *mut __split_buffer_size_layout_9627,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_e069) {
        __split_buffer_size_layout_9da5::__relocate(
            __buffer as *mut __split_buffer_size_layout_9da5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_a04a) {
        __split_buffer_size_layout_1db3::__relocate(
            __buffer as *mut __split_buffer_size_layout_1db3,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_01ce) {
        __split_buffer_size_layout_285a::__relocate(
            __buffer as *mut __split_buffer_size_layout_285a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_9d20) {
        __split_buffer_size_layout_66ed::__relocate(
            __buffer as *mut __split_buffer_size_layout_66ed,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Slot_516e) {
        __split_buffer_size_layout_5c62::__relocate(
            __buffer as *mut __split_buffer_size_layout_5c62,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Hit_883f) {
        __split_buffer_size_layout_54be::__relocate(
            __buffer as *mut __split_buffer_size_layout_54be,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_HostObject_4fb2) {
        __split_buffer_size_layout_9cc0::__relocate(
            __buffer as *mut __split_buffer_size_layout_9cc0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Param_3352) {
        __split_buffer_size_layout_d8f2::__relocate(
            __buffer as *mut __split_buffer_size_layout_d8f2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Entry_be79) {
        __split_buffer_size_layout_916b::__relocate(
            __buffer as *mut __split_buffer_size_layout_916b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Rule_a08e) {
        __split_buffer_size_layout_adc0::__relocate(
            __buffer as *mut __split_buffer_size_layout_adc0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ViewInfo_b169) {
        __split_buffer_size_layout_a088::__relocate(
            __buffer as *mut __split_buffer_size_layout_a088,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Global_758d) {
        __split_buffer_size_layout_c23a::__relocate(
            __buffer as *mut __split_buffer_size_layout_c23a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_MemberSlot_d1a3) {
        __split_buffer_size_layout_74ff::__relocate(
            __buffer as *mut __split_buffer_size_layout_74ff,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Slot_83f8) {
        __split_buffer_size_layout_2d31::__relocate(
            __buffer as *mut __split_buffer_size_layout_2d31,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_BuiltinFunction_54f8) {
        __split_buffer_size_layout_ece6::__relocate(
            __buffer as *mut __split_buffer_size_layout_ece6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_BuiltinGlobal_40b5) {
        __split_buffer_size_layout_ac33::__relocate(
            __buffer as *mut __split_buffer_size_layout_ac33,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_BuiltinType_b7db) {
        __split_buffer_size_layout_7f9a::__relocate(
            __buffer as *mut __split_buffer_size_layout_7f9a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_CaptureTrigger_69c2) {
        __split_buffer_size_layout_8342::__relocate(
            __buffer as *mut __split_buffer_size_layout_8342,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Member_ecce) {
        __split_buffer_size_layout_e214::__relocate(
            __buffer as *mut __split_buffer_size_layout_e214,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Region_4f05) {
        __split_buffer_size_layout_8802::__relocate(
            __buffer as *mut __split_buffer_size_layout_8802,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_WatchRun_88fc) {
        __split_buffer_size_layout_14d6::__relocate(
            __buffer as *mut __split_buffer_size_layout_14d6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_DiscoveredApi_90db) {
        __split_buffer_size_layout_5f45::__relocate(
            __buffer as *mut __split_buffer_size_layout_5f45,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_DiscoveredMember_74e2) {
        __split_buffer_size_layout_eda0::__relocate(
            __buffer as *mut __split_buffer_size_layout_eda0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_EnumList_8202) {
        __split_buffer_size_layout_fee3::__relocate(
            __buffer as *mut __split_buffer_size_layout_fee3,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_484a) {
        __split_buffer_size_layout_4d7e::__relocate(
            __buffer as *mut __split_buffer_size_layout_4d7e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ExploreArg_21f7) {
        __split_buffer_size_layout_6685::__relocate(
            __buffer as *mut __split_buffer_size_layout_6685,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ExploreProbe_039b) {
        __split_buffer_size_layout_42d0::__relocate(
            __buffer as *mut __split_buffer_size_layout_42d0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TargetFlagEntry_6e3e) {
        __split_buffer_size_layout_750e::__relocate(
            __buffer as *mut __split_buffer_size_layout_750e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_GenContext_90cf) {
        __split_buffer_size_layout_4347::__relocate(
            __buffer as *mut __split_buffer_size_layout_4347,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Generator_ptr_6cab) {
        __split_buffer_size_layout_0377::__relocate(
            __buffer as *mut __split_buffer_size_layout_0377,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_JsType_b5a1) {
        __split_buffer_size_layout_344a::__relocate(
            __buffer as *mut __split_buffer_size_layout_344a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_JsonValue_8b83) {
        __split_buffer_size_layout_9c88::__relocate(
            __buffer as *mut __split_buffer_size_layout_9c88,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_KnownKey_751b) {
        __split_buffer_size_layout_a836::__relocate(
            __buffer as *mut __split_buffer_size_layout_a836,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Mutator_ptr_aa2e) {
        __split_buffer_size_layout_f287::__relocate(
            __buffer as *mut __split_buffer_size_layout_f287,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_OptionsBag_a354) {
        __split_buffer_size_layout_dd37::__relocate(
            __buffer as *mut __split_buffer_size_layout_dd37,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_PrivateName_161a) {
        __split_buffer_size_layout_d69d::__relocate(
            __buffer as *mut __split_buffer_size_layout_d69d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Reducer_ptr_a5a6) {
        __split_buffer_size_layout_f472::__relocate(
            __buffer as *mut __split_buffer_size_layout_f472,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Tunable_ptr_cfb0) {
        __split_buffer_size_layout_993c::__relocate(
            __buffer as *mut __split_buffer_size_layout_993c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Variable_e2cb) {
        __split_buffer_size_layout_87be::__relocate(
            __buffer as *mut __split_buffer_size_layout_87be,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_WasmSignature_24fb) {
        __split_buffer_size_layout_66af::__relocate(
            __buffer as *mut __split_buffer_size_layout_66af,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_WasmType_95fc) {
        __split_buffer_size_layout_ae06::__relocate(
            __buffer as *mut __split_buffer_size_layout_ae06,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Destructor_5ecb) {
        __split_buffer_size_layout_8a17::__relocate(
            __buffer as *mut __split_buffer_size_layout_8a17,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Segment_fdfb) {
        __split_buffer_size_layout_c989::__relocate(
            __buffer as *mut __split_buffer_size_layout_c989,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Binding_ptr_04d1) {
        __split_buffer_size_layout_ad73::__relocate(
            __buffer as *mut __split_buffer_size_layout_ad73,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Expression_ptr_fe4e) {
        __split_buffer_size_layout_5f25::__relocate(
            __buffer as *mut __split_buffer_size_layout_5f25,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Identifier_ptr_a22b) {
        __split_buffer_size_layout_d97b::__relocate(
            __buffer as *mut __split_buffer_size_layout_d97b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Node_ptr_19c8) {
        __split_buffer_size_layout_bb28::__relocate(
            __buffer as *mut __split_buffer_size_layout_bb28,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_NodeSpan_7642) {
        __split_buffer_size_layout_82e6::__relocate(
            __buffer as *mut __split_buffer_size_layout_82e6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_FunctionState_b8b6) {
        __split_buffer_size_layout_0d99::__relocate(
            __buffer as *mut __split_buffer_size_layout_0d99,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Scope_ptr_f980) {
        __split_buffer_size_layout_4457::__relocate(
            __buffer as *mut __split_buffer_size_layout_4457,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_AnnexBFunction_c509) {
        __split_buffer_size_layout_4b4a::__relocate(
            __buffer as *mut __split_buffer_size_layout_4b4a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_PendingReference_0995) {
        __split_buffer_size_layout_8968::__relocate(
            __buffer as *mut __split_buffer_size_layout_8968,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Statement_ptr_0980) {
        __split_buffer_size_layout_7e84::__relocate(
            __buffer as *mut __split_buffer_size_layout_7e84,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_SwitchCase_ptr_0ac0) {
        __split_buffer_size_layout_cb09::__relocate(
            __buffer as *mut __split_buffer_size_layout_cb09,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_359c) {
        __split_buffer_size_layout_ebe3::__relocate(
            __buffer as *mut __split_buffer_size_layout_ebe3,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_90fa) {
        __split_buffer_size_layout_cfdf::__relocate(
            __buffer as *mut __split_buffer_size_layout_cfdf,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_c31a) {
        __split_buffer_size_layout_331a::__relocate(
            __buffer as *mut __split_buffer_size_layout_331a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_51ae) {
        __split_buffer_size_layout_7087::__relocate(
            __buffer as *mut __split_buffer_size_layout_7087,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_c3e2) {
        __split_buffer_size_layout_b612::__relocate(
            __buffer as *mut __split_buffer_size_layout_b612,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_c3fb) {
        __split_buffer_size_layout_982e::__relocate(
            __buffer as *mut __split_buffer_size_layout_982e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_75cb) {
        __split_buffer_size_layout_5696::__relocate(
            __buffer as *mut __split_buffer_size_layout_5696,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_8fcc) {
        __split_buffer_size_layout_7290::__relocate(
            __buffer as *mut __split_buffer_size_layout_7290,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_pair_u32_f64_9e20) {
        __split_buffer_size_layout_0165::__relocate(
            __buffer as *mut __split_buffer_size_layout_0165,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ProgramPtr_bd7f) {
        __split_buffer_size_layout_8845::__relocate(
            __buffer as *mut __split_buffer_size_layout_8845,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_thread_allocator_thread {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_thread_2c8b) {
        __split_buffer_size_layout_b7b8::__relocate(
            __buffer as *mut __split_buffer_size_layout_b7b8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_7e43) {
        __split_buffer_size_layout_29ac::__relocate(
            __buffer as *mut __split_buffer_size_layout_29ac,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_26b7) {
        __split_buffer_size_layout_e771::__relocate(
            __buffer as *mut __split_buffer_size_layout_e771,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_65bc) {
        __split_buffer_size_layout_2a23::__relocate(
            __buffer as *mut __split_buffer_size_layout_2a23,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_d768) {
        __split_buffer_size_layout_c8be::__relocate(
            __buffer as *mut __split_buffer_size_layout_c8be,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_44aa) {
        __split_buffer_size_layout_7b72::__relocate(
            __buffer as *mut __split_buffer_size_layout_7b72,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_f90e) {
        __split_buffer_size_layout_114d::__relocate(
            __buffer as *mut __split_buffer_size_layout_114d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_00c4) {
        __split_buffer_size_layout_5900::__relocate(
            __buffer as *mut __split_buffer_size_layout_5900,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_vector_usize_3f75) {
        __split_buffer_size_layout_41bc::__relocate(
            __buffer as *mut __split_buffer_size_layout_41bc,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_JsType_b5a1,
        __pivot: *mut JsType,
    ) -> *mut JsType {
        let result = __split_buffer_size_layout_344a::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_344a,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Variable_e2cb,
        __pivot: *mut Variable,
    ) -> *mut Variable {
        let result = __split_buffer_size_layout_87be::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_87be,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_WasmType_95fc,
        __pivot: *mut WasmType,
    ) -> *mut WasmType {
        let result = __split_buffer_size_layout_ae06::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_ae06,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Expression_ptr_fe4e,
        __pivot: *mut *mut Expression,
    ) -> *mut *mut Expression {
        let result = __split_buffer_size_layout_5f25::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_5f25,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Node_ptr_19c8,
        __pivot: *mut *mut Node,
    ) -> *mut *mut Node {
        let result = __split_buffer_size_layout_bb28::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_bb28,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Statement_ptr_0980,
        __pivot: *mut *mut Statement,
    ) -> *mut *mut Statement {
        let result = __split_buffer_size_layout_7e84::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_7e84,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_SwitchCase_ptr_0ac0,
        __pivot: *mut *mut SwitchCase,
    ) -> *mut *mut SwitchCase {
        let result = __split_buffer_size_layout_cb09::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_cb09,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_90fa,
        __pivot: *mut *mut VariableDeclarator,
    ) -> *mut *mut VariableDeclarator {
        let result = __split_buffer_size_layout_cfdf::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_cfdf,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_u32_a8d9,
        __pivot: *mut u32,
    ) -> *mut u32 {
        let result = __split_buffer_size_layout_9521::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_9521,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_usize_3b9e,
        __pivot: *mut usize,
    ) -> *mut usize {
        let result = __split_buffer_size_layout_9e88::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_9e88,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_thread_allocator_thread {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Accessor_allocator_Accessor {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut GenReturnOverride_Accessor {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Candidate_allocator_Candidate {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut CodeGen_BooleanMethodCall_Candidate {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Receiver_allocator_Receiver {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut GenReturnOverride_Receiver {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_012a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const ViewInfo { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_8fb2 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const BuiltinGlobal { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const Component { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_e31c {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const KnownKey { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_3f56 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const PrivateName { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_71cc {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const Program { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_cd4a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const Tunable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_c4ba {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const Variable { (*this).__begin_.add((*this).__size_) }
}

impl __Cr___vector_layout_Slot_allocator_Slot_6966e {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ExpressionSimplifier_Slot { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut FakeComponent { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_FileResult_allocator_FileResult {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut FileResult { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Hit_allocator_Hit {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Hit { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_HostObject_allocator_HostObject {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut HostObject { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Param { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut RarityState_Entry { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Rule_allocator_Rule {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Rule { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ViewInfo_allocator_ViewInfo {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ViewInfo { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Global_allocator_Global {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut WasmBuilder_Global { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_6a1d {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut AmplifyStrategyInfo { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ApiGenerator_6f78 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ApiGenerator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ArgSpec_allocator_ArgSpec {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ArgSpec { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_MemberSlot_allocator_MemberSlot {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Builder_MemberSlot { (*this).__begin_.add((*this).__size_) }
}

impl __Cr___vector_layout_Slot_allocator_Slot_03589 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Builder_Slot { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BuiltinFunction { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BuiltinGlobal { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut BuiltinType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut CaptureTrigger { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ClassMemberPlan_Member { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut CoverageMap_Region { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_WatchRun_allocator_WatchRun {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut CoverageMap_WatchRun { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut DiscoveredApi { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_DiscoveredMember_52f7 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut DiscoveredMember { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut EnumList { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Environment_DiscoveredSignatureEntry {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ExploreArg { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ExploreProbe { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TargetFlagEntry_5bc5 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Fuzzer_TargetFlagEntry { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_GenContext_allocator_GenContext {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut GenContext { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Generator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut JsType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut KnownKey { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Mutator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_NativeFunction_a7d1 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut NativeFunction { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_OptionKey_allocator_OptionKey {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut OptionKey { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut OptionsBag { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ParamSpec { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut PrivateName { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Reducer_ptr_5e4c {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Reducer { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ShapesGenerator_5727 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ShapesGenerator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Tunable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Variable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_WasmSignature_46ea {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut WasmSignature { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut WasmType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Destructor_allocator_Destructor {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Arena_Destructor { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Segment_allocator_Segment {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Arena_Segment { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Binding { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Expression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Node { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_NodeSpan_allocator_NodeSpan {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut NodeSpan { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_FunctionState_da08 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Parser_FunctionState { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Scope { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_AnnexBFunction_8f8b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ScopeBuilder_AnnexBFunction {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_PendingReference_57c8 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ScopeBuilder_PendingReference {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Statement { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut SwitchCase { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut TemplateElement { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut VariableDeclarator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_d818 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_d135 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_27ac {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_Slot_Statement_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_8c04 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_string_view_bool { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_2400 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_string_view_i32 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_c168 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_string_view_Expression_ptr {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_ec89 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_string_view_string_view {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_u32_f64 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut ProgramPtr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Generator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Mutator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Reducer { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_0178 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_Worker { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_b587 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_Expression_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_49ad {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut vector_Statement_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_81c2 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_Statement_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_vector_usize_b3ff {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_usize { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_180f {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *const Component {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_1049 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut FakeComponent {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Param_allocator_Param {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Param { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BuiltinFunction_9335 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const BuiltinFunction { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BuiltinGlobal_9739 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const BuiltinGlobal { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_BuiltinType_e2de {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const BuiltinType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_CaptureTrigger_d817 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const CaptureTrigger { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Member_allocator_Member {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const ClassMemberPlan_Member {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Region_allocator_Region {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const CoverageMap_Region {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_DiscoveredApi_aced {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const DiscoveredApi { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_EnumList_allocator_EnumList {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const EnumList { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ac5f {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Environment_DiscoveredSignatureEntry {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_ExploreArg_allocator_ExploreArg {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const ExploreArg { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ExploreProbe_8cef {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const ExploreProbe { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Generator_ptr_9aaf {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Generator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_JsType_allocator_JsType {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const JsType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_JsonValue_allocator_JsonValue {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_KnownKey_allocator_KnownKey {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const KnownKey { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Mutator_ptr_3fe1 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Mutator { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_OptionsBag_allocator_OptionsBag {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const OptionsBag { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ParamSpec_allocator_ParamSpec {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const ParamSpec { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_PrivateName_32e1 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const PrivateName { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Tunable_ptr_5f25 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Tunable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Variable_allocator_Variable {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const Variable { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_WasmType_allocator_WasmType {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const WasmType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Binding_ptr_c1ff {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Binding { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Expression_ptr_59df {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Expression { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Identifier_ptr_6396 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Identifier { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Node_ptr_allocator_Node_ptr {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Node { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Scope_ptr_allocator_Scope_ptr {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Scope { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Statement_ptr_9d74 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Statement { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_SwitchCase_ptr_df8a {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut SwitchCase { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_8427 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut TemplateElement {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_5062 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut VariableDeclarator {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_pair_string_f64_63a3 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const pair_string_f64 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_d615 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const pair_string_JsonValue {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_pair_u32_f64_08a3 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const pair_u32_f64 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ProgramPtr_allocator_ProgramPtr {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const ProgramPtr { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_4da7 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const unique_ptr_Generator {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_7e36 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const unique_ptr_Mutator {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_8281 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const unique_ptr_Reducer {
        (*this).__begin_.add((*this).__size_)
    }
}
