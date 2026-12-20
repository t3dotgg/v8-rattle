// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-parser.cc, src/json/json-parser.h

use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool, Nothing_bool, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__system_error::errc::errc_;
use crate::src::base::bit_field::{
    BitField_bool_3_1_u8, BitField_bool_4_1_u8, BitField_usize_2_30, EscapeKindField, base_BitField_Type_0_2_48b36,
    base_BitField_Type_0_2_93e35,
};
use crate::src::base::bounds::IsInRange_u32_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{
    SmallVector_Handle_Object_128, SmallVector_Handle_Object_16, SmallVector_JsonProperty_32, SmallVector_f64_64,
    SmallVector_i32_64,
};
use crate::src::base::strings::HexValue;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr, Vector_const_u16, Vector_const_u8,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b,
};
use crate::src::codegen::compiler::SetScriptFieldsFromDetails;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kTaggedSize, kThrowOnError,
    language_mode, new_js_object_type, script_event_type,
};
use crate::src::common::high_allocation_throughput_scope::HighAllocationThroughputScope;
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::base::logging::CmpGEImpl_u32_i32;
use crate::src::copies::lib::__algorithm::copy_n::{
    copy_n_const_u16_ptr_usize_u16_ptr_0, copy_n_const_u16_ptr_usize_u8_ptr_0, copy_n_const_u8_ptr_usize_u16_ptr_0,
    copy_n_const_u8_ptr_usize_u8_ptr_0,
};
use crate::src::copies::lib::__algorithm::find::{find_const_u16_ptr_i8, find_const_u8_ptr_i8};
use crate::src::copies::lib::__algorithm::find_if::{
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_a4ca1,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_c02b5,
    __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_4b518,
    __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_9561e,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_ScriptDetails, optional_DirectHandle_InternalizedString, optional_DisallowSandboxAccess,
    optional_MessageTemplate, optional_ScriptDetails,
};
use crate::src::copies::lib::__utility::pair::{
    pair_Handle_Object_Handle_FixedArray, pair_Handle_Object_Handle_Object, pair_Handle_Object_aa96,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_JsonContinuation_2b669, __Cr_vector_JsonContinuation_f00d2};
use crate::src::copies::lib::array::{array_DirectHandle_Object_2, array_Tagged_Object_2};
use crate::src::copies::lib::tuple::{
    tie_Handle_Object_Handle_Object, tie_Handle_Object_MaybeHandle_Object, tuple_880f, tuple_fde6,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, FrameSummary_JavaScriptFrameSummary};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_DescriptorArray, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map,
    DirectHandle_Name, DirectHandle_NumberDictionary, DirectHandle_Object, DirectHandle_Script,
    DirectHandle_SeqOneByteString, DirectHandle_String_, DirectHandle_Union_String__Undefined, HandleScope,
    Handle_DescriptorArray, Handle_FixedArrayBase, Handle_InternalizedString, Handle_JSArray, Handle_JSFunction,
    Handle_JSObject, Handle_JSReceiver, Handle_Map, Handle_Object, Handle_ObjectTwoHashTable, Handle_SeqOneByteString,
    Handle_SeqTwoByteString, Handle_SharedFunctionInfo, Handle_String_, direct_handle_Smi, handle_DescriptorArray,
    handle_FixedArray, handle_InternalizedString, handle_Map, handle_Object, handle_ObjectTwoHashTable, handle_Smi,
    handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_FixedArrayBase, MaybeHandle_Object,
};
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::V8;
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{
    Cast_5bac, Cast_6014, Cast_FixedArray_FixedArrayBase_Tagged, Cast_FixedArray_Object_Handle,
    Cast_FixedDoubleArray_e8c4, Cast_HeapObject_Object_Tagged, Cast_JSAny_Object_DirectHandle,
    Cast_JSFunction_Object_Tagged, Cast_JSObject_Object_Tagged, Cast_JSReceiver_Object_Handle,
    Cast_ObjectTwoHashTable_Object_Handle, Cast_Script_Object_Tagged, Cast_SeqOneByteString_String__Handle,
    Cast_SeqOneByteString_String__Tagged, Cast_SeqTwoByteString_String__Handle, Cast_SeqTwoByteString_String__Tagged,
    Cast_SlicedString_String__Tagged, Cast_String__Name_Tagged, Cast_String__Object_Tagged,
    Cast_ThinString_String__Tagged, Cast_a7d1,
};
use crate::src::objects::descriptor_array::{DescriptorArray, descriptor_array_fast_iterable_state};
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, HOLEY_ELEMENTS, IsFastElementsKind, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_SMI_ELEMENTS,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{
    HashTableBase, HashTable_5234, HashTable_NumberDictionary_b611, ObjectMultiHashTableBase_ObjectTwoHashTable_2,
};
use crate::src::objects::heap_object::{
    HeapObject, IsHeapNumber_Tagged_HeapObject, IsJSFunction, IsJSObject, IsJSReceiver, IsScript,
    IsSlicedString_Tagged_HeapObject, IsString, IsSymbol_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::instance_type::IsTwoByteString;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_data_object_builder::{
    FoldedMutableHeapNumberAllocation, FoldedMutableHeapNumberAllocator, JSDataObjectBuilder,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver, ShouldConvertToSlowElements};
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{IsCallable, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE, Representation, property_location};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalOneByteString, ExternalTwoByteString, OneByteStringKey, SeqOneByteString, SeqOneByteSubStringKey,
    SeqTwoByteString, SlicedString, StringShape, String_, ThinString, TwoByteStringKey,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{
    Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_JSObject, Tagged_Map, Tagged_Object, Tagged_ObjectTwoHashTable,
    Tagged_String_,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::char_predicates::{AsciiAlphaToLower, IsDecimalDigit};
use crate::src::strings::unicode::{Latin1, Utf16};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::{
    CopyChars_u16_u16, CopyChars_u16_u8, CopyChars_u8_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9,
};
use crate::src::utils::utils::{
    CompareCharsEqual_i8_u16, CompareCharsEqual_i8_u8, CompareCharsEqual_u16_i8, CompareCharsEqual_u8_i8,
    CompareCharsEqual_u8_u16, CompareCharsEqual_u8_u8, PrintF, TryAddArrayIndexChar_u16, TryAddArrayIndexChar_u32,
    TryAddArrayIndexChar_u8,
};
use crate::third_party::fast_float::src::include::fast_float::ascii_number::{
    is_made_of_four_digits_fast, parse_four_digits_unrolled, read4_to_u32_i8,
};
use crate::third_party::fast_float::src::include::fast_float::float_common::{
    chars_format_, parse_options, parse_options_t_u16,
};
use crate::third_party::fast_float::src::include::fast_float::parse_number::{
    from_chars_advanced_f64_i8_i8_ptr, from_chars_advanced_f64_u16_u16_ptr,
};
use crate::third_party::highway::src::hwy::ops::generic_ops::{
    Eq_Vec128_u16_8, Eq_Vec128_u8_16, Gt_Vec128_u16_8, Lt_Vec128_u16_8, Lt_Vec128_u8_16,
};
use crate::third_party::highway::src::hwy::ops::shared::{Simd_u16_8_0, Simd_u8_16_0};
use crate::third_party::highway::src::hwy::ops::x86_128::{
    AllFalse_Simd_u16_8_0, AllFalse_Simd_u8_16_0, FindKnownFirstTrue_Simd_u16_8_0, FindKnownFirstTrue_Simd_u8_16_0,
    LoadU_Simd_u16_8_0, LoadU_Simd_u8_16_0, Or_u16_8_Mask128_u16_8, Or_u8_16_Mask128_u8_16, Set_Simd_u16_8_0,
    Set_Simd_u8_16_0,
};

// Table of one-character tokens, by character (0x00..0xFF only).
pub static one_char_json_tokens: rt::Const<[JsonToken; 256]> = rt::Const::new([
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::WHITESPACE,
    json_token::WHITESPACE,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::WHITESPACE,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::WHITESPACE,
    json_token::ILLEGAL,
    json_token::STRING,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::COMMA,
    json_token::NUMBER,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::NUMBER,
    json_token::COLON,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::LBRACK,
    json_token::ILLEGAL,
    json_token::RBRACK,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::FALSE_LITERAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::NULL_LITERAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::TRUE_LITERAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::LBRACE,
    json_token::ILLEGAL,
    json_token::RBRACE,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
    json_token::ILLEGAL,
]);

pub type EscapeKind = u8;
pub mod escape_kind {
    pub const kIllegal: u8 = 0;
    pub const kSelf: u8 = 1;
    pub const kBackspace: u8 = 2;
    pub const kTab: u8 = 3;
    pub const kNewLine: u8 = 4;
    pub const kFormFeed: u8 = 5;
    pub const kCarriageReturn: u8 = 6;
    pub const kUnicode: u8 = 7;
}

#[inline]
pub unsafe fn MayTerminateJsonString(flags: u8) -> bool { BitField_bool_3_1_u8::decode(flags) }

#[inline]
pub unsafe fn GetEscapeKind(flags: u8) -> EscapeKind { EscapeKindField::decode(flags) }

#[inline]
pub unsafe fn IsNumberContinuation(flags: u8) -> bool { BitField_bool_4_1_u8::decode(flags) }

// Table of one-character scan flags, by character (0x00..0xFF only).
pub static character_json_scan_flags: rt::Const<[u8; 256]> = rt::Const::new([
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 0, 0, 9, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 16, 1, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 2, 0, 0, 16, 5, 0, 0, 0, 0, 0, 0, 0,
    4, 0, 0, 0, 6, 0, 3, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
]);

#[inline]
pub unsafe fn IsJsonNumberContinuation_u8(c: u8) -> bool {
    IsNumberContinuation(*(character_json_scan_flags.p() as *const u8).offset(c as isize))
}

#[inline]
pub unsafe fn IsJsonNumberContinuation_u16(c: u16) -> bool {
    if c > Latin1::kMaxChar {
        return false;
    }
    IsNumberContinuation(*(character_json_scan_flags.p() as *const u8).offset(c as isize))
}

#[inline(always)]
pub unsafe fn ScanUpTo8MoreDecimalDigits_u8(cursor: *mut *const u8, end: *const u8, smi_value: *mut i32) {
    if rt::ptr_diff(end, *cursor) >= 8 {
        let mut digits = read4_to_u32_i8(*cursor as *const i8);
        if is_made_of_four_digits_fast(digits) {
            *smi_value =
                ((*smi_value).wrapping_mul(10000) as u32).wrapping_add(parse_four_digits_unrolled(digits)) as i32;
            *cursor = (*cursor).add(4);
            digits = read4_to_u32_i8(*cursor as *const i8);
            if is_made_of_four_digits_fast(digits) {
                *smi_value =
                    ((*smi_value).wrapping_mul(10000) as u32).wrapping_add(parse_four_digits_unrolled(digits)) as i32;
                *cursor = (*cursor).add(4);
                return;
            }
        }
        for _ in 0..3i32 {
            if !IsDecimalDigit(**cursor as u32) {
                break;
            }
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add((**cursor as i32).wrapping_sub(b'0' as i32));
            *cursor = (*cursor).add(1);
        }
    } else {
        while *cursor < end && IsDecimalDigit(**cursor as u32) {
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add((**cursor as i32).wrapping_sub(b'0' as i32));
            *cursor = (*cursor).add(1);
        }
    }
}

#[inline(always)]
pub unsafe fn ScanUpTo8MoreDecimalDigits_u16(cursor: *mut *const u16, end: *const u16, smi_value: *mut i32) {
    if rt::ptr_diff(end, *cursor) >= 8 {
        for _ in 0..8i32 {
            if !IsDecimalDigit(**cursor as u32) {
                break;
            }
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add((**cursor as i32).wrapping_sub(b'0' as i32));
            *cursor = (*cursor).add(1);
        }
    } else {
        while *cursor < end && IsDecimalDigit(**cursor as u32) {
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add((**cursor as i32).wrapping_sub(b'0' as i32));
            *cursor = (*cursor).add(1);
        }
    }
}

impl JsonParseInternalizer {
    pub unsafe fn Internalize(
        isolate: *mut Isolate,
        result: DirectHandle_Object,
        reviver: Handle_Object,
        source: Handle_String_,
        val_node: MaybeHandle_Object,
        pass_context_argument: bool,
    ) -> MaybeHandle_Object {
        let mut internalizer =
            Self::new(isolate, Cast_JSReceiver_Object_Handle(reviver, SourceLocation::CurrentIfDebug()), source);
        let holder = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            holder,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            result,
            NONE,
        );
        if pass_context_argument {
            // Three-argument reviver, so we add a context argument to each
            // callback to the reviver, and that context object will normally
            // have a source property.
            Self::InternalizeJsonProperty_2(
                &raw mut internalizer,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                name,
                val_node,
                result,
            )
        } else {
            // Faster two-argument reviver.
            Self::InternalizeJsonProperty_0(
                &raw mut internalizer,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(holder),
                name,
                val_node,
                DirectHandle_Object::new(),
            )
        }
    }

    pub unsafe fn InternalizeJsonProperty_2(
        this: *mut Self,
        holder: DirectHandle_JSReceiver,
        name: DirectHandle_String_,
        val_node: MaybeHandle_Object,
        snapshot: DirectHandle_Object,
    ) -> MaybeHandle_Object {
        let mut outer_scope = HandleScope::new((*this).isolate_);
        let _outer_scope = rt::guard(&raw mut outer_scope);
        let mut value = Handle_Object::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(holder),
            DirectHandle_Name::new_String__DirectHandle_String_(name),
        )
        .To_Object(&raw mut value)
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // When reviver_mode == kWithSource, the source text is passed
        // to the reviver if the reviver has not mucked with the originally parsed
        // value.
        let mut reviver_mode: JsonParseInternalizer_ReviverMode = 0;
        if 2 == Self::kWithSource as i32 && !Object::SameValue(value.op_deref(), snapshot.op_deref()) {
            reviver_mode = Self::NoSource(2);
        } else {
            reviver_mode = 2;
        }
        if IsJSReceiver(value.op_deref()) {
            // Value is non-primitive, so we may have to recurse deeper.
            let object = Cast_JSReceiver_Object_Handle(value, SourceLocation::CurrentIfDebug());
            let is_array = Object::IsArray(DirectHandle_Object::new_JSReceiver(object));
            if is_array.IsNothing() {
                return MaybeHandle_Object::new();
            }
            if Maybe_bool::FromJust_const(&raw const is_array) {
                let mut length_object = DirectHandle_Object::new();
                if !Object::GetLengthFromArrayLike((*this).isolate_, DirectHandle_JSReceiver::new_JSReceiver(object))
                    .To_Object(&raw mut length_object)
                {
                    return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                let length = Object::NumberValue_Tagged_Object(length_object.op_deref());
                if reviver_mode as i32 == Self::kWithSource as i32 {
                    let val_nodes_and_snapshots =
                        Cast_FixedArray_Object_Handle(val_node.ToHandleChecked(), SourceLocation::CurrentIfDebug());
                    let snapshot_length: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*val_nodes_and_snapshots.op_arrow().op_arrow()).base.base,
                    )) / 2;
                    let mut i: u32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                i as f64,
                            ));
                            let index_name = FactoryBase_Factory::NumberToString(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                index,
                                number_cache_mode::kBoth,
                            );
                            // Even if the array pointer snapshot matched, it's possible the
                            // array had new elements added that are not in the snapshotted
                            // elements.
                            let rv: bool = if i < snapshot_length {
                                Self::RecurseAndApply_2(
                                    this,
                                    object,
                                    index_name,
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::get(
                                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2),
                                        ),
                                        (*this).isolate_,
                                    ),
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::get(
                                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2).wrapping_add(1),
                                        ),
                                        (*this).isolate_,
                                    ),
                                )
                            } else {
                                Self::RecurseAndApply_1(
                                    this,
                                    object,
                                    index_name,
                                    Handle_Object::new(),
                                    Handle_Object::new(),
                                )
                            };
                            if !rv {
                                return MaybeHandle_Object::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut i: i32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                i as f64,
                            ));
                            let index_name = FactoryBase_Factory::NumberToString(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                index,
                                number_cache_mode::kBoth,
                            );
                            if !Self::RecurseAndApply_1(
                                this,
                                object,
                                index_name,
                                Handle_Object::new(),
                                Handle_Object::new(),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                let mut contents = DirectHandle_FixedArray::new();
                if !KeyAccumulator::GetKeys_Isolate_ptr(
                    (*this).isolate_,
                    DirectHandle_JSReceiver::new_JSReceiver(object),
                    key_collection_mode::kOwnOnly,
                    ENUMERABLE_STRINGS,
                    get_keys_conversion::kConvertToString,
                    false,
                    false,
                )
                .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut contents)
                {
                    return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                if reviver_mode as i32 == Self::kWithSource as i32 {
                    let val_nodes_and_snapshots = Cast_ObjectTwoHashTable_Object_Handle(
                        val_node.ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let contents_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*contents.op_arrow().op_arrow().op_arrow()).base.base,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope_3 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::get(
                                    contents.op_arrow().op_arrow().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        let mut property_val_node_and_snapshot = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Lookup(
                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                as *mut ObjectMultiHashTableBase_ObjectTwoHashTable_2,
                            DirectHandle_Object::new_String_(key_name),
                        );
                        let property_val_node = Handle_Object::new_Tagged_Object_Isolate_ptr(
                            *array_Tagged_Object_2::op_index(&raw mut property_val_node_and_snapshot, 0),
                            (*this).isolate_,
                        );
                        let property_snapshot = Handle_Object::new_Tagged_Object_Isolate_ptr(
                            *array_Tagged_Object_2::op_index(&raw mut property_val_node_and_snapshot, 1),
                            (*this).isolate_,
                        );
                        // Even if the object pointer snapshot matched, it's possible the
                        // object had new properties added that are not in the snapshotted
                        // contents.
                        let rv: bool = if !IsTheHole(property_snapshot.op_deref()) {
                            Self::RecurseAndApply_2(this, object, key_name, property_val_node, property_snapshot)
                        } else {
                            Self::RecurseAndApply_1(this, object, key_name, Handle_Object::new(), Handle_Object::new())
                        };
                        if !rv {
                            return MaybeHandle_Object::new();
                        }
                    }
                } else {
                    let contents_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*contents.op_arrow().op_arrow().op_arrow()).base.base,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope_4 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::get(
                                    contents.op_arrow().op_arrow().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        if !Self::RecurseAndApply_1(this, object, key_name, Handle_Object::new(), Handle_Object::new())
                        {
                            return MaybeHandle_Object::new();
                        }
                    }
                }
            }
        }
        if reviver_mode as i32 == Self::kWithoutContext as i32 {
            let mut args: [DirectHandle_Object; 2] =
                [DirectHandle_Object::new_String__DirectHandle_String_(name), DirectHandle_Object::new_Object(value)];
            let mut result = Handle_Object::new();
            if !Execution::Call(
                (*this).isolate_,
                DirectHandle_Object::new_JSReceiver((*this).reviver_),
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder),
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .To_Object(&raw mut result)
            {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            return MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(
                &raw mut outer_scope,
                result,
            ));
        }
        let context = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory((*this).isolate_),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function((*this).isolate_)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if reviver_mode as i32 == Self::kWithSource as i32 {
            let val: Handle_Object = val_node.ToHandleChecked();
            if IsString(val.op_deref()) {
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    (*this).isolate_,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(context),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::source_string(Isolate::factory(
                        (*this).isolate_,
                    )
                        as *mut FactoryBase_Factory)),
                    DirectHandle_Object::new_Object(val),
                    Just_ShouldThrow_148(kThrowOnError),
                )
                .Check();
            }
        }
        let mut args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_String__DirectHandle_String_(name),
            DirectHandle_Object::new_Object(value),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(context),
        ];
        let mut result = Handle_Object::new();
        if !Execution::Call(
            (*this).isolate_,
            DirectHandle_Object::new_JSReceiver((*this).reviver_),
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .To_Object(&raw mut result)
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut outer_scope, result))
    }

    pub unsafe fn InternalizeJsonProperty_0(
        this: *mut Self,
        holder: DirectHandle_JSReceiver,
        name: DirectHandle_String_,
        val_node: MaybeHandle_Object,
        snapshot: DirectHandle_Object,
    ) -> MaybeHandle_Object {
        let mut outer_scope = HandleScope::new((*this).isolate_);
        let _outer_scope = rt::guard(&raw mut outer_scope);
        let mut value = Handle_Object::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(holder),
            DirectHandle_Name::new_String__DirectHandle_String_(name),
        )
        .To_Object(&raw mut value)
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // When reviver_mode == kWithSource, the source text is passed
        // to the reviver if the reviver has not mucked with the originally parsed
        // value.
        let mut reviver_mode: JsonParseInternalizer_ReviverMode = 0;
        if 0 == Self::kWithSource as i32 && !Object::SameValue(value.op_deref(), snapshot.op_deref()) {
            reviver_mode = Self::NoSource(0);
        } else {
            reviver_mode = 0;
        }
        if IsJSReceiver(value.op_deref()) {
            // Value is non-primitive, so we may have to recurse deeper.
            let object = Cast_JSReceiver_Object_Handle(value, SourceLocation::CurrentIfDebug());
            let is_array = Object::IsArray(DirectHandle_Object::new_JSReceiver(object));
            if is_array.IsNothing() {
                return MaybeHandle_Object::new();
            }
            if Maybe_bool::FromJust_const(&raw const is_array) {
                let mut length_object = DirectHandle_Object::new();
                if !Object::GetLengthFromArrayLike((*this).isolate_, DirectHandle_JSReceiver::new_JSReceiver(object))
                    .To_Object(&raw mut length_object)
                {
                    return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                let length = Object::NumberValue_Tagged_Object(length_object.op_deref());
                if reviver_mode as i32 == Self::kWithSource as i32 {
                    let val_nodes_and_snapshots =
                        Cast_FixedArray_Object_Handle(val_node.ToHandleChecked(), SourceLocation::CurrentIfDebug());
                    let snapshot_length: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*val_nodes_and_snapshots.op_arrow().op_arrow()).base.base,
                    )) / 2;
                    let mut i: u32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                i as f64,
                            ));
                            let index_name = FactoryBase_Factory::NumberToString(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                index,
                                number_cache_mode::kBoth,
                            );
                            // Even if the array pointer snapshot matched, it's possible the
                            // array had new elements added that are not in the snapshotted
                            // elements.
                            let rv: bool = if i < snapshot_length {
                                Self::RecurseAndApply_2(
                                    this,
                                    object,
                                    index_name,
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::get(
                                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2),
                                        ),
                                        (*this).isolate_,
                                    ),
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::get(
                                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2).wrapping_add(1),
                                        ),
                                        (*this).isolate_,
                                    ),
                                )
                            } else {
                                Self::RecurseAndApply_1(
                                    this,
                                    object,
                                    index_name,
                                    Handle_Object::new(),
                                    Handle_Object::new(),
                                )
                            };
                            if !rv {
                                return MaybeHandle_Object::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut i: i32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                i as f64,
                            ));
                            let index_name = FactoryBase_Factory::NumberToString(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                index,
                                number_cache_mode::kBoth,
                            );
                            if !Self::RecurseAndApply_0(
                                this,
                                object,
                                index_name,
                                Handle_Object::new(),
                                Handle_Object::new(),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                let mut contents = DirectHandle_FixedArray::new();
                if !KeyAccumulator::GetKeys_Isolate_ptr(
                    (*this).isolate_,
                    DirectHandle_JSReceiver::new_JSReceiver(object),
                    key_collection_mode::kOwnOnly,
                    ENUMERABLE_STRINGS,
                    get_keys_conversion::kConvertToString,
                    false,
                    false,
                )
                .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut contents)
                {
                    return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                if reviver_mode as i32 == Self::kWithSource as i32 {
                    let val_nodes_and_snapshots = Cast_ObjectTwoHashTable_Object_Handle(
                        val_node.ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let contents_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*contents.op_arrow().op_arrow().op_arrow()).base.base,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope_3 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::get(
                                    contents.op_arrow().op_arrow().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        let mut property_val_node_and_snapshot = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Lookup(
                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                as *mut ObjectMultiHashTableBase_ObjectTwoHashTable_2,
                            DirectHandle_Object::new_String_(key_name),
                        );
                        let property_val_node = Handle_Object::new_Tagged_Object_Isolate_ptr(
                            *array_Tagged_Object_2::op_index(&raw mut property_val_node_and_snapshot, 0),
                            (*this).isolate_,
                        );
                        let property_snapshot = Handle_Object::new_Tagged_Object_Isolate_ptr(
                            *array_Tagged_Object_2::op_index(&raw mut property_val_node_and_snapshot, 1),
                            (*this).isolate_,
                        );
                        // Even if the object pointer snapshot matched, it's possible the
                        // object had new properties added that are not in the snapshotted
                        // contents.
                        let rv: bool = if !IsTheHole(property_snapshot.op_deref()) {
                            Self::RecurseAndApply_2(this, object, key_name, property_val_node, property_snapshot)
                        } else {
                            Self::RecurseAndApply_1(this, object, key_name, Handle_Object::new(), Handle_Object::new())
                        };
                        if !rv {
                            return MaybeHandle_Object::new();
                        }
                    }
                } else {
                    let contents_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*contents.op_arrow().op_arrow().op_arrow()).base.base,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope_4 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::get(
                                    contents.op_arrow().op_arrow().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        if !Self::RecurseAndApply_0(this, object, key_name, Handle_Object::new(), Handle_Object::new())
                        {
                            return MaybeHandle_Object::new();
                        }
                    }
                }
            }
        }
        if reviver_mode as i32 == Self::kWithoutContext as i32 {
            let mut args: [DirectHandle_Object; 2] =
                [DirectHandle_Object::new_String__DirectHandle_String_(name), DirectHandle_Object::new_Object(value)];
            let mut result = Handle_Object::new();
            if !Execution::Call(
                (*this).isolate_,
                DirectHandle_Object::new_JSReceiver((*this).reviver_),
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder),
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .To_Object(&raw mut result)
            {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            return MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(
                &raw mut outer_scope,
                result,
            ));
        }
        let context = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory((*this).isolate_),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function((*this).isolate_)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if reviver_mode as i32 == Self::kWithSource as i32 {
            let val: Handle_Object = val_node.ToHandleChecked();
            if IsString(val.op_deref()) {
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    (*this).isolate_,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(context),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::source_string(Isolate::factory(
                        (*this).isolate_,
                    )
                        as *mut FactoryBase_Factory)),
                    DirectHandle_Object::new_Object(val),
                    Just_ShouldThrow_148(kThrowOnError),
                )
                .Check();
            }
        }
        let mut args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_String__DirectHandle_String_(name),
            DirectHandle_Object::new_Object(value),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(context),
        ];
        let mut result = Handle_Object::new();
        if !Execution::Call(
            (*this).isolate_,
            DirectHandle_Object::new_JSReceiver((*this).reviver_),
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .To_Object(&raw mut result)
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut outer_scope, result))
    }

    pub unsafe fn InternalizeJsonProperty_1(
        this: *mut Self,
        holder: DirectHandle_JSReceiver,
        name: DirectHandle_String_,
        val_node: MaybeHandle_Object,
        snapshot: DirectHandle_Object,
    ) -> MaybeHandle_Object {
        let mut outer_scope = HandleScope::new((*this).isolate_);
        let _outer_scope = rt::guard(&raw mut outer_scope);
        let mut value = Handle_Object::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(holder),
            DirectHandle_Name::new_String__DirectHandle_String_(name),
        )
        .To_Object(&raw mut value)
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // When reviver_mode == kWithSource, the source text is passed
        // to the reviver if the reviver has not mucked with the originally parsed
        // value.
        let mut reviver_mode: JsonParseInternalizer_ReviverMode = 0;
        if 1 == Self::kWithSource as i32 && !Object::SameValue(value.op_deref(), snapshot.op_deref()) {
            reviver_mode = Self::NoSource(1);
        } else {
            reviver_mode = 1;
        }
        if IsJSReceiver(value.op_deref()) {
            // Value is non-primitive, so we may have to recurse deeper.
            let object = Cast_JSReceiver_Object_Handle(value, SourceLocation::CurrentIfDebug());
            let is_array = Object::IsArray(DirectHandle_Object::new_JSReceiver(object));
            if is_array.IsNothing() {
                return MaybeHandle_Object::new();
            }
            if Maybe_bool::FromJust_const(&raw const is_array) {
                let mut length_object = DirectHandle_Object::new();
                if !Object::GetLengthFromArrayLike((*this).isolate_, DirectHandle_JSReceiver::new_JSReceiver(object))
                    .To_Object(&raw mut length_object)
                {
                    return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                let length = Object::NumberValue_Tagged_Object(length_object.op_deref());
                if reviver_mode as i32 == Self::kWithSource as i32 {
                    let val_nodes_and_snapshots =
                        Cast_FixedArray_Object_Handle(val_node.ToHandleChecked(), SourceLocation::CurrentIfDebug());
                    let snapshot_length: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*val_nodes_and_snapshots.op_arrow().op_arrow()).base.base,
                    )) / 2;
                    let mut i: u32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                i as f64,
                            ));
                            let index_name = FactoryBase_Factory::NumberToString(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                index,
                                number_cache_mode::kBoth,
                            );
                            // Even if the array pointer snapshot matched, it's possible the
                            // array had new elements added that are not in the snapshotted
                            // elements.
                            let rv: bool = if i < snapshot_length {
                                Self::RecurseAndApply_2(
                                    this,
                                    object,
                                    index_name,
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::get(
                                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2),
                                        ),
                                        (*this).isolate_,
                                    ),
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::get(
                                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2).wrapping_add(1),
                                        ),
                                        (*this).isolate_,
                                    ),
                                )
                            } else {
                                Self::RecurseAndApply_1(
                                    this,
                                    object,
                                    index_name,
                                    Handle_Object::new(),
                                    Handle_Object::new(),
                                )
                            };
                            if !rv {
                                return MaybeHandle_Object::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut i: i32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                i as f64,
                            ));
                            let index_name = FactoryBase_Factory::NumberToString(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                                index,
                                number_cache_mode::kBoth,
                            );
                            if !Self::RecurseAndApply_1(
                                this,
                                object,
                                index_name,
                                Handle_Object::new(),
                                Handle_Object::new(),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                let mut contents = DirectHandle_FixedArray::new();
                if !KeyAccumulator::GetKeys_Isolate_ptr(
                    (*this).isolate_,
                    DirectHandle_JSReceiver::new_JSReceiver(object),
                    key_collection_mode::kOwnOnly,
                    ENUMERABLE_STRINGS,
                    get_keys_conversion::kConvertToString,
                    false,
                    false,
                )
                .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut contents)
                {
                    return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                if reviver_mode as i32 == Self::kWithSource as i32 {
                    let val_nodes_and_snapshots = Cast_ObjectTwoHashTable_Object_Handle(
                        val_node.ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let contents_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*contents.op_arrow().op_arrow().op_arrow()).base.base,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope_3 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::get(
                                    contents.op_arrow().op_arrow().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        let mut property_val_node_and_snapshot = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Lookup(
                            val_nodes_and_snapshots.op_arrow().op_arrow()
                                as *mut ObjectMultiHashTableBase_ObjectTwoHashTable_2,
                            DirectHandle_Object::new_String_(key_name),
                        );
                        let property_val_node = Handle_Object::new_Tagged_Object_Isolate_ptr(
                            *array_Tagged_Object_2::op_index(&raw mut property_val_node_and_snapshot, 0),
                            (*this).isolate_,
                        );
                        let property_snapshot = Handle_Object::new_Tagged_Object_Isolate_ptr(
                            *array_Tagged_Object_2::op_index(&raw mut property_val_node_and_snapshot, 1),
                            (*this).isolate_,
                        );
                        // Even if the object pointer snapshot matched, it's possible the
                        // object had new properties added that are not in the snapshotted
                        // contents.
                        let rv: bool = if !IsTheHole(property_snapshot.op_deref()) {
                            Self::RecurseAndApply_2(this, object, key_name, property_val_node, property_snapshot)
                        } else {
                            Self::RecurseAndApply_1(this, object, key_name, Handle_Object::new(), Handle_Object::new())
                        };
                        if !rv {
                            return MaybeHandle_Object::new();
                        }
                    }
                } else {
                    let contents_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*contents.op_arrow().op_arrow().op_arrow()).base.base,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope_4 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle_String_::new_Tagged_String__Isolate_ptr(
                            Cast_String__Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::get(
                                    contents.op_arrow().op_arrow().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        if !Self::RecurseAndApply_1(this, object, key_name, Handle_Object::new(), Handle_Object::new())
                        {
                            return MaybeHandle_Object::new();
                        }
                    }
                }
            }
        }
        if reviver_mode as i32 == Self::kWithoutContext as i32 {
            let mut args: [DirectHandle_Object; 2] =
                [DirectHandle_Object::new_String__DirectHandle_String_(name), DirectHandle_Object::new_Object(value)];
            let mut result = Handle_Object::new();
            if !Execution::Call(
                (*this).isolate_,
                DirectHandle_Object::new_JSReceiver((*this).reviver_),
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder),
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .To_Object(&raw mut result)
            {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            return MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(
                &raw mut outer_scope,
                result,
            ));
        }
        let context = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory((*this).isolate_),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function((*this).isolate_)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if reviver_mode as i32 == Self::kWithSource as i32 {
            let val: Handle_Object = val_node.ToHandleChecked();
            if IsString(val.op_deref()) {
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    (*this).isolate_,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(context),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::source_string(Isolate::factory(
                        (*this).isolate_,
                    )
                        as *mut FactoryBase_Factory)),
                    DirectHandle_Object::new_Object(val),
                    Just_ShouldThrow_148(kThrowOnError),
                )
                .Check();
            }
        }
        let mut args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_String__DirectHandle_String_(name),
            DirectHandle_Object::new_Object(value),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(context),
        ];
        let mut result = Handle_Object::new();
        if !Execution::Call(
            (*this).isolate_,
            DirectHandle_Object::new_JSReceiver((*this).reviver_),
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(holder),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_a369b(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .To_Object(&raw mut result)
        {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut outer_scope, result))
    }

    pub unsafe fn RecurseAndApply_2(
        this: *mut Self,
        holder: Handle_JSReceiver,
        name: Handle_String_,
        val_node: Handle_Object,
        snapshot: Handle_Object,
    ) -> bool {
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let mut result = DirectHandle_Object::new();
        if !Self::InternalizeJsonProperty_2(
            this,
            DirectHandle_JSReceiver::new_JSReceiver(holder),
            DirectHandle_String_::new_String_(name),
            MaybeHandle_Object::new_Object(val_node),
            DirectHandle_Object::new_Object(snapshot),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut result)
        {
            return false;
        }
        let mut change_result = Nothing_bool();
        if IsUndefined(result.op_deref()) {
            change_result = JSReceiver::DeletePropertyOrElement_DirectHandle_Name(
                (*this).isolate_,
                DirectHandle_JSReceiver::new_JSReceiver(holder),
                DirectHandle_Name::new_String_(name),
                language_mode::kSloppy,
            );
        } else {
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(
                &raw mut desc,
                Cast_JSAny_Object_DirectHandle(result, SourceLocation::CurrentIfDebug()),
            );
            PropertyDescriptor::set_configurable(&raw mut desc, true);
            PropertyDescriptor::set_enumerable(&raw mut desc, true);
            PropertyDescriptor::set_writable(&raw mut desc, true);
            change_result = JSReceiver::DefineOwnProperty(
                (*this).isolate_,
                DirectHandle_JSReceiver::new_JSReceiver(holder),
                DirectHandle_Object::new_String_(name),
                &raw mut desc,
                Just_ShouldThrow_148(kDontThrow),
            );
        }
        if change_result.IsEmpty() {
            return false;
        }
        true
    }

    pub unsafe fn RecurseAndApply_0(
        this: *mut Self,
        holder: Handle_JSReceiver,
        name: Handle_String_,
        val_node: Handle_Object,
        snapshot: Handle_Object,
    ) -> bool {
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let mut result = DirectHandle_Object::new();
        if !Self::InternalizeJsonProperty_0(
            this,
            DirectHandle_JSReceiver::new_JSReceiver(holder),
            DirectHandle_String_::new_String_(name),
            MaybeHandle_Object::new_Object(val_node),
            DirectHandle_Object::new_Object(snapshot),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut result)
        {
            return false;
        }
        let mut change_result = Nothing_bool();
        if IsUndefined(result.op_deref()) {
            change_result = JSReceiver::DeletePropertyOrElement_DirectHandle_Name(
                (*this).isolate_,
                DirectHandle_JSReceiver::new_JSReceiver(holder),
                DirectHandle_Name::new_String_(name),
                language_mode::kSloppy,
            );
        } else {
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(
                &raw mut desc,
                Cast_JSAny_Object_DirectHandle(result, SourceLocation::CurrentIfDebug()),
            );
            PropertyDescriptor::set_configurable(&raw mut desc, true);
            PropertyDescriptor::set_enumerable(&raw mut desc, true);
            PropertyDescriptor::set_writable(&raw mut desc, true);
            change_result = JSReceiver::DefineOwnProperty(
                (*this).isolate_,
                DirectHandle_JSReceiver::new_JSReceiver(holder),
                DirectHandle_Object::new_String_(name),
                &raw mut desc,
                Just_ShouldThrow_148(kDontThrow),
            );
        }
        if change_result.IsEmpty() {
            return false;
        }
        true
    }

    pub unsafe fn RecurseAndApply_1(
        this: *mut Self,
        holder: Handle_JSReceiver,
        name: Handle_String_,
        val_node: Handle_Object,
        snapshot: Handle_Object,
    ) -> bool {
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let mut result = DirectHandle_Object::new();
        if !Self::InternalizeJsonProperty_1(
            this,
            DirectHandle_JSReceiver::new_JSReceiver(holder),
            DirectHandle_String_::new_String_(name),
            MaybeHandle_Object::new_Object(val_node),
            DirectHandle_Object::new_Object(snapshot),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut result)
        {
            return false;
        }
        let mut change_result = Nothing_bool();
        if IsUndefined(result.op_deref()) {
            change_result = JSReceiver::DeletePropertyOrElement_DirectHandle_Name(
                (*this).isolate_,
                DirectHandle_JSReceiver::new_JSReceiver(holder),
                DirectHandle_Name::new_String_(name),
                language_mode::kSloppy,
            );
        } else {
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(
                &raw mut desc,
                Cast_JSAny_Object_DirectHandle(result, SourceLocation::CurrentIfDebug()),
            );
            PropertyDescriptor::set_configurable(&raw mut desc, true);
            PropertyDescriptor::set_enumerable(&raw mut desc, true);
            PropertyDescriptor::set_writable(&raw mut desc, true);
            change_result = JSReceiver::DefineOwnProperty(
                (*this).isolate_,
                DirectHandle_JSReceiver::new_JSReceiver(holder),
                DirectHandle_Object::new_String_(name),
                &raw mut desc,
                Just_ShouldThrow_148(kDontThrow),
            );
        }
        if change_result.IsEmpty() {
            return false;
        }
        true
    }
}

impl JsonParser_u8 {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: optional_ScriptDetails,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_constructor_ = Isolate::object_function((*this).isolate_);
        (*this).original_source_ = source;
        (*this).source_ = Handle_String_::new();
        (*this).script_details_ = script_details;
        (*this).parsed_val_node_ = MaybeHandle_Object::new();
        SmallVector_Handle_Object_128::ctor(&raw mut (*this).element_stack_);
        SmallVector_JsonProperty_32::ctor(&raw mut (*this).property_stack_);
        SmallVector_f64_64::ctor(&raw mut (*this).double_elements_);
        SmallVector_i32_64::ctor(&raw mut (*this).smi_elements_);
        (*this).remaining_heuristic_internalizations_ =
            (*v8_flags.p()).json_parse_max_heuristically_internalized_strings.to_u32();
        let mut start: usize = 0;
        let length = String_::length(source.op_arrow().op_arrow()) as usize;
        if IsSlicedString_Tagged_HeapObject(source.op_deref().base) {
            let string = Cast_SlicedString_String__Tagged(source.op_deref(), SourceLocation::CurrentIfDebug());
            start = SlicedString::offset(string.op_arrow()) as usize;
            let mut parent = SlicedString::parent(string.op_arrow());
            if IsThinString_Tagged_HeapObject(parent.base) {
                Tagged_String_::op_assign_InternalizedString(
                    &raw mut parent,
                    ThinString::actual(
                        Cast_ThinString_String__Tagged(parent, SourceLocation::CurrentIfDebug()).op_arrow(),
                    ),
                );
            }
            (*this).source_ = handle_String_(parent, isolate);
        } else {
            (*this).source_ = String_::Flatten_String__Handle(isolate, source, allocation_type::kYoung);
        }
        if StringShape::new_Tagged_String_((*this).source_.op_deref()).IsExternal() {
            (*this).chars_ = ExternalOneByteString::GetChars(
                Cast_5bac((*this).source_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            );
            (*this).chars_may_relocate_ = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            LocalHeap::AddGCEpilogueCallback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::UpdatePointersCallback),
                this as *mut rt::c_void,
                GCCallbacksInSafepoint::kAll,
            );
            (*this).chars_ = SeqOneByteString::GetChars(
                Cast_SeqOneByteString_String__Tagged((*this).source_.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
                no_gc,
            );
            (*this).chars_may_relocate_ = true;
        }
        (*this).cursor_ = (*this).chars_.add(start);
        (*this).end_ = (*this).cursor_.add(length);
    }
}

impl JsonParser_u16 {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle_String_,
        script_details: optional_ScriptDetails,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_constructor_ = Isolate::object_function((*this).isolate_);
        (*this).original_source_ = source;
        (*this).source_ = Handle_String_::new();
        (*this).script_details_ = script_details;
        (*this).parsed_val_node_ = MaybeHandle_Object::new();
        SmallVector_Handle_Object_128::ctor(&raw mut (*this).element_stack_);
        SmallVector_JsonProperty_32::ctor(&raw mut (*this).property_stack_);
        SmallVector_f64_64::ctor(&raw mut (*this).double_elements_);
        SmallVector_i32_64::ctor(&raw mut (*this).smi_elements_);
        (*this).remaining_heuristic_internalizations_ =
            (*v8_flags.p()).json_parse_max_heuristically_internalized_strings.to_u32();
        let mut start: usize = 0;
        let length = String_::length(source.op_arrow().op_arrow()) as usize;
        if IsSlicedString_Tagged_HeapObject(source.op_deref().base) {
            let string = Cast_SlicedString_String__Tagged(source.op_deref(), SourceLocation::CurrentIfDebug());
            start = SlicedString::offset(string.op_arrow()) as usize;
            let mut parent = SlicedString::parent(string.op_arrow());
            if IsThinString_Tagged_HeapObject(parent.base) {
                Tagged_String_::op_assign_InternalizedString(
                    &raw mut parent,
                    ThinString::actual(
                        Cast_ThinString_String__Tagged(parent, SourceLocation::CurrentIfDebug()).op_arrow(),
                    ),
                );
            }
            (*this).source_ = handle_String_(parent, isolate);
        } else {
            (*this).source_ = String_::Flatten_String__Handle(isolate, source, allocation_type::kYoung);
        }
        if StringShape::new_Tagged_String_((*this).source_.op_deref()).IsExternal() {
            (*this).chars_ = ExternalTwoByteString::GetChars(
                Cast_a7d1((*this).source_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            );
            (*this).chars_may_relocate_ = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            LocalHeap::AddGCEpilogueCallback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::UpdatePointersCallback),
                this as *mut rt::c_void,
                GCCallbacksInSafepoint::kAll,
            );
            (*this).chars_ = SeqTwoByteString::GetChars(
                Cast_SeqTwoByteString_String__Tagged((*this).source_.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
                no_gc,
            );
            (*this).chars_may_relocate_ = true;
        }
        (*this).cursor_ = (*this).chars_.add(start);
        (*this).end_ = (*this).cursor_.add(length);
    }
}

impl JsonParser_u8 {
    pub unsafe fn IsSpecialString(this: *mut Self) -> bool {
        // The special cases are undefined, NaN, Infinity, and {} being passed to the
        // parse method
        let offset: i32 = if IsSlicedString_Tagged_HeapObject((*this).original_source_.op_deref().base) {
            SlicedString::offset(
                Cast_SlicedString_String__Tagged((*this).original_source_.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )
        } else {
            0
        };
        let length = String_::length((*this).original_source_.op_arrow().op_arrow()) as usize;
        match length {
            15 => CompareCharsEqual_u8_i8(
                (*this).chars_.offset(offset as isize),
                c"[object Object]".as_ptr(),
                size_of::<[i8; 16]>() - 1,
            ),
            9 => CompareCharsEqual_u8_i8(
                (*this).chars_.offset(offset as isize),
                c"undefined".as_ptr(),
                size_of::<[i8; 10]>() - 1,
            ),
            8 => CompareCharsEqual_u8_i8(
                (*this).chars_.offset(offset as isize),
                c"Infinity".as_ptr(),
                size_of::<[i8; 9]>() - 1,
            ),
            3 => CompareCharsEqual_u8_i8(
                (*this).chars_.offset(offset as isize),
                c"NaN".as_ptr(),
                size_of::<[i8; 4]>() - 1,
            ),
            _ => false,
        }
    }
}

impl JsonParser_u16 {
    pub unsafe fn IsSpecialString(this: *mut Self) -> bool {
        // The special cases are undefined, NaN, Infinity, and {} being passed to the
        // parse method
        let offset: i32 = if IsSlicedString_Tagged_HeapObject((*this).original_source_.op_deref().base) {
            SlicedString::offset(
                Cast_SlicedString_String__Tagged((*this).original_source_.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )
        } else {
            0
        };
        let length = String_::length((*this).original_source_.op_arrow().op_arrow()) as usize;
        match length {
            15 => CompareCharsEqual_u16_i8(
                (*this).chars_.offset(offset as isize),
                c"[object Object]".as_ptr(),
                size_of::<[i8; 16]>() - 1,
            ),
            9 => CompareCharsEqual_u16_i8(
                (*this).chars_.offset(offset as isize),
                c"undefined".as_ptr(),
                size_of::<[i8; 10]>() - 1,
            ),
            8 => CompareCharsEqual_u16_i8(
                (*this).chars_.offset(offset as isize),
                c"Infinity".as_ptr(),
                size_of::<[i8; 9]>() - 1,
            ),
            3 => CompareCharsEqual_u16_i8(
                (*this).chars_.offset(offset as isize),
                c"NaN".as_ptr(),
                size_of::<[i8; 4]>() - 1,
            ),
            _ => false,
        }
    }
}

impl JsonParser_u8 {
    pub unsafe fn GetErrorMessageWithEllipses(
        this: *mut Self,
        arg: *mut DirectHandle_Object,
        arg2: *mut DirectHandle_Object,
        pos: i32,
    ) -> MessageTemplate {
        let mut message: MessageTemplate = 0;
        let factory = Self::factory(this);
        *arg = DirectHandle_Object::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
            factory as *mut FactoryBase_Factory,
            *(*this).cursor_ as u16,
        ));
        let origin_source_length = String_::length((*this).original_source_.op_arrow().op_arrow()) as i32;
        // Only provide context for strings with at least
        // kMinOriginalSourceLengthForContext characters in length.
        if origin_source_length >= Self::kMinOriginalSourceLengthForContext {
            let mut substring_start: i32 = 0;
            let mut substring_end = origin_source_length;
            if pos < Self::kMaxContextCharacters {
                message = message_template::kJsonParseUnexpectedTokenStartStringWithContext;
                // Output the string followed by ellipses.
                substring_end = pos.wrapping_add(Self::kMaxContextCharacters);
            } else if pos >= Self::kMaxContextCharacters
                && pos < origin_source_length.wrapping_sub(Self::kMaxContextCharacters)
            {
                message = message_template::kJsonParseUnexpectedTokenSurroundStringWithContext;
                // Add context before and after position of bad token surrounded by
                // ellipses.
                substring_start = pos.wrapping_sub(Self::kMaxContextCharacters);
                substring_end = pos.wrapping_add(Self::kMaxContextCharacters);
            } else {
                message = message_template::kJsonParseUnexpectedTokenEndStringWithContext;
                // Add ellipses followed by some context before bad token.
                substring_start = pos.wrapping_sub(Self::kMaxContextCharacters);
            }
            *arg2 = DirectHandle_Object::new_String_(Factory::NewSubString_String__Handle(
                factory,
                (*this).original_source_,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2 = DirectHandle_Object::new_String_((*this).original_source_);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = message_template::kJsonParseUnexpectedTokenShortString;
        }
        message
    }
}

impl JsonParser_u16 {
    pub unsafe fn GetErrorMessageWithEllipses(
        this: *mut Self,
        arg: *mut DirectHandle_Object,
        arg2: *mut DirectHandle_Object,
        pos: i32,
    ) -> MessageTemplate {
        let mut message: MessageTemplate = 0;
        let factory = Self::factory(this);
        *arg = DirectHandle_Object::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
            factory as *mut FactoryBase_Factory,
            *(*this).cursor_,
        ));
        let origin_source_length = String_::length((*this).original_source_.op_arrow().op_arrow()) as i32;
        // Only provide context for strings with at least
        // kMinOriginalSourceLengthForContext characters in length.
        if origin_source_length >= Self::kMinOriginalSourceLengthForContext {
            let mut substring_start: i32 = 0;
            let mut substring_end = origin_source_length;
            if pos < Self::kMaxContextCharacters {
                message = message_template::kJsonParseUnexpectedTokenStartStringWithContext;
                // Output the string followed by ellipses.
                substring_end = pos.wrapping_add(Self::kMaxContextCharacters);
            } else if pos >= Self::kMaxContextCharacters
                && pos < origin_source_length.wrapping_sub(Self::kMaxContextCharacters)
            {
                message = message_template::kJsonParseUnexpectedTokenSurroundStringWithContext;
                // Add context before and after position of bad token surrounded by
                // ellipses.
                substring_start = pos.wrapping_sub(Self::kMaxContextCharacters);
                substring_end = pos.wrapping_add(Self::kMaxContextCharacters);
            } else {
                message = message_template::kJsonParseUnexpectedTokenEndStringWithContext;
                // Add ellipses followed by some context before bad token.
                substring_start = pos.wrapping_sub(Self::kMaxContextCharacters);
            }
            *arg2 = DirectHandle_Object::new_String_(Factory::NewSubString_String__Handle(
                factory,
                (*this).original_source_,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2 = DirectHandle_Object::new_String_((*this).original_source_);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = message_template::kJsonParseUnexpectedTokenShortString;
        }
        message
    }
}

impl JsonParser_u8 {
    pub unsafe fn LookUpErrorMessageForJsonToken(
        this: *mut Self,
        token: JsonToken,
        arg: *mut DirectHandle_Object,
        arg2: *mut DirectHandle_Object,
        pos: i32,
    ) -> MessageTemplate {
        let mut message: MessageTemplate = 0;
        match token {
            json_token::EOS => {
                message = message_template::kJsonParseUnexpectedEOS;
            }
            json_token::NUMBER => {
                message = message_template::kJsonParseUnexpectedTokenNumber;
            }
            json_token::STRING => {
                message = message_template::kJsonParseUnexpectedTokenString;
            }
            _ => {
                // Output entire string without ellipses and don't provide the token
                // that was unexpected because it makes the error messages more confusing
                if Self::IsSpecialString(this) {
                    *arg = DirectHandle_Object::new_String_((*this).original_source_);
                    message = message_template::kJsonParseShortString;
                } else {
                    message = Self::GetErrorMessageWithEllipses(this, arg, arg2, pos);
                }
            }
        }
        message
    }
}

impl JsonParser_u16 {
    pub unsafe fn LookUpErrorMessageForJsonToken(
        this: *mut Self,
        token: JsonToken,
        arg: *mut DirectHandle_Object,
        arg2: *mut DirectHandle_Object,
        pos: i32,
    ) -> MessageTemplate {
        let mut message: MessageTemplate = 0;
        match token {
            json_token::EOS => {
                message = message_template::kJsonParseUnexpectedEOS;
            }
            json_token::NUMBER => {
                message = message_template::kJsonParseUnexpectedTokenNumber;
            }
            json_token::STRING => {
                message = message_template::kJsonParseUnexpectedTokenString;
            }
            _ => {
                // Output entire string without ellipses and don't provide the token
                // that was unexpected because it makes the error messages more confusing
                if Self::IsSpecialString(this) {
                    *arg = DirectHandle_Object::new_String_((*this).original_source_);
                    message = message_template::kJsonParseShortString;
                } else {
                    message = Self::GetErrorMessageWithEllipses(this, arg, arg2, pos);
                }
            }
        }
        message
    }
}

impl JsonParser_u8 {
    pub unsafe fn CalculateFileLocation(
        this: *mut Self,
        line: *mut DirectHandle_Object,
        column: *mut DirectHandle_Object,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start: *const u8 =
            (*this).chars_.offset(if IsSlicedString_Tagged_HeapObject((*this).original_source_.op_deref().base) {
                SlicedString::offset(
                    Cast_SlicedString_String__Tagged(
                        (*this).original_source_.op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                0i32
            } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = (*this).cursor_;
        while cursor < end {
            if *cursor == 13 && cursor < end.sub(1) && *cursor.add(1) == b'\n' {
                // \r\n counts as a single line terminator, as of
                // https://tc39.es/ecma262/#sec-line-terminators. JSON itself does not
                // have a notion of lines or line terminators.
                cursor = cursor.add(1);
            }
            if *cursor == 13 || *cursor == b'\n' {
                line_number = line_number.wrapping_add(1);
                last_line_break = cursor.add(1);
            }
            cursor = cursor.add(1);
        }
        let column_number: i32 = 1i32.wrapping_add(rt::ptr_diff(cursor, last_line_break) as i32);
        *line = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
            Smi::FromInt(line_number),
            Self::isolate(this),
        ));
        *column = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
            Smi::FromInt(column_number),
            Self::isolate(this),
        ));
    }
}

impl JsonParser_u16 {
    pub unsafe fn CalculateFileLocation(
        this: *mut Self,
        line: *mut DirectHandle_Object,
        column: *mut DirectHandle_Object,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start: *const u16 =
            (*this).chars_.offset(if IsSlicedString_Tagged_HeapObject((*this).original_source_.op_deref().base) {
                SlicedString::offset(
                    Cast_SlicedString_String__Tagged(
                        (*this).original_source_.op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                0i32
            } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = (*this).cursor_;
        while cursor < end {
            if *cursor == 13 && cursor < end.sub(1) && *cursor.add(1) == b'\n' as u16 {
                // \r\n counts as a single line terminator, as of
                // https://tc39.es/ecma262/#sec-line-terminators. JSON itself does not
                // have a notion of lines or line terminators.
                cursor = cursor.add(1);
            }
            if *cursor == 13 || *cursor == b'\n' as u16 {
                line_number = line_number.wrapping_add(1);
                last_line_break = cursor.add(1);
            }
            cursor = cursor.add(1);
        }
        let column_number: i32 = 1i32.wrapping_add(rt::ptr_diff(cursor, last_line_break) as i32);
        *line = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
            Smi::FromInt(line_number),
            Self::isolate(this),
        ));
        *column = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
            Smi::FromInt(column_number),
            Self::isolate(this),
        ));
    }
}

impl JsonParser_u8 {
    pub unsafe fn ReportUnexpectedToken(this: *mut Self, token: JsonToken, mut errorMessage: optional_MessageTemplate) {
        // Some exception (for example stack overflow) was already thrown.
        if Isolate::has_exception((*this).isolate_) {
            return;
        }
        // Parse failed. Current character is the unexpected token.
        let factory = Self::factory(this);
        let offset: i32 = if IsSlicedString_Tagged_HeapObject((*this).original_source_.op_deref().base) {
            SlicedString::offset(
                Cast_SlicedString_String__Tagged((*this).original_source_.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )
        } else {
            0
        };
        let pos = Self::position(this).wrapping_sub(offset as u32) as i32;
        let mut arg = DirectHandle_Object::new();
        let mut arg2 = DirectHandle_Object::new();
        let mut arg3 = DirectHandle_Object::new();
        let message: MessageTemplate = if errorMessage.to_bool() {
            *optional_MessageTemplate::value(&raw mut errorMessage)
        } else {
            Self::LookUpErrorMessageForJsonToken(this, token, &raw mut arg, &raw mut arg2, pos)
        };
        if arg.is_null() && message != message_template::kJsonParseUnexpectedEOS {
            arg = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(pos),
                Self::isolate(this),
            ));
            Self::CalculateFileLocation(this, &raw mut arg2, &raw mut arg3);
        }
        let script = FactoryBase_Factory::NewScript(
            factory as *mut FactoryBase_Factory,
            DirectHandle_Union_String__Undefined::new_String_((*this).original_source_),
            script_event_type::kCreate,
        );
        if __optional_storage_base_ScriptDetails::has_value(&raw const (*this).script_details_.base.base.base.base.base)
        {
            let details: *const ScriptDetails = optional_ScriptDetails::value(&raw mut (*this).script_details_);
            Script::set_origin_options(script.op_arrow().op_arrow(), (*details).origin_options);
            let mut no_gc = DisallowGarbageCollection::new();
            SetScriptFieldsFromDetails((*this).isolate_, script.op_deref(), details, &raw mut no_gc);
        } else {
            let mut it = rt::room!(DebuggableStackFrameIterator);
            DebuggableStackFrameIterator::ctor(&raw mut it, (*this).isolate_);
            if !DebuggableStackFrameIterator::done(&raw const it)
                && DebuggableStackFrameIterator::is_javascript(&raw const it)
            {
                rt::large!(summary, FrameSummary);
                DebuggableStackFrameIterator::GetTopValidFrame(summary, &raw const it);
                let _summary = rt::guard(summary);
                Script::set_eval_from_shared(
                    script.op_arrow().op_arrow(),
                    JSFunction::shared(
                        FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                            .op_arrow()
                            .op_arrow(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                if IsScript(FrameSummary::script(summary).op_deref()) {
                    Script::set_origin_options(
                        script.op_arrow().op_arrow(),
                        Script::origin_options(
                            Cast_Script_Object_Tagged(
                                FrameSummary::script(summary).op_deref(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                    );
                }
            }
        }
        // We should sent compile error event because we compile JSON object in
        // separated source file.
        Debug::OnCompileError(Isolate::debug(Self::isolate(this)), DirectHandle_Script::new_Script(script));
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(&raw mut location, script, pos, pos.wrapping_add(1));
        let mut args: [DirectHandle_Object; 3] = [arg, arg2, arg3];
        let mut num_args: usize = 0;
        while num_args < size_of::<[i8; 3]>() && !(*(&raw mut args as *mut DirectHandle_Object).add(num_args)).is_null()
        {
            num_args = num_args.wrapping_add(1);
        }
        Isolate::ThrowAt(
            Self::isolate(this),
            DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_Vector_const_DirectHandle_Object(
                factory,
                message,
                VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
                    &raw mut args as *mut DirectHandle_Object,
                    num_args,
                )
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )),
            &raw mut location,
        );
        // Move the cursor to the end so we won't be able to proceed parsing.
        (*this).cursor_ = (*this).end_;
    }
}

impl JsonParser_u16 {
    pub unsafe fn ReportUnexpectedToken(this: *mut Self, token: JsonToken, mut errorMessage: optional_MessageTemplate) {
        // Some exception (for example stack overflow) was already thrown.
        if Isolate::has_exception((*this).isolate_) {
            return;
        }
        // Parse failed. Current character is the unexpected token.
        let factory = Self::factory(this);
        let offset: i32 = if IsSlicedString_Tagged_HeapObject((*this).original_source_.op_deref().base) {
            SlicedString::offset(
                Cast_SlicedString_String__Tagged((*this).original_source_.op_deref(), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )
        } else {
            0
        };
        let pos = Self::position(this).wrapping_sub(offset as u32) as i32;
        let mut arg = DirectHandle_Object::new();
        let mut arg2 = DirectHandle_Object::new();
        let mut arg3 = DirectHandle_Object::new();
        let message: MessageTemplate = if errorMessage.to_bool() {
            *optional_MessageTemplate::value(&raw mut errorMessage)
        } else {
            Self::LookUpErrorMessageForJsonToken(this, token, &raw mut arg, &raw mut arg2, pos)
        };
        if arg.is_null() && message != message_template::kJsonParseUnexpectedEOS {
            arg = DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(pos),
                Self::isolate(this),
            ));
            Self::CalculateFileLocation(this, &raw mut arg2, &raw mut arg3);
        }
        let script = FactoryBase_Factory::NewScript(
            factory as *mut FactoryBase_Factory,
            DirectHandle_Union_String__Undefined::new_String_((*this).original_source_),
            script_event_type::kCreate,
        );
        if __optional_storage_base_ScriptDetails::has_value(&raw const (*this).script_details_.base.base.base.base.base)
        {
            let details: *const ScriptDetails = optional_ScriptDetails::value(&raw mut (*this).script_details_);
            Script::set_origin_options(script.op_arrow().op_arrow(), (*details).origin_options);
            let mut no_gc = DisallowGarbageCollection::new();
            SetScriptFieldsFromDetails((*this).isolate_, script.op_deref(), details, &raw mut no_gc);
        } else {
            let mut it = rt::room!(DebuggableStackFrameIterator);
            DebuggableStackFrameIterator::ctor(&raw mut it, (*this).isolate_);
            if !DebuggableStackFrameIterator::done(&raw const it)
                && DebuggableStackFrameIterator::is_javascript(&raw const it)
            {
                rt::large!(summary, FrameSummary);
                DebuggableStackFrameIterator::GetTopValidFrame(summary, &raw const it);
                let _summary = rt::guard(summary);
                Script::set_eval_from_shared(
                    script.op_arrow().op_arrow(),
                    JSFunction::shared(
                        FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                            .op_arrow()
                            .op_arrow(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                if IsScript(FrameSummary::script(summary).op_deref()) {
                    Script::set_origin_options(
                        script.op_arrow().op_arrow(),
                        Script::origin_options(
                            Cast_Script_Object_Tagged(
                                FrameSummary::script(summary).op_deref(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                    );
                }
            }
        }
        // We should sent compile error event because we compile JSON object in
        // separated source file.
        Debug::OnCompileError(Isolate::debug(Self::isolate(this)), DirectHandle_Script::new_Script(script));
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(&raw mut location, script, pos, pos.wrapping_add(1));
        let mut args: [DirectHandle_Object; 3] = [arg, arg2, arg3];
        let mut num_args: usize = 0;
        while num_args < size_of::<[i8; 3]>() && !(*(&raw mut args as *mut DirectHandle_Object).add(num_args)).is_null()
        {
            num_args = num_args.wrapping_add(1);
        }
        Isolate::ThrowAt(
            Self::isolate(this),
            DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_Vector_const_DirectHandle_Object(
                factory,
                message,
                VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
                    &raw mut args as *mut DirectHandle_Object,
                    num_args,
                )
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )),
            &raw mut location,
        );
        // Move the cursor to the end so we won't be able to proceed parsing.
        (*this).cursor_ = (*this).end_;
    }
}

impl JsonParser_u8 {
    pub unsafe fn ReportUnexpectedCharacter(this: *mut Self, c: u32) {
        let mut token: JsonToken = json_token::ILLEGAL;
        if c == Self::kEndOfString {
            token = json_token::EOS;
        } else if c <= Latin1::kMaxChar as u32 {
            token = *(one_char_json_tokens.p() as *const JsonToken).offset(c as isize);
        }
        Self::ReportUnexpectedToken(this, token, optional_MessageTemplate::new_nullopt_t(nullopt));
    }
}

impl JsonParser_u16 {
    pub unsafe fn ReportUnexpectedCharacter(this: *mut Self, c: u32) {
        let mut token: JsonToken = json_token::ILLEGAL;
        if c == Self::kEndOfString {
            token = json_token::EOS;
        } else if c <= Latin1::kMaxChar as u32 {
            token = *(one_char_json_tokens.p() as *const JsonToken).offset(c as isize);
        }
        Self::ReportUnexpectedToken(this, token, optional_MessageTemplate::new_nullopt_t(nullopt));
    }
}

impl JsonParser_u8 {
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).chars_may_relocate_ {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::RemoveGCEpilogueCallback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::UpdatePointersCallback),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        SmallVector_i32_64::dtor(&raw mut (*this).smi_elements_);
        SmallVector_f64_64::dtor(&raw mut (*this).double_elements_);
        SmallVector_JsonProperty_32::dtor(&raw mut (*this).property_stack_);
        SmallVector_Handle_Object_128::dtor(&raw mut (*this).element_stack_);
    }
}

impl JsonParser_u16 {
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).chars_may_relocate_ {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::RemoveGCEpilogueCallback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::UpdatePointersCallback),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        SmallVector_i32_64::dtor(&raw mut (*this).smi_elements_);
        SmallVector_f64_64::dtor(&raw mut (*this).double_elements_);
        SmallVector_JsonProperty_32::dtor(&raw mut (*this).property_stack_);
        SmallVector_Handle_Object_128::dtor(&raw mut (*this).element_stack_);
    }
}

impl JsonParser_u8 {
    pub unsafe fn ParseJson(this: *mut Self, should_track_json_source: bool) -> MaybeHandle_Object {
        let mut result = Handle_Object::new();
        if should_track_json_source {
            if !Self::ParseJsonValue_1(this).To_Object(&raw mut result) {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        } else if !Self::ParseJsonValueRecursive(this, Handle_Map::new()).To_Object(&raw mut result) {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !Self::ExpectNext_13(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(
                message_template::kJsonParseUnexpectedNonWhiteSpaceCharacter,
            ),
        ) {
            return MaybeHandle_Object::new();
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle_Object::new();
        }
        MaybeHandle_Object::new_Object(result)
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseJson(this: *mut Self, should_track_json_source: bool) -> MaybeHandle_Object {
        let mut result = Handle_Object::new();
        if should_track_json_source {
            if !Self::ParseJsonValue_1(this).To_Object(&raw mut result) {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        } else if !Self::ParseJsonValueRecursive(this, Handle_Map::new()).To_Object(&raw mut result) {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !Self::ExpectNext_13(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(
                message_template::kJsonParseUnexpectedNonWhiteSpaceCharacter,
            ),
        ) {
            return MaybeHandle_Object::new();
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle_Object::new();
        }
        MaybeHandle_Object::new_Object(result)
    }
}

pub unsafe fn GetTokenForCharacter_u8(c: u8) -> JsonToken {
    if c as i32 <= Latin1::kMaxChar as i32 {
        *(one_char_json_tokens.p() as *const JsonToken).offset(c as isize)
    } else {
        json_token::ILLEGAL
    }
}

pub unsafe fn GetTokenForCharacter_u16(c: u16) -> JsonToken {
    if c <= Latin1::kMaxChar {
        *(one_char_json_tokens.p() as *const JsonToken).offset(c as isize)
    } else {
        json_token::ILLEGAL
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn peek(this: *const Self) -> JsonToken { (*this).next_ }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn peek(this: *const Self) -> JsonToken { (*this).next_ }
}

impl JsonParser_u8 {
    pub unsafe fn GetNextNonWhitespaceToken(this: *mut Self) {
        let mut local_next: JsonToken = json_token::EOS;
        (*this).cursor_ = __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_4b518(
            (*this).cursor_,
            (*this).end_,
            JsonParser_u8_GetNextNonWhitespaceToken_Lambda { local_next: &raw mut local_next },
        );
        (*this).next_ = local_next;
    }
}

impl JsonParser_u16 {
    pub unsafe fn GetNextNonWhitespaceToken(this: *mut Self) {
        let mut local_next: JsonToken = json_token::EOS;
        (*this).cursor_ = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_c02b5(
            (*this).cursor_,
            (*this).end_,
            JsonParser_u16_GetNextNonWhitespaceToken_Lambda { local_next: &raw mut local_next },
        );
        (*this).next_ = local_next;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16_GetNextNonWhitespaceToken_Lambda {
    pub local_next: *mut JsonToken,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8_GetNextNonWhitespaceToken_Lambda {
    pub local_next: *mut JsonToken,
}

impl JsonParser_u8_GetNextNonWhitespaceToken_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool {
        let current = GetTokenForCharacter_u8(c);
        let result: bool = current != json_token::WHITESPACE;
        if result {
            *(*this).local_next = current;
        }
        result
    }
}

impl JsonParser_u16_GetNextNonWhitespaceToken_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u16) -> bool {
        let current = GetTokenForCharacter_u16(c);
        let result: bool = current != json_token::WHITESPACE;
        if result {
            *(*this).local_next = current;
        }
        result
    }
}

impl JsonParser_u8 {
    pub unsafe fn ScanUnicodeCharacter(this: *mut Self) -> u32 {
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let digit = HexValue(Self::NextCharacter(this));
            if digit < 0 {
                return Self::kInvalidUnicodeCharacter;
            }
            value = value.wrapping_mul(16).wrapping_add(digit as u32);
        }
        value
    }
}

impl JsonParser_u16 {
    pub unsafe fn ScanUnicodeCharacter(this: *mut Self) -> u32 {
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let digit = HexValue(Self::NextCharacter(this));
            if digit < 0 {
                return Self::kInvalidUnicodeCharacter;
            }
            value = value.wrapping_mul(16).wrapping_add(digit as u32);
        }
        value
    }
}

impl JsonParser_u8 {
    // Parse any JSON value.
    pub unsafe fn ScanJsonPropertyKey(this: *mut Self, cont: *mut JsonParser_u8_JsonContinuation) -> JsonString {
        let start = (*this).cursor_;
        let mut first = Self::CurrentCharacter(this);
        if first == 92 && Self::NextCharacter(this) == b'u' as u32 {
            first = Self::ScanUnicodeCharacter(this);
        }
        if IsDecimalDigit(first) {
            if first == b'0' as u32 {
                if Self::NextCharacter(this) == b'"' as u32 {
                    Self::advance(this);
                    // Record element information.
                    (*cont).elements = (*cont).elements.wrapping_add(1);
                    return JsonString::new_u32(0);
                }
            } else {
                let mut index: u32 = first.wrapping_sub(b'0' as u32);
                loop {
                    (*this).cursor_ = __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_9561e(
                        (*this).cursor_.add(1),
                        (*this).end_,
                        JsonParser_u8_ScanJsonPropertyKey_Lambda { index: &raw mut index },
                    );
                    if Self::CurrentCharacter(this) == b'"' as u32 {
                        Self::advance(this);
                        // Record element information.
                        (*cont).elements = (*cont).elements.wrapping_add(1);
                        (*cont).max_index = (*cont).max_index.max(index);
                        return JsonString::new_u32(index);
                    }
                    if Self::CurrentCharacter(this) == 92 && Self::NextCharacter(this) == b'u' as u32 {
                        let c = Self::ScanUnicodeCharacter(this);
                        if IsDecimalDigit(c) && TryAddArrayIndexChar_u32(&raw mut index, c) {
                            continue;
                        }
                    }
                    break;
                }
            }
        }
        // Reset cursor_ to start if the key is not an index.
        (*this).cursor_ = start;
        Self::ScanJsonString(this, true)
    }
}

impl JsonParser_u16 {
    pub unsafe fn ScanJsonPropertyKey(this: *mut Self, cont: *mut JsonParser_u16_JsonContinuation) -> JsonString {
        let start = (*this).cursor_;
        let mut first = Self::CurrentCharacter(this);
        if first == 92 && Self::NextCharacter(this) == b'u' as u32 {
            first = Self::ScanUnicodeCharacter(this);
        }
        if IsDecimalDigit(first) {
            if first == b'0' as u32 {
                if Self::NextCharacter(this) == b'"' as u32 {
                    Self::advance(this);
                    // Record element information.
                    (*cont).elements = (*cont).elements.wrapping_add(1);
                    return JsonString::new_u32(0);
                }
            } else {
                let mut index: u32 = first.wrapping_sub(b'0' as u32);
                loop {
                    (*this).cursor_ = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_a4ca1(
                        (*this).cursor_.add(1),
                        (*this).end_,
                        JsonParser_u16_ScanJsonPropertyKey_Lambda { index: &raw mut index },
                    );
                    if Self::CurrentCharacter(this) == b'"' as u32 {
                        Self::advance(this);
                        // Record element information.
                        (*cont).elements = (*cont).elements.wrapping_add(1);
                        (*cont).max_index = (*cont).max_index.max(index);
                        return JsonString::new_u32(index);
                    }
                    if Self::CurrentCharacter(this) == 92 && Self::NextCharacter(this) == b'u' as u32 {
                        let c = Self::ScanUnicodeCharacter(this);
                        if IsDecimalDigit(c) && TryAddArrayIndexChar_u32(&raw mut index, c) {
                            continue;
                        }
                    }
                    break;
                }
            }
        }
        // Reset cursor_ to start if the key is not an index.
        (*this).cursor_ = start;
        Self::ScanJsonString(this, true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8_ScanJsonPropertyKey_Lambda {
    pub index: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16_ScanJsonPropertyKey_Lambda {
    pub index: *mut u32,
}

impl JsonParser_u8_ScanJsonPropertyKey_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool {
        !IsDecimalDigit(c as u32) || !TryAddArrayIndexChar_u8((*this).index, c)
    }
}

impl JsonParser_u16_ScanJsonPropertyKey_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u16) -> bool {
        !IsDecimalDigit(c as u32) || !TryAddArrayIndexChar_u16((*this).index, c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyValueIterator {
    // We need to store both the current iterator and the iterator end, since we
    // don't want to iterate past the end on operator++ if the last property is an
    // index property.
    pub it_: *const JsonProperty,
    pub end_: *const JsonProperty,
}

impl NamedPropertyValueIterator {
    #[inline]
    pub unsafe fn new(it: *const JsonProperty, end: *const JsonProperty) -> Self { Self { it_: it, end_: end } }

    #[inline]
    pub unsafe fn GetNext(this: *mut Self) -> Tagged_Object {
        let value: Tagged_Object = (*(*this).it_).value.op_deref();
        loop {
            (*this).it_ = (*this).it_.add(1);
            if !((*this).it_ != (*this).end_ && (*(*this).it_).string.is_index()) {
                break;
            }
        }
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8_NamedPropertyIterator {
    pub parser_: *mut JsonParser_u8,
    pub start_: *const JsonProperty,
    pub it_: *const JsonProperty,
    pub end_: *const JsonProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16_NamedPropertyIterator {
    pub parser_: *mut JsonParser_u16,
    pub start_: *const JsonProperty,
    pub it_: *const JsonProperty,
    pub end_: *const JsonProperty,
}

impl JsonParser_u8_NamedPropertyIterator {
    pub const kSupportsRawKeys: bool = true;
}

impl JsonParser_u16_NamedPropertyIterator {
    pub const kSupportsRawKeys: bool = true;
}

impl JsonParser_u8_NamedPropertyIterator {
    pub const kMayHaveDuplicateKeys: bool = true;
}

impl JsonParser_u16_NamedPropertyIterator {
    pub const kMayHaveDuplicateKeys: bool = true;
}

impl JsonParser_u8_NamedPropertyIterator {
    #[inline]
    pub unsafe fn new(parser: *mut JsonParser_u8, it: *const JsonProperty, end: *const JsonProperty) -> Self {
        let mut this = Self { parser_: parser, start_: std::ptr::null::<JsonProperty>(), it_: it, end_: end };
        while this.it_ != this.end_ && (*this.it_).string.is_index() {
            this.it_ = this.it_.add(1);
        }
        this.start_ = this.it_;
        this
    }
}

impl JsonParser_u16_NamedPropertyIterator {
    #[inline]
    pub unsafe fn new(parser: *mut JsonParser_u16, it: *const JsonProperty, end: *const JsonProperty) -> Self {
        let mut this = Self { parser_: parser, start_: std::ptr::null::<JsonProperty>(), it_: it, end_: end };
        while this.it_ != this.end_ && (*this.it_).string.is_index() {
            this.it_ = this.it_.add(1);
        }
        this.start_ = this.it_;
        this
    }
}

impl JsonParser_u8_NamedPropertyIterator {
    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        loop {
            (*this).it_ = (*this).it_.add(1);
            if !((*this).it_ != (*this).end_ && (*(*this).it_).string.is_index()) {
                break;
            }
        }
    }
}

impl JsonParser_u16_NamedPropertyIterator {
    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        loop {
            (*this).it_ = (*this).it_.add(1);
            if !((*this).it_ != (*this).end_ && (*(*this).it_).string.is_index()) {
                break;
            }
        }
    }
}

impl JsonParser_u8_NamedPropertyIterator {
    #[inline]
    pub unsafe fn Done(this: *const Self) -> bool { (*this).it_ == (*this).end_ }
}

impl JsonParser_u16_NamedPropertyIterator {
    #[inline]
    pub unsafe fn Done(this: *const Self) -> bool { (*this).it_ == (*this).end_ }
}

impl JsonParser_u8_NamedPropertyIterator {
    #[inline]
    pub unsafe fn GetKeyChars(this: *mut Self) -> Vector_const_u8 {
        JsonParser_u8::GetKeyChars((*this).parser_, (*(*this).it_).string)
    }
}

impl JsonParser_u16_NamedPropertyIterator {
    #[inline]
    pub unsafe fn GetKeyChars(this: *mut Self) -> Vector_const_u16 {
        JsonParser_u16::GetKeyChars((*this).parser_, (*(*this).it_).string)
    }
}

impl JsonParser_u8_NamedPropertyIterator {
    #[inline]
    pub unsafe fn GetKey(this: *mut Self, expected_key_hint: Handle_String_) -> Handle_InternalizedString {
        Cast_6014(
            JsonParser_u8::MakeString((*this).parser_, &raw const (*(*this).it_).string, expected_key_hint),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl JsonParser_u16_NamedPropertyIterator {
    #[inline]
    pub unsafe fn GetKey(this: *mut Self, expected_key_hint: Handle_String_) -> Handle_InternalizedString {
        Cast_6014(
            JsonParser_u16::MakeString((*this).parser_, &raw const (*(*this).it_).string, expected_key_hint),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl JsonParser_u8_NamedPropertyIterator {
    #[inline]
    pub unsafe fn GetValue(this: *mut Self, will_revisit_value: bool) -> Handle_Object {
        // Revisiting values is free, so we don't need to cache the value anywhere.
        (*(*this).it_).value
    }
}

impl JsonParser_u16_NamedPropertyIterator {
    #[inline]
    pub unsafe fn GetValue(this: *mut Self, will_revisit_value: bool) -> Handle_Object {
        // Revisiting values is free, so we don't need to cache the value anywhere.
        (*(*this).it_).value
    }
}

impl JsonParser_u8_NamedPropertyIterator {
    #[inline]
    pub unsafe fn RevisitValues(this: *mut Self) -> NamedPropertyValueIterator {
        NamedPropertyValueIterator::new((*this).start_, (*this).end_)
    }
}

impl JsonParser_u16_NamedPropertyIterator {
    #[inline]
    pub unsafe fn RevisitValues(this: *mut Self) -> NamedPropertyValueIterator {
        NamedPropertyValueIterator::new((*this).start_, (*this).end_)
    }
}

impl JsonParser_u8 {
    pub unsafe fn BuildJsonObject_0(
        this: *mut Self,
        cont: *const JsonParser_u8_JsonContinuation,
        mut feedback: DirectHandle_Map,
    ) -> Handle_JSObject {
        let mut feedback_was_deprecated: bool = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().op_arrow().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_u8_JsonContinuation::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = (length as u32).wrapping_sub((*cont).elements) as i32;
        // Fast path for homogeneous object arrays:
        // If ParseJsonObjectProperties<FastIterableState::kJsonFast> matched all
        // property keys against the feedback map in exact sequence without any
        // trailing properties (fast_keys_matched == true) and the object contains no
        // indexed array elements (cont.elements == 0), we can bypass
        // JSDataObjectBuilder entirely.
        //
        // Note:
        // 1. If the original feedback map was deprecated, we must skip the fast path
        //    because fast_keys_matched was verified against the old map and the
        //    updated map may have a different descriptor layout or be a dictionary
        //    map.
        // 2. IsFastElementsKind(feedback->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if (*cont).fast_keys_matched
            && (*cont).elements == 0
            && !feedback.is_null()
            && !feedback_was_deprecated
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().op_arrow().op_arrow()))
        {
            let mut fast_path_valid: bool = true;
            let descriptors = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(feedback.op_arrow().op_arrow().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details =
                    DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index);
                let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .op_deref();
                let rep: Representation = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index),
                        value,
                    )
                {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsDouble() {
                    if IsSmi_Tagged_Object(value) {
                        extra_heap_numbers_needed = extra_heap_numbers_needed.wrapping_add(1);
                    }
                }
            }
            if fast_path_valid {
                // Create a folded mutable HeapNumber allocation area before allocating
                // the object -- this ensures that there is no allocation between the
                // object allocation and its initial fields being initialized, where the
                // verifier would see invalid double field state.
                let mut hn_allocation =
                    FoldedMutableHeapNumberAllocation::new((*this).isolate_, extra_heap_numbers_needed);
                let object = Factory::NewJSObjectFromMap(
                    Self::factory(this),
                    feedback,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = DisallowGarbageCollection::new();
                let raw_object: Tagged_JSObject = object.op_deref();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    Tagged_FixedArrayBase::new_ReadOnly_FixedArray(roots.empty_fixed_array()),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .op_deref();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().op_arrow().op_arrow(),
                        InternalIndex::new(i as usize),
                    );
                    if details.representation().IsDouble() {
                        if IsSmi_Tagged_Object(value) {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Smi::ToInt(value) as f64),
                                )
                                .base
                                .base,
                            );
                        }
                    }
                    let index = FieldIndex::ForInObjectOffset(current_property_offset, FieldIndex::kTagged);
                    JSObject::RawFastInobjectPropertyAtPut(raw_object.op_arrow(), index, value, SKIP_WRITE_BARRIER);
                    current_property_offset = current_property_offset.wrapping_add(kTaggedSize);
                }
                return object;
            }
        }
        let mut elements = Handle_FixedArrayBase::new();
        let mut elements_kind: ElementsKind = HOLEY_ELEMENTS;
        // First store the elements.
        if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable_NumberDictionary_b611::New_Isolate(
                    (*this).isolate_,
                    (*cont).elements,
                    allocation_type::kYoung,
                    USE_DEFAULT_MINIMUM_CAPACITY,
                );
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle_NumberDictionary::new_NumberDictionary(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    &raw mut (*elms.op_arrow().op_arrow()).base.base.base,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.op_arrow().op_arrow(),
                    (*cont).max_index,
                    DirectHandle_JSObject::new_JSObject(Handle_JSObject::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                elements = Handle_FixedArrayBase::new_NumberDictionary(elms);
            } else {
                let elms = FactoryBase_Factory::NewFixedArrayWithHoles(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements: Tagged_FixedArray = elms.op_deref();
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::set(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.op_deref(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                elements = Handle_FixedArrayBase::new_FixedArray(elms);
            }
        } else {
            elements = Handle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase_Factory,
            ));
        }
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        let mut js_data_object_builder = rt::room!(JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            &raw mut js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kHeapNumbersGuaranteedUniquelyOwned,
        );
        let mut it = JsonParser_u8_NamedPropertyIterator::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_eae32(&raw mut js_data_object_builder, &raw mut it, MaybeDirectHandle_FixedArrayBase::new_FixedArrayBase(elements))
    }

    pub unsafe fn BuildJsonObject_1(
        this: *mut Self,
        cont: *const JsonParser_u8_JsonContinuation,
        mut feedback: DirectHandle_Map,
    ) -> Handle_JSObject {
        let mut feedback_was_deprecated: bool = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().op_arrow().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_u8_JsonContinuation::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = (length as u32).wrapping_sub((*cont).elements) as i32;
        // Fast path for homogeneous object arrays:
        // If ParseJsonObjectProperties<FastIterableState::kJsonFast> matched all
        // property keys against the feedback map in exact sequence without any
        // trailing properties (fast_keys_matched == true) and the object contains no
        // indexed array elements (cont.elements == 0), we can bypass
        // JSDataObjectBuilder entirely.
        //
        // Note:
        // 1. If the original feedback map was deprecated, we must skip the fast path
        //    because fast_keys_matched was verified against the old map and the
        //    updated map may have a different descriptor layout or be a dictionary
        //    map.
        // 2. IsFastElementsKind(feedback->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if (*cont).fast_keys_matched
            && (*cont).elements == 0
            && !feedback.is_null()
            && !feedback_was_deprecated
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().op_arrow().op_arrow()))
        {
            let mut fast_path_valid: bool = true;
            let descriptors = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(feedback.op_arrow().op_arrow().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details =
                    DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index);
                let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .op_deref();
                let rep: Representation = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index),
                        value,
                    )
                {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsDouble() {
                    extra_heap_numbers_needed = extra_heap_numbers_needed.wrapping_add(1);
                }
            }
            if fast_path_valid {
                // Create a folded mutable HeapNumber allocation area before allocating
                // the object -- this ensures that there is no allocation between the
                // object allocation and its initial fields being initialized, where the
                // verifier would see invalid double field state.
                let mut hn_allocation =
                    FoldedMutableHeapNumberAllocation::new((*this).isolate_, extra_heap_numbers_needed);
                let object = Factory::NewJSObjectFromMap(
                    Self::factory(this),
                    feedback,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = DisallowGarbageCollection::new();
                let raw_object: Tagged_JSObject = object.op_deref();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    Tagged_FixedArrayBase::new_ReadOnly_FixedArray(roots.empty_fixed_array()),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .op_deref();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().op_arrow().op_arrow(),
                        InternalIndex::new(i as usize),
                    );
                    if details.representation().IsDouble() {
                        if IsSmi_Tagged_Object(value) {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Smi::ToInt(value) as f64),
                                )
                                .base
                                .base,
                            );
                        } else {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Object::NumberValue_Tagged_Object(value)),
                                )
                                .base
                                .base,
                            );
                        }
                    }
                    let index = FieldIndex::ForInObjectOffset(current_property_offset, FieldIndex::kTagged);
                    JSObject::RawFastInobjectPropertyAtPut(raw_object.op_arrow(), index, value, SKIP_WRITE_BARRIER);
                    current_property_offset = current_property_offset.wrapping_add(kTaggedSize);
                }
                return object;
            }
        }
        let mut elements = Handle_FixedArrayBase::new();
        let mut elements_kind: ElementsKind = HOLEY_ELEMENTS;
        // First store the elements.
        if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable_NumberDictionary_b611::New_Isolate(
                    (*this).isolate_,
                    (*cont).elements,
                    allocation_type::kYoung,
                    USE_DEFAULT_MINIMUM_CAPACITY,
                );
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle_NumberDictionary::new_NumberDictionary(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    &raw mut (*elms.op_arrow().op_arrow()).base.base.base,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.op_arrow().op_arrow(),
                    (*cont).max_index,
                    DirectHandle_JSObject::new_JSObject(Handle_JSObject::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                elements = Handle_FixedArrayBase::new_NumberDictionary(elms);
            } else {
                let elms = FactoryBase_Factory::NewFixedArrayWithHoles(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements: Tagged_FixedArray = elms.op_deref();
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::set(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.op_deref(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                elements = Handle_FixedArrayBase::new_FixedArray(elms);
            }
        } else {
            elements = Handle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase_Factory,
            ));
        }
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        let mut js_data_object_builder = rt::room!(JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            &raw mut js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kNormalHeapNumbers,
        );
        let mut it = JsonParser_u8_NamedPropertyIterator::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_eae32(&raw mut js_data_object_builder, &raw mut it, MaybeDirectHandle_FixedArrayBase::new_FixedArrayBase(elements))
    }
}

impl JsonParser_u16 {
    pub unsafe fn BuildJsonObject_0(
        this: *mut Self,
        cont: *const JsonParser_u16_JsonContinuation,
        mut feedback: DirectHandle_Map,
    ) -> Handle_JSObject {
        let mut feedback_was_deprecated: bool = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().op_arrow().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_u16_JsonContinuation::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = (length as u32).wrapping_sub((*cont).elements) as i32;
        // Fast path for homogeneous object arrays:
        // If ParseJsonObjectProperties<FastIterableState::kJsonFast> matched all
        // property keys against the feedback map in exact sequence without any
        // trailing properties (fast_keys_matched == true) and the object contains no
        // indexed array elements (cont.elements == 0), we can bypass
        // JSDataObjectBuilder entirely.
        //
        // Note:
        // 1. If the original feedback map was deprecated, we must skip the fast path
        //    because fast_keys_matched was verified against the old map and the
        //    updated map may have a different descriptor layout or be a dictionary
        //    map.
        // 2. IsFastElementsKind(feedback->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if (*cont).fast_keys_matched
            && (*cont).elements == 0
            && !feedback.is_null()
            && !feedback_was_deprecated
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().op_arrow().op_arrow()))
        {
            let mut fast_path_valid: bool = true;
            let descriptors = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(feedback.op_arrow().op_arrow().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details =
                    DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index);
                let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .op_deref();
                let rep: Representation = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index),
                        value,
                    )
                {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsDouble() {
                    if IsSmi_Tagged_Object(value) {
                        extra_heap_numbers_needed = extra_heap_numbers_needed.wrapping_add(1);
                    }
                }
            }
            if fast_path_valid {
                // Create a folded mutable HeapNumber allocation area before allocating
                // the object -- this ensures that there is no allocation between the
                // object allocation and its initial fields being initialized, where the
                // verifier would see invalid double field state.
                let mut hn_allocation =
                    FoldedMutableHeapNumberAllocation::new((*this).isolate_, extra_heap_numbers_needed);
                let object = Factory::NewJSObjectFromMap(
                    Self::factory(this),
                    feedback,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = DisallowGarbageCollection::new();
                let raw_object: Tagged_JSObject = object.op_deref();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    Tagged_FixedArrayBase::new_ReadOnly_FixedArray(roots.empty_fixed_array()),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .op_deref();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().op_arrow().op_arrow(),
                        InternalIndex::new(i as usize),
                    );
                    if details.representation().IsDouble() {
                        if IsSmi_Tagged_Object(value) {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Smi::ToInt(value) as f64),
                                )
                                .base
                                .base,
                            );
                        }
                    }
                    let index = FieldIndex::ForInObjectOffset(current_property_offset, FieldIndex::kTagged);
                    JSObject::RawFastInobjectPropertyAtPut(raw_object.op_arrow(), index, value, SKIP_WRITE_BARRIER);
                    current_property_offset = current_property_offset.wrapping_add(kTaggedSize);
                }
                return object;
            }
        }
        let mut elements = Handle_FixedArrayBase::new();
        let mut elements_kind: ElementsKind = HOLEY_ELEMENTS;
        // First store the elements.
        if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable_NumberDictionary_b611::New_Isolate(
                    (*this).isolate_,
                    (*cont).elements,
                    allocation_type::kYoung,
                    USE_DEFAULT_MINIMUM_CAPACITY,
                );
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle_NumberDictionary::new_NumberDictionary(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    &raw mut (*elms.op_arrow().op_arrow()).base.base.base,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.op_arrow().op_arrow(),
                    (*cont).max_index,
                    DirectHandle_JSObject::new_JSObject(Handle_JSObject::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                elements = Handle_FixedArrayBase::new_NumberDictionary(elms);
            } else {
                let elms = FactoryBase_Factory::NewFixedArrayWithHoles(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements: Tagged_FixedArray = elms.op_deref();
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::set(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.op_deref(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                elements = Handle_FixedArrayBase::new_FixedArray(elms);
            }
        } else {
            elements = Handle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase_Factory,
            ));
        }
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        let mut js_data_object_builder = rt::room!(JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            &raw mut js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kHeapNumbersGuaranteedUniquelyOwned,
        );
        let mut it = JsonParser_u16_NamedPropertyIterator::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_8d966(&raw mut js_data_object_builder, &raw mut it, MaybeDirectHandle_FixedArrayBase::new_FixedArrayBase(elements))
    }

    pub unsafe fn BuildJsonObject_1(
        this: *mut Self,
        cont: *const JsonParser_u16_JsonContinuation,
        mut feedback: DirectHandle_Map,
    ) -> Handle_JSObject {
        let mut feedback_was_deprecated: bool = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().op_arrow().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_u16_JsonContinuation::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = (length as u32).wrapping_sub((*cont).elements) as i32;
        // Fast path for homogeneous object arrays:
        // If ParseJsonObjectProperties<FastIterableState::kJsonFast> matched all
        // property keys against the feedback map in exact sequence without any
        // trailing properties (fast_keys_matched == true) and the object contains no
        // indexed array elements (cont.elements == 0), we can bypass
        // JSDataObjectBuilder entirely.
        //
        // Note:
        // 1. If the original feedback map was deprecated, we must skip the fast path
        //    because fast_keys_matched was verified against the old map and the
        //    updated map may have a different descriptor layout or be a dictionary
        //    map.
        // 2. IsFastElementsKind(feedback->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if (*cont).fast_keys_matched
            && (*cont).elements == 0
            && !feedback.is_null()
            && !feedback_was_deprecated
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().op_arrow().op_arrow()))
        {
            let mut fast_path_valid: bool = true;
            let descriptors = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(feedback.op_arrow().op_arrow().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details =
                    DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index);
                let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .op_deref();
                let rep: Representation = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(descriptors.op_arrow().op_arrow().op_arrow(), descriptor_index),
                        value,
                    )
                {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsDouble() {
                    extra_heap_numbers_needed = extra_heap_numbers_needed.wrapping_add(1);
                }
            }
            if fast_path_valid {
                // Create a folded mutable HeapNumber allocation area before allocating
                // the object -- this ensures that there is no allocation between the
                // object allocation and its initial fields being initialized, where the
                // verifier would see invalid double field state.
                let mut hn_allocation =
                    FoldedMutableHeapNumberAllocation::new((*this).isolate_, extra_heap_numbers_needed);
                let object = Factory::NewJSObjectFromMap(
                    Self::factory(this),
                    feedback,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = DisallowGarbageCollection::new();
                let raw_object: Tagged_JSObject = object.op_deref();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    Tagged_FixedArrayBase::new_ReadOnly_FixedArray(roots.empty_fixed_array()),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value: Tagged_Object = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .op_deref();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().op_arrow().op_arrow(),
                        InternalIndex::new(i as usize),
                    );
                    if details.representation().IsDouble() {
                        if IsSmi_Tagged_Object(value) {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Smi::ToInt(value) as f64),
                                )
                                .base
                                .base,
                            );
                        } else {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Object::NumberValue_Tagged_Object(value)),
                                )
                                .base
                                .base,
                            );
                        }
                    }
                    let index = FieldIndex::ForInObjectOffset(current_property_offset, FieldIndex::kTagged);
                    JSObject::RawFastInobjectPropertyAtPut(raw_object.op_arrow(), index, value, SKIP_WRITE_BARRIER);
                    current_property_offset = current_property_offset.wrapping_add(kTaggedSize);
                }
                return object;
            }
        }
        let mut elements = Handle_FixedArrayBase::new();
        let mut elements_kind: ElementsKind = HOLEY_ELEMENTS;
        // First store the elements.
        if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable_NumberDictionary_b611::New_Isolate(
                    (*this).isolate_,
                    (*cont).elements,
                    allocation_type::kYoung,
                    USE_DEFAULT_MINIMUM_CAPACITY,
                );
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle_NumberDictionary::new_NumberDictionary(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    &raw mut (*elms.op_arrow().op_arrow()).base.base.base,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.op_arrow().op_arrow(),
                    (*cont).max_index,
                    DirectHandle_JSObject::new_JSObject(Handle_JSObject::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                elements = Handle_FixedArrayBase::new_NumberDictionary(elms);
            } else {
                let elms = FactoryBase_Factory::NewFixedArrayWithHoles(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements: Tagged_FixedArray = elms.op_deref();
                for i in 0..length {
                    let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    );
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index: u32 = (*property).string.index();
                    let mut value = DirectHandle_Object::new_Object((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::set(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.op_deref(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                elements = Handle_FixedArrayBase::new_FixedArray(elms);
            }
        } else {
            elements = Handle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase_Factory,
            ));
        }
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        let mut js_data_object_builder = rt::room!(JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            &raw mut js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kNormalHeapNumbers,
        );
        let mut it = JsonParser_u16_NamedPropertyIterator::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_8d966(&raw mut js_data_object_builder, &raw mut it, MaybeDirectHandle_FixedArrayBase::new_FixedArrayBase(elements))
    }
}

impl JsonParser_u8 {
    pub unsafe fn BuildJsonArray(this: *mut Self, start: usize) -> Handle_Object {
        let length = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_).wrapping_sub(start) as u32;
        let mut kind: ElementsKind = PACKED_SMI_ELEMENTS;
        let mut i = start;
        while i < SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_) {
            let value: Tagged_Object =
                (*SmallVector_Handle_Object_128::op_index(&raw mut (*this).element_stack_, i)).op_deref();
            if IsHeapObject(value) {
                if IsHeapNumber_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )) {
                    kind = PACKED_DOUBLE_ELEMENTS;
                } else {
                    kind = PACKED_ELEMENTS;
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
        let mut inner_scope = HandleScope::new(Self::isolate(this));
        let _inner_scope = rt::guard(&raw mut inner_scope);
        let elements: Handle_FixedArrayBase = if kind == PACKED_DOUBLE_ELEMENTS {
            FixedDoubleArray::internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_144_42e44(
                Self::isolate(this),
                length,
                JsonParser_u8_BuildJsonArray_Lambda_1040 { this_: this, start },
                allocation_type::kYoung,
            )
        } else {
            Handle_FixedArrayBase::new_FixedArray(
                FixedArray::internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_Allocatio_580e8(
                    Self::isolate(this),
                    length,
                    JsonParser_u8_BuildJsonArray_Lambda_1043 { this_: this, start },
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            )
        };
        Handle_Object::new_JSArray(HandleScope::CloseAndEscape_JSArray_Handle(
            &raw mut inner_scope,
            Factory::NewJSArrayWithElements_u32(
                Self::factory(this),
                DirectHandle_FixedArrayBase::new_FixedArrayBase(elements),
                kind,
                length,
                allocation_type::kYoung,
            ),
        ))
    }
}

impl JsonParser_u16 {
    pub unsafe fn BuildJsonArray(this: *mut Self, start: usize) -> Handle_Object {
        let length = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_).wrapping_sub(start) as u32;
        let mut kind: ElementsKind = PACKED_SMI_ELEMENTS;
        let mut i = start;
        while i < SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_) {
            let value: Tagged_Object =
                (*SmallVector_Handle_Object_128::op_index(&raw mut (*this).element_stack_, i)).op_deref();
            if IsHeapObject(value) {
                if IsHeapNumber_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )) {
                    kind = PACKED_DOUBLE_ELEMENTS;
                } else {
                    kind = PACKED_ELEMENTS;
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
        let mut inner_scope = HandleScope::new(Self::isolate(this));
        let _inner_scope = rt::guard(&raw mut inner_scope);
        let elements: Handle_FixedArrayBase = if kind == PACKED_DOUBLE_ELEMENTS {
            FixedDoubleArray::internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_144_db868(
                Self::isolate(this),
                length,
                JsonParser_u16_BuildJsonArray_Lambda_1040 { this_: this, start },
                allocation_type::kYoung,
            )
        } else {
            Handle_FixedArrayBase::new_FixedArray(
                FixedArray::internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_Allocatio_bb9f8(
                    Self::isolate(this),
                    length,
                    JsonParser_u16_BuildJsonArray_Lambda_1043 { this_: this, start },
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            )
        };
        Handle_Object::new_JSArray(HandleScope::CloseAndEscape_JSArray_Handle(
            &raw mut inner_scope,
            Factory::NewJSArrayWithElements_u32(
                Self::factory(this),
                DirectHandle_FixedArrayBase::new_FixedArrayBase(elements),
                kind,
                length,
                allocation_type::kYoung,
            ),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16_BuildJsonArray_Lambda_1040 {
    pub this_: *mut JsonParser_u16,
    pub start: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8_BuildJsonArray_Lambda_1040 {
    pub this_: *mut JsonParser_u8,
    pub start: usize,
}

impl JsonParser_u8_BuildJsonArray_Lambda_1040 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> f64 {
        Object::NumberValue_Tagged_Object(
            (*SmallVector_Handle_Object_128::op_index(
                &raw mut (*(*this).this_).element_stack_,
                (*this).start.wrapping_add(i as usize),
            ))
            .op_deref(),
        )
    }
}

impl JsonParser_u16_BuildJsonArray_Lambda_1040 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> f64 {
        Object::NumberValue_Tagged_Object(
            (*SmallVector_Handle_Object_128::op_index(
                &raw mut (*(*this).this_).element_stack_,
                (*this).start.wrapping_add(i as usize),
            ))
            .op_deref(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16_BuildJsonArray_Lambda_1043 {
    pub this_: *mut JsonParser_u16,
    pub start: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8_BuildJsonArray_Lambda_1043 {
    pub this_: *mut JsonParser_u8,
    pub start: usize,
}

impl JsonParser_u8_BuildJsonArray_Lambda_1043 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> Tagged_Object {
        (*SmallVector_Handle_Object_128::op_index(
            &raw mut (*(*this).this_).element_stack_,
            (*this).start.wrapping_add(i as usize),
        ))
        .op_deref()
    }
}

impl JsonParser_u16_BuildJsonArray_Lambda_1043 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> Tagged_Object {
        (*SmallVector_Handle_Object_128::op_index(
            &raw mut (*(*this).this_).element_stack_,
            (*this).start.wrapping_add(i as usize),
        ))
        .op_deref()
    }
}

impl JsonParser_u8 {
    // Parse rawJSON value.
    pub unsafe fn ParseRawJson(this: *mut Self) -> bool {
        if Self::is_at_end(this) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError(Isolate::factory((*this).isolate_), message_template::kInvalidRawJsonValue)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        (*this).next_ = GetTokenForCharacter_u8(*(*this).cursor_);
        match Self::peek(this) {
            json_token::STRING => {
                Self::Consume(this, json_token::STRING);
                Self::ScanJsonString(this, false);
            }
            json_token::NUMBER => {
                Self::ParseJsonNumber(this);
            }
            json_token::TRUE_LITERAL => {
                Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
            }
            json_token::FALSE_LITERAL => {
                Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
            }
            json_token::NULL_LITERAL => {
                Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
            }
            _ => {
                Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                return false;
            }
        }
        if Isolate::has_exception((*this).isolate_) {
            return false;
        }
        if (*this).cursor_ != (*this).end_ {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError(Isolate::factory((*this).isolate_), message_template::kInvalidRawJsonValue)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        true
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseRawJson(this: *mut Self) -> bool {
        if Self::is_at_end(this) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError(Isolate::factory((*this).isolate_), message_template::kInvalidRawJsonValue)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        (*this).next_ = GetTokenForCharacter_u16(*(*this).cursor_);
        match Self::peek(this) {
            json_token::STRING => {
                Self::Consume(this, json_token::STRING);
                Self::ScanJsonString(this, false);
            }
            json_token::NUMBER => {
                Self::ParseJsonNumber(this);
            }
            json_token::TRUE_LITERAL => {
                Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
            }
            json_token::FALSE_LITERAL => {
                Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
            }
            json_token::NULL_LITERAL => {
                Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
            }
            _ => {
                Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                return false;
            }
        }
        if Isolate::has_exception((*this).isolate_) {
            return false;
        }
        if (*this).cursor_ != (*this).end_ {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError(Isolate::factory((*this).isolate_), message_template::kInvalidRawJsonValue)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        true
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseJsonValueRecursive(this: *mut Self, feedback: Handle_Map) -> MaybeHandle_Object {
        Self::GetNextNonWhitespaceToken(this);
        match Self::peek(this) {
            json_token::NUMBER => return MaybeHandle_Object::new_Object(Self::ParseJsonNumber(this)),
            json_token::STRING => {
                Self::Consume(this, json_token::STRING);
                return MaybeHandle_Object::new_String_(Self::MakeString(
                    this,
                    &Self::ScanJsonString(this, false),
                    Handle_String_::new(),
                ));
            }
            json_token::TRUE_LITERAL => {
                Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
                return MaybeHandle_Object::new_True(FactoryBase_Factory::true_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            json_token::FALSE_LITERAL => {
                Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
                return MaybeHandle_Object::new_False(FactoryBase_Factory::false_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            json_token::NULL_LITERAL => {
                Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
                return MaybeHandle_Object::new_Null(FactoryBase_Factory::null_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            json_token::LBRACE => return Self::ParseJsonObject(this, feedback),
            json_token::LBRACK => return Self::ParseJsonArray(this),
            json_token::COLON
            | json_token::COMMA
            | json_token::ILLEGAL
            | json_token::RBRACE
            | json_token::RBRACK
            | json_token::EOS => {
                Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                // Pop the continuation stack to correctly tear down handle scopes.
                return MaybeHandle_Object::new();
            }
            json_token::WHITESPACE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseJsonValueRecursive(this: *mut Self, feedback: Handle_Map) -> MaybeHandle_Object {
        Self::GetNextNonWhitespaceToken(this);
        match Self::peek(this) {
            json_token::NUMBER => return MaybeHandle_Object::new_Object(Self::ParseJsonNumber(this)),
            json_token::STRING => {
                Self::Consume(this, json_token::STRING);
                return MaybeHandle_Object::new_String_(Self::MakeString(
                    this,
                    &Self::ScanJsonString(this, false),
                    Handle_String_::new(),
                ));
            }
            json_token::TRUE_LITERAL => {
                Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
                return MaybeHandle_Object::new_True(FactoryBase_Factory::true_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            json_token::FALSE_LITERAL => {
                Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
                return MaybeHandle_Object::new_False(FactoryBase_Factory::false_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            json_token::NULL_LITERAL => {
                Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
                return MaybeHandle_Object::new_Null(FactoryBase_Factory::null_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            json_token::LBRACE => return Self::ParseJsonObject(this, feedback),
            json_token::LBRACK => return Self::ParseJsonArray(this),
            json_token::COLON
            | json_token::COMMA
            | json_token::ILLEGAL
            | json_token::RBRACE
            | json_token::RBRACK
            | json_token::EOS => {
                Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                // Pop the continuation stack to correctly tear down handle scopes.
                return MaybeHandle_Object::new();
            }
            json_token::WHITESPACE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn SkipWhitespace(this: *mut Self, cursor: *mut LocalCursor_u8) {
        let end = (*this).end_;
        if *LocalCursor_u8::to_u8_ptr_ref(cursor) < end && LocalCursor_u8::op_deref(cursor) <= b' ' {
            while *LocalCursor_u8::to_u8_ptr_ref(cursor) < end
                && GetTokenForCharacter_u8(LocalCursor_u8::op_deref(cursor)) == json_token::WHITESPACE
            {
                LocalCursor_u8::op_inc(cursor);
            }
        }
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn SkipWhitespace(this: *mut Self, cursor: *mut LocalCursor_u16) {
        let end = (*this).end_;
        if *LocalCursor_u16::to_u16_ptr_ref(cursor) < end && LocalCursor_u16::op_deref(cursor) <= b' ' as u16 {
            while *LocalCursor_u16::to_u16_ptr_ref(cursor) < end
                && GetTokenForCharacter_u16(LocalCursor_u16::op_deref(cursor)) == json_token::WHITESPACE
            {
                LocalCursor_u16::op_inc(cursor);
            }
        }
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn Check_10(this: *mut Self, cursor: *mut LocalCursor_u8) -> bool {
        if Self::IsNextToken_10(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_10(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u8::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor_u8::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_11_LocalCursor_u8_ref(this: *mut Self, cursor: *mut LocalCursor_u8) -> bool {
        if Self::IsNextToken_11(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_11(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u8::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor_u8::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_13(this: *mut Self, cursor: *mut LocalCursor_u8) -> bool {
        if Self::IsNextToken_13(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_13(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            return true;
        }
        (*this).next_ = if *LocalCursor_u8::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor_u8::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_3_LocalCursor_u8_ref(this: *mut Self, cursor: *mut LocalCursor_u8) -> bool {
        if Self::IsNextToken_3(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_3(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u8::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor_u8::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_5_LocalCursor_u8_ref(this: *mut Self, cursor: *mut LocalCursor_u8) -> bool {
        if Self::IsNextToken_5(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_5(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u8::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor_u8::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_1(this: *mut Self, cursor: *mut LocalCursor_u8) -> bool {
        if Self::IsNextToken_1(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_1(this, *LocalCursor_u8::to_u8_ptr_ref(cursor)) {
            LocalCursor_u8::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u8::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor_u8::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn Check_10(this: *mut Self, cursor: *mut LocalCursor_u16) -> bool {
        if Self::IsNextToken_10(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_10(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u16::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor_u16::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_11_LocalCursor_u16_ref(this: *mut Self, cursor: *mut LocalCursor_u16) -> bool {
        if Self::IsNextToken_11(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_11(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u16::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor_u16::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_13(this: *mut Self, cursor: *mut LocalCursor_u16) -> bool {
        if Self::IsNextToken_13(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_13(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            return true;
        }
        (*this).next_ = if *LocalCursor_u16::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor_u16::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_3_LocalCursor_u16_ref(this: *mut Self, cursor: *mut LocalCursor_u16) -> bool {
        if Self::IsNextToken_3(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_3(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u16::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor_u16::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_5_LocalCursor_u16_ref(this: *mut Self, cursor: *mut LocalCursor_u16) -> bool {
        if Self::IsNextToken_5(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_5(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u16::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor_u16::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn Check_1(this: *mut Self, cursor: *mut LocalCursor_u16) -> bool {
        if Self::IsNextToken_1(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken_1(this, *LocalCursor_u16::to_u16_ptr_ref(cursor)) {
            LocalCursor_u16::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor_u16::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor_u16::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ExpectNext_10_LocalCursor_u8_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u8,
        errorMessage: optional_MessageTemplate,
    ) -> bool {
        if Self::Check_10(this, cursor) {
            return true;
        }
        LocalCursor_u8::Release(cursor);
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_13_LocalCursor_u8_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u8,
        errorMessage: optional_MessageTemplate,
    ) -> bool {
        if Self::Check_13(this, cursor) {
            return true;
        }
        LocalCursor_u8::Release(cursor);
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_1_LocalCursor_u8_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u8,
        errorMessage: optional_MessageTemplate,
    ) -> bool {
        if Self::Check_1(this, cursor) {
            return true;
        }
        LocalCursor_u8::Release(cursor);
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ExpectNext_10_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u16,
        errorMessage: optional_MessageTemplate,
    ) -> bool {
        if Self::Check_10(this, cursor) {
            return true;
        }
        LocalCursor_u16::Release(cursor);
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_13_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u16,
        errorMessage: optional_MessageTemplate,
    ) -> bool {
        if Self::Check_13(this, cursor) {
            return true;
        }
        LocalCursor_u16::Release(cursor);
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_1_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u16,
        errorMessage: optional_MessageTemplate,
    ) -> bool {
        if Self::Check_1(this, cursor) {
            return true;
        }
        LocalCursor_u16::Release(cursor);
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn FastKeyMatch(this: *mut Self, key_chars: *const u8, key_length: u32, cursor: *const u8) -> bool {
        (key_length as usize) < rt::ptr_diff((*this).end_, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"'
            && CompareCharsEqual_u8_u8(key_chars, cursor, key_length as usize)
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn FastKeyMatch(this: *mut Self, key_chars: *const u8, key_length: u32, cursor: *const u16) -> bool {
        (key_length as usize) < rt::ptr_diff((*this).end_, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"' as u16
            && CompareCharsEqual_u8_u16(key_chars, cursor, key_length as usize)
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn FastKeyMatch_JsonString(
        this: *mut Self,
        key_chars: *const u8,
        key_length: u32,
        scanned_key: JsonString,
    ) -> bool {
        key_length == scanned_key.length()
            && CompareCharsEqual_u8_u8(
                key_chars,
                (*this).chars_.offset(scanned_key.start() as isize),
                key_length as usize,
            )
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn FastKeyMatch_JsonString(
        this: *mut Self,
        key_chars: *const u8,
        key_length: u32,
        scanned_key: JsonString,
    ) -> bool {
        key_length == scanned_key.length()
            && CompareCharsEqual_u8_u16(
                key_chars,
                (*this).chars_.offset(scanned_key.start() as isize),
                key_length as usize,
            )
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseJsonPropertyValue(this: *mut Self, key: *const JsonString) -> bool {
        if !Self::ExpectNext_10(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedColonAfterPropertyName),
        ) {
            return false;
        }
        let mut value = Handle_Object::new();
        if !Self::ParseJsonValueRecursive(this, Handle_Map::new()).ToHandle_Object(&raw mut value) {
            return false;
        }
        SmallVector_JsonProperty_32::emplace_back_JsonString_ref_Handle_Object_ref(
            &raw mut (*this).property_stack_,
            key,
            &raw mut value,
        );
        true
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseJsonPropertyValue(this: *mut Self, key: *const JsonString) -> bool {
        if !Self::ExpectNext_10(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedColonAfterPropertyName),
        ) {
            return false;
        }
        let mut value = Handle_Object::new();
        if !Self::ParseJsonValueRecursive(this, Handle_Map::new()).ToHandle_Object(&raw mut value) {
            return false;
        }
        SmallVector_JsonProperty_32::emplace_back_JsonString_ref_Handle_Object_ref(
            &raw mut (*this).property_stack_,
            key,
            &raw mut value,
        );
        true
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseFastJsonString(this: *mut Self, cursor: *mut LocalCursor_u8) -> MaybeHandle_Object {
        let end = (*this).end_;
        LocalCursor_u8::op_inc(cursor);
        if *LocalCursor_u8::to_u8_ptr_ref(cursor) == end {
            LocalCursor_u8::Release(cursor);
            Self::ReportUnexpectedToken(
                this,
                json_token::ILLEGAL,
                optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseUnterminatedString),
            );
            return MaybeHandle_Object::new();
        }
        if LocalCursor_u8::op_deref(cursor) == b'"' {
            LocalCursor_u8::op_inc(cursor);
            return MaybeHandle_Object::new_InternalizedString(FactoryBase_Factory::empty_string(
                Self::factory(this) as *mut FactoryBase_Factory
            ));
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *LocalCursor_u8::to_u8_ptr_ref(cursor)) >= 2
            && *(*LocalCursor_u8::to_u8_ptr_ref(cursor)).add(1) == b'"'
            && LocalCursor_u8::op_deref(cursor) >= 0x20
            && LocalCursor_u8::op_deref(cursor) != 92
            && (size_of::<u8>() == 1 || LocalCursor_u8::op_deref(cursor) as i32 <= String_::kMaxOneByteCharCode)
        {
            let c = LocalCursor_u8::op_deref(cursor);
            LocalCursor_u8::op_add_assign(cursor, 2);
            return MaybeHandle_Object::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Self::factory(this) as *mut FactoryBase_Factory,
                c as u16,
            ));
        }
        let mut suspend = rt::room!(LocalCursor_u8_SuspendScope);
        LocalCursor_u8::Suspend(&raw mut suspend, cursor);
        let _suspend = rt::guard(&raw mut suspend);
        let str_ = Self::ScanJsonString(this, false);
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle_Object::new();
        }
        MaybeHandle_Object::new_String_(Self::MakeString(this, &raw const str_, Handle_String_::new()))
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseFastJsonString(this: *mut Self, cursor: *mut LocalCursor_u16) -> MaybeHandle_Object {
        let end = (*this).end_;
        LocalCursor_u16::op_inc(cursor);
        if *LocalCursor_u16::to_u16_ptr_ref(cursor) == end {
            LocalCursor_u16::Release(cursor);
            Self::ReportUnexpectedToken(
                this,
                json_token::ILLEGAL,
                optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseUnterminatedString),
            );
            return MaybeHandle_Object::new();
        }
        if LocalCursor_u16::op_deref(cursor) == b'"' as u16 {
            LocalCursor_u16::op_inc(cursor);
            return MaybeHandle_Object::new_InternalizedString(FactoryBase_Factory::empty_string(
                Self::factory(this) as *mut FactoryBase_Factory
            ));
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *LocalCursor_u16::to_u16_ptr_ref(cursor)) >= 2
            && *(*LocalCursor_u16::to_u16_ptr_ref(cursor)).add(1) == b'"' as u16
            && LocalCursor_u16::op_deref(cursor) >= 0x20
            && LocalCursor_u16::op_deref(cursor) != 92
            && (size_of::<u16>() == 1 || LocalCursor_u16::op_deref(cursor) as i32 <= String_::kMaxOneByteCharCode)
        {
            let c = LocalCursor_u16::op_deref(cursor);
            LocalCursor_u16::op_add_assign(cursor, 2);
            return MaybeHandle_Object::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Self::factory(this) as *mut FactoryBase_Factory,
                c,
            ));
        }
        let mut suspend = rt::room!(LocalCursor_u16_SuspendScope);
        LocalCursor_u16::Suspend(&raw mut suspend, cursor);
        let _suspend = rt::guard(&raw mut suspend);
        let str_ = Self::ScanJsonString(this, false);
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle_Object::new();
        }
        MaybeHandle_Object::new_String_(Self::MakeString(this, &raw const str_, Handle_String_::new()))
    }
}

impl JsonParser_u8 {
    pub unsafe fn ParseGeneralJsonNumber(this: *mut Self, start: *const u8) -> MaybeHandle_Object {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::ParseGeneralJsonNumberAsDoubleOrSmi(this, &raw mut double_number, &raw mut smi_number, start) {
            return MaybeHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                Self::factory(this) as *mut FactoryBase_Factory,
                double_number,
            ));
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle_Object::new();
        }
        MaybeHandle_Object::new_Smi(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseGeneralJsonNumber(this: *mut Self, start: *const u16) -> MaybeHandle_Object {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::ParseGeneralJsonNumberAsDoubleOrSmi(this, &raw mut double_number, &raw mut smi_number, start) {
            return MaybeHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                Self::factory(this) as *mut FactoryBase_Factory,
                double_number,
            ));
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle_Object::new();
        }
        MaybeHandle_Object::new_Smi(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseFastJsonPropertyValue(
        this: *mut Self,
        cursor: *mut LocalCursor_u8,
        key: *const JsonString,
    ) -> bool {
        if !Self::ExpectNext_10_LocalCursor_u8_ref(
            this,
            cursor,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedColonAfterPropertyName),
        ) {
            return false;
        }
        Self::SkipWhitespace(this, cursor);
        if *LocalCursor_u8::to_u8_ptr_ref(cursor) == (*this).end_ {
            LocalCursor_u8::Release(cursor);
            Self::ReportUnexpectedToken(this, json_token::EOS, optional_MessageTemplate::new_nullopt_t(nullopt));
            return false;
        }
        let mut value = Handle_Object::new();
        match LocalCursor_u8::op_deref(cursor) {
            b'"' => {
                if !Self::ParseFastJsonString(this, cursor).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            b'0' => 'switch: {
                if (*LocalCursor_u8::to_u8_ptr_ref(cursor)).add(1) < (*this).end_
                    && !IsJsonNumberContinuation_u8(*(*LocalCursor_u8::to_u8_ptr_ref(cursor)).add(1))
                {
                    LocalCursor_u8::op_inc(cursor);
                    value = Handle_Object::new_Smi(handle_Smi(Smi::zero(), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_u8_SuspendScope);
                LocalCursor_u8::Suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber(this, (*this).cursor_).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => 'switch: {
                let num_start = *LocalCursor_u8::to_u8_ptr_ref(cursor);
                let mut smi_value: i32 = (LocalCursor_u8::op_deref(cursor) as i32).wrapping_sub(b'0' as i32);
                LocalCursor_u8::op_inc(cursor);
                ScanUpTo8MoreDecimalDigits_u8(LocalCursor_u8::to_u8_ptr_ref(cursor), (*this).end_, &raw mut smi_value);
                if *LocalCursor_u8::to_u8_ptr_ref(cursor) < (*this).end_
                    && !IsJsonNumberContinuation_u8(LocalCursor_u8::op_deref(cursor))
                {
                    value = Handle_Object::new_Smi(handle_Smi(Smi::FromInt(smi_value), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_u8_SuspendScope);
                LocalCursor_u8::Suspend(&raw mut suspend, cursor);
                let _suspend_2 = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber(this, num_start).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            b'-' => {
                let mut suspend = rt::room!(LocalCursor_u8_SuspendScope);
                LocalCursor_u8::Suspend(&raw mut suspend, cursor);
                let _suspend_3 = rt::guard(&raw mut suspend);
                value = Self::ParseJsonNumber(this);
                if Isolate::has_exception((*this).isolate_) {
                    return false;
                }
            }
            b't' => {
                if !Self::ScanLiteral_5_LocalCursor_u8_ref(this, cursor, c"true".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle_Object::new_True(FactoryBase_Factory::true_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            b'f' => {
                if !Self::ScanLiteral_6_LocalCursor_u8_ref(this, cursor, c"false".as_ptr() as *const [i8; 6]) {
                    return false;
                }
                value = Handle_Object::new_False(FactoryBase_Factory::false_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            b'n' => {
                if !Self::ScanLiteral_5_LocalCursor_u8_ref(this, cursor, c"null".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle_Object::new_Null(FactoryBase_Factory::null_value(
                    Self::factory(this) as *mut FactoryBase_Factory
                ));
            }
            b'{' => {
                let mut suspend = rt::room!(LocalCursor_u8_SuspendScope);
                LocalCursor_u8::Suspend(&raw mut suspend, cursor);
                let _suspend_4 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACE;
                if !Self::ParseJsonObject(this, Handle_Map::new()).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            b'[' => {
                let mut suspend = rt::room!(LocalCursor_u8_SuspendScope);
                LocalCursor_u8::Suspend(&raw mut suspend, cursor);
                let _suspend_5 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACK;
                if !Self::ParseJsonArray(this).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            _ => {
                LocalCursor_u8::Release(cursor);
                Self::ReportUnexpectedCharacter(this, *(*this).cursor_ as u32);
                return false;
            }
        }
        SmallVector_JsonProperty_32::emplace_back_JsonString_ref_Handle_Object_ref(
            &raw mut (*this).property_stack_,
            key,
            &raw mut value,
        );
        true
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseFastJsonPropertyValue(
        this: *mut Self,
        cursor: *mut LocalCursor_u16,
        key: *const JsonString,
    ) -> bool {
        if !Self::ExpectNext_10_LocalCursor_u16_ref(
            this,
            cursor,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedColonAfterPropertyName),
        ) {
            return false;
        }
        Self::SkipWhitespace(this, cursor);
        if *LocalCursor_u16::to_u16_ptr_ref(cursor) == (*this).end_ {
            LocalCursor_u16::Release(cursor);
            Self::ReportUnexpectedToken(this, json_token::EOS, optional_MessageTemplate::new_nullopt_t(nullopt));
            return false;
        }
        let mut value = Handle_Object::new();
        match LocalCursor_u16::op_deref(cursor) {
            34 /* '"' */ => {
                if !Self::ParseFastJsonString(this, cursor).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            48 /* '0' */ => 'switch: {
                if (*LocalCursor_u16::to_u16_ptr_ref(cursor)).add(1) < (*this).end_ && !IsJsonNumberContinuation_u16(*(*LocalCursor_u16::to_u16_ptr_ref(cursor)).add(1)) {
                    LocalCursor_u16::op_inc(cursor);
                    value = Handle_Object::new_Smi(handle_Smi(Smi::zero(), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_u16_SuspendScope);
                LocalCursor_u16::Suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber(this, (*this).cursor_).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                let num_start = *LocalCursor_u16::to_u16_ptr_ref(cursor);
                let mut smi_value: i32 = (LocalCursor_u16::op_deref(cursor) as i32).wrapping_sub(b'0' as i32);
                LocalCursor_u16::op_inc(cursor);
                ScanUpTo8MoreDecimalDigits_u16(LocalCursor_u16::to_u16_ptr_ref(cursor), (*this).end_, &raw mut smi_value);
                if *LocalCursor_u16::to_u16_ptr_ref(cursor) < (*this).end_ && !IsJsonNumberContinuation_u16(LocalCursor_u16::op_deref(cursor)) {
                    value = Handle_Object::new_Smi(handle_Smi(Smi::FromInt(smi_value), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_u16_SuspendScope);
                LocalCursor_u16::Suspend(&raw mut suspend, cursor);
                let _suspend_2 = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber(this, num_start).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            45 /* '-' */ => {
                let mut suspend = rt::room!(LocalCursor_u16_SuspendScope);
                LocalCursor_u16::Suspend(&raw mut suspend, cursor);
                let _suspend_3 = rt::guard(&raw mut suspend);
                value = Self::ParseJsonNumber(this);
                if Isolate::has_exception((*this).isolate_) {
                    return false;
                }
            }
            116 /* 't' */ => {
                if !Self::ScanLiteral_5_LocalCursor_u16_ref(this, cursor, c"true".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle_Object::new_True(FactoryBase_Factory::true_value(Self::factory(this) as *mut FactoryBase_Factory));
            }
            102 /* 'f' */ => {
                if !Self::ScanLiteral_6_LocalCursor_u16_ref(this, cursor, c"false".as_ptr() as *const [i8; 6]) {
                    return false;
                }
                value = Handle_Object::new_False(FactoryBase_Factory::false_value(Self::factory(this) as *mut FactoryBase_Factory));
            }
            110 /* 'n' */ => {
                if !Self::ScanLiteral_5_LocalCursor_u16_ref(this, cursor, c"null".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle_Object::new_Null(FactoryBase_Factory::null_value(Self::factory(this) as *mut FactoryBase_Factory));
            }
            123 /* '{' */ => {
                let mut suspend = rt::room!(LocalCursor_u16_SuspendScope);
                LocalCursor_u16::Suspend(&raw mut suspend, cursor);
                let _suspend_4 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACE;
                if !Self::ParseJsonObject(this, Handle_Map::new()).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            91 /* '[' */ => {
                let mut suspend = rt::room!(LocalCursor_u16_SuspendScope);
                LocalCursor_u16::Suspend(&raw mut suspend, cursor);
                let _suspend_5 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACK;
                if !Self::ParseJsonArray(this).ToHandle_Object(&raw mut value) {
                    return false;
                }
            }
            _ => {
                LocalCursor_u16::Release(cursor);
                Self::ReportUnexpectedCharacter(this, *(*this).cursor_ as u32);
                return false;
            }
        }
        SmallVector_JsonProperty_32::emplace_back_JsonString_ref_Handle_Object_ref(
            &raw mut (*this).property_stack_,
            key,
            &raw mut value,
        );
        true
    }
}

pub unsafe fn GetFastKeyChars(
    isolate: *mut Isolate,
    key: Tagged_String_,
    map: Tagged_Map,
    no_gc: DisallowGarbageCollection,
) -> *const u8 {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    if map.base.base.op_eq_1_usize(roots.internalized_one_byte_string_map().base.base.base) {
        SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Tagged(key, SourceLocation::CurrentIfDebug()).op_arrow(),
            no_gc,
        )
    } else {
        ExternalOneByteString::GetChars(Cast_5bac(key, SourceLocation::CurrentIfDebug()).op_arrow())
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseFastJsonObjectProperties(
        this: *mut Self,
        cont: *mut JsonParser_u8_JsonContinuation,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle_DescriptorArray,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        loop {
            if !Self::ExpectNext_1_LocalCursor_u8_ref(
                this,
                &raw mut cursor,
                optional_MessageTemplate::__Cr_new_MessageTemplate_ref_0_MessageTemplate_ref_389_e6c60(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let no_gc = DisallowGarbageCollection::new();
            let expected_key = Cast_String__Name_Tagged(
                DescriptorArray::GetKey(descriptors.op_arrow().op_arrow(), idx),
                SourceLocation::CurrentIfDebug(),
            );
            let key_map = HeapObject::map(&raw const (*expected_key.op_arrow()).base.base.base);
            // Fast iterable keys are guaranteed to be 1-byte.
            let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
            let key_length: u32 = String_::length(expected_key.op_arrow());
            let key_match: bool =
                Self::FastKeyMatch(this, expected_chars, key_length, *LocalCursor_u8::to_u8_ptr_ref(&raw mut cursor));
            if key_match {
                let key = JsonString::new_u32_u32_bool_bool_bool(
                    rt::ptr_diff(*LocalCursor_u8::to_u8_ptr_ref(&raw mut cursor), (*this).chars_) as u32,
                    key_length,
                    size_of::<u8>() == 2,
                    true,
                    false,
                );
                InternalIndex::op_inc(&raw mut idx);
                LocalCursor_u8::op_add_assign(&raw mut cursor, key_length as isize);
                LocalCursor_u8::op_inc(&raw mut cursor);
                if !Self::ParseFastJsonPropertyValue(this, &raw mut cursor, &raw const key) {
                    return false;
                }
            } else {
                let mut suspend = rt::room!(LocalCursor_u8_SuspendScope);
                LocalCursor_u8::Suspend(&raw mut suspend, &raw mut cursor);
                let _suspend = rt::guard(&raw mut suspend);
                let key = Self::ScanJsonPropertyKey(this, cont);
                if !key.is_index() {
                    // Feedback doesn't match. Finish processing the current property and
                    // continue in slow-path if we have more properties.
                    if !Self::ParseJsonPropertyValue(this, &raw const key) {
                        return false;
                    }
                    if Self::Check_11(this) {
                        return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
                    }
                    return true;
                }
                if !Self::ParseJsonPropertyValue(this, &raw const key) {
                    return false;
                }
            }
            if !Self::Check_11_LocalCursor_u8_ref(this, &raw mut cursor) {
                break;
            }
            if idx.op_eq(descriptors_end) {
                // Additional, unknown properties. Scan them slow.
                LocalCursor_u8::Release(&raw mut cursor);
                return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
            }
        }
        if (*this).next_ == json_token::RBRACE && idx.op_eq(descriptors_end) {
            (*cont).fast_keys_matched = true;
        }
        true
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseFastJsonObjectProperties(
        this: *mut Self,
        cont: *mut JsonParser_u16_JsonContinuation,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle_DescriptorArray,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        loop {
            if !Self::ExpectNext_1_LocalCursor_u16_ref(
                this,
                &raw mut cursor,
                optional_MessageTemplate::__Cr_new_MessageTemplate_ref_0_MessageTemplate_ref_389_e6c60(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let no_gc = DisallowGarbageCollection::new();
            let expected_key = Cast_String__Name_Tagged(
                DescriptorArray::GetKey(descriptors.op_arrow().op_arrow(), idx),
                SourceLocation::CurrentIfDebug(),
            );
            let key_map = HeapObject::map(&raw const (*expected_key.op_arrow()).base.base.base);
            // Fast iterable keys are guaranteed to be 1-byte.
            let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
            let key_length: u32 = String_::length(expected_key.op_arrow());
            let key_match: bool =
                Self::FastKeyMatch(this, expected_chars, key_length, *LocalCursor_u16::to_u16_ptr_ref(&raw mut cursor));
            if key_match {
                let key = JsonString::new_u32_u32_bool_bool_bool(
                    rt::ptr_diff(*LocalCursor_u16::to_u16_ptr_ref(&raw mut cursor), (*this).chars_) as u32,
                    key_length,
                    size_of::<u16>() == 2,
                    true,
                    false,
                );
                InternalIndex::op_inc(&raw mut idx);
                LocalCursor_u16::op_add_assign(&raw mut cursor, key_length as isize);
                LocalCursor_u16::op_inc(&raw mut cursor);
                if !Self::ParseFastJsonPropertyValue(this, &raw mut cursor, &raw const key) {
                    return false;
                }
            } else {
                let mut suspend = rt::room!(LocalCursor_u16_SuspendScope);
                LocalCursor_u16::Suspend(&raw mut suspend, &raw mut cursor);
                let _suspend = rt::guard(&raw mut suspend);
                let key = Self::ScanJsonPropertyKey(this, cont);
                if !key.is_index() {
                    // Feedback doesn't match. Finish processing the current property and
                    // continue in slow-path if we have more properties.
                    if !Self::ParseJsonPropertyValue(this, &raw const key) {
                        return false;
                    }
                    if Self::Check_11(this) {
                        return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
                    }
                    return true;
                }
                if !Self::ParseJsonPropertyValue(this, &raw const key) {
                    return false;
                }
            }
            if !Self::Check_11_LocalCursor_u16_ref(this, &raw mut cursor) {
                break;
            }
            if idx.op_eq(descriptors_end) {
                // Additional, unknown properties. Scan them slow.
                LocalCursor_u16::Release(&raw mut cursor);
                return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
            }
        }
        if (*this).next_ == json_token::RBRACE && idx.op_eq(descriptors_end) {
            (*cont).fast_keys_matched = true;
        }
        true
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseSlowJsonObjectProperties(
        this: *mut Self,
        cont: *mut JsonParser_u8_JsonContinuation,
        mut first_token_msg: MessageTemplate,
    ) -> bool {
        loop {
            if !Self::ExpectNext_1(
                this,
                optional_MessageTemplate::__Cr_new_MessageTemplate_ref_0_MessageTemplate_ref_389_e6c60(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let key = Self::ScanJsonPropertyKey(this, cont);
            if !Self::ParseJsonPropertyValue(this, &raw const key) {
                return false;
            }
            if !Self::Check_11(this) {
                break;
            }
        }
        true
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseSlowJsonObjectProperties(
        this: *mut Self,
        cont: *mut JsonParser_u16_JsonContinuation,
        mut first_token_msg: MessageTemplate,
    ) -> bool {
        loop {
            if !Self::ExpectNext_1(
                this,
                optional_MessageTemplate::__Cr_new_MessageTemplate_ref_0_MessageTemplate_ref_389_e6c60(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let key = Self::ScanJsonPropertyKey(this, cont);
            if !Self::ParseJsonPropertyValue(this, &raw const key) {
                return false;
            }
            if !Self::Check_11(this) {
                break;
            }
        }
        true
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseUnknownJsonObjectProperties(
        this: *mut Self,
        cont: *mut JsonParser_u8_JsonContinuation,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle_DescriptorArray,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        loop {
            'next: {
                if !Self::ExpectNext_1(
                    this,
                    optional_MessageTemplate::__Cr_new_MessageTemplate_ref_0_MessageTemplate_ref_389_e6c60(
                        first_token_msg,
                    ),
                ) {
                    return false;
                }
                first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
                let key = Self::ScanJsonPropertyKey(this, cont);
                // Indices don't participate in fast iterable key checks.
                if key.is_index() {
                    if !Self::ParseJsonPropertyValue(this, &raw const key) {
                        return false;
                    }
                    break 'next;
                }
                // Check if the key is fast iterable.
                // Some of the checks below are not relevant for the parser, but are
                // requirements for fast iterable keys in general (e.g. for
                // JSON.stringify).
                let property_name = DescriptorArray::GetKey(descriptors.op_arrow().op_arrow(), idx);
                let mut is_slow: bool = key.has_escape();
                // Check that the property is enumerable and located in field.
                let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow(), idx);
                if details.IsDontEnum() || details.location() != property_location::kField {
                    is_slow = true;
                }
                // Symbol property keys are slow.
                if IsSymbol_Tagged_HeapObject(property_name.base) {
                    is_slow = true;
                }
                let mut key_match: bool = false;
                if !is_slow {
                    let no_gc = DisallowGarbageCollection::new();
                    // Property key is known to be fast so far, so it is guaranteed to
                    // be a string.
                    let expected_key = Cast_String__Name_Tagged(property_name, SourceLocation::CurrentIfDebug());
                    let key_map = HeapObject::map(&raw const (*expected_key.op_arrow()).base.base.base);
                    if IsTwoByteString(key_map) {
                        // Two-byte keys are slow.
                        is_slow = true;
                    } else {
                        let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
                        let key_length = String_::length(expected_key.op_arrow());
                        key_match = Self::FastKeyMatch_JsonString(this, expected_chars, key_length, key);
                    }
                }
                if is_slow {
                    // The key is not fast iterable. Mark it as slow in the descriptor
                    // array.
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow().op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                }
                // Finish parsing the property.
                if !Self::ParseJsonPropertyValue(this, &raw const key) {
                    return false;
                }
                // If key is not fast iterable or doesn't match the feedback, we
                // continue on the slow-path.
                if is_slow || !key_match {
                    if Self::Check_11(this) {
                        return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
                    }
                    // No more properties to scan, we are done.
                    return true;
                }
                InternalIndex::op_inc(&raw mut idx);
            }
            if !(idx.op_lt(descriptors_end) && Self::Check_11(this)) {
                break;
            }
        }
        // Additional, unknown properties. Scan them slow.
        if Self::Check_11(this) {
            return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
        }
        // All properties are fast iterable. Update DescriptorArray flags.
        let a_1 =
            InternalIndex::new(DescriptorArray::number_of_descriptors(descriptors.op_arrow().op_arrow()) as usize);
        if idx.op_eq(a_1) {
            DescriptorArray::set_fast_iterable_if(
                descriptors.op_arrow().op_arrow(),
                descriptor_array_fast_iterable_state::kJsonFast,
                descriptor_array_fast_iterable_state::kUnknown,
            );
        }
        true
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseUnknownJsonObjectProperties(
        this: *mut Self,
        cont: *mut JsonParser_u16_JsonContinuation,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle_DescriptorArray,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        loop {
            'next: {
                if !Self::ExpectNext_1(
                    this,
                    optional_MessageTemplate::__Cr_new_MessageTemplate_ref_0_MessageTemplate_ref_389_e6c60(
                        first_token_msg,
                    ),
                ) {
                    return false;
                }
                first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
                let key = Self::ScanJsonPropertyKey(this, cont);
                // Indices don't participate in fast iterable key checks.
                if key.is_index() {
                    if !Self::ParseJsonPropertyValue(this, &raw const key) {
                        return false;
                    }
                    break 'next;
                }
                // Check if the key is fast iterable.
                // Some of the checks below are not relevant for the parser, but are
                // requirements for fast iterable keys in general (e.g. for
                // JSON.stringify).
                let property_name = DescriptorArray::GetKey(descriptors.op_arrow().op_arrow(), idx);
                let mut is_slow: bool = key.has_escape();
                // Check that the property is enumerable and located in field.
                let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow(), idx);
                if details.IsDontEnum() || details.location() != property_location::kField {
                    is_slow = true;
                }
                // Symbol property keys are slow.
                if IsSymbol_Tagged_HeapObject(property_name.base) {
                    is_slow = true;
                }
                let mut key_match: bool = false;
                if !is_slow {
                    let no_gc = DisallowGarbageCollection::new();
                    // Property key is known to be fast so far, so it is guaranteed to
                    // be a string.
                    let expected_key = Cast_String__Name_Tagged(property_name, SourceLocation::CurrentIfDebug());
                    let key_map = HeapObject::map(&raw const (*expected_key.op_arrow()).base.base.base);
                    if IsTwoByteString(key_map) {
                        // Two-byte keys are slow.
                        is_slow = true;
                    } else {
                        let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
                        let key_length = String_::length(expected_key.op_arrow());
                        key_match = Self::FastKeyMatch_JsonString(this, expected_chars, key_length, key);
                    }
                }
                if is_slow {
                    // The key is not fast iterable. Mark it as slow in the descriptor
                    // array.
                    DescriptorArray::set_fast_iterable(
                        descriptors.op_arrow().op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                }
                // Finish parsing the property.
                if !Self::ParseJsonPropertyValue(this, &raw const key) {
                    return false;
                }
                // If key is not fast iterable or doesn't match the feedback, we
                // continue on the slow-path.
                if is_slow || !key_match {
                    if Self::Check_11(this) {
                        return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
                    }
                    // No more properties to scan, we are done.
                    return true;
                }
                InternalIndex::op_inc(&raw mut idx);
            }
            if !(idx.op_lt(descriptors_end) && Self::Check_11(this)) {
                break;
            }
        }
        // Additional, unknown properties. Scan them slow.
        if Self::Check_11(this) {
            return Self::ParseSlowJsonObjectProperties(this, cont, first_token_msg);
        }
        // All properties are fast iterable. Update DescriptorArray flags.
        let a_1 =
            InternalIndex::new(DescriptorArray::number_of_descriptors(descriptors.op_arrow().op_arrow()) as usize);
        if idx.op_eq(a_1) {
            DescriptorArray::set_fast_iterable_if(
                descriptors.op_arrow().op_arrow(),
                descriptor_array_fast_iterable_state::kJsonFast,
                descriptor_array_fast_iterable_state::kUnknown,
            );
        }
        true
    }
}

impl JsonParser_u8 {
    pub unsafe fn ParseJsonObject(this: *mut Self, feedback: Handle_Map) -> MaybeHandle_Object {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::ParseJsonValue_0(this);
        }
        Self::Consume(this, json_token::LBRACE);
        // Fast-reject the common case where an object starts directly with a property
        // quote (`{"a":...}`) before calling `Check<JsonToken::RBRACE>()`, which
        // otherwise calls `GetNextNonWhitespaceToken()` and populates `next_` even
        // though `ParseFastJsonObjectProperties` scans from `cursor_` directly.
        if Self::CurrentCharacter(this) != b'"' as u32 && Self::Check_3(this) {
            return MaybeHandle_Object::new_JSObject(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        let mut cont = JsonParser_u8_JsonContinuation::new_Isolate_ptr(
            (*this).isolate_,
            JsonParser_u8_JsonContinuation::kObjectProperty,
            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
        );
        let _cont = rt::guard(&raw mut cont);
        let mut success = false;
        let first_token_msg: MessageTemplate = message_template::kJsonParseExpectedPropNameOrRBrace;
        if !feedback.base.is_null() {
            let descriptors =
                handle_DescriptorArray(Map::instance_descriptors(feedback.op_arrow().op_arrow()), (*this).isolate_);
            let nof_descriptors = Map::NumberOfOwnDescriptors(feedback.op_arrow().op_arrow()) as u16;
            if nof_descriptors == 0 {
                // Empty descriptor array is technically fast iterable, but the fast
                // iteration expects at least 1 property.
                success = Self::ParseSlowJsonObjectProperties(this, &raw mut cont, first_token_msg);
            } else {
                match DescriptorArray::fast_iterable(descriptors.op_arrow().op_arrow()) {
                    descriptor_array_fast_iterable_state::kJsonFast => {
                        success = Self::ParseFastJsonObjectProperties(
                            this,
                            &raw mut cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        );
                    }
                    descriptor_array_fast_iterable_state::kJsonSlow => {
                        success = Self::ParseSlowJsonObjectProperties(this, &raw mut cont, first_token_msg);
                    }
                    descriptor_array_fast_iterable_state::kUnknown => {
                        success = Self::ParseUnknownJsonObjectProperties(
                            this,
                            &raw mut cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        );
                    }
                    _ => {}
                }
            }
        } else {
            success = Self::ParseSlowJsonObjectProperties(this, &raw mut cont, first_token_msg);
        }
        if !success {
            return MaybeHandle_Object::new();
        }
        if !Self::Expect_3(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedCommaOrRBrace),
        ) {
            return MaybeHandle_Object::new();
        }
        let result = Handle_Object::new_JSObject(Self::BuildJsonObject_0(
            this,
            &raw const cont,
            DirectHandle_Map::new_Map(feedback),
        ));
        SmallVector_JsonProperty_32::resize(
            &raw mut (*this).property_stack_,
            JsonParser_u8_JsonContinuation::index(&raw const cont),
        );
        MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut cont.scope, result))
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseJsonObject(this: *mut Self, feedback: Handle_Map) -> MaybeHandle_Object {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::ParseJsonValue_0(this);
        }
        Self::Consume(this, json_token::LBRACE);
        // Fast-reject the common case where an object starts directly with a property
        // quote (`{"a":...}`) before calling `Check<JsonToken::RBRACE>()`, which
        // otherwise calls `GetNextNonWhitespaceToken()` and populates `next_` even
        // though `ParseFastJsonObjectProperties` scans from `cursor_` directly.
        if Self::CurrentCharacter(this) != b'"' as u32 && Self::Check_3(this) {
            return MaybeHandle_Object::new_JSObject(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        let mut cont = JsonParser_u16_JsonContinuation::new_Isolate_ptr(
            (*this).isolate_,
            JsonParser_u16_JsonContinuation::kObjectProperty,
            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
        );
        let _cont = rt::guard(&raw mut cont);
        let mut success = false;
        let first_token_msg: MessageTemplate = message_template::kJsonParseExpectedPropNameOrRBrace;
        if !feedback.base.is_null() {
            let descriptors =
                handle_DescriptorArray(Map::instance_descriptors(feedback.op_arrow().op_arrow()), (*this).isolate_);
            let nof_descriptors = Map::NumberOfOwnDescriptors(feedback.op_arrow().op_arrow()) as u16;
            if nof_descriptors == 0 {
                // Empty descriptor array is technically fast iterable, but the fast
                // iteration expects at least 1 property.
                success = Self::ParseSlowJsonObjectProperties(this, &raw mut cont, first_token_msg);
            } else {
                match DescriptorArray::fast_iterable(descriptors.op_arrow().op_arrow()) {
                    descriptor_array_fast_iterable_state::kJsonFast => {
                        success = Self::ParseFastJsonObjectProperties(
                            this,
                            &raw mut cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        );
                    }
                    descriptor_array_fast_iterable_state::kJsonSlow => {
                        success = Self::ParseSlowJsonObjectProperties(this, &raw mut cont, first_token_msg);
                    }
                    descriptor_array_fast_iterable_state::kUnknown => {
                        success = Self::ParseUnknownJsonObjectProperties(
                            this,
                            &raw mut cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        );
                    }
                    _ => {}
                }
            }
        } else {
            success = Self::ParseSlowJsonObjectProperties(this, &raw mut cont, first_token_msg);
        }
        if !success {
            return MaybeHandle_Object::new();
        }
        if !Self::Expect_3(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedCommaOrRBrace),
        ) {
            return MaybeHandle_Object::new();
        }
        let result = Handle_Object::new_JSObject(Self::BuildJsonObject_0(
            this,
            &raw const cont,
            DirectHandle_Map::new_Map(feedback),
        ));
        SmallVector_JsonProperty_32::resize(
            &raw mut (*this).property_stack_,
            JsonParser_u16_JsonContinuation::index(&raw const cont),
        );
        MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut cont.scope, result))
    }
}

impl JsonParser_u8 {
    pub unsafe fn ParseJsonArray(this: *mut Self) -> MaybeHandle_Object {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::ParseJsonValue_0(this);
        }
        Self::Consume(this, json_token::LBRACK);
        if Self::Check_5(this) {
            return MaybeHandle_Object::new_JSArray(Factory::NewJSArray(
                Self::factory(this),
                0,
                PACKED_SMI_ELEMENTS,
                allocation_type::kYoung,
            ));
        }
        let mut handle_scope = HandleScope::new((*this).isolate_);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let start = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_);
        // Avoid allocating HeapNumbers until we really need to.
        let mut saw_double: bool = false;
        let mut success: bool = false;
        // GetNextNonWhitespaceToken was performed by Check(JsonToken::RBRACK).
        while Self::peek(this) == json_token::NUMBER {
            let mut current_double = 0.0f64;
            let mut current_smi: i32 = 0;
            if Self::ParseJsonNumberAsDoubleOrSmi(this, &raw mut current_double, &raw mut current_smi) {
                saw_double = true;
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_double);
            } else if saw_double {
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_smi as f64);
            } else {
                SmallVector_i32_64::push_back(&raw mut (*this).smi_elements_, current_smi);
            }
            if Self::Check_11(this) {
                Self::GetNextNonWhitespaceToken(this);
            } else {
                if !Self::Expect_5(
                    this,
                    optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedCommaOrRBrack),
                ) {
                    return MaybeHandle_Object::new();
                }
                success = true;
                break;
            }
        }
        if success {
            let length = SmallVector_i32_64::size(&raw const (*this).smi_elements_)
                .wrapping_add(SmallVector_f64_64::size(&raw const (*this).double_elements_))
                as i32;
            let mut array = Handle_JSArray::new();
            if !saw_double {
                array = Factory::NewJSArray_ElementsKind(
                    Self::factory(this),
                    PACKED_SMI_ELEMENTS,
                    length as u32,
                    length as u32,
                    array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    allocation_type::kYoung,
                );
                let elements = Cast_FixedArray_FixedArrayBase_Tagged(
                    JSObject::elements(array.op_arrow().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                );
                for i in 0..length {
                    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                        elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i as u32,
                        Smi::FromInt(*SmallVector_i32_64::op_index(&raw mut (*this).smi_elements_, i as usize)),
                    );
                }
            } else {
                array = Factory::NewJSArray_ElementsKind(
                    Self::factory(this),
                    PACKED_DOUBLE_ELEMENTS,
                    length as u32,
                    length as u32,
                    array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    allocation_type::kYoung,
                );
                let elements = Cast_FixedDoubleArray_e8c4(
                    JSObject::elements(array.op_arrow().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut i: i32 = 0;
                for element in rt::values(
                    SmallVector_i32_64::begin(&raw mut (*this).smi_elements_),
                    SmallVector_i32_64::end(&raw mut (*this).smi_elements_),
                ) {
                    FixedDoubleArray::set(elements.op_arrow(), i as u32, element as f64);
                    i = i.wrapping_add(1);
                }
                for element in rt::values(
                    SmallVector_f64_64::begin(&raw mut (*this).double_elements_),
                    SmallVector_f64_64::end(&raw mut (*this).double_elements_),
                ) {
                    FixedDoubleArray::set(elements.op_arrow(), i as u32, element);
                    i = i.wrapping_add(1);
                }
            }
            SmallVector_i32_64::resize(&raw mut (*this).smi_elements_, 0);
            SmallVector_f64_64::resize(&raw mut (*this).double_elements_, 0);
            return MaybeHandle_Object::new_JSArray(HandleScope::CloseAndEscape_JSArray_Handle(
                &raw mut handle_scope,
                array,
            ));
        }
        // Otherwise, we fell out of the while loop above because the next element
        // is not a number. Move the smi_elements_ and double_elements_ to
        // element_stack_ and continue parsing the next element.
        for element in rt::values(
            SmallVector_i32_64::begin(&raw mut (*this).smi_elements_),
            SmallVector_i32_64::end(&raw mut (*this).smi_elements_),
        ) {
            SmallVector_Handle_Object_128::emplace_back_Handle_Smi(
                &raw mut (*this).element_stack_,
                &mut handle_Smi(Smi::FromInt(element), (*this).isolate_),
            );
        }
        SmallVector_i32_64::resize(&raw mut (*this).smi_elements_, 0);
        for element in rt::values(
            SmallVector_f64_64::begin(&raw mut (*this).double_elements_),
            SmallVector_f64_64::end(&raw mut (*this).double_elements_),
        ) {
            SmallVector_Handle_Object_128::emplace_back_Handle_Number(
                &raw mut (*this).element_stack_,
                &mut FactoryBase_Factory::NewNumber_0(Self::factory(this) as *mut FactoryBase_Factory, element),
            );
        }
        SmallVector_f64_64::resize(&raw mut (*this).double_elements_, 0);
        let mut value = Handle_Object::new();
        if !Self::ParseJsonValueRecursive(this, Handle_Map::new()).ToHandle_Object(&raw mut value) {
            return MaybeHandle_Object::new();
        }
        SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(&raw mut (*this).element_stack_, &raw mut value);
        while Self::Check_11(this) {
            let mut feedback = Handle_Map::new();
            if IsJSObject(value.op_deref()) {
                let maybe_feedback = HeapObject::map(
                    &raw const (*Cast_JSObject_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug())
                        .op_arrow())
                    .base
                    .base,
                );
                // Don't consume feedback from objects with a map that's detached
                // from the transition tree.
                if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                    feedback = handle_Map(maybe_feedback, (*this).isolate_);
                }
            }
            if !Self::ParseJsonValueRecursive(this, feedback).ToHandle_Object(&raw mut value) {
                return MaybeHandle_Object::new();
            }
            SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(
                &raw mut (*this).element_stack_,
                &raw mut value,
            );
        }
        if !Self::Expect_5(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedCommaOrRBrack),
        ) {
            return MaybeHandle_Object::new();
        }
        let result = Self::BuildJsonArray(this, start);
        SmallVector_Handle_Object_128::resize(&raw mut (*this).element_stack_, start);
        MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut handle_scope, result))
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseJsonArray(this: *mut Self) -> MaybeHandle_Object {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::ParseJsonValue_0(this);
        }
        Self::Consume(this, json_token::LBRACK);
        if Self::Check_5(this) {
            return MaybeHandle_Object::new_JSArray(Factory::NewJSArray(
                Self::factory(this),
                0,
                PACKED_SMI_ELEMENTS,
                allocation_type::kYoung,
            ));
        }
        let mut handle_scope = HandleScope::new((*this).isolate_);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let start = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_);
        // Avoid allocating HeapNumbers until we really need to.
        let mut saw_double: bool = false;
        let mut success: bool = false;
        // GetNextNonWhitespaceToken was performed by Check(JsonToken::RBRACK).
        while Self::peek(this) == json_token::NUMBER {
            let mut current_double = 0.0f64;
            let mut current_smi: i32 = 0;
            if Self::ParseJsonNumberAsDoubleOrSmi(this, &raw mut current_double, &raw mut current_smi) {
                saw_double = true;
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_double);
            } else if saw_double {
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_smi as f64);
            } else {
                SmallVector_i32_64::push_back(&raw mut (*this).smi_elements_, current_smi);
            }
            if Self::Check_11(this) {
                Self::GetNextNonWhitespaceToken(this);
            } else {
                if !Self::Expect_5(
                    this,
                    optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedCommaOrRBrack),
                ) {
                    return MaybeHandle_Object::new();
                }
                success = true;
                break;
            }
        }
        if success {
            let length = SmallVector_i32_64::size(&raw const (*this).smi_elements_)
                .wrapping_add(SmallVector_f64_64::size(&raw const (*this).double_elements_))
                as i32;
            let mut array = Handle_JSArray::new();
            if !saw_double {
                array = Factory::NewJSArray_ElementsKind(
                    Self::factory(this),
                    PACKED_SMI_ELEMENTS,
                    length as u32,
                    length as u32,
                    array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    allocation_type::kYoung,
                );
                let elements = Cast_FixedArray_FixedArrayBase_Tagged(
                    JSObject::elements(array.op_arrow().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                );
                for i in 0..length {
                    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                        elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i as u32,
                        Smi::FromInt(*SmallVector_i32_64::op_index(&raw mut (*this).smi_elements_, i as usize)),
                    );
                }
            } else {
                array = Factory::NewJSArray_ElementsKind(
                    Self::factory(this),
                    PACKED_DOUBLE_ELEMENTS,
                    length as u32,
                    length as u32,
                    array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    allocation_type::kYoung,
                );
                let elements = Cast_FixedDoubleArray_e8c4(
                    JSObject::elements(array.op_arrow().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut i: i32 = 0;
                for element in rt::values(
                    SmallVector_i32_64::begin(&raw mut (*this).smi_elements_),
                    SmallVector_i32_64::end(&raw mut (*this).smi_elements_),
                ) {
                    FixedDoubleArray::set(elements.op_arrow(), i as u32, element as f64);
                    i = i.wrapping_add(1);
                }
                for element in rt::values(
                    SmallVector_f64_64::begin(&raw mut (*this).double_elements_),
                    SmallVector_f64_64::end(&raw mut (*this).double_elements_),
                ) {
                    FixedDoubleArray::set(elements.op_arrow(), i as u32, element);
                    i = i.wrapping_add(1);
                }
            }
            SmallVector_i32_64::resize(&raw mut (*this).smi_elements_, 0);
            SmallVector_f64_64::resize(&raw mut (*this).double_elements_, 0);
            return MaybeHandle_Object::new_JSArray(HandleScope::CloseAndEscape_JSArray_Handle(
                &raw mut handle_scope,
                array,
            ));
        }
        // Otherwise, we fell out of the while loop above because the next element
        // is not a number. Move the smi_elements_ and double_elements_ to
        // element_stack_ and continue parsing the next element.
        for element in rt::values(
            SmallVector_i32_64::begin(&raw mut (*this).smi_elements_),
            SmallVector_i32_64::end(&raw mut (*this).smi_elements_),
        ) {
            SmallVector_Handle_Object_128::emplace_back_Handle_Smi(
                &raw mut (*this).element_stack_,
                &mut handle_Smi(Smi::FromInt(element), (*this).isolate_),
            );
        }
        SmallVector_i32_64::resize(&raw mut (*this).smi_elements_, 0);
        for element in rt::values(
            SmallVector_f64_64::begin(&raw mut (*this).double_elements_),
            SmallVector_f64_64::end(&raw mut (*this).double_elements_),
        ) {
            SmallVector_Handle_Object_128::emplace_back_Handle_Number(
                &raw mut (*this).element_stack_,
                &mut FactoryBase_Factory::NewNumber_0(Self::factory(this) as *mut FactoryBase_Factory, element),
            );
        }
        SmallVector_f64_64::resize(&raw mut (*this).double_elements_, 0);
        let mut value = Handle_Object::new();
        if !Self::ParseJsonValueRecursive(this, Handle_Map::new()).ToHandle_Object(&raw mut value) {
            return MaybeHandle_Object::new();
        }
        SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(&raw mut (*this).element_stack_, &raw mut value);
        while Self::Check_11(this) {
            let mut feedback = Handle_Map::new();
            if IsJSObject(value.op_deref()) {
                let maybe_feedback = HeapObject::map(
                    &raw const (*Cast_JSObject_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug())
                        .op_arrow())
                    .base
                    .base,
                );
                // Don't consume feedback from objects with a map that's detached
                // from the transition tree.
                if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                    feedback = handle_Map(maybe_feedback, (*this).isolate_);
                }
            }
            if !Self::ParseJsonValueRecursive(this, feedback).ToHandle_Object(&raw mut value) {
                return MaybeHandle_Object::new();
            }
            SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(
                &raw mut (*this).element_stack_,
                &raw mut value,
            );
        }
        if !Self::Expect_5(
            this,
            optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseExpectedCommaOrRBrack),
        ) {
            return MaybeHandle_Object::new();
        }
        let result = Self::BuildJsonArray(this, start);
        SmallVector_Handle_Object_128::resize(&raw mut (*this).element_stack_, start);
        MaybeHandle_Object::new_Object(HandleScope::CloseAndEscape_Object_Handle(&raw mut handle_scope, result))
    }
}

impl JsonParser_u8 {
    pub unsafe fn ParseJsonValue_0(this: *mut Self) -> MaybeHandle_Object {
        let mut cont = rt::room!(JsonParser_u8_JsonContinuations);
        JsonParser_u8_JsonContinuations::ctor(&raw mut cont, (*this).isolate_);
        let _cont = rt::guard(&raw mut cont);
        let mut value = Handle_Object::new();
        // When should_track_json_source is true, we use val_node to record current
        // JSON value's parse node.
        //
        // For primitive values, the val_node is the source string of the JSON value.
        //
        // For JSObject values, the val_node is an ObjectHashTable in which the key is
        // the property name and the first value is the property value's parse
        // node. The order in which properties are defined may be different from the
        // order in which properties are enumerated when calling
        // InternalizeJSONProperty for the JSObject value. E.g., the JSON source
        // string is '{"a": 1, "1": 2}', and the properties enumerate order is ["1",
        // "a"]. Moreover, properties may be defined repeatedly in the JSON string.
        // E.g., the JSON string is '{"a": 1, "a": 1}', and the properties enumerate
        // order is ["a"]. So we cannot use the FixedArray to record the properties's
        // parse node by the order in which properties are defined and we use a
        // ObjectHashTable here to record the property name and the property's parse
        // node. We then look up the property's parse node by the property name when
        // calling InternalizeJSONProperty. The second value associated with the key
        // is the property value's snapshot.
        //
        // For JSArray values, the val_node is a FixedArray containing the parse nodes
        // and snapshots of the elements.
        //
        // For information about snapshotting, see below.
        // Record the start position and end position for the primitive values.
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::large!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::large!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::GetNextNonWhitespaceToken(this);
                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle_Object::new_String_(Self::MakeString(
                            this,
                            &Self::ScanJsonString(this, false),
                            Handle_String_::new(),
                        ));
                    }
                    json_token::NUMBER => {
                        value = Self::ParseJsonNumber(this);
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::Check_3(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle_Object::new_JSObject(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_u8_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u8_JsonContinuation::kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        if !Self::Expect_1(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::ScanJsonPropertyKey(
                                this,
                                JsonParser_u8_JsonContinuations::current(&raw mut cont),
                            ),
                        );
                        if !Self::ExpectNext_10(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::Check_5(this) {
                            value = Handle_Object::new_JSArray(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_u8_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u8_JsonContinuation::kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_True(FactoryBase_Factory::true_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                    }
                    json_token::FALSE_LITERAL => {
                        Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
                        value = Handle_Object::new_False(FactoryBase_Factory::false_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                    }
                    json_token::NULL_LITERAL => {
                        Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_Null(FactoryBase_Factory::null_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                        return MaybeHandle_Object::new();
                    }
                    json_token::WHITESPACE => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                // Done producing a value, consume it.
                break;
            }
            // Consume a produced json value.
            //
            // Iterate as long as values are produced (arrays or object literals are
            // finished).
            'outer: loop {
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.
                match JsonParser_u8_JsonContinuation::type_(JsonParser_u8_JsonContinuations::current(&raw mut cont)) {
                    JsonParser_u8_JsonContinuation::kReturn => {
                        return MaybeHandle_Object::new_Object(JsonParser_u8_JsonContinuations::CloseAndEscape_Object(
                            &raw mut cont,
                            value,
                        ));
                    }
                    JsonParser_u8_JsonContinuation::kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        if Self::Check_11(this) {
                            if !Self::ExpectNext_1(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::ScanJsonPropertyKey(
                                    this,
                                    JsonParser_u8_JsonContinuations::current(&raw mut cont),
                                ),
                            );
                            if !Self::ExpectNext_10(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle_Map::new();
                        if JsonParser_u8_JsonContinuations::HasArrayFeedback(
                            &raw const cont,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                &raw const (*Cast_JSObject_Object_Tagged(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow())
                                .base
                                .base,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback = handle_Map(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle_Object::new_JSObject(Self::BuildJsonObject_0(
                            this,
                            JsonParser_u8_JsonContinuations::current(&raw mut cont),
                            DirectHandle_Map::new_Map(feedback),
                        ));
                        if !Self::Expect_3(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the object.
                        let start = JsonParser_u8_JsonContinuation::index(JsonParser_u8_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        value = JsonParser_u8_JsonContinuations::PopAndEscape_Object(&raw mut cont, value);
                        SmallVector_JsonProperty_32::resize(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonParser_u8_JsonContinuation::kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::Check_11(this) {
                            break 'switch;
                        }
                        let start = JsonParser_u8_JsonContinuation::index(JsonParser_u8_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        value = Self::BuildJsonArray(this, start);
                        if !Self::Expect_5(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the array.
                        value = JsonParser_u8_JsonContinuations::PopAndEscape_Object(&raw mut cont, value);
                        SmallVector_Handle_Object_128::resize(&raw mut (*this).element_stack_, start);
                        // Consume the produced array.
                        continue 'outer;
                    }
                    _ => {}
                }
                // Done consuming a value. Produce next value.
                break;
            }
        }
    }

    pub unsafe fn ParseJsonValue_1(this: *mut Self) -> MaybeHandle_Object {
        let mut cont = rt::room!(JsonParser_u8_JsonContinuations);
        JsonParser_u8_JsonContinuations::ctor(&raw mut cont, (*this).isolate_);
        let _cont = rt::guard(&raw mut cont);
        let mut value = Handle_Object::new();
        // When should_track_json_source is true, we use val_node to record current
        // JSON value's parse node.
        //
        // For primitive values, the val_node is the source string of the JSON value.
        //
        // For JSObject values, the val_node is an ObjectHashTable in which the key is
        // the property name and the first value is the property value's parse
        // node. The order in which properties are defined may be different from the
        // order in which properties are enumerated when calling
        // InternalizeJSONProperty for the JSObject value. E.g., the JSON source
        // string is '{"a": 1, "1": 2}', and the properties enumerate order is ["1",
        // "a"]. Moreover, properties may be defined repeatedly in the JSON string.
        // E.g., the JSON string is '{"a": 1, "a": 1}', and the properties enumerate
        // order is ["a"]. So we cannot use the FixedArray to record the properties's
        // parse node by the order in which properties are defined and we use a
        // ObjectHashTable here to record the property name and the property's parse
        // node. We then look up the property's parse node by the property name when
        // calling InternalizeJSONProperty. The second value associated with the key
        // is the property value's snapshot.
        //
        // For JSArray values, the val_node is a FixedArray containing the parse nodes
        // and snapshots of the elements.
        //
        // For information about snapshotting, see below.
        let mut val_node = Handle_Object::new();
        // Record the start position and end position for the primitive values.
        let mut start_position: u32 = 0;
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::large!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::large!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::GetNextNonWhitespaceToken(this);
                start_position = Self::position(this);
                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle_Object::new_String_(Self::MakeString(
                            this,
                            &Self::ScanJsonString(this, false),
                            Handle_String_::new(),
                        ));
                        let end_position = Self::position(this);
                        val_node = Handle_Object::new_String_(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::NUMBER => {
                        value = Self::ParseJsonNumber(this);
                        let end_position = Self::position(this);
                        val_node = Handle_Object::new_String_(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::Check_3(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle_Object::new_JSObject(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            val_node = Handle_Object::new_ObjectTwoHashTable(HashTable_5234::New_Isolate(
                                (*this).isolate_,
                                0,
                                allocation_type::kYoung,
                                USE_DEFAULT_MINIMUM_CAPACITY,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_u8_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u8_JsonContinuation::kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        if !Self::Expect_1(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::ScanJsonPropertyKey(
                                this,
                                JsonParser_u8_JsonContinuations::current(&raw mut cont),
                            ),
                        );
                        SmallVector_Handle_Object_16::emplace_back_Handle_Object(
                            property_val_node_stack,
                            &mut Handle_Object::new(),
                        );
                        if !Self::ExpectNext_10(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::Check_5(this) {
                            value = Handle_Object::new_JSArray(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            val_node = Handle_Object::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                                Self::factory(this) as *mut FactoryBase_Factory,
                                0,
                                allocation_type::kYoung,
                                AllocationHint::new(),
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_u8_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u8_JsonContinuation::kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_True(FactoryBase_Factory::true_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                        val_node = Handle_Object::new_InternalizedString(FactoryBase_Factory::true_string(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                        ));
                    }
                    json_token::FALSE_LITERAL => {
                        Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
                        value = Handle_Object::new_False(FactoryBase_Factory::false_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                        val_node = Handle_Object::new_InternalizedString(FactoryBase_Factory::false_string(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                        ));
                    }
                    json_token::NULL_LITERAL => {
                        Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_Null(FactoryBase_Factory::null_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                        val_node = Handle_Object::new_InternalizedString(FactoryBase_Factory::null_string(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                        ));
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                        return MaybeHandle_Object::new();
                    }
                    json_token::WHITESPACE => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                // Done producing a value, consume it.
                break;
            }
            // Consume a produced json value.
            //
            // Iterate as long as values are produced (arrays or object literals are
            // finished).
            'outer: loop {
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.
                match JsonParser_u8_JsonContinuation::type_(JsonParser_u8_JsonContinuations::current(&raw mut cont)) {
                    JsonParser_u8_JsonContinuation::kReturn => {
                        let mut t_2: pair_Handle_Object_Handle_Object =
                            JsonParser_u8_JsonContinuations::CloseAndEscape_Object_Object(
                                &raw mut cont,
                                value,
                                val_node,
                            );
                        tuple_880f::op_assign_Handle_Object_Handle_Object_0(
                            &mut tie_Handle_Object_MaybeHandle_Object(
                                &raw mut value,
                                &raw mut (*this).parsed_val_node_,
                            ),
                            &raw mut t_2,
                        );
                        return MaybeHandle_Object::new_Object(value);
                    }
                    JsonParser_u8_JsonContinuation::kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        *SmallVector_Handle_Object_16::back(property_val_node_stack) = val_node;
                        if Self::Check_11(this) {
                            if !Self::ExpectNext_1(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::ScanJsonPropertyKey(
                                    this,
                                    JsonParser_u8_JsonContinuations::current(&raw mut cont),
                                ),
                            );
                            SmallVector_Handle_Object_16::emplace_back_Handle_Object(
                                property_val_node_stack,
                                &mut Handle_Object::new(),
                            );
                            if !Self::ExpectNext_10(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle_Map::new();
                        if JsonParser_u8_JsonContinuations::HasArrayFeedback(
                            &raw const cont,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                &raw const (*Cast_JSObject_Object_Tagged(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow())
                                .base
                                .base,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback = handle_Map(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle_Object::new_JSObject(Self::BuildJsonObject_1(
                            this,
                            JsonParser_u8_JsonContinuations::current(&raw mut cont),
                            DirectHandle_Map::new_Map(feedback),
                        ));
                        if !Self::Expect_3(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the object.
                        let start = JsonParser_u8_JsonContinuation::index(JsonParser_u8_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        let num_properties = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_)
                            .wrapping_sub(start) as i32;
                        let mut table = HashTable_5234::New_Isolate(
                            Self::isolate(this),
                            num_properties as u32,
                            allocation_type::kYoung,
                            USE_DEFAULT_MINIMUM_CAPACITY,
                        );
                        for i in 0..num_properties {
                            let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                                &raw mut (*this).property_stack_,
                                start.wrapping_add(i as usize),
                            );
                            let property_val_node =
                                DirectHandle_Object::new_Object(*SmallVector_Handle_Object_16::op_index(
                                    property_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ));
                            let property_snapshot = DirectHandle_Object::new_Object((*property).value);
                            let mut key = DirectHandle_String_::new();
                            if (*property).string.is_index() {
                                key = Factory::Uint32ToString(Self::factory(this), (*property).string.index(), true);
                            } else {
                                key = DirectHandle_String_::new_String_(Self::MakeString(
                                    this,
                                    &raw const (*property).string,
                                    Handle_String_::new(),
                                ));
                            }
                            table = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Put(
                                Self::isolate(this),
                                table,
                                DirectHandle_Object::new_String__DirectHandle_String_(key),
                                &array_DirectHandle_Object_2 { __elems_: [property_val_node, property_snapshot] },
                            );
                        }
                        SmallVector_Handle_Object_16::resize(property_val_node_stack, start);
                        let mut t_4: pair_Handle_Object_aa96 =
                            JsonParser_u8_JsonContinuations::PopAndEscape_Object_ObjectTwoHashTable_Handle(
                                &raw mut cont,
                                value,
                                table,
                            );
                        tuple_fde6::op_assign_Handle_Object_5a07(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_4,
                        );
                        SmallVector_JsonProperty_32::resize(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonParser_u8_JsonContinuation::kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        SmallVector_Handle_Object_16::emplace_back_Handle_Object_ref(
                            element_val_node_stack,
                            &raw mut val_node,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::Check_11(this) {
                            break 'switch;
                        }
                        let start = JsonParser_u8_JsonContinuation::index(JsonParser_u8_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        value = Self::BuildJsonArray(this, start);
                        if !Self::Expect_5(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the array.
                        let num_elements = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                            .wrapping_sub(start) as i32;
                        let val_node_and_snapshot_array =
                            DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                                Self::factory(this) as *mut FactoryBase_Factory,
                                num_elements.wrapping_mul(2) as u32,
                                allocation_type::kYoung,
                                AllocationHint::new(),
                            ));
                        let raw_val_node_and_snapshot_array: Tagged_FixedArray = val_node_and_snapshot_array.op_deref();
                        for i in 0..num_elements {
                            TaggedArrayBase_FixedArray_Object::set(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2) as u32,
                                (*SmallVector_Handle_Object_16::op_index(
                                    element_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ))
                                .op_deref(),
                                TaggedArrayBase_FixedArray_Object::kDefaultMode,
                            );
                            TaggedArrayBase_FixedArray_Object::set(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2).wrapping_add(1) as u32,
                                (*SmallVector_Handle_Object_128::op_index(
                                    &raw mut (*this).element_stack_,
                                    start.wrapping_add(i as usize),
                                ))
                                .op_deref(),
                                TaggedArrayBase_FixedArray_Object::kDefaultMode,
                            );
                        }
                        SmallVector_Handle_Object_16::resize(element_val_node_stack, start);
                        let mut t_6: pair_Handle_Object_Handle_FixedArray =
                            JsonParser_u8_JsonContinuations::PopAndEscape_Object_FixedArray_DirectHandle(
                                &raw mut cont,
                                value,
                                val_node_and_snapshot_array,
                            );
                        tuple_fde6::op_assign_Handle_Object_e709(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_6,
                        );
                        SmallVector_Handle_Object_128::resize(&raw mut (*this).element_stack_, start);
                        // Consume the produced array.
                        continue 'outer;
                    }
                    _ => {}
                }
                // Done consuming a value. Produce next value.
                break;
            }
        }
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseJsonValue_0(this: *mut Self) -> MaybeHandle_Object {
        let mut cont = rt::room!(JsonParser_u16_JsonContinuations);
        JsonParser_u16_JsonContinuations::ctor(&raw mut cont, (*this).isolate_);
        let _cont = rt::guard(&raw mut cont);
        let mut value = Handle_Object::new();
        // When should_track_json_source is true, we use val_node to record current
        // JSON value's parse node.
        //
        // For primitive values, the val_node is the source string of the JSON value.
        //
        // For JSObject values, the val_node is an ObjectHashTable in which the key is
        // the property name and the first value is the property value's parse
        // node. The order in which properties are defined may be different from the
        // order in which properties are enumerated when calling
        // InternalizeJSONProperty for the JSObject value. E.g., the JSON source
        // string is '{"a": 1, "1": 2}', and the properties enumerate order is ["1",
        // "a"]. Moreover, properties may be defined repeatedly in the JSON string.
        // E.g., the JSON string is '{"a": 1, "a": 1}', and the properties enumerate
        // order is ["a"]. So we cannot use the FixedArray to record the properties's
        // parse node by the order in which properties are defined and we use a
        // ObjectHashTable here to record the property name and the property's parse
        // node. We then look up the property's parse node by the property name when
        // calling InternalizeJSONProperty. The second value associated with the key
        // is the property value's snapshot.
        //
        // For JSArray values, the val_node is a FixedArray containing the parse nodes
        // and snapshots of the elements.
        //
        // For information about snapshotting, see below.
        // Record the start position and end position for the primitive values.
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::large!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::large!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::GetNextNonWhitespaceToken(this);
                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle_Object::new_String_(Self::MakeString(
                            this,
                            &Self::ScanJsonString(this, false),
                            Handle_String_::new(),
                        ));
                    }
                    json_token::NUMBER => {
                        value = Self::ParseJsonNumber(this);
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::Check_3(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle_Object::new_JSObject(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_u16_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u16_JsonContinuation::kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        if !Self::Expect_1(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::ScanJsonPropertyKey(
                                this,
                                JsonParser_u16_JsonContinuations::current(&raw mut cont),
                            ),
                        );
                        if !Self::ExpectNext_10(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::Check_5(this) {
                            value = Handle_Object::new_JSArray(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_u16_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u16_JsonContinuation::kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_True(FactoryBase_Factory::true_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                    }
                    json_token::FALSE_LITERAL => {
                        Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
                        value = Handle_Object::new_False(FactoryBase_Factory::false_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                    }
                    json_token::NULL_LITERAL => {
                        Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_Null(FactoryBase_Factory::null_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                        return MaybeHandle_Object::new();
                    }
                    json_token::WHITESPACE => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                // Done producing a value, consume it.
                break;
            }
            // Consume a produced json value.
            //
            // Iterate as long as values are produced (arrays or object literals are
            // finished).
            'outer: loop {
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.
                match JsonParser_u16_JsonContinuation::type_(JsonParser_u16_JsonContinuations::current(&raw mut cont)) {
                    JsonParser_u16_JsonContinuation::kReturn => {
                        return MaybeHandle_Object::new_Object(JsonParser_u16_JsonContinuations::CloseAndEscape_Object(
                            &raw mut cont,
                            value,
                        ));
                    }
                    JsonParser_u16_JsonContinuation::kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        if Self::Check_11(this) {
                            if !Self::ExpectNext_1(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::ScanJsonPropertyKey(
                                    this,
                                    JsonParser_u16_JsonContinuations::current(&raw mut cont),
                                ),
                            );
                            if !Self::ExpectNext_10(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle_Map::new();
                        if JsonParser_u16_JsonContinuations::HasArrayFeedback(
                            &raw const cont,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                &raw const (*Cast_JSObject_Object_Tagged(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow())
                                .base
                                .base,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback = handle_Map(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle_Object::new_JSObject(Self::BuildJsonObject_0(
                            this,
                            JsonParser_u16_JsonContinuations::current(&raw mut cont),
                            DirectHandle_Map::new_Map(feedback),
                        ));
                        if !Self::Expect_3(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the object.
                        let start = JsonParser_u16_JsonContinuation::index(JsonParser_u16_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        value = JsonParser_u16_JsonContinuations::PopAndEscape_Object(&raw mut cont, value);
                        SmallVector_JsonProperty_32::resize(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonParser_u16_JsonContinuation::kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::Check_11(this) {
                            break 'switch;
                        }
                        let start = JsonParser_u16_JsonContinuation::index(JsonParser_u16_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        value = Self::BuildJsonArray(this, start);
                        if !Self::Expect_5(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the array.
                        value = JsonParser_u16_JsonContinuations::PopAndEscape_Object(&raw mut cont, value);
                        SmallVector_Handle_Object_128::resize(&raw mut (*this).element_stack_, start);
                        // Consume the produced array.
                        continue 'outer;
                    }
                    _ => {}
                }
                // Done consuming a value. Produce next value.
                break;
            }
        }
    }

    pub unsafe fn ParseJsonValue_1(this: *mut Self) -> MaybeHandle_Object {
        let mut cont = rt::room!(JsonParser_u16_JsonContinuations);
        JsonParser_u16_JsonContinuations::ctor(&raw mut cont, (*this).isolate_);
        let _cont = rt::guard(&raw mut cont);
        let mut value = Handle_Object::new();
        // When should_track_json_source is true, we use val_node to record current
        // JSON value's parse node.
        //
        // For primitive values, the val_node is the source string of the JSON value.
        //
        // For JSObject values, the val_node is an ObjectHashTable in which the key is
        // the property name and the first value is the property value's parse
        // node. The order in which properties are defined may be different from the
        // order in which properties are enumerated when calling
        // InternalizeJSONProperty for the JSObject value. E.g., the JSON source
        // string is '{"a": 1, "1": 2}', and the properties enumerate order is ["1",
        // "a"]. Moreover, properties may be defined repeatedly in the JSON string.
        // E.g., the JSON string is '{"a": 1, "a": 1}', and the properties enumerate
        // order is ["a"]. So we cannot use the FixedArray to record the properties's
        // parse node by the order in which properties are defined and we use a
        // ObjectHashTable here to record the property name and the property's parse
        // node. We then look up the property's parse node by the property name when
        // calling InternalizeJSONProperty. The second value associated with the key
        // is the property value's snapshot.
        //
        // For JSArray values, the val_node is a FixedArray containing the parse nodes
        // and snapshots of the elements.
        //
        // For information about snapshotting, see below.
        let mut val_node = Handle_Object::new();
        // Record the start position and end position for the primitive values.
        let mut start_position: u32 = 0;
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::large!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::large!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::GetNextNonWhitespaceToken(this);
                start_position = Self::position(this);
                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle_Object::new_String_(Self::MakeString(
                            this,
                            &Self::ScanJsonString(this, false),
                            Handle_String_::new(),
                        ));
                        let end_position = Self::position(this);
                        val_node = Handle_Object::new_String_(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::NUMBER => {
                        value = Self::ParseJsonNumber(this);
                        let end_position = Self::position(this);
                        val_node = Handle_Object::new_String_(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::Check_3(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle_Object::new_JSObject(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            val_node = Handle_Object::new_ObjectTwoHashTable(HashTable_5234::New_Isolate(
                                (*this).isolate_,
                                0,
                                allocation_type::kYoung,
                                USE_DEFAULT_MINIMUM_CAPACITY,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_u16_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u16_JsonContinuation::kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        if !Self::Expect_1(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::ScanJsonPropertyKey(
                                this,
                                JsonParser_u16_JsonContinuations::current(&raw mut cont),
                            ),
                        );
                        SmallVector_Handle_Object_16::emplace_back_Handle_Object(
                            property_val_node_stack,
                            &mut Handle_Object::new(),
                        );
                        if !Self::ExpectNext_10(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::Check_5(this) {
                            value = Handle_Object::new_JSArray(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            val_node = Handle_Object::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                                Self::factory(this) as *mut FactoryBase_Factory,
                                0,
                                allocation_type::kYoung,
                                AllocationHint::new(),
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_u16_JsonContinuations::New(
                            &raw mut cont,
                            JsonParser_u16_JsonContinuation::kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::ScanLiteral_5(this, c"true".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_True(FactoryBase_Factory::true_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                        val_node = Handle_Object::new_InternalizedString(FactoryBase_Factory::true_string(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                        ));
                    }
                    json_token::FALSE_LITERAL => {
                        Self::ScanLiteral_6(this, c"false".as_ptr() as *const [i8; 6]);
                        value = Handle_Object::new_False(FactoryBase_Factory::false_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                        val_node = Handle_Object::new_InternalizedString(FactoryBase_Factory::false_string(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                        ));
                    }
                    json_token::NULL_LITERAL => {
                        Self::ScanLiteral_5(this, c"null".as_ptr() as *const [i8; 5]);
                        value = Handle_Object::new_Null(FactoryBase_Factory::null_value(
                            Self::factory(this) as *mut FactoryBase_Factory
                        ));
                        val_node = Handle_Object::new_InternalizedString(FactoryBase_Factory::null_string(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                        ));
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::ReportUnexpectedCharacter(this, Self::CurrentCharacter(this));
                        return MaybeHandle_Object::new();
                    }
                    json_token::WHITESPACE => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                // Done producing a value, consume it.
                break;
            }
            // Consume a produced json value.
            //
            // Iterate as long as values are produced (arrays or object literals are
            // finished).
            'outer: loop {
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.
                match JsonParser_u16_JsonContinuation::type_(JsonParser_u16_JsonContinuations::current(&raw mut cont)) {
                    JsonParser_u16_JsonContinuation::kReturn => {
                        let mut t_2: pair_Handle_Object_Handle_Object =
                            JsonParser_u16_JsonContinuations::CloseAndEscape_Object_Object(
                                &raw mut cont,
                                value,
                                val_node,
                            );
                        tuple_880f::op_assign_Handle_Object_Handle_Object_0(
                            &mut tie_Handle_Object_MaybeHandle_Object(
                                &raw mut value,
                                &raw mut (*this).parsed_val_node_,
                            ),
                            &raw mut t_2,
                        );
                        return MaybeHandle_Object::new_Object(value);
                    }
                    JsonParser_u16_JsonContinuation::kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        *SmallVector_Handle_Object_16::back(property_val_node_stack) = val_node;
                        if Self::Check_11(this) {
                            if !Self::ExpectNext_1(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::ScanJsonPropertyKey(
                                    this,
                                    JsonParser_u16_JsonContinuations::current(&raw mut cont),
                                ),
                            );
                            SmallVector_Handle_Object_16::emplace_back_Handle_Object(
                                property_val_node_stack,
                                &mut Handle_Object::new(),
                            );
                            if !Self::ExpectNext_10(
                                this,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle_Object::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle_Map::new();
                        if JsonParser_u16_JsonContinuations::HasArrayFeedback(
                            &raw const cont,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                &raw const (*Cast_JSObject_Object_Tagged(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_)).op_deref(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow())
                                .base
                                .base,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback = handle_Map(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle_Object::new_JSObject(Self::BuildJsonObject_1(
                            this,
                            JsonParser_u16_JsonContinuations::current(&raw mut cont),
                            DirectHandle_Map::new_Map(feedback),
                        ));
                        if !Self::Expect_3(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the object.
                        let start = JsonParser_u16_JsonContinuation::index(JsonParser_u16_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        let num_properties = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_)
                            .wrapping_sub(start) as i32;
                        let mut table = HashTable_5234::New_Isolate(
                            Self::isolate(this),
                            num_properties as u32,
                            allocation_type::kYoung,
                            USE_DEFAULT_MINIMUM_CAPACITY,
                        );
                        for i in 0..num_properties {
                            let property: *const JsonProperty = SmallVector_JsonProperty_32::op_index(
                                &raw mut (*this).property_stack_,
                                start.wrapping_add(i as usize),
                            );
                            let property_val_node =
                                DirectHandle_Object::new_Object(*SmallVector_Handle_Object_16::op_index(
                                    property_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ));
                            let property_snapshot = DirectHandle_Object::new_Object((*property).value);
                            let mut key = DirectHandle_String_::new();
                            if (*property).string.is_index() {
                                key = Factory::Uint32ToString(Self::factory(this), (*property).string.index(), true);
                            } else {
                                key = DirectHandle_String_::new_String_(Self::MakeString(
                                    this,
                                    &raw const (*property).string,
                                    Handle_String_::new(),
                                ));
                            }
                            table = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Put(
                                Self::isolate(this),
                                table,
                                DirectHandle_Object::new_String__DirectHandle_String_(key),
                                &array_DirectHandle_Object_2 { __elems_: [property_val_node, property_snapshot] },
                            );
                        }
                        SmallVector_Handle_Object_16::resize(property_val_node_stack, start);
                        let mut t_4: pair_Handle_Object_aa96 =
                            JsonParser_u16_JsonContinuations::PopAndEscape_Object_ObjectTwoHashTable_Handle(
                                &raw mut cont,
                                value,
                                table,
                            );
                        tuple_fde6::op_assign_Handle_Object_5a07(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_4,
                        );
                        SmallVector_JsonProperty_32::resize(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonParser_u16_JsonContinuation::kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::emplace_back_Handle_Object_ref(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        SmallVector_Handle_Object_16::emplace_back_Handle_Object_ref(
                            element_val_node_stack,
                            &raw mut val_node,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::Check_11(this) {
                            break 'switch;
                        }
                        let start = JsonParser_u16_JsonContinuation::index(JsonParser_u16_JsonContinuations::current(
                            &raw mut cont,
                        ));
                        value = Self::BuildJsonArray(this, start);
                        if !Self::Expect_5(
                            this,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle_Object::new();
                        }
                        // Return the array.
                        let num_elements = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                            .wrapping_sub(start) as i32;
                        let val_node_and_snapshot_array =
                            DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                                Self::factory(this) as *mut FactoryBase_Factory,
                                num_elements.wrapping_mul(2) as u32,
                                allocation_type::kYoung,
                                AllocationHint::new(),
                            ));
                        let raw_val_node_and_snapshot_array: Tagged_FixedArray = val_node_and_snapshot_array.op_deref();
                        for i in 0..num_elements {
                            TaggedArrayBase_FixedArray_Object::set(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2) as u32,
                                (*SmallVector_Handle_Object_16::op_index(
                                    element_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ))
                                .op_deref(),
                                TaggedArrayBase_FixedArray_Object::kDefaultMode,
                            );
                            TaggedArrayBase_FixedArray_Object::set(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2).wrapping_add(1) as u32,
                                (*SmallVector_Handle_Object_128::op_index(
                                    &raw mut (*this).element_stack_,
                                    start.wrapping_add(i as usize),
                                ))
                                .op_deref(),
                                TaggedArrayBase_FixedArray_Object::kDefaultMode,
                            );
                        }
                        SmallVector_Handle_Object_16::resize(element_val_node_stack, start);
                        let mut t_6: pair_Handle_Object_Handle_FixedArray =
                            JsonParser_u16_JsonContinuations::PopAndEscape_Object_FixedArray_DirectHandle(
                                &raw mut cont,
                                value,
                                val_node_and_snapshot_array,
                            );
                        tuple_fde6::op_assign_Handle_Object_e709(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_6,
                        );
                        SmallVector_Handle_Object_128::resize(&raw mut (*this).element_stack_, start);
                        // Consume the produced array.
                        continue 'outer;
                    }
                    _ => {}
                }
                // Done consuming a value. Produce next value.
                break;
            }
        }
    }
}

impl JsonParser_u8 {
    pub unsafe fn ParseJsonNumber(this: *mut Self) -> Handle_Object {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::ParseJsonNumberAsDoubleOrSmi(this, &raw mut double_number, &raw mut smi_number) {
            return Handle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                Self::factory(this) as *mut FactoryBase_Factory,
                double_number,
            ));
        }
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseJsonNumber(this: *mut Self) -> Handle_Object {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::ParseJsonNumberAsDoubleOrSmi(this, &raw mut double_number, &raw mut smi_number) {
            return Handle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                Self::factory(this) as *mut FactoryBase_Factory,
                double_number,
            ));
        }
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ParseJsonNumberAsDoubleOrSmi(this: *mut Self, result_double: *mut f64, result_smi: *mut i32) -> bool {
        let mut cursor = (*this).cursor_;
        let end = (*this).end_;
        let start = cursor;
        let negative: bool = *cursor == b'-';
        if negative {
            cursor = cursor.add(1);
        }
        if cursor < end && *cursor == b'0' {
            // Prefix zero is only allowed if it's the only digit before
            // a decimal point or exponent.
            cursor = cursor.add(1);
            if cursor == end || !IsJsonNumberContinuation_u8(*cursor) {
                (*this).cursor_ = cursor;
                if negative {
                    *result_double = -0.0;
                    return true;
                }
                *result_smi = 0;
                return false;
            }
        } else if cursor < end && IsDecimalDigit(*cursor as u32) {
            // Up to 9 decimal digits (1 initial digit + up to 8 more) always fit in a
            // Smi, whereas 10 digits ( up to 9,999,999,999 ) may overflow both 31-bit
            // and 32-bit Smi range.
            let mut i: i32 = (*cursor as i32).wrapping_sub(b'0' as i32);
            cursor = cursor.add(1);
            ScanUpTo8MoreDecimalDigits_u8(&raw mut cursor, end, &raw mut i);
            if cursor == end || !IsJsonNumberContinuation_u8(*cursor) {
                (*this).cursor_ = cursor;
                *result_smi = if negative { i.wrapping_neg() } else { i };
                return false;
            }
        }
        Self::ParseGeneralJsonNumberAsDoubleOrSmi(this, result_double, result_smi, start)
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ParseJsonNumberAsDoubleOrSmi(this: *mut Self, result_double: *mut f64, result_smi: *mut i32) -> bool {
        let mut cursor = (*this).cursor_;
        let end = (*this).end_;
        let start = cursor;
        let negative: bool = *cursor == b'-' as u16;
        if negative {
            cursor = cursor.add(1);
        }
        if cursor < end && *cursor == b'0' as u16 {
            // Prefix zero is only allowed if it's the only digit before
            // a decimal point or exponent.
            cursor = cursor.add(1);
            if cursor == end || !IsJsonNumberContinuation_u16(*cursor) {
                (*this).cursor_ = cursor;
                if negative {
                    *result_double = -0.0;
                    return true;
                }
                *result_smi = 0;
                return false;
            }
        } else if cursor < end && IsDecimalDigit(*cursor as u32) {
            // Up to 9 decimal digits (1 initial digit + up to 8 more) always fit in a
            // Smi, whereas 10 digits ( up to 9,999,999,999 ) may overflow both 31-bit
            // and 32-bit Smi range.
            let mut i: i32 = (*cursor as i32).wrapping_sub(b'0' as i32);
            cursor = cursor.add(1);
            ScanUpTo8MoreDecimalDigits_u16(&raw mut cursor, end, &raw mut i);
            if cursor == end || !IsJsonNumberContinuation_u16(*cursor) {
                (*this).cursor_ = cursor;
                *result_smi = if negative { i.wrapping_neg() } else { i };
                return false;
            }
        }
        Self::ParseGeneralJsonNumberAsDoubleOrSmi(this, result_double, result_smi, start)
    }
}

impl JsonParser_u8 {
    pub unsafe fn ParseGeneralJsonNumberAsDoubleOrSmi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u8,
    ) -> bool {
        let end = (*this).end_;
        let kOptions = parse_options { format: chars_format_::json, decimal_point: 46, base: 10 };
        let res = from_chars_advanced_f64_i8_i8_ptr(start as *const i8, end as *const i8, result_double, kOptions);
        if res.ec != errc_::invalid_argument {
            let cursor = res.ptr as *const u8;
            if cursor == end
                || AsciiAlphaToLower(*cursor as u32) != b'e' as i32
                || !Self::ReparseJsonDoubleForError(this, start)
            {
                (*this).cursor_ = cursor;
                // The result might still be a smi even if it has a decimal part.
                return !DoubleToSmiInteger(*result_double, result_smi);
            }
        } else {
            let found_error = Self::ReparseJsonDoubleForError(this, start);
        }
        *result_smi = 0;
        false
    }
}

impl JsonParser_u16 {
    pub unsafe fn ParseGeneralJsonNumberAsDoubleOrSmi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u16,
    ) -> bool {
        let end = (*this).end_;
        let kOptions = parse_options_t_u16 { format: chars_format_::json, decimal_point: 46, base: 10 };
        let res = from_chars_advanced_f64_u16_u16_ptr(start, end, result_double, kOptions);
        if res.ec != errc_::invalid_argument {
            let cursor = res.ptr;
            if cursor == end
                || AsciiAlphaToLower(*cursor as u32) != b'e' as i32
                || !Self::ReparseJsonDoubleForError(this, start)
            {
                (*this).cursor_ = cursor;
                // The result might still be a smi even if it has a decimal part.
                return !DoubleToSmiInteger(*result_double, result_smi);
            }
        } else {
            let found_error = Self::ReparseJsonDoubleForError(this, start);
        }
        *result_smi = 0;
        false
    }
}

impl JsonParser_u8 {
    pub unsafe fn ReparseJsonDoubleForError(this: *mut Self, start: *const u8) -> bool {
        let mut cursor = start;
        let end = (*this).end_;
        if *cursor == b'-' {
            cursor = cursor.add(1);
            if cursor == end || !IsDecimalDigit(*cursor as u32) {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseNoNumberAfterMinusSign),
                );
                return true;
            }
        }
        if *cursor == b'0' {
            // Prefix zero is only allowed if it's the only digit before a decimal
            // point or exponent. If it's a digit, that's an octal literal which is an
            // error.
            cursor = cursor.add(1);
            if cursor < end && IsDecimalDigit(*cursor as u32) {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(this, json_token::NUMBER, optional_MessageTemplate::new_nullopt_t(nullopt));
                return true;
            }
        } else {
            loop {
                cursor = cursor.add(1);
                if !(cursor < end && IsDecimalDigit(*cursor as u32)) {
                    break;
                }
            }
        }
        if cursor < end && *cursor == b'.' {
            cursor = cursor.add(1);
            let frac_start = cursor;
            while cursor < end && IsDecimalDigit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if frac_start == cursor {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(
                        message_template::kJsonParseUnterminatedFractionalNumber,
                    ),
                );
                return true;
            }
        }
        if cursor < end && AsciiAlphaToLower(*cursor as u32) == b'e' as i32 {
            cursor = cursor.add(1);
            if cursor < end && (*cursor == b'-' || *cursor == b'+') {
                cursor = cursor.add(1);
            }
            let exp_start = cursor;
            while cursor < end && IsDecimalDigit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if exp_start == cursor {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(
                        message_template::kJsonParseExponentPartMissingNumber,
                    ),
                );
                return true;
            }
            return false;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl JsonParser_u16 {
    pub unsafe fn ReparseJsonDoubleForError(this: *mut Self, start: *const u16) -> bool {
        let mut cursor = start;
        let end = (*this).end_;
        if *cursor == b'-' as u16 {
            cursor = cursor.add(1);
            if cursor == end || !IsDecimalDigit(*cursor as u32) {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseNoNumberAfterMinusSign),
                );
                return true;
            }
        }
        if *cursor == b'0' as u16 {
            // Prefix zero is only allowed if it's the only digit before a decimal
            // point or exponent. If it's a digit, that's an octal literal which is an
            // error.
            cursor = cursor.add(1);
            if cursor < end && IsDecimalDigit(*cursor as u32) {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(this, json_token::NUMBER, optional_MessageTemplate::new_nullopt_t(nullopt));
                return true;
            }
        } else {
            loop {
                cursor = cursor.add(1);
                if !(cursor < end && IsDecimalDigit(*cursor as u32)) {
                    break;
                }
            }
        }
        if cursor < end && *cursor == b'.' as u16 {
            cursor = cursor.add(1);
            let frac_start = cursor;
            while cursor < end && IsDecimalDigit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if frac_start == cursor {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(
                        message_template::kJsonParseUnterminatedFractionalNumber,
                    ),
                );
                return true;
            }
        }
        if cursor < end && AsciiAlphaToLower(*cursor as u32) == b'e' as i32 {
            cursor = cursor.add(1);
            if cursor < end && (*cursor == b'-' as u16 || *cursor == b'+' as u16) {
                cursor = cursor.add(1);
            }
            let exp_start = cursor;
            while cursor < end && IsDecimalDigit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if exp_start == cursor {
                (*this).cursor_ = cursor;
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(
                        message_template::kJsonParseExponentPartMissingNumber,
                    ),
                );
                return true;
            }
            return false;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn Matches_u8(chars: Vector_const_u8, string: DirectHandle_String_) -> bool {
    String_::IsEqualTo_0_u8(string.op_arrow().op_arrow().op_arrow(), chars)
}

pub unsafe fn Matches_u16(chars: Vector_const_u16, string: DirectHandle_String_) -> bool {
    String_::IsEqualTo_0_u16(string.op_arrow().op_arrow().op_arrow(), chars)
}

impl JsonParser_u8 {
    pub unsafe fn DecodeString_SeqOneByteString(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle_SeqOneByteString,
        hint: Handle_String_,
    ) -> Handle_String_ {
        let no_gc = DisallowGarbageCollection::new();
        let dest = SeqOneByteString::GetChars(intermediate.op_arrow().op_arrow(), no_gc);
        if !(*string).has_escape() {
            CopyChars_u8_u8(dest, (*this).chars_.offset((*string).start() as isize), (*string).length() as usize);
            return Handle_String_::new_SeqOneByteString(intermediate);
        }
        Self::DecodeString_u8(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle_String_::new_SeqOneByteString(intermediate);
        }
        let data = Vector_const_u8::new_u8_ptr(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u8(data, DirectHandle_String_::new_String_(hint)) {
            return hint;
        }
        Factory::InternalizeString_SeqOneByteString(Self::factory(this), intermediate)
    }

    pub unsafe fn DecodeString_SeqTwoByteString(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle_SeqTwoByteString,
        hint: Handle_String_,
    ) -> Handle_String_ {
        let no_gc = DisallowGarbageCollection::new();
        let dest = SeqTwoByteString::GetChars(intermediate.op_arrow().op_arrow(), no_gc);
        if !(*string).has_escape() {
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                dest,
                (*this).chars_.offset((*string).start() as isize),
                (*string).length() as usize,
            );
            return Handle_String_::new_SeqTwoByteString(intermediate);
        }
        Self::DecodeString_u16(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle_String_::new_SeqTwoByteString(intermediate);
        }
        let data = Vector_const_u16::new_u16_ptr(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u16(data, DirectHandle_String_::new_String_(hint)) {
            return hint;
        }
        Factory::InternalizeString_SeqTwoByteString(Self::factory(this), intermediate)
    }
}

impl JsonParser_u16 {
    pub unsafe fn DecodeString_SeqOneByteString(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle_SeqOneByteString,
        hint: Handle_String_,
    ) -> Handle_String_ {
        let no_gc = DisallowGarbageCollection::new();
        let dest = SeqOneByteString::GetChars(intermediate.op_arrow().op_arrow(), no_gc);
        if !(*string).has_escape() {
            CopyChars_u16_u8(dest, (*this).chars_.offset((*string).start() as isize), (*string).length() as usize);
            return Handle_String_::new_SeqOneByteString(intermediate);
        }
        Self::DecodeString_u8(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle_String_::new_SeqOneByteString(intermediate);
        }
        let data = Vector_const_u8::new_u8_ptr(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u8(data, DirectHandle_String_::new_String_(hint)) {
            return hint;
        }
        Factory::InternalizeString_SeqOneByteString(Self::factory(this), intermediate)
    }

    pub unsafe fn DecodeString_SeqTwoByteString(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle_SeqTwoByteString,
        hint: Handle_String_,
    ) -> Handle_String_ {
        let no_gc = DisallowGarbageCollection::new();
        let dest = SeqTwoByteString::GetChars(intermediate.op_arrow().op_arrow(), no_gc);
        if !(*string).has_escape() {
            CopyChars_u16_u16(dest, (*this).chars_.offset((*string).start() as isize), (*string).length() as usize);
            return Handle_String_::new_SeqTwoByteString(intermediate);
        }
        Self::DecodeString_u16(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle_String_::new_SeqTwoByteString(intermediate);
        }
        let data = Vector_const_u16::new_u16_ptr(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u16(data, DirectHandle_String_::new_String_(hint)) {
            return hint;
        }
        Factory::InternalizeString_SeqTwoByteString(Self::factory(this), intermediate)
    }
}

impl JsonParser_u8 {
    pub unsafe fn MakeString(this: *mut Self, string: *const JsonString, hint: Handle_String_) -> Handle_String_ {
        if (*string).length() == 0 {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Self::factory(this) as *mut FactoryBase_Factory
            ));
        }
        if (*string).length() == 1 {
            let mut first_char: u16 = 0;
            if !(*string).has_escape() {
                first_char = *(*this).chars_.offset((*string).start() as isize) as u16;
            } else {
                Self::DecodeString_u16(this, &raw mut first_char, (*string).start(), 1);
            }
            return FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Self::factory(this) as *mut FactoryBase_Factory,
                first_char,
            );
        }
        if !(*string).has_escape() {
            let mut should_internalize: bool = (*string).internalize();
            // For non-escaped strings, try to internalize the following candidates:
            // 1. Property keys (string.internalize() is true in that case).
            // 2. Short one-byte strings. If we have a budget for heuristic,
            //    we can consider inserting them. Otherwise, at least try to reuse
            //    existing internalized strings without inserting new ones.
            let kMaxInternalizedStringValueLength: i32 = 10;
            if !should_internalize
                && size_of::<u8>() == 1
                && (*string).length() < kMaxInternalizedStringValueLength as u32
            {
                if (*this).remaining_heuristic_internalizations_ > 0 {
                    (*this).remaining_heuristic_internalizations_ =
                        (*this).remaining_heuristic_internalizations_.wrapping_sub(1);
                    should_internalize = true;
                } else if (*this).chars_may_relocate_ {
                    let mut key = rt::room!(SeqOneByteSubStringKey);
                    SeqOneByteSubStringKey::ctor(
                        &raw mut key,
                        (*this).isolate_,
                        DirectHandle_SeqOneByteString::new_SeqOneByteString(Cast_SeqOneByteString_String__Handle(
                            (*this).source_,
                            SourceLocation::CurrentIfDebug(),
                        )),
                        (*string).start() as i32,
                        (*string).length() as i32,
                    );
                    let mut existing = StringTable::TryLookupKey_SeqOneByteSubStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        &raw mut key,
                    );
                    if existing.to_bool() {
                        return Handle_String_::new_InternalizedString(handle_InternalizedString(
                            (*optional_DirectHandle_InternalizedString::value(&raw mut existing)).op_deref(),
                            (*this).isolate_,
                        ));
                    }
                } else {
                    let chars = Vector_const_u8::new_u8_ptr(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    let mut key = rt::room!(OneByteStringKey);
                    OneByteStringKey::ctor(&raw mut key, chars, HashSeed::new_Isolate_ptr((*this).isolate_));
                    let mut existing = StringTable::TryLookupKey_OneByteStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        &raw mut key,
                    );
                    if existing.to_bool() {
                        return Handle_String_::new_InternalizedString(handle_InternalizedString(
                            (*optional_DirectHandle_InternalizedString::value(&raw mut existing)).op_deref(),
                            (*this).isolate_,
                        ));
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = Vector_const_u8::new_u8_ptr(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    if Matches_u8(data, DirectHandle_String_::new_String_(hint)) {
                        return hint;
                    }
                }
                if (*this).chars_may_relocate_ {
                    return Factory::InternalizeSubString_SeqOneByteString_Handle(
                        Self::factory(this),
                        Cast_SeqOneByteString_String__Handle((*this).source_, SourceLocation::CurrentIfDebug()),
                        (*string).start(),
                        (*string).length(),
                    );
                }
                let chars = Vector_const_u8::new_u8_ptr(
                    (*this).chars_.offset((*string).start() as isize),
                    (*string).length() as usize,
                );
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString_Vector_const_u8(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    chars,
                ));
            }
        }
        if if size_of::<u8>() == 1 {
            !(*string).needs_conversion() as isize
        } else {
            (*string).needs_conversion() as isize
        } != 0
        {
            let intermediate: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
                Self::factory(this) as *mut FactoryBase_Factory,
                (*string).length(),
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            return Self::DecodeString_SeqOneByteString(this, string, intermediate, hint);
        }
        let intermediate: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawTwoByteString(
            Self::factory(this) as *mut FactoryBase_Factory,
            (*string).length(),
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        Self::DecodeString_SeqTwoByteString(this, string, intermediate, hint)
    }
}

impl JsonParser_u16 {
    pub unsafe fn MakeString(this: *mut Self, string: *const JsonString, hint: Handle_String_) -> Handle_String_ {
        if (*string).length() == 0 {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Self::factory(this) as *mut FactoryBase_Factory
            ));
        }
        if (*string).length() == 1 {
            let mut first_char: u16 = 0;
            if !(*string).has_escape() {
                first_char = *(*this).chars_.offset((*string).start() as isize);
            } else {
                Self::DecodeString_u16(this, &raw mut first_char, (*string).start(), 1);
            }
            return FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Self::factory(this) as *mut FactoryBase_Factory,
                first_char,
            );
        }
        if !(*string).has_escape() {
            let mut should_internalize: bool = (*string).internalize();
            // For non-escaped strings, try to internalize the following candidates:
            // 1. Property keys (string.internalize() is true in that case).
            // 2. Short one-byte strings. If we have a budget for heuristic,
            //    we can consider inserting them. Otherwise, at least try to reuse
            //    existing internalized strings without inserting new ones.
            let kMaxInternalizedStringValueLength: i32 = 10;
            if !should_internalize
                && size_of::<u16>() == 1
                && (*string).length() < kMaxInternalizedStringValueLength as u32
            {
                if (*this).remaining_heuristic_internalizations_ > 0 {
                    (*this).remaining_heuristic_internalizations_ =
                        (*this).remaining_heuristic_internalizations_.wrapping_sub(1);
                    should_internalize = true;
                } else if (*this).chars_may_relocate_ {
                    let mut key = rt::room!(SeqOneByteSubStringKey);
                    SeqOneByteSubStringKey::ctor(
                        &raw mut key,
                        (*this).isolate_,
                        DirectHandle_SeqOneByteString::new_SeqOneByteString(Cast_SeqOneByteString_String__Handle(
                            (*this).source_,
                            SourceLocation::CurrentIfDebug(),
                        )),
                        (*string).start() as i32,
                        (*string).length() as i32,
                    );
                    let mut existing = StringTable::TryLookupKey_SeqOneByteSubStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        &raw mut key,
                    );
                    if existing.to_bool() {
                        return Handle_String_::new_InternalizedString(handle_InternalizedString(
                            (*optional_DirectHandle_InternalizedString::value(&raw mut existing)).op_deref(),
                            (*this).isolate_,
                        ));
                    }
                } else {
                    let chars = Vector_const_u16::new_u16_ptr(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    let mut key = rt::room!(TwoByteStringKey);
                    TwoByteStringKey::ctor(&raw mut key, chars, HashSeed::new_Isolate_ptr((*this).isolate_));
                    let mut existing = StringTable::TryLookupKey_TwoByteStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        &raw mut key,
                    );
                    if existing.to_bool() {
                        return Handle_String_::new_InternalizedString(handle_InternalizedString(
                            (*optional_DirectHandle_InternalizedString::value(&raw mut existing)).op_deref(),
                            (*this).isolate_,
                        ));
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = Vector_const_u16::new_u16_ptr(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    if Matches_u16(data, DirectHandle_String_::new_String_(hint)) {
                        return hint;
                    }
                }
                if (*this).chars_may_relocate_ {
                    return Factory::InternalizeSubString_SeqTwoByteString_Handle(
                        Self::factory(this),
                        Cast_SeqTwoByteString_String__Handle((*this).source_, SourceLocation::CurrentIfDebug()),
                        (*string).start(),
                        (*string).length(),
                    );
                }
                let chars = Vector_const_u16::new_u16_ptr(
                    (*this).chars_.offset((*string).start() as isize),
                    (*string).length() as usize,
                );
                return Handle_String_::new_InternalizedString(
                    FactoryBase_Factory::InternalizeString_Vector_const_u16(
                        Self::factory(this) as *mut FactoryBase_Factory,
                        chars,
                    ),
                );
            }
        }
        if if size_of::<u16>() == 1 {
            !(*string).needs_conversion() as isize
        } else {
            (*string).needs_conversion() as isize
        } != 0
        {
            let intermediate: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
                Self::factory(this) as *mut FactoryBase_Factory,
                (*string).length(),
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            return Self::DecodeString_SeqOneByteString(this, string, intermediate, hint);
        }
        let intermediate: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawTwoByteString(
            Self::factory(this) as *mut FactoryBase_Factory,
            (*string).length(),
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        Self::DecodeString_SeqTwoByteString(this, string, intermediate, hint)
    }
}

impl JsonParser_u8 {
    pub unsafe fn DecodeString_u8(this: *mut Self, mut sink: *mut u8, start: u32, mut length: u32) {
        let mut cursor: *const u8 = (*this).chars_.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find_const_u8_ptr_i8(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_const_u8_ptr_usize_u8_ptr_0(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match GetEscapeKind(*(character_json_scan_flags.p() as *const u8).offset(*cursor as isize)) {
                escape_kind::kSelf => {
                    let v_1 = sink;
                    sink = v_1.add(1);
                    *v_1 = *cursor;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kBackspace => {
                    let v_2 = sink;
                    sink = v_2.add(1);
                    *v_2 = 8;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kTab => {
                    let v_3 = sink;
                    sink = v_3.add(1);
                    *v_3 = 9;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kNewLine => {
                    let v_4 = sink;
                    sink = v_4.add(1);
                    *v_4 = b'\n';
                    length = length.wrapping_sub(1);
                }
                escape_kind::kFormFeed => {
                    let v_5 = sink;
                    sink = v_5.add(1);
                    *v_5 = 12;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kCarriageReturn => {
                    let v_6 = sink;
                    sink = v_6.add(1);
                    *v_6 = 13;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kUnicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(HexValue(*cursor as u32) as u32);
                    }
                    if value <= Utf16::kMaxNonSurrogateCharCode {
                        let v_7 = sink;
                        sink = v_7.add(1);
                        *v_7 = value as u8;
                        length = length.wrapping_sub(1);
                    } else {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpGEImpl_u32_i32(length, 2);
                        rt::check!(_cmp, V8_Fatal, c"length >= 2");
                        let v_8 = sink;
                        sink = v_8.add(1);
                        *v_8 = Utf16::LeadSurrogate(value) as u8;
                        let v_9 = sink;
                        sink = v_9.add(1);
                        *v_9 = Utf16::TrailSurrogate(value) as u8;
                        length = length.wrapping_sub(2);
                    }
                }
                escape_kind::kIllegal => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            cursor = cursor.add(1);
        }
    }

    pub unsafe fn DecodeString_u16(this: *mut Self, mut sink: *mut u16, start: u32, mut length: u32) {
        let mut cursor: *const u8 = (*this).chars_.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find_const_u8_ptr_i8(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_const_u8_ptr_usize_u16_ptr_0(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match GetEscapeKind(*(character_json_scan_flags.p() as *const u8).offset(*cursor as isize)) {
                escape_kind::kSelf => {
                    let v_1 = sink;
                    sink = v_1.add(1);
                    *v_1 = *cursor as u16;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kBackspace => {
                    let v_2 = sink;
                    sink = v_2.add(1);
                    *v_2 = 8;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kTab => {
                    let v_3 = sink;
                    sink = v_3.add(1);
                    *v_3 = 9;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kNewLine => {
                    let v_4 = sink;
                    sink = v_4.add(1);
                    *v_4 = b'\n' as u16;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kFormFeed => {
                    let v_5 = sink;
                    sink = v_5.add(1);
                    *v_5 = 12;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kCarriageReturn => {
                    let v_6 = sink;
                    sink = v_6.add(1);
                    *v_6 = 13;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kUnicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(HexValue(*cursor as u32) as u32);
                    }
                    if value <= Utf16::kMaxNonSurrogateCharCode {
                        let v_7 = sink;
                        sink = v_7.add(1);
                        *v_7 = value as u16;
                        length = length.wrapping_sub(1);
                    } else {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpGEImpl_u32_i32(length, 2);
                        rt::check!(_cmp, V8_Fatal, c"length >= 2");
                        let v_8 = sink;
                        sink = v_8.add(1);
                        *v_8 = Utf16::LeadSurrogate(value);
                        let v_9 = sink;
                        sink = v_9.add(1);
                        *v_9 = Utf16::TrailSurrogate(value);
                        length = length.wrapping_sub(2);
                    }
                }
                escape_kind::kIllegal => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            cursor = cursor.add(1);
        }
    }
}

impl JsonParser_u16 {
    pub unsafe fn DecodeString_u8(this: *mut Self, mut sink: *mut u8, start: u32, mut length: u32) {
        let mut cursor: *const u16 = (*this).chars_.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find_const_u16_ptr_i8(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_const_u16_ptr_usize_u8_ptr_0(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match GetEscapeKind(*(character_json_scan_flags.p() as *const u8).offset(*cursor as isize)) {
                escape_kind::kSelf => {
                    let v_1 = sink;
                    sink = v_1.add(1);
                    *v_1 = *cursor as u8;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kBackspace => {
                    let v_2 = sink;
                    sink = v_2.add(1);
                    *v_2 = 8;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kTab => {
                    let v_3 = sink;
                    sink = v_3.add(1);
                    *v_3 = 9;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kNewLine => {
                    let v_4 = sink;
                    sink = v_4.add(1);
                    *v_4 = b'\n';
                    length = length.wrapping_sub(1);
                }
                escape_kind::kFormFeed => {
                    let v_5 = sink;
                    sink = v_5.add(1);
                    *v_5 = 12;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kCarriageReturn => {
                    let v_6 = sink;
                    sink = v_6.add(1);
                    *v_6 = 13;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kUnicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(HexValue(*cursor as u32) as u32);
                    }
                    if value <= Utf16::kMaxNonSurrogateCharCode {
                        let v_7 = sink;
                        sink = v_7.add(1);
                        *v_7 = value as u8;
                        length = length.wrapping_sub(1);
                    } else {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpGEImpl_u32_i32(length, 2);
                        rt::check!(_cmp, V8_Fatal, c"length >= 2");
                        let v_8 = sink;
                        sink = v_8.add(1);
                        *v_8 = Utf16::LeadSurrogate(value) as u8;
                        let v_9 = sink;
                        sink = v_9.add(1);
                        *v_9 = Utf16::TrailSurrogate(value) as u8;
                        length = length.wrapping_sub(2);
                    }
                }
                escape_kind::kIllegal => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            cursor = cursor.add(1);
        }
    }

    pub unsafe fn DecodeString_u16(this: *mut Self, mut sink: *mut u16, start: u32, mut length: u32) {
        let mut cursor: *const u16 = (*this).chars_.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find_const_u16_ptr_i8(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_const_u16_ptr_usize_u16_ptr_0(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match GetEscapeKind(*(character_json_scan_flags.p() as *const u8).offset(*cursor as isize)) {
                escape_kind::kSelf => {
                    let v_1 = sink;
                    sink = v_1.add(1);
                    *v_1 = *cursor;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kBackspace => {
                    let v_2 = sink;
                    sink = v_2.add(1);
                    *v_2 = 8;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kTab => {
                    let v_3 = sink;
                    sink = v_3.add(1);
                    *v_3 = 9;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kNewLine => {
                    let v_4 = sink;
                    sink = v_4.add(1);
                    *v_4 = b'\n' as u16;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kFormFeed => {
                    let v_5 = sink;
                    sink = v_5.add(1);
                    *v_5 = 12;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kCarriageReturn => {
                    let v_6 = sink;
                    sink = v_6.add(1);
                    *v_6 = 13;
                    length = length.wrapping_sub(1);
                }
                escape_kind::kUnicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(HexValue(*cursor as u32) as u32);
                    }
                    if value <= Utf16::kMaxNonSurrogateCharCode {
                        let v_7 = sink;
                        sink = v_7.add(1);
                        *v_7 = value as u16;
                        length = length.wrapping_sub(1);
                    } else {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpGEImpl_u32_i32(length, 2);
                        rt::check!(_cmp, V8_Fatal, c"length >= 2");
                        let v_8 = sink;
                        sink = v_8.add(1);
                        *v_8 = Utf16::LeadSurrogate(value);
                        let v_9 = sink;
                        sink = v_9.add(1);
                        *v_9 = Utf16::TrailSurrogate(value);
                        length = length.wrapping_sub(2);
                    }
                }
                escape_kind::kIllegal => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            cursor = cursor.add(1);
        }
    }
}

impl JsonParser_u8 {
    pub unsafe fn ScanJsonString(this: *mut Self, needs_internalization: bool) -> JsonString {
        let start = Self::position(this);
        let mut offset = start;
        let mut has_escape: bool = false;
        let mut bits: u32 = 0;
        // SIMD constants for string scanning, hoisted out of the loop.
        let tag = rt::room!(Simd_u8_16_0);
        let stride: usize = 16;
        let mask_0x20 = Set_Simd_u8_16_0(tag, 0x20);
        let mask_quote = Set_Simd_u8_16_0(tag, b'"');
        let mask_backslash = Set_Simd_u8_16_0(tag, 92);
        loop {
            // For one-byte strings, or two-byte strings already known to contain a
            // non-Latin1 character (bits > 0xff), scan for '"', '\', or control chars.
            if size_of::<u8>() == 1 || bits > Latin1::kMaxChar as u32 {
                'outer: while (*this).cursor_.add(stride.wrapping_sub(1)) < (*this).end_ {
                    'next: {
                        let input = LoadU_Simd_u8_16_0(tag, (*this).cursor_);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = Or_u8_16_Mask128_u8_16(
                            Or_u8_16_Mask128_u8_16(
                                Lt_Vec128_u8_16(input, mask_0x20),
                                Eq_Vec128_u8_16(input, mask_quote),
                            ),
                            Eq_Vec128_u8_16(input, mask_backslash),
                        );
                        if AllFalse_Simd_u8_16_0(tag, result) {
                            break 'next;
                        }
                        (*this).cursor_ = (*this).cursor_.add(FindKnownFirstTrue_Simd_u8_16_0(tag, result));
                        break 'outer;
                    }
                    (*this).cursor_ = (*this).cursor_.add(stride);
                }
            }
            // Scalar fallback for remaining tail characters after the last full SIMD
            // block. When the SIMD loop found a match, *cursor_ is already a special
            // character and this immediately breaks.
            while (*this).cursor_ < (*this).end_ {
                let c = *(*this).cursor_;
                if MayTerminateJsonString(*(character_json_scan_flags.p() as *const u8).offset(c as isize)) {
                    break;
                }
                (*this).cursor_ = (*this).cursor_.add(1);
            }
            if Self::is_at_end(this) {
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseUnterminatedString),
                );
                break;
            }
            if *(*this).cursor_ == b'"' {
                let end = Self::position(this);
                Self::advance(this);
                let length: u32 = end.wrapping_sub(offset);
                let convert: bool =
                    if size_of::<u8>() == 1 { bits > Latin1::kMaxChar as u32 } else { bits <= Latin1::kMaxChar as u32 };
                return JsonString::new_u32_u32_bool_bool_bool(
                    start,
                    length,
                    convert,
                    needs_internalization,
                    has_escape,
                );
            }
            if *(*this).cursor_ == 92 {
                has_escape = true;
                let c = Self::NextCharacter(this);
                if !IsInRange_u32_i32(c, 0, Latin1::kMaxChar as i32) {
                    Self::ReportUnexpectedCharacter(this, c);
                    break;
                }
                match GetEscapeKind(*(character_json_scan_flags.p() as *const u8).offset(c as isize)) {
                    escape_kind::kSelf
                    | escape_kind::kBackspace
                    | escape_kind::kTab
                    | escape_kind::kNewLine
                    | escape_kind::kFormFeed
                    | escape_kind::kCarriageReturn => {
                        offset = offset.wrapping_add(1);
                    }
                    escape_kind::kUnicode => {
                        let value = Self::ScanUnicodeCharacter(this);
                        if value == Self::kInvalidUnicodeCharacter {
                            Self::ReportUnexpectedToken(
                                this,
                                json_token::ILLEGAL,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseBadUnicodeEscape,
                                ),
                            );
                            return JsonString::new();
                        }
                        bits |= value;
                        // \uXXXX results in either 1 or 2 Utf16 characters, depending on
                        // whether the decoded value requires a surrogate pair.
                        offset = offset
                            .wrapping_add(5i32.wrapping_sub((value > Utf16::kMaxNonSurrogateCharCode) as i32) as u32);
                    }
                    escape_kind::kIllegal => {
                        Self::ReportUnexpectedToken(
                            this,
                            json_token::ILLEGAL,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseBadEscapedCharacter,
                            ),
                        );
                        return JsonString::new();
                    }
                    _ => {}
                }
                Self::advance(this);
                continue;
            }
            Self::ReportUnexpectedToken(
                this,
                json_token::ILLEGAL,
                optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }
}

impl JsonParser_u16 {
    pub unsafe fn ScanJsonString(this: *mut Self, needs_internalization: bool) -> JsonString {
        let start = Self::position(this);
        let mut offset = start;
        let mut has_escape: bool = false;
        let mut bits: u32 = 0;
        // SIMD constants for string scanning, hoisted out of the loop.
        let tag = rt::room!(Simd_u16_8_0);
        let stride: usize = 8;
        let mask_0x20 = Set_Simd_u16_8_0(tag, 0x20);
        let mask_quote = Set_Simd_u16_8_0(tag, b'"' as u16);
        let mask_backslash = Set_Simd_u16_8_0(tag, 92);
        let mask_0xff = Set_Simd_u16_8_0(tag, Latin1::kMaxChar);
        loop {
            // While all characters seen so far are Latin1 (<= 0xff), also check for
            // characters > 0xff so `bits` tracks whether the string can be one-byte
            // converted.
            if bits <= Latin1::kMaxChar as u32 {
                'outer: while (*this).cursor_.add(stride.wrapping_sub(1)) < (*this).end_ {
                    'next: {
                        let input = LoadU_Simd_u16_8_0(tag, (*this).cursor_);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = Or_u16_8_Mask128_u16_8(
                            Or_u16_8_Mask128_u16_8(
                                Lt_Vec128_u16_8(input, mask_0x20),
                                Eq_Vec128_u16_8(input, mask_quote),
                            ),
                            Or_u16_8_Mask128_u16_8(
                                Eq_Vec128_u16_8(input, mask_backslash),
                                Gt_Vec128_u16_8(input, mask_0xff),
                            ),
                        );
                        if AllFalse_Simd_u16_8_0(tag, result) {
                            break 'next;
                        }
                        (*this).cursor_ = (*this).cursor_.add(FindKnownFirstTrue_Simd_u16_8_0(tag, result));
                        break 'outer;
                    }
                    (*this).cursor_ = (*this).cursor_.add(stride);
                }
                if (*this).cursor_ < (*this).end_ && *(*this).cursor_ > Latin1::kMaxChar {
                    bits |= *(*this).cursor_ as u32;
                    (*this).cursor_ = (*this).cursor_.add(1);
                }
            }
            // For one-byte strings, or two-byte strings already known to contain a
            // non-Latin1 character (bits > 0xff), scan for '"', '\', or control chars.
            if size_of::<u16>() == 1 || bits > Latin1::kMaxChar as u32 {
                'outer: while (*this).cursor_.add(stride.wrapping_sub(1)) < (*this).end_ {
                    'next: {
                        let input = LoadU_Simd_u16_8_0(tag, (*this).cursor_);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = Or_u16_8_Mask128_u16_8(
                            Or_u16_8_Mask128_u16_8(
                                Lt_Vec128_u16_8(input, mask_0x20),
                                Eq_Vec128_u16_8(input, mask_quote),
                            ),
                            Eq_Vec128_u16_8(input, mask_backslash),
                        );
                        if AllFalse_Simd_u16_8_0(tag, result) {
                            break 'next;
                        }
                        (*this).cursor_ = (*this).cursor_.add(FindKnownFirstTrue_Simd_u16_8_0(tag, result));
                        break 'outer;
                    }
                    (*this).cursor_ = (*this).cursor_.add(stride);
                }
            }
            // Scalar fallback for remaining tail characters after the last full SIMD
            // block. When the SIMD loop found a match, *cursor_ is already a special
            // character and this immediately breaks.
            'outer: while (*this).cursor_ < (*this).end_ {
                'next: {
                    let c = *(*this).cursor_;
                    if c > Latin1::kMaxChar {
                        bits |= c as u32;
                        break 'next;
                    }
                    if MayTerminateJsonString(*(character_json_scan_flags.p() as *const u8).offset(c as isize)) {
                        break 'outer;
                    }
                }
                (*this).cursor_ = (*this).cursor_.add(1);
            }
            if Self::is_at_end(this) {
                Self::ReportUnexpectedToken(
                    this,
                    json_token::ILLEGAL,
                    optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseUnterminatedString),
                );
                break;
            }
            if *(*this).cursor_ == b'"' as u16 {
                let end = Self::position(this);
                Self::advance(this);
                let length: u32 = end.wrapping_sub(offset);
                let convert: bool = if size_of::<u16>() == 1 {
                    bits > Latin1::kMaxChar as u32
                } else {
                    bits <= Latin1::kMaxChar as u32
                };
                return JsonString::new_u32_u32_bool_bool_bool(
                    start,
                    length,
                    convert,
                    needs_internalization,
                    has_escape,
                );
            }
            if *(*this).cursor_ == 92 {
                has_escape = true;
                let c = Self::NextCharacter(this);
                if !IsInRange_u32_i32(c, 0, Latin1::kMaxChar as i32) {
                    Self::ReportUnexpectedCharacter(this, c);
                    break;
                }
                match GetEscapeKind(*(character_json_scan_flags.p() as *const u8).offset(c as isize)) {
                    escape_kind::kSelf
                    | escape_kind::kBackspace
                    | escape_kind::kTab
                    | escape_kind::kNewLine
                    | escape_kind::kFormFeed
                    | escape_kind::kCarriageReturn => {
                        offset = offset.wrapping_add(1);
                    }
                    escape_kind::kUnicode => {
                        let value = Self::ScanUnicodeCharacter(this);
                        if value == Self::kInvalidUnicodeCharacter {
                            Self::ReportUnexpectedToken(
                                this,
                                json_token::ILLEGAL,
                                optional_MessageTemplate::new_MessageTemplate_0(
                                    message_template::kJsonParseBadUnicodeEscape,
                                ),
                            );
                            return JsonString::new();
                        }
                        bits |= value;
                        // \uXXXX results in either 1 or 2 Utf16 characters, depending on
                        // whether the decoded value requires a surrogate pair.
                        offset = offset
                            .wrapping_add(5i32.wrapping_sub((value > Utf16::kMaxNonSurrogateCharCode) as i32) as u32);
                    }
                    escape_kind::kIllegal => {
                        Self::ReportUnexpectedToken(
                            this,
                            json_token::ILLEGAL,
                            optional_MessageTemplate::new_MessageTemplate_0(
                                message_template::kJsonParseBadEscapedCharacter,
                            ),
                        );
                        return JsonString::new();
                    }
                    _ => {}
                }
                Self::advance(this);
                continue;
            }
            Self::ReportUnexpectedToken(
                this,
                json_token::ILLEGAL,
                optional_MessageTemplate::new_MessageTemplate_0(message_template::kJsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }
}

impl JsonParser_u8 {
    pub unsafe fn Parse(
        isolate: *mut Isolate,
        source: Handle_String_,
        reviver: Handle_Object,
        script_details: optional_ScriptDetails,
    ) -> MaybeHandle_Object {
        let _high_throughput_scope = rt::scoped(HighAllocationThroughputScope::new(V8::GetCurrentPlatform()));
        let mut collect_source_strings = IsCallable(reviver.op_deref());
        if IsJSFunction(reviver.op_deref()) {
            let reviver_sfi = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                JSFunction::shared(
                    Cast_JSFunction_Object_Tagged(reviver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            );
            if SharedFunctionInfo::CanOnlyAccessFixedFormalParameters(reviver_sfi.op_arrow().op_arrow())
                && SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
                    reviver_sfi.op_arrow().op_arrow(),
                ) < 3
            {
                // The reviver function has only one or two arguments, so we don't need
                // to collect the information on the source for each primitive value.
                //
                // Note that on the first run, we don't get here because the optimizers
                // have not set enough information on the shared function info.  So we
                // will do the slow JSON parsing initially until the compiler has
                // optimized more.
                collect_source_strings = false;
            }
        }
        let mut result = Handle_Object::new();
        let mut val_node = MaybeHandle_Object::new();
        {
            rt::large!(parser, Self);
            Self::ctor(parser, isolate, source, script_details);
            let _parser = rt::guard(parser);
            if !Self::ParseJson(parser, collect_source_strings).To_Object(&raw mut result) {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            val_node = (*parser).parsed_val_node_;
            if (*v8_flags.p()).trace_json_parse_internalization.to_bool() {
                PrintF(c"[JSON.parse internalization] source length=%d remaining budget for heuristic-based string internalization=%u\n".as_ptr(), rt::va!(String_::length(source.op_arrow().op_arrow()), (*parser).remaining_heuristic_internalizations_));
            }
        }
        if IsCallable(reviver.op_deref()) {
            return JsonParseInternalizer::Internalize(
                isolate,
                DirectHandle_Object::new_Object(result),
                reviver,
                source,
                val_node,
                collect_source_strings,
            );
        }
        MaybeHandle_Object::new_Object(result)
    }
}

impl JsonParser_u16 {
    pub unsafe fn Parse(
        isolate: *mut Isolate,
        source: Handle_String_,
        reviver: Handle_Object,
        script_details: optional_ScriptDetails,
    ) -> MaybeHandle_Object {
        let _high_throughput_scope = rt::scoped(HighAllocationThroughputScope::new(V8::GetCurrentPlatform()));
        let mut collect_source_strings = IsCallable(reviver.op_deref());
        if IsJSFunction(reviver.op_deref()) {
            let reviver_sfi = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                JSFunction::shared(
                    Cast_JSFunction_Object_Tagged(reviver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            );
            if SharedFunctionInfo::CanOnlyAccessFixedFormalParameters(reviver_sfi.op_arrow().op_arrow())
                && SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
                    reviver_sfi.op_arrow().op_arrow(),
                ) < 3
            {
                // The reviver function has only one or two arguments, so we don't need
                // to collect the information on the source for each primitive value.
                //
                // Note that on the first run, we don't get here because the optimizers
                // have not set enough information on the shared function info.  So we
                // will do the slow JSON parsing initially until the compiler has
                // optimized more.
                collect_source_strings = false;
            }
        }
        let mut result = Handle_Object::new();
        let mut val_node = MaybeHandle_Object::new();
        {
            rt::large!(parser, Self);
            Self::ctor(parser, isolate, source, script_details);
            let _parser = rt::guard(parser);
            if !Self::ParseJson(parser, collect_source_strings).To_Object(&raw mut result) {
                return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            val_node = (*parser).parsed_val_node_;
            if (*v8_flags.p()).trace_json_parse_internalization.to_bool() {
                PrintF(c"[JSON.parse internalization] source length=%d remaining budget for heuristic-based string internalization=%u\n".as_ptr(), rt::va!(String_::length(source.op_arrow().op_arrow()), (*parser).remaining_heuristic_internalizations_));
            }
        }
        if IsCallable(reviver.op_deref()) {
            return JsonParseInternalizer::Internalize(
                isolate,
                DirectHandle_Object::new_Object(result),
                reviver,
                source,
                val_node,
                collect_source_strings,
            );
        }
        MaybeHandle_Object::new_Object(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonString {
    pub start_: u32,
    pub length_: u32,
    pub bits: u8,
}

impl JsonString {
    #[inline(always)]
    pub unsafe fn index_(&self) -> *mut u32 { &raw const *self as *mut u32 }

    #[inline(always)]
    pub unsafe fn needs_conversion_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_needs_conversion_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn internalize_(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_internalize_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_escape_(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_escape_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn is_index_(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_index_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 3, 1, value as u8) }
}

impl JsonString {
    #[inline]
    pub unsafe fn new() -> Self { Self { start_: 0, length_: 0, bits: 0 } }

    #[inline]
    pub unsafe fn new_u32(index: u32) -> Self {
        let mut this = Self { start_: 0, length_: 0, bits: 0 };
        *this.index_() = index;
        this.set_is_index_(true);
        this
    }

    #[inline]
    pub unsafe fn new_u32_u32_bool_bool_bool(
        start: u32,
        length: u32,
        needs_conversion: bool,
        internalize: bool,
        has_escape: bool,
    ) -> Self {
        let mut this = Self { start_: start, length_: length, bits: 0 };
        this.set_needs_conversion_(needs_conversion);
        this.set_internalize_(internalize);
        this.set_has_escape_(has_escape);
        this
    }

    #[inline]
    pub unsafe fn internalize(self) -> bool { self.internalize_() }

    #[inline]
    pub unsafe fn needs_conversion(self) -> bool { self.needs_conversion_() }

    #[inline]
    pub unsafe fn has_escape(self) -> bool { self.has_escape_() }

    #[inline]
    pub unsafe fn start(self) -> u32 { self.start_ }

    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }

    #[inline]
    pub unsafe fn index(mut self) -> u32 { *self.index_() }

    #[inline]
    pub unsafe fn is_index(self) -> bool { self.is_index_() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonProperty {
    pub string: JsonString,
    pub value: Handle_Object,
}

impl JsonProperty {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { string: JsonString::new(), value: Handle_Object::new() };
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn new_JsonString_ref(string: JsonString) -> Self { Self { string, value: Handle_Object::new() } }

    #[inline]
    pub unsafe fn new_JsonString_ref_Handle_Object(string: JsonString, value: Handle_Object) -> Self {
        Self { string, value }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParseInternalizer {
    pub isolate_: *mut Isolate,
    pub reviver_: Handle_JSReceiver,
    pub source_: Handle_String_,
}

impl JsonParseInternalizer {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, reviver: Handle_JSReceiver, source: Handle_String_) -> Self {
        Self { isolate_: isolate, reviver_: reviver, source_: source }
    }
}

pub type JsonParseInternalizer_ReviverMode = u32;
impl JsonParseInternalizer {
    pub const kWithoutContext: JsonParseInternalizer_ReviverMode = 0;
    pub const kWithoutSource: JsonParseInternalizer_ReviverMode = 1;
    pub const kWithSource: JsonParseInternalizer_ReviverMode = 2;

    #[inline]
    pub unsafe fn NoSource(old_mode: JsonParseInternalizer_ReviverMode) -> JsonParseInternalizer_ReviverMode {
        if old_mode as i32 == Self::kWithSource as i32 {
            return Self::kWithoutSource;
        }
        old_mode
    }
}

pub type JsonToken = u8;
pub mod json_token {
    pub const NUMBER: u8 = 0;
    pub const STRING: u8 = 1;
    pub const LBRACE: u8 = 2;
    pub const RBRACE: u8 = 3;
    pub const LBRACK: u8 = 4;
    pub const RBRACK: u8 = 5;
    pub const TRUE_LITERAL: u8 = 6;
    pub const FALSE_LITERAL: u8 = 7;
    pub const NULL_LITERAL: u8 = 8;
    pub const WHITESPACE: u8 = 9;
    pub const COLON: u8 = 10;
    pub const COMMA: u8 = 11;
    pub const ILLEGAL: u8 = 12;
    pub const EOS: u8 = 13;
}

// Caches `JsonParser::cursor_` in a local variable during hot scanning loops
// and writes it back on exit. Because `LocalCursor` does not escape the
// function, Scalar Replacement of Aggregates (SROA) breaks the struct into
// scalar values and keeps `cursor_` in a register on the fast path.
//
// Updating `this->cursor_` directly forces memory loads and stores in the loop
// for two reasons:
// 1. Each fast-path step can bail out to cold helper methods on `this` that
//    read `this->cursor_`. Clang will not sink a memory store out of the hot
//    loop into those cold bailout paths (Partial Dead Store Elimination), so
//    updating `this->cursor_` directly writes to memory before every branch.
// 2. V8 builds with `-fno-strict-aliasing` and `this` escapes, so Clang cannot
//    prove that other writes in the loop (such as allocating a Handle or
//    pushing to `property_stack_`) do not alias `this->cursor_`.
//
// Helpers taking `LocalCursor&` must be `V8_INLINE` so `LocalCursor` stays in a
// register. Before calling a method that uses `this->cursor_` directly or may
// trigger GC (which updates `this->cursor_` if the input string moves), use
// `Suspend()` to write the local cursor back beforehand and reload it after, or
// `Release()` when exiting `LocalCursor`'s scope without using it again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalCursor_u8 {
    pub cursor_ref_: *mut *const u8,
    pub cursor_: *const u8,
}

impl rt::Destroy for LocalCursor_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor_u8) { LocalCursor_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalCursor_u16 {
    pub cursor_ref_: *mut *const u16,
    pub cursor_: *const u16,
}

impl rt::Destroy for LocalCursor_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor_u16) { LocalCursor_u16::dtor(this) }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut *const u8) -> Self { Self { cursor_ref_: cursor, cursor_: *cursor } }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut *const u16) -> Self { Self { cursor_ref_: cursor, cursor_: *cursor } }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).cursor_ref_.is_null() {
            *(*this).cursor_ref_ = (*this).cursor_;
        }
    }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).cursor_ref_.is_null() {
            *(*this).cursor_ref_ = (*this).cursor_;
        }
    }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn Flush(this: *mut Self) { *(*this).cursor_ref_ = (*this).cursor_; }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn Flush(this: *mut Self) { *(*this).cursor_ref_ = (*this).cursor_; }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn Reload(this: *mut Self) { (*this).cursor_ = *(*this).cursor_ref_; }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn Reload(this: *mut Self) { (*this).cursor_ = *(*this).cursor_ref_; }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) {
        Self::Flush(this);
        (*this).cursor_ref_ = std::ptr::null_mut::<*const u8>();
    }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) {
        Self::Flush(this);
        (*this).cursor_ref_ = std::ptr::null_mut::<*const u16>();
    }
}

// Flushes the local cursor to `JsonParser::cursor_` on construction and
// reloads it on destruction for calls that access `JsonParser::cursor_` or
// may trigger GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalCursor_u8_SuspendScope {
    pub cursor_: *mut LocalCursor_u8,
}

impl rt::Destroy for LocalCursor_u8_SuspendScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor_u8_SuspendScope) { LocalCursor_u8_SuspendScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalCursor_u16_SuspendScope {
    pub cursor_: *mut LocalCursor_u16,
}

impl rt::Destroy for LocalCursor_u16_SuspendScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor_u16_SuspendScope) { LocalCursor_u16_SuspendScope::dtor(this) }
}

impl LocalCursor_u8_SuspendScope {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut LocalCursor_u8) -> Self {
        let this = Self { cursor_: cursor };
        LocalCursor_u8::Flush(this.cursor_);
        this
    }
}

impl LocalCursor_u16_SuspendScope {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut LocalCursor_u16) -> Self {
        let this = Self { cursor_: cursor };
        LocalCursor_u16::Flush(this.cursor_);
        this
    }
}

impl LocalCursor_u8_SuspendScope {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { LocalCursor_u8::Reload((*this).cursor_); }
}

impl LocalCursor_u16_SuspendScope {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { LocalCursor_u16::Reload((*this).cursor_); }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn Suspend(ret: *mut LocalCursor_u8_SuspendScope, this: *mut Self) {
        *ret = LocalCursor_u8_SuspendScope::new(this);
    }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn Suspend(ret: *mut LocalCursor_u16_SuspendScope, this: *mut Self) {
        *ret = LocalCursor_u16_SuspendScope::new(this);
    }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).cursor_ = (*this).cursor_.add(1);
        this
    }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).cursor_ = (*this).cursor_.add(1);
        this
    }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> *const u8 {
        let v_1 = (*this).cursor_;
        (*this).cursor_ = v_1.add(1);
        v_1
    }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> *const u16 {
        let v_1 = (*this).cursor_;
        (*this).cursor_ = v_1.add(1);
        v_1
    }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn op_add_assign(this: *mut Self, n: isize) -> *mut Self {
        (*this).cursor_ = (*this).cursor_.offset(n);
        this
    }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn op_add_assign(this: *mut Self, n: isize) -> *mut Self {
        (*this).cursor_ = (*this).cursor_.offset(n);
        this
    }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> u8 { *(*this).cursor_ }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> u16 { *(*this).cursor_ }
}

impl LocalCursor_u8 {
    #[inline(always)]
    pub unsafe fn to_u8_ptr_ref(this: *mut Self) -> *mut *const u8 { &raw mut (*this).cursor_ }
}

impl LocalCursor_u16 {
    #[inline(always)]
    pub unsafe fn to_u16_ptr_ref(this: *mut Self) -> *mut *const u16 { &raw mut (*this).cursor_ }
}

// A json parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8 {
    pub isolate_: *mut Isolate,
    pub next_: JsonToken,
    // Indicates whether the bytes underneath source_ can relocate during GC.
    pub chars_may_relocate_: bool,
    pub object_constructor_: Handle_JSFunction,
    pub original_source_: Handle_String_,
    pub source_: Handle_String_,
    // Script details for error reporting. When provided, error Script
    // objects will use this information instead of inferring from the
    // stack frame.
    pub script_details_: optional_ScriptDetails,
    // The parsed value's source to be passed to the reviver, if the reviver is
    // callable.
    pub parsed_val_node_: MaybeHandle_Object,
    // Inline capacities sized to avoid heap reallocations on medium-sized JSON
    // arrays and objects (~100 elements) while keeping the stack-allocated
    // JsonParser modest (~2.5 KiB of inline buffers; JsonParser is not
    // instantiated recursively).
    pub element_stack_: SmallVector_Handle_Object_128,
    pub property_stack_: SmallVector_JsonProperty_32,
    pub double_elements_: SmallVector_f64_64,
    pub smi_elements_: SmallVector_i32_64,
    // Cached pointer to the raw chars in source. In case source is on-heap, we
    // register an UpdatePointers callback. For this reason, chars_, cursor_ and
    // end_ should never be locally cached across a possible allocation. The scope
    // in which we cache chars has to be guarded by a DisallowGarbageCollection
    // scope.
    pub cursor_: *const u8,
    pub end_: *const u8,
    pub chars_: *const u8,
    // Remaining budget for heuristic internalization of non-key, short one-byte
    // strings.
    pub remaining_heuristic_internalizations_: u32,
}

impl rt::Destroy for JsonParser_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_u8) { JsonParser_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16 {
    pub isolate_: *mut Isolate,
    pub next_: JsonToken,
    // Indicates whether the bytes underneath source_ can relocate during GC.
    pub chars_may_relocate_: bool,
    pub object_constructor_: Handle_JSFunction,
    pub original_source_: Handle_String_,
    pub source_: Handle_String_,
    // Script details for error reporting. When provided, error Script
    // objects will use this information instead of inferring from the
    // stack frame.
    pub script_details_: optional_ScriptDetails,
    // The parsed value's source to be passed to the reviver, if the reviver is
    // callable.
    pub parsed_val_node_: MaybeHandle_Object,
    // Inline capacities sized to avoid heap reallocations on medium-sized JSON
    // arrays and objects (~100 elements) while keeping the stack-allocated
    // JsonParser modest (~2.5 KiB of inline buffers; JsonParser is not
    // instantiated recursively).
    pub element_stack_: SmallVector_Handle_Object_128,
    pub property_stack_: SmallVector_JsonProperty_32,
    pub double_elements_: SmallVector_f64_64,
    pub smi_elements_: SmallVector_i32_64,
    // Cached pointer to the raw chars in source. In case source is on-heap, we
    // register an UpdatePointers callback. For this reason, chars_, cursor_ and
    // end_ should never be locally cached across a possible allocation. The scope
    // in which we cache chars has to be guarded by a DisallowGarbageCollection
    // scope.
    pub cursor_: *const u16,
    pub end_: *const u16,
    pub chars_: *const u16,
    // Remaining budget for heuristic internalization of non-key, short one-byte
    // strings.
    pub remaining_heuristic_internalizations_: u32,
}

impl rt::Destroy for JsonParser_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_u16) { JsonParser_u16::dtor(this) }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn CheckRawJson(isolate: *mut Isolate, source: Handle_String_) -> bool {
        rt::large_temp!(t_1, Self);
        Self::ctor(t_1.p(), isolate, source, optional_ScriptDetails::new_nullopt_t(nullopt));
        Self::ParseRawJson(t_1.live())
    }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn CheckRawJson(isolate: *mut Isolate, source: Handle_String_) -> bool {
        rt::large_temp!(t_1, Self);
        Self::ctor(t_1.p(), isolate, source, optional_ScriptDetails::new_nullopt_t(nullopt));
        Self::ParseRawJson(t_1.live())
    }
}

impl JsonParser_u8 {
    pub const kEndOfString: u32 = u32::MAX;
}

impl JsonParser_u16 {
    pub const kEndOfString: u32 = u32::MAX;
}

impl JsonParser_u8 {
    pub const kInvalidUnicodeCharacter: u32 = u32::MAX;
}

impl JsonParser_u16 {
    pub const kInvalidUnicodeCharacter: u32 = u32::MAX;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8_JsonContinuation {
    pub scope: HandleScope,
    pub max_index: u32,
    pub elements: u32,
    // True if ParseFastJsonObjectProperties matched all property keys against
    // the feedback map in exact sequence with no trailing properties. Used by
    // BuildJsonObject for direct layout allocation.
    pub fast_keys_matched: bool,
    pub type_and_index_: u32,
}

impl rt::Destroy for JsonParser_u8_JsonContinuation {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_u8_JsonContinuation) { JsonParser_u8_JsonContinuation::dtor(this) }
}

impl JsonParser_u8_JsonContinuation {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            scope: HandleScope::new_HandleScope_ref(&raw mut (*p1).scope),
            max_index: (*p1).max_index,
            elements: (*p1).elements,
            fast_keys_matched: (*p1).fast_keys_matched,
            type_and_index_: (*p1).type_and_index_,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        HandleScope::op_assign(&raw mut (*this).scope, &raw mut (*p1).scope);
        (*this).max_index = (*p1).max_index;
        (*this).elements = (*p1).elements;
        (*this).fast_keys_matched = (*p1).fast_keys_matched;
        (*this).type_and_index_ = (*p1).type_and_index_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandleScope::dtor(&raw mut (*this).scope); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16_JsonContinuation {
    pub scope: HandleScope,
    pub max_index: u32,
    pub elements: u32,
    // True if ParseFastJsonObjectProperties matched all property keys against
    // the feedback map in exact sequence with no trailing properties. Used by
    // BuildJsonObject for direct layout allocation.
    pub fast_keys_matched: bool,
    pub type_and_index_: u32,
}

impl rt::Destroy for JsonParser_u16_JsonContinuation {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_u16_JsonContinuation) { JsonParser_u16_JsonContinuation::dtor(this) }
}

impl JsonParser_u16_JsonContinuation {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            scope: HandleScope::new_HandleScope_ref(&raw mut (*p1).scope),
            max_index: (*p1).max_index,
            elements: (*p1).elements,
            fast_keys_matched: (*p1).fast_keys_matched,
            type_and_index_: (*p1).type_and_index_,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        HandleScope::op_assign(&raw mut (*this).scope, &raw mut (*p1).scope);
        (*this).max_index = (*p1).max_index;
        (*this).elements = (*p1).elements;
        (*this).fast_keys_matched = (*p1).fast_keys_matched;
        (*this).type_and_index_ = (*p1).type_and_index_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandleScope::dtor(&raw mut (*this).scope); }
}

pub type JsonParser_u8_JsonContinuation_Type = u8;
impl JsonParser_u8_JsonContinuation {
    pub const kReturn: JsonParser_u8_JsonContinuation_Type = 0;
    pub const kObjectProperty: JsonParser_u8_JsonContinuation_Type = 1;
    pub const kArrayElement: JsonParser_u8_JsonContinuation_Type = 2;
}

pub type JsonParser_u16_JsonContinuation_Type = u8;
impl JsonParser_u16_JsonContinuation {
    pub const kReturn: JsonParser_u16_JsonContinuation_Type = 0;
    pub const kObjectProperty: JsonParser_u16_JsonContinuation_Type = 1;
    pub const kArrayElement: JsonParser_u16_JsonContinuation_Type = 2;
}

impl JsonParser_u8_JsonContinuation {
    #[inline]
    pub unsafe fn new_Isolate_ptr(
        isolate: *mut Isolate,
        type_: JsonParser_u8_JsonContinuation_Type,
        index: usize,
    ) -> Self {
        Self {
            scope: HandleScope::new(isolate),
            max_index: 0,
            elements: 0,
            fast_keys_matched: false,
            type_and_index_: base_BitField_Type_0_2_93e35::encode(type_) | BitField_usize_2_30::encode(index),
        }
    }
}

impl JsonParser_u16_JsonContinuation {
    #[inline]
    pub unsafe fn new_Isolate_ptr(
        isolate: *mut Isolate,
        type_: JsonParser_u16_JsonContinuation_Type,
        index: usize,
    ) -> Self {
        Self {
            scope: HandleScope::new(isolate),
            max_index: 0,
            elements: 0,
            fast_keys_matched: false,
            type_and_index_: base_BitField_Type_0_2_48b36::encode(type_) | BitField_usize_2_30::encode(index),
        }
    }
}

impl JsonParser_u8_JsonContinuation {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> JsonParser_u8_JsonContinuation_Type {
        base_BitField_Type_0_2_93e35::decode((*this).type_and_index_)
    }
}

impl JsonParser_u16_JsonContinuation {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> JsonParser_u16_JsonContinuation_Type {
        base_BitField_Type_0_2_48b36::decode((*this).type_and_index_)
    }
}

impl JsonParser_u8_JsonContinuation {
    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: JsonParser_u8_JsonContinuation_Type) {
        (*this).type_and_index_ = base_BitField_Type_0_2_93e35::update((*this).type_and_index_, type_);
    }
}

impl JsonParser_u16_JsonContinuation {
    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: JsonParser_u16_JsonContinuation_Type) {
        (*this).type_and_index_ = base_BitField_Type_0_2_48b36::update((*this).type_and_index_, type_);
    }
}

impl JsonParser_u8_JsonContinuation {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize { BitField_usize_2_30::decode((*this).type_and_index_) }
}

impl JsonParser_u16_JsonContinuation {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize { BitField_usize_2_30::decode((*this).type_and_index_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u8_JsonContinuations {
    pub isolate_: *mut Isolate,
    pub stack_: __Cr_vector_JsonContinuation_2b669,
    pub cont_: JsonParser_u8_JsonContinuation,
}

impl rt::Destroy for JsonParser_u8_JsonContinuations {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_u8_JsonContinuations) { JsonParser_u8_JsonContinuations::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_u16_JsonContinuations {
    pub isolate_: *mut Isolate,
    pub stack_: __Cr_vector_JsonContinuation_f00d2,
    pub cont_: JsonParser_u16_JsonContinuation,
}

impl rt::Destroy for JsonParser_u16_JsonContinuations {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_u16_JsonContinuations) { JsonParser_u16_JsonContinuations::dtor(this) }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).stack_ = __Cr_vector_JsonContinuation_2b669::new();
        (*this).cont_ =
            JsonParser_u8_JsonContinuation::new_Isolate_ptr(isolate, JsonParser_u8_JsonContinuation::kReturn, 0);
        __Cr_vector_JsonContinuation_2b669::reserve(&raw mut (*this).stack_, 16);
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).stack_ = __Cr_vector_JsonContinuation_f00d2::new();
        (*this).cont_ =
            JsonParser_u16_JsonContinuation::new_Isolate_ptr(isolate, JsonParser_u16_JsonContinuation::kReturn, 0);
        __Cr_vector_JsonContinuation_f00d2::reserve(&raw mut (*this).stack_, 16);
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        while !__Cr_vector_JsonContinuation_2b669::empty(&raw const (*this).stack_) {
            Self::Pop(this);
        }
        JsonParser_u8_JsonContinuation::dtor(&raw mut (*this).cont_);
        __Cr_vector_JsonContinuation_2b669::dtor(&raw mut (*this).stack_);
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        while !__Cr_vector_JsonContinuation_f00d2::empty(&raw const (*this).stack_) {
            Self::Pop(this);
        }
        JsonParser_u16_JsonContinuation::dtor(&raw mut (*this).cont_);
        __Cr_vector_JsonContinuation_f00d2::dtor(&raw mut (*this).stack_);
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn New(this: *mut Self, type_: JsonParser_u8_JsonContinuation_Type, index: usize) {
        __Cr_vector_JsonContinuation_2b669::emplace_back_JsonContinuation(
            &raw mut (*this).stack_,
            &raw mut (*this).cont_,
        );
        JsonParser_u8_JsonContinuation::op_assign(
            &raw mut (*this).cont_,
            &mut rt::scoped(JsonParser_u8_JsonContinuation::new_Isolate_ptr((*this).isolate_, type_, index)).0,
        );
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn New(this: *mut Self, type_: JsonParser_u16_JsonContinuation_Type, index: usize) {
        __Cr_vector_JsonContinuation_f00d2::emplace_back_JsonContinuation(
            &raw mut (*this).stack_,
            &raw mut (*this).cont_,
        );
        JsonParser_u16_JsonContinuation::op_assign(
            &raw mut (*this).cont_,
            &mut rt::scoped(JsonParser_u16_JsonContinuation::new_Isolate_ptr((*this).isolate_, type_, index)).0,
        );
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn CloseAndEscape_Object(this: *mut Self, value: Handle_Object) -> Handle_Object {
        HandleScope::CloseAndEscape_Object_Handle(&raw mut (*this).cont_.scope, value)
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn CloseAndEscape_Object(this: *mut Self, value: Handle_Object) -> Handle_Object {
        HandleScope::CloseAndEscape_Object_Handle(&raw mut (*this).cont_.scope, value)
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn CloseAndEscape_Object_Object(
        this: *mut Self,
        value: Handle_Object,
        val_node: Handle_Object,
    ) -> pair_Handle_Object_Handle_Object {
        let raw_val_node: Tagged_Object = val_node.op_deref();
        let escaped_value = HandleScope::CloseAndEscape_Object_Handle(&raw mut (*this).cont_.scope, value);
        let escaped_val_node = HandleScope::CloseAndEscape_Object_Handle(
            &raw mut (*this).cont_.scope,
            handle_Object(raw_val_node, (*this).isolate_),
        );
        pair_Handle_Object_Handle_Object::new_12b9(escaped_value, escaped_val_node)
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn CloseAndEscape_Object_Object(
        this: *mut Self,
        value: Handle_Object,
        val_node: Handle_Object,
    ) -> pair_Handle_Object_Handle_Object {
        let raw_val_node: Tagged_Object = val_node.op_deref();
        let escaped_value = HandleScope::CloseAndEscape_Object_Handle(&raw mut (*this).cont_.scope, value);
        let escaped_val_node = HandleScope::CloseAndEscape_Object_Handle(
            &raw mut (*this).cont_.scope,
            handle_Object(raw_val_node, (*this).isolate_),
        );
        pair_Handle_Object_Handle_Object::new_12b9(escaped_value, escaped_val_node)
    }
}

impl JsonParser_u8_JsonContinuations {
    // Pops the current continuation (closing its HandleScope) and recreates the
    // handle(s) in the restored parent HandleScope. Using CloseAndEscape
    // followed by Pop would redundantly close the current HandleScope twice (or
    // three times when escaping two handles).
    #[inline]
    pub unsafe fn PopAndEscape_Object(this: *mut Self, value: Handle_Object) -> Handle_Object {
        let raw_value: Tagged_Object = value.op_deref();
        Self::Pop(this);
        handle_Object(raw_value, (*this).isolate_)
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn PopAndEscape_Object(this: *mut Self, value: Handle_Object) -> Handle_Object {
        let raw_value: Tagged_Object = value.op_deref();
        Self::Pop(this);
        handle_Object(raw_value, (*this).isolate_)
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn PopAndEscape_Object_FixedArray_DirectHandle(
        this: *mut Self,
        value: Handle_Object,
        val_node: DirectHandle_FixedArray,
    ) -> pair_Handle_Object_Handle_FixedArray {
        let raw_value: Tagged_Object = value.op_deref();
        let raw_val_node: Tagged_FixedArray = val_node.op_deref();
        Self::Pop(this);
        pair_Handle_Object_Handle_FixedArray::new_Handle_Object_0d96(
            handle_Object(raw_value, (*this).isolate_),
            handle_FixedArray(raw_val_node, (*this).isolate_),
        )
    }

    #[inline]
    pub unsafe fn PopAndEscape_Object_ObjectTwoHashTable_Handle(
        this: *mut Self,
        value: Handle_Object,
        val_node: Handle_ObjectTwoHashTable,
    ) -> pair_Handle_Object_aa96 {
        let raw_value: Tagged_Object = value.op_deref();
        let raw_val_node: Tagged_ObjectTwoHashTable = val_node.op_deref();
        Self::Pop(this);
        pair_Handle_Object_aa96::new_Handle_Object_5ffe(
            handle_Object(raw_value, (*this).isolate_),
            handle_ObjectTwoHashTable(raw_val_node, (*this).isolate_),
        )
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn PopAndEscape_Object_FixedArray_DirectHandle(
        this: *mut Self,
        value: Handle_Object,
        val_node: DirectHandle_FixedArray,
    ) -> pair_Handle_Object_Handle_FixedArray {
        let raw_value: Tagged_Object = value.op_deref();
        let raw_val_node: Tagged_FixedArray = val_node.op_deref();
        Self::Pop(this);
        pair_Handle_Object_Handle_FixedArray::new_Handle_Object_0d96(
            handle_Object(raw_value, (*this).isolate_),
            handle_FixedArray(raw_val_node, (*this).isolate_),
        )
    }

    #[inline]
    pub unsafe fn PopAndEscape_Object_ObjectTwoHashTable_Handle(
        this: *mut Self,
        value: Handle_Object,
        val_node: Handle_ObjectTwoHashTable,
    ) -> pair_Handle_Object_aa96 {
        let raw_value: Tagged_Object = value.op_deref();
        let raw_val_node: Tagged_ObjectTwoHashTable = val_node.op_deref();
        Self::Pop(this);
        pair_Handle_Object_aa96::new_Handle_Object_5ffe(
            handle_Object(raw_value, (*this).isolate_),
            handle_ObjectTwoHashTable(raw_val_node, (*this).isolate_),
        )
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn current(this: *mut Self) -> *mut JsonParser_u8_JsonContinuation { &raw mut (*this).cont_ }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn current(this: *mut Self) -> *mut JsonParser_u16_JsonContinuation { &raw mut (*this).cont_ }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn current_const(this: *const Self) -> *const JsonParser_u8_JsonContinuation { &raw const (*this).cont_ }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn current_const(this: *const Self) -> *const JsonParser_u16_JsonContinuation {
        &raw const (*this).cont_
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn HasArrayFeedback(this: *const Self, element_stack_size: usize) -> bool {
        !__Cr_vector_JsonContinuation_2b669::empty(&raw const (*this).stack_)
            && JsonParser_u8_JsonContinuation::type_(__Cr_vector_JsonContinuation_2b669::back_const(
                &raw const (*this).stack_,
            )) == JsonParser_u8_JsonContinuation::kArrayElement
            && JsonParser_u8_JsonContinuation::index(__Cr_vector_JsonContinuation_2b669::back_const(
                &raw const (*this).stack_,
            )) < element_stack_size
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn HasArrayFeedback(this: *const Self, element_stack_size: usize) -> bool {
        !__Cr_vector_JsonContinuation_f00d2::empty(&raw const (*this).stack_)
            && JsonParser_u16_JsonContinuation::type_(__Cr_vector_JsonContinuation_f00d2::back_const(
                &raw const (*this).stack_,
            )) == JsonParser_u16_JsonContinuation::kArrayElement
            && JsonParser_u16_JsonContinuation::index(__Cr_vector_JsonContinuation_f00d2::back_const(
                &raw const (*this).stack_,
            )) < element_stack_size
    }
}

impl JsonParser_u8_JsonContinuations {
    #[inline]
    pub unsafe fn Pop(this: *mut Self) {
        JsonParser_u8_JsonContinuation::op_assign(
            &raw mut (*this).cont_,
            __Cr_vector_JsonContinuation_2b669::back(&raw mut (*this).stack_),
        );
        __Cr_vector_JsonContinuation_2b669::pop_back(&raw mut (*this).stack_);
    }
}

impl JsonParser_u16_JsonContinuations {
    #[inline]
    pub unsafe fn Pop(this: *mut Self) {
        JsonParser_u16_JsonContinuation::op_assign(
            &raw mut (*this).cont_,
            __Cr_vector_JsonContinuation_f00d2::back(&raw mut (*this).stack_),
        );
        __Cr_vector_JsonContinuation_f00d2::pop_back(&raw mut (*this).stack_);
    }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn advance(this: *mut Self) { (*this).cursor_ = (*this).cursor_.add(1); }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn advance(this: *mut Self) { (*this).cursor_ = (*this).cursor_.add(1); }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn CurrentCharacter(this: *const Self) -> u32 {
        if Self::is_at_end(this) {
            return Self::kEndOfString;
        }
        *(*this).cursor_ as u32
    }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn CurrentCharacter(this: *const Self) -> u32 {
        if Self::is_at_end(this) {
            return Self::kEndOfString;
        }
        *(*this).cursor_ as u32
    }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn NextCharacter(this: *mut Self) -> u32 {
        Self::advance(this);
        Self::CurrentCharacter(this)
    }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn NextCharacter(this: *mut Self) -> u32 {
        Self::advance(this);
        Self::CurrentCharacter(this)
    }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn Consume(this: *mut Self, token: JsonToken) { Self::advance(this); }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn Consume(this: *mut Self, token: JsonToken) { Self::advance(this); }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn IsNextToken_10(this: *const Self, cursor: *const u8) -> bool {
        let expected_char: u8 = 58;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_11(this: *const Self, cursor: *const u8) -> bool {
        let expected_char: u8 = 44;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_13(this: *const Self, cursor: *const u8) -> bool { cursor == (*this).end_ }

    #[inline(always)]
    pub unsafe fn IsNextToken_3(this: *const Self, cursor: *const u8) -> bool {
        let expected_char: u8 = 125;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_5(this: *const Self, cursor: *const u8) -> bool {
        let expected_char: u8 = 93;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_1(this: *const Self, cursor: *const u8) -> bool {
        let expected_char: u8 = 34;
        cursor < (*this).end_ && *cursor == expected_char
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn IsNextToken_10(this: *const Self, cursor: *const u16) -> bool {
        let expected_char: u16 = 58;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_11(this: *const Self, cursor: *const u16) -> bool {
        let expected_char: u16 = 44;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_13(this: *const Self, cursor: *const u16) -> bool { cursor == (*this).end_ }

    #[inline(always)]
    pub unsafe fn IsNextToken_3(this: *const Self, cursor: *const u16) -> bool {
        let expected_char: u16 = 125;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_5(this: *const Self, cursor: *const u16) -> bool {
        let expected_char: u16 = 93;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_1(this: *const Self, cursor: *const u16) -> bool {
        let expected_char: u16 = 34;
        cursor < (*this).end_ && *cursor == expected_char
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn Check_11(this: *mut Self) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_11_LocalCursor_u8_ref(this, &raw mut cursor)
    }

    #[inline(always)]
    pub unsafe fn Check_3(this: *mut Self) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_3_LocalCursor_u8_ref(this, &raw mut cursor)
    }

    #[inline(always)]
    pub unsafe fn Check_5(this: *mut Self) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_5_LocalCursor_u8_ref(this, &raw mut cursor)
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn Check_11(this: *mut Self) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_11_LocalCursor_u16_ref(this, &raw mut cursor)
    }

    #[inline(always)]
    pub unsafe fn Check_3(this: *mut Self) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_3_LocalCursor_u16_ref(this, &raw mut cursor)
    }

    #[inline(always)]
    pub unsafe fn Check_5(this: *mut Self) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_5_LocalCursor_u16_ref(this, &raw mut cursor)
    }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn Expect_3(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        if Self::peek(this) == 3 {
            Self::advance(this);
            return true;
        }
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline]
    pub unsafe fn Expect_5(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        if Self::peek(this) == 5 {
            Self::advance(this);
            return true;
        }
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline]
    pub unsafe fn Expect_1(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        if Self::peek(this) == 1 {
            Self::advance(this);
            return true;
        }
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn Expect_3(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        if Self::peek(this) == 3 {
            Self::advance(this);
            return true;
        }
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline]
    pub unsafe fn Expect_5(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        if Self::peek(this) == 5 {
            Self::advance(this);
            return true;
        }
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }

    #[inline]
    pub unsafe fn Expect_1(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        if Self::peek(this) == 1 {
            Self::advance(this);
            return true;
        }
        Self::ReportUnexpectedToken(this, Self::peek(this), errorMessage);
        false
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ExpectNext_10(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_10_LocalCursor_u8_ref(this, &raw mut cursor, errorMessage)
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_13(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_13_LocalCursor_u8_ref(this, &raw mut cursor, errorMessage)
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_1(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_1_LocalCursor_u8_ref(this, &raw mut cursor, errorMessage)
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ExpectNext_10(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_10_LocalCursor_u16_ref(this, &raw mut cursor, errorMessage)
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_13(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_13_LocalCursor_u16_ref(this, &raw mut cursor, errorMessage)
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_1(this: *mut Self, errorMessage: optional_MessageTemplate) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_1_LocalCursor_u16_ref(this, &raw mut cursor, errorMessage)
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ScanLiteral_5_LocalCursor_u8_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u8,
        s: *const [i8; 5],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end_, *LocalCursor_u8::to_u8_ptr_ref(cursor)) as usize;
        if remaining >= 5 - 1
            && CompareCharsEqual_i8_u8((s as *const i8).add(1), (*LocalCursor_u8::to_u8_ptr_ref(cursor)).add(1), 5 - 2)
        {
            LocalCursor_u8::op_add_assign(cursor, (5usize - 1) as isize);
            return true;
        }
        LocalCursor_u8::op_post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (5usize - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor_u8::op_deref(cursor) as i32 {
                LocalCursor_u8::Release(cursor);
                Self::ReportUnexpectedCharacter(this, *(*this).cursor_ as u32);
                return false;
            }
            LocalCursor_u8::op_post_inc(cursor, 0);
            i = i.wrapping_add(1);
        }
        LocalCursor_u8::Release(cursor);
        Self::ReportUnexpectedToken(this, json_token::EOS, optional_MessageTemplate::new_nullopt_t(nullopt));
        false
    }

    #[inline(always)]
    pub unsafe fn ScanLiteral_6_LocalCursor_u8_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u8,
        s: *const [i8; 6],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end_, *LocalCursor_u8::to_u8_ptr_ref(cursor)) as usize;
        if remaining >= 6 - 1
            && CompareCharsEqual_i8_u8((s as *const i8).add(1), (*LocalCursor_u8::to_u8_ptr_ref(cursor)).add(1), 6 - 2)
        {
            LocalCursor_u8::op_add_assign(cursor, (6usize - 1) as isize);
            return true;
        }
        LocalCursor_u8::op_post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (6usize - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor_u8::op_deref(cursor) as i32 {
                LocalCursor_u8::Release(cursor);
                Self::ReportUnexpectedCharacter(this, *(*this).cursor_ as u32);
                return false;
            }
            LocalCursor_u8::op_post_inc(cursor, 0);
            i = i.wrapping_add(1);
        }
        LocalCursor_u8::Release(cursor);
        Self::ReportUnexpectedToken(this, json_token::EOS, optional_MessageTemplate::new_nullopt_t(nullopt));
        false
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ScanLiteral_5_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u16,
        s: *const [i8; 5],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end_, *LocalCursor_u16::to_u16_ptr_ref(cursor)) as usize;
        if remaining >= 5 - 1
            && CompareCharsEqual_i8_u16(
                (s as *const i8).add(1),
                (*LocalCursor_u16::to_u16_ptr_ref(cursor)).add(1),
                5 - 2,
            )
        {
            LocalCursor_u16::op_add_assign(cursor, (5usize - 1) as isize);
            return true;
        }
        LocalCursor_u16::op_post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (5usize - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor_u16::op_deref(cursor) as i32 {
                LocalCursor_u16::Release(cursor);
                Self::ReportUnexpectedCharacter(this, *(*this).cursor_ as u32);
                return false;
            }
            LocalCursor_u16::op_post_inc(cursor, 0);
            i = i.wrapping_add(1);
        }
        LocalCursor_u16::Release(cursor);
        Self::ReportUnexpectedToken(this, json_token::EOS, optional_MessageTemplate::new_nullopt_t(nullopt));
        false
    }

    #[inline(always)]
    pub unsafe fn ScanLiteral_6_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor_u16,
        s: *const [i8; 6],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end_, *LocalCursor_u16::to_u16_ptr_ref(cursor)) as usize;
        if remaining >= 6 - 1
            && CompareCharsEqual_i8_u16(
                (s as *const i8).add(1),
                (*LocalCursor_u16::to_u16_ptr_ref(cursor)).add(1),
                6 - 2,
            )
        {
            LocalCursor_u16::op_add_assign(cursor, (6usize - 1) as isize);
            return true;
        }
        LocalCursor_u16::op_post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (6usize - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor_u16::op_deref(cursor) as i32 {
                LocalCursor_u16::Release(cursor);
                Self::ReportUnexpectedCharacter(this, *(*this).cursor_ as u32);
                return false;
            }
            LocalCursor_u16::op_post_inc(cursor, 0);
            i = i.wrapping_add(1);
        }
        LocalCursor_u16::Release(cursor);
        Self::ReportUnexpectedToken(this, json_token::EOS, optional_MessageTemplate::new_nullopt_t(nullopt));
        false
    }
}

impl JsonParser_u8 {
    #[inline(always)]
    pub unsafe fn ScanLiteral_5(this: *mut Self, s: *const [i8; 5]) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ScanLiteral_5_LocalCursor_u8_ref(this, &raw mut cursor, s)
    }

    #[inline(always)]
    pub unsafe fn ScanLiteral_6(this: *mut Self, s: *const [i8; 6]) -> bool {
        let mut cursor = LocalCursor_u8::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ScanLiteral_6_LocalCursor_u8_ref(this, &raw mut cursor, s)
    }
}

impl JsonParser_u16 {
    #[inline(always)]
    pub unsafe fn ScanLiteral_5(this: *mut Self, s: *const [i8; 5]) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ScanLiteral_5_LocalCursor_u16_ref(this, &raw mut cursor, s)
    }

    #[inline(always)]
    pub unsafe fn ScanLiteral_6(this: *mut Self, s: *const [i8; 6]) -> bool {
        let mut cursor = LocalCursor_u16::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ScanLiteral_6_LocalCursor_u16_ref(this, &raw mut cursor, s)
    }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn GetKeyChars(this: *mut Self, key: JsonString) -> Vector_const_u8 {
        // For escaped keys the source range starting at `key.start()` holds the raw
        // (undecoded) characters while `key.length()` is the decoded length, so the
        // bytes here do not represent the actual decoded key. Return an empty
        // vector to signal that the byte-compare transition fast path must be
        // skipped (see JSDataObjectBuilder::TryFastTransitionToPropertyKey).
        if key.has_escape() {
            return Vector_const_u8::new();
        }
        Vector_const_u8::new_u8_ptr((*this).chars_.offset(key.start() as isize), key.length() as usize)
    }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn GetKeyChars(this: *mut Self, key: JsonString) -> Vector_const_u16 {
        // For escaped keys the source range starting at `key.start()` holds the raw
        // (undecoded) characters while `key.length()` is the decoded length, so the
        // bytes here do not represent the actual decoded key. Return an empty
        // vector to signal that the byte-compare transition fast path must be
        // skipped (see JSDataObjectBuilder::TryFastTransitionToPropertyKey).
        if key.has_escape() {
            return Vector_const_u16::new();
        }
        Vector_const_u16::new_u16_ptr((*this).chars_.offset(key.start() as isize), key.length() as usize)
    }
}

impl JsonParser_u8 {
    pub const kMaxContextCharacters: i32 = 10;
}

impl JsonParser_u16 {
    pub const kMaxContextCharacters: i32 = 10;
}

impl JsonParser_u8 {
    pub const kMinOriginalSourceLengthForContext: i32 = Self::kMaxContextCharacters * 2 + 1;
}

impl JsonParser_u16 {
    pub const kMinOriginalSourceLengthForContext: i32 = Self::kMaxContextCharacters * 2 + 1;
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn roots(this: *mut Self) -> ReadOnlyRoots { ReadOnlyRoots::new_Isolate_ptr((*this).isolate_) }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn roots(this: *mut Self) -> ReadOnlyRoots { ReadOnlyRoots::new_Isolate_ptr((*this).isolate_) }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn object_constructor(this: *mut Self) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_)
    }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn object_constructor(this: *mut Self) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_JSFunction((*this).object_constructor_)
    }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn UpdatePointersCallback(parser: *mut rt::c_void) { Self::UpdatePointers(parser as *mut Self); }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn UpdatePointersCallback(parser: *mut rt::c_void) { Self::UpdatePointers(parser as *mut Self); }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn UpdatePointers(this: *mut Self) {
        let no_gc = DisallowGarbageCollection::new();
        let chars = SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Handle((*this).source_, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow(),
            no_gc,
        ) as *const u8;
        if (*this).chars_ != chars {
            let position = rt::ptr_diff((*this).cursor_, (*this).chars_) as usize;
            let length = rt::ptr_diff((*this).end_, (*this).chars_) as usize;
            (*this).chars_ = chars;
            (*this).cursor_ = (*this).chars_.add(position);
            (*this).end_ = (*this).chars_.add(length);
        }
    }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn UpdatePointers(this: *mut Self) {
        let no_gc = DisallowGarbageCollection::new();
        let chars = SeqTwoByteString::GetChars(
            Cast_SeqTwoByteString_String__Handle((*this).source_, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow(),
            no_gc,
        ) as *const u16;
        if (*this).chars_ != chars {
            let position = rt::ptr_diff((*this).cursor_, (*this).chars_) as usize;
            let length = rt::ptr_diff((*this).end_, (*this).chars_) as usize;
            (*this).chars_ = chars;
            (*this).cursor_ = (*this).chars_.add(position);
            (*this).end_ = (*this).chars_.add(length);
        }
    }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn is_at_end(this: *const Self) -> bool { (*this).cursor_ == (*this).end_ }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn is_at_end(this: *const Self) -> bool { (*this).cursor_ == (*this).end_ }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn remaining_chars(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).cursor_) as usize }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn remaining_chars(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).cursor_) as usize }
}

impl JsonParser_u8 {
    #[inline]
    pub unsafe fn position(this: *const Self) -> u32 { rt::ptr_diff((*this).cursor_, (*this).chars_) as u32 }
}

impl JsonParser_u16 {
    #[inline]
    pub unsafe fn position(this: *const Self) -> u32 { rt::ptr_diff((*this).cursor_, (*this).chars_) as u32 }
}
