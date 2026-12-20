// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-parser.cc, src/json/json-parser.h

use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::copy_n::__Cr_copy_n_T_usize_T_85_fb7cf;
use crate::lib::__algorithm::find_if::{
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_a4ca1,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_c02b5,
    __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_4b518,
    __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_9561e,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ScriptDetails_1,
    __optional_storage_base_ScriptDetails,
};
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__system_error::errc::errc_;
use crate::lib::__utility::pair::{
    pair_Handle_Object_Handle_FixedArray, pair_Handle_Object_Handle_Object, pair_Handle_Object_aa96,
};
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::{__Cr_array_b7f31, array_DirectHandle_Object_2};
use crate::lib::tuple::{tuple_880f, tuple_fde6};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{
    BitField_FastIterableState_0_2, BitField_bool_3_1_u8, BitField_bool_4_1_u8, BitField_usize_2_30, EscapeKindField,
    base_kMask_faa4e, base_kShift_185f4, base_kShift_e82a8,
};
use crate::src::base::bounds::IsInRange_u32_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{
    SmallVector_Handle_Object_128, SmallVector_Handle_Object_16, SmallVector_JsonProperty_32, SmallVector_f64_64,
    SmallVector_i32_64, base_kInlineSize_092cb, base_kInlineSize_2d434, base_kInlineSize_ac348, base_kInlineSize_d7631,
};
use crate::src::base::strings::HexValue;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b};
use crate::src::codegen::compiler::SetScriptFieldsFromDetails;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, ShouldThrow, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kTaggedSize, kThrowOnError,
    language_mode, new_js_object_type, script_event_type,
};
use crate::src::common::high_allocation_throughput_scope::HighAllocationThroughputScope;
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::base::logging::CmpGEImpl_u32_i32;
use crate::src::copies::lib::__algorithm::copy_n::{
    copy_n_const_u16_ptr_usize_u8_ptr_0, copy_n_const_u8_ptr_usize_u16_ptr_0,
};
use crate::src::copies::lib::__algorithm::find::{find_const_u16_ptr_i8, find_const_u8_ptr_i8};
use crate::src::copies::lib::tuple::{tie_Handle_Object_Handle_Object, tie_Handle_Object_MaybeHandle_Object};
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, FrameSummary_JavaScriptFrameSummary};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Union_String__Undefined, Handle, HandleScope, direct_handle_Smi, handle_Object,
    handle_Smi, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::V8;
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::descriptor_array::{DescriptorArray, descriptor_array_fast_iterable_state};
use crate::src::objects::dictionary::{NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, HOLEY_ELEMENTS, IsFastElementsKind, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_SMI_ELEMENTS,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectMultiHashTableBase_ObjectTwoHashTable_2, ObjectMultiHashTableShape_2,
    ObjectTwoHashTable, internal_kMaxCapacity_4b0f4, kElementsStartIndex,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsHeapNumber_Tagged_HeapObject, IsJSFunction, IsJSObject, IsJSReceiver, IsScript,
    IsSlicedString_Tagged_HeapObject, IsString, IsSymbol_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::instance_type::IsTwoByteString;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_data_object_builder::{
    FoldedMutableHeapNumberAllocation, FoldedMutableHeapNumberAllocator, JSDataObjectBuilder,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver, ShouldConvertToSlowElements};
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{IsCallable, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{False, Null, True};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE, property_location};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalOneByteString, ExternalTwoByteString, InternalizedString, SeqOneByteString, SeqSubStringKey,
    SeqTwoByteString, SequentialStringKey, SlicedString, StringShape, String_, ThinString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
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
use crate::third_party::fast_float::src::include::fast_float::float_common::{chars_format_, parse_options_t};
use crate::third_party::fast_float::src::include::fast_float::parse_number::{
    from_chars_advanced_f64_i8_i8_ptr, from_chars_advanced_f64_u16_u16_ptr,
};
use crate::third_party::highway::src::hwy::ops::generic_ops::{
    Eq_Vec128_u16_8, Eq_Vec128_u8_16, Gt_Vec128_u16_8, Lt_Vec128_u16_8, Lt_Vec128_u8_16,
};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    AllFalse_Simd_u16_8_0, AllFalse_Simd_u8_16_0, FindKnownFirstTrue_Simd_u16_8_0, FindKnownFirstTrue_Simd_u8_16_0,
    LoadU, Or_1978, Set_Simd_u16_8_0, Set_Simd_u8_16_0,
};

/// Table of one-character tokens, by character (0x00..0xFF only).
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
pub unsafe fn MayTerminateJsonString(flags: u8) -> bool {
    BitField_bool_3_1_u8::base_decode_u8_9a98b::<{ BitField_bool_3_1_u8::base_kMask_3f4ff }>(flags)
}

#[inline]
pub unsafe fn GetEscapeKind(flags: u8) -> EscapeKind {
    EscapeKindField::base_decode_u8_b04bb::<{ EscapeKindField::base_kMask_e6e2d }, { base_kShift_185f4 }>(flags)
}

#[inline]
pub unsafe fn IsNumberContinuation(flags: u8) -> bool {
    BitField_bool_4_1_u8::base_decode_u8_9a98b::<{ BitField_bool_4_1_u8::base_kMask_59d4d }>(flags)
}

/// Table of one-character scan flags, by character (0x00..0xFF only).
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
            *smi_value = (*smi_value).wrapping_mul(10000).wrapping_add(parse_four_digits_unrolled(digits) as i32);
            *cursor = (*cursor).add(4);
            digits = read4_to_u32_i8(*cursor as *const i8);
            if is_made_of_four_digits_fast(digits) {
                *smi_value = (*smi_value).wrapping_mul(10000).wrapping_add(parse_four_digits_unrolled(digits) as i32);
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
        result: DirectHandle<Object>,
        reviver: Handle<Object>,
        source: Handle<String_>,
        val_node: MaybeHandle<Object>,
        pass_context_argument: bool,
    ) -> MaybeHandle<Object> {
        let mut internalizer = Self::new(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(reviver, SourceLocation::CurrentIfDebug()),
            source,
        );
        let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            holder,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            result,
            NONE,
        );
        if pass_context_argument {
            // Three-argument reviver, so we add a context argument to each
            // callback to the reviver, and that context object will normally
            // have a source property.
            Self::InternalizeJsonProperty::<2, 1>(
                &raw mut internalizer,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                name,
                val_node,
                result,
            )
        } else {
            // Faster two-argument reviver.
            Self::InternalizeJsonProperty::<0, 0>(
                &raw mut internalizer,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(holder),
                name,
                val_node,
                DirectHandle::<Object>::new(),
            )
        }
    }

    pub unsafe fn InternalizeJsonProperty<const REVIVER_MODE: u32, const N: u32>(
        this: *mut Self,
        holder: DirectHandle<JSReceiver>,
        name: DirectHandle<String_>,
        val_node: MaybeHandle<Object>,
        snapshot: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        let mut outer_scope = HandleScope::new((*this).isolate_);
        let _outer_scope = rt::guard(&raw mut outer_scope);
        let mut value = Handle::<Object>::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(holder),
            DirectHandle::<Name>::new_T_669::<String_>(name),
        )
        .internal_To_T_const_80_722a3(&raw mut value)
        {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // When reviver_mode == kWithSource, the source text is passed
        // to the reviver if the reviver has not mucked with the originally parsed
        // value.
        let reviver_mode: JsonParseInternalizer_ReviverMode = if REVIVER_MODE == Self::kWithSource
            && !Object::SameValue(value.internal_op_deref_const_2e33d(), snapshot.internal_op_deref_const_1a7e3())
        {
            Self::NoSource(REVIVER_MODE)
        } else {
            REVIVER_MODE
        };
        if IsJSReceiver(value.internal_op_deref_const_2e33d()) {
            // Value is non-primitive, so we may have to recurse deeper.
            let object =
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(value, SourceLocation::CurrentIfDebug());
            let is_array = Object::IsArray(DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>(object));
            if is_array.v8_IsNothing_const_179c1() {
                return MaybeHandle::<Object>::new();
            }
            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const is_array) {
                let mut length_object = DirectHandle::<Object>::new();
                if !Object::GetLengthFromArrayLike(
                    (*this).isolate_,
                    DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(object),
                )
                .internal_To_T_const_289_0bbc7(&raw mut length_object)
                {
                    return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                let length = Object::NumberValue_Tagged_Object(length_object.internal_op_deref_const_1a7e3());
                if reviver_mode == Self::kWithSource {
                    let val_nodes_and_snapshots = internal_Cast_T_SourceLocation_520_d4b93::<Object, FixedArray>(
                        val_node.ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let snapshot_length =
                        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                            val_nodes_and_snapshots.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                        )) / 2;
                    let mut i: u32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle::<Object>::internal_new_T_674_84c5b::<
                                internal_Union_e13b5<Smi, HeapNumber>,
                            >(FactoryBase::<Factory>::NewNumber::<0>(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                                i as f64,
                            ));
                            let index_name = FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>, index, number_cache_mode::kBoth);
                            // Even if the array pointer snapshot matched, it's possible the
                            // array had new elements added that are not in the snapshotted
                            // elements.
                            let rv: bool = if i < snapshot_length {
                                Self::RecurseAndApply::<2, 1>(
                                    this,
                                    object,
                                    index_name,
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                            val_nodes_and_snapshots.internal_op_arrow_const_e867b().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2),
                                        ),
                                        (*this).isolate_,
                                    ),
                                    handle_Object(
                                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                            val_nodes_and_snapshots.internal_op_arrow_const_e867b().op_arrow()
                                                as *const TaggedArrayBase_FixedArray_Object,
                                            i.wrapping_mul(2).wrapping_add(1),
                                        ),
                                        (*this).isolate_,
                                    ),
                                )
                            } else {
                                Self::RecurseAndApply::<1, 1>(
                                    this,
                                    object,
                                    index_name,
                                    Handle::<Object>::new(),
                                    Handle::<Object>::new(),
                                )
                            };
                            if !rv {
                                return MaybeHandle::<Object>::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut i: i32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
                            let index = DirectHandle::<Object>::internal_new_T_674_84c5b::<
                                internal_Union_e13b5<Smi, HeapNumber>,
                            >(FactoryBase::<Factory>::NewNumber::<0>(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                                i as f64,
                            ));
                            let index_name = FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>, index, number_cache_mode::kBoth);
                            if !Self::RecurseAndApply::<N, N>(
                                this,
                                object,
                                index_name,
                                Handle::<Object>::new(),
                                Handle::<Object>::new(),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                let mut contents = DirectHandle::<FixedArray>::new();
                if !KeyAccumulator::GetKeys_Isolate_ptr(
                    (*this).isolate_,
                    DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(object),
                    key_collection_mode::kOwnOnly,
                    ENUMERABLE_STRINGS,
                    get_keys_conversion::kConvertToString,
                    false,
                    false,
                )
                .internal_To_T_const_85_50569(&raw mut contents)
                {
                    return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                if reviver_mode == Self::kWithSource {
                    let val_nodes_and_snapshots = internal_Cast_T_SourceLocation_520_d4b93::<Object, ObjectTwoHashTable>(
                        val_node.ToHandleChecked(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let contents_len =
                        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                            contents.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                        ));
                    for i in 0..contents_len {
                        let _inner_scope_3 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                    contents.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        let mut property_val_node_and_snapshot = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Lookup(
                            val_nodes_and_snapshots.internal_op_arrow_const_e867b().op_arrow()
                                as *mut ObjectMultiHashTableBase_ObjectTwoHashTable_2,
                            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(key_name),
                        );
                        let property_val_node = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                            *__Cr_array_b7f31::<Tagged_Object, 2>::op_index(&raw mut property_val_node_and_snapshot, 0),
                            (*this).isolate_,
                        );
                        let property_snapshot = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                            *__Cr_array_b7f31::<Tagged_Object, 2>::op_index(&raw mut property_val_node_and_snapshot, 1),
                            (*this).isolate_,
                        );
                        // Even if the object pointer snapshot matched, it's possible the
                        // object had new properties added that are not in the snapshotted
                        // contents.
                        let rv: bool = if !IsTheHole(property_snapshot.internal_op_deref_const_2e33d()) {
                            Self::RecurseAndApply::<2, 1>(this, object, key_name, property_val_node, property_snapshot)
                        } else {
                            Self::RecurseAndApply::<1, 1>(
                                this,
                                object,
                                key_name,
                                Handle::<Object>::new(),
                                Handle::<Object>::new(),
                            )
                        };
                        if !rv {
                            return MaybeHandle::<Object>::new();
                        }
                    }
                } else {
                    let contents_len =
                        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                            contents.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                        ));
                    for i in 0..contents_len {
                        let _inner_scope_4 = rt::scoped(HandleScope::new((*this).isolate_));
                        let key_name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                    contents.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                        as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        if !Self::RecurseAndApply::<N, N>(
                            this,
                            object,
                            key_name,
                            Handle::<Object>::new(),
                            Handle::<Object>::new(),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                    }
                }
            }
        }
        // Done recursing.

        if reviver_mode == Self::kWithoutContext {
            let mut args: [DirectHandle<Object>; 2] = [
                DirectHandle::<Object>::new_T_669::<String_>(name),
                DirectHandle::<Object>::internal_new_T_674_f08ef(value),
            ];
            let mut result = Handle::<Object>::new();
            if !Execution::Call(
                (*this).isolate_,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>((*this).reviver_),
                DirectHandle::<Object>::new_T_669::<JSReceiver>(holder),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 2>(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeHandle::<Object>::new_T_39::<Object>(HandleScope::CloseAndEscape_Object_Handle(
                &raw mut outer_scope,
                result,
            ));
        }
        let context = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory((*this).isolate_),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if reviver_mode == Self::kWithSource {
            let val = val_node.ToHandleChecked();
            if IsString(val.internal_op_deref_const_2e33d()) {
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    (*this).isolate_,
                    DirectHandle::<JSReceiver>::new_T_669::<JSObject>(context),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_source_string_897fb(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                        ),
                    ),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(val),
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
                )
                .Check();
            }
        }
        let mut args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::new_T_669::<String_>(name),
            DirectHandle::<Object>::internal_new_T_674_f08ef(value),
            DirectHandle::<Object>::new_T_669::<JSObject>(context),
        ];
        let mut result = Handle::<Object>::new();
        if !Execution::Call(
            (*this).isolate_,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSReceiver>((*this).reviver_),
            DirectHandle::<Object>::new_T_669::<JSReceiver>(holder),
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 3>(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle::<Object>::new_T_39::<Object>(HandleScope::CloseAndEscape_Object_Handle(
            &raw mut outer_scope,
            result,
        ))
    }

    pub unsafe fn RecurseAndApply<const REVIVER_MODE: u32, const N: u32>(
        this: *mut Self,
        holder: Handle<JSReceiver>,
        name: Handle<String_>,
        val_node: Handle<Object>,
        snapshot: Handle<Object>,
    ) -> bool {
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let mut result = DirectHandle::<Object>::new();
        if !Self::InternalizeJsonProperty::<REVIVER_MODE, N>(
            this,
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(holder),
            DirectHandle::<String_>::internal_new_T_674_f08ef(name),
            MaybeHandle::<Object>::new_T_39::<Object>(val_node),
            DirectHandle::<Object>::internal_new_T_674_f08ef(snapshot),
        )
        .internal_To_T_const_85_50569(&raw mut result)
        {
            return false;
        }
        let change_result: Maybe<bool> = if IsUndefined(result.internal_op_deref_const_1a7e3()) {
            JSReceiver::DeletePropertyOrElement_DirectHandle_Name(
                (*this).isolate_,
                DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(holder),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
                language_mode::kSloppy,
            )
        } else {
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(
                &raw mut desc,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(result, SourceLocation::CurrentIfDebug()),
            );
            PropertyDescriptor::set_configurable(&raw mut desc, true);
            PropertyDescriptor::set_enumerable(&raw mut desc, true);
            PropertyDescriptor::set_writable(&raw mut desc, true);
            JSReceiver::DefineOwnProperty(
                (*this).isolate_,
                DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(holder),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(name),
                &raw mut desc,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            )
        };
        if change_result.v8_IsEmpty_const_ccf13() {
            return false;
        }
        true
    }
}

impl JsonParser<u8> {
    pub unsafe fn internal_ctor_Isolate_ptr_Handle_String__optional_ScriptDetai_05cb0(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String_>,
        script_details: __Cr_optional_695cf<ScriptDetails, __optional_move_base_ScriptDetails_1>,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_constructor_ = Isolate::object_function((*this).isolate_);
        (*this).original_source_ = source;
        (*this).source_ = Handle::<String_>::new();
        (*this).script_details_ = script_details;
        (*this).parsed_val_node_ = MaybeHandle::<Object>::new();
        SmallVector_Handle_Object_128::ctor::<{ base_kInlineSize_2d434 }>(&raw mut (*this).element_stack_);
        SmallVector_JsonProperty_32::ctor::<{ base_kInlineSize_ac348 }>(&raw mut (*this).property_stack_);
        SmallVector_f64_64::ctor::<{ base_kInlineSize_092cb }>(&raw mut (*this).double_elements_);
        SmallVector_i32_64::ctor::<{ base_kInlineSize_092cb }>(&raw mut (*this).smi_elements_);
        (*this).remaining_heuristic_internalizations_ =
            (*v8_flags.p()).json_parse_max_heuristically_internalized_strings.to_u32();
        let mut start: usize = 0;
        let length = String_::length(source.internal_op_arrow_const_e867b().op_arrow()) as usize;
        if IsSlicedString_Tagged_HeapObject(source.internal_op_deref_const_a21ff().base) {
            let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                source.internal_op_deref_const_a21ff(),
                SourceLocation::CurrentIfDebug(),
            );
            start = SlicedString::offset(string.op_arrow()) as usize;
            let mut parent = SlicedString::parent(string.op_arrow());
            if IsThinString_Tagged_HeapObject(parent.base) {
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                    &raw mut parent,
                    ThinString::actual(
                        internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                            parent,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                );
            }
            (*this).source_ = internal_handle_T_Isolate_ptr_72_3c72b::<String_>(parent, isolate);
        } else {
            (*this).source_ = String_::Flatten_String__Handle(isolate, source, allocation_type::kYoung);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new_Tagged_String_((*this).source_.internal_op_deref_const_a21ff()).IsExternal() {
            (*this).chars_ = ExternalOneByteString::GetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalOneByteString>(
                    (*this).source_.internal_op_deref_const_a21ff(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            (*this).chars_may_relocate_ = false;
        } else {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            LocalHeap::AddGCEpilogueCallback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::internal_UpdatePointersCallback_void_ptr_c5d70),
                this as *mut rt::c_void,
                GCCallbacksInSafepoint::kAll,
            );
            (*this).chars_ = SeqOneByteString::GetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    (*this).source_.internal_op_deref_const_a21ff(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                no_gc,
            );
            (*this).chars_may_relocate_ = true;
        }
        (*this).cursor_ = (*this).chars_.add(start);
        (*this).end_ = (*this).cursor_.add(length);
    }

    pub unsafe fn internal_IsSpecialString_b6b6f(this: *mut Self) -> bool {
        // The special cases are undefined, NaN, Infinity, and {} being passed to the
        // parse method
        let offset: i32 =
            if IsSlicedString_Tagged_HeapObject((*this).original_source_.internal_op_deref_const_a21ff().base) {
                SlicedString::offset(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        (*this).original_source_.internal_op_deref_const_a21ff(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                0
            };
        let length = String_::length((*this).original_source_.internal_op_arrow_const_e867b().op_arrow()) as usize;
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

    pub unsafe fn internal_GetErrorMessageWithEllipses_DirectHandle_Object_ref_DirectHandle_Object_ref_302ff(
        this: *mut Self,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        let factory = Self::factory(this);
        *arg = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                factory as *mut FactoryBase<Factory>,
                *(*this).cursor_ as u16,
            ),
        );
        let origin_source_length =
            String_::length((*this).original_source_.internal_op_arrow_const_e867b().op_arrow()) as i32;
        // Only provide context for strings with at least
        // kMinOriginalSourceLengthForContext characters in length.
        let message: MessageTemplate;
        if origin_source_length >= Self::internal_kMinOriginalSourceLengthForContext_e320a {
            let mut substring_start: i32 = 0;
            let mut substring_end = origin_source_length;
            if pos < kMaxContextCharacters {
                message = message_template::kJsonParseUnexpectedTokenStartStringWithContext;
                // Output the string followed by ellipses.
                substring_end = pos.wrapping_add(kMaxContextCharacters);
            } else if pos >= kMaxContextCharacters && pos < origin_source_length.wrapping_sub(kMaxContextCharacters) {
                message = message_template::kJsonParseUnexpectedTokenSurroundStringWithContext;
                // Add context before and after position of bad token surrounded by
                // ellipses.
                substring_start = pos.wrapping_sub(kMaxContextCharacters);
                substring_end = pos.wrapping_add(kMaxContextCharacters);
            } else {
                message = message_template::kJsonParseUnexpectedTokenEndStringWithContext;
                // Add ellipses followed by some context before bad token.
                substring_start = pos.wrapping_sub(kMaxContextCharacters);
            }
            *arg2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::NewSubString_String__Handle(
                factory,
                (*this).original_source_,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>((*this).original_source_);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = message_template::kJsonParseUnexpectedTokenShortString;
        }
        message
    }

    pub unsafe fn internal_LookUpErrorMessageForJsonToken_JsonToken_DirectHandle_Object_ref_DirectHandle__e18d6(
        this: *mut Self,
        token: JsonToken,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        let message: MessageTemplate = match token {
            json_token::EOS => message_template::kJsonParseUnexpectedEOS,
            json_token::NUMBER => message_template::kJsonParseUnexpectedTokenNumber,
            json_token::STRING => message_template::kJsonParseUnexpectedTokenString,
            _ => {
                // Output entire string without ellipses and don't provide the token
                // that was unexpected because it makes the error messages more confusing
                if Self::internal_IsSpecialString_b6b6f(this) {
                    *arg = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>((*this).original_source_);
                    message_template::kJsonParseShortString
                } else {
                    Self::internal_GetErrorMessageWithEllipses_DirectHandle_Object_ref_DirectHandle_Object_ref_302ff(
                        this, arg, arg2, pos,
                    )
                }
            }
        };
        message
    }

    /// Calculate line and column based on the current cursor position.
    /// Both values start at 1.
    pub unsafe fn internal_CalculateFileLocation_DirectHandle_Object_ref_DirectHandle_Object_ref_06295(
        this: *mut Self,
        line: *mut DirectHandle<Object>,
        column: *mut DirectHandle<Object>,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start = (*this).chars_.offset(if IsSlicedString_Tagged_HeapObject(
            (*this).original_source_.internal_op_deref_const_a21ff().base,
        ) {
            SlicedString::offset(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                    (*this).original_source_.internal_op_deref_const_a21ff(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        } else {
            0i32
        } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = (*this).cursor_; // cursor_ points to the position of the error.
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
        *line =
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(line_number), Self::isolate(this)));
        *column = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(column_number),
            Self::isolate(this),
        ));
    }

    /// Mark that a parsing error has happened at the current token.
    pub unsafe fn internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
        this: *mut Self,
        token: JsonToken,
        mut errorMessage: __Cr_optional_15d95<i32>,
    ) {
        // Some exception (for example stack overflow) was already thrown.
        if Isolate::has_exception((*this).isolate_) {
            return;
        }
        // Parse failed. Current character is the unexpected token.
        let factory = Self::factory(this);
        let offset: i32 =
            if IsSlicedString_Tagged_HeapObject((*this).original_source_.internal_op_deref_const_a21ff().base) {
                SlicedString::offset(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        (*this).original_source_.internal_op_deref_const_a21ff(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                0
            };
        let pos = (Self::position(this) as i32).wrapping_sub(offset);
        let mut arg = DirectHandle::<Object>::new();
        let mut arg2 = DirectHandle::<Object>::new();
        let mut arg3 = DirectHandle::<Object>::new();
        let message: MessageTemplate = if errorMessage.__Cr_to_bool_const_b2e93() {
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut errorMessage)
        } else {
            Self::internal_LookUpErrorMessageForJsonToken_JsonToken_DirectHandle_Object_ref_DirectHandle__e18d6(
                this,
                token,
                &raw mut arg,
                &raw mut arg2,
                pos,
            )
        };
        if arg.is_null() && message != message_template::kJsonParseUnexpectedEOS {
            arg = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(pos), Self::isolate(this)));
            Self::internal_CalculateFileLocation_DirectHandle_Object_ref_DirectHandle_Object_ref_06295(
                this,
                &raw mut arg2,
                &raw mut arg3,
            );
        }
        let script = FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
            factory as *mut FactoryBase<Factory>,
            DirectHandle_Union_String__Undefined::internal_new_T_674_84c5b::<String_>((*this).original_source_),
            script_event_type::kCreate,
        );
        if __optional_storage_base_ScriptDetails::__Cr_has_value_const_8f61d(
            &raw const (*this).script_details_.base.base.base.base.base,
        ) {
            let details = __Cr_optional_695cf::<ScriptDetails, __optional_move_base_ScriptDetails_1>::__Cr_value_5a4c3(
                &raw mut (*this).script_details_,
            ) as *const ScriptDetails;
            Script::set_origin_options(script.internal_op_arrow_const_e867b().op_arrow(), (*details).origin_options);
            let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            SetScriptFieldsFromDetails(
                (*this).isolate_,
                script.internal_op_deref_const_a21ff(),
                details,
                &raw mut no_gc,
            );
        } else {
            rt::local!(it, DebuggableStackFrameIterator);
            DebuggableStackFrameIterator::ctor(it, (*this).isolate_);
            if !DebuggableStackFrameIterator::done(it) && DebuggableStackFrameIterator::is_javascript(it) {
                rt::local!(summary, FrameSummary);
                DebuggableStackFrameIterator::GetTopValidFrame(summary, it);
                let _summary = rt::guard(summary);
                Script::set_eval_from_shared(
                    script.internal_op_arrow_const_e867b().op_arrow(),
                    JSFunction::shared(
                        FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                if IsScript(FrameSummary::script(summary).internal_op_deref_const_2e33d()) {
                    Script::set_origin_options(
                        script.internal_op_arrow_const_e867b().op_arrow(),
                        Script::origin_options(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                                FrameSummary::script(summary).internal_op_deref_const_2e33d(),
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
        Debug::OnCompileError(
            Isolate::debug(Self::isolate(this)),
            DirectHandle::<Script>::internal_new_T_674_f08ef(script),
        );
        rt::local!(location, MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(location, script, pos, pos.wrapping_add(1));
        let mut args: [DirectHandle<Object>; 3] = [arg, arg2, arg3];
        let mut num_args: usize = 0;
        while num_args < rt::len(&raw const args)
            && !(*(&raw mut args as *mut DirectHandle<Object>).add(num_args)).is_null()
        {
            num_args = num_args.wrapping_add(1);
        }
        Isolate::ThrowAt(
            Self::isolate(this),
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                Factory::NewSyntaxError_Vector_const_DirectHandle_Object(
                    factory,
                    message,
                    base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
                        &raw mut args as *mut DirectHandle<Object>,
                        num_args,
                    )
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                ),
            ),
            location,
        );
        // Move the cursor to the end so we won't be able to proceed parsing.
        (*this).cursor_ = (*this).end_;
    }

    /// Mark that a parsing error has happened at the current character.
    pub unsafe fn internal_ReportUnexpectedCharacter_u32_0b434(this: *mut Self, c: u32) {
        let mut token = json_token::ILLEGAL;
        if c == kEndOfString {
            token = json_token::EOS;
        } else if c <= Latin1::kMaxChar as u32 {
            token = *(one_char_json_tokens.p() as *const JsonToken).offset(c as isize);
        }
        Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
            this,
            token,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
        );
    }

    pub unsafe fn internal_dtor_d2540(this: *mut Self) {
        if (*this).chars_may_relocate_ {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::RemoveGCEpilogueCallback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::internal_UpdatePointersCallback_void_ptr_c5d70),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        SmallVector_i32_64::base_dtor_3888b(&raw mut (*this).smi_elements_);
        SmallVector_f64_64::base_dtor_3888b(&raw mut (*this).double_elements_);
        SmallVector_JsonProperty_32::base_dtor_3888b(&raw mut (*this).property_stack_);
        SmallVector_Handle_Object_128::base_dtor_3888b(&raw mut (*this).element_stack_);
    }

    /// Parse a string containing a single JSON value.  If
    /// collect_source_strings is true then we also build the data structures
    /// for the reviver callback.  This includes both the source strings for
    /// primitive values, and also the val_nodes for non-primitive objects, used
    /// for detecting whether the user has changed the deserialized 'this'
    /// object that was implicitly passed to the reviver key-value callback.
    pub unsafe fn internal_ParseJson_bool_56743(
        this: *mut Self,
        should_track_json_source: bool,
    ) -> MaybeHandle<Object> {
        let mut result = Handle::<Object>::new();
        if should_track_json_source {
            if !Self::internal_ParseJsonValue_1_1723_8d781(this).internal_To_T_const_80_722a3(&raw mut result) {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        } else if !Self::internal_ParseJsonValueRecursive_Handle_Map_9670d(this, Handle::<Map>::new())
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !Self::internal_ExpectNext_13_optional_MessageTemplate_540_4987d(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                message_template::kJsonParseUnexpectedNonWhiteSpaceCharacter,
            ),
        ) {
            return MaybeHandle::<Object>::new();
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle::<Object>::new();
        }
        MaybeHandle::<Object>::new_T_39::<Object>(result)
    }

    /// The JSON lexical grammar is specified in the ECMAScript 5 standard,
    /// section 15.12.1.1. The only allowed whitespace characters between tokens
    /// are tab, carriage-return, newline and space.
    pub unsafe fn internal_GetNextNonWhitespaceToken_f926a(this: *mut Self) {
        let mut local_next = json_token::EOS;
        (*this).cursor_ = __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_4b518(
            (*this).cursor_,
            (*this).end_,
            JsonParser_GetNextNonWhitespaceToken_Lambda::<u8> {
                local_next: &raw mut local_next,
                _of: std::marker::PhantomData,
            },
        );
        (*this).next_ = local_next;
    }

    pub unsafe fn internal_ScanUnicodeCharacter_8bf8a(this: *mut Self) -> u32 {
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let digit = HexValue(Self::internal_NextCharacter_b07ac(this));
            if digit < 0 {
                return kInvalidUnicodeCharacter;
            }
            value = value.wrapping_mul(16).wrapping_add(digit as u32);
        }
        value
    }

    /// Parse any JSON value.
    pub unsafe fn internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u8>,
    ) -> JsonString {
        let start = (*this).cursor_;
        let mut first = Self::internal_CurrentCharacter_const_f0ce8(this);
        if first == 92 && Self::internal_NextCharacter_b07ac(this) == b'u' as u32 {
            first = Self::internal_ScanUnicodeCharacter_8bf8a(this);
        }
        if IsDecimalDigit(first) {
            if first == b'0' as u32 {
                if Self::internal_NextCharacter_b07ac(this) == b'"' as u32 {
                    Self::advance(this);
                    // Record element information.
                    (*cont).elements = (*cont).elements.wrapping_add(1);
                    return JsonString::new_u32(0);
                }
            } else {
                let mut index = first.wrapping_sub(b'0' as u32);
                loop {
                    (*this).cursor_ = __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_9561e(
                        (*this).cursor_.add(1),
                        (*this).end_,
                        JsonParser_ScanJsonPropertyKey_Lambda::<u8> {
                            index: &raw mut index,
                            _of: std::marker::PhantomData,
                        },
                    );
                    if Self::internal_CurrentCharacter_const_f0ce8(this) == b'"' as u32 {
                        Self::advance(this);
                        // Record element information.
                        (*cont).elements = (*cont).elements.wrapping_add(1);
                        (*cont).max_index = (*cont).max_index.max(index);
                        return JsonString::new_u32(index);
                    }
                    if Self::internal_CurrentCharacter_const_f0ce8(this) == 92
                        && Self::internal_NextCharacter_b07ac(this) == b'u' as u32
                    {
                        let c = Self::internal_ScanUnicodeCharacter_8bf8a(this);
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
        Self::internal_ScanJsonString_bool_7cf16(this, true)
    }

    pub unsafe fn internal_BuildJsonObject_0_JsonContinuation_ref_DirectHandle_Map_850_81739(
        this: *mut Self,
        cont: *const JsonParser_JsonContinuation<u8>,
        mut feedback: DirectHandle<Map>,
    ) -> Handle<JSObject> {
        let mut feedback_was_deprecated = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_JsonContinuation::<u8>::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = length.wrapping_sub((*cont).elements as i32);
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
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
        {
            // fast_keys_matched guarantees exact descriptor count alignment.
            let mut fast_path_valid = true;
            let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details = DescriptorArray::GetDetails(
                    descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    descriptor_index,
                );
                // Fast iterable keys (kJsonFast) are guaranteed to be in-object data
                // fields.
                let mut value = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .internal_op_deref_const_2e33d();
                let rep = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(
                            descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            descriptor_index,
                        ),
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
                    MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                        DirectHandle::<AllocationSite>::null(),
                    ),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                let raw_object = object.internal_op_deref_const_a21ff();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                        roots.empty_fixed_array(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .internal_op_deref_const_2e33d();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
        let mut elements_kind = HOLEY_ELEMENTS;
        // First store the elements.
        let elements: Handle<FixedArrayBase> = if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1((*this).isolate_, (*cont).elements, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    elms.internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.internal_op_arrow_const_e867b().op_arrow(),
                    (*cont).max_index,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Handle::<JSObject>::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                Handle::<FixedArrayBase>::new_T_172::<NumberDictionary>(elms)
            } else {
                let elms = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements = elms.internal_op_deref_const_a21ff();
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.internal_op_deref_const_1a7e3(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                Handle::<FixedArrayBase>::new_T_172::<FixedArray>(elms)
            }
        } else {
            Handle::<FixedArrayBase>::new_T_172::<FixedArray>(FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ))
        };
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        rt::local!(js_data_object_builder, JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kHeapNumbersGuaranteedUniquelyOwned,
        );
        let mut it = JsonParser_NamedPropertyIterator::<u8>::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_eae32(js_data_object_builder, &raw mut it, MaybeDirectHandle::<FixedArrayBase>::new_T_263::<FixedArrayBase>(elements))
    }

    pub unsafe fn internal_BuildJsonObject_1_JsonContinuation_ref_DirectHandle_Map_850_268f0(
        this: *mut Self,
        cont: *const JsonParser_JsonContinuation<u8>,
        mut feedback: DirectHandle<Map>,
    ) -> Handle<JSObject> {
        let mut feedback_was_deprecated = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_JsonContinuation::<u8>::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = length.wrapping_sub((*cont).elements as i32);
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
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
        {
            // fast_keys_matched guarantees exact descriptor count alignment.
            let mut fast_path_valid = true;
            let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details = DescriptorArray::GetDetails(
                    descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    descriptor_index,
                );
                // Fast iterable keys (kJsonFast) are guaranteed to be in-object data
                // fields.
                let mut value = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .internal_op_deref_const_2e33d();
                let rep = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(
                            descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            descriptor_index,
                        ),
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
                    MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                        DirectHandle::<AllocationSite>::null(),
                    ),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                let raw_object = object.internal_op_deref_const_a21ff();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                        roots.empty_fixed_array(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .internal_op_deref_const_2e33d();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
        let mut elements_kind = HOLEY_ELEMENTS;
        // First store the elements.
        let elements: Handle<FixedArrayBase> = if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1((*this).isolate_, (*cont).elements, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    elms.internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.internal_op_arrow_const_e867b().op_arrow(),
                    (*cont).max_index,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Handle::<JSObject>::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                Handle::<FixedArrayBase>::new_T_172::<NumberDictionary>(elms)
            } else {
                let elms = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements = elms.internal_op_deref_const_a21ff();
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.internal_op_deref_const_1a7e3(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                Handle::<FixedArrayBase>::new_T_172::<FixedArray>(elms)
            }
        } else {
            Handle::<FixedArrayBase>::new_T_172::<FixedArray>(FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ))
        };
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        rt::local!(js_data_object_builder, JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kNormalHeapNumbers,
        );
        let mut it = JsonParser_NamedPropertyIterator::<u8>::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_eae32(js_data_object_builder, &raw mut it, MaybeDirectHandle::<FixedArrayBase>::new_T_263::<FixedArrayBase>(elements))
    }

    /// Parse rawJSON value.
    pub unsafe fn internal_ParseRawJson_a600d(this: *mut Self) -> bool {
        if Self::is_at_end(this) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError(Isolate::factory((*this).isolate_), message_template::kInvalidRawJsonValue)
                        .internal_op_deref_const_a21ff()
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
                Self::internal_ScanJsonString_bool_7cf16(this, false);
            }
            json_token::NUMBER => {
                Self::internal_ParseJsonNumber_78842(this);
            }
            json_token::TRUE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(this, c"true".as_ptr() as *const [i8; 5]);
            }
            json_token::FALSE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<6>(this, c"false".as_ptr() as *const [i8; 6]);
            }
            json_token::NULL_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            }
            _ => {
                Self::internal_ReportUnexpectedCharacter_u32_0b434(
                    this,
                    Self::internal_CurrentCharacter_const_f0ce8(this),
                );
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
                        .internal_op_deref_const_a21ff()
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

    #[inline(always)]
    pub unsafe fn internal_ParseJsonValueRecursive_Handle_Map_9670d(
        this: *mut Self,
        feedback: Handle<Map>,
    ) -> MaybeHandle<Object> {
        Self::internal_GetNextNonWhitespaceToken_f926a(this);
        match Self::peek(this) {
            json_token::NUMBER => {
                return MaybeHandle::<Object>::new_T_39::<Object>(Self::internal_ParseJsonNumber_78842(this));
            }
            json_token::STRING => {
                Self::Consume(this, json_token::STRING);
                return MaybeHandle::<Object>::new_T_39::<String_>(
                    Self::internal_MakeString_JsonString_ref_Handle_String__1f7cd(
                        this,
                        &Self::internal_ScanJsonString_bool_7cf16(this, false),
                        Handle::<String_>::new(),
                    ),
                );
            }
            json_token::TRUE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(this, c"true".as_ptr() as *const [i8; 5]);
                return MaybeHandle::<Object>::new_T_39::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            json_token::FALSE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<6>(this, c"false".as_ptr() as *const [i8; 6]);
                return MaybeHandle::<Object>::new_T_39::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            json_token::NULL_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                return MaybeHandle::<Object>::new_T_39::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            json_token::LBRACE => return Self::internal_ParseJsonObject_Handle_Map_12b73(this, feedback),
            json_token::LBRACK => return Self::internal_ParseJsonArray_70862(this),
            json_token::COLON
            | json_token::COMMA
            | json_token::ILLEGAL
            | json_token::RBRACE
            | json_token::RBRACK
            | json_token::EOS => {
                Self::internal_ReportUnexpectedCharacter_u32_0b434(
                    this,
                    Self::internal_CurrentCharacter_const_f0ce8(this),
                );
                // Pop the continuation stack to correctly tear down handle scopes.
                return MaybeHandle::<Object>::new();
            }
            json_token::WHITESPACE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn SkipWhitespace(this: *mut Self, cursor: *mut LocalCursor<u8>) {
        let end = (*this).end_;
        if *LocalCursor::<u8>::to_u8_ptr_ref(cursor) < end && LocalCursor::<u8>::op_deref(cursor) <= b' ' {
            while *LocalCursor::<u8>::to_u8_ptr_ref(cursor) < end
                && GetTokenForCharacter_u8(LocalCursor::<u8>::op_deref(cursor)) == json_token::WHITESPACE
            {
                LocalCursor::<u8>::op_inc(cursor);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn Check_13(this: *mut Self, cursor: *mut LocalCursor<u8>) -> bool {
        if Self::IsNextToken(this, *LocalCursor::<u8>::to_u8_ptr_ref(cursor)) {
            return true;
        }
        Self::SkipWhitespace(this, cursor);
        if Self::IsNextToken(this, *LocalCursor::<u8>::to_u8_ptr_ref(cursor)) {
            return true;
        }
        (*this).next_ = if *LocalCursor::<u8>::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor::<u8>::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_13_LocalCursor_u8_ref(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        if Self::Check_13(this, cursor) {
            return true;
        }
        LocalCursor::<u8>::Release(cursor);
        Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
            this,
            Self::peek(this),
            errorMessage,
        );
        false
    }

    #[inline(always)]
    pub unsafe fn FastKeyMatch(this: *mut Self, key_chars: *const u8, key_length: u32, cursor: *const u8) -> bool {
        (key_length as usize) < rt::ptr_diff((*this).end_, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"'
            && CompareCharsEqual_u8_u8(key_chars, cursor, key_length as usize)
    }

    #[inline(always)]
    pub unsafe fn internal_FastKeyMatch_u8_ptr_u32_JsonString_a782d(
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

    #[inline(always)]
    pub unsafe fn internal_ParseJsonPropertyValue_JsonString_ref_a758e(
        this: *mut Self,
        key: *const JsonString,
    ) -> bool {
        if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<58>(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                message_template::kJsonParseExpectedColonAfterPropertyName,
            ),
        ) {
            return false;
        }
        let mut value = Handle::<Object>::new();
        if !Self::internal_ParseJsonValueRecursive_Handle_Map_9670d(this, Handle::<Map>::new())
            .internal_ToHandle_T_const_64_1503d(&raw mut value)
        {
            return false;
        }
        SmallVector_JsonProperty_32::emplace_back_JsonString_ref_Handle_Object_ref(
            &raw mut (*this).property_stack_,
            key,
            &raw mut value,
        );
        true
    }

    #[inline(always)]
    pub unsafe fn ParseFastJsonString(this: *mut Self, cursor: *mut LocalCursor<u8>) -> MaybeHandle<Object> {
        let end = (*this).end_;
        LocalCursor::<u8>::op_inc(cursor);
        if *LocalCursor::<u8>::to_u8_ptr_ref(cursor) == end {
            LocalCursor::<u8>::Release(cursor);
            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                this,
                json_token::ILLEGAL,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseUnterminatedString),
            );
            return MaybeHandle::<Object>::new();
        }
        if LocalCursor::<u8>::op_deref(cursor) == b'"' {
            LocalCursor::<u8>::op_inc(cursor);
            return MaybeHandle::<Object>::new_T_39::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *LocalCursor::<u8>::to_u8_ptr_ref(cursor)) >= 2
            && *(*LocalCursor::<u8>::to_u8_ptr_ref(cursor)).add(1) == b'"'
            && LocalCursor::<u8>::op_deref(cursor) >= 0x20
            && LocalCursor::<u8>::op_deref(cursor) != 92
            && (size_of::<u8>() == 1 || LocalCursor::<u8>::op_deref(cursor) as i32 <= String_::kMaxOneByteCharCode)
        {
            let c = LocalCursor::<u8>::op_deref(cursor);
            LocalCursor::<u8>::op_add_assign(cursor, 2);
            return MaybeHandle::<Object>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    c as u16,
                ),
            );
        }
        let mut suspend = rt::room!(LocalCursor_SuspendScope<u8>);
        LocalCursor::<u8>::Suspend(&raw mut suspend, cursor);
        let _suspend = rt::guard(&raw mut suspend);
        let str_ = Self::internal_ScanJsonString_bool_7cf16(this, false);
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle::<Object>::new();
        }
        MaybeHandle::<Object>::new_T_39::<String_>(Self::internal_MakeString_JsonString_ref_Handle_String__1f7cd(
            this,
            &raw const str_,
            Handle::<String_>::new(),
        ))
    }

    /// General number parser when an inline Smi scan in
    /// `ParseFastJsonPropertyValue` encounters a decimal point, exponent, or >9
    /// digits starting at `start`.
    pub unsafe fn ParseGeneralJsonNumber(this: *mut Self, start: *const u8) -> MaybeHandle<Object> {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::ParseGeneralJsonNumberAsDoubleOrSmi(this, &raw mut double_number, &raw mut smi_number, start) {
            return MaybeHandle::<Object>::new_T_39::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                Self::factory(this) as *mut FactoryBase<Factory>,
                double_number,
            ));
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle::<Object>::new();
        }
        MaybeHandle::<Object>::new_T_39::<Smi>(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }

    #[inline(always)]
    pub unsafe fn ParseFastJsonPropertyValue(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        key: *const JsonString,
    ) -> bool {
        if !Self::ExpectNext_LocalCursor_u8_ref::<58>(
            this,
            cursor,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                message_template::kJsonParseExpectedColonAfterPropertyName,
            ),
        ) {
            return false;
        }
        Self::SkipWhitespace(this, cursor);
        if *LocalCursor::<u8>::to_u8_ptr_ref(cursor) == (*this).end_ {
            LocalCursor::<u8>::Release(cursor);
            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                this,
                json_token::EOS,
                __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
            );
            return false;
        }
        let mut value = Handle::<Object>::new();
        match LocalCursor::<u8>::op_deref(cursor) {
            b'"' => {
                if !Self::ParseFastJsonString(this, cursor).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            b'0' => 'switch: {
                if (*LocalCursor::<u8>::to_u8_ptr_ref(cursor)).add(1) < (*this).end_
                    && !IsJsonNumberContinuation_u8(*(*LocalCursor::<u8>::to_u8_ptr_ref(cursor)).add(1))
                {
                    LocalCursor::<u8>::op_inc(cursor);
                    value = Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::zero(), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u8>);
                LocalCursor::<u8>::Suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber(this, (*this).cursor_)
                    .internal_ToHandle_T_const_64_1503d(&raw mut value)
                {
                    return false;
                }
            }
            b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => 'switch: {
                let num_start = *LocalCursor::<u8>::to_u8_ptr_ref(cursor);
                let mut smi_value = (LocalCursor::<u8>::op_deref(cursor) as i32).wrapping_sub(b'0' as i32);
                LocalCursor::<u8>::op_inc(cursor);
                ScanUpTo8MoreDecimalDigits_u8(
                    LocalCursor::<u8>::to_u8_ptr_ref(cursor),
                    (*this).end_,
                    &raw mut smi_value,
                );
                if *LocalCursor::<u8>::to_u8_ptr_ref(cursor) < (*this).end_
                    && !IsJsonNumberContinuation_u8(LocalCursor::<u8>::op_deref(cursor))
                {
                    value = Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(smi_value), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u8>);
                LocalCursor::<u8>::Suspend(&raw mut suspend, cursor);
                let _suspend_2 = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber(this, num_start).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            b'-' => {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u8>);
                LocalCursor::<u8>::Suspend(&raw mut suspend, cursor);
                let _suspend_3 = rt::guard(&raw mut suspend);
                value = Self::internal_ParseJsonNumber_78842(this);
                if Isolate::has_exception((*this).isolate_) {
                    return false;
                }
            }
            b't' => {
                if !Self::ScanLiteral_LocalCursor_u8_ref::<5>(this, cursor, c"true".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            b'f' => {
                if !Self::ScanLiteral_LocalCursor_u8_ref::<6>(this, cursor, c"false".as_ptr() as *const [i8; 6]) {
                    return false;
                }
                value = Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            b'n' => {
                if !Self::ScanLiteral_LocalCursor_u8_ref::<5>(this, cursor, c"null".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            b'{' => {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u8>);
                LocalCursor::<u8>::Suspend(&raw mut suspend, cursor);
                let _suspend_4 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACE;
                if !Self::internal_ParseJsonObject_Handle_Map_12b73(this, Handle::<Map>::new())
                    .internal_ToHandle_T_const_64_1503d(&raw mut value)
                {
                    return false;
                }
            }
            b'[' => {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u8>);
                LocalCursor::<u8>::Suspend(&raw mut suspend, cursor);
                let _suspend_5 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACK;
                if !Self::internal_ParseJsonArray_70862(this).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            _ => {
                LocalCursor::<u8>::Release(cursor);
                Self::internal_ReportUnexpectedCharacter_u32_0b434(this, *(*this).cursor_ as u32);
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

    #[inline(always)]
    pub unsafe fn internal_ParseFastJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_d61c0(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u8>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        let mut cursor = LocalCursor::<u8>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        loop {
            if !Self::ExpectNext_LocalCursor_u8_ref::<34>(
                this,
                &raw mut cursor,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let expected_key = internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                DescriptorArray::GetKey(descriptors.internal_op_arrow_const_e867b().op_arrow(), idx),
                SourceLocation::CurrentIfDebug(),
            );
            let key_map = HeapObject::map(expected_key.op_arrow() as *const HeapObject);
            // Fast iterable keys are guaranteed to be 1-byte.
            let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
            let key_length = String_::length(expected_key.op_arrow());
            let key_match = Self::FastKeyMatch(
                this,
                expected_chars,
                key_length,
                *LocalCursor::<u8>::to_u8_ptr_ref(&raw mut cursor),
            );
            if key_match {
                let key = JsonString::new_u32_u32_bool_bool_bool(
                    rt::ptr_diff(*LocalCursor::<u8>::to_u8_ptr_ref(&raw mut cursor), (*this).chars_) as u32,
                    key_length,
                    /* needs_conversion = */ size_of::<u8>() == 2,
                    /* internalize = */ true,
                    /* has_escape = */ false,
                );
                InternalIndex::op_inc(&raw mut idx);
                LocalCursor::<u8>::op_add_assign(&raw mut cursor, key_length as isize);
                // Consume the closing double quote.
                LocalCursor::<u8>::op_inc(&raw mut cursor);
                if !Self::ParseFastJsonPropertyValue(this, &raw mut cursor, &raw const key) {
                    return false;
                }
            } else {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u8>);
                LocalCursor::<u8>::Suspend(&raw mut suspend, &raw mut cursor);
                let _suspend = rt::guard(&raw mut suspend);
                let key = Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(this, cont);
                if !key.is_index() {
                    // Feedback doesn't match. Finish processing the current property and
                    // continue in slow-path if we have more properties.
                    if !Self::internal_ParseJsonPropertyValue_JsonString_ref_a758e(this, &raw const key) {
                        return false;
                    }
                    if Self::internal_Check_518_273db::<44>(this) {
                        return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
                            this,
                            cont,
                            first_token_msg,
                        );
                    }
                    return true;
                }
                if !Self::internal_ParseJsonPropertyValue_JsonString_ref_a758e(this, &raw const key) {
                    return false;
                }
            }
            if !Self::Check_LocalCursor_u8_ref::<44>(this, &raw mut cursor) {
                break;
            }
            if idx.op_eq(descriptors_end) {
                // Additional, unknown properties. Scan them slow.
                LocalCursor::<u8>::Release(&raw mut cursor);
                return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
                    this,
                    cont,
                    first_token_msg,
                );
            }
        }
        if (*this).next_ == json_token::RBRACE && idx.op_eq(descriptors_end) {
            (*cont).fast_keys_matched = true;
        }
        true
    }

    #[inline(always)]
    pub unsafe fn internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u8>,
        mut first_token_msg: MessageTemplate,
    ) -> bool {
        loop {
            if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<34>(
                this,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let key = Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(this, cont);
            if !Self::internal_ParseJsonPropertyValue_JsonString_ref_a758e(this, &raw const key) {
                return false;
            }
            if !Self::internal_Check_518_273db::<44>(this) {
                break;
            }
        }
        true
    }

    #[inline(always)]
    pub unsafe fn internal_ParseUnknownJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_64eb5(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u8>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        loop {
            'next: {
                if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<34>(
                    this,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(first_token_msg),
                ) {
                    return false;
                }
                first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
                let key = Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(this, cont);
                // Indices don't participate in fast iterable key checks.
                if key.is_index() {
                    if !Self::internal_ParseJsonPropertyValue_JsonString_ref_a758e(this, &raw const key) {
                        return false;
                    }
                    break 'next;
                }
                // Check if the key is fast iterable.
                // Some of the checks below are not relevant for the parser, but are
                // requirements for fast iterable keys in general (e.g. for
                // JSON.stringify).
                let property_name =
                    DescriptorArray::GetKey(descriptors.internal_op_arrow_const_e867b().op_arrow(), idx);
                let mut is_slow = key.has_escape();
                // Check that the property is enumerable and located in field.
                let details = DescriptorArray::GetDetails(descriptors.internal_op_arrow_const_e867b().op_arrow(), idx);
                if details.IsDontEnum() || details.location() != property_location::kField {
                    is_slow = true;
                }
                // Symbol property keys are slow.
                if IsSymbol_Tagged_HeapObject(property_name.base) {
                    is_slow = true;
                }
                let mut key_match = false;
                if !is_slow {
                    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                    // Property key is known to be fast so far, so it is guaranteed to
                    // be a string.
                    let expected_key = internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                        property_name,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let key_map = HeapObject::map(expected_key.op_arrow() as *const HeapObject);
                    if IsTwoByteString(key_map) {
                        // Two-byte keys are slow.
                        is_slow = true;
                    } else {
                        let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
                        let key_length = String_::length(expected_key.op_arrow());
                        key_match = Self::internal_FastKeyMatch_u8_ptr_u32_JsonString_a782d(
                            this,
                            expected_chars,
                            key_length,
                            key,
                        );
                    }
                }
                if is_slow {
                    // The key is not fast iterable. Mark it as slow in the descriptor
                    // array.
                    DescriptorArray::set_fast_iterable(
                        descriptors.internal_op_arrow_const_e867b().op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                }
                // Finish parsing the property.
                if !Self::internal_ParseJsonPropertyValue_JsonString_ref_a758e(this, &raw const key) {
                    return false;
                }
                // If key is not fast iterable or doesn't match the feedback, we
                // continue on the slow-path.
                if is_slow || !key_match {
                    if Self::internal_Check_518_273db::<44>(this) {
                        return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
                            this,
                            cont,
                            first_token_msg,
                        );
                    }
                    // No more properties to scan, we are done.
                    return true;
                }
                InternalIndex::op_inc(&raw mut idx);
            }
            if !(idx.op_lt(descriptors_end) && Self::internal_Check_518_273db::<44>(this)) {
                break;
            }
        }
        // Additional, unknown properties. Scan them slow.
        if Self::internal_Check_518_273db::<44>(this) {
            return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
                this,
                cont,
                first_token_msg,
            );
        }
        // All properties are fast iterable. Update DescriptorArray flags.
        let a_1 = InternalIndex::new(DescriptorArray::number_of_descriptors(
            descriptors.internal_op_arrow_const_e867b().op_arrow(),
        ) as usize);
        if idx.op_eq(a_1) {
            DescriptorArray::set_fast_iterable_if(
                descriptors.internal_op_arrow_const_e867b().op_arrow(),
                descriptor_array_fast_iterable_state::kJsonFast,
                descriptor_array_fast_iterable_state::kUnknown,
            );
        }
        true
    }

    pub unsafe fn internal_ParseJsonObject_Handle_Map_12b73(
        this: *mut Self,
        feedback: Handle<Map>,
    ) -> MaybeHandle<Object> {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::internal_ParseJsonValue_0_1723_5d151(this);
        }
        Self::Consume(this, json_token::LBRACE);
        // Fast-reject the common case where an object starts directly with a property
        // quote (`{"a":...}`) before calling `Check<JsonToken::RBRACE>()`, which
        // otherwise calls `GetNextNonWhitespaceToken()` and populates `next_` even
        // though `ParseFastJsonObjectProperties` scans from `cursor_` directly.
        if Self::internal_CurrentCharacter_const_f0ce8(this) != b'"' as u32
            && Self::internal_Check_518_273db::<125>(this)
        {
            return MaybeHandle::<Object>::new_T_39::<JSObject>(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).object_constructor_),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        let mut cont = JsonParser_JsonContinuation::<u8>::new_Isolate_ptr(
            (*this).isolate_,
            kObjectProperty,
            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
        );
        let _cont = rt::guard(&raw mut cont);
        let mut success = false;
        let first_token_msg = message_template::kJsonParseExpectedPropNameOrRBrace;
        if !feedback.base.is_null() {
            let descriptors = internal_handle_T_Isolate_ptr_72_3c72b::<DescriptorArray>(
                Map::instance_descriptors(feedback.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            let nof_descriptors =
                Map::NumberOfOwnDescriptors(feedback.internal_op_arrow_const_e867b().op_arrow()) as u16;
            if nof_descriptors == 0 {
                // Empty descriptor array is technically fast iterable, but the fast
                // iteration expects at least 1 property.
                success = Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
                    this,
                    &raw mut cont,
                    first_token_msg,
                );
            } else {
                match DescriptorArray::fast_iterable(descriptors.internal_op_arrow_const_e867b().op_arrow()) {
                    descriptor_array_fast_iterable_state::kJsonFast => {
                        success = Self::internal_ParseFastJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_d61c0(this, &raw mut cont, first_token_msg, descriptors, nof_descriptors);
                    }
                    descriptor_array_fast_iterable_state::kJsonSlow => {
                        success =
                            Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
                                this,
                                &raw mut cont,
                                first_token_msg,
                            );
                    }
                    descriptor_array_fast_iterable_state::kUnknown => {
                        success = Self::internal_ParseUnknownJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_64eb5(this, &raw mut cont, first_token_msg, descriptors, nof_descriptors);
                    }
                    _ => {}
                }
            }
        } else {
            success = Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_3d2d7(
                this,
                &raw mut cont,
                first_token_msg,
            );
        }
        if !success {
            return MaybeHandle::<Object>::new();
        }
        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<3>(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseExpectedCommaOrRBrace),
        ) {
            return MaybeHandle::<Object>::new();
        }
        let result = Handle::<Object>::new_T_172::<JSObject>(
            Self::internal_BuildJsonObject_0_JsonContinuation_ref_DirectHandle_Map_850_81739(
                this,
                &raw const cont,
                DirectHandle::<Map>::internal_new_T_674_f08ef(feedback),
            ),
        );
        SmallVector_JsonProperty_32::base_resize_usize_bca72(
            &raw mut (*this).property_stack_,
            JsonParser_JsonContinuation::<u8>::index(&raw const cont),
        );
        MaybeHandle::<Object>::new_T_39::<Object>(HandleScope::CloseAndEscape_Object_Handle(
            &raw mut cont.scope,
            result,
        ))
    }

    pub unsafe fn internal_ParseJsonArray_70862(this: *mut Self) -> MaybeHandle<Object> {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::internal_ParseJsonValue_0_1723_5d151(this);
        }
        Self::Consume(this, json_token::LBRACK);
        if Self::internal_Check_518_273db::<93>(this) {
            return MaybeHandle::<Object>::new_T_39::<JSArray>(Factory::NewJSArray(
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
        let mut saw_double = false;
        let mut success = false;
        // GetNextNonWhitespaceToken was performed by Check(JsonToken::RBRACK).
        while Self::peek(this) == json_token::NUMBER {
            let mut current_double = 0.0f64;
            let mut current_smi: i32 = 0;
            if Self::internal_ParseJsonNumberAsDoubleOrSmi_f64_ptr_i32_ptr_d8fd6(
                this,
                &raw mut current_double,
                &raw mut current_smi,
            ) {
                saw_double = true;
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_double);
            } else if saw_double {
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_smi as f64);
            } else {
                SmallVector_i32_64::push_back(&raw mut (*this).smi_elements_, current_smi);
            }
            if Self::internal_Check_518_273db::<44>(this) {
                Self::internal_GetNextNonWhitespaceToken_f926a(this);
            } else {
                if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<5>(
                    this,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseExpectedCommaOrRBrack),
                ) {
                    return MaybeHandle::<Object>::new();
                }
                success = true;
                break;
            }
        }
        if success {
            // We managed to parse the whole array either as Smis or doubles. Empty
            // arrays are handled above, so here we will have some elements.
            let length = SmallVector_i32_64::size(&raw const (*this).smi_elements_)
                .wrapping_add(SmallVector_f64_64::size(&raw const (*this).double_elements_))
                as i32;
            let array: Handle<JSArray>;
            if !saw_double {
                array = Factory::NewJSArray_ElementsKind(
                    Self::factory(this),
                    PACKED_SMI_ELEMENTS,
                    length as u32,
                    length as u32,
                    array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    allocation_type::kYoung,
                );
                let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    JSObject::elements(array.internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                );
                for i in 0..length {
                    TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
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
                let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    JSObject::elements(array.internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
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
            SmallVector_i32_64::base_resize_usize_0a733(&raw mut (*this).smi_elements_, 0);
            SmallVector_f64_64::base_resize_usize_0a733(&raw mut (*this).double_elements_, 0);
            return MaybeHandle::<Object>::new_T_39::<JSArray>(HandleScope::internal_CloseAndEscape_T_254_d0f9d::<
                JSArray,
            >(&raw mut handle_scope, array));
        }
        // Otherwise, we fell out of the while loop above because the next element
        // is not a number. Move the smi_elements_ and double_elements_ to
        // element_stack_ and continue parsing the next element.
        for element in rt::values(
            SmallVector_i32_64::begin(&raw mut (*this).smi_elements_),
            SmallVector_i32_64::end(&raw mut (*this).smi_elements_),
        ) {
            SmallVector_Handle_Object_128::base_emplace_back_T_219_5c1ff::<Smi>(
                &raw mut (*this).element_stack_,
                &mut handle_Smi(Smi::FromInt(element), (*this).isolate_),
            );
        }
        SmallVector_i32_64::base_resize_usize_0a733(&raw mut (*this).smi_elements_, 0);
        for element in rt::values(
            SmallVector_f64_64::begin(&raw mut (*this).double_elements_),
            SmallVector_f64_64::end(&raw mut (*this).double_elements_),
        ) {
            SmallVector_Handle_Object_128::base_emplace_back_T_219_5c1ff::<internal_Union_e13b5<Smi, HeapNumber>>(
                &raw mut (*this).element_stack_,
                &mut FactoryBase::<Factory>::NewNumber::<0>(Self::factory(this) as *mut FactoryBase<Factory>, element),
            );
        }
        SmallVector_f64_64::base_resize_usize_0a733(&raw mut (*this).double_elements_, 0);
        let mut value = Handle::<Object>::new();
        if !Self::internal_ParseJsonValueRecursive_Handle_Map_9670d(this, Handle::<Map>::new())
            .internal_ToHandle_T_const_64_1503d(&raw mut value)
        {
            return MaybeHandle::<Object>::new();
        }
        SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(&raw mut (*this).element_stack_, &raw mut value);
        while Self::internal_Check_518_273db::<44>(this) {
            let mut feedback = Handle::<Map>::new();
            if IsJSObject(value.internal_op_deref_const_2e33d()) {
                let maybe_feedback = HeapObject::map(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                        value.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const HeapObject,
                );
                // Don't consume feedback from objects with a map that's detached
                // from the transition tree.
                if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                    feedback = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(maybe_feedback, (*this).isolate_);
                }
            }
            if !Self::internal_ParseJsonValueRecursive_Handle_Map_9670d(this, feedback)
                .internal_ToHandle_T_const_64_1503d(&raw mut value)
            {
                return MaybeHandle::<Object>::new();
            }
            SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(
                &raw mut (*this).element_stack_,
                &raw mut value,
            );
        }
        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<5>(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseExpectedCommaOrRBrack),
        ) {
            return MaybeHandle::<Object>::new();
        }
        let result = Self::BuildJsonArray(this, start);
        SmallVector_Handle_Object_128::base_resize_usize_5d183(&raw mut (*this).element_stack_, start);
        MaybeHandle::<Object>::new_T_39::<Object>(HandleScope::CloseAndEscape_Object_Handle(
            &raw mut handle_scope,
            result,
        ))
    }

    /// Parse a single JSON value from input (grammar production JSONValue).
    /// A JSON value is either a (double-quoted) string literal, a number literal,
    /// one of "true", "false", or "null", or an object or array literal.
    pub unsafe fn internal_ParseJsonValue_0_1723_5d151(this: *mut Self) -> MaybeHandle<Object> {
        rt::local!(cont, JsonParser_JsonContinuations<u8>);
        JsonParser_JsonContinuations::<u8>::ctor(cont, (*this).isolate_);
        let _cont = rt::guard(cont);
        let mut value = Handle::<Object>::new();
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
        // Workaround for -Wunused-but-set-variable on old gcc versions (version < 8).
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::local!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::local!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::internal_GetNextNonWhitespaceToken_f926a(this);
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.

                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle::<Object>::new_T_172::<String_>(
                            Self::internal_MakeString_JsonString_ref_Handle_String__1f7cd(
                                this,
                                &Self::internal_ScanJsonString_bool_7cf16(this, false),
                                Handle::<String_>::new(),
                            ),
                        );
                    }
                    json_token::NUMBER => {
                        value = Self::internal_ParseJsonNumber_78842(this);
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::internal_Check_518_273db::<125>(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::new_T_172::<JSObject>(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_JsonContinuations::<u8>::New(
                            cont,
                            kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        // Parse the property key.
                        // GetNextNonWhitespaceToken was already performed by
                        // Check(JsonToken::RBRACE).
                        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<1>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(
                                this,
                                JsonParser_JsonContinuations::<u8>::current(cont),
                            ),
                        );
                        if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<58>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::internal_Check_518_273db::<93>(this) {
                            value = Handle::<Object>::new_T_172::<JSArray>(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_JsonContinuations::<u8>::New(
                            cont,
                            kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(
                            this,
                            c"true".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                    }
                    json_token::FALSE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<6>(
                            this,
                            c"false".as_ptr() as *const [i8; 6],
                        );
                        value =
                            Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                            ));
                    }
                    json_token::NULL_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(
                            this,
                            c"null".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::internal_ReportUnexpectedCharacter_u32_0b434(
                            this,
                            Self::internal_CurrentCharacter_const_f0ce8(this),
                        );
                        return MaybeHandle::<Object>::new();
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
                match JsonParser_JsonContinuation::<u8>::type_::<{ BitField_FastIterableState_0_2::base_kMask_14d5b }>(
                    JsonParser_JsonContinuations::<u8>::current(cont),
                ) {
                    kReturn => {
                        return MaybeHandle::<Object>::new_T_39::<Object>(
                            JsonParser_JsonContinuations::<u8>::CloseAndEscape(cont, value),
                        );
                    }
                    kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        if Self::internal_Check_518_273db::<44>(this) {
                            // Parse the property key.
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<34>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(
                                    this,
                                    JsonParser_JsonContinuations::<u8>::current(cont),
                                ),
                            );
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<58>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle::<Map>::new();
                        if JsonParser_JsonContinuations::<u8>::HasArrayFeedback::<
                            { BitField_FastIterableState_0_2::base_kMask_14d5b },
                        >(
                            cont, SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                .internal_op_deref_const_2e33d(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                        .internal_op_deref_const_2e33d(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow() as *const HeapObject,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback =
                                    internal_handle_T_Isolate_ptr_72_3c72b::<Map>(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle::<Object>::new_T_172::<JSObject>(
                            Self::internal_BuildJsonObject_0_JsonContinuation_ref_DirectHandle_Map_850_81739(
                                this,
                                JsonParser_JsonContinuations::<u8>::current(cont),
                                DirectHandle::<Map>::internal_new_T_674_f08ef(feedback),
                            ),
                        );
                        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<3>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start =
                            JsonParser_JsonContinuation::<u8>::index(JsonParser_JsonContinuations::<u8>::current(cont));
                        value = JsonParser_JsonContinuations::<u8>::PopAndEscape(cont, value);
                        SmallVector_JsonProperty_32::base_resize_usize_bca72(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::internal_Check_518_273db::<44>(this) {
                            break 'switch;
                        }
                        let start =
                            JsonParser_JsonContinuation::<u8>::index(JsonParser_JsonContinuations::<u8>::current(cont));
                        value = Self::BuildJsonArray(this, start);
                        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<5>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        value = JsonParser_JsonContinuations::<u8>::PopAndEscape(cont, value);
                        SmallVector_Handle_Object_128::base_resize_usize_5d183(&raw mut (*this).element_stack_, start);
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

    pub unsafe fn internal_ParseJsonValue_1_1723_8d781(this: *mut Self) -> MaybeHandle<Object> {
        rt::local!(cont, JsonParser_JsonContinuations<u8>);
        JsonParser_JsonContinuations::<u8>::ctor(cont, (*this).isolate_);
        let _cont = rt::guard(cont);
        let mut value = Handle::<Object>::new();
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
        let mut val_node = Handle::<Object>::new();
        // Record the start position and end position for the primitive values.
        let mut start_position: u32 = 0;
        // Workaround for -Wunused-but-set-variable on old gcc versions (version < 8).
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::local!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::local!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::internal_GetNextNonWhitespaceToken_f926a(this);
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.

                start_position = Self::position(this);
                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle::<Object>::new_T_172::<String_>(
                            Self::internal_MakeString_JsonString_ref_Handle_String__1f7cd(
                                this,
                                &Self::internal_ScanJsonString_bool_7cf16(this, false),
                                Handle::<String_>::new(),
                            ),
                        );
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::new_T_172::<String_>(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::NUMBER => {
                        value = Self::internal_ParseJsonNumber_78842(this);
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::new_T_172::<String_>(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::internal_Check_518_273db::<125>(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::new_T_172::<JSObject>(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            val_node = Handle::<Object>::new_T_172::<ObjectTwoHashTable>(HashTable::<
                                ObjectTwoHashTable,
                                ObjectMultiHashTableShape_2,
                            >::New::<
                                { internal_kMaxCapacity_4b0f4 },
                                {
                                    HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::internal_kEntrySize_36f10
                                },
                                { kElementsStartIndex },
                            >(
                                (*this).isolate_,
                                0,
                                allocation_type::kYoung,
                                USE_DEFAULT_MINIMUM_CAPACITY,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_JsonContinuations::<u8>::New(
                            cont,
                            kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        // Parse the property key.
                        // GetNextNonWhitespaceToken was already performed by
                        // Check(JsonToken::RBRACE).
                        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<1>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(
                                this,
                                JsonParser_JsonContinuations::<u8>::current(cont),
                            ),
                        );
                        SmallVector_Handle_Object_16::base_emplace_back_T_219_b70d1(
                            property_val_node_stack,
                            &mut Handle::<Object>::new(),
                        );
                        if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<58>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::internal_Check_518_273db::<93>(this) {
                            value = Handle::<Object>::new_T_172::<JSArray>(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            val_node = Handle::<Object>::new_T_172::<FixedArray>(
                                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                                    Self::factory(this) as *mut FactoryBase<Factory>,
                                    0,
                                    allocation_type::kYoung,
                                    AllocationHint::new(),
                                ),
                            );
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_JsonContinuations::<u8>::New(
                            cont,
                            kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(
                            this,
                            c"true".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                        val_node = Handle::<Object>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_true_string_f8266(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                    json_token::FALSE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<6>(
                            this,
                            c"false".as_ptr() as *const [i8; 6],
                        );
                        value =
                            Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                            ));
                        val_node = Handle::<Object>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_false_string_6386e(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                    json_token::NULL_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8d5c9::<5>(
                            this,
                            c"null".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                        val_node = Handle::<Object>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_null_string_26a5c(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::internal_ReportUnexpectedCharacter_u32_0b434(
                            this,
                            Self::internal_CurrentCharacter_const_f0ce8(this),
                        );
                        return MaybeHandle::<Object>::new();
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
                match JsonParser_JsonContinuation::<u8>::type_::<{ BitField_FastIterableState_0_2::base_kMask_14d5b }>(
                    JsonParser_JsonContinuations::<u8>::current(cont),
                ) {
                    kReturn => {
                        let mut t_2 =
                            JsonParser_JsonContinuations::<u8>::CloseAndEscape_Handle_Object(cont, value, val_node);
                        tuple_880f::op_assign_Handle_Object_Handle_Object_0(
                            &mut tie_Handle_Object_MaybeHandle_Object(
                                &raw mut value,
                                &raw mut (*this).parsed_val_node_,
                            ),
                            &raw mut t_2,
                        );
                        return MaybeHandle::<Object>::new_T_39::<Object>(value);
                    }
                    kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        *SmallVector_Handle_Object_16::back(property_val_node_stack) = val_node;
                        if Self::internal_Check_518_273db::<44>(this) {
                            // Parse the property key.
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<34>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_6d00d(
                                    this,
                                    JsonParser_JsonContinuations::<u8>::current(cont),
                                ),
                            );
                            SmallVector_Handle_Object_16::base_emplace_back_T_219_b70d1(
                                property_val_node_stack,
                                &mut Handle::<Object>::new(),
                            );
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_16abf::<58>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle::<Map>::new();
                        if JsonParser_JsonContinuations::<u8>::HasArrayFeedback::<
                            { BitField_FastIterableState_0_2::base_kMask_14d5b },
                        >(
                            cont, SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                .internal_op_deref_const_2e33d(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                        .internal_op_deref_const_2e33d(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow() as *const HeapObject,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback =
                                    internal_handle_T_Isolate_ptr_72_3c72b::<Map>(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle::<Object>::new_T_172::<JSObject>(
                            Self::internal_BuildJsonObject_1_JsonContinuation_ref_DirectHandle_Map_850_268f0(
                                this,
                                JsonParser_JsonContinuations::<u8>::current(cont),
                                DirectHandle::<Map>::internal_new_T_674_f08ef(feedback),
                            ),
                        );
                        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<3>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start =
                            JsonParser_JsonContinuation::<u8>::index(JsonParser_JsonContinuations::<u8>::current(cont));
                        let num_properties = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_)
                            .wrapping_sub(start) as i32;
                        let mut table = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::New::<
                            { internal_kMaxCapacity_4b0f4 },
                            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::internal_kEntrySize_36f10 },
                            { kElementsStartIndex },
                        >(
                            Self::isolate(this),
                            num_properties as u32,
                            allocation_type::kYoung,
                            USE_DEFAULT_MINIMUM_CAPACITY,
                        );
                        for i in 0..num_properties {
                            let property = SmallVector_JsonProperty_32::op_index(
                                &raw mut (*this).property_stack_,
                                start.wrapping_add(i as usize),
                            ) as *const JsonProperty;
                            let property_val_node = DirectHandle::<Object>::internal_new_T_674_f08ef(
                                *SmallVector_Handle_Object_16::op_index(
                                    property_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ),
                            );
                            let property_snapshot = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                            let key: DirectHandle<String_> = if (*property).string.is_index() {
                                Factory::Uint32ToString(Self::factory(this), (*property).string.index(), true)
                            } else {
                                DirectHandle::<String_>::internal_new_T_674_f08ef(
                                    Self::internal_MakeString_JsonString_ref_Handle_String__1f7cd(
                                        this,
                                        &raw const (*property).string,
                                        Handle::<String_>::new(),
                                    ),
                                )
                            };
                            table = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Put(
                                Self::isolate(this),
                                table,
                                DirectHandle::<Object>::new_T_669::<String_>(key),
                                &array_DirectHandle_Object_2 { __elems_: [property_val_node, property_snapshot] },
                            );
                        }
                        SmallVector_Handle_Object_16::base_resize_usize_5d183(property_val_node_stack, start);
                        let mut t_4 = JsonParser_JsonContinuations::<u8>::PopAndEscape_Handle_ObjectTwoHashTable(
                            cont, value, table,
                        );
                        tuple_fde6::op_assign_T::<ObjectTwoHashTable>(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_4,
                        );
                        SmallVector_JsonProperty_32::base_resize_usize_bca72(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        SmallVector_Handle_Object_16::base_emplace_back_T_219_b70d1(
                            element_val_node_stack,
                            &raw mut val_node,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::internal_Check_518_273db::<44>(this) {
                            break 'switch;
                        }
                        let start =
                            JsonParser_JsonContinuation::<u8>::index(JsonParser_JsonContinuations::<u8>::current(cont));
                        value = Self::BuildJsonArray(this, start);
                        if !Self::internal_Expect_optional_MessageTemplate_524_f6377::<5>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        let num_elements = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                            .wrapping_sub(start) as i32;
                        let val_node_and_snapshot_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                                num_elements.wrapping_mul(2) as u32,
                                allocation_type::kYoung,
                                AllocationHint::new(),
                            ),
                        );
                        let raw_val_node_and_snapshot_array =
                            val_node_and_snapshot_array.internal_op_deref_const_6bcd5();
                        for i in 0..num_elements {
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2) as u32,
                                (*SmallVector_Handle_Object_16::op_index(
                                    element_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ))
                                .internal_op_deref_const_2e33d(),
                                kDefaultMode,
                            );
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2).wrapping_add(1) as u32,
                                (*SmallVector_Handle_Object_128::op_index(
                                    &raw mut (*this).element_stack_,
                                    start.wrapping_add(i as usize),
                                ))
                                .internal_op_deref_const_2e33d(),
                                kDefaultMode,
                            );
                        }
                        SmallVector_Handle_Object_16::base_resize_usize_5d183(element_val_node_stack, start);
                        let mut t_6 = JsonParser_JsonContinuations::<u8>::PopAndEscape_DirectHandle_FixedArray(
                            cont,
                            value,
                            val_node_and_snapshot_array,
                        );
                        tuple_fde6::op_assign_T::<FixedArray>(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_6,
                        );
                        SmallVector_Handle_Object_128::base_resize_usize_5d183(&raw mut (*this).element_stack_, start);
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

    /// A JSON number (production JSONNumber) is a subset of the valid JavaScript
    /// decimal number literals.
    /// It includes an optional minus sign, must have at least one
    /// digit before and after a decimal point, may not have prefixed zeros (unless
    /// the integer part is zero), and may include an exponent part (e.g., "e-10").
    /// Hexadecimal and octal numbers are not allowed.
    pub unsafe fn internal_ParseJsonNumber_78842(this: *mut Self) -> Handle<Object> {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::internal_ParseJsonNumberAsDoubleOrSmi_f64_ptr_i32_ptr_d8fd6(
            this,
            &raw mut double_number,
            &raw mut smi_number,
        ) {
            return Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                Self::factory(this) as *mut FactoryBase<Factory>,
                double_number,
            ));
        }
        Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }

    /// Parses a number either as a double or a Smi, trying a fast 1-9 digit Smi
    /// scan first before falling back to `ParseGeneralJsonNumberAsDoubleOrSmi`.
    /// Returns true if it was a double, false if it was a Smi.
    #[inline(always)]
    pub unsafe fn internal_ParseJsonNumberAsDoubleOrSmi_f64_ptr_i32_ptr_d8fd6(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
    ) -> bool {
        let mut cursor = (*this).cursor_;
        let end = (*this).end_;
        let start = cursor;
        let negative = *cursor == b'-';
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
            let mut i = (*cursor as i32).wrapping_sub(b'0' as i32);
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

    /// Parses a general JSON number starting at `start` via `fast_float` (and
    /// canonicalizes Smi-representable results such as `1e2` into `*result_smi`).
    /// Returns true if it was a double, false if it was a Smi.
    pub unsafe fn ParseGeneralJsonNumberAsDoubleOrSmi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u8,
    ) -> bool {
        let end = (*this).end_;
        let kOptions = parse_options_t::<i8> { format: chars_format_::json, decimal_point: b'.' as i8, base: 10 };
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
            Self::ReparseJsonDoubleForError(this, start);
        }
        *result_smi = 0;
        false
    }

    pub unsafe fn ReparseJsonDoubleForError(this: *mut Self, start: *const u8) -> bool {
        let mut cursor = start;
        let end = (*this).end_;
        if *cursor == b'-' {
            cursor = cursor.add(1);
            if cursor == end || !IsDecimalDigit(*cursor as u32) {
                (*this).cursor_ = cursor;
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                        message_template::kJsonParseNoNumberAfterMinusSign,
                    ),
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                    this,
                    json_token::NUMBER,
                    __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
                );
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                        message_template::kJsonParseExponentPartMissingNumber,
                    ),
                );
                return true;
            }
            // We only reach here if a valid number with an exponent is immediately
            // followed by another 'e'/'E' (e.g. "1e1e"). The number itself is valid;
            // return false so the outer parser rejects the trailing 'e'.
            return false;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_DecodeString_SeqOneByteString_JsonString_ref_Handle_SeqOneByteString_Handle_S_5666b(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle<SeqOneByteString>,
        hint: Handle<String_>,
    ) -> Handle<String_> {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let dest = SeqOneByteString::GetChars(intermediate.internal_op_arrow_const_e867b().op_arrow(), no_gc);
        if !(*string).has_escape() {
            CopyChars_u8_u8(dest, (*this).chars_.offset((*string).start() as isize), (*string).length() as usize);
            return Handle::<String_>::new_T_172::<SeqOneByteString>(intermediate);
        }
        Self::internal_DecodeString_u8_u8_ptr_u32_u32_2299_4d2dd(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle::<String_>::new_T_172::<SeqOneByteString>(intermediate);
        }
        let data = base_Vector_d161b::<u8>::new_T_usize(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u8(data, DirectHandle::<String_>::internal_new_T_674_f08ef(hint)) {
            return hint;
        }
        Factory::InternalizeString::<SeqOneByteString>(Self::factory(this), intermediate)
    }

    pub unsafe fn internal_DecodeString_SeqTwoByteString_JsonString_ref_Handle_SeqTwoByteString_Handle_S_27ddd(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle<SeqTwoByteString>,
        hint: Handle<String_>,
    ) -> Handle<String_> {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let dest = SeqTwoByteString::GetChars(intermediate.internal_op_arrow_const_e867b().op_arrow(), no_gc);
        if !(*string).has_escape() {
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                dest,
                (*this).chars_.offset((*string).start() as isize),
                (*string).length() as usize,
            );
            return Handle::<String_>::new_T_172::<SeqTwoByteString>(intermediate);
        }
        Self::internal_DecodeString_u16_u16_ptr_u32_u32_2299_c4d3c(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle::<String_>::new_T_172::<SeqTwoByteString>(intermediate);
        }
        let data = base_Vector_d161b::<u16>::new_T_usize(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u16(data, DirectHandle::<String_>::internal_new_T_674_f08ef(hint)) {
            return hint;
        }
        Factory::InternalizeString::<SeqTwoByteString>(Self::factory(this), intermediate)
    }

    pub unsafe fn internal_MakeString_JsonString_ref_Handle_String__1f7cd(
        this: *mut Self,
        string: *const JsonString,
        hint: Handle<String_>,
    ) -> Handle<String_> {
        if (*string).length() == 0 {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
        }
        if (*string).length() == 1 {
            let mut first_char: u16 = 0;
            if !(*string).has_escape() {
                first_char = *(*this).chars_.offset((*string).start() as isize) as u16;
            } else {
                Self::internal_DecodeString_u16_u16_ptr_u32_u32_2299_c4d3c(
                    this,
                    &raw mut first_char,
                    (*string).start(),
                    1,
                );
            }
            return FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                Self::factory(this) as *mut FactoryBase<Factory>,
                first_char,
            );
        }
        if !(*string).has_escape() {
            let mut should_internalize = (*string).internalize();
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
                    rt::local!(key, SeqSubStringKey<SeqOneByteString>);
                    SeqSubStringKey::<SeqOneByteString>::ctor(
                        key,
                        (*this).isolate_,
                        DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                                (*this).source_,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                        (*string).start() as i32,
                        (*string).length() as i32,
                    );
                    let mut existing = StringTable::TryLookupKey_SeqOneByteSubStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        key,
                    );
                    if existing.__Cr_to_bool_const_b2e93() {
                        return Handle::<String_>::new_T_172::<InternalizedString>(
                            internal_handle_T_Isolate_ptr_72_3c72b::<InternalizedString>(
                                (*__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(
                                    &raw mut existing,
                                ))
                                .internal_op_deref_const_6bcd5(),
                                (*this).isolate_,
                            ),
                        );
                    }
                } else {
                    let chars = base_Vector_d161b::<u8>::new_T_usize(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    rt::local!(key, SequentialStringKey<u8>);
                    SequentialStringKey::<u8>::ctor(key, chars, HashSeed::new_Isolate_ptr((*this).isolate_));
                    let mut existing = StringTable::TryLookupKey_OneByteStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        key,
                    );
                    if existing.__Cr_to_bool_const_b2e93() {
                        return Handle::<String_>::new_T_172::<InternalizedString>(
                            internal_handle_T_Isolate_ptr_72_3c72b::<InternalizedString>(
                                (*__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(
                                    &raw mut existing,
                                ))
                                .internal_op_deref_const_6bcd5(),
                                (*this).isolate_,
                            ),
                        );
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = base_Vector_d161b::<u8>::new_T_usize(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    if Matches_u8(data, DirectHandle::<String_>::internal_new_T_674_f08ef(hint)) {
                        return hint;
                    }
                }
                if (*this).chars_may_relocate_ {
                    return Factory::InternalizeSubString_SeqOneByteString_Handle(
                        Self::factory(this),
                        internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                            (*this).source_,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*string).start(),
                        (*string).length(),
                    );
                }
                let chars = base_Vector_d161b::<u8>::new_T_usize(
                    (*this).chars_.offset((*string).start() as isize),
                    (*string).length() as usize,
                );
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_Vector_const_u8_27337(
                        Self::factory(this) as *mut FactoryBase<Factory>,
                        chars,
                    ),
                );
            }
        }
        if if size_of::<u8>() == 1 {
            !(*string).needs_conversion() as isize
        } else {
            (*string).needs_conversion() as isize
        } != 0
        {
            let intermediate =
                FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*string).length(),
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked();
            return Self::internal_DecodeString_SeqOneByteString_JsonString_ref_Handle_SeqOneByteString_Handle_S_5666b(
                this,
                string,
                intermediate,
                hint,
            );
        }
        let intermediate =
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Self::factory(this) as *mut FactoryBase<Factory>,
                (*string).length(),
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
        Self::internal_DecodeString_SeqTwoByteString_JsonString_ref_Handle_SeqTwoByteString_Handle_S_27ddd(
            this,
            string,
            intermediate,
            hint,
        )
    }

    pub unsafe fn internal_DecodeString_u8_u8_ptr_u32_u32_2299_4d2dd(
        this: *mut Self,
        mut sink: *mut u8,
        start: u32,
        mut length: u32,
    ) {
        let mut cursor = (*this).chars_.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find_const_u8_ptr_i8(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            __Cr_copy_n_T_usize_T_85_fb7cf::<u8>(cursor, to_copy, sink);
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

    pub unsafe fn internal_DecodeString_u16_u16_ptr_u32_u32_2299_c4d3c(
        this: *mut Self,
        mut sink: *mut u16,
        start: u32,
        mut length: u32,
    ) {
        let mut cursor = (*this).chars_.offset(start as isize);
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

    /// A JSON string (production JSONString) is subset of valid JavaScript string
    /// literals. The string must only be double-quoted (not single-quoted), and
    /// the only allowed backslash-escapes are ", /, \, b, f, n, r, t and
    /// four-digit hex escapes (uXXXX). Any other use of backslashes is invalid.
    pub unsafe fn internal_ScanJsonString_bool_7cf16(this: *mut Self, needs_internalization: bool) -> JsonString {
        let start = Self::position(this);
        let mut offset = start;
        let mut has_escape = false;
        let mut bits: u32 = 0;
        // SIMD constants for string scanning, hoisted out of the loop.
        let tag = rt::room!(Simd<u8, 16>);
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
                        let input = LoadU::<u8, 16>(tag, (*this).cursor_);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = Or_1978::<u8, 16>(
                            Or_1978::<u8, 16>(Lt_Vec128_u8_16(input, mask_0x20), Eq_Vec128_u8_16(input, mask_quote)),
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseUnterminatedString),
                );
                break;
            }
            if *(*this).cursor_ == b'"' {
                let end = Self::position(this);
                Self::advance(this);
                let length = end.wrapping_sub(offset);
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
                let c = Self::internal_NextCharacter_b07ac(this);
                if !IsInRange_u32_i32(c, 0, Latin1::kMaxChar as i32) {
                    Self::internal_ReportUnexpectedCharacter_u32_0b434(this, c);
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
                        let value = Self::internal_ScanUnicodeCharacter_8bf8a(this);
                        if value == kInvalidUnicodeCharacter {
                            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                                this,
                                json_token::ILLEGAL,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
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
                        Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                            this,
                            json_token::ILLEGAL,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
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
            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
                this,
                json_token::ILLEGAL,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }

    pub unsafe fn internal_Parse_Isolate_ptr_Handle_String__Handle_Object_option_47921(
        isolate: *mut Isolate,
        source: Handle<String_>,
        reviver: Handle<Object>,
        script_details: __Cr_optional_695cf<ScriptDetails, __optional_move_base_ScriptDetails_1>,
    ) -> MaybeHandle<Object> {
        let _high_throughput_scope = rt::scoped(HighAllocationThroughputScope::new(V8::GetCurrentPlatform()));
        let mut collect_source_strings = IsCallable(reviver.internal_op_deref_const_2e33d());
        if IsJSFunction(reviver.internal_op_deref_const_2e33d()) {
            let reviver_sfi = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::shared(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        reviver.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                isolate,
            );
            if SharedFunctionInfo::CanOnlyAccessFixedFormalParameters(
                reviver_sfi.internal_op_arrow_const_e867b().op_arrow(),
            ) && SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
                reviver_sfi.internal_op_arrow_const_e867b().op_arrow(),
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
        let mut result = Handle::<Object>::new();
        let val_node: MaybeHandle<Object>;
        {
            rt::local!(parser, Self);
            Self::internal_ctor_Isolate_ptr_Handle_String__optional_ScriptDetai_05cb0(
                parser,
                isolate,
                source,
                script_details,
            );
            let _parser = rt::guard(parser);
            if !Self::internal_ParseJson_bool_56743(parser, collect_source_strings)
                .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            val_node = (*parser).parsed_val_node_;
            if (*v8_flags.p()).trace_json_parse_internalization.to_bool() {
                PrintF(c"[JSON.parse internalization] source length=%d remaining budget for heuristic-based string internalization=%u\n".as_ptr(), rt::va!(String_::length(source.internal_op_arrow_const_e867b().op_arrow()), (*parser).remaining_heuristic_internalizations_));
            }
        }
        if IsCallable(reviver.internal_op_deref_const_2e33d()) {
            return JsonParseInternalizer::Internalize(
                isolate,
                DirectHandle::<Object>::internal_new_T_674_f08ef(result),
                reviver,
                source,
                val_node,
                collect_source_strings,
            );
        }
        MaybeHandle::<Object>::new_T_39::<Object>(result)
    }

    #[inline]
    pub unsafe fn internal_CheckRawJson_Isolate_ptr_Handle_String__8f84d(
        isolate: *mut Isolate,
        source: Handle<String_>,
    ) -> bool {
        rt::temp!(t_1, Self);
        Self::internal_ctor_Isolate_ptr_Handle_String__optional_ScriptDetai_05cb0(
            t_1.p(),
            isolate,
            source,
            __Cr_optional_695cf::<ScriptDetails, __optional_move_base_ScriptDetails_1>::__Cr_new_nullopt_t_5c5bd(
                nullopt,
            ),
        );
        Self::internal_ParseRawJson_a600d(t_1.live())
    }

    #[inline]
    pub unsafe fn internal_CurrentCharacter_const_f0ce8(this: *const Self) -> u32 {
        if Self::is_at_end(this) {
            return kEndOfString;
        }
        *(*this).cursor_ as u32
    }

    #[inline]
    pub unsafe fn internal_NextCharacter_b07ac(this: *mut Self) -> u32 {
        Self::advance(this);
        Self::internal_CurrentCharacter_const_f0ce8(this)
    }

    #[inline(always)]
    pub unsafe fn internal_ExpectNext_13_optional_MessageTemplate_540_4987d(
        this: *mut Self,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        let mut cursor = LocalCursor::<u8>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_13_LocalCursor_u8_ref(this, &raw mut cursor, errorMessage)
    }

    pub const internal_kMinOriginalSourceLengthForContext_e320a: i32 = kMaxContextCharacters * 2 + 1;

    #[inline]
    pub unsafe fn internal_UpdatePointersCallback_void_ptr_c5d70(parser: *mut rt::c_void) {
        Self::internal_UpdatePointers_1bca2(parser as *mut Self);
    }

    #[inline]
    pub unsafe fn internal_UpdatePointers_1bca2(this: *mut Self) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let chars = SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                (*this).source_,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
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

impl JsonParser<u16> {
    pub unsafe fn internal_ctor_Isolate_ptr_Handle_String__optional_ScriptDetai_f26f8(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String_>,
        script_details: __Cr_optional_695cf<ScriptDetails, __optional_move_base_ScriptDetails_1>,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_constructor_ = Isolate::object_function((*this).isolate_);
        (*this).original_source_ = source;
        (*this).source_ = Handle::<String_>::new();
        (*this).script_details_ = script_details;
        (*this).parsed_val_node_ = MaybeHandle::<Object>::new();
        SmallVector_Handle_Object_128::ctor::<{ base_kInlineSize_2d434 }>(&raw mut (*this).element_stack_);
        SmallVector_JsonProperty_32::ctor::<{ base_kInlineSize_ac348 }>(&raw mut (*this).property_stack_);
        SmallVector_f64_64::ctor::<{ base_kInlineSize_092cb }>(&raw mut (*this).double_elements_);
        SmallVector_i32_64::ctor::<{ base_kInlineSize_092cb }>(&raw mut (*this).smi_elements_);
        (*this).remaining_heuristic_internalizations_ =
            (*v8_flags.p()).json_parse_max_heuristically_internalized_strings.to_u32();
        let mut start: usize = 0;
        let length = String_::length(source.internal_op_arrow_const_e867b().op_arrow()) as usize;
        if IsSlicedString_Tagged_HeapObject(source.internal_op_deref_const_a21ff().base) {
            let string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                source.internal_op_deref_const_a21ff(),
                SourceLocation::CurrentIfDebug(),
            );
            start = SlicedString::offset(string.op_arrow()) as usize;
            let mut parent = SlicedString::parent(string.op_arrow());
            if IsThinString_Tagged_HeapObject(parent.base) {
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                    &raw mut parent,
                    ThinString::actual(
                        internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                            parent,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                );
            }
            (*this).source_ = internal_handle_T_Isolate_ptr_72_3c72b::<String_>(parent, isolate);
        } else {
            (*this).source_ = String_::Flatten_String__Handle(isolate, source, allocation_type::kYoung);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new_Tagged_String_((*this).source_.internal_op_deref_const_a21ff()).IsExternal() {
            (*this).chars_ = ExternalTwoByteString::GetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalTwoByteString>(
                    (*this).source_.internal_op_deref_const_a21ff(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            (*this).chars_may_relocate_ = false;
        } else {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            LocalHeap::AddGCEpilogueCallback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::internal_UpdatePointersCallback_void_ptr_84194),
                this as *mut rt::c_void,
                GCCallbacksInSafepoint::kAll,
            );
            (*this).chars_ = SeqTwoByteString::GetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqTwoByteString>(
                    (*this).source_.internal_op_deref_const_a21ff(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                no_gc,
            );
            (*this).chars_may_relocate_ = true;
        }
        (*this).cursor_ = (*this).chars_.add(start);
        (*this).end_ = (*this).cursor_.add(length);
    }

    pub unsafe fn internal_IsSpecialString_9f342(this: *mut Self) -> bool {
        // The special cases are undefined, NaN, Infinity, and {} being passed to the
        // parse method
        let offset: i32 =
            if IsSlicedString_Tagged_HeapObject((*this).original_source_.internal_op_deref_const_a21ff().base) {
                SlicedString::offset(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        (*this).original_source_.internal_op_deref_const_a21ff(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                0
            };
        let length = String_::length((*this).original_source_.internal_op_arrow_const_e867b().op_arrow()) as usize;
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

    pub unsafe fn internal_GetErrorMessageWithEllipses_DirectHandle_Object_ref_DirectHandle_Object_ref_983fc(
        this: *mut Self,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        let factory = Self::factory(this);
        *arg = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                factory as *mut FactoryBase<Factory>,
                *(*this).cursor_,
            ),
        );
        let origin_source_length =
            String_::length((*this).original_source_.internal_op_arrow_const_e867b().op_arrow()) as i32;
        // Only provide context for strings with at least
        // kMinOriginalSourceLengthForContext characters in length.
        let message: MessageTemplate;
        if origin_source_length >= Self::internal_kMinOriginalSourceLengthForContext_0e6d3 {
            let mut substring_start: i32 = 0;
            let mut substring_end = origin_source_length;
            if pos < kMaxContextCharacters {
                message = message_template::kJsonParseUnexpectedTokenStartStringWithContext;
                // Output the string followed by ellipses.
                substring_end = pos.wrapping_add(kMaxContextCharacters);
            } else if pos >= kMaxContextCharacters && pos < origin_source_length.wrapping_sub(kMaxContextCharacters) {
                message = message_template::kJsonParseUnexpectedTokenSurroundStringWithContext;
                // Add context before and after position of bad token surrounded by
                // ellipses.
                substring_start = pos.wrapping_sub(kMaxContextCharacters);
                substring_end = pos.wrapping_add(kMaxContextCharacters);
            } else {
                message = message_template::kJsonParseUnexpectedTokenEndStringWithContext;
                // Add ellipses followed by some context before bad token.
                substring_start = pos.wrapping_sub(kMaxContextCharacters);
            }
            *arg2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::NewSubString_String__Handle(
                factory,
                (*this).original_source_,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>((*this).original_source_);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = message_template::kJsonParseUnexpectedTokenShortString;
        }
        message
    }

    pub unsafe fn internal_LookUpErrorMessageForJsonToken_JsonToken_DirectHandle_Object_ref_DirectHandle__24ed4(
        this: *mut Self,
        token: JsonToken,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        let message: MessageTemplate = match token {
            json_token::EOS => message_template::kJsonParseUnexpectedEOS,
            json_token::NUMBER => message_template::kJsonParseUnexpectedTokenNumber,
            json_token::STRING => message_template::kJsonParseUnexpectedTokenString,
            _ => {
                // Output entire string without ellipses and don't provide the token
                // that was unexpected because it makes the error messages more confusing
                if Self::internal_IsSpecialString_9f342(this) {
                    *arg = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>((*this).original_source_);
                    message_template::kJsonParseShortString
                } else {
                    Self::internal_GetErrorMessageWithEllipses_DirectHandle_Object_ref_DirectHandle_Object_ref_983fc(
                        this, arg, arg2, pos,
                    )
                }
            }
        };
        message
    }

    pub unsafe fn internal_CalculateFileLocation_DirectHandle_Object_ref_DirectHandle_Object_ref_a7625(
        this: *mut Self,
        line: *mut DirectHandle<Object>,
        column: *mut DirectHandle<Object>,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start = (*this).chars_.offset(if IsSlicedString_Tagged_HeapObject(
            (*this).original_source_.internal_op_deref_const_a21ff().base,
        ) {
            SlicedString::offset(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                    (*this).original_source_.internal_op_deref_const_a21ff(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        } else {
            0i32
        } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = (*this).cursor_; // cursor_ points to the position of the error.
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
        *line =
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(line_number), Self::isolate(this)));
        *column = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(column_number),
            Self::isolate(this),
        ));
    }

    pub unsafe fn internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
        this: *mut Self,
        token: JsonToken,
        mut errorMessage: __Cr_optional_15d95<i32>,
    ) {
        // Some exception (for example stack overflow) was already thrown.
        if Isolate::has_exception((*this).isolate_) {
            return;
        }
        // Parse failed. Current character is the unexpected token.
        let factory = Self::factory(this);
        let offset: i32 =
            if IsSlicedString_Tagged_HeapObject((*this).original_source_.internal_op_deref_const_a21ff().base) {
                SlicedString::offset(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        (*this).original_source_.internal_op_deref_const_a21ff(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                0
            };
        let pos = (Self::position(this) as i32).wrapping_sub(offset);
        let mut arg = DirectHandle::<Object>::new();
        let mut arg2 = DirectHandle::<Object>::new();
        let mut arg3 = DirectHandle::<Object>::new();
        let message: MessageTemplate = if errorMessage.__Cr_to_bool_const_b2e93() {
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut errorMessage)
        } else {
            Self::internal_LookUpErrorMessageForJsonToken_JsonToken_DirectHandle_Object_ref_DirectHandle__24ed4(
                this,
                token,
                &raw mut arg,
                &raw mut arg2,
                pos,
            )
        };
        if arg.is_null() && message != message_template::kJsonParseUnexpectedEOS {
            arg = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(pos), Self::isolate(this)));
            Self::internal_CalculateFileLocation_DirectHandle_Object_ref_DirectHandle_Object_ref_a7625(
                this,
                &raw mut arg2,
                &raw mut arg3,
            );
        }
        let script = FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
            factory as *mut FactoryBase<Factory>,
            DirectHandle_Union_String__Undefined::internal_new_T_674_84c5b::<String_>((*this).original_source_),
            script_event_type::kCreate,
        );
        if __optional_storage_base_ScriptDetails::__Cr_has_value_const_8f61d(
            &raw const (*this).script_details_.base.base.base.base.base,
        ) {
            let details = __Cr_optional_695cf::<ScriptDetails, __optional_move_base_ScriptDetails_1>::__Cr_value_5a4c3(
                &raw mut (*this).script_details_,
            ) as *const ScriptDetails;
            Script::set_origin_options(script.internal_op_arrow_const_e867b().op_arrow(), (*details).origin_options);
            let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            SetScriptFieldsFromDetails(
                (*this).isolate_,
                script.internal_op_deref_const_a21ff(),
                details,
                &raw mut no_gc,
            );
        } else {
            rt::local!(it, DebuggableStackFrameIterator);
            DebuggableStackFrameIterator::ctor(it, (*this).isolate_);
            if !DebuggableStackFrameIterator::done(it) && DebuggableStackFrameIterator::is_javascript(it) {
                rt::local!(summary, FrameSummary);
                DebuggableStackFrameIterator::GetTopValidFrame(summary, it);
                let _summary = rt::guard(summary);
                Script::set_eval_from_shared(
                    script.internal_op_arrow_const_e867b().op_arrow(),
                    JSFunction::shared(
                        FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary))
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                if IsScript(FrameSummary::script(summary).internal_op_deref_const_2e33d()) {
                    Script::set_origin_options(
                        script.internal_op_arrow_const_e867b().op_arrow(),
                        Script::origin_options(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                                FrameSummary::script(summary).internal_op_deref_const_2e33d(),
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
        Debug::OnCompileError(
            Isolate::debug(Self::isolate(this)),
            DirectHandle::<Script>::internal_new_T_674_f08ef(script),
        );
        rt::local!(location, MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(location, script, pos, pos.wrapping_add(1));
        let mut args: [DirectHandle<Object>; 3] = [arg, arg2, arg3];
        let mut num_args: usize = 0;
        while num_args < rt::len(&raw const args)
            && !(*(&raw mut args as *mut DirectHandle<Object>).add(num_args)).is_null()
        {
            num_args = num_args.wrapping_add(1);
        }
        Isolate::ThrowAt(
            Self::isolate(this),
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                Factory::NewSyntaxError_Vector_const_DirectHandle_Object(
                    factory,
                    message,
                    base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
                        &raw mut args as *mut DirectHandle<Object>,
                        num_args,
                    )
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                ),
            ),
            location,
        );
        // Move the cursor to the end so we won't be able to proceed parsing.
        (*this).cursor_ = (*this).end_;
    }

    pub unsafe fn internal_ReportUnexpectedCharacter_u32_b453f(this: *mut Self, c: u32) {
        let mut token = json_token::ILLEGAL;
        if c == kEndOfString {
            token = json_token::EOS;
        } else if c <= Latin1::kMaxChar as u32 {
            token = *(one_char_json_tokens.p() as *const JsonToken).offset(c as isize);
        }
        Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
            this,
            token,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
        );
    }

    pub unsafe fn internal_dtor_022f7(this: *mut Self) {
        if (*this).chars_may_relocate_ {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::RemoveGCEpilogueCallback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::internal_UpdatePointersCallback_void_ptr_84194),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        SmallVector_i32_64::base_dtor_3888b(&raw mut (*this).smi_elements_);
        SmallVector_f64_64::base_dtor_3888b(&raw mut (*this).double_elements_);
        SmallVector_JsonProperty_32::base_dtor_3888b(&raw mut (*this).property_stack_);
        SmallVector_Handle_Object_128::base_dtor_3888b(&raw mut (*this).element_stack_);
    }

    pub unsafe fn internal_ParseJson_bool_636f9(
        this: *mut Self,
        should_track_json_source: bool,
    ) -> MaybeHandle<Object> {
        let mut result = Handle::<Object>::new();
        if should_track_json_source {
            if !Self::internal_ParseJsonValue_1_1723_be21b(this).internal_To_T_const_80_722a3(&raw mut result) {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        } else if !Self::internal_ParseJsonValueRecursive_Handle_Map_43b22(this, Handle::<Map>::new())
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !Self::internal_ExpectNext_13_optional_MessageTemplate_540_6a445(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                message_template::kJsonParseUnexpectedNonWhiteSpaceCharacter,
            ),
        ) {
            return MaybeHandle::<Object>::new();
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle::<Object>::new();
        }
        MaybeHandle::<Object>::new_T_39::<Object>(result)
    }

    pub unsafe fn internal_GetNextNonWhitespaceToken_f4388(this: *mut Self) {
        let mut local_next = json_token::EOS;
        (*this).cursor_ = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_c02b5(
            (*this).cursor_,
            (*this).end_,
            JsonParser_GetNextNonWhitespaceToken_Lambda::<u16> {
                local_next: &raw mut local_next,
                _of: std::marker::PhantomData,
            },
        );
        (*this).next_ = local_next;
    }

    pub unsafe fn internal_ScanUnicodeCharacter_956db(this: *mut Self) -> u32 {
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let digit = HexValue(Self::internal_NextCharacter_8db58(this));
            if digit < 0 {
                return kInvalidUnicodeCharacter;
            }
            value = value.wrapping_mul(16).wrapping_add(digit as u32);
        }
        value
    }

    pub unsafe fn internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u16>,
    ) -> JsonString {
        let start = (*this).cursor_;
        let mut first = Self::internal_CurrentCharacter_const_71f0f(this);
        if first == 92 && Self::internal_NextCharacter_8db58(this) == b'u' as u32 {
            first = Self::internal_ScanUnicodeCharacter_956db(this);
        }
        if IsDecimalDigit(first) {
            if first == b'0' as u32 {
                if Self::internal_NextCharacter_8db58(this) == b'"' as u32 {
                    Self::advance(this);
                    // Record element information.
                    (*cont).elements = (*cont).elements.wrapping_add(1);
                    return JsonString::new_u32(0);
                }
            } else {
                let mut index = first.wrapping_sub(b'0' as u32);
                loop {
                    (*this).cursor_ = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_a4ca1(
                        (*this).cursor_.add(1),
                        (*this).end_,
                        JsonParser_ScanJsonPropertyKey_Lambda::<u16> {
                            index: &raw mut index,
                            _of: std::marker::PhantomData,
                        },
                    );
                    if Self::internal_CurrentCharacter_const_71f0f(this) == b'"' as u32 {
                        Self::advance(this);
                        // Record element information.
                        (*cont).elements = (*cont).elements.wrapping_add(1);
                        (*cont).max_index = (*cont).max_index.max(index);
                        return JsonString::new_u32(index);
                    }
                    if Self::internal_CurrentCharacter_const_71f0f(this) == 92
                        && Self::internal_NextCharacter_8db58(this) == b'u' as u32
                    {
                        let c = Self::internal_ScanUnicodeCharacter_956db(this);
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
        Self::internal_ScanJsonString_bool_fd496(this, true)
    }

    pub unsafe fn internal_BuildJsonObject_0_JsonContinuation_ref_DirectHandle_Map_850_9f3a8(
        this: *mut Self,
        cont: *const JsonParser_JsonContinuation<u16>,
        mut feedback: DirectHandle<Map>,
    ) -> Handle<JSObject> {
        let mut feedback_was_deprecated = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_JsonContinuation::<u16>::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = length.wrapping_sub((*cont).elements as i32);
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
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
        {
            // fast_keys_matched guarantees exact descriptor count alignment.
            let mut fast_path_valid = true;
            let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details = DescriptorArray::GetDetails(
                    descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    descriptor_index,
                );
                // Fast iterable keys (kJsonFast) are guaranteed to be in-object data
                // fields.
                let mut value = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .internal_op_deref_const_2e33d();
                let rep = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(
                            descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            descriptor_index,
                        ),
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
                    MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                        DirectHandle::<AllocationSite>::null(),
                    ),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                let raw_object = object.internal_op_deref_const_a21ff();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                        roots.empty_fixed_array(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .internal_op_deref_const_2e33d();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
        let mut elements_kind = HOLEY_ELEMENTS;
        // First store the elements.
        let elements: Handle<FixedArrayBase> = if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1((*this).isolate_, (*cont).elements, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    elms.internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.internal_op_arrow_const_e867b().op_arrow(),
                    (*cont).max_index,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Handle::<JSObject>::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                Handle::<FixedArrayBase>::new_T_172::<NumberDictionary>(elms)
            } else {
                let elms = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements = elms.internal_op_deref_const_a21ff();
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.internal_op_deref_const_1a7e3(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                Handle::<FixedArrayBase>::new_T_172::<FixedArray>(elms)
            }
        } else {
            Handle::<FixedArrayBase>::new_T_172::<FixedArray>(FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ))
        };
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        rt::local!(js_data_object_builder, JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kHeapNumbersGuaranteedUniquelyOwned,
        );
        let mut it = JsonParser_NamedPropertyIterator::<u16>::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_8d966(js_data_object_builder, &raw mut it, MaybeDirectHandle::<FixedArrayBase>::new_T_263::<FixedArrayBase>(elements))
    }

    pub unsafe fn internal_BuildJsonObject_1_JsonContinuation_ref_DirectHandle_Map_850_10950(
        this: *mut Self,
        cont: *const JsonParser_JsonContinuation<u16>,
        mut feedback: DirectHandle<Map>,
    ) -> Handle<JSObject> {
        let mut feedback_was_deprecated = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            feedback = Map::Update((*this).isolate_, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonParser_JsonContinuation::<u16>::index(cont);
        let length = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_).wrapping_sub(start) as i32;
        let named_length = length.wrapping_sub((*cont).elements as i32);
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
            && IsFastElementsKind(Map::elements_kind(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
        {
            // fast_keys_matched guarantees exact descriptor count alignment.
            let mut fast_path_valid = true;
            let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(feedback.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details = DescriptorArray::GetDetails(
                    descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    descriptor_index,
                );
                // Fast iterable keys (kJsonFast) are guaranteed to be in-object data
                // fields.
                let mut value = (*SmallVector_JsonProperty_32::op_index(
                    &raw mut (*this).property_stack_,
                    start.wrapping_add(i as usize),
                ))
                .value
                .internal_op_deref_const_2e33d();
                let rep = details.representation();
                if !Object::FitsRepresentation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.IsHeapObject()
                    && !FieldType::NowContains(
                        DescriptorArray::GetFieldType(
                            descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            descriptor_index,
                        ),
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
                    MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                        DirectHandle::<AllocationSite>::null(),
                    ),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                let raw_object = object.internal_op_deref_const_a21ff();
                let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
                JSObject::set_elements(
                    raw_object.op_arrow(),
                    internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                        roots.empty_fixed_array(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                let mut hn_allocator =
                    FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
                let _hn_allocator = rt::guard(&raw mut hn_allocator);
                let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
                for i in 0..length {
                    let mut value = (*SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .internal_op_deref_const_2e33d();
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
        let mut elements_kind = HOLEY_ELEMENTS;
        // First store the elements.
        let elements: Handle<FixedArrayBase> = if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if ShouldConvertToSlowElements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1((*this).isolate_, (*cont).elements, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    NumberDictionary::UncheckedSet(
                        (*this).isolate_,
                        DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::SetInitialNumberOfElements(
                    elms.internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase,
                    (*cont).elements as i32,
                );
                NumberDictionary::UpdateMaxNumberKey(
                    elms.internal_op_arrow_const_e867b().op_arrow(),
                    (*cont).max_index,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Handle::<JSObject>::null()),
                );
                elements_kind = DICTIONARY_ELEMENTS;
                Handle::<FixedArrayBase>::new_T_172::<NumberDictionary>(elms)
            } else {
                let elms = FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*cont).max_index.wrapping_add(1),
                    allocation_type::kYoung,
                );
                let raw_elements = elms.internal_op_deref_const_a21ff();
                for i in 0..length {
                    let property = SmallVector_JsonProperty_32::op_index(
                        &raw mut (*this).property_stack_,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        raw_elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        value.internal_op_deref_const_1a7e3(),
                        SKIP_WRITE_BARRIER,
                    );
                }
                Handle::<FixedArrayBase>::new_T_172::<FixedArray>(elms)
            }
        } else {
            Handle::<FixedArrayBase>::new_T_172::<FixedArray>(FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ))
        };
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        rt::local!(js_data_object_builder, JSDataObjectBuilder);
        JSDataObjectBuilder::ctor(
            js_data_object_builder,
            (*this).isolate_,
            elements_kind,
            named_length,
            feedback,
            JSDataObjectBuilder::kNormalHeapNumbers,
        );
        let mut it = JsonParser_NamedPropertyIterator::<u16>::new(
            this,
            SmallVector_JsonProperty_32::begin(&raw mut (*this).property_stack_).add(start),
            SmallVector_JsonProperty_32::end(&raw mut (*this).property_stack_),
        );
        JSDataObjectBuilder::internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_8d966(js_data_object_builder, &raw mut it, MaybeDirectHandle::<FixedArrayBase>::new_T_263::<FixedArrayBase>(elements))
    }

    pub unsafe fn internal_ParseRawJson_67277(this: *mut Self) -> bool {
        if Self::is_at_end(this) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewSyntaxError(Isolate::factory((*this).isolate_), message_template::kInvalidRawJsonValue)
                        .internal_op_deref_const_a21ff()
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
                Self::internal_ScanJsonString_bool_fd496(this, false);
            }
            json_token::NUMBER => {
                Self::internal_ParseJsonNumber_c8db2(this);
            }
            json_token::TRUE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(this, c"true".as_ptr() as *const [i8; 5]);
            }
            json_token::FALSE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<6>(this, c"false".as_ptr() as *const [i8; 6]);
            }
            json_token::NULL_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            }
            _ => {
                Self::internal_ReportUnexpectedCharacter_u32_b453f(
                    this,
                    Self::internal_CurrentCharacter_const_71f0f(this),
                );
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
                        .internal_op_deref_const_a21ff()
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

    #[inline(always)]
    pub unsafe fn internal_ParseJsonValueRecursive_Handle_Map_43b22(
        this: *mut Self,
        feedback: Handle<Map>,
    ) -> MaybeHandle<Object> {
        Self::internal_GetNextNonWhitespaceToken_f4388(this);
        match Self::peek(this) {
            json_token::NUMBER => {
                return MaybeHandle::<Object>::new_T_39::<Object>(Self::internal_ParseJsonNumber_c8db2(this));
            }
            json_token::STRING => {
                Self::Consume(this, json_token::STRING);
                return MaybeHandle::<Object>::new_T_39::<String_>(
                    Self::internal_MakeString_JsonString_ref_Handle_String__50a89(
                        this,
                        &Self::internal_ScanJsonString_bool_fd496(this, false),
                        Handle::<String_>::new(),
                    ),
                );
            }
            json_token::TRUE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(this, c"true".as_ptr() as *const [i8; 5]);
                return MaybeHandle::<Object>::new_T_39::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            json_token::FALSE_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<6>(this, c"false".as_ptr() as *const [i8; 6]);
                return MaybeHandle::<Object>::new_T_39::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            json_token::NULL_LITERAL => {
                Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(this, c"null".as_ptr() as *const [i8; 5]);
                return MaybeHandle::<Object>::new_T_39::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            json_token::LBRACE => return Self::internal_ParseJsonObject_Handle_Map_06a86(this, feedback),
            json_token::LBRACK => return Self::internal_ParseJsonArray_8ba28(this),
            json_token::COLON
            | json_token::COMMA
            | json_token::ILLEGAL
            | json_token::RBRACE
            | json_token::RBRACK
            | json_token::EOS => {
                Self::internal_ReportUnexpectedCharacter_u32_b453f(
                    this,
                    Self::internal_CurrentCharacter_const_71f0f(this),
                );
                // Pop the continuation stack to correctly tear down handle scopes.
                return MaybeHandle::<Object>::new();
            }
            json_token::WHITESPACE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn SkipWhitespace_LocalCursor_u16_ref(this: *mut Self, cursor: *mut LocalCursor<u16>) {
        let end = (*this).end_;
        if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < end && LocalCursor::<u16>::op_deref(cursor) <= b' ' as u16 {
            while *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < end
                && GetTokenForCharacter_u16(LocalCursor::<u16>::op_deref(cursor)) == json_token::WHITESPACE
            {
                LocalCursor::<u16>::op_inc(cursor);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn Check_13_LocalCursor_u16_ref(this: *mut Self, cursor: *mut LocalCursor<u16>) -> bool {
        if Self::IsNextToken(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            return true;
        }
        Self::SkipWhitespace_LocalCursor_u16_ref(this, cursor);
        if Self::IsNextToken(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            return true;
        }
        (*this).next_ = if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor::<u16>::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_13_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        if Self::Check_13_LocalCursor_u16_ref(this, cursor) {
            return true;
        }
        LocalCursor::<u16>::Release(cursor);
        Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
            this,
            Self::peek(this),
            errorMessage,
        );
        false
    }

    #[inline(always)]
    pub unsafe fn FastKeyMatch_u16_ptr(
        this: *mut Self,
        key_chars: *const u8,
        key_length: u32,
        cursor: *const u16,
    ) -> bool {
        (key_length as usize) < rt::ptr_diff((*this).end_, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"' as u16
            && CompareCharsEqual_u8_u16(key_chars, cursor, key_length as usize)
    }

    #[inline(always)]
    pub unsafe fn internal_FastKeyMatch_u8_ptr_u32_JsonString_3da2a(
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

    #[inline(always)]
    pub unsafe fn internal_ParseJsonPropertyValue_JsonString_ref_de11b(
        this: *mut Self,
        key: *const JsonString,
    ) -> bool {
        if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<58>(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                message_template::kJsonParseExpectedColonAfterPropertyName,
            ),
        ) {
            return false;
        }
        let mut value = Handle::<Object>::new();
        if !Self::internal_ParseJsonValueRecursive_Handle_Map_43b22(this, Handle::<Map>::new())
            .internal_ToHandle_T_const_64_1503d(&raw mut value)
        {
            return false;
        }
        SmallVector_JsonProperty_32::emplace_back_JsonString_ref_Handle_Object_ref(
            &raw mut (*this).property_stack_,
            key,
            &raw mut value,
        );
        true
    }

    #[inline(always)]
    pub unsafe fn ParseFastJsonString_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
    ) -> MaybeHandle<Object> {
        let end = (*this).end_;
        LocalCursor::<u16>::op_inc(cursor);
        if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) == end {
            LocalCursor::<u16>::Release(cursor);
            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                this,
                json_token::ILLEGAL,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseUnterminatedString),
            );
            return MaybeHandle::<Object>::new();
        }
        if LocalCursor::<u16>::op_deref(cursor) == b'"' as u16 {
            LocalCursor::<u16>::op_inc(cursor);
            return MaybeHandle::<Object>::new_T_39::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) >= 2
            && *(*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1) == b'"' as u16
            && LocalCursor::<u16>::op_deref(cursor) >= 0x20
            && LocalCursor::<u16>::op_deref(cursor) != 92
            && (size_of::<u16>() == 1 || LocalCursor::<u16>::op_deref(cursor) as i32 <= String_::kMaxOneByteCharCode)
        {
            let c = LocalCursor::<u16>::op_deref(cursor);
            LocalCursor::<u16>::op_add_assign(cursor, 2);
            return MaybeHandle::<Object>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    c,
                ),
            );
        }
        let mut suspend = rt::room!(LocalCursor_SuspendScope<u16>);
        LocalCursor::<u16>::Suspend(&raw mut suspend, cursor);
        let _suspend = rt::guard(&raw mut suspend);
        let str_ = Self::internal_ScanJsonString_bool_fd496(this, false);
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle::<Object>::new();
        }
        MaybeHandle::<Object>::new_T_39::<String_>(Self::internal_MakeString_JsonString_ref_Handle_String__50a89(
            this,
            &raw const str_,
            Handle::<String_>::new(),
        ))
    }

    pub unsafe fn ParseGeneralJsonNumber_u16_ptr(this: *mut Self, start: *const u16) -> MaybeHandle<Object> {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::ParseGeneralJsonNumberAsDoubleOrSmi_u16_ptr(this, &raw mut double_number, &raw mut smi_number, start) {
            return MaybeHandle::<Object>::new_T_39::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                Self::factory(this) as *mut FactoryBase<Factory>,
                double_number,
            ));
        }
        if Isolate::has_exception((*this).isolate_) {
            return MaybeHandle::<Object>::new();
        }
        MaybeHandle::<Object>::new_T_39::<Smi>(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }

    #[inline(always)]
    pub unsafe fn ParseFastJsonPropertyValue_LocalCursor_u16_ref(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        key: *const JsonString,
    ) -> bool {
        if !Self::ExpectNext_LocalCursor_u16_ref::<58>(
            this,
            cursor,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                message_template::kJsonParseExpectedColonAfterPropertyName,
            ),
        ) {
            return false;
        }
        Self::SkipWhitespace_LocalCursor_u16_ref(this, cursor);
        if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) == (*this).end_ {
            LocalCursor::<u16>::Release(cursor);
            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                this,
                json_token::EOS,
                __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
            );
            return false;
        }
        let mut value = Handle::<Object>::new();
        match LocalCursor::<u16>::op_deref(cursor) {
            34 /* '"' */ => {
                if !Self::ParseFastJsonString_LocalCursor_u16_ref(this, cursor).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            48 /* '0' */ => 'switch: {
                if (*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1) < (*this).end_ && !IsJsonNumberContinuation_u16(*(*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1)) {
                    LocalCursor::<u16>::op_inc(cursor);
                    value = Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::zero(), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u16>);
                LocalCursor::<u16>::Suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber_u16_ptr(this, (*this).cursor_).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                let num_start = *LocalCursor::<u16>::to_u16_ptr_ref(cursor);
                let mut smi_value = (LocalCursor::<u16>::op_deref(cursor) as i32).wrapping_sub(b'0' as i32);
                LocalCursor::<u16>::op_inc(cursor);
                ScanUpTo8MoreDecimalDigits_u16(LocalCursor::<u16>::to_u16_ptr_ref(cursor), (*this).end_, &raw mut smi_value);
                if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < (*this).end_ && !IsJsonNumberContinuation_u16(LocalCursor::<u16>::op_deref(cursor)) {
                    value = Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(smi_value), (*this).isolate_));
                    break 'switch;
                }
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u16>);
                LocalCursor::<u16>::Suspend(&raw mut suspend, cursor);
                let _suspend_2 = rt::guard(&raw mut suspend);
                if !Self::ParseGeneralJsonNumber_u16_ptr(this, num_start).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            45 /* '-' */ => {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u16>);
                LocalCursor::<u16>::Suspend(&raw mut suspend, cursor);
                let _suspend_3 = rt::guard(&raw mut suspend);
                value = Self::internal_ParseJsonNumber_c8db2(this);
                if Isolate::has_exception((*this).isolate_) {
                    return false;
                }
            }
            116 /* 't' */ => {
                if !Self::ScanLiteral_LocalCursor_u16_ref::<5>(this, cursor, c"true".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(Self::factory(this) as *mut FactoryBase<Factory>));
            }
            102 /* 'f' */ => {
                if !Self::ScanLiteral_LocalCursor_u16_ref::<6>(this, cursor, c"false".as_ptr() as *const [i8; 6]) {
                    return false;
                }
                value = Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(Self::factory(this) as *mut FactoryBase<Factory>));
            }
            110 /* 'n' */ => {
                if !Self::ScanLiteral_LocalCursor_u16_ref::<5>(this, cursor, c"null".as_ptr() as *const [i8; 5]) {
                    return false;
                }
                value = Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(Self::factory(this) as *mut FactoryBase<Factory>));
            }
            123 /* '{' */ => {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u16>);
                LocalCursor::<u16>::Suspend(&raw mut suspend, cursor);
                let _suspend_4 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACE;
                if !Self::internal_ParseJsonObject_Handle_Map_06a86(this, Handle::<Map>::new()).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            91 /* '[' */ => {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u16>);
                LocalCursor::<u16>::Suspend(&raw mut suspend, cursor);
                let _suspend_5 = rt::guard(&raw mut suspend);
                (*this).next_ = json_token::LBRACK;
                if !Self::internal_ParseJsonArray_8ba28(this).internal_ToHandle_T_const_64_1503d(&raw mut value) {
                    return false;
                }
            }
            _ => {
                LocalCursor::<u16>::Release(cursor);
                Self::internal_ReportUnexpectedCharacter_u32_b453f(this, *(*this).cursor_ as u32);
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

    #[inline(always)]
    pub unsafe fn internal_ParseFastJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_baa3c(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u16>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        let mut cursor = LocalCursor::<u16>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        loop {
            if !Self::ExpectNext_LocalCursor_u16_ref::<34>(
                this,
                &raw mut cursor,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let expected_key = internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                DescriptorArray::GetKey(descriptors.internal_op_arrow_const_e867b().op_arrow(), idx),
                SourceLocation::CurrentIfDebug(),
            );
            let key_map = HeapObject::map(expected_key.op_arrow() as *const HeapObject);
            // Fast iterable keys are guaranteed to be 1-byte.
            let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
            let key_length = String_::length(expected_key.op_arrow());
            let key_match = Self::FastKeyMatch_u16_ptr(
                this,
                expected_chars,
                key_length,
                *LocalCursor::<u16>::to_u16_ptr_ref(&raw mut cursor),
            );
            if key_match {
                let key = JsonString::new_u32_u32_bool_bool_bool(
                    rt::ptr_diff(*LocalCursor::<u16>::to_u16_ptr_ref(&raw mut cursor), (*this).chars_) as u32,
                    key_length,
                    /* needs_conversion = */ size_of::<u16>() == 2,
                    /* internalize = */ true,
                    /* has_escape = */ false,
                );
                InternalIndex::op_inc(&raw mut idx);
                LocalCursor::<u16>::op_add_assign(&raw mut cursor, key_length as isize);
                // Consume the closing double quote.
                LocalCursor::<u16>::op_inc(&raw mut cursor);
                if !Self::ParseFastJsonPropertyValue_LocalCursor_u16_ref(this, &raw mut cursor, &raw const key) {
                    return false;
                }
            } else {
                let mut suspend = rt::room!(LocalCursor_SuspendScope<u16>);
                LocalCursor::<u16>::Suspend(&raw mut suspend, &raw mut cursor);
                let _suspend = rt::guard(&raw mut suspend);
                let key = Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(this, cont);
                if !key.is_index() {
                    // Feedback doesn't match. Finish processing the current property and
                    // continue in slow-path if we have more properties.
                    if !Self::internal_ParseJsonPropertyValue_JsonString_ref_de11b(this, &raw const key) {
                        return false;
                    }
                    if Self::internal_Check_518_94c7d::<44>(this) {
                        return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
                            this,
                            cont,
                            first_token_msg,
                        );
                    }
                    return true;
                }
                if !Self::internal_ParseJsonPropertyValue_JsonString_ref_de11b(this, &raw const key) {
                    return false;
                }
            }
            if !Self::Check_LocalCursor_u16_ref::<44>(this, &raw mut cursor) {
                break;
            }
            if idx.op_eq(descriptors_end) {
                // Additional, unknown properties. Scan them slow.
                LocalCursor::<u16>::Release(&raw mut cursor);
                return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
                    this,
                    cont,
                    first_token_msg,
                );
            }
        }
        if (*this).next_ == json_token::RBRACE && idx.op_eq(descriptors_end) {
            (*cont).fast_keys_matched = true;
        }
        true
    }

    #[inline(always)]
    pub unsafe fn internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u16>,
        mut first_token_msg: MessageTemplate,
    ) -> bool {
        loop {
            if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<34>(
                this,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
            let key = Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(this, cont);
            if !Self::internal_ParseJsonPropertyValue_JsonString_ref_de11b(this, &raw const key) {
                return false;
            }
            if !Self::internal_Check_518_94c7d::<44>(this) {
                break;
            }
        }
        true
    }

    #[inline(always)]
    pub unsafe fn internal_ParseUnknownJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_6af2b(
        this: *mut Self,
        cont: *mut JsonParser_JsonContinuation<u16>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        loop {
            'next: {
                if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<34>(
                    this,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(first_token_msg),
                ) {
                    return false;
                }
                first_token_msg = message_template::kJsonParseExpectedDoubleQuotedPropertyName;
                let key = Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(this, cont);
                // Indices don't participate in fast iterable key checks.
                if key.is_index() {
                    if !Self::internal_ParseJsonPropertyValue_JsonString_ref_de11b(this, &raw const key) {
                        return false;
                    }
                    break 'next;
                }
                // Check if the key is fast iterable.
                // Some of the checks below are not relevant for the parser, but are
                // requirements for fast iterable keys in general (e.g. for
                // JSON.stringify).
                let property_name =
                    DescriptorArray::GetKey(descriptors.internal_op_arrow_const_e867b().op_arrow(), idx);
                let mut is_slow = key.has_escape();
                // Check that the property is enumerable and located in field.
                let details = DescriptorArray::GetDetails(descriptors.internal_op_arrow_const_e867b().op_arrow(), idx);
                if details.IsDontEnum() || details.location() != property_location::kField {
                    is_slow = true;
                }
                // Symbol property keys are slow.
                if IsSymbol_Tagged_HeapObject(property_name.base) {
                    is_slow = true;
                }
                let mut key_match = false;
                if !is_slow {
                    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                    // Property key is known to be fast so far, so it is guaranteed to
                    // be a string.
                    let expected_key = internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
                        property_name,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let key_map = HeapObject::map(expected_key.op_arrow() as *const HeapObject);
                    if IsTwoByteString(key_map) {
                        // Two-byte keys are slow.
                        is_slow = true;
                    } else {
                        let expected_chars = GetFastKeyChars((*this).isolate_, expected_key, key_map, no_gc);
                        let key_length = String_::length(expected_key.op_arrow());
                        key_match = Self::internal_FastKeyMatch_u8_ptr_u32_JsonString_3da2a(
                            this,
                            expected_chars,
                            key_length,
                            key,
                        );
                    }
                }
                if is_slow {
                    // The key is not fast iterable. Mark it as slow in the descriptor
                    // array.
                    DescriptorArray::set_fast_iterable(
                        descriptors.internal_op_arrow_const_e867b().op_arrow(),
                        descriptor_array_fast_iterable_state::kJsonSlow,
                    );
                }
                // Finish parsing the property.
                if !Self::internal_ParseJsonPropertyValue_JsonString_ref_de11b(this, &raw const key) {
                    return false;
                }
                // If key is not fast iterable or doesn't match the feedback, we
                // continue on the slow-path.
                if is_slow || !key_match {
                    if Self::internal_Check_518_94c7d::<44>(this) {
                        return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
                            this,
                            cont,
                            first_token_msg,
                        );
                    }
                    // No more properties to scan, we are done.
                    return true;
                }
                InternalIndex::op_inc(&raw mut idx);
            }
            if !(idx.op_lt(descriptors_end) && Self::internal_Check_518_94c7d::<44>(this)) {
                break;
            }
        }
        // Additional, unknown properties. Scan them slow.
        if Self::internal_Check_518_94c7d::<44>(this) {
            return Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
                this,
                cont,
                first_token_msg,
            );
        }
        // All properties are fast iterable. Update DescriptorArray flags.
        let a_1 = InternalIndex::new(DescriptorArray::number_of_descriptors(
            descriptors.internal_op_arrow_const_e867b().op_arrow(),
        ) as usize);
        if idx.op_eq(a_1) {
            DescriptorArray::set_fast_iterable_if(
                descriptors.internal_op_arrow_const_e867b().op_arrow(),
                descriptor_array_fast_iterable_state::kJsonFast,
                descriptor_array_fast_iterable_state::kUnknown,
            );
        }
        true
    }

    pub unsafe fn internal_ParseJsonObject_Handle_Map_06a86(
        this: *mut Self,
        feedback: Handle<Map>,
    ) -> MaybeHandle<Object> {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::internal_ParseJsonValue_0_1723_41a3b(this);
        }
        Self::Consume(this, json_token::LBRACE);
        // Fast-reject the common case where an object starts directly with a property
        // quote (`{"a":...}`) before calling `Check<JsonToken::RBRACE>()`, which
        // otherwise calls `GetNextNonWhitespaceToken()` and populates `next_` even
        // though `ParseFastJsonObjectProperties` scans from `cursor_` directly.
        if Self::internal_CurrentCharacter_const_71f0f(this) != b'"' as u32
            && Self::internal_Check_518_94c7d::<125>(this)
        {
            return MaybeHandle::<Object>::new_T_39::<JSObject>(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).object_constructor_),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        let mut cont = JsonParser_JsonContinuation::<u16>::new_Isolate_ptr(
            (*this).isolate_,
            kObjectProperty,
            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
        );
        let _cont = rt::guard(&raw mut cont);
        let mut success = false;
        let first_token_msg = message_template::kJsonParseExpectedPropNameOrRBrace;
        if !feedback.base.is_null() {
            let descriptors = internal_handle_T_Isolate_ptr_72_3c72b::<DescriptorArray>(
                Map::instance_descriptors(feedback.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            let nof_descriptors =
                Map::NumberOfOwnDescriptors(feedback.internal_op_arrow_const_e867b().op_arrow()) as u16;
            if nof_descriptors == 0 {
                // Empty descriptor array is technically fast iterable, but the fast
                // iteration expects at least 1 property.
                success = Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
                    this,
                    &raw mut cont,
                    first_token_msg,
                );
            } else {
                match DescriptorArray::fast_iterable(descriptors.internal_op_arrow_const_e867b().op_arrow()) {
                    descriptor_array_fast_iterable_state::kJsonFast => {
                        success = Self::internal_ParseFastJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_baa3c(this, &raw mut cont, first_token_msg, descriptors, nof_descriptors);
                    }
                    descriptor_array_fast_iterable_state::kJsonSlow => {
                        success =
                            Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
                                this,
                                &raw mut cont,
                                first_token_msg,
                            );
                    }
                    descriptor_array_fast_iterable_state::kUnknown => {
                        success = Self::internal_ParseUnknownJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_Handle_Des_6af2b(this, &raw mut cont, first_token_msg, descriptors, nof_descriptors);
                    }
                    _ => {}
                }
            }
        } else {
            success = Self::internal_ParseSlowJsonObjectProperties_JsonContinuation_ptr_MessageTemplate_43cb9(
                this,
                &raw mut cont,
                first_token_msg,
            );
        }
        if !success {
            return MaybeHandle::<Object>::new();
        }
        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<3>(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseExpectedCommaOrRBrace),
        ) {
            return MaybeHandle::<Object>::new();
        }
        let result = Handle::<Object>::new_T_172::<JSObject>(
            Self::internal_BuildJsonObject_0_JsonContinuation_ref_DirectHandle_Map_850_9f3a8(
                this,
                &raw const cont,
                DirectHandle::<Map>::internal_new_T_674_f08ef(feedback),
            ),
        );
        SmallVector_JsonProperty_32::base_resize_usize_bca72(
            &raw mut (*this).property_stack_,
            JsonParser_JsonContinuation::<u16>::index(&raw const cont),
        );
        MaybeHandle::<Object>::new_T_39::<Object>(HandleScope::CloseAndEscape_Object_Handle(
            &raw mut cont.scope,
            result,
        ))
    }

    pub unsafe fn internal_ParseJsonArray_8ba28(this: *mut Self) -> MaybeHandle<Object> {
        let check = StackLimitCheck::new((*this).isolate_);
        if check.HasOverflowed() {
            return Self::internal_ParseJsonValue_0_1723_41a3b(this);
        }
        Self::Consume(this, json_token::LBRACK);
        if Self::internal_Check_518_94c7d::<93>(this) {
            return MaybeHandle::<Object>::new_T_39::<JSArray>(Factory::NewJSArray(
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
        let mut saw_double = false;
        let mut success = false;
        // GetNextNonWhitespaceToken was performed by Check(JsonToken::RBRACK).
        while Self::peek(this) == json_token::NUMBER {
            let mut current_double = 0.0f64;
            let mut current_smi: i32 = 0;
            if Self::internal_ParseJsonNumberAsDoubleOrSmi_f64_ptr_i32_ptr_c04a5(
                this,
                &raw mut current_double,
                &raw mut current_smi,
            ) {
                saw_double = true;
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_double);
            } else if saw_double {
                SmallVector_f64_64::push_back(&raw mut (*this).double_elements_, current_smi as f64);
            } else {
                SmallVector_i32_64::push_back(&raw mut (*this).smi_elements_, current_smi);
            }
            if Self::internal_Check_518_94c7d::<44>(this) {
                Self::internal_GetNextNonWhitespaceToken_f4388(this);
            } else {
                if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<5>(
                    this,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseExpectedCommaOrRBrack),
                ) {
                    return MaybeHandle::<Object>::new();
                }
                success = true;
                break;
            }
        }
        if success {
            // We managed to parse the whole array either as Smis or doubles. Empty
            // arrays are handled above, so here we will have some elements.
            let length = SmallVector_i32_64::size(&raw const (*this).smi_elements_)
                .wrapping_add(SmallVector_f64_64::size(&raw const (*this).double_elements_))
                as i32;
            let array: Handle<JSArray>;
            if !saw_double {
                array = Factory::NewJSArray_ElementsKind(
                    Self::factory(this),
                    PACKED_SMI_ELEMENTS,
                    length as u32,
                    length as u32,
                    array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    allocation_type::kYoung,
                );
                let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                    JSObject::elements(array.internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                    SourceLocation::CurrentIfDebug(),
                );
                for i in 0..length {
                    TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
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
                let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                    JSObject::elements(array.internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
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
            SmallVector_i32_64::base_resize_usize_0a733(&raw mut (*this).smi_elements_, 0);
            SmallVector_f64_64::base_resize_usize_0a733(&raw mut (*this).double_elements_, 0);
            return MaybeHandle::<Object>::new_T_39::<JSArray>(HandleScope::internal_CloseAndEscape_T_254_d0f9d::<
                JSArray,
            >(&raw mut handle_scope, array));
        }
        // Otherwise, we fell out of the while loop above because the next element
        // is not a number. Move the smi_elements_ and double_elements_ to
        // element_stack_ and continue parsing the next element.
        for element in rt::values(
            SmallVector_i32_64::begin(&raw mut (*this).smi_elements_),
            SmallVector_i32_64::end(&raw mut (*this).smi_elements_),
        ) {
            SmallVector_Handle_Object_128::base_emplace_back_T_219_5c1ff::<Smi>(
                &raw mut (*this).element_stack_,
                &mut handle_Smi(Smi::FromInt(element), (*this).isolate_),
            );
        }
        SmallVector_i32_64::base_resize_usize_0a733(&raw mut (*this).smi_elements_, 0);
        for element in rt::values(
            SmallVector_f64_64::begin(&raw mut (*this).double_elements_),
            SmallVector_f64_64::end(&raw mut (*this).double_elements_),
        ) {
            SmallVector_Handle_Object_128::base_emplace_back_T_219_5c1ff::<internal_Union_e13b5<Smi, HeapNumber>>(
                &raw mut (*this).element_stack_,
                &mut FactoryBase::<Factory>::NewNumber::<0>(Self::factory(this) as *mut FactoryBase<Factory>, element),
            );
        }
        SmallVector_f64_64::base_resize_usize_0a733(&raw mut (*this).double_elements_, 0);
        let mut value = Handle::<Object>::new();
        if !Self::internal_ParseJsonValueRecursive_Handle_Map_43b22(this, Handle::<Map>::new())
            .internal_ToHandle_T_const_64_1503d(&raw mut value)
        {
            return MaybeHandle::<Object>::new();
        }
        SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(&raw mut (*this).element_stack_, &raw mut value);
        while Self::internal_Check_518_94c7d::<44>(this) {
            let mut feedback = Handle::<Map>::new();
            if IsJSObject(value.internal_op_deref_const_2e33d()) {
                let maybe_feedback = HeapObject::map(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                        value.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const HeapObject,
                );
                // Don't consume feedback from objects with a map that's detached
                // from the transition tree.
                if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                    feedback = internal_handle_T_Isolate_ptr_72_3c72b::<Map>(maybe_feedback, (*this).isolate_);
                }
            }
            if !Self::internal_ParseJsonValueRecursive_Handle_Map_43b22(this, feedback)
                .internal_ToHandle_T_const_64_1503d(&raw mut value)
            {
                return MaybeHandle::<Object>::new();
            }
            SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(
                &raw mut (*this).element_stack_,
                &raw mut value,
            );
        }
        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<5>(
            this,
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseExpectedCommaOrRBrack),
        ) {
            return MaybeHandle::<Object>::new();
        }
        let result = Self::BuildJsonArray(this, start);
        SmallVector_Handle_Object_128::base_resize_usize_5d183(&raw mut (*this).element_stack_, start);
        MaybeHandle::<Object>::new_T_39::<Object>(HandleScope::CloseAndEscape_Object_Handle(
            &raw mut handle_scope,
            result,
        ))
    }

    pub unsafe fn internal_ParseJsonValue_0_1723_41a3b(this: *mut Self) -> MaybeHandle<Object> {
        rt::local!(cont, JsonParser_JsonContinuations<u16>);
        JsonParser_JsonContinuations::<u16>::ctor(cont, (*this).isolate_);
        let _cont = rt::guard(cont);
        let mut value = Handle::<Object>::new();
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
        // Workaround for -Wunused-but-set-variable on old gcc versions (version < 8).
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::local!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::local!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::internal_GetNextNonWhitespaceToken_f4388(this);
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.

                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle::<Object>::new_T_172::<String_>(
                            Self::internal_MakeString_JsonString_ref_Handle_String__50a89(
                                this,
                                &Self::internal_ScanJsonString_bool_fd496(this, false),
                                Handle::<String_>::new(),
                            ),
                        );
                    }
                    json_token::NUMBER => {
                        value = Self::internal_ParseJsonNumber_c8db2(this);
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::internal_Check_518_94c7d::<125>(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::new_T_172::<JSObject>(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_JsonContinuations::<u16>::New(
                            cont,
                            kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        // Parse the property key.
                        // GetNextNonWhitespaceToken was already performed by
                        // Check(JsonToken::RBRACE).
                        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<1>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(
                                this,
                                JsonParser_JsonContinuations::<u16>::current(cont),
                            ),
                        );
                        if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<58>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::internal_Check_518_94c7d::<93>(this) {
                            value = Handle::<Object>::new_T_172::<JSArray>(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_JsonContinuations::<u16>::New(
                            cont,
                            kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(
                            this,
                            c"true".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                    }
                    json_token::FALSE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<6>(
                            this,
                            c"false".as_ptr() as *const [i8; 6],
                        );
                        value =
                            Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                            ));
                    }
                    json_token::NULL_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(
                            this,
                            c"null".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::internal_ReportUnexpectedCharacter_u32_b453f(
                            this,
                            Self::internal_CurrentCharacter_const_71f0f(this),
                        );
                        return MaybeHandle::<Object>::new();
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
                match JsonParser_JsonContinuation::<u16>::type_::<{ BitField_FastIterableState_0_2::base_kMask_33bde }>(
                    JsonParser_JsonContinuations::<u16>::current(cont),
                ) {
                    kReturn => {
                        return MaybeHandle::<Object>::new_T_39::<Object>(
                            JsonParser_JsonContinuations::<u16>::CloseAndEscape(cont, value),
                        );
                    }
                    kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        if Self::internal_Check_518_94c7d::<44>(this) {
                            // Parse the property key.
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<34>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(
                                    this,
                                    JsonParser_JsonContinuations::<u16>::current(cont),
                                ),
                            );
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<58>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle::<Map>::new();
                        if JsonParser_JsonContinuations::<u16>::HasArrayFeedback::<
                            { BitField_FastIterableState_0_2::base_kMask_33bde },
                        >(
                            cont, SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                .internal_op_deref_const_2e33d(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                        .internal_op_deref_const_2e33d(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow() as *const HeapObject,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback =
                                    internal_handle_T_Isolate_ptr_72_3c72b::<Map>(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle::<Object>::new_T_172::<JSObject>(
                            Self::internal_BuildJsonObject_0_JsonContinuation_ref_DirectHandle_Map_850_9f3a8(
                                this,
                                JsonParser_JsonContinuations::<u16>::current(cont),
                                DirectHandle::<Map>::internal_new_T_674_f08ef(feedback),
                            ),
                        );
                        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<3>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start = JsonParser_JsonContinuation::<u16>::index(
                            JsonParser_JsonContinuations::<u16>::current(cont),
                        );
                        value = JsonParser_JsonContinuations::<u16>::PopAndEscape(cont, value);
                        SmallVector_JsonProperty_32::base_resize_usize_bca72(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::internal_Check_518_94c7d::<44>(this) {
                            break 'switch;
                        }
                        let start = JsonParser_JsonContinuation::<u16>::index(
                            JsonParser_JsonContinuations::<u16>::current(cont),
                        );
                        value = Self::BuildJsonArray(this, start);
                        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<5>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        value = JsonParser_JsonContinuations::<u16>::PopAndEscape(cont, value);
                        SmallVector_Handle_Object_128::base_resize_usize_5d183(&raw mut (*this).element_stack_, start);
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

    pub unsafe fn internal_ParseJsonValue_1_1723_be21b(this: *mut Self) -> MaybeHandle<Object> {
        rt::local!(cont, JsonParser_JsonContinuations<u16>);
        JsonParser_JsonContinuations::<u16>::ctor(cont, (*this).isolate_);
        let _cont = rt::guard(cont);
        let mut value = Handle::<Object>::new();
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
        let mut val_node = Handle::<Object>::new();
        // Record the start position and end position for the primitive values.
        let mut start_position: u32 = 0;
        // Workaround for -Wunused-but-set-variable on old gcc versions (version < 8).
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::local!(element_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(element_val_node_stack);
        let _element_val_node_stack = rt::guard(element_val_node_stack);
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::local!(property_val_node_stack, SmallVector_Handle_Object_16);
        SmallVector_Handle_Object_16::ctor::<{ base_kInlineSize_d7631 }>(property_val_node_stack);
        let _property_val_node_stack = rt::guard(property_val_node_stack);
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::internal_GetNextNonWhitespaceToken_f4388(this);
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.

                start_position = Self::position(this);
                match Self::peek(this) {
                    json_token::STRING => {
                        Self::Consume(this, json_token::STRING);
                        value = Handle::<Object>::new_T_172::<String_>(
                            Self::internal_MakeString_JsonString_ref_Handle_String__50a89(
                                this,
                                &Self::internal_ScanJsonString_bool_fd496(this, false),
                                Handle::<String_>::new(),
                            ),
                        );
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::new_T_172::<String_>(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::NUMBER => {
                        value = Self::internal_ParseJsonNumber_c8db2(this);
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::new_T_172::<String_>(Factory::NewSubString_String__Handle(
                            Isolate::factory((*this).isolate_),
                            (*this).source_,
                            start_position,
                            end_position,
                        ));
                    }
                    json_token::LBRACE => 'switch: {
                        Self::Consume(this, json_token::LBRACE);
                        if Self::internal_Check_518_94c7d::<125>(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::new_T_172::<JSObject>(Factory::NewJSObject(
                                Self::factory(this),
                                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).object_constructor_),
                                allocation_type::kYoung,
                                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            val_node = Handle::<Object>::new_T_172::<ObjectTwoHashTable>(HashTable::<
                                ObjectTwoHashTable,
                                ObjectMultiHashTableShape_2,
                            >::New::<
                                { internal_kMaxCapacity_4b0f4 },
                                {
                                    HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::internal_kEntrySize_36f10
                                },
                                { kElementsStartIndex },
                            >(
                                (*this).isolate_,
                                0,
                                allocation_type::kYoung,
                                USE_DEFAULT_MINIMUM_CAPACITY,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonParser_JsonContinuations::<u16>::New(
                            cont,
                            kObjectProperty,
                            SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_),
                        );
                        // Parse the property key.
                        // GetNextNonWhitespaceToken was already performed by
                        // Check(JsonToken::RBRACE).
                        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<1>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedPropNameOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        SmallVector_JsonProperty_32::emplace_back_JsonString(
                            &raw mut (*this).property_stack_,
                            &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(
                                this,
                                JsonParser_JsonContinuations::<u16>::current(cont),
                            ),
                        );
                        SmallVector_Handle_Object_16::base_emplace_back_T_219_b70d1(
                            property_val_node_stack,
                            &mut Handle::<Object>::new(),
                        );
                        if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<58>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    json_token::LBRACK => 'switch: {
                        Self::Consume(this, json_token::LBRACK);
                        if Self::internal_Check_518_94c7d::<93>(this) {
                            value = Handle::<Object>::new_T_172::<JSArray>(Factory::NewJSArray(
                                Self::factory(this),
                                0,
                                PACKED_SMI_ELEMENTS,
                                allocation_type::kYoung,
                            ));
                            val_node = Handle::<Object>::new_T_172::<FixedArray>(
                                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                                    Self::factory(this) as *mut FactoryBase<Factory>,
                                    0,
                                    allocation_type::kYoung,
                                    AllocationHint::new(),
                                ),
                            );
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonParser_JsonContinuations::<u16>::New(
                            cont,
                            kArrayElement,
                            SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    json_token::TRUE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(
                            this,
                            c"true".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                        val_node = Handle::<Object>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_true_string_f8266(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                    json_token::FALSE_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<6>(
                            this,
                            c"false".as_ptr() as *const [i8; 6],
                        );
                        value =
                            Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                            ));
                        val_node = Handle::<Object>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_false_string_6386e(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                    json_token::NULL_LITERAL => {
                        Self::internal_ScanLiteral_i8_array_ref_577_8ae4f::<5>(
                            this,
                            c"null".as_ptr() as *const [i8; 5],
                        );
                        value = Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                        val_node = Handle::<Object>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_null_string_26a5c(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                    json_token::COLON
                    | json_token::COMMA
                    | json_token::ILLEGAL
                    | json_token::RBRACE
                    | json_token::RBRACK
                    | json_token::EOS => {
                        Self::internal_ReportUnexpectedCharacter_u32_b453f(
                            this,
                            Self::internal_CurrentCharacter_const_71f0f(this),
                        );
                        return MaybeHandle::<Object>::new();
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
                match JsonParser_JsonContinuation::<u16>::type_::<{ BitField_FastIterableState_0_2::base_kMask_33bde }>(
                    JsonParser_JsonContinuations::<u16>::current(cont),
                ) {
                    kReturn => {
                        let mut t_2 =
                            JsonParser_JsonContinuations::<u16>::CloseAndEscape_Handle_Object(cont, value, val_node);
                        tuple_880f::op_assign_Handle_Object_Handle_Object_0(
                            &mut tie_Handle_Object_MaybeHandle_Object(
                                &raw mut value,
                                &raw mut (*this).parsed_val_node_,
                            ),
                            &raw mut t_2,
                        );
                        return MaybeHandle::<Object>::new_T_39::<Object>(value);
                    }
                    kObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector_JsonProperty_32::back(&raw mut (*this).property_stack_)).value = value;
                        *SmallVector_Handle_Object_16::back(property_val_node_stack) = val_node;
                        if Self::internal_Check_518_94c7d::<44>(this) {
                            // Parse the property key.
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<34>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            SmallVector_JsonProperty_32::emplace_back_JsonString(
                                &raw mut (*this).property_stack_,
                                &mut Self::internal_ScanJsonPropertyKey_JsonContinuation_ptr_cf22e(
                                    this,
                                    JsonParser_JsonContinuations::<u16>::current(cont),
                                ),
                            );
                            SmallVector_Handle_Object_16::base_emplace_back_T_219_b70d1(
                                property_val_node_stack,
                                &mut Handle::<Object>::new(),
                            );
                            if !Self::internal_ExpectNext_optional_MessageTemplate_540_0ed39::<58>(
                                this,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                    message_template::kJsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle::<Map>::new();
                        if JsonParser_JsonContinuations::<u16>::HasArrayFeedback::<
                            { BitField_FastIterableState_0_2::base_kMask_33bde },
                        >(
                            cont, SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                        ) && IsJSObject(
                            (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                .internal_op_deref_const_2e33d(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                    (*SmallVector_Handle_Object_128::back(&raw mut (*this).element_stack_))
                                        .internal_op_deref_const_2e33d(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow() as *const HeapObject,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::IsDetached(maybe_feedback.op_arrow(), (*this).isolate_) {
                                feedback =
                                    internal_handle_T_Isolate_ptr_72_3c72b::<Map>(maybe_feedback, (*this).isolate_);
                            }
                        }
                        value = Handle::<Object>::new_T_172::<JSObject>(
                            Self::internal_BuildJsonObject_1_JsonContinuation_ref_DirectHandle_Map_850_10950(
                                this,
                                JsonParser_JsonContinuations::<u16>::current(cont),
                                DirectHandle::<Map>::internal_new_T_674_f08ef(feedback),
                            ),
                        );
                        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<3>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrace,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start = JsonParser_JsonContinuation::<u16>::index(
                            JsonParser_JsonContinuations::<u16>::current(cont),
                        );
                        let num_properties = SmallVector_JsonProperty_32::size(&raw const (*this).property_stack_)
                            .wrapping_sub(start) as i32;
                        let mut table = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::New::<
                            { internal_kMaxCapacity_4b0f4 },
                            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::internal_kEntrySize_36f10 },
                            { kElementsStartIndex },
                        >(
                            Self::isolate(this),
                            num_properties as u32,
                            allocation_type::kYoung,
                            USE_DEFAULT_MINIMUM_CAPACITY,
                        );
                        for i in 0..num_properties {
                            let property = SmallVector_JsonProperty_32::op_index(
                                &raw mut (*this).property_stack_,
                                start.wrapping_add(i as usize),
                            ) as *const JsonProperty;
                            let property_val_node = DirectHandle::<Object>::internal_new_T_674_f08ef(
                                *SmallVector_Handle_Object_16::op_index(
                                    property_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ),
                            );
                            let property_snapshot = DirectHandle::<Object>::internal_new_T_674_f08ef((*property).value);
                            let key: DirectHandle<String_> = if (*property).string.is_index() {
                                Factory::Uint32ToString(Self::factory(this), (*property).string.index(), true)
                            } else {
                                DirectHandle::<String_>::internal_new_T_674_f08ef(
                                    Self::internal_MakeString_JsonString_ref_Handle_String__50a89(
                                        this,
                                        &raw const (*property).string,
                                        Handle::<String_>::new(),
                                    ),
                                )
                            };
                            table = ObjectMultiHashTableBase_ObjectTwoHashTable_2::Put(
                                Self::isolate(this),
                                table,
                                DirectHandle::<Object>::new_T_669::<String_>(key),
                                &array_DirectHandle_Object_2 { __elems_: [property_val_node, property_snapshot] },
                            );
                        }
                        SmallVector_Handle_Object_16::base_resize_usize_5d183(property_val_node_stack, start);
                        let mut t_4 = JsonParser_JsonContinuations::<u16>::PopAndEscape_Handle_ObjectTwoHashTable(
                            cont, value, table,
                        );
                        tuple_fde6::op_assign_T::<ObjectTwoHashTable>(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_4,
                        );
                        SmallVector_JsonProperty_32::base_resize_usize_bca72(&raw mut (*this).property_stack_, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    kArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector_Handle_Object_128::base_emplace_back_T_219_b70d1(
                            &raw mut (*this).element_stack_,
                            &raw mut value,
                        );
                        SmallVector_Handle_Object_16::base_emplace_back_T_219_b70d1(
                            element_val_node_stack,
                            &raw mut val_node,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::internal_Check_518_94c7d::<44>(this) {
                            break 'switch;
                        }
                        let start = JsonParser_JsonContinuation::<u16>::index(
                            JsonParser_JsonContinuations::<u16>::current(cont),
                        );
                        value = Self::BuildJsonArray(this, start);
                        if !Self::internal_Expect_optional_MessageTemplate_524_c8ed7::<5>(
                            this,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                                message_template::kJsonParseExpectedCommaOrRBrack,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        let num_elements = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_)
                            .wrapping_sub(start) as i32;
                        let val_node_and_snapshot_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                                num_elements.wrapping_mul(2) as u32,
                                allocation_type::kYoung,
                                AllocationHint::new(),
                            ),
                        );
                        let raw_val_node_and_snapshot_array =
                            val_node_and_snapshot_array.internal_op_deref_const_6bcd5();
                        for i in 0..num_elements {
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2) as u32,
                                (*SmallVector_Handle_Object_16::op_index(
                                    element_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ))
                                .internal_op_deref_const_2e33d(),
                                kDefaultMode,
                            );
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                raw_val_node_and_snapshot_array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i.wrapping_mul(2).wrapping_add(1) as u32,
                                (*SmallVector_Handle_Object_128::op_index(
                                    &raw mut (*this).element_stack_,
                                    start.wrapping_add(i as usize),
                                ))
                                .internal_op_deref_const_2e33d(),
                                kDefaultMode,
                            );
                        }
                        SmallVector_Handle_Object_16::base_resize_usize_5d183(element_val_node_stack, start);
                        let mut t_6 = JsonParser_JsonContinuations::<u16>::PopAndEscape_DirectHandle_FixedArray(
                            cont,
                            value,
                            val_node_and_snapshot_array,
                        );
                        tuple_fde6::op_assign_T::<FixedArray>(
                            &mut tie_Handle_Object_Handle_Object(&raw mut value, &raw mut val_node),
                            &raw mut t_6,
                        );
                        SmallVector_Handle_Object_128::base_resize_usize_5d183(&raw mut (*this).element_stack_, start);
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

    pub unsafe fn internal_ParseJsonNumber_c8db2(this: *mut Self) -> Handle<Object> {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if Self::internal_ParseJsonNumberAsDoubleOrSmi_f64_ptr_i32_ptr_c04a5(
            this,
            &raw mut double_number,
            &raw mut smi_number,
        ) {
            return Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                Self::factory(this) as *mut FactoryBase<Factory>,
                double_number,
            ));
        }
        Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(smi_number), (*this).isolate_))
    }

    #[inline(always)]
    pub unsafe fn internal_ParseJsonNumberAsDoubleOrSmi_f64_ptr_i32_ptr_c04a5(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
    ) -> bool {
        let mut cursor = (*this).cursor_;
        let end = (*this).end_;
        let start = cursor;
        let negative = *cursor == b'-' as u16;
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
            let mut i = (*cursor as i32).wrapping_sub(b'0' as i32);
            cursor = cursor.add(1);
            ScanUpTo8MoreDecimalDigits_u16(&raw mut cursor, end, &raw mut i);
            if cursor == end || !IsJsonNumberContinuation_u16(*cursor) {
                (*this).cursor_ = cursor;
                *result_smi = if negative { i.wrapping_neg() } else { i };
                return false;
            }
        }
        Self::ParseGeneralJsonNumberAsDoubleOrSmi_u16_ptr(this, result_double, result_smi, start)
    }

    pub unsafe fn ParseGeneralJsonNumberAsDoubleOrSmi_u16_ptr(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u16,
    ) -> bool {
        let end = (*this).end_;
        let kOptions = parse_options_t::<u16> { format: chars_format_::json, decimal_point: b'.' as u16, base: 10 };
        let res = from_chars_advanced_f64_u16_u16_ptr(start, end, result_double, kOptions);
        if res.ec != errc_::invalid_argument {
            let cursor = res.ptr;
            if cursor == end
                || AsciiAlphaToLower(*cursor as u32) != b'e' as i32
                || !Self::ReparseJsonDoubleForError_u16_ptr(this, start)
            {
                (*this).cursor_ = cursor;
                // The result might still be a smi even if it has a decimal part.
                return !DoubleToSmiInteger(*result_double, result_smi);
            }
        } else {
            Self::ReparseJsonDoubleForError_u16_ptr(this, start);
        }
        *result_smi = 0;
        false
    }

    pub unsafe fn ReparseJsonDoubleForError_u16_ptr(this: *mut Self, start: *const u16) -> bool {
        let mut cursor = start;
        let end = (*this).end_;
        if *cursor == b'-' as u16 {
            cursor = cursor.add(1);
            if cursor == end || !IsDecimalDigit(*cursor as u32) {
                (*this).cursor_ = cursor;
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                        message_template::kJsonParseNoNumberAfterMinusSign,
                    ),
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                    this,
                    json_token::NUMBER,
                    __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
                );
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                        message_template::kJsonParseExponentPartMissingNumber,
                    ),
                );
                return true;
            }
            // We only reach here if a valid number with an exponent is immediately
            // followed by another 'e'/'E' (e.g. "1e1e"). The number itself is valid;
            // return false so the outer parser rejects the trailing 'e'.
            return false;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_DecodeString_SeqOneByteString_JsonString_ref_Handle_SeqOneByteString_Handle_S_40bdc(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle<SeqOneByteString>,
        hint: Handle<String_>,
    ) -> Handle<String_> {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let dest = SeqOneByteString::GetChars(intermediate.internal_op_arrow_const_e867b().op_arrow(), no_gc);
        if !(*string).has_escape() {
            CopyChars_u16_u8(dest, (*this).chars_.offset((*string).start() as isize), (*string).length() as usize);
            return Handle::<String_>::new_T_172::<SeqOneByteString>(intermediate);
        }
        Self::internal_DecodeString_u8_u8_ptr_u32_u32_2299_b89b0(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle::<String_>::new_T_172::<SeqOneByteString>(intermediate);
        }
        let data = base_Vector_d161b::<u8>::new_T_usize(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u8(data, DirectHandle::<String_>::internal_new_T_674_f08ef(hint)) {
            return hint;
        }
        Factory::InternalizeString::<SeqOneByteString>(Self::factory(this), intermediate)
    }

    pub unsafe fn internal_DecodeString_SeqTwoByteString_JsonString_ref_Handle_SeqTwoByteString_Handle_S_e374f(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle<SeqTwoByteString>,
        hint: Handle<String_>,
    ) -> Handle<String_> {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let dest = SeqTwoByteString::GetChars(intermediate.internal_op_arrow_const_e867b().op_arrow(), no_gc);
        if !(*string).has_escape() {
            CopyChars_u16_u16(dest, (*this).chars_.offset((*string).start() as isize), (*string).length() as usize);
            return Handle::<String_>::new_T_172::<SeqTwoByteString>(intermediate);
        }
        Self::internal_DecodeString_u16_u16_ptr_u32_u32_2299_c6226(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle::<String_>::new_T_172::<SeqTwoByteString>(intermediate);
        }
        let data = base_Vector_d161b::<u16>::new_T_usize(dest, (*string).length() as usize);
        if !hint.base.is_null() && Matches_u16(data, DirectHandle::<String_>::internal_new_T_674_f08ef(hint)) {
            return hint;
        }
        Factory::InternalizeString::<SeqTwoByteString>(Self::factory(this), intermediate)
    }

    pub unsafe fn internal_MakeString_JsonString_ref_Handle_String__50a89(
        this: *mut Self,
        string: *const JsonString,
        hint: Handle<String_>,
    ) -> Handle<String_> {
        if (*string).length() == 0 {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
        }
        if (*string).length() == 1 {
            let mut first_char: u16 = 0;
            if !(*string).has_escape() {
                first_char = *(*this).chars_.offset((*string).start() as isize);
            } else {
                Self::internal_DecodeString_u16_u16_ptr_u32_u32_2299_c6226(
                    this,
                    &raw mut first_char,
                    (*string).start(),
                    1,
                );
            }
            return FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                Self::factory(this) as *mut FactoryBase<Factory>,
                first_char,
            );
        }
        if !(*string).has_escape() {
            let mut should_internalize = (*string).internalize();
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
                    rt::local!(key, SeqSubStringKey<SeqOneByteString>);
                    SeqSubStringKey::<SeqOneByteString>::ctor(
                        key,
                        (*this).isolate_,
                        DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqOneByteString>(
                                (*this).source_,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                        (*string).start() as i32,
                        (*string).length() as i32,
                    );
                    let mut existing = StringTable::TryLookupKey_SeqOneByteSubStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        key,
                    );
                    if existing.__Cr_to_bool_const_b2e93() {
                        return Handle::<String_>::new_T_172::<InternalizedString>(
                            internal_handle_T_Isolate_ptr_72_3c72b::<InternalizedString>(
                                (*__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(
                                    &raw mut existing,
                                ))
                                .internal_op_deref_const_6bcd5(),
                                (*this).isolate_,
                            ),
                        );
                    }
                } else {
                    let chars = base_Vector_d161b::<u16>::new_T_usize(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    rt::local!(key, SequentialStringKey<u16>);
                    SequentialStringKey::<u16>::ctor_Vector_const_u16(
                        key,
                        chars,
                        HashSeed::new_Isolate_ptr((*this).isolate_),
                    );
                    let mut existing = StringTable::TryLookupKey_TwoByteStringKey_Isolate(
                        Isolate::string_table((*this).isolate_),
                        (*this).isolate_,
                        key,
                    );
                    if existing.__Cr_to_bool_const_b2e93() {
                        return Handle::<String_>::new_T_172::<InternalizedString>(
                            internal_handle_T_Isolate_ptr_72_3c72b::<InternalizedString>(
                                (*__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(
                                    &raw mut existing,
                                ))
                                .internal_op_deref_const_6bcd5(),
                                (*this).isolate_,
                            ),
                        );
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = base_Vector_d161b::<u16>::new_T_usize(
                        (*this).chars_.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    if Matches_u16(data, DirectHandle::<String_>::internal_new_T_674_f08ef(hint)) {
                        return hint;
                    }
                }
                if (*this).chars_may_relocate_ {
                    return Factory::InternalizeSubString_SeqTwoByteString_Handle(
                        Self::factory(this),
                        internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                            (*this).source_,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*string).start(),
                        (*string).length(),
                    );
                }
                let chars = base_Vector_d161b::<u16>::new_T_usize(
                    (*this).chars_.offset((*string).start() as isize),
                    (*string).length() as usize,
                );
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_InternalizeString_Vector_const_u16_10de3(
                        Self::factory(this) as *mut FactoryBase<Factory>,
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
            let intermediate =
                FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*string).length(),
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked();
            return Self::internal_DecodeString_SeqOneByteString_JsonString_ref_Handle_SeqOneByteString_Handle_S_40bdc(
                this,
                string,
                intermediate,
                hint,
            );
        }
        let intermediate =
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Self::factory(this) as *mut FactoryBase<Factory>,
                (*string).length(),
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
        Self::internal_DecodeString_SeqTwoByteString_JsonString_ref_Handle_SeqTwoByteString_Handle_S_e374f(
            this,
            string,
            intermediate,
            hint,
        )
    }

    pub unsafe fn internal_DecodeString_u8_u8_ptr_u32_u32_2299_b89b0(
        this: *mut Self,
        mut sink: *mut u8,
        start: u32,
        mut length: u32,
    ) {
        let mut cursor = (*this).chars_.offset(start as isize);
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

    pub unsafe fn internal_DecodeString_u16_u16_ptr_u32_u32_2299_c6226(
        this: *mut Self,
        mut sink: *mut u16,
        start: u32,
        mut length: u32,
    ) {
        let mut cursor = (*this).chars_.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find_const_u16_ptr_i8(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            __Cr_copy_n_T_usize_T_85_fb7cf::<u16>(cursor, to_copy, sink);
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

    pub unsafe fn internal_ScanJsonString_bool_fd496(this: *mut Self, needs_internalization: bool) -> JsonString {
        let start = Self::position(this);
        let mut offset = start;
        let mut has_escape = false;
        let mut bits: u32 = 0;
        // SIMD constants for string scanning, hoisted out of the loop.
        let tag = rt::room!(Simd<u16, 8>);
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
                        let input = LoadU::<u16, 8>(tag, (*this).cursor_);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = Or_1978::<u16, 8>(
                            Or_1978::<u16, 8>(Lt_Vec128_u16_8(input, mask_0x20), Eq_Vec128_u16_8(input, mask_quote)),
                            Or_1978::<u16, 8>(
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
                        let input = LoadU::<u16, 8>(tag, (*this).cursor_);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = Or_1978::<u16, 8>(
                            Or_1978::<u16, 8>(Lt_Vec128_u16_8(input, mask_0x20), Eq_Vec128_u16_8(input, mask_quote)),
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
                Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                    this,
                    json_token::ILLEGAL,
                    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseUnterminatedString),
                );
                break;
            }
            if *(*this).cursor_ == b'"' as u16 {
                let end = Self::position(this);
                Self::advance(this);
                let length = end.wrapping_sub(offset);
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
                let c = Self::internal_NextCharacter_8db58(this);
                if !IsInRange_u32_i32(c, 0, Latin1::kMaxChar as i32) {
                    Self::internal_ReportUnexpectedCharacter_u32_b453f(this, c);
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
                        let value = Self::internal_ScanUnicodeCharacter_956db(this);
                        if value == kInvalidUnicodeCharacter {
                            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                                this,
                                json_token::ILLEGAL,
                                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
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
                        Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                            this,
                            json_token::ILLEGAL,
                            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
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
            Self::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
                this,
                json_token::ILLEGAL,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kJsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }

    pub unsafe fn internal_Parse_Isolate_ptr_Handle_String__Handle_Object_option_21c22(
        isolate: *mut Isolate,
        source: Handle<String_>,
        reviver: Handle<Object>,
        script_details: __Cr_optional_695cf<ScriptDetails, __optional_move_base_ScriptDetails_1>,
    ) -> MaybeHandle<Object> {
        let _high_throughput_scope = rt::scoped(HighAllocationThroughputScope::new(V8::GetCurrentPlatform()));
        let mut collect_source_strings = IsCallable(reviver.internal_op_deref_const_2e33d());
        if IsJSFunction(reviver.internal_op_deref_const_2e33d()) {
            let reviver_sfi = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
                JSFunction::shared(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        reviver.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                isolate,
            );
            if SharedFunctionInfo::CanOnlyAccessFixedFormalParameters(
                reviver_sfi.internal_op_arrow_const_e867b().op_arrow(),
            ) && SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
                reviver_sfi.internal_op_arrow_const_e867b().op_arrow(),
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
        let mut result = Handle::<Object>::new();
        let val_node: MaybeHandle<Object>;
        {
            rt::local!(parser, Self);
            Self::internal_ctor_Isolate_ptr_Handle_String__optional_ScriptDetai_f26f8(
                parser,
                isolate,
                source,
                script_details,
            );
            let _parser = rt::guard(parser);
            if !Self::internal_ParseJson_bool_636f9(parser, collect_source_strings)
                .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            val_node = (*parser).parsed_val_node_;
            if (*v8_flags.p()).trace_json_parse_internalization.to_bool() {
                PrintF(c"[JSON.parse internalization] source length=%d remaining budget for heuristic-based string internalization=%u\n".as_ptr(), rt::va!(String_::length(source.internal_op_arrow_const_e867b().op_arrow()), (*parser).remaining_heuristic_internalizations_));
            }
        }
        if IsCallable(reviver.internal_op_deref_const_2e33d()) {
            return JsonParseInternalizer::Internalize(
                isolate,
                DirectHandle::<Object>::internal_new_T_674_f08ef(result),
                reviver,
                source,
                val_node,
                collect_source_strings,
            );
        }
        MaybeHandle::<Object>::new_T_39::<Object>(result)
    }

    #[inline]
    pub unsafe fn internal_CheckRawJson_Isolate_ptr_Handle_String__236b9(
        isolate: *mut Isolate,
        source: Handle<String_>,
    ) -> bool {
        rt::temp!(t_1, Self);
        Self::internal_ctor_Isolate_ptr_Handle_String__optional_ScriptDetai_f26f8(
            t_1.p(),
            isolate,
            source,
            __Cr_optional_695cf::<ScriptDetails, __optional_move_base_ScriptDetails_1>::__Cr_new_nullopt_t_5c5bd(
                nullopt,
            ),
        );
        Self::internal_ParseRawJson_67277(t_1.live())
    }

    #[inline]
    pub unsafe fn internal_CurrentCharacter_const_71f0f(this: *const Self) -> u32 {
        if Self::is_at_end(this) {
            return kEndOfString;
        }
        *(*this).cursor_ as u32
    }

    #[inline]
    pub unsafe fn internal_NextCharacter_8db58(this: *mut Self) -> u32 {
        Self::advance(this);
        Self::internal_CurrentCharacter_const_71f0f(this)
    }

    #[inline(always)]
    pub unsafe fn internal_ExpectNext_13_optional_MessageTemplate_540_6a445(
        this: *mut Self,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        let mut cursor = LocalCursor::<u16>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_13_LocalCursor_u16_ref(this, &raw mut cursor, errorMessage)
    }

    pub const internal_kMinOriginalSourceLengthForContext_0e6d3: i32 = kMaxContextCharacters * 2 + 1;

    #[inline]
    pub unsafe fn internal_UpdatePointersCallback_void_ptr_84194(parser: *mut rt::c_void) {
        Self::internal_UpdatePointers_512ec(parser as *mut Self);
    }

    #[inline]
    pub unsafe fn internal_UpdatePointers_512ec(this: *mut Self) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let chars = SeqTwoByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, SeqTwoByteString>(
                (*this).source_,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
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

impl<Char: Copy> JsonParser<Char> {
    #[inline(always)]
    pub unsafe fn peek(this: *const Self) -> JsonToken {
        // Check that the next token was scanned before using peek().
        (*this).next_
    }

    pub unsafe fn BuildJsonArray(this: *mut Self, start: usize) -> Handle<Object> {
        let length = SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_).wrapping_sub(start) as u32;
        let mut kind = PACKED_SMI_ELEMENTS;
        let mut i = start;
        while i < SmallVector_Handle_Object_128::size(&raw const (*this).element_stack_) {
            let value = (*SmallVector_Handle_Object_128::op_index(&raw mut (*this).element_stack_, i))
                .internal_op_deref_const_2e33d();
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
        let elements: Handle<FixedArrayBase> = if kind == PACKED_DOUBLE_ELEMENTS {
            FixedDoubleArray::New::<Char>(
                Self::isolate(this),
                length,
                JsonParser_BuildJsonArray_Lambda_1040::<Char> { this_: this, start },
                allocation_type::kYoung,
            )
        } else {
            Handle::<FixedArrayBase>::new_T_172::<FixedArray>(FixedArray::New::<Char>(
                Self::isolate(this),
                length,
                JsonParser_BuildJsonArray_Lambda_1043::<Char> { this_: this, start },
                allocation_type::kYoung,
                AllocationHint::new(),
            ))
        };
        Handle::<Object>::new_T_172::<JSArray>(HandleScope::internal_CloseAndEscape_T_254_d0f9d::<JSArray>(
            &raw mut inner_scope,
            Factory::NewJSArrayWithElements_u32(
                Self::factory(this),
                DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(elements),
                kind,
                length,
                allocation_type::kYoung,
            ),
        ))
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) { (*this).cursor_ = (*this).cursor_.add(1); }

    #[inline]
    pub unsafe fn Consume(this: *mut Self, token: JsonToken) { Self::advance(this); }

    #[inline(always)]
    pub unsafe fn IsNextToken(this: *const Self, cursor: *const Char) -> bool { cursor == (*this).end_ }

    #[inline]
    pub unsafe fn GetKeyChars(this: *mut Self, key: JsonString) -> base_Vector_d161b<Char> {
        // For escaped keys the source range starting at `key.start()` holds the raw
        // (undecoded) characters while `key.length()` is the decoded length, so the
        // bytes here do not represent the actual decoded key. Return an empty
        // vector to signal that the byte-compare transition fast path must be
        // skipped (see JSDataObjectBuilder::TryFastTransitionToPropertyKey).
        if key.has_escape() {
            return base_Vector_d161b::<Char>::new();
        }
        base_Vector_d161b::<Char>::new_T_usize((*this).chars_.offset(key.start() as isize), key.length() as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    #[inline]
    pub unsafe fn roots(this: *mut Self) -> ReadOnlyRoots { ReadOnlyRoots::new_Isolate_ptr((*this).isolate_) }

    #[inline]
    pub unsafe fn object_constructor(this: *mut Self) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).object_constructor_)
    }

    #[inline]
    pub unsafe fn is_at_end(this: *const Self) -> bool { (*this).cursor_ == (*this).end_ }

    #[inline]
    pub unsafe fn remaining_chars(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).cursor_) as usize }

    #[inline]
    pub unsafe fn position(this: *const Self) -> u32 { rt::ptr_diff((*this).cursor_, (*this).chars_) as u32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_GetNextNonWhitespaceToken_Lambda<Char> {
    pub local_next: *mut JsonToken,
    pub _of: std::marker::PhantomData<Char>,
}

impl JsonParser_GetNextNonWhitespaceToken_Lambda<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool {
        let current = GetTokenForCharacter_u8(c);
        let result = current != json_token::WHITESPACE;
        if result {
            *(*this).local_next = current;
        }
        result
    }
}

impl JsonParser_GetNextNonWhitespaceToken_Lambda<u16> {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, c: u16) -> bool {
        let current = GetTokenForCharacter_u16(c);
        let result = current != json_token::WHITESPACE;
        if result {
            *(*this).local_next = current;
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_ScanJsonPropertyKey_Lambda<Char> {
    pub index: *mut u32,
    pub _of: std::marker::PhantomData<Char>,
}

impl JsonParser_ScanJsonPropertyKey_Lambda<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool {
        !IsDecimalDigit(c as u32) || !TryAddArrayIndexChar_u8((*this).index, c)
    }
}

impl JsonParser_ScanJsonPropertyKey_Lambda<u16> {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, c: u16) -> bool {
        !IsDecimalDigit(c as u32) || !TryAddArrayIndexChar_u16((*this).index, c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyValueIterator {
    /// We need to store both the current iterator and the iterator end, since we
    /// don't want to iterate past the end on operator++ if the last property is an
    /// index property.
    pub it_: *const JsonProperty,
    pub end_: *const JsonProperty,
}

impl NamedPropertyValueIterator {
    #[inline]
    pub unsafe fn new(it: *const JsonProperty, end: *const JsonProperty) -> Self { Self { it_: it, end_: end } }

    #[inline]
    pub unsafe fn GetNext(this: *mut Self) -> Tagged_Object {
        let value = (*(*this).it_).value.internal_op_deref_const_2e33d();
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
pub struct JsonParser_NamedPropertyIterator<Char> {
    pub parser_: *mut JsonParser<Char>,
    pub start_: *const JsonProperty,
    pub it_: *const JsonProperty,
    pub end_: *const JsonProperty,
}

pub const kSupportsRawKeys: bool = true;

pub const kMayHaveDuplicateKeys: bool = true;

impl<Char: Copy> JsonParser_NamedPropertyIterator<Char> {
    #[inline]
    pub unsafe fn new(parser: *mut JsonParser<Char>, it: *const JsonProperty, end: *const JsonProperty) -> Self {
        let mut this = Self { parser_: parser, start_: std::ptr::null::<JsonProperty>(), it_: it, end_: end };
        while this.it_ != this.end_ && (*this.it_).string.is_index() {
            this.it_ = this.it_.add(1);
        }
        this.start_ = this.it_;
        this
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        loop {
            (*this).it_ = (*this).it_.add(1);
            if !((*this).it_ != (*this).end_ && (*(*this).it_).string.is_index()) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn Done(this: *const Self) -> bool { (*this).it_ == (*this).end_ }

    #[inline]
    pub unsafe fn GetKeyChars(this: *mut Self) -> base_Vector_d161b<Char> {
        JsonParser::<Char>::GetKeyChars((*this).parser_, (*(*this).it_).string)
    }

    #[inline]
    pub unsafe fn GetValue(this: *mut Self, will_revisit_value: bool) -> Handle<Object> {
        // Revisiting values is free, so we don't need to cache the value anywhere.
        (*(*this).it_).value
    }

    #[inline]
    pub unsafe fn RevisitValues(this: *mut Self) -> NamedPropertyValueIterator {
        NamedPropertyValueIterator::new((*this).start_, (*this).end_)
    }
}

impl JsonParser_NamedPropertyIterator<u8> {
    #[inline]
    pub unsafe fn internal_GetKey_Handle_String__cd631(
        this: *mut Self,
        expected_key_hint: Handle<String_>,
    ) -> Handle<InternalizedString> {
        internal_Cast_T_SourceLocation_520_d4b93::<String_, InternalizedString>(
            JsonParser::<u8>::internal_MakeString_JsonString_ref_Handle_String__1f7cd(
                (*this).parser_,
                &raw const (*(*this).it_).string,
                expected_key_hint,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl JsonParser_NamedPropertyIterator<u16> {
    #[inline]
    pub unsafe fn internal_GetKey_Handle_String__707c9(
        this: *mut Self,
        expected_key_hint: Handle<String_>,
    ) -> Handle<InternalizedString> {
        internal_Cast_T_SourceLocation_520_d4b93::<String_, InternalizedString>(
            JsonParser::<u16>::internal_MakeString_JsonString_ref_Handle_String__50a89(
                (*this).parser_,
                &raw const (*(*this).it_).string,
                expected_key_hint,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_BuildJsonArray_Lambda_1040<Char> {
    pub this_: *mut JsonParser<Char>,
    pub start: usize,
}

impl<Char: Copy> JsonParser_BuildJsonArray_Lambda_1040<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> f64 {
        Object::NumberValue_Tagged_Object(
            (*SmallVector_Handle_Object_128::op_index(
                &raw mut (*(*this).this_).element_stack_,
                (*this).start.wrapping_add(i as usize),
            ))
            .internal_op_deref_const_2e33d(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_BuildJsonArray_Lambda_1043<Char> {
    pub this_: *mut JsonParser<Char>,
    pub start: usize,
}

impl<Char: Copy> JsonParser_BuildJsonArray_Lambda_1043<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> Tagged_Object {
        (*SmallVector_Handle_Object_128::op_index(
            &raw mut (*(*this).this_).element_stack_,
            (*this).start.wrapping_add(i as usize),
        ))
        .internal_op_deref_const_2e33d()
    }
}

impl JsonParser<u8> {
    #[inline(always)]
    pub unsafe fn Check_LocalCursor_u8_ref<const N: u8>(this: *mut Self, cursor: *mut LocalCursor<u8>) -> bool {
        if Self::IsNextToken_u8_ptr::<N>(this, *LocalCursor::<u8>::to_u8_ptr_ref(cursor)) {
            LocalCursor::<u8>::op_inc(cursor);
            return true;
        }
        JsonParser::<u8>::SkipWhitespace(this, cursor);
        if Self::IsNextToken_u8_ptr::<N>(this, *LocalCursor::<u8>::to_u8_ptr_ref(cursor)) {
            LocalCursor::<u8>::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor::<u8>::to_u8_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u8(LocalCursor::<u8>::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_LocalCursor_u8_ref<const N: u8>(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        if Self::Check_LocalCursor_u8_ref::<N>(this, cursor) {
            return true;
        }
        LocalCursor::<u8>::Release(cursor);
        JsonParser::<u8>::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
            this,
            Self::peek(this),
            errorMessage,
        );
        false
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_u8_ptr<const N: u8>(this: *const Self, cursor: *const u8) -> bool {
        let expected_char: u8 = N;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn internal_Check_518_273db<const N: u8>(this: *mut Self) -> bool {
        let mut cursor = LocalCursor::<u8>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_LocalCursor_u8_ref::<N>(this, &raw mut cursor)
    }

    #[inline]
    pub unsafe fn internal_Expect_optional_MessageTemplate_524_f6377<const TOKEN: u8>(
        this: *mut Self,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        if Self::peek(this) == TOKEN {
            Self::advance(this);
            return true;
        }
        JsonParser::<u8>::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
            this,
            Self::peek(this),
            errorMessage,
        );
        false
    }

    #[inline(always)]
    pub unsafe fn internal_ExpectNext_optional_MessageTemplate_540_16abf<const N: u8>(
        this: *mut Self,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        let mut cursor = LocalCursor::<u8>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_LocalCursor_u8_ref::<N>(this, &raw mut cursor, errorMessage)
    }

    #[inline(always)]
    pub unsafe fn ScanLiteral_LocalCursor_u8_ref<const N: usize>(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        s: *const [i8; N],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end_, *LocalCursor::<u8>::to_u8_ptr_ref(cursor)) as usize;
        if remaining >= N - 1
            && CompareCharsEqual_i8_u8(
                (s as *const i8).add(1),
                (*LocalCursor::<u8>::to_u8_ptr_ref(cursor)).add(1),
                N - 2,
            )
        {
            LocalCursor::<u8>::op_add_assign(cursor, (N - 1) as isize);
            return true;
        }
        LocalCursor::<u8>::op_post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (N - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor::<u8>::op_deref(cursor) as i32 {
                LocalCursor::<u8>::Release(cursor);
                JsonParser::<u8>::internal_ReportUnexpectedCharacter_u32_0b434(this, *(*this).cursor_ as u32);
                return false;
            }
            LocalCursor::<u8>::op_post_inc(cursor, 0);
            i = i.wrapping_add(1);
        }
        LocalCursor::<u8>::Release(cursor);
        JsonParser::<u8>::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_90170(
            this,
            json_token::EOS,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
        );
        false
    }

    #[inline(always)]
    pub unsafe fn internal_ScanLiteral_i8_array_ref_577_8d5c9<const N: usize>(
        this: *mut Self,
        s: *const [i8; N],
    ) -> bool {
        let mut cursor = LocalCursor::<u8>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ScanLiteral_LocalCursor_u8_ref::<N>(this, &raw mut cursor, s)
    }
}

impl JsonParser<u16> {
    #[inline(always)]
    pub unsafe fn Check_LocalCursor_u16_ref<const N: u16>(this: *mut Self, cursor: *mut LocalCursor<u16>) -> bool {
        if Self::IsNextToken_u16_ptr::<N>(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            LocalCursor::<u16>::op_inc(cursor);
            return true;
        }
        JsonParser::<u16>::SkipWhitespace_LocalCursor_u16_ref(this, cursor);
        if Self::IsNextToken_u16_ptr::<N>(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            LocalCursor::<u16>::op_inc(cursor);
            return true;
        }
        (*this).next_ = if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < (*this).end_ {
            GetTokenForCharacter_u16(LocalCursor::<u16>::op_deref(cursor))
        } else {
            json_token::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn ExpectNext_LocalCursor_u16_ref<const N: u16>(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        if Self::Check_LocalCursor_u16_ref::<N>(this, cursor) {
            return true;
        }
        LocalCursor::<u16>::Release(cursor);
        JsonParser::<u16>::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
            this,
            Self::peek(this),
            errorMessage,
        );
        false
    }

    #[inline(always)]
    pub unsafe fn IsNextToken_u16_ptr<const N: u16>(this: *const Self, cursor: *const u16) -> bool {
        let expected_char: u16 = N;
        cursor < (*this).end_ && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn internal_Check_518_94c7d<const N: u16>(this: *mut Self) -> bool {
        let mut cursor = LocalCursor::<u16>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::Check_LocalCursor_u16_ref::<N>(this, &raw mut cursor)
    }

    #[inline]
    pub unsafe fn internal_Expect_optional_MessageTemplate_524_c8ed7<const TOKEN: u8>(
        this: *mut Self,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        if Self::peek(this) == TOKEN {
            Self::advance(this);
            return true;
        }
        JsonParser::<u16>::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
            this,
            Self::peek(this),
            errorMessage,
        );
        false
    }

    #[inline(always)]
    pub unsafe fn internal_ExpectNext_optional_MessageTemplate_540_0ed39<const N: u16>(
        this: *mut Self,
        errorMessage: __Cr_optional_15d95<i32>,
    ) -> bool {
        let mut cursor = LocalCursor::<u16>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ExpectNext_LocalCursor_u16_ref::<N>(this, &raw mut cursor, errorMessage)
    }

    #[inline(always)]
    pub unsafe fn ScanLiteral_LocalCursor_u16_ref<const N: usize>(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        s: *const [i8; N],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end_, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) as usize;
        if remaining >= N - 1
            && CompareCharsEqual_i8_u16(
                (s as *const i8).add(1),
                (*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1),
                N - 2,
            )
        {
            LocalCursor::<u16>::op_add_assign(cursor, (N - 1) as isize);
            return true;
        }
        LocalCursor::<u16>::op_post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (N - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor::<u16>::op_deref(cursor) as i32 {
                LocalCursor::<u16>::Release(cursor);
                JsonParser::<u16>::internal_ReportUnexpectedCharacter_u32_b453f(this, *(*this).cursor_ as u32);
                return false;
            }
            LocalCursor::<u16>::op_post_inc(cursor, 0);
            i = i.wrapping_add(1);
        }
        LocalCursor::<u16>::Release(cursor);
        JsonParser::<u16>::internal_ReportUnexpectedToken_JsonToken_optional_MessageTemplate_6f96d(
            this,
            json_token::EOS,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
        );
        false
    }

    #[inline(always)]
    pub unsafe fn internal_ScanLiteral_i8_array_ref_577_8ae4f<const N: usize>(
        this: *mut Self,
        s: *const [i8; N],
    ) -> bool {
        let mut cursor = LocalCursor::<u16>::new(&raw mut (*this).cursor_);
        let _cursor = rt::guard(&raw mut cursor);
        Self::ScanLiteral_LocalCursor_u16_ref::<N>(this, &raw mut cursor, s)
    }
}

pub unsafe fn GetFastKeyChars(
    isolate: *mut Isolate,
    key: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
) -> *const u8 {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    if map.base.base.op_eq::<1>(roots.internalized_one_byte_string_map().base.base.base) {
        SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                key,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            no_gc,
        )
    } else {
        ExternalOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, ExternalOneByteString>(
                key,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }
}

pub unsafe fn Matches_u8(chars: base_Vector_d161b<u8>, string: DirectHandle<String_>) -> bool {
    String_::IsEqualTo_0_u8(string.op_arrow().internal_op_arrow_const_e867b().op_arrow(), chars)
}

pub unsafe fn Matches_u16(chars: base_Vector_d161b<u16>, string: DirectHandle<String_>) -> bool {
    String_::IsEqualTo_0_u16(string.op_arrow().internal_op_arrow_const_e867b().op_arrow(), chars)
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
    pub value: Handle<Object>,
}

impl JsonProperty {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { string: JsonString::new(), value: Handle::<Object>::new() };
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn new_JsonString_ref(string: JsonString) -> Self { Self { string, value: Handle::<Object>::new() } }

    #[inline]
    pub unsafe fn new_JsonString_ref_Handle_Object(string: JsonString, value: Handle<Object>) -> Self {
        Self { string, value }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParseInternalizer {
    pub isolate_: *mut Isolate,
    pub reviver_: Handle<JSReceiver>,
    pub source_: Handle<String_>,
}

impl JsonParseInternalizer {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, reviver: Handle<JSReceiver>, source: Handle<String_>) -> Self {
        Self { isolate_: isolate, reviver_: reviver, source_: source }
    }
}

pub type JsonParseInternalizer_ReviverMode = u32;
impl JsonParseInternalizer {
    /// Two-arg reviver callback, no context argument.
    pub const kWithoutContext: JsonParseInternalizer_ReviverMode = 0;
    /// Three-arg reviver callback, context argument has no
    /// source property.
    pub const kWithoutSource: JsonParseInternalizer_ReviverMode = 1;
    /// Three-arg reviver callback, context object has source
    /// property.
    pub const kWithSource: JsonParseInternalizer_ReviverMode = 2;

    #[inline]
    pub unsafe fn NoSource(old_mode: JsonParseInternalizer_ReviverMode) -> JsonParseInternalizer_ReviverMode {
        if old_mode == Self::kWithSource {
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

/// Caches `JsonParser::cursor_` in a local variable during hot scanning loops
/// and writes it back on exit. Because `LocalCursor` does not escape the
/// function, Scalar Replacement of Aggregates (SROA) breaks the struct into
/// scalar values and keeps `cursor_` in a register on the fast path.
///
/// Updating `this->cursor_` directly forces memory loads and stores in the loop
/// for two reasons:
/// 1. Each fast-path step can bail out to cold helper methods on `this` that
///    read `this->cursor_`. Clang will not sink a memory store out of the hot
///    loop into those cold bailout paths (Partial Dead Store Elimination), so
///    updating `this->cursor_` directly writes to memory before every branch.
/// 2. V8 builds with `-fno-strict-aliasing` and `this` escapes, so Clang cannot
///    prove that other writes in the loop (such as allocating a Handle or
///    pushing to `property_stack_`) do not alias `this->cursor_`.
///
/// Helpers taking `LocalCursor&` must be `V8_INLINE` so `LocalCursor` stays in a
/// register. Before calling a method that uses `this->cursor_` directly or may
/// trigger GC (which updates `this->cursor_` if the input string moves), use
/// `Suspend()` to write the local cursor back beforehand and reload it after, or
/// `Release()` when exiting `LocalCursor`'s scope without using it again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalCursor<Char> {
    pub cursor_ref_: *mut *const Char,
    pub cursor_: *const Char,
}

impl<Char: Copy> rt::Destroy for LocalCursor<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor<Char>) { LocalCursor::<Char>::dtor(this) }
}

impl<Char: Copy> LocalCursor<Char> {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut *const Char) -> Self { Self { cursor_ref_: cursor, cursor_: *cursor } }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).cursor_ref_.is_null() {
            *(*this).cursor_ref_ = (*this).cursor_;
        }
    }

    #[inline(always)]
    pub unsafe fn Flush(this: *mut Self) { *(*this).cursor_ref_ = (*this).cursor_; }

    #[inline(always)]
    pub unsafe fn Reload(this: *mut Self) { (*this).cursor_ = *(*this).cursor_ref_; }

    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) {
        Self::Flush(this);
        (*this).cursor_ref_ = std::ptr::null_mut::<*const Char>();
    }

    #[inline(always)]
    pub unsafe fn Suspend(ret: *mut LocalCursor_SuspendScope<Char>, this: *mut Self) {
        *ret = LocalCursor_SuspendScope::<Char>::new(this);
    }

    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).cursor_ = (*this).cursor_.add(1);
        this
    }

    #[inline(always)]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> *const Char {
        let v_1 = (*this).cursor_;
        (*this).cursor_ = v_1.add(1);
        v_1
    }

    #[inline(always)]
    pub unsafe fn op_add_assign(this: *mut Self, n: isize) -> *mut Self {
        (*this).cursor_ = (*this).cursor_.offset(n);
        this
    }

    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> Char { *(*this).cursor_ }
}

/// Flushes the local cursor to `JsonParser::cursor_` on construction and
/// reloads it on destruction for calls that access `JsonParser::cursor_` or
/// may trigger GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalCursor_SuspendScope<Char> {
    pub cursor_: *mut LocalCursor<Char>,
}

impl<Char: Copy> rt::Destroy for LocalCursor_SuspendScope<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor_SuspendScope<Char>) { LocalCursor_SuspendScope::<Char>::dtor(this) }
}

impl<Char: Copy> LocalCursor_SuspendScope<Char> {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut LocalCursor<Char>) -> Self {
        let this = Self { cursor_: cursor };
        LocalCursor::<Char>::Flush(this.cursor_);
        this
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { LocalCursor::<Char>::Reload((*this).cursor_); }
}

impl LocalCursor<u8> {
    #[inline(always)]
    pub unsafe fn to_u8_ptr_ref(this: *mut Self) -> *mut *const u8 { &raw mut (*this).cursor_ }
}

impl LocalCursor<u16> {
    #[inline(always)]
    pub unsafe fn to_u16_ptr_ref(this: *mut Self) -> *mut *const u16 { &raw mut (*this).cursor_ }
}

/// A json parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser<Char> {
    pub isolate_: *mut Isolate,
    pub next_: JsonToken,
    /// Indicates whether the bytes underneath source_ can relocate during GC.
    pub chars_may_relocate_: bool,
    pub object_constructor_: Handle<JSFunction>,
    pub original_source_: Handle<String_>,
    pub source_: Handle<String_>,
    /// Script details for error reporting. When provided, error Script
    /// objects will use this information instead of inferring from the
    /// stack frame.
    pub script_details_: __Cr_optional_695cf<ScriptDetails, __optional_move_base_ScriptDetails_1>,
    /// The parsed value's source to be passed to the reviver, if the reviver is
    /// callable.
    pub parsed_val_node_: MaybeHandle<Object>,
    /// Inline capacities sized to avoid heap reallocations on medium-sized JSON
    /// arrays and objects (~100 elements) while keeping the stack-allocated
    /// JsonParser modest (~2.5 KiB of inline buffers; JsonParser is not
    /// instantiated recursively).
    pub element_stack_: SmallVector_Handle_Object_128,
    pub property_stack_: SmallVector_JsonProperty_32,
    pub double_elements_: SmallVector_f64_64,
    pub smi_elements_: SmallVector_i32_64,
    /// Cached pointer to the raw chars in source. In case source is on-heap, we
    /// register an UpdatePointers callback. For this reason, chars_, cursor_ and
    /// end_ should never be locally cached across a possible allocation. The scope
    /// in which we cache chars has to be guarded by a DisallowGarbageCollection
    /// scope.
    pub cursor_: *const Char,
    pub end_: *const Char,
    pub chars_: *const Char,
    /// Remaining budget for heuristic internalization of non-key, short one-byte
    /// strings.
    pub remaining_heuristic_internalizations_: u32,
}

impl rt::Destroy for JsonParser<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser<u8>) { JsonParser::<u8>::internal_dtor_d2540(this) }
}

impl rt::Destroy for JsonParser<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser<u16>) { JsonParser::<u16>::internal_dtor_022f7(this) }
}

pub const kEndOfString: u32 = u32::MAX;

pub const kInvalidUnicodeCharacter: u32 = u32::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_JsonContinuation<Char> {
    pub scope: HandleScope,
    pub max_index: u32,
    pub elements: u32,
    /// True if ParseFastJsonObjectProperties matched all property keys against
    /// the feedback map in exact sequence with no trailing properties. Used by
    /// BuildJsonObject for direct layout allocation.
    pub fast_keys_matched: bool,
    pub type_and_index_: u32,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> rt::Destroy for JsonParser_JsonContinuation<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_JsonContinuation<Char>) { JsonParser_JsonContinuation::<Char>::dtor(this) }
}

impl<Char: Copy> JsonParser_JsonContinuation<Char> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            scope: HandleScope::new_HandleScope_ref(&raw mut (*p1).scope),
            max_index: (*p1).max_index,
            elements: (*p1).elements,
            fast_keys_matched: (*p1).fast_keys_matched,
            type_and_index_: (*p1).type_and_index_,
            _of: std::marker::PhantomData,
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

    #[inline]
    pub unsafe fn new_Isolate_ptr(
        isolate: *mut Isolate,
        type_: JsonParser_JsonContinuation_Type,
        index: usize,
    ) -> Self {
        Self {
            scope: HandleScope::new(isolate),
            max_index: 0,
            elements: 0,
            fast_keys_matched: false,
            type_and_index_: BitField_FastIterableState_0_2::base_encode_T_32665::<{ base_kShift_185f4 }>(type_)
                | BitField_usize_2_30::base_encode_usize_c0885::<
                    { BitField_usize_2_30::base_kMax_6fb3f },
                    { base_kShift_e82a8 },
                >(index),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn type_<const N: u32>(this: *const Self) -> JsonParser_JsonContinuation_Type {
        BitField_FastIterableState_0_2::base_decode_u32_b9b77::<N, { base_kShift_185f4 }>((*this).type_and_index_)
    }

    #[inline]
    pub unsafe fn set_type<const N: u32>(this: *mut Self, type_: JsonParser_JsonContinuation_Type) {
        (*this).type_and_index_ = BitField_FastIterableState_0_2::base_update_u32_T_a3d73::<N, { base_kShift_185f4 }>(
            (*this).type_and_index_,
            type_,
        );
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        BitField_usize_2_30::base_decode_u32_04ef3::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(
            (*this).type_and_index_,
        )
    }
}

pub type JsonParser_JsonContinuation_Type = u8;
pub const kReturn: JsonParser_JsonContinuation_Type = 0;
pub const kObjectProperty: JsonParser_JsonContinuation_Type = 1;
pub const kArrayElement: JsonParser_JsonContinuation_Type = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_JsonContinuations<Char> {
    pub isolate_: *mut Isolate,
    pub stack_: __Cr_vector_a38e9<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>,
    pub cont_: JsonParser_JsonContinuation<Char>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> rt::Destroy for JsonParser_JsonContinuations<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser_JsonContinuations<Char>) {
        JsonParser_JsonContinuations::<Char>::dtor(this)
    }
}

impl<Char: Copy> JsonParser_JsonContinuations<Char> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate)
    where
        __Cr___split_buffer_03b59<JsonParser_JsonContinuation<Char>>: rt::Destroy,
    {
        (*this).isolate_ = isolate;
        (*this).stack_ =
            __Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::new();
        (*this).cont_ = JsonParser_JsonContinuation::<Char>::new_Isolate_ptr(isolate, kReturn, 0);
        __Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::__Cr_reserve_usize_3284f(&raw mut (*this).stack_, 16);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        while
            !__Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::empty(
                &raw const (*this).stack_,
            )
        {
            Self::Pop(this);
        }
        JsonParser_JsonContinuation::<Char>::dtor(&raw mut (*this).cont_);
        __Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::__Cr_dtor_0bc61(&raw mut (*this).stack_);
    }

    #[inline]
    pub unsafe fn New(this: *mut Self, type_: JsonParser_JsonContinuation_Type, index: usize)
    where
        __Cr___split_buffer_03b59<JsonParser_JsonContinuation<Char>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::emplace_back_JsonContinuation_ref(&raw mut (*this).stack_, &raw mut (*this).cont_);
        JsonParser_JsonContinuation::<Char>::op_assign(
            &raw mut (*this).cont_,
            &mut rt::scoped(JsonParser_JsonContinuation::<Char>::new_Isolate_ptr((*this).isolate_, type_, index)).0,
        );
    }

    #[inline]
    pub unsafe fn CloseAndEscape(this: *mut Self, value: Handle<Object>) -> Handle<Object> {
        HandleScope::CloseAndEscape_Object_Handle(&raw mut (*this).cont_.scope, value)
    }

    #[inline]
    pub unsafe fn CloseAndEscape_Handle_Object(
        this: *mut Self,
        value: Handle<Object>,
        val_node: Handle<Object>,
    ) -> pair_Handle_Object_Handle_Object {
        let raw_val_node = val_node.internal_op_deref_const_2e33d();
        let escaped_value = HandleScope::CloseAndEscape_Object_Handle(&raw mut (*this).cont_.scope, value);
        let escaped_val_node = HandleScope::CloseAndEscape_Object_Handle(
            &raw mut (*this).cont_.scope,
            handle_Object(raw_val_node, (*this).isolate_),
        );
        pair_Handle_Object_Handle_Object::__Cr_new_T_T_155_a811d(escaped_value, escaped_val_node)
    }

    /// Pops the current continuation (closing its HandleScope) and recreates the
    /// handle(s) in the restored parent HandleScope. Using CloseAndEscape
    /// followed by Pop would redundantly close the current HandleScope twice (or
    /// three times when escaping two handles).
    #[inline]
    pub unsafe fn PopAndEscape(this: *mut Self, value: Handle<Object>) -> Handle<Object> {
        let raw_value = value.internal_op_deref_const_2e33d();
        Self::Pop(this);
        handle_Object(raw_value, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn PopAndEscape_DirectHandle_FixedArray(
        this: *mut Self,
        value: Handle<Object>,
        val_node: DirectHandle<FixedArray>,
    ) -> pair_Handle_Object_Handle_FixedArray {
        let raw_value = value.internal_op_deref_const_2e33d();
        let raw_val_node = val_node.internal_op_deref_const_6bcd5();
        Self::Pop(this);
        pair_Handle_Object_Handle_FixedArray::__Cr_new_T_T_155_a811d(
            handle_Object(raw_value, (*this).isolate_),
            internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(raw_val_node, (*this).isolate_),
        )
    }

    #[inline]
    pub unsafe fn PopAndEscape_Handle_ObjectTwoHashTable(
        this: *mut Self,
        value: Handle<Object>,
        val_node: Handle<ObjectTwoHashTable>,
    ) -> pair_Handle_Object_aa96 {
        let raw_value = value.internal_op_deref_const_2e33d();
        let raw_val_node = val_node.internal_op_deref_const_a21ff();
        Self::Pop(this);
        pair_Handle_Object_aa96::__Cr_new_T_T_155_a811d(
            handle_Object(raw_value, (*this).isolate_),
            internal_handle_T_Isolate_ptr_72_3c72b::<ObjectTwoHashTable>(raw_val_node, (*this).isolate_),
        )
    }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> *mut JsonParser_JsonContinuation<Char> { &raw mut (*this).cont_ }

    #[inline]
    pub unsafe fn current_const(this: *const Self) -> *const JsonParser_JsonContinuation<Char> {
        &raw const (*this).cont_
    }

    #[inline]
    pub unsafe fn HasArrayFeedback<const N: u32>(this: *const Self, element_stack_size: usize) -> bool {
        !__Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::empty(
            &raw const (*this).stack_,
        ) && JsonParser_JsonContinuation::<Char>::type_::<N>(__Cr_vector_a38e9::<
            JsonParser_JsonContinuation<Char>,
            allocator<JsonParser_JsonContinuation<Char>>,
        >::back_const(&raw const (*this).stack_))
            == kArrayElement
            && JsonParser_JsonContinuation::<Char>::index(__Cr_vector_a38e9::<
                JsonParser_JsonContinuation<Char>,
                allocator<JsonParser_JsonContinuation<Char>>,
            >::back_const(&raw const (*this).stack_))
                < element_stack_size
    }

    #[inline]
    pub unsafe fn Pop(this: *mut Self) {
        JsonParser_JsonContinuation::<Char>::op_assign(
            &raw mut (*this).cont_,
            __Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::back(
                &raw mut (*this).stack_,
            ),
        );
        __Cr_vector_a38e9::<JsonParser_JsonContinuation<Char>, allocator<JsonParser_JsonContinuation<Char>>>::__Cr_pop_back_f9421(&raw mut (*this).stack_);
    }
}

pub const kMaxContextCharacters: i32 = 10;
