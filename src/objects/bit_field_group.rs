// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bit-field-group.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_promise::Promise_PromiseState;
use crate::src::base::bit_field::{
    BitField_BailoutReason_18_4, BitField_CachedTieringDecision_4_3_u8, BitField_CompilationKind_0_3,
    BitField_CompilationState_3_1, BitField_DateTimeStyle_3_3, BitField_DateTimeStyle_6_3, BitField_Display_0_1,
    BitField_Display_1_1, BitField_Display_2_1, BitField_Display_3_1, BitField_Display_4_1, BitField_Display_5_1,
    BitField_Display_6_1, BitField_Display_7_1, BitField_Display_8_1, BitField_Display_9_1,
    BitField_DisposableStackState_0_1, BitField_ElementsKind_2_6_u8, BitField_ExtendedMapKind_0_3_u8,
    BitField_Fallback_2_1, BitField_FastIterableState_0_2, BitField_FieldStyle_10_3, BitField_FieldStyle_13_3,
    BitField_FieldStyle_16_3, BitField_FieldStyle_19_3, BitField_FieldStyle_22_3, BitField_FieldStyle_25_3,
    BitField_FieldStyle_2_2, BitField_FieldStyle_4_2, BitField_FieldStyle_6_2, BitField_FieldStyle_8_2,
    BitField_FunctionKind_0_5, BitField_FunctionKind_16_5, BitField_FunctionSyntaxKind_7_3, BitField_Granularity_0_2,
    BitField_HourCycle_0_3, BitField_ImmutableFlag_5_1, BitField_InstanceType_20_12, BitField_InstanceType_8_12,
    BitField_LanguageDisplay_3_1, BitField_LanguageMode_12_1, BitField_LanguageMode_5_1,
    BitField_ModuleImportPhase_0_2, BitField_Numeric_0_1, BitField_PrivateSymbolKind_0_2, BitField_PromiseState_0_2,
    BitField_PropertyAttributes_6_3, BitField_ResizableFlag_4_1, BitField_ScopeType_0_4, BitField_Separator_28_2,
    BitField_SharedFlag_3_1, BitField_SideEffectType_2_2, BitField_SideEffectType_4_2, BitField_Type_0_1,
    BitField_Type_2_2, BitField_VariableAllocationInfo_12_2, BitField_VariableAllocationInfo_7_2, BitField_bool_0_1,
    BitField_bool_0_1_u16, BitField_bool_0_1_u8, BitField_bool_10_1, BitField_bool_11_1, BitField_bool_12_1,
    BitField_bool_13_1, BitField_bool_14_1, BitField_bool_15_1, BitField_bool_1_1, BitField_bool_1_1_u16,
    BitField_bool_1_1_u8, BitField_bool_20_1, BitField_bool_21_1, BitField_bool_22_1, BitField_bool_23_1,
    BitField_bool_24_1, BitField_bool_25_1, BitField_bool_26_1, BitField_bool_27_1, BitField_bool_28_1,
    BitField_bool_29_1, BitField_bool_2_1, BitField_bool_2_1_u16, BitField_bool_2_1_u8, BitField_bool_30_1,
    BitField_bool_3_1, BitField_bool_3_1_u8, BitField_bool_4_1, BitField_bool_4_1_u8, BitField_bool_5_1,
    BitField_bool_5_1_u8, BitField_bool_6_1, BitField_bool_6_1_u8, BitField_bool_7_1, BitField_bool_7_1_u8,
    BitField_bool_8_1, BitField_bool_9_1, BitField_i32_0_10, BitField_i32_0_2, BitField_i32_10_10, BitField_i32_10_11,
    BitField_i32_10_4, BitField_i32_29_3, BitField_i32_2_28, BitField_i32_4_20, BitField_i32_4_27, BitField_i32_5_4,
    BitField_u32_0_3_u8, BitField_u32_13_5, BitField_u32_1_30, BitField_u32_2_29, BitField_u32_5_26,
    BitField_u8_3_5_u8, base_BitField_Style_0_2_7ba3b, base_BitField_Style_0_2_bbfa6, base_BitField_Style_0_2_f6188,
};
use crate::src::base::strong_alias::{ImmutableFlag, ResizableFlag, SharedFlag};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::common::globals::{CachedTieringDecision, ExtendedMapKind, LanguageMode, ScopeType, VariableAllocationInfo};
use crate::src::objects::api_callbacks::{AccessorInfo_Flags, InterceptorInfo_Flags};
use crate::src::objects::bytecode_array::BytecodeArray_CoverageFlags;
use crate::src::objects::call_site_info::CallSiteInfo_Flags;
use crate::src::objects::debug_objects::{DebugInfo_DebuggerHints, DebugInfo_Flags, StackFrameInfo_Flags};
use crate::src::objects::descriptor_array::{DescriptorArray_FastIterableState, DescriptorArray_Flags};
use crate::src::objects::dictionary::NameDictionary_Flags;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackVector_Flags, FeedbackVector_OsrState};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array_buffer::{JSArrayBufferView_Bits, JSArrayBuffer_Bits};
use crate::src::objects::js_date_time_format::{
    JSDateTimeFormat_DateTimeStyle, JSDateTimeFormat_Flags, JSDateTimeFormat_HourCycle,
};
use crate::src::objects::js_display_names::{
    JSDisplayNames_Fallback, JSDisplayNames_Flags, JSDisplayNames_LanguageDisplay, JSDisplayNames_Style,
};
use crate::src::objects::js_disposable_stack::{DisposableStackState, JSDisposableStackBase_Status};
use crate::src::objects::js_duration_format::{
    JSDurationFormat_Display, JSDurationFormat_DisplayFlags, JSDurationFormat_FieldStyle, JSDurationFormat_Separator,
    JSDurationFormat_Style, JSDurationFormat_StyleFlags,
};
use crate::src::objects::js_list_format::{JSListFormat_Flags, JSListFormat_Style, JSListFormat_Type};
use crate::src::objects::js_plural_rules::{JSPluralRules_Flags, JSPluralRules_Type};
use crate::src::objects::js_promise::JSPromise_Flags;
use crate::src::objects::js_regexp::IrRegExpData_Bits;
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormat_Flags, JSRelativeTimeFormat_Numeric};
use crate::src::objects::js_segment_iterator::JSSegmentIterator_Flags;
use crate::src::objects::js_segmenter::{JSSegmenter_Flags, JSSegmenter_Granularity};
use crate::src::objects::js_segments::JSSegments_Flags;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry_Flags;
use crate::src::objects::map::{ExtendedMap_BitsEx, Map_Bits1, Map_Bits2, Map_Bits3};
use crate::src::objects::name::{PrivateSymbolKind, Symbol_Flags};
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject_Flags;
use crate::src::objects::property_details::PropertyAttributes;
use crate::src::objects::prototype_info::PrototypeInfo_Flags;
use crate::src::objects::scope_info::ScopeInfo_Flags;
use crate::src::objects::script::{Script_CompilationKind, Script_CompilationState, Script_Flags};
use crate::src::objects::shared_function_info::{SharedFunctionInfo_Flags, SharedFunctionInfo_Flags2};
use crate::src::objects::source_text_module::{ModuleRequest_Flags, SourceTextModule_Flags};
use crate::src::objects::templates::{FunctionTemplateInfo_Flags, ObjectTemplateInfo_Flags, TemplateInfo_Flags};

// Base class for a struct that holds a base::BitField chain and is used as the
// type of the object member storing those bits:
//
//   class Map {
//     struct Bits1 : BitFieldGroup<Bits1, uint8_t> {
//       using BitFieldGroup::BitFieldGroup;
//       using IsCallableBit = First<bool, 1>;
//       using IsUndetectableBit = IsCallableBit::Next<bool, 1>;
//       BIT_FIELD_GROUP_ACCESSORS(is_callable, IsCallableBit)
//       BIT_FIELD_GROUP_ACCESSORS(is_undetectable, IsUndetectableBit)
//     };
//     std::atomic<Bits1> bit_field_;
//   };
//
// Metagen recognizes members of such types and records the chain in the
// layout JSON, from which Torque derives (or verifies) the corresponding
// bitfield struct. Naming and layout requirements:
//  - Every type alias in the struct must be a base::BitField; they are read in
//    declaration order. Fields may overlap, but must fit the storage.
//  - The Torque field name is the alias name without its Bit/Bits suffix, in
//    snake_case (IsCallableBit -> is_callable). The getter names follow the
//    same convention.
//  - The Torque struct name is the C++ name with the enclosing class names
//    prepended (Map::Bits1 -> MapBits1).
//
// Implicit conversions to and from U support Bit::decode(bit_field()) and
// set_bit_field(Bit::update(bit_field(), v)). get<Bit>() reads a field;
// with<Bit>(v) returns a copy with that field updated. The caller must store
// the updated copy back to the member. value() returns the underlying integer.
//
// Use SmiBitFieldMember<Group> for groups stored as Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_6c21d {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_CoverageFlags_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_99f85 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_DebuggerHints_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_311c1 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_386d8 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_BitsEx_u8 {
    pub value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_Flags_u16 {
    pub value_: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_OsrState_u8 {
    pub value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_9da9f {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_e05de {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Bits_u32_8de45 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Bits_u32_3370d {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Bits_u32_b32ab {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_76aba {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_9d481 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_Status_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_DisplayFlags_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_StyleFlags_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_dd812 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_61535 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_a842e {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_71816 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_cde14 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_e7ec3 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_a95b5 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_1d110 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_Bits1_u8 {
    pub value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_Bits2_u8 {
    pub value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_Bits3_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_acff5 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_Hash_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_fa82f {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_32fe1 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_7d759 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_1020e {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_39540 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_62139 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_22407 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_Flags2_u8 {
    pub value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_09366 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_080c5 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_f38a5 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BitFieldGroup_Flags_u32_5a5d3 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_TurbofanTypeHighBits_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_TurbofanTypeLowBits_u32 {
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup_TurboshaftFloatSpecialValues_u32 {
    pub value_: u32,
}

impl internal_BitFieldGroup_Flags_u32_6c21d {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl BitFieldGroup_CoverageFlags_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_386d8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl BitFieldGroup_BitsEx_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl BitFieldGroup_Flags_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl BitFieldGroup_OsrState_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_e05de {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Bits_u32_8de45 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_71816 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl BitFieldGroup_Bits2_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl BitFieldGroup_Bits3_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_acff5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_7d759 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_1020e {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_39540 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_62139 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_22407 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl BitFieldGroup_Flags2_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_080c5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }
}

impl internal_BitFieldGroup_Flags_u32_6c21d {
    // NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_CoverageFlags_u32 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_99f85 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_DebuggerHints_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_311c1 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_386d8 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_BitsEx_u8 {
    #[inline]
    pub unsafe fn new_u8(value: u8) -> Self { Self { value_: value } }
}

impl BitFieldGroup_Flags_u16 {
    #[inline]
    pub unsafe fn new_u16(value: u16) -> Self { Self { value_: value } }
}

impl BitFieldGroup_OsrState_u8 {
    #[inline]
    pub unsafe fn new_u8(value: u8) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_9da9f {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_e05de {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Bits_u32_8de45 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Bits_u32_3370d {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Bits_u32_b32ab {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_76aba {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_9d481 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_Status_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_DisplayFlags_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_StyleFlags_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_dd812 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_61535 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_a842e {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_71816 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_cde14 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_e7ec3 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_a95b5 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_1d110 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_Bits1_u8 {
    #[inline]
    pub unsafe fn new(value: u8) -> Self { Self { value_: value } }
}

impl BitFieldGroup_Bits2_u8 {
    #[inline]
    pub unsafe fn new_u8(value: u8) -> Self { Self { value_: value } }
}

impl BitFieldGroup_Bits3_u32 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_acff5 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_Hash_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_fa82f {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_32fe1 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_7d759 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_1020e {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_39540 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_62139 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_22407 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_Flags2_u8 {
    #[inline]
    pub unsafe fn new_u8(value: u8) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_09366 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_080c5 {
    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_f38a5 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl internal_BitFieldGroup_Flags_u32_5a5d3 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_TurbofanTypeHighBits_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_TurbofanTypeLowBits_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_TurboshaftFloatSpecialValues_u32 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

impl BitFieldGroup_DebuggerHints_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_311c1 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value_ }
}

impl BitFieldGroup_BitsEx_u8 {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value_ }
}

impl internal_BitFieldGroup_Bits_u32_8de45 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value_ }
}

impl BitFieldGroup_Bits1_u8 {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value_ }
}

impl BitFieldGroup_Bits2_u8 {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value_ }
}

impl BitFieldGroup_Bits3_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value_ }
}

impl BitFieldGroup_Hash_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_39540 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value_ }
}

impl BitFieldGroup_CoverageFlags_u32 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_99f85 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl BitFieldGroup_DebuggerHints_u32 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_311c1 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Bits_u32_8de45 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_76aba {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_9d481 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl BitFieldGroup_Status_u32 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl BitFieldGroup_DisplayFlags_u32 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl BitFieldGroup_StyleFlags_u32 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_dd812 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_61535 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_a842e {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_71816 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_cde14 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_e7ec3 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_a95b5 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_1d110 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_acff5 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_fa82f {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_32fe1 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_7d759 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_1020e {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_62139 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_09366 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_080c5 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_5a5d3 {
    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
}

impl internal_BitFieldGroup_Flags_u32_6c21d {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_SideEffectType_2_2(self) -> SideEffectType {
        BitField_SideEffectType_2_2::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_SideEffectType_4_2(self) -> SideEffectType {
        BitField_SideEffectType_4_2::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_PropertyAttributes_6_3(self) -> PropertyAttributes {
        BitField_PropertyAttributes_6_3::decode(self.value_)
    }
}

impl BitFieldGroup_CoverageFlags_u32 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_99f85 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1(self) -> bool { BitField_bool_4_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_5_1(self) -> bool { BitField_bool_5_1::decode(self.value_) }
}

impl BitFieldGroup_DebuggerHints_u32 {
    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_0_2(self) -> i32 { BitField_i32_0_2::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_4_20(self) -> i32 { BitField_i32_4_20::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_311c1 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1(self) -> bool { BitField_bool_4_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_5_1(self) -> bool { BitField_bool_5_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_6_1(self) -> bool { BitField_bool_6_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_386d8 {
    #[inline]
    pub unsafe fn get_BitField_FastIterableState_0_2(self) -> DescriptorArray_FastIterableState {
        BitField_FastIterableState_0_2::decode(self.value_)
    }
}

impl BitFieldGroup_BitsEx_u8 {
    #[inline]
    pub unsafe fn get_BitField_u8_3_5_u8(self) -> u8 { BitField_u8_3_5_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_ExtendedMapKind_0_3_u8(self) -> ExtendedMapKind {
        BitField_ExtendedMapKind_0_3_u8::decode(self.value_)
    }
}

impl BitFieldGroup_Flags_u16 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1_u16(self) -> bool { BitField_bool_0_1_u16::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1_u16(self) -> bool { BitField_bool_1_1_u16::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1_u16(self) -> bool { BitField_bool_2_1_u16::decode(self.value_) }
}

impl BitFieldGroup_OsrState_u8 {
    #[inline]
    pub unsafe fn get_BitField_bool_3_1_u8(self) -> bool { BitField_bool_3_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1_u8(self) -> bool { BitField_bool_4_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_u32_0_3_u8(self) -> u32 { BitField_u32_0_3_u8::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_9da9f {
    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1(self) -> bool { BitField_bool_4_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_5_1(self) -> bool { BitField_bool_5_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_6_1(self) -> bool { BitField_bool_6_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_7_1(self) -> bool { BitField_bool_7_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_InstanceType_20_12(self) -> InstanceType {
        BitField_InstanceType_20_12::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_InstanceType_8_12(self) -> InstanceType {
        BitField_InstanceType_8_12::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_e05de {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_5_1(self) -> bool { BitField_bool_5_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Bits_u32_8de45 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Bits_u32_3370d {
    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_ImmutableFlag_5_1(self) -> ImmutableFlag {
        BitField_ImmutableFlag_5_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_ResizableFlag_4_1(self) -> ResizableFlag {
        BitField_ResizableFlag_4_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_SharedFlag_3_1(self) -> SharedFlag { BitField_SharedFlag_3_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Bits_u32_b32ab {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_76aba {
    #[inline]
    pub unsafe fn get_BitField_bool_9_1(self) -> bool { BitField_bool_9_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_10_11(self) -> i32 { BitField_i32_10_11::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_DateTimeStyle_3_3(self) -> JSDateTimeFormat_DateTimeStyle {
        BitField_DateTimeStyle_3_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_DateTimeStyle_6_3(self) -> JSDateTimeFormat_DateTimeStyle {
        BitField_DateTimeStyle_6_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_HourCycle_0_3(self) -> JSDateTimeFormat_HourCycle {
        BitField_HourCycle_0_3::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_9d481 {
    #[inline]
    pub unsafe fn get_BitField_Fallback_2_1(self) -> JSDisplayNames_Fallback {
        BitField_Fallback_2_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_LanguageDisplay_3_1(self) -> JSDisplayNames_LanguageDisplay {
        BitField_LanguageDisplay_3_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Style_0_2(self) -> JSDisplayNames_Style {
        base_BitField_Style_0_2_f6188::decode(self.value_)
    }
}

impl BitFieldGroup_Status_u32 {
    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_4_27(self) -> i32 { BitField_i32_4_27::decode(self.value_) }

    #[inline]
    pub unsafe fn get_e875(self) -> DisposableStackState { BitField_DisposableStackState_0_1::decode(self.value_) }
}

impl BitFieldGroup_DisplayFlags_u32 {
    #[inline]
    pub unsafe fn get_BitField_i32_10_4(self) -> i32 { BitField_i32_10_4::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_Display_0_1(self) -> JSDurationFormat_Display {
        BitField_Display_0_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_1_1(self) -> JSDurationFormat_Display {
        BitField_Display_1_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_2_1(self) -> JSDurationFormat_Display {
        BitField_Display_2_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_3_1(self) -> JSDurationFormat_Display {
        BitField_Display_3_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_4_1(self) -> JSDurationFormat_Display {
        BitField_Display_4_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_5_1(self) -> JSDurationFormat_Display {
        BitField_Display_5_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_6_1(self) -> JSDurationFormat_Display {
        BitField_Display_6_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_7_1(self) -> JSDurationFormat_Display {
        BitField_Display_7_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_8_1(self) -> JSDurationFormat_Display {
        BitField_Display_8_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Display_9_1(self) -> JSDurationFormat_Display {
        BitField_Display_9_1::decode(self.value_)
    }
}

impl BitFieldGroup_StyleFlags_u32 {
    #[inline]
    pub unsafe fn get_BitField_FieldStyle_10_3(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_10_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_13_3(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_13_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_16_3(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_16_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_19_3(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_19_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_2_2(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_2_2::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_22_3(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_22_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_25_3(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_25_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_4_2(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_4_2::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_6_2(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_6_2::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FieldStyle_8_2(self) -> JSDurationFormat_FieldStyle {
        BitField_FieldStyle_8_2::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Separator_28_2(self) -> JSDurationFormat_Separator {
        BitField_Separator_28_2::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Style_0_2(self) -> JSDurationFormat_Style {
        base_BitField_Style_0_2_7ba3b::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_dd812 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_61535 {
    #[inline]
    pub unsafe fn get_BitField_Style_0_2(self) -> JSListFormat_Style {
        base_BitField_Style_0_2_bbfa6::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_Type_2_2(self) -> JSListFormat_Type { BitField_Type_2_2::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_a842e {
    #[inline]
    pub unsafe fn get_BitField_Type_0_1(self) -> JSPluralRules_Type { BitField_Type_0_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_71816 {
    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1(self) -> bool { BitField_bool_4_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_u32_5_26(self) -> u32 { BitField_u32_5_26::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_PromiseState_0_2(self) -> Promise_PromiseState {
        BitField_PromiseState_0_2::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_cde14 {
    #[inline]
    pub unsafe fn get_BitField_Numeric_0_1(self) -> JSRelativeTimeFormat_Numeric {
        BitField_Numeric_0_1::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_e7ec3 {
    #[inline]
    pub unsafe fn get_BitField_Granularity_0_2(self) -> JSSegmenter_Granularity {
        BitField_Granularity_0_2::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_a95b5 {
    #[inline]
    pub unsafe fn get_BitField_Granularity_0_2(self) -> JSSegmenter_Granularity {
        BitField_Granularity_0_2::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_1d110 {
    #[inline]
    pub unsafe fn get_BitField_Granularity_0_2(self) -> JSSegmenter_Granularity {
        BitField_Granularity_0_2::decode(self.value_)
    }
}

impl BitFieldGroup_Bits1_u8 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1_u8(self) -> bool { BitField_bool_0_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1_u8(self) -> bool { BitField_bool_1_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1_u8(self) -> bool { BitField_bool_2_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1_u8(self) -> bool { BitField_bool_3_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1_u8(self) -> bool { BitField_bool_4_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_5_1_u8(self) -> bool { BitField_bool_5_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_6_1_u8(self) -> bool { BitField_bool_6_1_u8::decode(self.value_) }
}

impl BitFieldGroup_Bits2_u8 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1_u8(self) -> bool { BitField_bool_0_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1_u8(self) -> bool { BitField_bool_1_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_ElementsKind_2_6_u8(self) -> ElementsKind {
        BitField_ElementsKind_2_6_u8::decode(self.value_)
    }
}

impl BitFieldGroup_Bits3_u32 {
    #[inline]
    pub unsafe fn get_BitField_bool_20_1(self) -> bool { BitField_bool_20_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_21_1(self) -> bool { BitField_bool_21_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_22_1(self) -> bool { BitField_bool_22_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_23_1(self) -> bool { BitField_bool_23_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_24_1(self) -> bool { BitField_bool_24_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_25_1(self) -> bool { BitField_bool_25_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_26_1(self) -> bool { BitField_bool_26_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_27_1(self) -> bool { BitField_bool_27_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_28_1(self) -> bool { BitField_bool_28_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_0_10(self) -> i32 { BitField_i32_0_10::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_10_10(self) -> i32 { BitField_i32_10_10::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_29_3(self) -> i32 { BitField_i32_29_3::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_acff5 {
    #[inline]
    pub unsafe fn get_BitField_u32_2_29(self) -> u32 { BitField_u32_2_29::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_ModuleImportPhase_0_2(self) -> ModuleImportPhase {
        BitField_ModuleImportPhase_0_2::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_32fe1 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_2_28(self) -> i32 { BitField_i32_2_28::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_1020e {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_39540 {
    #[inline]
    pub unsafe fn get_BitField_bool_10_1(self) -> bool { BitField_bool_10_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_11_1(self) -> bool { BitField_bool_11_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_14_1(self) -> bool { BitField_bool_14_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_15_1(self) -> bool { BitField_bool_15_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_21_1(self) -> bool { BitField_bool_21_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_22_1(self) -> bool { BitField_bool_22_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_23_1(self) -> bool { BitField_bool_23_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_24_1(self) -> bool { BitField_bool_24_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_25_1(self) -> bool { BitField_bool_25_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_26_1(self) -> bool { BitField_bool_26_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_28_1(self) -> bool { BitField_bool_28_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_29_1(self) -> bool { BitField_bool_29_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_30_1(self) -> bool { BitField_bool_30_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1(self) -> bool { BitField_bool_4_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_6_1(self) -> bool { BitField_bool_6_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_9_1(self) -> bool { BitField_bool_9_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_FunctionKind_16_5(self) -> FunctionKind {
        BitField_FunctionKind_16_5::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_LanguageMode_5_1(self) -> LanguageMode { BitField_LanguageMode_5_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_ScopeType_0_4(self) -> ScopeType { BitField_ScopeType_0_4::decode(self.value_) }

    #[inline]
    pub unsafe fn get_926d(self) -> VariableAllocationInfo { BitField_VariableAllocationInfo_12_2::decode(self.value_) }

    #[inline]
    pub unsafe fn get_4598(self) -> VariableAllocationInfo { BitField_VariableAllocationInfo_7_2::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_62139 {
    #[inline]
    pub unsafe fn get_BitField_bool_10_1(self) -> bool { BitField_bool_10_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_11_1(self) -> bool { BitField_bool_11_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_13_1(self) -> bool { BitField_bool_13_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1(self) -> bool { BitField_bool_4_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_9_1(self) -> bool { BitField_bool_9_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_i32_5_4(self) -> i32 { BitField_i32_5_4::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_LanguageMode_12_1(self) -> LanguageMode {
        BitField_LanguageMode_12_1::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_CompilationKind_0_3(self) -> Script_CompilationKind {
        BitField_CompilationKind_0_3::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_CompilationState_3_1(self) -> Script_CompilationState {
        BitField_CompilationState_3_1::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_22407 {
    #[inline]
    pub unsafe fn get_BitField_bool_10_1(self) -> bool { BitField_bool_10_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_11_1(self) -> bool { BitField_bool_11_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_12_1(self) -> bool { BitField_bool_12_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_22_1(self) -> bool { BitField_bool_22_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_23_1(self) -> bool { BitField_bool_23_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_24_1(self) -> bool { BitField_bool_24_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_25_1(self) -> bool { BitField_bool_25_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_26_1(self) -> bool { BitField_bool_26_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_27_1(self) -> bool { BitField_bool_27_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_28_1(self) -> bool { BitField_bool_28_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_29_1(self) -> bool { BitField_bool_29_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_30_1(self) -> bool { BitField_bool_30_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_5_1(self) -> bool { BitField_bool_5_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_6_1(self) -> bool { BitField_bool_6_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_u32_13_5(self) -> u32 { BitField_u32_13_5::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_BailoutReason_18_4(self) -> BailoutReason {
        BitField_BailoutReason_18_4::decode(self.value_)
    }

    #[inline]
    pub unsafe fn get_BitField_FunctionKind_0_5(self) -> FunctionKind { BitField_FunctionKind_0_5::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_FunctionSyntaxKind_7_3(self) -> FunctionSyntaxKind {
        BitField_FunctionSyntaxKind_7_3::decode(self.value_)
    }
}

impl BitFieldGroup_Flags2_u8 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1_u8(self) -> bool { BitField_bool_0_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1_u8(self) -> bool { BitField_bool_1_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_2_1_u8(self) -> bool { BitField_bool_2_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1_u8(self) -> bool { BitField_bool_3_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_7_1_u8(self) -> bool { BitField_bool_7_1_u8::decode(self.value_) }

    #[inline]
    pub unsafe fn get_3f28(self) -> CachedTieringDecision { BitField_CachedTieringDecision_4_3_u8::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_09366 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_u32_1_30(self) -> u32 { BitField_u32_1_30::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_080c5 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_f38a5 {
    #[inline]
    pub unsafe fn get_BitField_bool_2_1(self) -> bool { BitField_bool_2_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_3_1(self) -> bool { BitField_bool_3_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_4_1(self) -> bool { BitField_bool_4_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_PrivateSymbolKind_0_2(self) -> PrivateSymbolKind {
        BitField_PrivateSymbolKind_0_2::decode(self.value_)
    }
}

impl internal_BitFieldGroup_Flags_u32_5a5d3 {
    #[inline]
    pub unsafe fn get_BitField_bool_0_1(self) -> bool { BitField_bool_0_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_bool_1_1(self) -> bool { BitField_bool_1_1::decode(self.value_) }

    #[inline]
    pub unsafe fn get_BitField_u32_2_29(self) -> u32 { BitField_u32_2_29::decode(self.value_) }
}

impl internal_BitFieldGroup_Flags_u32_6c21d {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_SideEffectType_2_2(self, value: SideEffectType) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField_SideEffectType_2_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_SideEffectType_4_2(self, value: SideEffectType) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField_SideEffectType_4_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_PropertyAttributes_6_3(self, value: PropertyAttributes) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField_PropertyAttributes_6_3::update(self.value_, value))
    }
}

impl BitFieldGroup_CoverageFlags_u32 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> BytecodeArray_CoverageFlags {
        BytecodeArray_CoverageFlags::new_u32(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> BytecodeArray_CoverageFlags {
        BytecodeArray_CoverageFlags::new_u32(BitField_bool_1_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_99f85 {
    #[inline]
    pub unsafe fn with_BitField_bool_5_1(self, value: bool) -> CallSiteInfo_Flags {
        CallSiteInfo_Flags::new(BitField_bool_5_1::update(self.value_, value))
    }
}

impl BitFieldGroup_DebuggerHints_u32 {
    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_0_2(self, value: i32) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(BitField_i32_0_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_4_20(self, value: i32) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(BitField_i32_4_20::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_311c1 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1(self, value: bool) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField_bool_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_5_1(self, value: bool) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField_bool_5_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_6_1(self, value: bool) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField_bool_6_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_386d8 {
    #[inline]
    pub unsafe fn with_BitField_FastIterableState_0_2(
        self,
        value: DescriptorArray_FastIterableState,
    ) -> DescriptorArray_Flags {
        DescriptorArray_Flags::new_u32(BitField_FastIterableState_0_2::update(self.value_, value))
    }
}

impl BitFieldGroup_BitsEx_u8 {
    #[inline]
    pub unsafe fn with_BitField_u8_3_5_u8(self, value: u8) -> ExtendedMap_BitsEx {
        ExtendedMap_BitsEx::new_u8(BitField_u8_3_5_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ExtendedMapKind_0_3_u8(self, value: ExtendedMapKind) -> ExtendedMap_BitsEx {
        ExtendedMap_BitsEx::new_u8(BitField_ExtendedMapKind_0_3_u8::update(self.value_, value))
    }
}

impl BitFieldGroup_Flags_u16 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1_u16(self, value: bool) -> FeedbackVector_Flags {
        FeedbackVector_Flags::new_u16(BitField_bool_0_1_u16::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1_u16(self, value: bool) -> FeedbackVector_Flags {
        FeedbackVector_Flags::new_u16(BitField_bool_1_1_u16::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1_u16(self, value: bool) -> FeedbackVector_Flags {
        FeedbackVector_Flags::new_u16(BitField_bool_2_1_u16::update(self.value_, value))
    }
}

impl BitFieldGroup_OsrState_u8 {
    #[inline]
    pub unsafe fn with_BitField_bool_3_1_u8(self, value: bool) -> FeedbackVector_OsrState {
        FeedbackVector_OsrState::new_u8(BitField_bool_3_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1_u8(self, value: bool) -> FeedbackVector_OsrState {
        FeedbackVector_OsrState::new_u8(BitField_bool_4_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_0_3_u8(self, value: u32) -> FeedbackVector_OsrState {
        FeedbackVector_OsrState::new_u8(BitField_u32_0_3_u8::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_9da9f {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_5_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_5_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_6_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_6_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_7_1(self, value: bool) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_bool_7_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_InstanceType_20_12(self, value: InstanceType) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_InstanceType_20_12::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_InstanceType_8_12(self, value: InstanceType) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField_InstanceType_8_12::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_e05de {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> InterceptorInfo_Flags {
        InterceptorInfo_Flags::new_u32(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> InterceptorInfo_Flags {
        InterceptorInfo_Flags::new_u32(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> InterceptorInfo_Flags {
        InterceptorInfo_Flags::new_u32(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> InterceptorInfo_Flags {
        InterceptorInfo_Flags::new_u32(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_5_1(self, value: bool) -> InterceptorInfo_Flags {
        InterceptorInfo_Flags::new_u32(BitField_bool_5_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Bits_u32_8de45 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> IrRegExpData_Bits {
        IrRegExpData_Bits::new_u32(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> IrRegExpData_Bits {
        IrRegExpData_Bits::new_u32(BitField_bool_1_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Bits_u32_3370d {
    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> JSArrayBuffer_Bits {
        JSArrayBuffer_Bits::new(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> JSArrayBuffer_Bits {
        JSArrayBuffer_Bits::new(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ImmutableFlag_5_1(self, value: ImmutableFlag) -> JSArrayBuffer_Bits {
        JSArrayBuffer_Bits::new(BitField_ImmutableFlag_5_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ResizableFlag_4_1(self, value: ResizableFlag) -> JSArrayBuffer_Bits {
        JSArrayBuffer_Bits::new(BitField_ResizableFlag_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_SharedFlag_3_1(self, value: SharedFlag) -> JSArrayBuffer_Bits {
        JSArrayBuffer_Bits::new(BitField_SharedFlag_3_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Bits_u32_b32ab {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> JSArrayBufferView_Bits {
        JSArrayBufferView_Bits::new(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> JSArrayBufferView_Bits {
        JSArrayBufferView_Bits::new(BitField_bool_1_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_76aba {
    #[inline]
    pub unsafe fn with_BitField_bool_9_1(self, value: bool) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField_bool_9_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_10_11(self, value: i32) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField_i32_10_11::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_DateTimeStyle_3_3(
        self,
        value: JSDateTimeFormat_DateTimeStyle,
    ) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField_DateTimeStyle_3_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_DateTimeStyle_6_3(
        self,
        value: JSDateTimeFormat_DateTimeStyle,
    ) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField_DateTimeStyle_6_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_HourCycle_0_3(self, value: JSDateTimeFormat_HourCycle) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField_HourCycle_0_3::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_9d481 {
    #[inline]
    pub unsafe fn with_BitField_Fallback_2_1(self, value: JSDisplayNames_Fallback) -> JSDisplayNames_Flags {
        JSDisplayNames_Flags::new(BitField_Fallback_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_LanguageDisplay_3_1(
        self,
        value: JSDisplayNames_LanguageDisplay,
    ) -> JSDisplayNames_Flags {
        JSDisplayNames_Flags::new(BitField_LanguageDisplay_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Style_0_2(self, value: JSDisplayNames_Style) -> JSDisplayNames_Flags {
        JSDisplayNames_Flags::new(base_BitField_Style_0_2_f6188::update(self.value_, value))
    }
}

impl BitFieldGroup_Status_u32 {
    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_4_27(self, value: i32) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField_i32_4_27::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_182b(self, value: DisposableStackState) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField_DisposableStackState_0_1::update(self.value_, value))
    }
}

impl BitFieldGroup_DisplayFlags_u32 {
    #[inline]
    pub unsafe fn with_BitField_i32_10_4(self, value: i32) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_i32_10_4::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_0_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_1_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_2_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_3_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_4_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_5_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_5_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_6_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_6_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_7_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_7_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_8_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_8_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Display_9_1(self, value: JSDurationFormat_Display) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_Display_9_1::update(self.value_, value))
    }
}

impl BitFieldGroup_StyleFlags_u32 {
    #[inline]
    pub unsafe fn with_BitField_FieldStyle_10_3(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_10_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_13_3(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_13_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_16_3(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_16_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_19_3(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_19_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_2_2(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_2_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_22_3(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_22_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_25_3(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_25_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_4_2(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_4_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_6_2(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_6_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FieldStyle_8_2(
        self,
        value: JSDurationFormat_FieldStyle,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_FieldStyle_8_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Separator_28_2(self, value: JSDurationFormat_Separator) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField_Separator_28_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Style_0_2(self, value: JSDurationFormat_Style) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(base_BitField_Style_0_2_7ba3b::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_dd812 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> JSFinalizationRegistry_Flags {
        JSFinalizationRegistry_Flags::new(BitField_bool_0_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_61535 {
    #[inline]
    pub unsafe fn with_BitField_Style_0_2(self, value: JSListFormat_Style) -> JSListFormat_Flags {
        JSListFormat_Flags::new(base_BitField_Style_0_2_bbfa6::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_Type_2_2(self, value: JSListFormat_Type) -> JSListFormat_Flags {
        JSListFormat_Flags::new(BitField_Type_2_2::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_a842e {
    #[inline]
    pub unsafe fn with_BitField_Type_0_1(self, value: JSPluralRules_Type) -> JSPluralRules_Flags {
        JSPluralRules_Flags::new(BitField_Type_0_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_71816 {
    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1(self, value: bool) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField_bool_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_5_26(self, value: u32) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField_u32_5_26::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_PromiseState_0_2(self, value: Promise_PromiseState) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField_PromiseState_0_2::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_cde14 {
    #[inline]
    pub unsafe fn with_BitField_Numeric_0_1(self, value: JSRelativeTimeFormat_Numeric) -> JSRelativeTimeFormat_Flags {
        JSRelativeTimeFormat_Flags::new(BitField_Numeric_0_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_e7ec3 {
    #[inline]
    pub unsafe fn with_BitField_Granularity_0_2(self, value: JSSegmenter_Granularity) -> JSSegmentIterator_Flags {
        JSSegmentIterator_Flags::new(BitField_Granularity_0_2::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_a95b5 {
    #[inline]
    pub unsafe fn with_BitField_Granularity_0_2(self, value: JSSegmenter_Granularity) -> JSSegmenter_Flags {
        JSSegmenter_Flags::new(BitField_Granularity_0_2::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_1d110 {
    #[inline]
    pub unsafe fn with_BitField_Granularity_0_2(self, value: JSSegmenter_Granularity) -> JSSegments_Flags {
        JSSegments_Flags::new(BitField_Granularity_0_2::update(self.value_, value))
    }
}

impl BitFieldGroup_Bits1_u8 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1_u8(self, value: bool) -> Map_Bits1 {
        Map_Bits1::new(BitField_bool_0_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1_u8(self, value: bool) -> Map_Bits1 {
        Map_Bits1::new(BitField_bool_1_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1_u8(self, value: bool) -> Map_Bits1 {
        Map_Bits1::new(BitField_bool_2_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1_u8(self, value: bool) -> Map_Bits1 {
        Map_Bits1::new(BitField_bool_3_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1_u8(self, value: bool) -> Map_Bits1 {
        Map_Bits1::new(BitField_bool_4_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_5_1_u8(self, value: bool) -> Map_Bits1 {
        Map_Bits1::new(BitField_bool_5_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_6_1_u8(self, value: bool) -> Map_Bits1 {
        Map_Bits1::new(BitField_bool_6_1_u8::update(self.value_, value))
    }
}

impl BitFieldGroup_Bits2_u8 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1_u8(self, value: bool) -> Map_Bits2 {
        Map_Bits2::new_u8(BitField_bool_0_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1_u8(self, value: bool) -> Map_Bits2 {
        Map_Bits2::new_u8(BitField_bool_1_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ElementsKind_2_6_u8(self, value: ElementsKind) -> Map_Bits2 {
        Map_Bits2::new_u8(BitField_ElementsKind_2_6_u8::update(self.value_, value))
    }
}

impl BitFieldGroup_Bits3_u32 {
    #[inline]
    pub unsafe fn with_BitField_bool_20_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_20_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_21_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_21_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_22_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_22_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_23_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_23_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_24_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_24_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_25_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_25_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_26_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_26_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_27_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_27_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_28_1(self, value: bool) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_bool_28_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_0_10(self, value: i32) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_i32_0_10::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_10_10(self, value: i32) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_i32_10_10::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_29_3(self, value: i32) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField_i32_29_3::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_acff5 {
    #[inline]
    pub unsafe fn with_BitField_u32_2_29(self, value: u32) -> ModuleRequest_Flags {
        ModuleRequest_Flags::new_u32(BitField_u32_2_29::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ModuleImportPhase_0_2(self, value: ModuleImportPhase) -> ModuleRequest_Flags {
        ModuleRequest_Flags::new_u32(BitField_ModuleImportPhase_0_2::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_fa82f {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> NameDictionary_Flags {
        NameDictionary_Flags::new(BitField_bool_0_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_32fe1 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> ObjectTemplateInfo_Flags {
        ObjectTemplateInfo_Flags::new(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> ObjectTemplateInfo_Flags {
        ObjectTemplateInfo_Flags::new(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_2_28(self, value: i32) -> ObjectTemplateInfo_Flags {
        ObjectTemplateInfo_Flags::new(BitField_i32_2_28::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_7d759 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_2_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_5_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_5_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_6_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_6_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_7_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_7_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_8_1(self, value: bool) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField_bool_8_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_1020e {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> PrototypeInfo_Flags {
        PrototypeInfo_Flags::new_u32(BitField_bool_0_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_39540 {
    #[inline]
    pub unsafe fn with_BitField_bool_10_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_10_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_11_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_11_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_14_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_14_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_15_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_15_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_21_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_21_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_22_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_22_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_23_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_23_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_24_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_24_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_25_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_25_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_26_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_26_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_27_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_27_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_28_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_28_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_29_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_29_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_30_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_30_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_6_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_6_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_9_1(self, value: bool) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_9_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FunctionKind_16_5(self, value: FunctionKind) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_FunctionKind_16_5::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_LanguageMode_5_1(self, value: LanguageMode) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_LanguageMode_5_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ScopeType_0_4(self, value: ScopeType) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_ScopeType_0_4::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_c8f8(self, value: VariableAllocationInfo) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_VariableAllocationInfo_12_2::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_3c29(self, value: VariableAllocationInfo) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_VariableAllocationInfo_7_2::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_62139 {
    #[inline]
    pub unsafe fn with_BitField_bool_10_1(self, value: bool) -> Script_Flags {
        Script_Flags::new_u32(BitField_bool_10_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_11_1(self, value: bool) -> Script_Flags {
        Script_Flags::new_u32(BitField_bool_11_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_13_1(self, value: bool) -> Script_Flags {
        Script_Flags::new_u32(BitField_bool_13_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_4_1(self, value: bool) -> Script_Flags {
        Script_Flags::new_u32(BitField_bool_4_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_9_1(self, value: bool) -> Script_Flags {
        Script_Flags::new_u32(BitField_bool_9_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_5_4(self, value: i32) -> Script_Flags {
        Script_Flags::new_u32(BitField_i32_5_4::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_LanguageMode_12_1(self, value: LanguageMode) -> Script_Flags {
        Script_Flags::new_u32(BitField_LanguageMode_12_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_CompilationKind_0_3(self, value: Script_CompilationKind) -> Script_Flags {
        Script_Flags::new_u32(BitField_CompilationKind_0_3::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_CompilationState_3_1(self, value: Script_CompilationState) -> Script_Flags {
        Script_Flags::new_u32(BitField_CompilationState_3_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_22407 {
    #[inline]
    pub unsafe fn with_BitField_bool_10_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_10_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_11_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_11_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_12_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_12_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_22_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_22_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_23_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_23_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_24_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_24_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_25_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_25_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_26_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_26_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_27_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_27_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_28_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_28_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_29_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_29_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_30_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_30_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_5_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_5_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_6_1(self, value: bool) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_bool_6_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_13_5(self, value: u32) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_u32_13_5::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_BailoutReason_18_4(self, value: BailoutReason) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_BailoutReason_18_4::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FunctionKind_0_5(self, value: FunctionKind) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_FunctionKind_0_5::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_FunctionSyntaxKind_7_3(self, value: FunctionSyntaxKind) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_FunctionSyntaxKind_7_3::update(self.value_, value))
    }
}

impl BitFieldGroup_Flags2_u8 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1_u8(self, value: bool) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField_bool_0_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1_u8(self, value: bool) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField_bool_1_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_2_1_u8(self, value: bool) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField_bool_2_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_3_1_u8(self, value: bool) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField_bool_3_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_7_1_u8(self, value: bool) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField_bool_7_1_u8::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_b4f0(self, value: CachedTieringDecision) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField_CachedTieringDecision_4_3_u8::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_09366 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> SourceTextModule_Flags {
        SourceTextModule_Flags::new(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_1_30(self, value: u32) -> SourceTextModule_Flags {
        SourceTextModule_Flags::new(BitField_u32_1_30::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_080c5 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> StackFrameInfo_Flags {
        StackFrameInfo_Flags::new_u32(BitField_bool_0_1::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_f38a5 {
    #[inline]
    pub unsafe fn with_BitField_bool_3_1(self, value: bool) -> Symbol_Flags {
        Symbol_Flags::new(BitField_bool_3_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_PrivateSymbolKind_0_2(self, value: PrivateSymbolKind) -> Symbol_Flags {
        Symbol_Flags::new(BitField_PrivateSymbolKind_0_2::update(self.value_, value))
    }
}

impl internal_BitFieldGroup_Flags_u32_5a5d3 {
    #[inline]
    pub unsafe fn with_BitField_bool_0_1(self, value: bool) -> TemplateInfo_Flags {
        TemplateInfo_Flags::new(BitField_bool_0_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_bool_1_1(self, value: bool) -> TemplateInfo_Flags {
        TemplateInfo_Flags::new(BitField_bool_1_1::update(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_2_29(self, value: u32) -> TemplateInfo_Flags {
        TemplateInfo_Flags::new(BitField_u32_2_29::update(self.value_, value))
    }
}
