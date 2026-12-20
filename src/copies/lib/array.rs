// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_local_handle::{Local_String_, Local_Value};
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::lib::__utility::empty::__empty;
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::array::array_i32_4;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::temporal_rs_ArithmeticOverflow;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::temporal_rs_Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::temporal_rs_DisplayOffset;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::temporal_rs_DisplayTimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::temporal_rs_OffsetDisambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::temporal_rs_RoundingMode;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_effects_analyzer::BuiltinEffects;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::backend::instruction_selector::FlagsContinuation_ConditionalCompare;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::load_elimination::LoadElimination_AbstractField;
use crate::src::compiler::node::Node;
use crate::src::compiler::persistent_map::{
    PersistentMap_71cd_FocusedTree, PersistentMap_Node_ptr_FieldInfo_FocusedTree,
    PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree, PersistentMap_Node_ptr_aaa8_FocusedTree,
    PersistentMap_Node_ptr_b61d_FocusedTree, PersistentMap_Variable_Node_ptr_FocusedTree,
    PersistentMap_i32_5ccd_FocusedTree, PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree,
    PersistentMap_u32_289a_FocusedTree,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Simd128BinopOp_Kind, Simd128UnaryOp_Kind};
use crate::src::compiler::turboshaft::representations::{MaybeRegisterRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::Value;
use crate::src::copies::lib::__algorithm::equal::{equal_cd9a, equal_e369};
use crate::src::copies::lib::__algorithm::fill_n::{
    fill_n_0733, fill_n_4a4b, fill_n_isize_ptr_usize_isize, fill_n_u8_ptr_usize_u8,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_Entry_ptr_d80c0, __Cr___wrap_iter_const_Kind_ptr_15281, __Cr___wrap_iter_const_Kind_ptr_d300a,
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_7d33, __wrap_iter_Entry_ptr_ptr, __wrap_iter_InterruptLevel_ptr,
    __wrap_iter_PersistentNode_ptr, __wrap_iter_StubCache_ptr_ptr, __wrap_iter_ValueNode_ptr_ptr, __wrap_iter_cfea,
    __wrap_iter_const_DirectHandle_Name_ptr, __wrap_iter_const_Entry_ptr_ptr, __wrap_iter_const_ExternalPointerTag_ptr,
    __wrap_iter_const_FlagMetadata_ptr, __wrap_iter_const_OptionData_ptr, __wrap_iter_const_ValueAndType_ptr,
    __wrap_iter_const_ValueNode_ptr_ptr, __wrap_iter_const_XMMRegister_ptr, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_const_usize_ptr, __wrap_iter_f32_ptr,
    __wrap_iter_f64_ptr, __wrap_iter_i32_ptr, __wrap_iter_isize_ptr, __wrap_iter_pair_ArchInstResource_i8_ptr,
    __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr, __wrap_iter_pair_MutablePage_ptr_usize_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__optional::optional::optional_Value;
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1, integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3,
    integer_sequence_usize_0_1_2_3_4, integer_sequence_usize_0_1_2_3_4_5, integer_sequence_usize_0_1_2_3_4_5_6_7_8,
};
use crate::src::copies::lib::__utility::pair::{
    pair_60e3, pair_ArchInstResource_i8, pair_Builtin_JSEntryStub_ptr, pair_DirectHandle_String__f64_ptr,
    pair_MutablePage_ptr_usize, pair_b633,
};
use crate::src::execution::stack_guard::StackGuard_InterruptLevel;
use crate::src::flags::flags::FlagMetadata;
use crate::src::handles::handles::{DirectHandle_Name, DirectHandle_Object};
use crate::src::heap::concurrent_marking::MemoryChunkLiveBytesMap_Entry;
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::ic::stub_cache::StubCache;
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_Register_0_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
    ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
};
use crate::src::maglev::maglev_ir::{Field, ValueNode, ValueRepresentation};
use crate::src::objects::intl_objects::{
    Intl_CompactDisplay, Intl_MatcherOption, Intl_Notation, Intl_RoundingMode, Intl_RoundingPriority,
    Intl_TrailingZeroDisplay,
};
use crate::src::objects::js_break_iterator::JSV8BreakIterator_New_Type;
use crate::src::objects::js_collator::{CaseFirst, Sensitivity, Usage};
use crate::src::objects::js_date_time_format::{
    FormatMatcherOption, JSDateTimeFormat_DateTimeStyle, JSDateTimeFormat_HourCycle,
};
use crate::src::objects::js_display_names::{
    JSDisplayNames_Fallback, JSDisplayNames_LanguageDisplay, JSDisplayNames_Style, Type,
};
use crate::src::objects::js_duration_format::{JSDurationFormat_Display, JSDurationFormat_Style};
use crate::src::objects::js_list_format::{JSListFormat_Style, JSListFormat_Type};
use crate::src::objects::js_locale::{OptionData, ValueAndType};
use crate::src::objects::js_number_format::{CurrencyDisplay, CurrencySign, SignDisplay, UnitDisplay, UseGrouping};
use crate::src::objects::js_plural_rules::JSPluralRules_Type;
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormat_Numeric, Style};
use crate::src::objects::js_segmenter::JSSegmenter_Granularity;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::baseline::liftoff_register::RegClass;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface_Value;
use crate::src::wasm::function_body_decoder_impl::{
    ValueBase_FullValidationTag, ValueBase_NoValidationTag, WasmFullDecoder_FullValidationTag_EmptyInterface,
    WasmFullDecoder_NoValidationTag_6328, WasmFullDecoder_NoValidationTag_LiftoffCompiler,
    WasmFullDecoder_NoValidationTag_cbac, WasmFullDecoder_a2bc,
};
use crate::src::wasm::value_type::{GenericKind, StandardType};
use crate::src::wasm::wasm_module::WasmDebugSymbols;
use crate::src::wasm::wasm_opcodes::{WasmOpcode, WasmOpcodeSig};
use crate::src::zone::zone_containers::SmallZoneVector_MapRef_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Type_4 {
    pub __elems_: [JSV8BreakIterator_New_Type; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_12 {
    pub __elems_: [rt::MemberFn; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_15 {
    pub __elems_: [rt::MemberFn; 15],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_bool_17 {
    pub __elems_: [bool; 17],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_100 {
    pub __elems_: [i8; 100],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_108 {
    pub __elems_: [i8; 108],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_10 {
    pub __elems_: [i8; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_110 {
    pub __elems_: [i8; 110],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_11 {
    pub __elems_: [i8; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_128 {
    pub __elems_: [i8; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_13 {
    pub __elems_: [i8; 13],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_17 {
    pub __elems_: [i8; 17],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_20 {
    pub __elems_: [i8; 20],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_21 {
    pub __elems_: [i8; 21],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_22 {
    pub __elems_: [i8; 22],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_23 {
    pub __elems_: [i8; 23],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_24 {
    pub __elems_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_256 {
    pub __elems_: [i8; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_25 {
    pub __elems_: [i8; 25],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_26 {
    pub __elems_: [i8; 26],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_27 {
    pub __elems_: [i8; 27],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_28 {
    pub __elems_: [i8; 28],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_29 {
    pub __elems_: [i8; 29],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_30 {
    pub __elems_: [i8; 30],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_32 {
    pub __elems_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_33 {
    pub __elems_: [i8; 33],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_34 {
    pub __elems_: [i8; 34],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_35 {
    pub __elems_: [i8; 35],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_37 {
    pub __elems_: [i8; 37],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_38 {
    pub __elems_: [i8; 38],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_40 {
    pub __elems_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_48 {
    pub __elems_: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_50 {
    pub __elems_: [i8; 50],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_53 {
    pub __elems_: [i8; 53],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_56 {
    pub __elems_: [i8; 56],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_58 {
    pub __elems_: [i8; 58],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_5 {
    pub __elems_: [i8; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_64 {
    pub __elems_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_i8_6_a11ed {
    pub __elems_: [i8; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_73 {
    pub __elems_: [i8; 73],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_78 {
    pub __elems_: [i8; 78],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_8 {
    pub __elems_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_93 {
    pub __elems_: [i8; 93],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_const_i8_ptr_13 {
    pub __elems_: [*const i8; 13],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_const_i8_ptr_8 {
    pub __elems_: [*const i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_const_AbstractField_ptr_32 {
    pub __elems_: [*const LoadElimination_AbstractField; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_19063 {
    pub __elems_: [*const PersistentMap_i32_5ccd_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_49f08 {
    pub __elems_: [*const PersistentMap_71cd_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_8b457 {
    pub __elems_: [*const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_59fc2 {
    pub __elems_: [*const PersistentMap_u32_289a_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_30b83 {
    pub __elems_: [*const PersistentMap_Node_ptr_FieldInfo_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_736e0 {
    pub __elems_: [*const PersistentMap_Node_ptr_aaa8_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_bf513 {
    pub __elems_: [*const PersistentMap_Node_ptr_b61d_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_f6107 {
    pub __elems_: [*const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_const_FocusedTree_ptr_32_60ed0 {
    pub __elems_: [*const PersistentMap_Variable_Node_ptr_FocusedTree; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Entry_ptr_17 {
    pub __elems_: [*mut FreeList_Entry; 17],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_PersistentNode_256 {
    pub __elems_: [PersistentNode; 256],
}

impl array_PersistentNode_256 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).__elems_ as *mut PersistentNode, 256usize, |e_1| {
            *e_1 = PersistentNode::new()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_f64_4 {
    pub __elems_: [f64; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_f32_4 {
    pub __elems_: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_fn_256_2fc14 {
    pub __elems_: [Option<unsafe fn(*mut WasmFullDecoder_a2bc, WasmOpcode) -> i32>; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_fn_256_f82b5 {
    pub __elems_: [Option<unsafe fn(*mut WasmFullDecoder_FullValidationTag_EmptyInterface, WasmOpcode) -> i32>; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_fn_256_ff8f9 {
    pub __elems_: [Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_6328, WasmOpcode) -> i32>; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_fn_256_f07c6 {
    pub __elems_: [Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_LiftoffCompiler, WasmOpcode) -> i32>; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_fn_256_f2437 {
    pub __elems_: [Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_cbac, WasmOpcode) -> i32>; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_1000 {
    pub __elems_: [i32; 1000],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_10 {
    pub __elems_: [i32; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_12 {
    pub __elems_: [i32; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_13 {
    pub __elems_: [i32; 13],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_999 {
    pub __elems_: [i32; 999],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_isize_2 {
    pub __elems_: [isize; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_isize_67 {
    pub __elems_: [isize; 67],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_16 {
    pub __elems_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_i8_6_dcb42 {
    pub __elems_: [i8; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_array_bool_17_17 {
    pub __elems_: [array_bool_17; 17],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_array_u8_8_4 {
    pub __elems_: [array_u8_8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_array_StandardType_17_17 {
    pub __elems_: [array_StandardType_17; 17],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_optional_Value_21 {
    pub __elems_: [optional_Value; 21],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_96eb {
    pub __elems_: [pair_b633; 53],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_426c {
    pub __elems_: [pair_60e3; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_pair_Builtin_JSEntryStub_ptr_3 {
    pub __elems_: [pair_Builtin_JSEntryStub_ptr; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_70b4 {
    pub __elems_: [pair_DirectHandle_String__f64_ptr; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_pair_MutablePage_ptr_usize_128 {
    pub __elems_: [pair_MutablePage_ptr_usize; 128],
}

impl array_pair_MutablePage_ptr_usize_128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).__elems_ as *mut pair_MutablePage_ptr_usize, 128usize, |e_1| {
            *e_1 = pair_MutablePage_ptr_usize::new_6fea()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_pair_ArchInstResource_i8_6 {
    pub __elems_: [pair_ArchInstResource_i8; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_12 {
    pub __elems_: [string_view; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_1 {
    pub __elems_: [string_view; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_20 {
    pub __elems_: [string_view; 20],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_21 {
    pub __elems_: [string_view; 21],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_2 {
    pub __elems_: [string_view; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_3 {
    pub __elems_: [string_view; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_4 {
    pub __elems_: [string_view; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_5 {
    pub __elems_: [string_view; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_6 {
    pub __elems_: [string_view; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_7 {
    pub __elems_: [string_view; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_string_view_9 {
    pub __elems_: [string_view; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ArithmeticOverflow_2 {
    pub __elems_: [temporal_rs_ArithmeticOverflow; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Disambiguation_4 {
    pub __elems_: [temporal_rs_Disambiguation; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DisplayCalendar_4 {
    pub __elems_: [temporal_rs_DisplayCalendar; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DisplayOffset_2 {
    pub __elems_: [temporal_rs_DisplayOffset; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DisplayTimeZone_3 {
    pub __elems_: [temporal_rs_DisplayTimeZone; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_OffsetDisambiguation_4 {
    pub __elems_: [temporal_rs_OffsetDisambiguation; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_RoundingMode_9_0aeab {
    pub __elems_: [temporal_rs_RoundingMode; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TransitionDirection_2 {
    pub __elems_: [temporal_rs_TransitionDirection; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_16 {
    pub __elems_: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_2011 {
    pub __elems_: [u8; 2011],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_2048 {
    pub __elems_: [u8; 2048],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_31 {
    pub __elems_: [u8; 31],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_32 {
    pub __elems_: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_4 {
    pub __elems_: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_8 {
    pub __elems_: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_1032 {
    pub __elems_: [u32; 1032],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_9 {
    pub __elems_: [u32; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_usize_3 {
    pub __elems_: [usize; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_usize_4 {
    pub __elems_: [usize; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_usize_5 {
    pub __elems_: [usize; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u16_13 {
    pub __elems_: [u16; 13],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u16_8 {
    pub __elems_: [u16; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Local_String__1 {
    pub __elems_: [Local_String_; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Local_Value_1 {
    pub __elems_: [Local_Value; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CaseFirst_3 {
    pub __elems_: [CaseFirst; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CurrencyDisplay_4 {
    pub __elems_: [CurrencyDisplay; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CurrencySign_2 {
    pub __elems_: [CurrencySign; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_FlagMetadata_1000 {
    pub __elems_: [FlagMetadata; 1000],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_OptionData_7 {
    pub __elems_: [OptionData; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Sensitivity_4 {
    pub __elems_: [Sensitivity; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_SignDisplay_5 {
    pub __elems_: [SignDisplay; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Style_3_e52ba {
    pub __elems_: [Style; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Style_4_94e84 {
    pub __elems_: [crate::src::objects::js_number_format::Style; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Type_6 {
    pub __elems_: [Type; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_UnitDisplay_3 {
    pub __elems_: [UnitDisplay; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Usage_2 {
    pub __elems_: [Usage; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_UseGrouping_3 {
    pub __elems_: [UseGrouping; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueAndType_8 {
    pub __elems_: [ValueAndType; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Builtin_157 {
    pub __elems_: [Builtin; 157],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Builtin_28 {
    pub __elems_: [Builtin; 28],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_BuiltinEffects_2537 {
    pub __elems_: [BuiltinEffects; 2537],
}

impl array_BuiltinEffects_2537 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).__elems_ as *mut BuiltinEffects, 2537usize, |e_1| {
            *e_1 = BuiltinEffects::new()
        });
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut BuiltinEffects, 2537usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Name_2 {
    pub __elems_: [DirectHandle_Name; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Name_3 {
    pub __elems_: [DirectHandle_Name; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Object_1 {
    pub __elems_: [DirectHandle_Object; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DirectHandle_Object_2 {
    pub __elems_: [DirectHandle_Object; 2],
}

impl array_DirectHandle_Object_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([DirectHandle_Object; 2]);
                rt::construct_array(&raw mut v_1 as *mut DirectHandle_Object, 2usize, |e_2| {
                    *e_2 = DirectHandle_Object::new()
                });
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_FormatMatcherOption_2 {
    pub __elems_: [FormatMatcherOption; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_CompactDisplay_2 {
    pub __elems_: [Intl_CompactDisplay; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MatcherOption_2 {
    pub __elems_: [Intl_MatcherOption; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Notation_4 {
    pub __elems_: [Intl_Notation; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_RoundingMode_9_5dca4 {
    pub __elems_: [Intl_RoundingMode; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RoundingPriority_3 {
    pub __elems_: [Intl_RoundingPriority; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_TrailingZeroDisplay_2 {
    pub __elems_: [Intl_TrailingZeroDisplay; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_DateTimeStyle_4 {
    pub __elems_: [JSDateTimeFormat_DateTimeStyle; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_HourCycle_4 {
    pub __elems_: [JSDateTimeFormat_HourCycle; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Fallback_2 {
    pub __elems_: [JSDisplayNames_Fallback; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_LanguageDisplay_2 {
    pub __elems_: [JSDisplayNames_LanguageDisplay; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Style_3_c2be5 {
    pub __elems_: [JSDisplayNames_Style; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Display_2 {
    pub __elems_: [JSDurationFormat_Display; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Style_4_beb81 {
    pub __elems_: [JSDurationFormat_Style; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Style_3_afd1e {
    pub __elems_: [JSListFormat_Style; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Type_3 {
    pub __elems_: [JSListFormat_Type; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Type_2 {
    pub __elems_: [JSPluralRules_Type; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Numeric_2 {
    pub __elems_: [JSRelativeTimeFormat_Numeric; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Granularity_3 {
    pub __elems_: [JSSegmenter_Granularity; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineRepresentation_1 {
    pub __elems_: [MachineRepresentation; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineRepresentation_2 {
    pub __elems_: [MachineRepresentation; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineRepresentation_3 {
    pub __elems_: [MachineRepresentation; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Entry_32 {
    pub __elems_: [MemoryChunkLiveBytesMap_Entry; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Register_1 {
    pub __elems_: [Register; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Register_2 {
    pub __elems_: [Register; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Register_3 {
    pub __elems_: [Register; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Register_4 {
    pub __elems_: [Register; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Register_5 {
    pub __elems_: [Register; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Register_6 {
    pub __elems_: [Register; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_SmallZoneVector_MapRef_2_3 {
    pub __elems_: [SmallZoneVector_MapRef_2; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_SmallZoneVector_MapRef_2_4 {
    pub __elems_: [SmallZoneVector_MapRef_2; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_InterruptLevel_3 {
    pub __elems_: [StackGuard_InterruptLevel; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_StubCache_ptr_4 {
    pub __elems_: [*mut StubCache; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Tagged_Object_2 {
    pub __elems_: [Tagged_Object; 2],
}

impl array_Tagged_Object_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([Tagged_Object; 2]);
                rt::construct_array(&raw mut v_1 as *mut Tagged_Object, 2usize, |e_2| *e_2 = Tagged_Object::new());
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_XMMRegister_3 {
    pub __elems_: [XMMRegister; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_XMMRegister_4 {
    pub __elems_: [XMMRegister; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_XMMRegister_7 {
    pub __elems_: [XMMRegister; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ConditionalCompare_4 {
    pub __elems_: [FlagsContinuation_ConditionalCompare; 4],
}

impl array_ConditionalCompare_4 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([FlagsContinuation_ConditionalCompare; 4]);
                rt::construct_array(&raw mut v_1 as *mut FlagsContinuation_ConditionalCompare, 4usize, |e_2| {
                    *e_2 = FlagsContinuation_ConditionalCompare::new()
                });
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_LifetimePosition_32 {
    pub __elems_: [LifetimePosition; 32],
}

impl array_LifetimePosition_32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [LifetimePosition; 32]);
                rt::construct_array(v_1 as *mut LifetimePosition, 32usize, |e_2| *e_2 = LifetimePosition::new());
                *v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_10 {
    pub __elems_: [*mut Node; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_11 {
    pub __elems_: [*mut Node; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_1 {
    pub __elems_: [*mut Node; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_2 {
    pub __elems_: [*mut Node; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_3 {
    pub __elems_: [*mut Node; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_4 {
    pub __elems_: [*mut Node; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_5 {
    pub __elems_: [*mut Node; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_6 {
    pub __elems_: [*mut Node; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_7 {
    pub __elems_: [*mut Node; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_8 {
    pub __elems_: [*mut Node; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_9 {
    pub __elems_: [*mut Node; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MaybeRegisterRepresentation_1 {
    pub __elems_: [MaybeRegisterRepresentation; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MaybeRegisterRepresentation_2 {
    pub __elems_: [MaybeRegisterRepresentation; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MaybeRegisterRepresentation_3 {
    pub __elems_: [MaybeRegisterRepresentation; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MaybeRegisterRepresentation_4 {
    pub __elems_: [MaybeRegisterRepresentation; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_OpIndex_2 {
    pub __elems_: [OpIndex; 2],
}

impl array_OpIndex_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([OpIndex; 2]);
                rt::construct_array(&raw mut v_1 as *mut OpIndex, 2usize, |e_2| *e_2 = OpIndex::new());
                v_1
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RegisterRepresentation_1 {
    pub __elems_: [RegisterRepresentation; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RegisterRepresentation_2 {
    pub __elems_: [RegisterRepresentation; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RegisterRepresentation_3 {
    pub __elems_: [RegisterRepresentation; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RegisterRepresentation_6 {
    pub __elems_: [RegisterRepresentation; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Kind_6 {
    pub __elems_: [Simd128BinopOp_Kind; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Kind_10 {
    pub __elems_: [Simd128UnaryOp_Kind; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_2_13f2e {
    pub __elems_: [Value; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_3_17d18 {
    pub __elems_: [Value; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_4_b269c {
    pub __elems_: [Value; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_5_4e192 {
    pub __elems_: [Value; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_GapMoveTargets_16_61236 {
    pub __elems_: [ParallelMoveResolver_Register_0_GapMoveTargets; 16],
}

impl __Cr_array_GapMoveTargets_16_61236 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut ParallelMoveResolver_Register_0_GapMoveTargets, 16usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_GapMoveTargets_16_122e2 {
    pub __elems_: [ParallelMoveResolver_Register_1_GapMoveTargets; 16],
}

impl __Cr_array_GapMoveTargets_16_122e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut ParallelMoveResolver_Register_1_GapMoveTargets, 16usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_GapMoveTargets_16_2e1ba {
    pub __elems_: [ParallelMoveResolver_XMMRegister_0_GapMoveTargets; 16],
}

impl __Cr_array_GapMoveTargets_16_2e1ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets, 16usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueNode_ptr_16 {
    pub __elems_: [*mut ValueNode; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueNode_ptr_1 {
    pub __elems_: [*mut ValueNode; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueNode_ptr_2 {
    pub __elems_: [*mut ValueNode; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueNode_ptr_3 {
    pub __elems_: [*mut ValueNode; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueNode_ptr_4 {
    pub __elems_: [*mut ValueNode; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueNode_ptr_6 {
    pub __elems_: [*mut ValueNode; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueRepresentation_1 {
    pub __elems_: [ValueRepresentation; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueRepresentation_2 {
    pub __elems_: [ValueRepresentation; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueRepresentation_3 {
    pub __elems_: [ValueRepresentation; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueRepresentation_4 {
    pub __elems_: [ValueRepresentation; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueRepresentation_5 {
    pub __elems_: [ValueRepresentation; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_10 {
    pub __elems_: [Field; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_12 {
    pub __elems_: [Field; 12],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_13 {
    pub __elems_: [Field; 13],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_2 {
    pub __elems_: [Field; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_3 {
    pub __elems_: [Field; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_4 {
    pub __elems_: [Field; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_5 {
    pub __elems_: [Field; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Field_6 {
    pub __elems_: [Field; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_2_a41d5 {
    pub __elems_: [crate::src::wasm::turboshaft_graph_interface::Value; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_3_5dbe4 {
    pub __elems_: [crate::src::wasm::turboshaft_graph_interface::Value; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_4_2ec2d {
    pub __elems_: [crate::src::wasm::turboshaft_graph_interface::Value; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_5_73f44 {
    pub __elems_: [crate::src::wasm::turboshaft_graph_interface::Value; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_Value_2_d06a1 {
    pub __elems_: [ConstantExpressionInterface_Value; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_GenericKind_27 {
    pub __elems_: [GenericKind; 27],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_GenericKind_31 {
    pub __elems_: [GenericKind; 31],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RegClass_11 {
    pub __elems_: [RegClass; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_StandardType_17 {
    pub __elems_: [StandardType; 17],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_FullValidationTag_2 {
    pub __elems_: [ValueBase_FullValidationTag; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_FullValidationTag_3 {
    pub __elems_: [ValueBase_FullValidationTag; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_FullValidationTag_4 {
    pub __elems_: [ValueBase_FullValidationTag; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_FullValidationTag_5 {
    pub __elems_: [ValueBase_FullValidationTag; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_NoValidationTag_2 {
    pub __elems_: [ValueBase_NoValidationTag; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_NoValidationTag_3 {
    pub __elems_: [ValueBase_NoValidationTag; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_NoValidationTag_4 {
    pub __elems_: [ValueBase_NoValidationTag; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_ValueBase_NoValidationTag_5 {
    pub __elems_: [ValueBase_NoValidationTag; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmDebugSymbols_3 {
    pub __elems_: [WasmDebugSymbols; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_WasmOpcodeSig_256 {
    pub __elems_: [WasmOpcodeSig; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_108 {
    pub __elems_: [rt::MemberFn; 108],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_111 {
    pub __elems_: [rt::MemberFn; 111],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_112 {
    pub __elems_: [rt::MemberFn; 112],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_122 {
    pub __elems_: [rt::MemberFn; 122],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_140 {
    pub __elems_: [rt::MemberFn; 140],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_154 {
    pub __elems_: [rt::MemberFn; 154],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_233 {
    pub __elems_: [rt::MemberFn; 233],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_42 {
    pub __elems_: [rt::MemberFn; 42],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_43 {
    pub __elems_: [rt::MemberFn; 43],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_44 {
    pub __elems_: [rt::MemberFn; 44],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_45 {
    pub __elems_: [rt::MemberFn; 45],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_48 {
    pub __elems_: [rt::MemberFn; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_51 {
    pub __elems_: [rt::MemberFn; 51],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_56 {
    pub __elems_: [rt::MemberFn; 56],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_94 {
    pub __elems_: [rt::MemberFn; 94],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_member_95 {
    pub __elems_: [rt::MemberFn; 95],
}

impl array_isize_67 {
    #[inline]
    pub unsafe fn fill(this: *mut Self, __u: *const isize) { fill_n_isize_ptr_usize_isize(Self::data(this), 67, __u); }
}

impl array_u8_32 {
    #[inline]
    pub unsafe fn fill(this: *mut Self, __u: *const u8) { fill_n_u8_ptr_usize_u8(Self::data(this), 32, __u); }
}

impl array_LifetimePosition_32 {
    #[inline]
    pub unsafe fn fill(this: *mut Self, __u: *const LifetimePosition) { fill_n_4a4b(Self::data(this), 32, __u); }
}

impl array_ValueNode_ptr_6 {
    #[inline]
    pub unsafe fn fill(this: *mut Self, __u: *const *mut ValueNode) { fill_n_0733(Self::data(this), 6, __u); }
}

impl array_i8_256 {
    // iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_8ef6d(Self::data(this))
    }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Entry_ptr_ptr {
        __wrap_iter_Entry_ptr_ptr::new(Self::data(this))
    }
}

impl array_PersistentNode_256 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_PersistentNode_ptr {
        __wrap_iter_PersistentNode_ptr::new(Self::data(this))
    }
}

impl array_f64_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(Self::data(this)) }
}

impl array_f32_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(Self::data(this)) }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i32_ptr { __wrap_iter_i32_ptr::new(Self::data(this)) }
}

impl array_isize_67 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_isize_ptr { __wrap_iter_isize_ptr::new(Self::data(this)) }
}

impl array_pair_Builtin_JSEntryStub_ptr_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr {
        __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr::new(Self::data(this))
    }
}

impl array_70b4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_cfea { __wrap_iter_cfea::new(Self::data(this)) }
}

impl array_pair_MutablePage_ptr_usize_128 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_pair_MutablePage_ptr_usize_ptr {
        __wrap_iter_pair_MutablePage_ptr_usize_ptr::new(Self::data(this))
    }
}

impl array_pair_ArchInstResource_i8_6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_pair_ArchInstResource_i8_ptr {
        __wrap_iter_pair_ArchInstResource_i8_ptr::new(Self::data(this))
    }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this)) }
}

impl array_u8_2048 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this)) }
}

impl array_u8_32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this)) }
}

impl array_Entry_32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __Cr___wrap_iter_Entry_ptr_d80c0 {
        __Cr___wrap_iter_Entry_ptr_d80c0::new(Self::data(this))
    }
}

impl array_InterruptLevel_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_InterruptLevel_ptr {
        __wrap_iter_InterruptLevel_ptr::new(Self::data(this))
    }
}

impl array_StubCache_ptr_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_StubCache_ptr_ptr {
        __wrap_iter_StubCache_ptr_ptr::new(Self::data(this))
    }
}

impl array_ValueNode_ptr_1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this))
    }
}

impl array_ValueNode_ptr_2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this))
    }
}

impl array_ValueNode_ptr_3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this))
    }
}

impl array_ValueNode_ptr_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this))
    }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_Entry_ptr_ptr {
        __wrap_iter_const_Entry_ptr_ptr::new(Self::data_const(this))
    }
}

impl array_i32_1000 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(Self::data(this))
    }
}

impl array_96eb {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_7d33 { __wrap_iter_7d33::new(Self::data(this)) }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this))
    }
}

impl array_u8_32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this))
    }
}

impl array_u8_4 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this))
    }
}

impl array_u8_8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this))
    }
}

impl array_u32_1032 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_u32_ptr {
        __wrap_iter_const_u32_ptr::new(Self::data(this))
    }
}

impl array_usize_4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_usize_ptr {
        __wrap_iter_const_usize_ptr::new(Self::data(this))
    }
}

impl array_u16_13 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(Self::data(this))
    }
}

impl array_u16_8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(Self::data(this))
    }
}

impl array_FlagMetadata_1000 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_FlagMetadata_ptr {
        __wrap_iter_const_FlagMetadata_ptr::new(Self::data(this))
    }
}

impl array_OptionData_7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_OptionData_ptr {
        __wrap_iter_const_OptionData_ptr::new(Self::data(this))
    }
}

impl array_ValueAndType_8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_ValueAndType_ptr {
        __wrap_iter_const_ValueAndType_ptr::new(Self::data(this))
    }
}

impl array_DirectHandle_Name_2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_DirectHandle_Name_ptr {
        __wrap_iter_const_DirectHandle_Name_ptr::new(Self::data(this))
    }
}

impl array_DirectHandle_Name_3 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_DirectHandle_Name_ptr {
        __wrap_iter_const_DirectHandle_Name_ptr::new(Self::data(this))
    }
}

impl array_Kind_6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_Kind_ptr_15281 {
        __Cr___wrap_iter_const_Kind_ptr_15281::new(Self::data(this))
    }
}

impl array_Kind_10 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __Cr___wrap_iter_const_Kind_ptr_d300a {
        __Cr___wrap_iter_const_Kind_ptr_d300a::new(Self::data(this))
    }
}

impl array_ValueNode_ptr_6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_ValueNode_ptr_ptr {
        __wrap_iter_const_ValueNode_ptr_ptr::new(Self::data_const(this))
    }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Entry_ptr_ptr {
        __wrap_iter_Entry_ptr_ptr::new(Self::data(this).add(17))
    }
}

impl array_PersistentNode_256 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_PersistentNode_ptr {
        __wrap_iter_PersistentNode_ptr::new(Self::data(this).add(256))
    }
}

impl array_f64_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(Self::data(this).add(4)) }
}

impl array_f32_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(Self::data(this).add(4)) }
}

impl array_pair_Builtin_JSEntryStub_ptr_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr {
        __wrap_iter_pair_Builtin_JSEntryStub_ptr_ptr::new(Self::data(this).add(3))
    }
}

impl array_70b4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_cfea { __wrap_iter_cfea::new(Self::data(this).add(10)) }
}

impl array_pair_MutablePage_ptr_usize_128 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_pair_MutablePage_ptr_usize_ptr {
        __wrap_iter_pair_MutablePage_ptr_usize_ptr::new(Self::data(this).add(128))
    }
}

impl array_pair_ArchInstResource_i8_6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_pair_ArchInstResource_i8_ptr {
        __wrap_iter_pair_ArchInstResource_i8_ptr::new(Self::data(this).add(6))
    }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this).add(16)) }
}

impl array_u8_2048 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(Self::data(this).add(2048)) }
}

impl array_Entry_32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __Cr___wrap_iter_Entry_ptr_d80c0 {
        __Cr___wrap_iter_Entry_ptr_d80c0::new(Self::data(this).add(32))
    }
}

impl array_InterruptLevel_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_InterruptLevel_ptr {
        __wrap_iter_InterruptLevel_ptr::new(Self::data(this).add(3))
    }
}

impl array_StubCache_ptr_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_StubCache_ptr_ptr {
        __wrap_iter_StubCache_ptr_ptr::new(Self::data(this).add(4))
    }
}

impl array_ValueNode_ptr_1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this).add(1))
    }
}

impl array_ValueNode_ptr_2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this).add(2))
    }
}

impl array_ValueNode_ptr_3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this).add(3))
    }
}

impl array_ValueNode_ptr_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this).add(4))
    }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_Entry_ptr_ptr {
        __wrap_iter_const_Entry_ptr_ptr::new(Self::data_const(this).add(17))
    }
}

impl array_i32_1000 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(Self::data(this).add(1000))
    }
}

impl array_96eb {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_7d33 { __wrap_iter_7d33::new(Self::data(this).add(53)) }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this).add(16))
    }
}

impl array_u8_32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u8_ptr {
        __wrap_iter_const_u8_ptr::new(Self::data_const(this).add(32))
    }
}

impl array_u32_1032 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_u32_ptr {
        __wrap_iter_const_u32_ptr::new(Self::data(this).add(1032))
    }
}

impl array_usize_4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_usize_ptr {
        __wrap_iter_const_usize_ptr::new(Self::data(this).add(4))
    }
}

impl array_u16_13 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(Self::data(this).add(13))
    }
}

impl array_u16_8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(Self::data(this).add(8))
    }
}

impl array_FlagMetadata_1000 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_FlagMetadata_ptr {
        __wrap_iter_const_FlagMetadata_ptr::new(Self::data(this).add(1000))
    }
}

impl array_OptionData_7 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_OptionData_ptr {
        __wrap_iter_const_OptionData_ptr::new(Self::data(this).add(7))
    }
}

impl array_ValueAndType_8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_ValueAndType_ptr {
        __wrap_iter_const_ValueAndType_ptr::new(Self::data(this).add(8))
    }
}

impl array_DirectHandle_Name_2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_DirectHandle_Name_ptr {
        __wrap_iter_const_DirectHandle_Name_ptr::new(Self::data(this).add(2))
    }
}

impl array_DirectHandle_Name_3 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_DirectHandle_Name_ptr {
        __wrap_iter_const_DirectHandle_Name_ptr::new(Self::data(this).add(3))
    }
}

impl array_Kind_6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_Kind_ptr_15281 {
        __Cr___wrap_iter_const_Kind_ptr_15281::new(Self::data(this).add(6))
    }
}

impl array_Kind_10 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __Cr___wrap_iter_const_Kind_ptr_d300a {
        __Cr___wrap_iter_const_Kind_ptr_d300a::new(Self::data(this).add(10))
    }
}

impl array_ValueNode_ptr_6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_ValueNode_ptr_ptr {
        __wrap_iter_const_ValueNode_ptr_ptr::new(Self::data_const(this).add(6))
    }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter_const_Entry_ptr_ptr { Self::begin_const(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __wrap_iter_const_Entry_ptr_ptr { Self::end_const(this) }
}

impl array_member_12 {
    // capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 12 }
}

impl array_member_15 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 15 }
}

impl array_i8_128 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 128 }
}

impl array_i8_256 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 256 }
}

impl array_const_AbstractField_ptr_32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 32 }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 17 }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn size(self) -> usize { 4 }
}

impl array_BuiltinEffects_2537 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 2537 }
}

impl array_DirectHandle_Object_1 {
    #[inline]
    pub unsafe fn size(self) -> usize { 1 }
}

impl array_DirectHandle_Object_2 {
    #[inline]
    pub unsafe fn size(self) -> usize { 2 }
}

impl array_MachineRepresentation_1 {
    #[inline]
    pub unsafe fn size(self) -> usize { 1 }
}

impl array_MachineRepresentation_2 {
    #[inline]
    pub unsafe fn size(self) -> usize { 2 }
}

impl array_MachineRepresentation_3 {
    #[inline]
    pub unsafe fn size(self) -> usize { 3 }
}

impl array_SmallZoneVector_MapRef_2_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 3 }
}

impl array_SmallZoneVector_MapRef_2_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 4 }
}

impl array_Node_ptr_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 10 }
}

impl array_Node_ptr_11 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 11 }
}

impl array_Node_ptr_1 {
    #[inline]
    pub unsafe fn size(self) -> usize { 1 }
}

impl array_Node_ptr_2 {
    #[inline]
    pub unsafe fn size(self) -> usize { 2 }
}

impl array_Node_ptr_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 3 }
}

impl array_Node_ptr_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 4 }
}

impl array_Node_ptr_5 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 5 }
}

impl array_Node_ptr_6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 6 }
}

impl array_Node_ptr_7 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 7 }
}

impl array_Node_ptr_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 8 }
}

impl array_Node_ptr_9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 9 }
}

impl array_MaybeRegisterRepresentation_1 {
    #[inline]
    pub unsafe fn size(self) -> usize { 1 }
}

impl array_MaybeRegisterRepresentation_2 {
    #[inline]
    pub unsafe fn size(self) -> usize { 2 }
}

impl array_MaybeRegisterRepresentation_3 {
    #[inline]
    pub unsafe fn size(self) -> usize { 3 }
}

impl array_MaybeRegisterRepresentation_4 {
    #[inline]
    pub unsafe fn size(self) -> usize { 4 }
}

impl array_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn size(self) -> usize { 1 }
}

impl array_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn size(self) -> usize { 2 }
}

impl array_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn size(self) -> usize { 3 }
}

impl array_ValueNode_ptr_1 {
    #[inline]
    pub unsafe fn size(self) -> usize { 1 }
}

impl array_ValueNode_ptr_2 {
    #[inline]
    pub unsafe fn size(self) -> usize { 2 }
}

impl array_ValueNode_ptr_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 3 }
}

impl array_ValueNode_ptr_4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 4 }
}

impl array_WasmDebugSymbols_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 3 }
}

impl array_member_108 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 108 }
}

impl array_member_111 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 111 }
}

impl array_member_112 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 112 }
}

impl array_member_122 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 122 }
}

impl array_member_140 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 140 }
}

impl array_member_154 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 154 }
}

impl array_member_233 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 233 }
}

impl array_member_42 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 42 }
}

impl array_member_43 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 43 }
}

impl array_member_44 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 44 }
}

impl array_member_45 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 45 }
}

impl array_member_48 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 48 }
}

impl array_member_51 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 51 }
}

impl array_member_56 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 56 }
}

impl array_member_94 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 94 }
}

impl array_member_95 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 95 }
}

impl array_i8_10 {
    // element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 10,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl array_i8_128 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 128,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl array_i8_24 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 24,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl array_i8_256 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl array_const_AbstractField_ptr_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const LoadElimination_AbstractField {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const LoadElimination_AbstractField).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_19063 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_i32_5ccd_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_i32_5ccd_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_49f08 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_71cd_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_71cd_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_8b457 {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        __n: usize,
    ) -> *mut *const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_pair_Node_ptr_usize_NodeWithType_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_59fc2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_u32_289a_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_u32_289a_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_30b83 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_Node_ptr_FieldInfo_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_Node_ptr_FieldInfo_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_736e0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_Node_ptr_aaa8_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_Node_ptr_aaa8_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_bf513 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_Node_ptr_b61d_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_Node_ptr_b61d_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_f6107 {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        __n: usize,
    ) -> *mut *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_Node_ptr_FieldOrElementValue_FocusedTree).add(__n)
    }
}

impl __Cr_array_const_FocusedTree_ptr_32_60ed0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const PersistentMap_Variable_Node_ptr_FocusedTree {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *const PersistentMap_Variable_Node_ptr_FocusedTree).add(__n)
    }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut FreeList_Entry {
        rt::check!(
            __n < 17,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut FreeList_Entry).add(__n)
    }
}

impl array_PersistentNode_256 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut PersistentNode {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut PersistentNode).add(__n)
    }
}

impl array_f64_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut f64 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut f64).add(__n)
    }
}

impl array_f32_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut f32 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut f32).add(__n)
    }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i32 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i32).add(__n)
    }
}

impl array_isize_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut isize {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut isize).add(__n)
    }
}

impl array_isize_67 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut isize {
        rt::check!(
            __n < 67,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut isize).add(__n)
    }
}

impl array_i8_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl __Cr_array_i8_6_dcb42 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl array_pair_MutablePage_ptr_usize_128 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut pair_MutablePage_ptr_usize {
        rt::check!(
            __n < 128,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut pair_MutablePage_ptr_usize).add(__n)
    }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u8 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u8).add(__n)
    }
}

impl array_u8_2048 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u8 {
        rt::check!(
            __n < 2048,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u8).add(__n)
    }
}

impl array_u32_9 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 9,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }
}

impl array_Builtin_28 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Builtin {
        rt::check!(
            __n < 28,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Builtin).add(__n)
    }
}

impl array_BuiltinEffects_2537 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut BuiltinEffects {
        rt::check!(
            __n < 2537,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut BuiltinEffects).add(__n)
    }
}

impl array_DirectHandle_Object_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut DirectHandle_Object {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut DirectHandle_Object).add(__n)
    }
}

impl array_Entry_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut MemoryChunkLiveBytesMap_Entry {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut MemoryChunkLiveBytesMap_Entry).add(__n)
    }
}

impl array_Register_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Register {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Register).add(__n)
    }
}

impl array_Register_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Register {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Register).add(__n)
    }
}

impl array_Register_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Register {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Register).add(__n)
    }
}

impl array_Register_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Register {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Register).add(__n)
    }
}

impl array_Register_5 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Register {
        rt::check!(
            __n < 5,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Register).add(__n)
    }
}

impl array_Register_6 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Register {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Register).add(__n)
    }
}

impl array_SmallZoneVector_MapRef_2_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut SmallZoneVector_MapRef_2 {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut SmallZoneVector_MapRef_2).add(__n)
    }
}

impl array_SmallZoneVector_MapRef_2_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut SmallZoneVector_MapRef_2 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut SmallZoneVector_MapRef_2).add(__n)
    }
}

impl array_Tagged_Object_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Tagged_Object {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Tagged_Object).add(__n)
    }
}

impl array_XMMRegister_7 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut XMMRegister {
        rt::check!(
            __n < 7,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut XMMRegister).add(__n)
    }
}

impl array_LifetimePosition_32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut LifetimePosition {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut LifetimePosition).add(__n)
    }
}

impl array_Node_ptr_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut Node {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut Node).add(__n)
    }
}

impl array_Node_ptr_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut Node {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut Node).add(__n)
    }
}

impl array_Node_ptr_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut Node {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut Node).add(__n)
    }
}

impl array_Node_ptr_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut Node {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut Node).add(__n)
    }
}

impl array_OpIndex_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut OpIndex {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut OpIndex).add(__n)
    }
}

impl __Cr_array_GapMoveTargets_16_61236 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut ParallelMoveResolver_Register_0_GapMoveTargets {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut ParallelMoveResolver_Register_0_GapMoveTargets).add(__n)
    }
}

impl __Cr_array_GapMoveTargets_16_122e2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut ParallelMoveResolver_Register_1_GapMoveTargets {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut ParallelMoveResolver_Register_1_GapMoveTargets).add(__n)
    }
}

impl __Cr_array_GapMoveTargets_16_2e1ba {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets).add(__n)
    }
}

impl array_ValueNode_ptr_16 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut ValueNode {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut ValueNode).add(__n)
    }
}

impl array_ValueNode_ptr_1 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut ValueNode {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut ValueNode).add(__n)
    }
}

impl array_ValueNode_ptr_2 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut ValueNode {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut ValueNode).add(__n)
    }
}

impl array_ValueNode_ptr_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut ValueNode {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut ValueNode).add(__n)
    }
}

impl array_ValueNode_ptr_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut ValueNode {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut ValueNode).add(__n)
    }
}

impl array_ValueNode_ptr_6 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut ValueNode {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut *mut ValueNode).add(__n)
    }
}

impl array_WasmDebugSymbols_3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut WasmDebugSymbols {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut WasmDebugSymbols).add(__n)
    }
}

impl array_member_12 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const rt::MemberFn {
        rt::check!(
            __n < 12,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const rt::MemberFn).add(__n)
    }
}

impl array_member_15 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const rt::MemberFn {
        rt::check!(
            __n < 15,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const rt::MemberFn).add(__n)
    }
}

impl array_bool_17 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const bool {
        rt::check!(
            __n < 17,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const bool).add(__n)
    }
}

impl array_const_i8_ptr_13 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const *const i8 {
        rt::check!(
            __n < 13,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const *const i8).add(__n)
    }
}

impl array_const_i8_ptr_8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const *const i8 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const *const i8).add(__n)
    }
}

impl array_const_AbstractField_ptr_32 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const *const LoadElimination_AbstractField {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const *const LoadElimination_AbstractField).add(__n)
    }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const *mut FreeList_Entry {
        rt::check!(
            __n < 17,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const *mut FreeList_Entry).add(__n)
    }
}

impl array_f64_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const f64 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const f64).add(__n)
    }
}

impl array_f32_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const f32 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const f32).add(__n)
    }
}

impl __Cr_array_fn_256_2fc14 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut WasmFullDecoder_a2bc, WasmOpcode) -> i32> {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const Option<unsafe fn(*mut WasmFullDecoder_a2bc, WasmOpcode) -> i32>).add(__n)
    }
}

impl __Cr_array_fn_256_f82b5 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut WasmFullDecoder_FullValidationTag_EmptyInterface, WasmOpcode) -> i32> {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_
            as *const Option<unsafe fn(*mut WasmFullDecoder_FullValidationTag_EmptyInterface, WasmOpcode) -> i32>)
            .add(__n)
    }
}

impl __Cr_array_fn_256_ff8f9 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_6328, WasmOpcode) -> i32> {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_
            as *const Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_6328, WasmOpcode) -> i32>)
            .add(__n)
    }
}

impl __Cr_array_fn_256_f07c6 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_LiftoffCompiler, WasmOpcode) -> i32> {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_
            as *const Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_LiftoffCompiler, WasmOpcode) -> i32>)
            .add(__n)
    }
}

impl __Cr_array_fn_256_f2437 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_cbac, WasmOpcode) -> i32> {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_
            as *const Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_cbac, WasmOpcode) -> i32>)
            .add(__n)
    }
}

impl array_i32_999 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const i32 {
        rt::check!(
            __n < 999,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i32).add(__n)
    }
}

impl __Cr_array_i8_6_dcb42 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const i8 {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const i8).add(__n)
    }
}

impl array_array_bool_17_17 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const array_bool_17 {
        rt::check!(
            __n < 17,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const array_bool_17).add(__n)
    }
}

impl array_array_u8_8_4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const array_u8_8 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const array_u8_8).add(__n)
    }
}

impl array_array_StandardType_17_17 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const array_StandardType_17 {
        rt::check!(
            __n < 17,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const array_StandardType_17).add(__n)
    }
}

impl array_426c {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const pair_60e3 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const pair_60e3).add(__n)
    }
}

impl array_string_view_12 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 12,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_string_view_1 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_string_view_20 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 20,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_string_view_2 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_string_view_3 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_string_view_4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_string_view_6 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_string_view_7 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const string_view {
        rt::check!(
            __n < 7,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const string_view).add(__n)
    }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const u8 {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u8).add(__n)
    }
}

impl array_u8_2011 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u8 {
        rt::check!(
            __n < 2011,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u8).add(__n)
    }
}

impl array_u8_2048 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const u8 {
        rt::check!(
            __n < 2048,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u8).add(__n)
    }
}

impl array_u8_31 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u8 {
        rt::check!(
            __n < 31,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u8).add(__n)
    }
}

impl array_u8_32 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u8 {
        rt::check!(
            __n < 32,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u8).add(__n)
    }
}

impl array_u8_8 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const u8 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u8).add(__n)
    }
}

impl array_u32_1032 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u32 {
        rt::check!(
            __n < 1032,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u32).add(__n)
    }
}

impl array_u32_9 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const u32 {
        rt::check!(
            __n < 9,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u32).add(__n)
    }
}

impl array_usize_3 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const usize {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const usize).add(__n)
    }
}

impl array_usize_5 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const usize {
        rt::check!(
            __n < 5,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const usize).add(__n)
    }
}

impl array_u16_13 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u16 {
        rt::check!(
            __n < 13,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u16).add(__n)
    }
}

impl array_u16_8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const u16 {
        rt::check!(
            __n < 8,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u16).add(__n)
    }
}

impl array_FlagMetadata_1000 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const FlagMetadata {
        rt::check!(
            __n < 1000,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const FlagMetadata).add(__n)
    }
}

impl array_Builtin_157 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const Builtin {
        rt::check!(
            __n < 157,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const Builtin).add(__n)
    }
}

impl array_DirectHandle_Object_2 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const DirectHandle_Object {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const DirectHandle_Object).add(__n)
    }
}

impl array_MachineRepresentation_1 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const MachineRepresentation {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const MachineRepresentation).add(__n)
    }
}

impl array_MachineRepresentation_2 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const MachineRepresentation {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const MachineRepresentation).add(__n)
    }
}

impl array_MachineRepresentation_3 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const MachineRepresentation {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const MachineRepresentation).add(__n)
    }
}

impl array_SmallZoneVector_MapRef_2_3 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const SmallZoneVector_MapRef_2 {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const SmallZoneVector_MapRef_2).add(__n)
    }
}

impl array_SmallZoneVector_MapRef_2_4 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const SmallZoneVector_MapRef_2 {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const SmallZoneVector_MapRef_2).add(__n)
    }
}

impl array_RegisterRepresentation_6 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const RegisterRepresentation {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const RegisterRepresentation).add(__n)
    }
}

impl array_ValueNode_ptr_6 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const *mut ValueNode {
        rt::check!(
            __n < 6,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const *mut ValueNode).add(__n)
    }
}

impl array_ValueRepresentation_1 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const ValueRepresentation {
        rt::check!(
            __n < 1,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const ValueRepresentation).add(__n)
    }
}

impl array_ValueRepresentation_2 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const ValueRepresentation {
        rt::check!(
            __n < 2,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const ValueRepresentation).add(__n)
    }
}

impl array_ValueRepresentation_3 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const ValueRepresentation {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const ValueRepresentation).add(__n)
    }
}

impl array_ValueRepresentation_4 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const ValueRepresentation {
        rt::check!(
            __n < 4,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const ValueRepresentation).add(__n)
    }
}

impl array_ValueRepresentation_5 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const ValueRepresentation {
        rt::check!(
            __n < 5,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const ValueRepresentation).add(__n)
    }
}

impl array_GenericKind_27 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const GenericKind {
        rt::check!(
            __n < 27,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const GenericKind).add(__n)
    }
}

impl array_GenericKind_31 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const GenericKind {
        rt::check!(
            __n < 31,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const GenericKind).add(__n)
    }
}

impl array_RegClass_11 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const RegClass {
        rt::check!(
            __n < 11,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const RegClass).add(__n)
    }
}

impl array_StandardType_17 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const StandardType {
        rt::check!(
            __n < 17,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const StandardType).add(__n)
    }
}

impl array_WasmDebugSymbols_3 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const WasmDebugSymbols {
        rt::check!(
            __n < 3,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const WasmDebugSymbols).add(__n)
    }
}

impl array_WasmOpcodeSig_256 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const WasmOpcodeSig {
        rt::check!(
            __n < 256,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const WasmOpcodeSig).add(__n)
    }
}

impl array_member_233 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const rt::MemberFn {
        rt::check!(
            __n < 233,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const rt::MemberFn).add(__n)
    }
}

impl array_ConditionalCompare_4 {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut FlagsContinuation_ConditionalCompare {
        if __n >= 4 {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut FlagsContinuation_ConditionalCompare).add(__n)
    }
}

impl array_i8_100 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_108 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_110 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_128 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_20 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_24 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_256 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_28 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_34 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_38 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_48 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_50 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_53 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_56 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_58 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_64 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_73 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_78 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_93 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut FreeList_Entry {
        &raw mut (*this).__elems_ as *mut *mut FreeList_Entry
    }
}

impl array_PersistentNode_256 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut PersistentNode { &raw mut (*this).__elems_ as *mut PersistentNode }
}

impl array_f64_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut f64 { &raw mut (*this).__elems_ as *mut f64 }
}

impl array_f32_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut f32 { &raw mut (*this).__elems_ as *mut f32 }
}

impl array_i32_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { &raw mut (*this).__elems_ as *mut i32 }
}

impl array_isize_67 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut isize { &raw mut (*this).__elems_ as *mut isize }
}

impl array_pair_Builtin_JSEntryStub_ptr_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut pair_Builtin_JSEntryStub_ptr {
        &raw mut (*this).__elems_ as *mut pair_Builtin_JSEntryStub_ptr
    }
}

impl array_70b4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut pair_DirectHandle_String__f64_ptr {
        &raw mut (*this).__elems_ as *mut pair_DirectHandle_String__f64_ptr
    }
}

impl array_pair_MutablePage_ptr_usize_128 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut pair_MutablePage_ptr_usize {
        &raw mut (*this).__elems_ as *mut pair_MutablePage_ptr_usize
    }
}

impl array_pair_ArchInstResource_i8_6 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut pair_ArchInstResource_i8 {
        &raw mut (*this).__elems_ as *mut pair_ArchInstResource_i8
    }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_u8_2048 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_u8_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_u8_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_Local_String__1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_String_ { &raw mut (*this).__elems_ as *mut Local_String_ }
}

impl array_Local_Value_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Value { &raw mut (*this).__elems_ as *mut Local_Value }
}

impl array_DirectHandle_Object_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle_Object {
        &raw mut (*this).__elems_ as *mut DirectHandle_Object
    }
}

impl array_DirectHandle_Object_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut DirectHandle_Object {
        &raw mut (*this).__elems_ as *mut DirectHandle_Object
    }
}

impl array_Entry_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MemoryChunkLiveBytesMap_Entry {
        &raw mut (*this).__elems_ as *mut MemoryChunkLiveBytesMap_Entry
    }
}

impl array_InterruptLevel_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut StackGuard_InterruptLevel {
        &raw mut (*this).__elems_ as *mut StackGuard_InterruptLevel
    }
}

impl array_StubCache_ptr_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut StubCache { &raw mut (*this).__elems_ as *mut *mut StubCache }
}

impl array_LifetimePosition_32 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut LifetimePosition { &raw mut (*this).__elems_ as *mut LifetimePosition }
}

impl array_Node_ptr_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_11 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_5 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_6 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_7 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_8 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_Node_ptr_9 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__elems_ as *mut *mut Node }
}

impl array_ValueNode_ptr_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { &raw mut (*this).__elems_ as *mut *mut ValueNode }
}

impl array_ValueNode_ptr_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { &raw mut (*this).__elems_ as *mut *mut ValueNode }
}

impl array_ValueNode_ptr_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { &raw mut (*this).__elems_ as *mut *mut ValueNode }
}

impl array_ValueNode_ptr_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { &raw mut (*this).__elems_ as *mut *mut ValueNode }
}

impl array_ValueNode_ptr_6 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { &raw mut (*this).__elems_ as *mut *mut ValueNode }
}

impl array_Type_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSV8BreakIterator_New_Type {
        &raw const (*this).__elems_ as *const JSV8BreakIterator_New_Type
    }
}

impl array_i8_11 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_13 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_17 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_21 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_22 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_23 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_25 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_26 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_27 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_28 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_29 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_30 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_32 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_33 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_35 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_37 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_38 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_i8_40 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 { &raw const (*this).__elems_ as *const i8 }
}

impl array_Entry_ptr_17 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const *mut FreeList_Entry {
        &raw const (*this).__elems_ as *const *mut FreeList_Entry
    }
}

impl array_i32_1000 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i32 { &raw const (*this).__elems_ as *const i32 }
}

impl array_optional_Value_21 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const optional_Value {
        &raw const (*this).__elems_ as *const optional_Value
    }
}

impl array_96eb {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const pair_b633 { &raw const (*this).__elems_ as *const pair_b633 }
}

impl array_string_view_21 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string_view { &raw const (*this).__elems_ as *const string_view }
}

impl array_string_view_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string_view { &raw const (*this).__elems_ as *const string_view }
}

impl array_string_view_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string_view { &raw const (*this).__elems_ as *const string_view }
}

impl array_string_view_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string_view { &raw const (*this).__elems_ as *const string_view }
}

impl array_string_view_5 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string_view { &raw const (*this).__elems_ as *const string_view }
}

impl array_string_view_6 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string_view { &raw const (*this).__elems_ as *const string_view }
}

impl array_string_view_9 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const string_view { &raw const (*this).__elems_ as *const string_view }
}

impl array_ArithmeticOverflow_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_ArithmeticOverflow {
        &raw const (*this).__elems_ as *const temporal_rs_ArithmeticOverflow
    }
}

impl array_Disambiguation_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_Disambiguation {
        &raw const (*this).__elems_ as *const temporal_rs_Disambiguation
    }
}

impl array_DisplayCalendar_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_DisplayCalendar {
        &raw const (*this).__elems_ as *const temporal_rs_DisplayCalendar
    }
}

impl array_DisplayOffset_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_DisplayOffset {
        &raw const (*this).__elems_ as *const temporal_rs_DisplayOffset
    }
}

impl array_DisplayTimeZone_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_DisplayTimeZone {
        &raw const (*this).__elems_ as *const temporal_rs_DisplayTimeZone
    }
}

impl array_OffsetDisambiguation_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_OffsetDisambiguation {
        &raw const (*this).__elems_ as *const temporal_rs_OffsetDisambiguation
    }
}

impl __Cr_array_RoundingMode_9_0aeab {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_RoundingMode {
        &raw const (*this).__elems_ as *const temporal_rs_RoundingMode
    }
}

impl array_TransitionDirection_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const temporal_rs_TransitionDirection {
        &raw const (*this).__elems_ as *const temporal_rs_TransitionDirection
    }
}

impl array_u8_16 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_32 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_4 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u8_8 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u8 { &raw const (*this).__elems_ as *const u8 }
}

impl array_u32_1032 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u32 { &raw const (*this).__elems_ as *const u32 }
}

impl array_usize_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const usize { &raw const (*this).__elems_ as *const usize }
}

impl array_u16_13 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { &raw const (*this).__elems_ as *const u16 }
}

impl array_u16_8 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { &raw const (*this).__elems_ as *const u16 }
}

impl array_CaseFirst_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const CaseFirst { &raw const (*this).__elems_ as *const CaseFirst }
}

impl array_CurrencyDisplay_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const CurrencyDisplay {
        &raw const (*this).__elems_ as *const CurrencyDisplay
    }
}

impl array_CurrencySign_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const CurrencySign { &raw const (*this).__elems_ as *const CurrencySign }
}

impl array_FlagMetadata_1000 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const FlagMetadata { &raw const (*this).__elems_ as *const FlagMetadata }
}

impl array_OptionData_7 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const OptionData { &raw const (*this).__elems_ as *const OptionData }
}

impl array_Sensitivity_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Sensitivity { &raw const (*this).__elems_ as *const Sensitivity }
}

impl array_SignDisplay_5 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const SignDisplay { &raw const (*this).__elems_ as *const SignDisplay }
}

impl __Cr_array_Style_3_e52ba {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Style { &raw const (*this).__elems_ as *const Style }
}

impl __Cr_array_Style_4_94e84 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const crate::src::objects::js_number_format::Style {
        &raw const (*this).__elems_ as *const crate::src::objects::js_number_format::Style
    }
}

impl array_Type_6 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Type { &raw const (*this).__elems_ as *const Type }
}

impl array_UnitDisplay_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const UnitDisplay { &raw const (*this).__elems_ as *const UnitDisplay }
}

impl array_Usage_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Usage { &raw const (*this).__elems_ as *const Usage }
}

impl array_UseGrouping_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const UseGrouping { &raw const (*this).__elems_ as *const UseGrouping }
}

impl array_ValueAndType_8 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const ValueAndType { &raw const (*this).__elems_ as *const ValueAndType }
}

impl array_DirectHandle_Name_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const DirectHandle_Name {
        &raw const (*this).__elems_ as *const DirectHandle_Name
    }
}

impl array_DirectHandle_Name_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const DirectHandle_Name {
        &raw const (*this).__elems_ as *const DirectHandle_Name
    }
}

impl array_FormatMatcherOption_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const FormatMatcherOption {
        &raw const (*this).__elems_ as *const FormatMatcherOption
    }
}

impl array_CompactDisplay_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Intl_CompactDisplay {
        &raw const (*this).__elems_ as *const Intl_CompactDisplay
    }
}

impl array_MatcherOption_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Intl_MatcherOption {
        &raw const (*this).__elems_ as *const Intl_MatcherOption
    }
}

impl array_Notation_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Intl_Notation {
        &raw const (*this).__elems_ as *const Intl_Notation
    }
}

impl __Cr_array_RoundingMode_9_5dca4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Intl_RoundingMode {
        &raw const (*this).__elems_ as *const Intl_RoundingMode
    }
}

impl array_RoundingPriority_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Intl_RoundingPriority {
        &raw const (*this).__elems_ as *const Intl_RoundingPriority
    }
}

impl array_TrailingZeroDisplay_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Intl_TrailingZeroDisplay {
        &raw const (*this).__elems_ as *const Intl_TrailingZeroDisplay
    }
}

impl array_DateTimeStyle_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSDateTimeFormat_DateTimeStyle {
        &raw const (*this).__elems_ as *const JSDateTimeFormat_DateTimeStyle
    }
}

impl array_HourCycle_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSDateTimeFormat_HourCycle {
        &raw const (*this).__elems_ as *const JSDateTimeFormat_HourCycle
    }
}

impl array_Fallback_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSDisplayNames_Fallback {
        &raw const (*this).__elems_ as *const JSDisplayNames_Fallback
    }
}

impl array_LanguageDisplay_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSDisplayNames_LanguageDisplay {
        &raw const (*this).__elems_ as *const JSDisplayNames_LanguageDisplay
    }
}

impl __Cr_array_Style_3_c2be5 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSDisplayNames_Style {
        &raw const (*this).__elems_ as *const JSDisplayNames_Style
    }
}

impl array_Display_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSDurationFormat_Display {
        &raw const (*this).__elems_ as *const JSDurationFormat_Display
    }
}

impl __Cr_array_Style_4_beb81 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSDurationFormat_Style {
        &raw const (*this).__elems_ as *const JSDurationFormat_Style
    }
}

impl __Cr_array_Style_3_afd1e {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSListFormat_Style {
        &raw const (*this).__elems_ as *const JSListFormat_Style
    }
}

impl array_Type_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSListFormat_Type {
        &raw const (*this).__elems_ as *const JSListFormat_Type
    }
}

impl array_Type_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSPluralRules_Type {
        &raw const (*this).__elems_ as *const JSPluralRules_Type
    }
}

impl array_Numeric_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSRelativeTimeFormat_Numeric {
        &raw const (*this).__elems_ as *const JSRelativeTimeFormat_Numeric
    }
}

impl array_Granularity_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const JSSegmenter_Granularity {
        &raw const (*this).__elems_ as *const JSSegmenter_Granularity
    }
}

impl array_Register_1 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Register { &raw const (*this).__elems_ as *const Register }
}

impl array_Register_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Register { &raw const (*this).__elems_ as *const Register }
}

impl array_Register_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Register { &raw const (*this).__elems_ as *const Register }
}

impl array_Register_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Register { &raw const (*this).__elems_ as *const Register }
}

impl array_Register_5 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Register { &raw const (*this).__elems_ as *const Register }
}

impl array_Register_6 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Register { &raw const (*this).__elems_ as *const Register }
}

impl array_XMMRegister_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const XMMRegister { &raw const (*this).__elems_ as *const XMMRegister }
}

impl array_XMMRegister_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const XMMRegister { &raw const (*this).__elems_ as *const XMMRegister }
}

impl array_XMMRegister_7 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const XMMRegister { &raw const (*this).__elems_ as *const XMMRegister }
}

impl array_MaybeRegisterRepresentation_1 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const MaybeRegisterRepresentation {
        &raw const (*this).__elems_ as *const MaybeRegisterRepresentation
    }
}

impl array_MaybeRegisterRepresentation_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const MaybeRegisterRepresentation {
        &raw const (*this).__elems_ as *const MaybeRegisterRepresentation
    }
}

impl array_MaybeRegisterRepresentation_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const MaybeRegisterRepresentation {
        &raw const (*this).__elems_ as *const MaybeRegisterRepresentation
    }
}

impl array_MaybeRegisterRepresentation_4 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const MaybeRegisterRepresentation {
        &raw const (*this).__elems_ as *const MaybeRegisterRepresentation
    }
}

impl array_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).__elems_ as *const RegisterRepresentation
    }
}

impl array_RegisterRepresentation_2 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).__elems_ as *const RegisterRepresentation
    }
}

impl array_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).__elems_ as *const RegisterRepresentation
    }
}

impl array_Kind_6 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Simd128BinopOp_Kind {
        &raw const (*this).__elems_ as *const Simd128BinopOp_Kind
    }
}

impl array_Kind_10 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Simd128UnaryOp_Kind {
        &raw const (*this).__elems_ as *const Simd128UnaryOp_Kind
    }
}

impl array_ValueNode_ptr_6 {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const *mut ValueNode {
        &raw const (*this).__elems_ as *const *mut ValueNode
    }
}

impl array_member_108 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_111 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_112 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_122 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_140 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_154 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_42 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_43 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_44 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_45 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_48 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_51 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_56 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_94 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

impl array_member_95 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const rt::MemberFn { &raw const (*this).__elems_ as *const rt::MemberFn }
}

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct array_ExternalPointerTag_0 {
    pub __elems_: [__empty; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MachineRepresentation_0 {
    pub __elems_: [__empty; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_XMMRegister_0 {
    pub __elems_: [__empty; 1],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct array_Node_ptr_0 {
    pub __elems_: [__empty; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_MaybeRegisterRepresentation_0 {
    pub __elems_: [__empty; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_RegisterRepresentation_0 {
    pub __elems_: [__empty; 1],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct array_ValueNode_ptr_0 {
    pub __elems_: [__empty; 8],
}

impl array_Node_ptr_0 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut Node { std::ptr::null_mut::<*mut Node>() }
}

impl array_ValueNode_ptr_0 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut ValueNode { std::ptr::null_mut::<*mut ValueNode>() }
}

impl array_ExternalPointerTag_0 {
    #[inline]
    pub unsafe fn data(self) -> *const ExternalPointerTag { std::ptr::null::<ExternalPointerTag>() }
}

impl array_XMMRegister_0 {
    #[inline]
    pub unsafe fn data(self) -> *const XMMRegister { std::ptr::null::<XMMRegister>() }
}

impl array_MaybeRegisterRepresentation_0 {
    #[inline]
    pub unsafe fn data(self) -> *const MaybeRegisterRepresentation { std::ptr::null::<MaybeRegisterRepresentation>() }
}

impl array_RegisterRepresentation_0 {
    #[inline]
    pub unsafe fn data(self) -> *const RegisterRepresentation { std::ptr::null::<RegisterRepresentation>() }
}

impl array_ValueNode_ptr_0 {
    // iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this))
    }
}

impl array_ExternalPointerTag_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_ExternalPointerTag_ptr {
        __wrap_iter_const_ExternalPointerTag_ptr::new(self.data())
    }
}

impl array_XMMRegister_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_XMMRegister_ptr {
        __wrap_iter_const_XMMRegister_ptr::new(self.data())
    }
}

impl array_ValueNode_ptr_0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ValueNode_ptr_ptr {
        __wrap_iter_ValueNode_ptr_ptr::new(Self::data(this))
    }
}

impl array_ExternalPointerTag_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_ExternalPointerTag_ptr {
        __wrap_iter_const_ExternalPointerTag_ptr::new(self.data())
    }
}

impl array_XMMRegister_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_XMMRegister_ptr { __wrap_iter_const_XMMRegister_ptr::new(self.data()) }
}

impl array_MachineRepresentation_0 {
    // capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl array_Node_ptr_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl array_MaybeRegisterRepresentation_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl array_RegisterRepresentation_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl array_ValueNode_ptr_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl array_Node_ptr_0 {
    // element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, p1: usize) -> *mut *mut Node {
        __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr())
    }
}

impl array_MachineRepresentation_0 {
    #[inline]
    pub unsafe fn op_index(self, p1: usize) -> *const MachineRepresentation {
        __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"array:434: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr())
    }
}

impl array_XMMRegister_0 {
    #[inline]
    pub unsafe fn op_index(self, p1: usize) -> *const XMMRegister {
        __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"array:434: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr())
    }
}

#[inline]
pub unsafe fn op_eq_u8_16(__x: *const array_u8_16, __y: *const array_u8_16) -> bool {
    equal_cd9a(array_u8_16::begin_const(__x), array_u8_16::end_const(__x), array_u8_16::begin_const(__y))
}

#[inline]
pub unsafe fn op_eq_u8_32(__x: *const array_u8_32, __y: *const array_u8_32) -> bool {
    equal_cd9a(array_u8_32::begin_const(__x), array_u8_32::end(__x), array_u8_32::begin_const(__y))
}

#[inline]
pub unsafe fn op_eq_ValueNode_ptr_6(__x: *const array_ValueNode_ptr_6, __y: *const array_ValueNode_ptr_6) -> bool {
    equal_e369(array_ValueNode_ptr_6::begin(__x), array_ValueNode_ptr_6::end(__x), array_ValueNode_ptr_6::begin(__y))
}

#[inline]
pub unsafe fn get_0_Register_1(__a: *mut array_Register_1) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Register_2(__a: *mut array_Register_2) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Register_3(__a: *mut array_Register_3) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Register_4(__a: *mut array_Register_4) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Register_5(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Register_6(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_1_Register_2(__a: *mut array_Register_2) -> *mut Register { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Register_3(__a: *mut array_Register_3) -> *mut Register { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Register_4(__a: *mut array_Register_4) -> *mut Register { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Register_5(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Register_6(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_2_Register_3(__a: *mut array_Register_3) -> *mut Register { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_Register_4(__a: *mut array_Register_4) -> *mut Register { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_Register_5(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_Register_6(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_3_Register_4(__a: *mut array_Register_4) -> *mut Register { &raw mut (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_3_Register_5(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_3_Register_6(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[3] }

#[inline]
pub unsafe fn get_4_Register_5(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[4] }

#[inline]
pub unsafe fn get_4_Register_6(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[4] }

#[inline]
pub unsafe fn get_5_Register_6(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[5] }

#[inline]
pub unsafe fn get_0_Register_5_548(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn get_0_Register_6_548(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[0] }

#[inline]
pub unsafe fn __Cr_get_0_Value_2_array_Value_2_ref_548_7b469(__a: *mut __Cr_array_Value_2_13f2e) -> *mut Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_3_array_Value_3_ref_548_433c6(__a: *mut __Cr_array_Value_3_17d18) -> *mut Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_4_array_Value_4_ref_548_3b864(__a: *mut __Cr_array_Value_4_b269c) -> *mut Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_5_array_Value_5_ref_548_3f10f(__a: *mut __Cr_array_Value_5_4e192) -> *mut Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_2_array_Value_2_ref_548_c8592(
    __a: *mut __Cr_array_Value_2_a41d5,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_3_array_Value_3_ref_548_76101(
    __a: *mut __Cr_array_Value_3_5dbe4,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_4_array_Value_4_ref_548_dae17(
    __a: *mut __Cr_array_Value_4_2ec2d,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_5_array_Value_5_ref_548_66bf4(
    __a: *mut __Cr_array_Value_5_73f44,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn __Cr_get_0_Value_2_array_Value_2_ref_548_bd641(
    __a: *mut __Cr_array_Value_2_d06a1,
) -> *mut ConstantExpressionInterface_Value {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_FullValidationTag_2(
    __a: *mut array_ValueBase_FullValidationTag_2,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_FullValidationTag_3(
    __a: *mut array_ValueBase_FullValidationTag_3,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_FullValidationTag_4(
    __a: *mut array_ValueBase_FullValidationTag_4,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_FullValidationTag_5(
    __a: *mut array_ValueBase_FullValidationTag_5,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_NoValidationTag_2(
    __a: *mut array_ValueBase_NoValidationTag_2,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_NoValidationTag_3(
    __a: *mut array_ValueBase_NoValidationTag_3,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_NoValidationTag_4(
    __a: *mut array_ValueBase_NoValidationTag_4,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_0_ValueBase_NoValidationTag_5(
    __a: *mut array_ValueBase_NoValidationTag_5,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[0]
}

#[inline]
pub unsafe fn get_1_Register_5_548(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn get_1_Register_6_548(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[1] }

#[inline]
pub unsafe fn __Cr_get_1_Value_2_array_Value_2_ref_548_0b979(__a: *mut __Cr_array_Value_2_13f2e) -> *mut Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_3_array_Value_3_ref_548_b546b(__a: *mut __Cr_array_Value_3_17d18) -> *mut Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_4_array_Value_4_ref_548_2a8e7(__a: *mut __Cr_array_Value_4_b269c) -> *mut Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_5_array_Value_5_ref_548_91d03(__a: *mut __Cr_array_Value_5_4e192) -> *mut Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_2_array_Value_2_ref_548_0813d(
    __a: *mut __Cr_array_Value_2_a41d5,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_3_array_Value_3_ref_548_02d21(
    __a: *mut __Cr_array_Value_3_5dbe4,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_4_array_Value_4_ref_548_73d0c(
    __a: *mut __Cr_array_Value_4_2ec2d,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_5_array_Value_5_ref_548_13a93(
    __a: *mut __Cr_array_Value_5_73f44,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn __Cr_get_1_Value_2_array_Value_2_ref_548_8f6e4(
    __a: *mut __Cr_array_Value_2_d06a1,
) -> *mut ConstantExpressionInterface_Value {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_FullValidationTag_2(
    __a: *mut array_ValueBase_FullValidationTag_2,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_FullValidationTag_3(
    __a: *mut array_ValueBase_FullValidationTag_3,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_FullValidationTag_4(
    __a: *mut array_ValueBase_FullValidationTag_4,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_FullValidationTag_5(
    __a: *mut array_ValueBase_FullValidationTag_5,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_NoValidationTag_2(
    __a: *mut array_ValueBase_NoValidationTag_2,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_NoValidationTag_3(
    __a: *mut array_ValueBase_NoValidationTag_3,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_NoValidationTag_4(
    __a: *mut array_ValueBase_NoValidationTag_4,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_1_ValueBase_NoValidationTag_5(
    __a: *mut array_ValueBase_NoValidationTag_5,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[1]
}

#[inline]
pub unsafe fn get_2_Register_5_548(__a: *mut array_Register_5) -> *mut Register { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn get_2_Register_6_548(__a: *mut array_Register_6) -> *mut Register { &raw mut (*__a).__elems_[2] }

#[inline]
pub unsafe fn __Cr_get_2_Value_3_array_Value_3_ref_548_4a13b(__a: *mut __Cr_array_Value_3_17d18) -> *mut Value {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn __Cr_get_2_Value_4_array_Value_4_ref_548_1b5f3(__a: *mut __Cr_array_Value_4_b269c) -> *mut Value {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn __Cr_get_2_Value_5_array_Value_5_ref_548_996f1(__a: *mut __Cr_array_Value_5_4e192) -> *mut Value {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn __Cr_get_2_Value_3_array_Value_3_ref_548_44d25(
    __a: *mut __Cr_array_Value_3_5dbe4,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn __Cr_get_2_Value_4_array_Value_4_ref_548_edf32(
    __a: *mut __Cr_array_Value_4_2ec2d,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn __Cr_get_2_Value_5_array_Value_5_ref_548_6b76c(
    __a: *mut __Cr_array_Value_5_73f44,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn get_2_ValueBase_FullValidationTag_3(
    __a: *mut array_ValueBase_FullValidationTag_3,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn get_2_ValueBase_FullValidationTag_4(
    __a: *mut array_ValueBase_FullValidationTag_4,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn get_2_ValueBase_FullValidationTag_5(
    __a: *mut array_ValueBase_FullValidationTag_5,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn get_2_ValueBase_NoValidationTag_3(
    __a: *mut array_ValueBase_NoValidationTag_3,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn get_2_ValueBase_NoValidationTag_4(
    __a: *mut array_ValueBase_NoValidationTag_4,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn get_2_ValueBase_NoValidationTag_5(
    __a: *mut array_ValueBase_NoValidationTag_5,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[2]
}

#[inline]
pub unsafe fn __Cr_get_3_Value_4_array_Value_4_ref_548_8a3f9(__a: *mut __Cr_array_Value_4_b269c) -> *mut Value {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn __Cr_get_3_Value_5_array_Value_5_ref_548_cc719(__a: *mut __Cr_array_Value_5_4e192) -> *mut Value {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn __Cr_get_3_Value_4_array_Value_4_ref_548_bd41b(
    __a: *mut __Cr_array_Value_4_2ec2d,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn __Cr_get_3_Value_5_array_Value_5_ref_548_322ee(
    __a: *mut __Cr_array_Value_5_73f44,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn get_3_ValueBase_FullValidationTag_4(
    __a: *mut array_ValueBase_FullValidationTag_4,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn get_3_ValueBase_FullValidationTag_5(
    __a: *mut array_ValueBase_FullValidationTag_5,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn get_3_ValueBase_NoValidationTag_4(
    __a: *mut array_ValueBase_NoValidationTag_4,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn get_3_ValueBase_NoValidationTag_5(
    __a: *mut array_ValueBase_NoValidationTag_5,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[3]
}

#[inline]
pub unsafe fn __Cr_get_4_Value_5_array_Value_5_ref_548_6b414(__a: *mut __Cr_array_Value_5_4e192) -> *mut Value {
    &raw mut (*__a).__elems_[4]
}

#[inline]
pub unsafe fn __Cr_get_4_Value_5_array_Value_5_ref_548_7fde1(
    __a: *mut __Cr_array_Value_5_73f44,
) -> *mut crate::src::wasm::turboshaft_graph_interface::Value {
    &raw mut (*__a).__elems_[4]
}

#[inline]
pub unsafe fn get_4_ValueBase_FullValidationTag_5(
    __a: *mut array_ValueBase_FullValidationTag_5,
) -> *mut ValueBase_FullValidationTag {
    &raw mut (*__a).__elems_[4]
}

#[inline]
pub unsafe fn get_4_ValueBase_NoValidationTag_5(
    __a: *mut array_ValueBase_NoValidationTag_5,
) -> *mut ValueBase_NoValidationTag {
    &raw mut (*__a).__elems_[4]
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_2_0_1(
    __arr: *const [string_view; 2],
    p2: integer_sequence_usize_0_1,
) -> array_string_view_2 {
    array_string_view_2 { __elems_: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_3_0_1_2(
    __arr: *const [string_view; 3],
    p2: integer_sequence_usize_0_1_2,
) -> array_string_view_3 {
    array_string_view_3 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_4_0_1_2_3(
    __arr: *const [string_view; 4],
    p2: integer_sequence_usize_0_1_2_3,
) -> array_string_view_4 {
    array_string_view_4 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_5_0_1_2_3_4(
    __arr: *const [string_view; 5],
    p2: integer_sequence_usize_0_1_2_3_4,
) -> array_string_view_5 {
    array_string_view_5 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_6_0_1_2_3_4_5(
    __arr: *const [string_view; 6],
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> array_string_view_6 {
    array_string_view_6 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_a2e0(
    __arr: *const [string_view; 9],
    p2: integer_sequence_usize_0_1_2_3_4_5_6_7_8,
) -> array_string_view_9 {
    array_string_view_9 {
        __elems_: [
            (*__arr)[0],
            (*__arr)[1],
            (*__arr)[2],
            (*__arr)[3],
            (*__arr)[4],
            (*__arr)[5],
            (*__arr)[6],
            (*__arr)[7],
            (*__arr)[8],
        ],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_b053(
    __arr: *mut [pair_ArchInstResource_i8; 6],
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> array_pair_ArchInstResource_i8_6 {
    array_pair_ArchInstResource_i8_6 {
        __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_ArithmeticOverflow_2_0_1(
    __arr: *mut [temporal_rs_ArithmeticOverflow; 2],
    p2: integer_sequence_usize_0_1,
) -> array_ArithmeticOverflow_2 {
    array_ArithmeticOverflow_2 { __elems_: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Disambiguation_4_0_1_2_3(
    __arr: *mut [temporal_rs_Disambiguation; 4],
    p2: integer_sequence_usize_0_1_2_3,
) -> array_Disambiguation_4 {
    array_Disambiguation_4 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_DisplayCalendar_4_0_1_2_3(
    __arr: *mut [temporal_rs_DisplayCalendar; 4],
    p2: integer_sequence_usize_0_1_2_3,
) -> array_DisplayCalendar_4 {
    array_DisplayCalendar_4 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_OffsetDisambiguation_4_0_1_2_3(
    __arr: *mut [temporal_rs_OffsetDisambiguation; 4],
    p2: integer_sequence_usize_0_1_2_3,
) -> array_OffsetDisambiguation_4 {
    array_OffsetDisambiguation_4 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_TransitionDirection_2_0_1(
    __arr: *mut [temporal_rs_TransitionDirection; 2],
    p2: integer_sequence_usize_0_1,
) -> array_TransitionDirection_2 {
    array_TransitionDirection_2 { __elems_: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_String__1_0(
    __arr: *mut [Local_String_; 1],
    p2: integer_sequence_usize_0,
) -> array_Local_String__1 {
    array_Local_String__1 { __elems_: [(*__arr)[0]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_Value_1_0(
    __arr: *mut [Local_Value; 1],
    p2: integer_sequence_usize_0,
) -> array_Local_Value_1 {
    array_Local_Value_1 { __elems_: [(*__arr)[0]] }
}

#[inline]
pub unsafe fn to_array_const_string_view_2(__arr: *const [string_view; 2]) -> array_string_view_2 {
    __to_array_rvalue_impl_const_string_view_2_0_1(__arr, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn to_array_const_string_view_3(__arr: *const [string_view; 3]) -> array_string_view_3 {
    __to_array_rvalue_impl_const_string_view_3_0_1_2(__arr, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn to_array_const_string_view_4(__arr: *const [string_view; 4]) -> array_string_view_4 {
    __to_array_rvalue_impl_const_string_view_4_0_1_2_3(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn to_array_const_string_view_5(__arr: *const [string_view; 5]) -> array_string_view_5 {
    __to_array_rvalue_impl_const_string_view_5_0_1_2_3_4(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn to_array_const_string_view_6(__arr: *const [string_view; 6]) -> array_string_view_6 {
    __to_array_rvalue_impl_const_string_view_6_0_1_2_3_4_5(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn to_array_const_string_view_9(__arr: *const [string_view; 9]) -> array_string_view_9 {
    __to_array_rvalue_impl_a2e0(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6_7_8))
}

#[inline]
pub unsafe fn to_array_pair_ArchInstResource_i8_6(
    __arr: *mut [pair_ArchInstResource_i8; 6],
) -> array_pair_ArchInstResource_i8_6 {
    __to_array_rvalue_impl_b053(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn to_array_ArithmeticOverflow_2(
    __arr: *mut [temporal_rs_ArithmeticOverflow; 2],
) -> array_ArithmeticOverflow_2 {
    __to_array_rvalue_impl_ArithmeticOverflow_2_0_1(__arr, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn to_array_Disambiguation_4(__arr: *mut [temporal_rs_Disambiguation; 4]) -> array_Disambiguation_4 {
    __to_array_rvalue_impl_Disambiguation_4_0_1_2_3(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn to_array_DisplayCalendar_4(__arr: *mut [temporal_rs_DisplayCalendar; 4]) -> array_DisplayCalendar_4 {
    __to_array_rvalue_impl_DisplayCalendar_4_0_1_2_3(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn to_array_OffsetDisambiguation_4(
    __arr: *mut [temporal_rs_OffsetDisambiguation; 4],
) -> array_OffsetDisambiguation_4 {
    __to_array_rvalue_impl_OffsetDisambiguation_4_0_1_2_3(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn to_array_TransitionDirection_2(
    __arr: *mut [temporal_rs_TransitionDirection; 2],
) -> array_TransitionDirection_2 {
    __to_array_rvalue_impl_TransitionDirection_2_0_1(__arr, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn to_array_Local_String__1(__arr: *mut [Local_String_; 1]) -> array_Local_String__1 {
    __to_array_rvalue_impl_Local_String__1_0(__arr, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn to_array_Local_Value_1(__arr: *mut [Local_Value; 1]) -> array_Local_Value_1 {
    __to_array_rvalue_impl_Local_Value_1_0(__arr, rt::zeroed!(integer_sequence_usize_0))
}
