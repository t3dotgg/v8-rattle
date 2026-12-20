// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/intl-objects.cc, src/objects/intl-objects.h

use crate::imports::{
    addSupportedLocale, adoptDefault, build, build_const, canonicalize, clearExtensions, createCanonical,
    createDefault, createEnumeration, createInstanceByName, createKeywords, createTimeZone,
    createTimeZoneIDEnumeration, ctor_i8, ctor_i8_ptr_i32_EInvariant, ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, ctor_u16_ptr,
    detectHostTimeZone, forLanguageTag, getAvailableNames, getBaseName, getBestMatchResult,
    getBestMatchResult_Iterator__ref, getCanonicalID, getCountry, getDisplayName, getInstance, getKeywordValue,
    getKeywordValues, getLanguage, getScript, getTerminatedBuffer, getTime, icu_78_clone_const_6f61d,
    icu_78_createInstance_Locale_ref_UErrorCode_ref_aa568, icu_78_ctor_00728, icu_78_ctor_4f8e5,
    icu_78_ctor_Locale_ref_4c688, icu_78_ctor_Locale_ref_dbbe4, icu_78_ctor_d8abf, icu_78_ctor_i8_ptr_0e3bd,
    icu_78_ctor_i8_ptr_e511e, icu_78_dtor_64fab, icu_78_dtor_8d272,
    icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_3051f,
    icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3, icu_78_getName_const_1aa0f,
    icu_78_getName_const_da6f2, icu_78_op_assign_Locale_ref_38e3d, icu_78_op_assign_Locale_ref_b9a73, isAlgorithmic,
    makeResolvedLocale, setDefaultLocale, setLocale, setTo, setUnicodeLocaleKeyword, strcmp, tempSubString, toUTF8,
    u_strcmp_78, ucurr_getName_78, ucurr_openISOCurrencies_78, uenum_close_78, uenum_next_78,
    uloc_openAvailableByType_78, uloc_toLegacyType_78, uloc_toUnicodeLocaleKey_78, uloc_toUnicodeLocaleType_78,
    ures_close_78, ures_getByKey_78, ures_open_78,
};
use crate::include::v8_internal::{KB, ManagedTypeId, managed_type_id};
use crate::include::v8_maybe::{
    Just_Locale, Just_NumberFormatDigitOptions, Just_ResolvedLocale, Just_bool_148, Just_string, Just_vector_string,
    Just_vector_string_148, Maybe_Locale, Maybe_MatcherOption, Maybe_NumberFormatDigitOptions, Maybe_ResolvedLocale,
    Maybe_RoundingPriority, Maybe_TrailingZeroDisplay, Maybe_bool, Maybe_i32, Maybe_string, Maybe_vector_string,
    Nothing_Locale, Nothing_NumberFormatDigitOptions, Nothing_ResolvedLocale, Nothing_bool, Nothing_string,
    Nothing_vector_string, kNullMaybe, v8_Maybe_RoundingMode_3f581,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::lib::__functional::operations::less_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    op_eq_Collator, op_eq_LocalizedNumberFormatter, shared_ptr_UMemory, static_pointer_cast_Collator_UMemory,
    static_pointer_cast_LocalizedNumberFormatter_UMemory,
};
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__tree::__tree_const_iterator_string_3d7e;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::map::map_string_string;
use crate::lib::set::set_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::lib::third_party::icu::source::common::unicode::bytestream::StringByteSink_string;
use crate::lib::third_party::icu::source::common::unicode::char16ptr::ConstChar16Ptr;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::localematcher::{
    LocaleMatcher, LocaleMatcher_Builder, LocaleMatcher_Result_,
};
use crate::lib::third_party::icu::source::common::unicode::locid::{Locale, Locale_Iterator_};
use crate::lib::third_party::icu::source::common::unicode::normalizer2::Normalizer2_vtable;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumeration_vtable};
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::ucurr::{UCURR_COMMON, UCURR_LONG_NAME, UCURR_NON_DEPRECATED};
use crate::lib::third_party::icu::source::common::unicode::uloc::ULOC_AVAILABLE_WITH_LEGACY_ALIASES;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::unorm2::{UNORM2_COMPOSE, UNORM2_DECOMPOSE, UNormalization2Mode};
use crate::lib::third_party::icu::source::common::unicode::ustring::{u_strToLower_78_plain, u_strToUpper_78_plain};
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    UErrorCode, U_BUFFER_OVERFLOW_ERROR, U_FAILURE, U_STRING_NOT_TERMINATED_WARNING, U_SUCCESS, U_ZERO_ERROR,
};
use crate::lib::third_party::icu::source::i18n::unicode::basictz::{BasicTimeZone, BasicTimeZone_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, Collator_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{FormattedValue, FormattedValue_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZone_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::tztrans::TimeZoneTransition;
use crate::lib::third_party::icu::source::i18n::unicode::ucal::{
    UCAL_TZ_LOCAL_FORMER, UCAL_TZ_LOCAL_LATTER, UCAL_ZONE_TYPE_CANONICAL_LOCATION,
};
use crate::lib::third_party::icu::source::i18n::unicode::ucol::{UCOL_EQUAL, UCOL_GREATER, UCOL_LESS, UCollationResult};
use crate::lib::third_party::icu::source::i18n::unicode::unum::{
    UNUM_APPROXIMATELY_SIGN_FIELD, UNUM_COMPACT_FIELD, UNUM_CURRENCY_FIELD, UNUM_DECIMAL_SEPARATOR_FIELD,
    UNUM_EXPONENT_FIELD, UNUM_EXPONENT_SIGN_FIELD, UNUM_EXPONENT_SYMBOL_FIELD, UNUM_FRACTION_FIELD,
    UNUM_GROUPING_SEPARATOR_FIELD, UNUM_INTEGER_FIELD, UNUM_MEASURE_UNIT_FIELD, UNUM_PERCENT_FIELD, UNUM_PERMILL_FIELD,
    UNUM_SIGN_FIELD, UNumberFormatFields,
};
use crate::opaque::UResourceBundle;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::timezone_cache::{TimezoneCache, TimezoneCache_TimeZoneDetection, timezone_cache_time_zone_detection};
use crate::src::base::vector::{VectorOf_string_view_ref, Vector_const_u16, Vector_const_u8};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, allocation_type, kMaxUInt32, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::lazy_instance::{
    LazyInstanceImpl_7b35, LazyInstanceImpl_AvailableLocales_56a3, LazyInstanceImpl_cbaa,
};
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_string_ptr_string;
use crate::src::copies::lib::__algorithm::replace::replace___wrap_iter_i8_ptr_i8;
use crate::src::copies::lib::__algorithm::transform::transform_9533;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_2cd9a, __Cr_function_fn_42813, op_eq_bool_const_i8_ptr, op_eq_string_const_i8_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Locale_ptr, op_eq___wrap_iter_const_Locale_ptr_ref, op_eq___wrap_iter_const_string_ptr_ref,
    op_eq___wrap_iter_string_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_u16_array_96984, op_eq_NumberingSystem_c742, op_eq_UnicodeString_07b0, unique_ptr_BreakIterator,
    unique_ptr_NumberingSystem, unique_ptr_StringEnumeration, unique_ptr_TimeZone, unique_ptr_UnicodeString,
    unique_ptr_const_BasicTimeZone,
};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_RoundingMode_36518, optional_DisallowSandboxAccess, optional_MatcherOption,
    optional_RoundingPriority, optional_TrailingZeroDisplay, optional_UCollationResult,
};
use crate::src::copies::lib::__tree::op_ne___tree_const_iterator_string_3d7e_ref;
use crate::src::copies::lib::__vector::vector::vector_Locale;
use crate::src::copies::lib::array::{
    __Cr_array_RoundingMode_9_5dca4, array_MatcherOption_2, array_RoundingPriority_3, array_TrailingZeroDisplay_2,
    to_array_const_string_view_2, to_array_const_string_view_3, to_array_const_string_view_9,
};
use crate::src::copies::lib::span::{
    __Cr_span_const_RoundingMode_0e729, span_const_MatcherOption, span_const_RoundingPriority,
    span_const_TrailingZeroDisplay, span_const_string_view,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck, isolate_icu_object_cache_type};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandleVector_BigInt, DirectHandle_BigInt, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSCollator, DirectHandle_JSFunction,
    DirectHandle_JSNumberFormat, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_Object, DirectHandle_SeqOneByteString, DirectHandle_String_, Handle_JSObject, Handle_Object,
    Handle_SeqOneByteString, Handle_SeqString, Handle_SeqTwoByteString, handle_String_,
    indirect_handle_String__Isolate_ptr,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSArray, MaybeDirectHandle_JSCollator, MaybeDirectHandle_JSNumberFormat,
    MaybeDirectHandle_JSObject, MaybeDirectHandle_Object, MaybeDirectHandle_String_, MaybeHandle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_JSFunction_JSFunction_Tagged, Cast_JSLocale_Object_DirectHandle, Cast_SeqOneByteString_String__Tagged,
    Cast_String__Object_DirectHandle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_object::{IsJSLocale, IsJSReceiver, IsString};
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_list_format::CheckListPattern;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::{CheckNumberElements, JSNumberFormat};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::managed::{
    Managed_Collator, Managed_Collator_Ptr, Managed_LocalizedNumberFormatter, Managed_LocalizedNumberFormatter_Ptr,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, DefaultNumberOption, GetNumberOption, GetStringOption, GetStringOption_MatcherOption,
    GetStringOption_RoundingPriority, GetStringOption_TrailingZeroDisplay,
    internal_GetStringOption_RoundingMode_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_1cd25,
};
use crate::src::objects::property_details::{NONE, PropertyAttributes};
use crate::src::objects::string::{SeqOneByteString, SeqString, SeqTwoByteString, String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_Object, Tagged_String_};
use crate::src::strings::char_predicates::{IsAsciiLower_i8, IsAsciiLower_u8, IsAsciiUpper_u16, ToAsciiLower, ToAsciiUpper};
use crate::src::strings::string_case::{
    FastAsciiCasePrefixLength_ToUppercase, FastAsciiConvert_ToLowercase, FastAsciiConvert_ToUppercase,
};
use crate::src::utils::allocation::NewArray_u16;
use crate::src::utils::memcopy::{
    CopyChars_u16_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9,
    internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_aef68,
};

// Performs a SBXCHECK-ed conversion from V8 length to ICU length (int32_t).
pub unsafe fn to_icu_length(value: u32) -> i32 {
    let result = value as i32;
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLEImpl_i32_i32(0, result);
    rt::check!(_cmp, V8_Fatal, c"0 <= result");
    result
}

// Performs a SBXCHECK-ed conversion from ICU length (int32_t) to V8 length.
pub unsafe fn from_icu_length(value: i32) -> u32 {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLEImpl_i32_i32(0, value);
    rt::check!(_cmp, V8_Fatal, c"0 <= value");
    value as u32
}

#[inline]
pub unsafe fn AsOneByte(ch: u16) -> u8 { ch as u8 }

pub static kToLower: rt::Const<[u8; 256]> = rt::Const::new([
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
    0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2A,
    0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x3B, 0x3C, 0x3D,
    0x3E, 0x3F, 0x40, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70,
    0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x5B, 0x5C, 0x5D, 0x5E, 0x5F, 0x60, 0x61, 0x62, 0x63,
    0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76,
    0x77, 0x78, 0x79, 0x7A, 0x7B, 0x7C, 0x7D, 0x7E, 0x7F, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
    0x8A, 0x8B, 0x8C, 0x8D, 0x8E, 0x8F, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B, 0x9C,
    0x9D, 0x9E, 0x9F, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF,
    0xB0, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xBE, 0xBF, 0xE0, 0xE1, 0xE2,
    0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xEB, 0xEC, 0xED, 0xEE, 0xEF, 0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5,
    0xF6, 0xD7, 0xF8, 0xF9, 0xFA, 0xFB, 0xFC, 0xFD, 0xFE, 0xDF, 0xE0, 0xE1, 0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8,
    0xE9, 0xEA, 0xEB, 0xEC, 0xED, 0xEE, 0xEF, 0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9, 0xFA, 0xFB,
    0xFC, 0xFD, 0xFE, 0xFF,
]);

#[inline]
pub unsafe fn ToLatin1Lower(ch: u8) -> u8 { *(kToLower.p() as *const u8).offset(ch as isize) }

// Does not work for U+00DF (sharp-s), U+00B5 (micron), U+00FF, or two-byte
// values.
#[inline]
pub unsafe fn ToLatin1Upper(ch: u8) -> u8 {
    ch & !(((IsAsciiLower_u8(ch) || ((ch & 0xE0) == 0xE0 && ch != 0xF7)) as u8) << 5)
}

pub unsafe fn ToUpperFastASCII(src: Vector_const_u16, result: DirectHandle_SeqOneByteString) -> bool {
    // Do a faster loop for the case where all the characters are ASCII.
    let mut ored: u16 = 0;
    let mut index: u32 = 0;
    let mut it: *const u16 = src.begin();
    while it != src.end() {
        let ch = *it;
        ored |= ch;
        SeqOneByteString::SeqOneByteStringSet(
            result.op_arrow().op_arrow().op_arrow(),
            index,
            ToAsciiUpper(ch as u32) as u16,
        );
        index = index.wrapping_add(1);
        it = it.add(1);
    }
    (ored as i32 & !0x7F) == 0
}

pub const sharp_s: u16 = 0xDF;

pub unsafe fn ToUpperOneByte_u8(src: Vector_const_u8, mut dest: *mut u8, sharp_s_count: *mut u32) -> bool {
    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count = 0;
    let mut it: *const u8 = src.begin();
    while it != src.end() {
        'next: {
            let ch = AsOneByte(*it as u16);
            if ch as i32 == sharp_s as i32 {
                *sharp_s_count = (*sharp_s_count).wrapping_add(1);
                break 'next;
            }
            if ch == 0xB5 || ch == 0xFF {
                // Since this upper-cased character does not fit in an 8-bit string, we
                // need to take the 16-bit path.
                return false;
            }
            let v_1 = dest;
            dest = v_1.add(1);
            *v_1 = ToLatin1Upper(ch);
        }
        it = it.add(1);
    }
    true
}

pub unsafe fn ToUpperOneByte_u16(src: Vector_const_u16, mut dest: *mut u8, sharp_s_count: *mut u32) -> bool {
    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count = 0;
    let mut it: *const u16 = src.begin();
    while it != src.end() {
        'next: {
            let ch = AsOneByte(*it);
            if ch as i32 == sharp_s as i32 {
                *sharp_s_count = (*sharp_s_count).wrapping_add(1);
                break 'next;
            }
            if ch == 0xB5 || ch == 0xFF {
                // Since this upper-cased character does not fit in an 8-bit string, we
                // need to take the 16-bit path.
                return false;
            }
            let v_1 = dest;
            dest = v_1.add(1);
            *v_1 = ToLatin1Upper(ch);
        }
        it = it.add(1);
    }
    true
}

pub unsafe fn ToUpperWithSharpS_u8(src: Vector_const_u8, result: DirectHandle_SeqOneByteString) {
    let mut dest_index: u32 = 0;
    let mut it: *const u8 = src.begin();
    while it != src.end() {
        let ch = AsOneByte(*it as u16);
        if ch as i32 == sharp_s as i32 {
            SeqOneByteString::SeqOneByteStringSet(result.op_arrow().op_arrow().op_arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
            SeqOneByteString::SeqOneByteStringSet(result.op_arrow().op_arrow().op_arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
        } else {
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().op_arrow().op_arrow(),
                dest_index,
                ToLatin1Upper(ch) as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

pub unsafe fn ToUpperWithSharpS_u16(src: Vector_const_u16, result: DirectHandle_SeqOneByteString) {
    let mut dest_index: u32 = 0;
    let mut it: *const u16 = src.begin();
    while it != src.end() {
        let ch = AsOneByte(*it);
        if ch as i32 == sharp_s as i32 {
            SeqOneByteString::SeqOneByteStringSet(result.op_arrow().op_arrow().op_arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
            SeqOneByteString::SeqOneByteStringSet(result.op_arrow().op_arrow().op_arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
        } else {
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().op_arrow().op_arrow(),
                dest_index,
                ToLatin1Upper(ch) as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

#[inline]
pub unsafe fn FindFirstUpperOrNonAscii(s: Tagged_String_, length: u32) -> u32 {
    for index in 0..length {
        let ch = String_::Get(s.op_arrow(), index);
        if IsAsciiUpper_u16(ch) || (ch as i32 & !0x7F) != 0 {
            return index;
        }
    }
    length
}

pub unsafe fn GetUCharBufferFromFlat(
    flat: *const String__FlatContent,
    dest: *mut __Cr_unique_ptr_u16_array_96984,
    length: u32,
) -> *const u16 {
    if String__FlatContent::IsOneByte(flat) {
        if !(*dest).to_bool() {
            __Cr_unique_ptr_u16_array_96984::reset_u16_ptr_0(dest, NewArray_u16(length as usize));
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                (*dest).get(),
                String__FlatContent::ToOneByteVector(flat).begin(),
                length as usize,
            );
        }
        (*dest).get()
    } else {
        String__FlatContent::ToUC16Vector(flat).begin()
    }
}

pub unsafe fn New_JSCollator(
    isolate: *mut Isolate,
    constructor: DirectHandle_JSFunction,
    locales: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSCollator {
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(
        isolate,
        constructor,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor),
    )
    .To_Map_DirectHandle_Map_ptr(&raw mut map)
    {
        return MaybeDirectHandle_JSCollator::new(kNullMaybe);
    }
    MaybeDirectHandle_JSCollator::new_JSCollator(JSCollator::New(isolate, map, locales, options, method_name))
}

pub unsafe fn New_JSNumberFormat(
    isolate: *mut Isolate,
    constructor: DirectHandle_JSFunction,
    locales: DirectHandle_Object,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSNumberFormat {
    let mut map = DirectHandle_Map::new();
    if !JSFunction::GetDerivedMap(
        isolate,
        constructor,
        DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor),
    )
    .To_Map_DirectHandle_Map_ptr(&raw mut map)
    {
        return MaybeDirectHandle_JSNumberFormat::new_NullMaybeType(kNullMaybe);
    }
    JSNumberFormat::New(isolate, map, locales, options, method_name)
}

impl IcuBreakIteratorWithText {
    pub unsafe fn ctor(this: *mut Self, mut iterator: unique_ptr_BreakIterator) {
        let _iterator = rt::guard(&raw mut iterator);
        (*this).text_ = unique_ptr_UnicodeString::new_default_delete_UnicodeString_0();
        (*this).iterator_ = unique_ptr_BreakIterator::new(&raw mut iterator);
    }

    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        mut iterator: unique_ptr_BreakIterator,
        string: DirectHandle_String_,
    ) {
        let _iterator = rt::guard(&raw mut iterator);
        (*this).text_ = unique_ptr_UnicodeString::new_default_delete_UnicodeString_0();
        (*this).iterator_ = unique_ptr_BreakIterator::new(&raw mut iterator);
        Self::SetText(this, isolate, string);
    }

    pub unsafe fn ctor_IcuBreakIteratorWithText_ref(this: *mut Self, p1: *mut Self) {
        (*this).text_ = unique_ptr_UnicodeString::new(&raw mut (*p1).text_);
        (*this).iterator_ = unique_ptr_BreakIterator::new(&raw mut (*p1).iterator_);
    }

    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_UnicodeString::op_assign(&raw mut (*this).text_, &raw mut (*p1).text_);
        unique_ptr_BreakIterator::op_assign(&raw mut (*this).iterator_, &raw mut (*p1).iterator_);
        this
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_BreakIterator::dtor(&raw mut (*this).iterator_);
        unique_ptr_UnicodeString::dtor(&raw mut (*this).text_);
    }

    pub unsafe fn SetText(this: *mut Self, isolate: *mut Isolate, mut string: DirectHandle_String_) {
        string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        {
            rt::large_temp!(t_1, UnicodeString);
            Intl::ToICUUnicodeString(t_1.p(), isolate, string, 0);
            unique_ptr_UnicodeString::reset(&raw mut (*this).text_, icu_78_clone_const_6f61d(t_1.live()));
        }
        if op_eq_UnicodeString_07b0((*this).text_, std::ptr::null_mut::<rt::c_void>()) {
            V8::FatalProcessOutOfMemory(isolate, c"IcuBreakIteratorWithText::SetText".as_ptr(), V8_kNoOOMDetails.p());
        }
        let this_2 = (*this).iterator_.op_arrow();
        ((**(this_2 as *const *const BreakIterator_vtable)).setText)(
            this_2,
            (*this).text_.op_deref_UnicodeString_ptr_0(),
        );
    }
}

impl Intl {
    pub unsafe fn ToLatin1LowerTable() -> *const u8 { &raw const (*kToLower.p())[0] }

    pub unsafe fn ToICUUnicodeString(
        ret: *mut UnicodeString,
        isolate: *mut Isolate,
        string: DirectHandle_String_,
        offset: u32,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let mut sap = __Cr_unique_ptr_u16_array_96984::new_default_delete_u16_array_0();
        let _sap = rt::guard(&raw mut sap);
        // Short one-byte strings can be expanded on the stack to avoid allocating a
        // temporary buffer.
        let kShortStringSize: u32 = 80;
        rt::large!(short_string_buffer, [u16; 80]);
        let mut uchar_buffer: *const u16 = std::ptr::null::<u16>();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        // We read the length from the heap, so it may be untrusted (in the sandbox
        // attacker model) and we therefore need to use an unsigned int here when
        // comparing it against the kShortStringSize.
        let length = String_::length(string.op_arrow().op_arrow().op_arrow());
        if String__FlatContent::IsOneByte(&raw const flat) && length <= kShortStringSize {
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_aef68(
                short_string_buffer as *mut u16,
                String__FlatContent::ToOneByteVector(&raw const flat).begin(),
                length as usize,
            );
            uchar_buffer = short_string_buffer as *const u16;
        } else {
            uchar_buffer = GetUCharBufferFromFlat(&raw const flat, &raw mut sap, length);
        }
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_u32_u32(offset, length);
        rt::check!(_cmp, V8_Fatal, c"offset <= length");
        ctor_u16_ptr(ret, uchar_buffer.offset(offset as isize), to_icu_length(length.wrapping_sub(offset)));
    }
}

pub unsafe fn ToICUStringPiece(isolate: *mut Isolate, string: DirectHandle_String_, offset: u32) -> StringPiece {
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if !String__FlatContent::IsOneByte(&raw const flat) {
        return StringPiece::new();
    }
    let length = String_::length(string.op_arrow().op_arrow().op_arrow());
    let char_buffer = String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8;
    if !String_::IsAscii(char_buffer, length) {
        return StringPiece::new();
    }
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLEImpl_u32_u32(offset, length);
    rt::check!(_cmp, V8_Fatal, c"offset <= length");
    StringPiece::new_i8_ptr(char_buffer.offset(offset as isize), to_icu_length(length.wrapping_sub(offset)))
}

pub unsafe fn LocaleConvertCase(
    isolate: *mut Isolate,
    s: DirectHandle_String_,
    is_to_upper: bool,
    lang: *const i8,
) -> MaybeHandle_String_ {
    let case_converter: Option<unsafe fn(*mut u16, i32, *const u16, i32, *const i8, *mut UErrorCode) -> i32> =
        if is_to_upper { Some(u_strToUpper_78_plain) } else { Some(u_strToLower_78_plain) };
    let src_length = String_::length(s.op_arrow().op_arrow().op_arrow());
    let mut dest_length = src_length;
    let mut status: UErrorCode = 0;
    let mut result = Handle_SeqTwoByteString::new();
    let mut sap = __Cr_unique_ptr_u16_array_96984::new_default_delete_u16_array_0();
    let _sap = rt::guard(&raw mut sap);
    if dest_length == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // This is not a real loop. It'll be executed only once (no overflow) or
    // twice (overflow).
    for _ in 0..2i32 {
        if !FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            dest_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .To_SeqTwoByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut flat, s.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let src = GetUCharBufferFromFlat(&raw const flat, &raw mut sap, src_length);
        status = U_ZERO_ERROR;
        dest_length = from_icu_length(rt::known(case_converter)(
            SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            to_icu_length(dest_length),
            src,
            to_icu_length(src_length),
            lang,
            &raw mut status,
        ));
        if status != U_BUFFER_OVERFLOW_ERROR {
            break;
        }
    }
    if status == U_STRING_NOT_TERMINATED_WARNING {
        return MaybeHandle_String_::new_SeqTwoByteString(result);
    }
    MaybeHandle_String_::new_String_(SeqString::Truncate(
        isolate,
        Handle_SeqString::new_SeqTwoByteString(result),
        dest_length,
    ))
}

impl Intl {
    // A stripped-down version of ConvertToLower that can only handle flat one-byte
    // strings and does not allocate. Note that {src} could still be, e.g., a
    // one-byte sliced string with a two-byte parent string.
    // Called from TF builtins.
    pub unsafe fn ConvertOneByteToLower(src: Tagged_String_, dst: Tagged_String_) -> Tagged_String_ {
        let no_gc = DisallowGarbageCollection::new();
        let length = String_::length(src.op_arrow());
        let mut src_flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut src_flat, src.op_arrow(), &raw const no_gc);
        let dst_data = SeqOneByteString::GetChars(
            Cast_SeqOneByteString_String__Tagged(dst, SourceLocation::CurrentIfDebug()).op_arrow(),
            no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const src_flat) {
            let src_data: *const u8 = String__FlatContent::ToOneByteVector(&raw const src_flat).begin();
            let ascii_prefix_length = FastAsciiConvert_ToLowercase(dst_data as *mut i8, src_data as *const i8, length);
            if ascii_prefix_length == length {
                return dst;
            }
            // If not ASCII, we keep the result up to index_to_first_unprocessed and
            // process the rest.
            for index in ascii_prefix_length..length {
                *dst_data.offset(index as isize) = ToLatin1Lower(*src_data.offset(index as isize));
            }
        } else {
            let index_to_first_unprocessed = FindFirstUpperOrNonAscii(src, length);
            if index_to_first_unprocessed == length {
                return src;
            }
            let src_data: *const u16 = String__FlatContent::ToUC16Vector(&raw const src_flat).begin();
            CopyChars_u16_u8(dst_data, src_data, index_to_first_unprocessed as usize);
            for index in index_to_first_unprocessed..length {
                // Truncating cast of two-byte src character to one-byte value. For valid
                // cases (where a one-byte sliced string points to a two-byte parent) this
                // will not lose any information, but we need to truncate anyway to
                // avoid undefined behavior if the parent string is corrupted.
                *dst_data.offset(index as isize) = ToLatin1Lower(AsOneByte(*src_data.offset(index as isize)));
            }
        }
        dst
    }

    pub unsafe fn ConvertToLower(isolate: *mut Isolate, s: DirectHandle_String_) -> MaybeHandle_String_ {
        if !String_::IsOneByteRepresentation(s.op_arrow().op_arrow().op_arrow()) {
            // Use a slower implementation for strings with characters beyond U+00FF.
            return LocaleConvertCase(isolate, s, false, rt::EMPTY.as_ptr());
        }
        let length = String_::length(s.op_arrow().op_arrow().op_arrow());
        let is_short: bool = length < size_of::<usize>() as u32;
        if is_short {
            let is_lower_ascii: bool = FindFirstUpperOrNonAscii(s.op_deref(), length) == length;
            if is_lower_ascii {
                return MaybeHandle_String_::new_String_(indirect_handle_String__Isolate_ptr(s, isolate));
            }
        }
        let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(
            FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        MaybeHandle_String_::new_String_(handle_String_(
            Self::ConvertOneByteToLower(s.op_deref(), Tagged_String_::new_SeqOneByteString(result.op_deref())),
            isolate,
        ))
    }

    pub unsafe fn ConvertToUpper(isolate: *mut Isolate, s: DirectHandle_String_) -> MaybeDirectHandle_String_ {
        let length = String_::length(s.op_arrow().op_arrow().op_arrow());
        if String_::IsOneByteRepresentation(s.op_arrow().op_arrow().op_arrow()) && length > 0 {
            let mut prefix: u32 = 0;
            {
                let no_gc = DisallowGarbageCollection::new();
                let mut flat = rt::room!(String__FlatContent);
                String_::GetFlatContent(&raw mut flat, s.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
                if String__FlatContent::IsOneByte(&raw const flat) {
                    prefix = FastAsciiCasePrefixLength_ToUppercase(
                        String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8,
                        length,
                    );
                    if prefix == length {
                        return MaybeDirectHandle_String_::new_String_(indirect_handle_String__Isolate_ptr(s, isolate));
                    }
                }
            }
            let mut result: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let mut sharp_s_count: u32 = 0;
            let mut is_result_single_byte = false;
            {
                let no_gc = DisallowGarbageCollection::new();
                let mut flat = rt::room!(String__FlatContent);
                String_::GetFlatContent(&raw mut flat, s.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
                let dest = SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc);
                if String__FlatContent::IsOneByte(&raw const flat) {
                    let src = String__FlatContent::ToOneByteVector(&raw const flat);
                    rt::memcpy(
                        SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc) as *mut rt::c_void,
                        src.begin() as *const rt::c_void,
                        prefix as usize,
                    );
                    let ascii_prefix_length: u32 = FastAsciiConvert_ToUppercase(
                        (SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc) as *mut i8)
                            .offset(prefix as isize),
                        (src.begin() as *const i8).offset(prefix as isize),
                        length.wrapping_sub(prefix),
                    )
                    .wrapping_add(prefix);
                    if ascii_prefix_length == length {
                        return MaybeDirectHandle_String_::new_SeqOneByteString(result);
                    }
                    // If not ASCII, we keep the result up to index_to_first_unprocessed and
                    // process the rest.
                    is_result_single_byte = ToUpperOneByte_u8(
                        src.SubVector(ascii_prefix_length as usize, length as usize),
                        dest.offset(ascii_prefix_length as isize),
                        &raw mut sharp_s_count,
                    );
                } else {
                    let src = String__FlatContent::ToUC16Vector(&raw const flat);
                    if ToUpperFastASCII(src, DirectHandle_SeqOneByteString::new_SeqOneByteString(result)) {
                        return MaybeDirectHandle_String_::new_SeqOneByteString(result);
                    }
                    is_result_single_byte = ToUpperOneByte_u16(src, dest, &raw mut sharp_s_count);
                }
            }
            // Go to the full Unicode path if there are characters whose uppercase
            // is beyond the Latin-1 range (cannot be represented in OneByteString).
            if !is_result_single_byte {
                return MaybeDirectHandle_String_::new_String__MaybeHandle_String_(LocaleConvertCase(
                    isolate,
                    s,
                    true,
                    rt::EMPTY.as_ptr(),
                ));
            }
            if sharp_s_count == 0 {
                return MaybeDirectHandle_String_::new_SeqOneByteString(result);
            }
            if !FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length.wrapping_add(sharp_s_count),
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .To_SeqOneByteString(&raw mut result)
            {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = DisallowGarbageCollection::new();
            let mut flat = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut flat, s.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
            if String__FlatContent::IsOneByte(&raw const flat) {
                ToUpperWithSharpS_u8(
                    String__FlatContent::ToOneByteVector(&raw const flat),
                    DirectHandle_SeqOneByteString::new_SeqOneByteString(result),
                );
            } else {
                ToUpperWithSharpS_u16(
                    String__FlatContent::ToUC16Vector(&raw const flat),
                    DirectHandle_SeqOneByteString::new_SeqOneByteString(result),
                );
            }
            return MaybeDirectHandle_String_::new_SeqOneByteString(result);
        }
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(LocaleConvertCase(
            isolate,
            s,
            true,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn GetNumberingSystem(ret: *mut string, icu_locale: *const Locale) {
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut numbering_system = unique_ptr_NumberingSystem::new_default_delete_NumberingSystem_0(
            icu_78_createInstance_Locale_ref_UErrorCode_ref_aa568(icu_locale, &raw mut status),
        );
        let _numbering_system = rt::guard(&raw mut numbering_system);
        if U_SUCCESS(status) != 0 && isAlgorithmic(numbering_system.op_arrow()) == 0 {
            string::ctor_0(ret, icu_78_getName_const_da6f2(numbering_system.op_arrow()), rt::zeroed!(allocator_i8));
            return;
        }
        string::ctor_0(ret, c"latn".as_ptr(), rt::zeroed!(allocator_i8));
    }
}

pub unsafe fn CreateICULocale(ret: *mut Maybe_Locale, bcp47_locale: *const string) {
    // Convert BCP47 into ICU locale format.
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(icu_locale, Locale);
    forLanguageTag(icu_locale, StringPiece::new_string_ref(bcp47_locale), &raw mut status);
    let _icu_locale = rt::guard(icu_locale);
    if U_FAILURE(status) != 0 || Locale::isBogus(icu_locale) != 0 {
        Nothing_Locale(ret);
        return;
    }
    Just_Locale(ret, icu_locale);
}

impl Intl {
    pub unsafe fn ToString(isolate: *mut Isolate, string: *const UnicodeString) -> MaybeHandle_String_ {
        Factory::NewStringFromTwoByte(
            Isolate::factory(isolate),
            Vector_const_u16::new_u16_ptr(
                UnicodeString::getBuffer(string),
                from_icu_length(UnicodeString::length(string)) as usize,
            ),
            allocation_type::kYoung,
        )
    }

    pub unsafe fn ToString_i32(
        isolate: *mut Isolate,
        string: *const UnicodeString,
        begin: i32,
        end: i32,
    ) -> MaybeDirectHandle_String_ {
        rt::large_temp!(t_1, UnicodeString);
        UnicodeString::tempSubStringBetween(t_1.p(), string, begin, end);
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Self::ToString(isolate, t_1.live()))
    }
}

pub unsafe fn InnerAddElement(
    isolate: *mut Isolate,
    array: DirectHandle_JSArray,
    index: u32,
    field_type_string: DirectHandle_String_,
    value: DirectHandle_String_,
) -> Handle_JSObject {
    // let element = $array[$index] = {
    //   type: $field_type_string,
    //   value: $value
    // }
    // return element;
    let factory = Isolate::factory(isolate);
    let element = Factory::NewJSObject(
        factory,
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSObject(element),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::type_string(
            factory as *mut FactoryBase_Factory,
        )),
        DirectHandle_Object::new_String__DirectHandle_String_(field_type_string),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle_JSObject::new_JSObject(element),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::value_string(
            factory as *mut FactoryBase_Factory,
        )),
        DirectHandle_Object::new_String__DirectHandle_String_(value),
        NONE,
    );
    // TODO(victorgomes): Temporarily forcing a fatal error here in case of
    // overflow, until Intl::AddElement can handle exceptions.
    if JSObject::AddDataElement(
        isolate,
        DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
        index,
        DirectHandle_Object::new_JSObject(element),
        NONE,
    )
    .IsNothing()
    {
        rt::fatal!(V8_Fatal, c"Fatal JavaScript invalid size error when adding element");
    }
    element
}

impl Intl {
    pub unsafe fn AddElement(
        isolate: *mut Isolate,
        array: DirectHandle_JSArray,
        index: u32,
        field_type_string: DirectHandle_String_,
        value: DirectHandle_String_,
    ) {
        // Same as $array[$index] = {type: $field_type_string, value: $value};
        InnerAddElement(isolate, array, index, field_type_string, value);
    }

    pub unsafe fn AddElement_DirectHandle_String_(
        isolate: *mut Isolate,
        array: DirectHandle_JSArray,
        index: u32,
        field_type_string: DirectHandle_String_,
        value: DirectHandle_String_,
        additional_property_name: DirectHandle_String_,
        additional_property_value: DirectHandle_String_,
    ) {
        // Same as $array[$index] = {
        //   type: $field_type_string, value: $value,
        //   $additional_property_name: $additional_property_value
        // }
        let element =
            DirectHandle_JSObject::new_JSObject(InnerAddElement(isolate, array, index, field_type_string, value));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            element,
            DirectHandle_Name::new_String__DirectHandle_String_(additional_property_name),
            DirectHandle_Object::new_String__DirectHandle_String_(additional_property_value),
            NONE,
        );
    }
}

// Build the shortened locale; eg, convert xx_Yyyy_ZZ  to xx_ZZ.
//
// If locale has a script tag then return true and the locale without the
// script else return false and an empty string.
pub unsafe fn RemoveLocaleScriptTag(icu_locale: *const string, locale_less_script: *mut string) -> bool {
    rt::large!(new_locale, Locale);
    createCanonical(new_locale, string::c_str(icu_locale));
    let _new_locale = rt::guard(new_locale);
    let icu_script = getScript(new_locale);
    if icu_script.is_null() || rt::strlen(icu_script) == 0 {
        {
            rt::temp!(t_1, string);
            string::ctor(t_1.p());
            string::__Cr_op_assign_string_ref_7549b(locale_less_script, t_1.live())
        };
        return false;
    }
    let icu_language = getLanguage(new_locale);
    let icu_country = getCountry(new_locale);
    rt::large!(short_locale, Locale);
    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
        short_locale,
        icu_language,
        icu_country,
        std::ptr::null::<i8>(),
        std::ptr::null::<i8>(),
    );
    let _short_locale = rt::guard(short_locale);
    string::op_assign_i8_ptr(locale_less_script, icu_78_getName_const_1aa0f(short_locale));
    true
}

pub unsafe fn ValidateResource(locale: *mut Locale, path: *const i8, key: *const i8) -> bool {
    let mut result: bool = false;
    let mut status: UErrorCode = U_ZERO_ERROR;
    let bundle = ures_open_78(path, icu_78_getName_const_1aa0f(locale), &raw mut status);
    if !bundle.is_null() && status == U_ZERO_ERROR {
        if key.is_null() {
            result = true;
        } else {
            let key_bundle = ures_getByKey_78(bundle, key, std::ptr::null_mut::<UResourceBundle>(), &raw mut status);
            result = !key_bundle.is_null() && status == U_ZERO_ERROR;
            ures_close_78(key_bundle);
        }
    }
    ures_close_78(bundle);
    if !result {
        if *getCountry(locale).add(0) != 0 && *getScript(locale).add(0) != 0 {
            // Fallback to try without country.
            let mut without_country = rt::room!(string);
            string::ctor_0(&raw mut without_country, getLanguage(locale), rt::zeroed!(allocator_i8));
            let _without_country = rt::guard(&raw mut without_country);
            string::__Cr_op_assign_string_ref_d0e05(
                &raw mut without_country,
                string::append(string::append(&raw mut without_country, c"-".as_ptr()), getScript(locale)),
            );
            return {
                rt::large_temp!(t_1, Locale);
                ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                    t_1.p(),
                    string::c_str(&raw const without_country),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                ValidateResource(t_1.live(), path, key)
            };
        } else if *getCountry(locale).add(0) != 0 || *getScript(locale).add(0) != 0 {
            // Fallback to try with only language.
            let mut language = rt::room!(string);
            string::ctor_0(&raw mut language, getLanguage(locale), rt::zeroed!(allocator_i8));
            let _language = rt::guard(&raw mut language);
            return {
                rt::large_temp!(t_2, Locale);
                ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                    t_2.p(),
                    string::c_str(&raw const language),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                ValidateResource(t_2.live(), path, key)
            };
        }
    }
    result
}

impl Intl {
    pub unsafe fn BuildLocaleSet(
        ret: *mut set_string,
        icu_available_locales: *const vector_string,
        path: *const i8,
        validate_key: *const i8,
    ) {
        set_string::__Cr_ctor_82420(ret);
        let _locales = rt::guard(ret);
        for locale in rt::each(
            vector_string::__Cr_begin_const_912fb(icu_available_locales).__i_,
            vector_string::__Cr_end_const_a4519(icu_available_locales).__i_,
        ) {
            if !path.is_null() || !validate_key.is_null() {
                if {
                    rt::large_temp!(t_1, Locale);
                    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                        t_1.p(),
                        string::c_str(locale),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                    !ValidateResource(t_1.live(), path, validate_key)
                } {
                    // FIXME(chromium:1215606) Find a better fix for nb->no fallback
                    if !op_eq_i8_char_traits_i8_allocator_i8(locale, c"nb".as_ptr()) {
                        continue;
                    }
                    // Try no for nb
                    if {
                        rt::large_temp!(t_2, Locale);
                        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                            t_2.p(),
                            c"no".as_ptr(),
                            std::ptr::null::<i8>(),
                            std::ptr::null::<i8>(),
                            std::ptr::null::<i8>(),
                        );
                        !ValidateResource(t_2.live(), path, validate_key)
                    } {
                        continue;
                    }
                }
            }
            set_string::__Cr_insert_string_ref_b454c(ret, locale);
            let mut shortened_locale = rt::room!(string);
            string::ctor(&raw mut shortened_locale);
            let _shortened_locale = rt::guard(&raw mut shortened_locale);
            if RemoveLocaleScriptTag(locale, &raw mut shortened_locale) {
                replace___wrap_iter_i8_ptr_i8(
                    string::begin(&raw mut shortened_locale),
                    string::end(&raw mut shortened_locale),
                    &(b'_' as i8),
                    &(b'-' as i8),
                );
                set_string::__Cr_insert_string_ref_b454c(ret, &raw const shortened_locale);
            }
        }
        _locales.forget();
    }

    pub unsafe fn ToLanguageTag(ret: *mut Maybe_string, locale: *const Locale) {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut res = rt::room!(string);
        Locale::toLanguageTag_string(&raw mut res, locale, &raw mut status);
        let _res = rt::guard(&raw mut res);
        if U_FAILURE(status) != 0 {
            Nothing_string(ret);
            return;
        }
        Just_string(ret, &raw const res);
    }

    // See https://tc39.es/ecma402/#legacy-constructor.
    pub unsafe fn LegacyUnwrapReceiver(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        constructor: DirectHandle_JSFunction,
        has_initialized_slot: bool,
    ) -> MaybeDirectHandle_Object {
        let mut obj_ordinary_has_instance = DirectHandle_Object::new();
        if !Object::OrdinaryHasInstance(
            isolate,
            DirectHandle_JSAny::new_JSFunction_DirectHandle_JSFunction(constructor),
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut obj_ordinary_has_instance)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let ordinary_has_instance = Object::BooleanValue_Isolate(obj_ordinary_has_instance.op_deref(), isolate);
        // 2. If receiver does not have an [[Initialized...]] internal slot
        //    and ? OrdinaryHasInstance(constructor, receiver) is true, then
        if !has_initialized_slot && ordinary_has_instance {
            // 2. a. Let new_receiver be ? Get(receiver, %Intl%.[[FallbackSymbol]]).
            let mut new_receiver = DirectHandle_Object::new();
            if !JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                receiver,
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::intl_fallback_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            )
            .To_Object_DirectHandle_Object_ptr(&raw mut new_receiver)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(new_receiver);
        }
        MaybeDirectHandle_Object::new_JSReceiver(receiver)
    }
}

pub unsafe fn IsTwoLetterLanguage(locale: string_view) -> bool {
    // Two letters, both in range 'a'-'z'...
    locale.length() == 2
        && IsAsciiLower_i8(*locale.__Cr_op_index_usize_const_fff00(0))
        && IsAsciiLower_i8(*locale.__Cr_op_index_usize_const_fff00(1))
}

pub unsafe fn IsDeprecatedOrLegacyLanguage(locale: string_view) -> bool {
    //  Check if locale is one of the deprecated language tags:
    op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"in".as_ptr(), __size_: 2 })
        || op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"iw".as_ptr(), __size_: 2 })
        || op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"ji".as_ptr(), __size_: 2 })
        || op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"jw".as_ptr(), __size_: 2 })
        || op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"mo".as_ptr(), __size_: 2 })
        || op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"sh".as_ptr(), __size_: 2 })
        || op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"tl".as_ptr(), __size_: 2 })
        || op_eq_i8_char_traits_i8_1(locale, string_view { __data_: c"no".as_ptr(), __size_: 2 })
}

pub unsafe fn IsStructurallyValidLanguageTag(tag: string_view) -> bool { JSLocale::StartsWithUnicodeLanguageId(tag) }

pub unsafe fn CanonicalizeLanguageTag(ret: *mut Maybe_string, isolate: *mut Isolate, locale_in: DirectHandle_Object) {
    let mut locale_str = DirectHandle_String_::new();
    if IsString(locale_in.op_deref()) {
        locale_str = Cast_String__Object_DirectHandle(locale_in, SourceLocation::CurrentIfDebug());
    } else if IsJSReceiver(locale_in.op_deref()) {
        if !Object::ToString_Object_DirectHandle(isolate, locale_in).To_String_(&raw mut locale_str) {
            Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
            return;
        }
    } else {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kLanguageID).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
        return;
    }
    let mut locale = rt::room!(string);
    String_::ToStdString(&raw mut locale, locale_str.op_arrow().op_arrow().op_arrow());
    let _locale = rt::guard(&raw mut locale);
    Intl::ValidateAndCanonicalizeUnicodeLocaleId(ret, isolate, string::to_string_view(&raw const locale));
}

impl Intl {
    // static
    pub unsafe fn ValidateAndCanonicalizeUnicodeLocaleId(
        ret: *mut Maybe_string,
        isolate: *mut Isolate,
        locale_in: string_view,
    ) {
        if !IsStructurallyValidLanguageTag(locale_in) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(Isolate::factory(isolate), locale_in, allocation_type::kYoung)
                            .ToHandleChecked(),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
            return;
        }
        let mut locale = rt::room!(string);
        string::ctor_string_view_0(&raw mut locale, locale_in, rt::zeroed!(allocator_i8));
        let _locale = rt::guard(&raw mut locale);
        // Optimize for the most common case: a 2-letter language code in the
        // canonical form/lowercase that is not one of the deprecated codes
        // (in, iw, ji, jw). Don't check for ~70 of 3-letter deprecated language
        // codes. Instead, let them be handled by ICU in the slow path. However,
        // fast-track 'fil' (3-letter canonical code).
        if (IsTwoLetterLanguage(string::to_string_view(&raw const locale))
            && !IsDeprecatedOrLegacyLanguage(string::to_string_view(&raw const locale)))
            || op_eq_i8_char_traits_i8_allocator_i8(&raw const locale, c"fil".as_ptr())
        {
            Just_string(ret, &raw const locale);
            return;
        }
        // Because per BCP 47 2.1.1 language tags are case-insensitive, lowercase
        // the input before any more check.
        transform_9533(
            string::begin(&raw mut locale),
            string::end(&raw mut locale),
            string::begin(&raw mut locale),
            Some(ToAsciiLower),
        );
        // // ECMA 402 6.2.3
        // TODO(jshin): uloc_{for,to}LanguageTag can fail even for a structurally
        // valid language tag if it's too long (much longer than 100 chars). Even if
        // we allocate a longer buffer, ICU will still fail if it's too long. Either
        // propose to Ecma 402 to put a limit on the locale length or change ICU to
        // handle long locale names better. See
        // https://unicode-org.atlassian.net/browse/ICU-13417
        let mut error: UErrorCode = U_ZERO_ERROR;
        // uloc_forLanguageTag checks the structural validity. If the input BCP47
        // language tag is parsed all the way to the end, it indicates that the input
        // is structurally valid. Due to a couple of bugs, we can't use it
        // without Chromium patches or ICU 62 or earlier.
        rt::large!(icu_locale, Locale);
        forLanguageTag(icu_locale, StringPiece::new_string_ref(&raw const locale), &raw mut error);
        let _icu_locale = rt::guard(icu_locale);
        if U_FAILURE(error) != 0 || Locale::isBogus(icu_locale) != 0 {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(
                            Isolate::factory(isolate),
                            string::to_string_view(&raw const locale),
                            allocation_type::kYoung,
                        )
                        .ToHandleChecked(),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
            return;
        }
        // Use LocaleBuilder to validate locale.
        {
            rt::large_temp!(t_2, LocaleBuilder);
            rt::large_temp!(t_1, Locale);
            build(
                t_1.p(),
                setLocale(
                    {
                        icu_78_ctor_00728(t_2.p());
                        t_2.live()
                    },
                    icu_locale,
                ),
                &raw mut error,
            );
            icu_78_op_assign_Locale_ref_b9a73(icu_locale, t_1.live())
        };
        canonicalize(icu_locale, &raw mut error);
        if U_FAILURE(error) != 0 || Locale::isBogus(icu_locale) != 0 {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(
                            Isolate::factory(isolate),
                            string::to_string_view(&raw const locale),
                            allocation_type::kYoung,
                        )
                        .ToHandleChecked(),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
            return;
        }
        let mut maybe_to_language_tag = rt::room!(Maybe_string);
        Self::ToLanguageTag(&raw mut maybe_to_language_tag, icu_locale);
        let _maybe_to_language_tag = rt::guard(&raw mut maybe_to_language_tag);
        if Maybe_string::IsNothing(&raw const maybe_to_language_tag) {
            let isolate___4 = isolate;
            Isolate::Throw(
                isolate___4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate___4),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(
                            Isolate::factory(isolate),
                            string::to_string_view(&raw const locale),
                            allocation_type::kYoung,
                        )
                        .ToHandleChecked(),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe_string::ctor_NullMaybeType(ret, kNullMaybe);
            return;
        }
        Maybe_string::ctor_Maybe_string_ref(ret, &raw mut maybe_to_language_tag);
    }

    pub unsafe fn CanonicalizeLocaleList(
        ret: *mut Maybe_vector_string,
        isolate: *mut Isolate,
        locales: DirectHandle_Object,
        only_return_one_result: bool,
    ) {
        // 1. If locales is undefined, then
        if IsUndefined(locales.op_deref()) {
            // 1a. Return a new empty List.
            Just_vector_string_148(ret, &mut rt::scoped(vector_string::__Cr_new_5aa64()).0);
            return;
        }
        // 2. Let seen be a new empty List.
        let mut seen = vector_string::__Cr_new_5aa64();
        let _seen = rt::guard(&raw mut seen);
        // 3. If Type(locales) is String or locales has an [[InitializedLocale]]
        // internal slot,  then
        if IsJSLocale(locales.op_deref()) {
            // Since this value came from JSLocale, which is already went though the
            // CanonializeLanguageTag process once, therefore there are no need to
            // call CanonializeLanguageTag again.
            {
                rt::temp!(t_1, string);
                JSLocale::ToString(
                    t_1.p(),
                    Cast_JSLocale_Object_DirectHandle(locales, SourceLocation::CurrentIfDebug()),
                );
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut seen, t_1.live());
            }
            Just_vector_string(ret, &raw const seen);
            return;
        }
        if IsString(locales.op_deref()) {
            // 3a. Let O be CreateArrayFromList(« locales »).
            // Instead of creating a one-element array and then iterating over it,
            // we inline the body of the iteration:
            let mut canonicalized_tag = rt::room!(string);
            string::ctor(&raw mut canonicalized_tag);
            let _canonicalized_tag = rt::guard(&raw mut canonicalized_tag);
            if {
                rt::temp!(t_2, Maybe_string);
                CanonicalizeLanguageTag(t_2.p(), isolate, locales);
                !Maybe_string::To(t_2.live(), &raw mut canonicalized_tag)
            } {
                Nothing_vector_string(ret);
                return;
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut seen, &raw const canonicalized_tag);
            Just_vector_string(ret, &raw const seen);
            return;
        }
        // 4. Else,
        // 4a. Let O be ? ToObject(locales).
        let mut o = DirectHandle_JSReceiver::new();
        if !Object::ToObject_Object_DirectHandle(isolate, locales, std::ptr::null::<i8>()).To_JSReceiver(&raw mut o) {
            *ret = Maybe_vector_string::new_NullMaybeType(kNullMaybe);
            return;
        }
        // 5. Let len be ? ToLength(? Get(O, "length")).
        let mut length_obj = DirectHandle_Object::new();
        if !Object::GetLengthFromArrayLike(isolate, o).To_Object(&raw mut length_obj) {
            *ret = Maybe_vector_string::new_NullMaybeType(kNullMaybe);
            return;
        }
        // TODO(jkummerow): Spec violation: strictly speaking, we have to iterate
        // up to 2^53-1 if {length_obj} says so. Since cases above 2^32 probably
        // don't happen in practice (and would be very slow if they do), we'll keep
        // the code simple for now by using a saturating to-uint32 conversion.
        let raw_length = Object::NumberValue_Tagged_Object(length_obj.op_deref());
        let len: u32 = if raw_length >= kMaxUInt32 as f64 { kMaxUInt32 } else { rt::f64_to_u32(raw_length) };
        // 6. Let k be 0.
        // 7. Repeat, while k < len
        for k in 0..len {
            // 7a. Let Pk be ToString(k).
            // 7b. Let kPresent be ? HasProperty(O, Pk).
            let mut it = rt::room!(LookupIterator);
            LookupIterator::ctor(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(o),
                k as usize,
                LookupIterator::DEFAULT,
            );
            let maybe_found = JSReceiver::HasProperty(&raw mut it);
            if maybe_found.IsEmpty() {
                Nothing_vector_string(ret);
                return;
            }
            // 7c. If kPresent is true, then
            if !Maybe_bool::FromJust_const(&raw const maybe_found) {
                continue;
            }
            // 7c i. Let kValue be ? Get(O, Pk).
            let mut k_value = DirectHandle_Object::new();
            if !Object::GetProperty(&raw mut it, false).To_Object_DirectHandle_Object_ptr(&raw mut k_value) {
                *ret = Maybe_vector_string::new_NullMaybeType(kNullMaybe);
                return;
            }
            // 7c ii. If Type(kValue) is not String or Object, throw a TypeError
            // exception.
            // 7c iii. If Type(kValue) is Object and kValue has an [[InitializedLocale]]
            // internal slot, then
            let mut canonicalized_tag = rt::room!(string);
            string::ctor(&raw mut canonicalized_tag);
            let _canonicalized_tag_2 = rt::guard(&raw mut canonicalized_tag);
            if IsJSLocale(k_value.op_deref()) {
                // 7c iii. 1. Let tag be kValue.[[Locale]].
                {
                    rt::temp!(t_3, string);
                    JSLocale::ToString(
                        t_3.p(),
                        Cast_JSLocale_Object_DirectHandle(k_value, SourceLocation::CurrentIfDebug()),
                    );
                    string::__Cr_op_assign_string_ref_7549b(&raw mut canonicalized_tag, t_3.live())
                };
            } else {
                // 7c iv 1. Let tag be ? ToString(kValue).
                // 7c v. If IsStructurallyValidLanguageTag(tag) is false, throw a
                // RangeError exception.
                // 7c vi. Let canonicalizedTag be CanonicalizeLanguageTag(tag).
                if {
                    rt::temp!(t_4, Maybe_string);
                    CanonicalizeLanguageTag(t_4.p(), isolate, k_value);
                    !Maybe_string::To(t_4.live(), &raw mut canonicalized_tag)
                } {
                    Nothing_vector_string(ret);
                    return;
                }
            }
            // 7c vi. If canonicalizedTag is not an element of seen, append
            // canonicalizedTag as the last element of seen.
            if op_eq___wrap_iter_string_ptr_ref(
                find___wrap_iter_string_ptr_string(
                    vector_string::__Cr_begin_03773(&raw mut seen),
                    vector_string::__Cr_end_a9b74(&raw mut seen),
                    &raw const canonicalized_tag,
                ),
                vector_string::__Cr_end_a9b74(&raw mut seen),
            ) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut seen, &raw const canonicalized_tag);
            }
            // 7d. Increase k by 1. (See loop header.)
            // Optimization: some callers only need one result.
            if only_return_one_result {
                Just_vector_string(ret, &raw const seen);
                return;
            }
        }
        // 8. Return seen.
        Just_vector_string(ret, &raw const seen);
    }

    // https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    // https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
    pub unsafe fn LocaleRequiresSpecialCaseMapping(locale: string_view) -> bool {
        let dash: usize = locale.find(b'-' as i8, 0);
        let language: string_view = locale.__Cr_substr_usize_usize_const_620df(0, dash);
        for special_locale in rt::values_in(Intl_kCaseMappingSpecialLocales.p()) {
            if op_eq_i8_char_traits_i8_1(language, special_locale) {
                return true;
            }
        }
        false
    }

    pub unsafe fn StringLocaleConvertCase(
        isolate: *mut Isolate,
        mut s: DirectHandle_String_,
        to_upper: bool,
        locales: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        let mut requested_locales = vector_string::__Cr_new_5aa64();
        let _requested_locales = rt::guard(&raw mut requested_locales);
        if {
            rt::temp!(t_1, Maybe_vector_string);
            Self::CanonicalizeLocaleList(t_1.p(), isolate, locales, true);
            !Maybe_vector_string::To(t_1.live(), &raw mut requested_locales)
        } {
            return MaybeDirectHandle_String_::new();
        }
        let mut requested_locale =
            string::to_string_view(if vector_string::__Cr_empty_const_18faa(&raw const requested_locales) {
                Isolate::DefaultLocale(isolate)
            } else {
                vector_string::__Cr_op_index_usize_63c67(&raw mut requested_locales, 0)
            });
        let dash: usize = requested_locale.find(b'-' as i8, 0);
        if dash != usize::MAX {
            requested_locale = requested_locale.__Cr_substr_usize_usize_const_620df(0, dash);
        }
        s = String_::Flatten_String__DirectHandle(isolate, s, allocation_type::kYoung);
        // All the languages requiring special-handling have two-letter codes.
        // Note that we have to check for '!= 2' here because private-use language
        // tags (x-foo) or grandfathered irregular tags (e.g. i-enochian) would have
        // only 'x' or 'i' when they get here.
        if requested_locale.length() != 2 {
            if to_upper {
                return Self::ConvertToUpper(isolate, s);
            }
            return MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Self::ConvertToLower(isolate, s));
        }
        // TODO(jshin): Consider adding a fast path for ASCII or Latin-1. The fastpath
        // in the root locale needs to be adjusted for az, lt and tr because even case
        // mapping of ASCII range characters are different in those locales.
        // Greek (el) does not require any adjustment.
        if Self::LocaleRequiresSpecialCaseMapping(requested_locale) {
            rt::temp!(t_2, string);
            MaybeDirectHandle_String_::new_String__MaybeHandle_String_(LocaleConvertCase(
                isolate,
                s,
                to_upper,
                string::c_str({
                    string::ctor_string_view_0(t_2.p(), requested_locale, rt::zeroed!(allocator_i8));
                    t_2.live()
                }),
            ))
        } else {
            if to_upper {
                return Self::ConvertToUpper(isolate, s);
            }
            MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Self::ConvertToLower(isolate, s))
        }
    }

    // static
    pub unsafe fn CompareStringsOptionsFor_Isolate(
        isolate: *mut Isolate,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> Intl_CompareStringsOptions {
        if !IsUndefined(options.op_deref()) {
            return intl_compare_strings_options::kNone;
        }
        // Lists all of the available locales that are statically known to fulfill
        // fast path conditions. See the StringLocaleCompareFastPath test as a
        // starting point to update this list.
        //
        // Locale entries are roughly sorted s.t. common locales come first.
        //
        // The actual conditions are verified in debug builds in
        // CollatorAllowsFastComparison.
        if IsUndefined(locales.op_deref()) {
            let default_locale: *const string = Isolate::DefaultLocale(isolate);
            let default_view = string::to_string_view(default_locale);
            for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_Isolate_kFastLocales.p()) {
                if op_eq_i8_char_traits_i8_1(*fast_locale, default_view) {
                    return intl_compare_strings_options::kTryFastPath;
                }
            }
            return intl_compare_strings_options::kNone;
        }
        if !IsString(locales.op_deref()) {
            return intl_compare_strings_options::kNone;
        }
        let locales_string = Cast_String__Object_DirectHandle(locales, SourceLocation::CurrentIfDebug());
        for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_Isolate_kFastLocales.p()) {
            if String_::IsEqualTo_0_i8_Isolate_ptr(
                locales_string.op_arrow().op_arrow().op_arrow(),
                VectorOf_string_view_ref(*fast_locale),
                isolate,
            ) {
                return intl_compare_strings_options::kTryFastPath;
            }
        }
        intl_compare_strings_options::kNone
    }

    pub unsafe fn CompareStringsOptionsFor_LocalIsolate(
        isolate: *mut LocalIsolate,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> Intl_CompareStringsOptions {
        if !IsUndefined(options.op_deref()) {
            return intl_compare_strings_options::kNone;
        }
        // Lists all of the available locales that are statically known to fulfill
        // fast path conditions. See the StringLocaleCompareFastPath test as a
        // starting point to update this list.
        //
        // Locale entries are roughly sorted s.t. common locales come first.
        //
        // The actual conditions are verified in debug builds in
        // CollatorAllowsFastComparison.
        if IsUndefined(locales.op_deref()) {
            let default_locale: *const string = LocalIsolate::DefaultLocale(isolate);
            let default_view = string::to_string_view(default_locale);
            for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_LocalIsolate_kFastLocales.p()) {
                if op_eq_i8_char_traits_i8_1(*fast_locale, default_view) {
                    return intl_compare_strings_options::kTryFastPath;
                }
            }
            return intl_compare_strings_options::kNone;
        }
        if !IsString(locales.op_deref()) {
            return intl_compare_strings_options::kNone;
        }
        let locales_string = Cast_String__Object_DirectHandle(locales, SourceLocation::CurrentIfDebug());
        for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_LocalIsolate_kFastLocales.p()) {
            if String_::IsEqualTo_0_i8_LocalIsolate_ptr(
                locales_string.op_arrow().op_arrow().op_arrow(),
                VectorOf_string_view_ref(*fast_locale),
                isolate,
            ) {
                return intl_compare_strings_options::kTryFastPath;
            }
        }
        intl_compare_strings_options::kNone
    }
}

// Lists all of the available locales that are statically known to fulfill
// fast path conditions. See the StringLocaleCompareFastPath test as a
// starting point to update this list.
//
// Locale entries are roughly sorted s.t. common locales come first.
//
// The actual conditions are verified in debug builds in
// CollatorAllowsFastComparison.
pub static Intl_CompareStringsOptionsFor_Isolate_kFastLocales: rt::Const<[string_view; 22]> = rt::Const::new([
    string_view { __data_: c"en-US".as_ptr(), __size_: 5 },
    string_view { __data_: c"en".as_ptr(), __size_: 2 },
    string_view { __data_: c"fr".as_ptr(), __size_: 2 },
    string_view { __data_: c"es".as_ptr(), __size_: 2 },
    string_view { __data_: c"de".as_ptr(), __size_: 2 },
    string_view { __data_: c"pt".as_ptr(), __size_: 2 },
    string_view { __data_: c"it".as_ptr(), __size_: 2 },
    string_view { __data_: c"ca".as_ptr(), __size_: 2 },
    string_view { __data_: c"de-AT".as_ptr(), __size_: 5 },
    string_view { __data_: c"fi".as_ptr(), __size_: 2 },
    string_view { __data_: c"id".as_ptr(), __size_: 2 },
    string_view { __data_: c"id-ID".as_ptr(), __size_: 5 },
    string_view { __data_: c"ms".as_ptr(), __size_: 2 },
    string_view { __data_: c"nl".as_ptr(), __size_: 2 },
    string_view { __data_: c"pl".as_ptr(), __size_: 2 },
    string_view { __data_: c"ro".as_ptr(), __size_: 2 },
    string_view { __data_: c"sl".as_ptr(), __size_: 2 },
    string_view { __data_: c"sv".as_ptr(), __size_: 2 },
    string_view { __data_: c"sw".as_ptr(), __size_: 2 },
    string_view { __data_: c"vi".as_ptr(), __size_: 2 },
    string_view { __data_: c"en-DE".as_ptr(), __size_: 5 },
    string_view { __data_: c"en-GB".as_ptr(), __size_: 5 },
]);

pub static Intl_CompareStringsOptionsFor_LocalIsolate_kFastLocales: rt::Const<[string_view; 22]> = rt::Const::new([
    string_view { __data_: c"en-US".as_ptr(), __size_: 5 },
    string_view { __data_: c"en".as_ptr(), __size_: 2 },
    string_view { __data_: c"fr".as_ptr(), __size_: 2 },
    string_view { __data_: c"es".as_ptr(), __size_: 2 },
    string_view { __data_: c"de".as_ptr(), __size_: 2 },
    string_view { __data_: c"pt".as_ptr(), __size_: 2 },
    string_view { __data_: c"it".as_ptr(), __size_: 2 },
    string_view { __data_: c"ca".as_ptr(), __size_: 2 },
    string_view { __data_: c"de-AT".as_ptr(), __size_: 5 },
    string_view { __data_: c"fi".as_ptr(), __size_: 2 },
    string_view { __data_: c"id".as_ptr(), __size_: 2 },
    string_view { __data_: c"id-ID".as_ptr(), __size_: 5 },
    string_view { __data_: c"ms".as_ptr(), __size_: 2 },
    string_view { __data_: c"nl".as_ptr(), __size_: 2 },
    string_view { __data_: c"pl".as_ptr(), __size_: 2 },
    string_view { __data_: c"ro".as_ptr(), __size_: 2 },
    string_view { __data_: c"sl".as_ptr(), __size_: 2 },
    string_view { __data_: c"sv".as_ptr(), __size_: 2 },
    string_view { __data_: c"sw".as_ptr(), __size_: 2 },
    string_view { __data_: c"vi".as_ptr(), __size_: 2 },
    string_view { __data_: c"en-DE".as_ptr(), __size_: 5 },
    string_view { __data_: c"en-GB".as_ptr(), __size_: 5 },
]);

impl Intl {
    pub unsafe fn StringLocaleCompare(
        isolate: *mut Isolate,
        string1: DirectHandle_String_,
        string2: DirectHandle_String_,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
        method_name: *const i8,
    ) -> optional_i32 {
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache: bool =
            (IsString(locales.op_deref()) || IsUndefined(locales.op_deref())) && IsUndefined(options.op_deref());
        // We may be able to take the fast path, depending on the `locales` and
        // `options` arguments.
        let compare_strings_options = Self::CompareStringsOptionsFor_Isolate(isolate, locales, options);
        if can_cache {
            // Both locales and options are undefined, check the cache.
            let mut cached_icu_collator = static_pointer_cast_Collator_UMemory(
                &mut rt::scoped(Isolate::get_cached_icu_object(
                    isolate,
                    isolate_icu_object_cache_type::kDefaultCollator,
                    locales,
                ))
                .0,
            );
            let _cached_icu_collator = rt::guard(&raw mut cached_icu_collator);
            // We may use the cached icu::Collator for a fast path.
            if !op_eq_Collator(cached_icu_collator, std::ptr::null_mut::<rt::c_void>()) {
                return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(Self::CompareStrings(
                    isolate,
                    cached_icu_collator.op_deref(),
                    string1,
                    string2,
                    compare_strings_options,
                ));
            }
        }
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::intl_collator_function(
                    Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut collator = DirectHandle_JSCollator::new();
        let maybe_collator = New_JSCollator(isolate, constructor, locales, options, method_name);
        if !maybe_collator.ToHandle_JSCollator(&raw mut collator) {
            return optional_i32::__Cr_new_c1160();
        }
        let mut icu_collator =
            Managed_Collator::ptr(JSCollator::icu_collator(collator.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_collator = rt::guard(&raw mut icu_collator);
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                isolate_icu_object_cache_type::kDefaultCollator,
                locales,
                shared_ptr_UMemory::new_Collator_0(
                    &mut rt::scoped(Managed_Collator_Ptr::as_shared_ptr(&raw mut icu_collator)).0,
                ),
            );
        }
        optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(Self::CompareStrings(
            isolate,
            Managed_Collator_Ptr::op_deref(&raw mut icu_collator),
            string1,
            string2,
            compare_strings_options,
        ))
    }
}

// clang-format off
pub static kCollationWeightsL1: rt::Const<[u8; 256]> = rt::Const::new(rt::filled(
    [
        0u8, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 12, 16,
        28, 38, 29, 27, 15, 17, 18, 24, 32, 9, 8, 14, 25, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 11, 10, 33, 34, 35,
        13, 23, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74,
        19, 26, 20, 31, 7, 30, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70,
        71, 72, 73, 74, 21, 36, 22, 37, 0,
    ],
    0u8,
));

pub static kCollationWeightsL3: rt::Const<[u8; 256]> = rt::Const::new(rt::filled(
    [
        0u8, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1,
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2,
        2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
    ],
    0u8,
));

pub const kCollationWeightsLength: i32 = size_of::<[i8; 256]>() as i32;

// Converts the result of lhs vs. rhs comparison to UCollationResult.
#[inline]
pub unsafe fn ToUCollationResult(lhs: u32, rhs: u32) -> UCollationResult {
    if lhs == rhs {
        UCOL_EQUAL
    } else if lhs < rhs {
        UCOL_LESS
    } else {
        UCOL_GREATER
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastCompareStringsData {
    pub l1_result: UCollationResult,
    pub l3_result: UCollationResult,
    pub processed_until: u32,
    // The first relevant diff (L1 if exists, else L3).
    pub first_diff_at: u32,
    pub has_diff: bool,
}

impl FastCompareStringsData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { l1_result: UCOL_EQUAL, l3_result: UCOL_EQUAL, processed_until: 0, first_diff_at: 0, has_diff: false }
    }

    #[inline]
    pub unsafe fn FastCompareFailed(this: *const Self, processed_until_out: *mut u32) -> optional_UCollationResult {
        if (*this).has_diff {
            // Found some difference, continue there to ensure the generic algorithm
            // picks it up.
            *processed_until_out = (*this).first_diff_at;
        } else {
            // No difference found, reprocess the last processed character since it
            // may be followed by a unicode combining character (which alters it's
            // meaning).
            *processed_until_out =
                if (*this).processed_until > 0 { (*this).processed_until.wrapping_sub(1) } else { 0 };
        }
        optional_UCollationResult::new()
    }
}

#[inline]
pub unsafe fn CanFastCompare_u8(c: u8) -> bool {
    (c as i32) < kCollationWeightsLength && *(kCollationWeightsL1.p() as *const u8).offset(c as isize) != 0
}

#[inline]
pub unsafe fn CanFastCompare_u16(c: u16) -> bool {
    (c as i32) < kCollationWeightsLength && *(kCollationWeightsL1.p() as *const u8).offset(c as isize) != 0
}

pub unsafe fn FastCompareFlatString_u8_u8(
    lhs: *const u8,
    rhs: *const u8,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !CanFastCompare_u8(l) || !CanFastCompare_u8(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = ToUCollationResult(
            *(kCollationWeightsL1.p() as *const u8).offset(l as isize) as u32,
            *(kCollationWeightsL1.p() as *const u8).offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            (*d).has_diff = true;
            (*d).first_diff_at = i;
            (*d).processed_until = i;
            (*d).l1_result = l1_result;
            return true;
        }
        if l != r && (*d).l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = ToUCollationResult(
                *(kCollationWeightsL3.p() as *const u8).offset(l as isize) as u32,
                *(kCollationWeightsL3.p() as *const u8).offset(r as isize) as u32,
            );
            (*d).l3_result = l3_result;
            if !(*d).has_diff {
                (*d).has_diff = true;
                (*d).first_diff_at = i;
            }
        }
    }
    (*d).processed_until = length;
    true
}

pub unsafe fn FastCompareFlatString_u8_u16(
    lhs: *const u8,
    rhs: *const u16,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !CanFastCompare_u8(l) || !CanFastCompare_u16(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = ToUCollationResult(
            *(kCollationWeightsL1.p() as *const u8).offset(l as isize) as u32,
            *(kCollationWeightsL1.p() as *const u8).offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            (*d).has_diff = true;
            (*d).first_diff_at = i;
            (*d).processed_until = i;
            (*d).l1_result = l1_result;
            return true;
        }
        if l as i32 != r as i32 && (*d).l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = ToUCollationResult(
                *(kCollationWeightsL3.p() as *const u8).offset(l as isize) as u32,
                *(kCollationWeightsL3.p() as *const u8).offset(r as isize) as u32,
            );
            (*d).l3_result = l3_result;
            if !(*d).has_diff {
                (*d).has_diff = true;
                (*d).first_diff_at = i;
            }
        }
    }
    (*d).processed_until = length;
    true
}

pub unsafe fn FastCompareFlatString_u16_u8(
    lhs: *const u16,
    rhs: *const u8,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !CanFastCompare_u16(l) || !CanFastCompare_u8(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = ToUCollationResult(
            *(kCollationWeightsL1.p() as *const u8).offset(l as isize) as u32,
            *(kCollationWeightsL1.p() as *const u8).offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            (*d).has_diff = true;
            (*d).first_diff_at = i;
            (*d).processed_until = i;
            (*d).l1_result = l1_result;
            return true;
        }
        if l as i32 != r as i32 && (*d).l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = ToUCollationResult(
                *(kCollationWeightsL3.p() as *const u8).offset(l as isize) as u32,
                *(kCollationWeightsL3.p() as *const u8).offset(r as isize) as u32,
            );
            (*d).l3_result = l3_result;
            if !(*d).has_diff {
                (*d).has_diff = true;
                (*d).first_diff_at = i;
            }
        }
    }
    (*d).processed_until = length;
    true
}

pub unsafe fn FastCompareFlatString_u16_u16(
    lhs: *const u16,
    rhs: *const u16,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !CanFastCompare_u16(l) || !CanFastCompare_u16(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = ToUCollationResult(
            *(kCollationWeightsL1.p() as *const u8).offset(l as isize) as u32,
            *(kCollationWeightsL1.p() as *const u8).offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            (*d).has_diff = true;
            (*d).first_diff_at = i;
            (*d).processed_until = i;
            (*d).l1_result = l1_result;
            return true;
        }
        if l != r && (*d).l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = ToUCollationResult(
                *(kCollationWeightsL3.p() as *const u8).offset(l as isize) as u32,
                *(kCollationWeightsL3.p() as *const u8).offset(r as isize) as u32,
            );
            (*d).l3_result = l3_result;
            if !(*d).has_diff {
                (*d).has_diff = true;
                (*d).first_diff_at = i;
            }
        }
    }
    (*d).processed_until = length;
    true
}

pub unsafe fn FastCompareStringFlatContent(
    lhs: *const String__FlatContent,
    rhs: *const String__FlatContent,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    if String__FlatContent::IsOneByte(lhs) {
        let l = String__FlatContent::ToOneByteVector(lhs);
        if String__FlatContent::IsOneByte(rhs) {
            let r = String__FlatContent::ToOneByteVector(rhs);
            FastCompareFlatString_u8_u8(l.data(), r.data(), length, d)
        } else {
            let r = String__FlatContent::ToUC16Vector(rhs);
            FastCompareFlatString_u8_u16(l.data(), r.data(), length, d)
        }
    } else {
        let l = String__FlatContent::ToUC16Vector(lhs);
        if String__FlatContent::IsOneByte(rhs) {
            let r = String__FlatContent::ToOneByteVector(rhs);
            FastCompareFlatString_u16_u8(l.data(), r.data(), length, d)
        } else {
            let r = String__FlatContent::ToUC16Vector(rhs);
            FastCompareFlatString_u16_u16(l.data(), r.data(), length, d)
        }
    }
}

pub unsafe fn CharIsAsciiOrOutOfBounds(string: *const String__FlatContent, string_length: u32, index: u32) -> bool {
    index >= string_length || (String__FlatContent::Get(string, index) as i32 & !0x7f) == 0
}

pub unsafe fn CharCanFastCompareOrOutOfBounds(
    string: *const String__FlatContent,
    string_length: u32,
    index: u32,
) -> bool {
    index >= string_length || CanFastCompare_u16(String__FlatContent::Get(string, index))
}

// Fast comparison is implemented for charcodes for which the L1 collation
// weight (see kCollationWeightsL1 above) is not 0.
//
// Note it's possible to partially process strings as long as their leading
// characters all satisfy the above criteria. In that case, and if the L3
// result is EQUAL, we set `processed_until_out` to the first non-processed
// index - future processing can begin at that offset.
//
// This fast path looks somewhat complex; mostly because it combines multiple
// passes into one. The pseudo-code for simplified multi-pass algorithm is:
//
// {
//   // We can only fast-compare a certain subset of the ASCII range.
//   // Additionally, unicode characters can change the meaning of preceding
//   // characters, for example: "o\u0308" is treated like "ö".
//   //
//   // Note, in the actual single-pass algorithm below, we tolerate non-ASCII
//   // contents outside the relevant range.
//   for (int i = 0; i < string1.length; i++) {
//     if (!CanFastCompare(string1[i])) return {};
//   }
//   for (int i = 0; i < string2.length; i++) {
//     if (!CanFastCompare(string2[i])) return {};
//   }
//
//   // Apply L1 weights.
//   for (int i = 0; i < common_length; i++) {
//     Char1T c1 = string1[i];
//     Char2T c2 = string2[i];
//     if (L1Weight[c1] != L1Weight[c2]) {
//       return L1Weight[c1] - L1Weight[c2];
//     }
//   }
//
//   // Strings are L1-equal up to the common length; if lengths differ, the
//   // longer string is treated as 'greater'.
//   if (string1.length != string2.length) string1.length - string2.length;
//
//   // Apply L3 weights.
//   for (int i = 0; i < common_length; i++) {
//     Char1T c1 = string1[i];
//     Char2T c2 = string2[i];
//     if (L3Weight[c1] != L3Weight[c2]) {
//       return L3Weight[c1] - L3Weight[c2];
//     }
//   }
//
//   return UCOL_EQUAL;
// }
pub unsafe fn TryFastCompareStrings(
    isolate: *mut Isolate,
    icu_collator: *const Collator,
    string1: DirectHandle_String_,
    string2: DirectHandle_String_,
    processed_until_out: *mut u32,
) -> optional_UCollationResult {
    *processed_until_out = 0;
    let length1 = String_::length(string1.op_arrow().op_arrow().op_arrow());
    let length2 = String_::length(string2.op_arrow().op_arrow().op_arrow());
    let common_length: u32 = length1.min(length2);
    let mut d = FastCompareStringsData::new();
    let no_gc = DisallowGarbageCollection::new();
    let mut flat1 = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat1, string1.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    let mut flat2 = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat2, string2.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if !FastCompareStringFlatContent(&raw const flat1, &raw const flat2, common_length, &raw mut d) {
        return FastCompareStringsData::FastCompareFailed(&raw const d, processed_until_out);
    }
    // The result is only valid if the last processed character is not followed
    // by a unicode combining character (we are overly strict and restrict to
    // ASCII).
    if !CharIsAsciiOrOutOfBounds(&raw const flat1, length1, d.processed_until.wrapping_add(1))
        || !CharIsAsciiOrOutOfBounds(&raw const flat2, length2, d.processed_until.wrapping_add(1))
    {
        return FastCompareStringsData::FastCompareFailed(&raw const d, processed_until_out);
    }
    if d.l1_result != UCOL_EQUAL {
        return optional_UCollationResult::new_UCollationResult_ref_0(d.l1_result);
    }
    // Strings are L1-equal up to their common length, length differences win.
    let length_result = ToUCollationResult(length1, length2);
    if length_result != UCOL_EQUAL {
        // Strings of different lengths may still compare as equal if the longer
        // string has a fully ignored suffix, e.g. "a" vs. "a\u{1}".
        if !CharCanFastCompareOrOutOfBounds(&raw const flat1, length1, common_length)
            || !CharCanFastCompareOrOutOfBounds(&raw const flat2, length2, common_length)
        {
            return FastCompareStringsData::FastCompareFailed(&raw const d, processed_until_out);
        }
        return optional_UCollationResult::new_UCollationResult_0(length_result);
    }
    // L1-equal and same length, the L3 result wins.
    optional_UCollationResult::new_UCollationResult_ref_0(d.l3_result)
}

impl Intl {
    // static
    pub unsafe fn AsciiCollationWeightsL1() -> *const u8 { &raw const (*kCollationWeightsL1.p())[0] }

    // static
    pub unsafe fn AsciiCollationWeightsL3() -> *const u8 { &raw const (*kCollationWeightsL3.p())[0] }

    // https://tc39.es/ecma402/#sec-collator-comparestrings
    pub unsafe fn CompareStrings(
        isolate: *mut Isolate,
        icu_collator: *const Collator,
        mut string1: DirectHandle_String_,
        mut string2: DirectHandle_String_,
        compare_strings_options: Intl_CompareStringsOptions,
    ) -> i32 {
        // Early return for identical strings.
        if string1.is_identical_to_String_(string2) {
            return UCOL_EQUAL;
        }
        string1 = String_::Flatten_String__DirectHandle(isolate, string1, allocation_type::kYoung);
        string2 = String_::Flatten_String__DirectHandle(isolate, string2, allocation_type::kYoung);
        let mut processed_until: u32 = 0;
        if compare_strings_options == intl_compare_strings_options::kTryFastPath {
            let mut maybe_result = rt::room!(optional_i32);
            optional_i32::ctor_UCollationResult_0(
                &raw mut maybe_result,
                &mut TryFastCompareStrings(isolate, icu_collator, string1, string2, &raw mut processed_until),
            );
            if maybe_result.base.base.base.base.base.__Cr_has_value_const_aec2f() {
                return *optional_i32::value(&raw mut maybe_result);
            }
        }
        let mut result: UCollationResult = 0;
        let mut status: UErrorCode = U_ZERO_ERROR;
        let string_piece1 = ToICUStringPiece(isolate, string1, processed_until);
        if string_piece1.empty() == 0 {
            let string_piece2 = ToICUStringPiece(isolate, string2, processed_until);
            if string_piece2.empty() == 0 {
                result = ((**(icu_collator as *const *const Collator_vtable)).compareUTF8)(
                    icu_collator,
                    &raw const string_piece1,
                    &raw const string_piece2,
                    &raw mut status,
                );
                return result;
            }
        }
        rt::large!(string_val1, UnicodeString);
        Self::ToICUUnicodeString(string_val1, isolate, string1, processed_until);
        let _string_val1 = rt::guard(string_val1);
        rt::large!(string_val2, UnicodeString);
        Self::ToICUUnicodeString(string_val2, isolate, string2, processed_until);
        let _string_val2 = rt::guard(string_val2);
        result = ((**(icu_collator as *const *const Collator_vtable)).compare_2)(
            icu_collator,
            string_val1,
            string_val2,
            &raw mut status,
        );
        result
    }

    // https://tc39.es/ecma402/#sup-properties-of-the-number-prototype-object
    pub unsafe fn NumberToLocaleString(
        isolate: *mut Isolate,
        num: Handle_Object,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
        method_name: *const i8,
    ) -> MaybeDirectHandle_String_ {
        let mut numeric_obj = Handle_Object::new();
        if !Object::ToNumeric_Object_Handle(isolate, num).To_Object(&raw mut numeric_obj) {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache: bool =
            (IsString(locales.op_deref()) || IsUndefined(locales.op_deref())) && IsUndefined(options.op_deref());
        if can_cache {
            let mut cached_number_format = static_pointer_cast_LocalizedNumberFormatter_UMemory(
                &mut rt::scoped(Isolate::get_cached_icu_object(
                    isolate,
                    isolate_icu_object_cache_type::kDefaultNumberFormat,
                    locales,
                ))
                .0,
            );
            let _cached_number_format = rt::guard(&raw mut cached_number_format);
            // We may use the cached formatter for a fast path. Do not copy it. ICU
            // builds an optimized formatter inside it after a few calls, and the
            // copy constructor drops that optimized formatter.
            if !op_eq_LocalizedNumberFormatter(cached_number_format, std::ptr::null_mut::<rt::c_void>()) {
                return JSNumberFormat::FormatNumeric(isolate, cached_number_format.get(), numeric_obj);
            }
        }
        let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSFunction_Tagged(
                Context::intl_number_format_function(
                    Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut number_format = DirectHandle_JSNumberFormat::new();
        // 2. Let numberFormat be ? Construct(%NumberFormat%, « locales, options »).
        let stack_check = StackLimitCheck::new(isolate);
        // New<JSNumberFormat>() requires a lot of stack space.
        let kStackSpaceRequiredForNewJSNumberFormat: i32 = 16 * KB;
        if StackLimitCheck::JsHasOverflowed(&raw const stack_check, kStackSpaceRequiredForNewJSNumberFormat as usize) {
            Isolate::StackOverflow(isolate);
            return MaybeDirectHandle_String_::new();
        }
        if !New_JSNumberFormat(isolate, constructor, locales, options, method_name)
            .To_JSNumberFormat(&raw mut number_format)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut lfmt = Managed_LocalizedNumberFormatter::ptr(
            JSNumberFormat::icu_number_formatter(number_format.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _lfmt = rt::guard(&raw mut lfmt);
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                isolate_icu_object_cache_type::kDefaultNumberFormat,
                locales,
                shared_ptr_UMemory::new_LocalizedNumberFormatter_0(
                    &mut rt::scoped(Managed_LocalizedNumberFormatter_Ptr::as_shared_ptr(&raw mut lfmt)).0,
                ),
            );
        }
        JSNumberFormat::FormatNumeric(isolate, Managed_LocalizedNumberFormatter_Ptr::raw(&raw mut lfmt), numeric_obj)
    }
}

// 22. is in « 1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500,
// 5000 »
pub unsafe fn IsValidRoundingIncrement(value: i32) -> bool {
    match value {
        1 | 2 | 5 | 10 | 20 | 25 | 50 | 100 | 200 | 250 | 500 | 1000 | 2000 | 2500 | 5000 => true,
        _ => false,
    }
}

impl Intl {
    pub unsafe fn SetNumberFormatDigitOptions(
        isolate: *mut Isolate,
        options: DirectHandle_JSReceiver,
        mnfd_default: i32,
        mxfd_default: i32,
        notation_is_compact: bool,
        service: *const i8,
    ) -> Maybe_NumberFormatDigitOptions {
        let factory = Isolate::factory(isolate);
        let mut digit_options = rt::room!(Intl_NumberFormatDigitOptions);
        // 1. Let mnid be ? GetNumberOption(options, "minimumIntegerDigits,", 1, 21,
        // 1).
        let mut mnid: i32 = 1;
        if !Maybe_i32::To(
            &GetNumberOption(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::minimumIntegerDigits_string(
                    factory as *mut FactoryBase_Factory,
                )),
                1,
                21,
                1,
            ),
            &raw mut mnid,
        ) {
            return Nothing_NumberFormatDigitOptions();
        }
        // 2. Let mnfd be ? Get(options, "minimumFractionDigits").
        let mut mnfd_obj = DirectHandle_Object::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::minimumFractionDigits_string(
                factory as *mut FactoryBase_Factory,
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut mnfd_obj)
        {
            return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
        }
        // 3. Let mxfd be ? Get(options, "maximumFractionDigits").
        let mut mxfd_obj = DirectHandle_Object::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::maximumFractionDigits_string(
                factory as *mut FactoryBase_Factory,
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut mxfd_obj)
        {
            return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
        }
        // 4.  Let mnsd be ? Get(options, "minimumSignificantDigits").
        let mut mnsd_obj = DirectHandle_Object::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::minimumSignificantDigits_string(
                factory as *mut FactoryBase_Factory,
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut mnsd_obj)
        {
            return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let mxsd be ? Get(options, "maximumSignificantDigits").
        let mut mxsd_obj = DirectHandle_Object::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::maximumSignificantDigits_string(
                factory as *mut FactoryBase_Factory,
            )),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut mxsd_obj)
        {
            return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
        }
        digit_options.rounding_priority = intl_rounding_priority::kAuto;
        digit_options.minimum_significant_digits = 0;
        digit_options.maximum_significant_digits = 0;
        // 6. Set intlObj.[[MinimumIntegerDigits]] to mnid.
        digit_options.minimum_integer_digits = mnid;
        // 7. Let roundingIncrement be ? GetNumberOption(options, "roundingIncrement",
        // 1, 5000, 1).
        let maybe_rounding_increment = GetNumberOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::roundingIncrement_string(
                factory as *mut FactoryBase_Factory,
            )),
            1,
            5000,
            1,
        );
        if !Maybe_i32::To(&raw const maybe_rounding_increment, &raw mut digit_options.rounding_increment) {
            return Nothing_NumberFormatDigitOptions();
        }
        // 8. If roundingIncrement is not in « 1, 2, 5, 10, 20, 25, 50, 100, 200, 250,
        // 500, 1000, 2000, 2500, 5000 », throw a RangeError exception.
        if !IsValidRoundingIncrement(digit_options.rounding_increment) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_InternalizedString(
                        Isolate::factory(isolate__),
                        message_template::kPropertyValueOutOfRange,
                        FactoryBase_Factory::roundingIncrement_string(factory as *mut FactoryBase_Factory),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
        }
        // 9. Let roundingMode be ? GetOption(options, "roundingMode", string, «
        // "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
        // "halfTrunc", "halfEven" », "halfExpand").
        let maybe_rounding_mode =
            internal_GetStringOption_RoundingMode_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_1cd25(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::roundingMode_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                service,
                span_const_string_view::new_string_view_9(&to_array_const_string_view_9(&[
                    string_view { __data_: c"ceil".as_ptr(), __size_: 4 },
                    string_view { __data_: c"floor".as_ptr(), __size_: 5 },
                    string_view { __data_: c"expand".as_ptr(), __size_: 6 },
                    string_view { __data_: c"trunc".as_ptr(), __size_: 5 },
                    string_view { __data_: c"halfCeil".as_ptr(), __size_: 8 },
                    string_view { __data_: c"halfFloor".as_ptr(), __size_: 9 },
                    string_view { __data_: c"halfExpand".as_ptr(), __size_: 10 },
                    string_view { __data_: c"halfTrunc".as_ptr(), __size_: 9 },
                    string_view { __data_: c"halfEven".as_ptr(), __size_: 8 },
                ])),
                __Cr_span_const_RoundingMode_0e729::new_RoundingMode_9(&__Cr_array_RoundingMode_9_5dca4 {
                    __elems_: [
                        intl_rounding_mode::kCeil,
                        intl_rounding_mode::kFloor,
                        intl_rounding_mode::kExpand,
                        intl_rounding_mode::kTrunc,
                        intl_rounding_mode::kHalfCeil,
                        intl_rounding_mode::kHalfFloor,
                        intl_rounding_mode::kHalfExpand,
                        intl_rounding_mode::kHalfTrunc,
                        intl_rounding_mode::kHalfEven,
                    ],
                }),
                __Cr_optional_RoundingMode_36518::new_RoundingMode_0(intl_rounding_mode::kHalfExpand),
            );
        if maybe_rounding_mode.IsEmpty() {
            return Nothing_NumberFormatDigitOptions();
        }
        digit_options.rounding_mode = v8_Maybe_RoundingMode_3f581::FromJust(&raw const maybe_rounding_mode);
        let maybe_rounding_priority = GetStringOption_RoundingPriority(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::roundingPriority_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
                string_view { __data_: c"auto".as_ptr(), __size_: 4 },
                string_view { __data_: c"morePrecision".as_ptr(), __size_: 13 },
                string_view { __data_: c"lessPrecision".as_ptr(), __size_: 13 },
            ])),
            span_const_RoundingPriority::new_RoundingPriority_3(&array_RoundingPriority_3 {
                __elems_: [
                    intl_rounding_priority::kAuto,
                    intl_rounding_priority::kMorePrecision,
                    intl_rounding_priority::kLessPrecision,
                ],
            }),
            optional_RoundingPriority::new_RoundingPriority_0(intl_rounding_priority::kAuto),
        );
        if maybe_rounding_priority.IsEmpty() {
            return Nothing_NumberFormatDigitOptions();
        }
        digit_options.rounding_priority = Maybe_RoundingPriority::FromJust(&raw const maybe_rounding_priority);
        // 11. Let trailingZeroDisplay be ? GetOption(options, "trailingZeroDisplay",
        // string, « "auto", "stripIfInteger" », "auto").
        let maybe_trailing_zero_display = GetStringOption_TrailingZeroDisplay(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::trailingZeroDisplay_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"auto".as_ptr(), __size_: 4 },
                string_view { __data_: c"stripIfInteger".as_ptr(), __size_: 14 },
            ])),
            span_const_TrailingZeroDisplay::new_TrailingZeroDisplay_2(&array_TrailingZeroDisplay_2 {
                __elems_: [intl_trailing_zero_display::kAuto, intl_trailing_zero_display::kStripIfInteger],
            }),
            optional_TrailingZeroDisplay::new_TrailingZeroDisplay_0(intl_trailing_zero_display::kAuto),
        );
        if maybe_trailing_zero_display.IsEmpty() {
            return Nothing_NumberFormatDigitOptions();
        }
        digit_options.trailing_zero_display =
            Maybe_TrailingZeroDisplay::FromJust(&raw const maybe_trailing_zero_display);
        // 17. If mnsd is not undefined or mxsd is not undefined, then
        // a. Set hasSd to true.
        // 18. Else,
        // a. Set hasSd to false.
        let has_sd: bool = !IsUndefined(mnsd_obj.op_deref()) || !IsUndefined(mxsd_obj.op_deref());
        // 19. If mnfd is not undefined or mxfd is not undefined, then
        // a. Set hasFd to true.
        // 22. Else,
        // a. Set hasFd to false.
        let has_fd: bool = !IsUndefined(mnfd_obj.op_deref()) || !IsUndefined(mxfd_obj.op_deref());
        // 21. Let needSd be true.
        let mut need_sd: bool = true;
        // 22. Let needFd be true.
        let mut need_fd: bool = true;
        // 23. If roundingPriority is "auto", then
        if intl_rounding_priority::kAuto == digit_options.rounding_priority {
            // a. Set needSd to hasSd.
            need_sd = has_sd;
            // b. If needSd is true, or hasFd is false and notation is "compact", then
            if need_sd || (!has_fd && notation_is_compact) {
                // i. Set needFd to false.
                need_fd = false;
            }
        }
        // 24. If needSd is true, then
        if need_sd {
            // 24.a If hasSd is true, then
            if has_sd {
                // i. Set intlObj.[[MinimumSignificantDigits]] to ?
                // DefaultNumberOption(mnsd, 1, 21, 1).
                let mut mnsd: i32 = 0;
                if !Maybe_i32::To(
                    &DefaultNumberOption(
                        isolate,
                        mnsd_obj,
                        1,
                        21,
                        1,
                        DirectHandle_String_::new_InternalizedString(
                            FactoryBase_Factory::minimumSignificantDigits_string(factory as *mut FactoryBase_Factory),
                        ),
                    ),
                    &raw mut mnsd,
                ) {
                    return Nothing_NumberFormatDigitOptions();
                }
                digit_options.minimum_significant_digits = mnsd;
                // ii. Set intlObj.[[MaximumSignificantDigits]] to ?
                // DefaultNumberOption(mxsd, intlObj.[[MinimumSignificantDigits]], 21,
                // 21).
                let mut mxsd: i32 = 0;
                if !Maybe_i32::To(
                    &DefaultNumberOption(
                        isolate,
                        mxsd_obj,
                        mnsd,
                        21,
                        21,
                        DirectHandle_String_::new_InternalizedString(
                            FactoryBase_Factory::maximumSignificantDigits_string(factory as *mut FactoryBase_Factory),
                        ),
                    ),
                    &raw mut mxsd,
                ) {
                    return Nothing_NumberFormatDigitOptions();
                }
                digit_options.maximum_significant_digits = mxsd;
            } else {
                // 24.b Else
                // 24.b.i Set intlObj.[[MinimumSignificantDigits]] to 1.
                digit_options.minimum_significant_digits = 1;
                // 24.b.ii Set intlObj.[[MaximumSignificantDigits]] to 21.
                digit_options.maximum_significant_digits = 21;
            }
        }
        let mxfd_str = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::maximumFractionDigits_string(
            factory as *mut FactoryBase_Factory,
        ));
        // 25. If needFd is true, then
        if need_fd {
            // a. If hasFd is true, then
            if has_fd {
                let mnfd_str = DirectHandle_String_::new_InternalizedString(
                    FactoryBase_Factory::minimumFractionDigits_string(factory as *mut FactoryBase_Factory),
                );
                // i. Let mnfd be ? DefaultNumberOption(mnfd, 0, 100, undefined).
                let mut mnfd: i32 = 0;
                if !Maybe_i32::To(&DefaultNumberOption(isolate, mnfd_obj, 0, 100, -1, mnfd_str), &raw mut mnfd) {
                    return Nothing_NumberFormatDigitOptions();
                }
                // ii. Let mxfd be ? DefaultNumberOption(mxfd, 0, 100, undefined).
                let mut mxfd: i32 = 0;
                if !Maybe_i32::To(&DefaultNumberOption(isolate, mxfd_obj, 0, 100, -1, mxfd_str), &raw mut mxfd) {
                    return Nothing_NumberFormatDigitOptions();
                }
                // iii. If mnfd is undefined, set mnfd to min(mnfdDefault, mxfd).
                if IsUndefined(mnfd_obj.op_deref()) {
                    mnfd = mnfd_default.min(mxfd);
                } else if IsUndefined(mxfd_obj.op_deref()) {
                    // iv. Else if mxfd is undefined, set mxfd to max(mxfdDefault,
                    // mnfd).
                    mxfd = mxfd_default.max(mnfd);
                } else if mnfd > mxfd {
                    let isolate___2 = isolate;
                    Isolate::Throw(
                        isolate___2,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewRangeError_DirectHandle_String_(
                                Isolate::factory(isolate___2),
                                message_template::kPropertyValueOutOfRange,
                                mxfd_str,
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
                }
                // vi. Set intlObj.[[MinimumFractionDigits]] to mnfd.
                digit_options.minimum_fraction_digits = mnfd;
                // vii. Set intlObj.[[MaximumFractionDigits]] to mxfd.
                digit_options.maximum_fraction_digits = mxfd;
            } else {
                // i. Set intlObj.[[MinimumFractionDigits]] to mnfdDefault.
                digit_options.minimum_fraction_digits = mnfd_default;
                // ii. Set intlObj.[[MaximumFractionDigits]] to mxfdDefault.
                digit_options.maximum_fraction_digits = mxfd_default;
            }
        }
        // 26. If needSd is false and needFd is false, then
        if !need_sd && !need_fd {
            // a. Set intlObj.[[MinimumFractionDigits]] to 0.
            digit_options.minimum_fraction_digits = 0;
            // b. Set intlObj.[[MaximumFractionDigits]] to 0.
            digit_options.maximum_fraction_digits = 0;
            // c. Set intlObj.[[MinimumSignificantDigits]] to 1.
            digit_options.minimum_significant_digits = 1;
            // d. Set intlObj.[[MaximumSignificantDigits]] to 2.
            digit_options.maximum_significant_digits = 2;
            // e. Set intlObj.[[RoundingType]] to morePrecision.
            digit_options.rounding_type = intl_rounding_type::kMorePrecision;
        } else if digit_options.rounding_priority == intl_rounding_priority::kMorePrecision {
            // i. Set intlObj.[[RoundingType]] to morePrecision.
            digit_options.rounding_type = intl_rounding_type::kMorePrecision;
        } else if digit_options.rounding_priority == intl_rounding_priority::kLessPrecision {
            // i. Set intlObj.[[RoundingType]] to lessPrecision.
            digit_options.rounding_type = intl_rounding_type::kLessPrecision;
        } else if has_sd {
            // i. Set intlObj.[[RoundingType]] to significantDigits.
            digit_options.rounding_type = intl_rounding_type::kSignificantDigits;
        } else {
            // i.Set intlObj.[[RoundingType]] to fractionDigits.
            digit_options.rounding_type = intl_rounding_type::kFractionDigits;
        }
        // 31. If roundingIncrement is not 1, then
        if digit_options.rounding_increment != 1 {
            // a. If intlObj.[[RoundingType]] is not fractionDigits, throw a TypeError
            // exception.
            if digit_options.rounding_type != intl_rounding_type::kFractionDigits {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate___3), message_template::kBadRoundingType)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
            }
            // b. If intlObj.[[MaximumFractionDigits]] is not equal to
            // intlObj.[[MinimumFractionDigits]], throw a RangeError exception.
            if digit_options.maximum_fraction_digits != digit_options.minimum_fraction_digits {
                let isolate___4 = isolate;
                Isolate::Throw(
                    isolate___4,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_DirectHandle_String_(
                            Isolate::factory(isolate___4),
                            message_template::kPropertyValueOutOfRange,
                            mxfd_str,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_NumberFormatDigitOptions::new_NullMaybeType(kNullMaybe);
            }
        }
        Just_NumberFormatDigitOptions(&raw const digit_options)
    }
}

// https://tc39.es/ecma402/#sec-bestavailablelocale
pub unsafe fn BestAvailableLocale(ret: *mut string, available_locales: *const set_string, candidate: *mut string) {
    // 1. Let candidate be locale (passed by value).
    // 2. Repeat,
    loop {
        // 2.a. If availableLocales contains an element equal to candidate, return
        //      candidate.
        if op_ne___tree_const_iterator_string_3d7e_ref(
            set_string::__Cr_find_string_ref_const_cbb86(available_locales, candidate),
            set_string::__Cr_end_const_45ed6(available_locales),
        ) {
            string::__Cr_ctor_string_ref_c350e(ret, candidate);
            return;
        }
        // 2.b. Let pos be the character index of the last occurrence of "-"
        //      (U+002D) within candidate. If that character does not occur, return
        //      undefined.
        let mut pos = string::rfind(candidate, b'-' as i8, usize::MAX);
        if pos == usize::MAX {
            string::ctor(ret);
            return;
        }
        // 2.c. If pos ≥ 2 and the character "-" occurs at index pos-2 of candidate,
        //      decrease pos by 2.
        if pos >= 2 && *string::op_index(candidate, pos.wrapping_sub(2)) as u8 == b'-' {
            pos = pos.wrapping_sub(2);
        }
        // 2.d. Let candidate be the substring of candidate from position 0,
        //      inclusive, to position pos, exclusive.
        string::erase_usize(candidate, pos, usize::MAX);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedLocale {
    pub no_extensions_locale: string,
    pub extension: string_view,
}

impl rt::Destroy for ParsedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParsedLocale) { ParsedLocale::dtor(this) }
}

impl ParsedLocale {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).no_extensions_locale);
        (*this).extension = string_view::__Cr_new_41bb1();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).no_extensions_locale); }
}

// Returns a struct containing a bcp47 tag without unicode extensions
// and the removed unicode extensions.
//
// For example, given 'en-US-u-co-emoji' returns 'en-US' and
// 'u-co-emoji'.
pub unsafe fn ParseBCP47Locale(ret: *mut ParsedLocale, locale: string_view) {
    let length: usize = locale.length();
    ParsedLocale::ctor(ret);
    let _parsed_locale = rt::guard(ret);
    // Privateuse or grandfathered locales have no extension sequences.
    if length > 1 && *locale.__Cr_op_index_usize_const_fff00(1) as u8 == b'-' {
        string::op_assign_string_view_0(&raw mut (*ret).no_extensions_locale, locale);
        _parsed_locale.forget();
        return;
    }
    let unicode_extension_start: usize = locale.__Cr_find_i8_ptr_usize_const_47807(c"-u-".as_ptr(), 0);
    // No unicode extensions found.
    if unicode_extension_start == usize::MAX {
        string::op_assign_string_view_0(&raw mut (*ret).no_extensions_locale, locale);
        _parsed_locale.forget();
        return;
    }
    let private_extension_start: usize = locale.__Cr_find_i8_ptr_usize_const_47807(c"-x-".as_ptr(), 0);
    // Unicode extensions found within privateuse subtags don't count.
    if private_extension_start != usize::MAX && private_extension_start < unicode_extension_start {
        string::op_assign_string_view_0(&raw mut (*ret).no_extensions_locale, locale);
        _parsed_locale.forget();
        return;
    }
    let mut unicode_extension_end = length;
    // Find the end of the extension production as per the bcp47 grammar
    // by looking for '-' followed by 2 chars and then another '-'.
    let mut i: usize = unicode_extension_start.wrapping_add(1);
    'outer: while i < length.wrapping_sub(2) {
        'next: {
            if *locale.__Cr_op_index_usize_const_fff00(i) as u8 != b'-' {
                break 'next;
            }
            if *locale.__Cr_op_index_usize_const_fff00(i.wrapping_add(2)) as u8 == b'-' {
                unicode_extension_end = i;
                break 'outer;
            }
            i = i.wrapping_add(2);
        }
        i = i.wrapping_add(1);
    }
    let beginning: string_view = locale.__Cr_substr_usize_usize_const_620df(0, unicode_extension_start);
    let end: string_view = locale.__Cr_substr_usize_usize_const_620df(unicode_extension_end, usize::MAX);
    string::reserve(&raw mut (*ret).no_extensions_locale, beginning.length().wrapping_add(end.length()));
    string::assign_string_view_0(&raw mut (*ret).no_extensions_locale, beginning);
    string::append_string_view_0(&raw mut (*ret).no_extensions_locale, end);
    (*ret).extension = locale.__Cr_substr_usize_usize_const_620df(
        unicode_extension_start,
        unicode_extension_end.wrapping_sub(unicode_extension_start),
    );
    _parsed_locale.forget();
}

// https://tc39.es/ecma402/#sec-lookupsupportedlocales
pub unsafe fn LookupSupportedLocales(
    ret: *mut vector_string,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    // 1. Let subset be a new empty List.
    *ret = vector_string::__Cr_new_5aa64();
    let _subset = rt::guard(ret);
    // 2. For each element locale of requestedLocales in List order, do
    for locale in rt::each(
        vector_string::__Cr_begin_const_912fb(requested_locales).__i_,
        vector_string::__Cr_end_const_a4519(requested_locales).__i_,
    ) {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        let mut no_extension_locale = rt::room!(string);
        {
            rt::temp!(t_1, ParsedLocale);
            ParseBCP47Locale(t_1.p(), string::to_string_view(locale));
            string::__Cr_ctor_string_ref_c350e(
                &raw mut no_extension_locale,
                &raw mut (*t_1.live()).no_extensions_locale,
            );
        }
        let _no_extension_locale = rt::guard(&raw mut no_extension_locale);
        // 2. b. Let availableLocale be
        //       BestAvailableLocale(availableLocales, noExtensionsLocale).
        let mut available_locale = rt::room!(string);
        {
            rt::temp!(t_2, string);
            string::__Cr_ctor_string_ref_c350e(t_2.p(), &raw mut no_extension_locale);
            BestAvailableLocale(&raw mut available_locale, available_locales, t_2.live());
        }
        let _available_locale = rt::guard(&raw mut available_locale);
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !string::empty(&raw const available_locale) {
            vector_string::__Cr_push_back_string_ref_ccded(ret, locale);
        }
    }
    // 3. Return subset.
    _subset.forget();
}

pub unsafe fn BuildLocaleMatcher(
    ret: *mut LocaleMatcher,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    status: *mut UErrorCode,
) {
    rt::large!(default_locale, Locale);
    forLanguageTag(default_locale, StringPiece::new_string_ref(Isolate::DefaultLocale(isolate)), status);
    let _default_locale = rt::guard(default_locale);
    let mut builder = LocaleMatcher_Builder::new();
    let _builder = rt::guard(&raw mut builder);
    if U_FAILURE(*status) != 0 {
        build_const(ret, &raw const builder, status);
        return;
    }
    setDefaultLocale(&raw mut builder, default_locale);
    let mut it = set_string::begin_const(available_locales);
    while op_ne___tree_const_iterator_string_3d7e_ref(it, set_string::__Cr_end_const_45ed6(available_locales)) {
        {
            *status = U_ZERO_ERROR;
            rt::large!(l, Locale);
            forLanguageTag(
                l,
                {
                    let mut v_1 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(
                        &raw mut v_1,
                        string::c_str(__tree_const_iterator_string_3d7e::op_arrow(&raw const it)),
                    );
                    v_1
                },
                status,
            );
            let _l = rt::guard(l);
            // skip invalid locale such as no-NO-NY
            if U_SUCCESS(*status) != 0 {
                addSupportedLocale(&raw mut builder, l);
            }
        }
        __tree_const_iterator_string_3d7e::__Cr_op_inc_f5837(&raw mut it);
    }
    build_const(ret, &raw const builder, status);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Iterator_ {
    pub base: Locale_Iterator_,
    pub locales_: *const vector_Locale,
    pub iter_: __wrap_iter_const_Locale_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Iterator__vtable {
    pub destroy: unsafe extern "C" fn(*mut Iterator_),
    pub delete: unsafe extern "C" fn(*mut Iterator_),
    pub hasNext: unsafe extern "C" fn(*const Iterator_) -> i8,
    pub next: unsafe extern "C" fn(*mut Iterator_) -> *const Locale,
}

impl rt::Destroy for Iterator_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut Iterator_) { Iterator_::dtor(this) }
}

unsafe extern "C" fn Iterator__VTABLE_0(p0: *mut Iterator_) { Iterator_::dtor(p0) }
unsafe extern "C" fn Iterator__VTABLE_1(p0: *mut Iterator_) {
    Iterator_::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn Iterator__VTABLE_2(p0: *const Iterator_) -> i8 { Iterator_::hasNext(p0) }
unsafe extern "C" fn Iterator__VTABLE_3(p0: *mut Iterator_) -> *const Locale { Iterator_::next(p0) }
pub static Iterator__VTABLE: rt::Const<(rt::VTable<Iterator__vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Iterator__vtable {
        destroy: Iterator__VTABLE_0,
        delete: Iterator__VTABLE_1,
        hasNext: Iterator__VTABLE_2,
        next: Iterator__VTABLE_3,
    },
},));

impl Iterator_ {
    #[inline]
    pub unsafe fn new(locales: *const vector_Locale) -> Self {
        let mut this = Self { base: Locale_Iterator_::new(), locales_: locales, iter_: vector_Locale::cbegin(locales) };
        this.base.vptr = &raw const Iterator__VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { icu_78_dtor_8d272(this as *mut Locale_Iterator_); }

    #[inline]
    pub unsafe fn hasNext(this: *const Self) -> i8 {
        let p_1 = &raw const (*this).iter_;
        let a_2 = vector_Locale::cend((*this).locales_);
        !op_eq___wrap_iter_const_Locale_ptr_ref(*p_1, a_2) as i8
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *const Locale {
        __wrap_iter_const_Locale_ptr::op_post_inc(&raw mut (*this).iter_, 0).op_deref()
    }
}

// https://tc39.es/ecma402/#sec-bestfitmatcher
// The BestFitMatcher abstract operation compares requestedLocales, which must
// be a List as returned by CanonicalizeLocaleList, against the locales in
// availableLocales and determines the best available language to meet the
// request. The algorithm is implementation dependent, but should produce
// results that a typical user of the requested locales would perceive
// as at least as good as those produced by the LookupMatcher abstract
// operation. Options specified through Unicode locale extension sequences must
// be ignored by the algorithm. Information about such subsequences is returned
// separately. The abstract operation returns a record with a [[locale]] field,
// whose value is the language tag of the selected locale, which must be an
// element of availableLocales. If the language tag of the request locale that
// led to the selected locale contained a Unicode locale extension sequence,
// then the returned record also contains an [[extension]] field whose value is
// the first Unicode locale extension sequence within the request locale
// language tag.
pub unsafe fn BestFitMatcher(
    ret: *mut string,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut locales = vector_Locale::new();
    let _locales = rt::guard(&raw mut locales);
    for locale_str in rt::each(
        vector_string::__Cr_begin_const_912fb(requested_locales).__i_,
        vector_string::__Cr_end_const_a4519(requested_locales).__i_,
    ) {
        rt::large!(locale, Locale);
        forLanguageTag(locale, StringPiece::new_string_ref(locale_str), &raw mut status);
        let _locale = rt::guard(locale);
        if U_SUCCESS(status) != 0 {
            vector_Locale::push_back(&raw mut locales, locale);
        }
        status = U_ZERO_ERROR;
    }
    let mut iter = Iterator_::new(&raw const locales);
    let _iter = rt::guard(&raw mut iter);
    {
        rt::temp!(t_3, LocaleMatcher);
        rt::temp!(t_2, LocaleMatcher_Result_);
        rt::large_temp!(t_1, Locale);
        makeResolvedLocale(
            t_1.p(),
            {
                getBestMatchResult_Iterator__ref(
                    t_2.p(),
                    {
                        BuildLocaleMatcher(t_3.p(), isolate, available_locales, &raw mut status);
                        t_3.live()
                    },
                    &raw mut iter.base,
                    &raw mut status,
                );
                t_2.live()
            },
            &raw mut status,
        );
        Locale::toLanguageTag_string(ret, t_1.live(), &raw mut status);
    }
    let _bestfit = rt::guard(ret);
    _bestfit.forget();
}

// ECMA 402 9.2.8 BestFitSupportedLocales(availableLocales, requestedLocales)
// https://tc39.es/ecma402/#sec-bestfitsupportedlocales
pub unsafe fn BestFitSupportedLocales(
    ret: *mut vector_string,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut matcher = rt::room!(LocaleMatcher);
    BuildLocaleMatcher(&raw mut matcher, isolate, available_locales, &raw mut status);
    let _matcher = rt::guard(&raw mut matcher);
    *ret = vector_string::__Cr_new_5aa64();
    let _result = rt::guard(ret);
    if U_SUCCESS(status) != 0 {
        let mut it = vector_string::__Cr_cbegin_const_e3388(requested_locales);
        while !{
            let a_2 = vector_string::cend(requested_locales);
            op_eq___wrap_iter_const_string_ptr_ref(it, a_2)
        } {
            'next: {
                status = U_ZERO_ERROR;
                rt::large!(desired, Locale);
                forLanguageTag(
                    desired,
                    {
                        let mut v_3 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_3, string::c_str(it.__Cr_op_arrow_const_19336()));
                        v_3
                    },
                    &raw mut status,
                );
                let _desired = rt::guard(desired);
                let mut matched = rt::room!(LocaleMatcher_Result_);
                getBestMatchResult(&raw mut matched, &raw const matcher, desired, &raw mut status);
                let _matched = rt::guard(&raw mut matched);
                if U_FAILURE(status) != 0 {
                    break 'next;
                }
                if LocaleMatcher_Result_::getSupportedIndex(&raw const matched) < 0 {
                    break 'next;
                }
                // The BestFitSupportedLocales abstract operation returns the *SUBSET* of
                // the provided BCP 47 language priority list requestedLocales for which
                // availableLocales has a matching locale when using the Best Fit Matcher
                // algorithm. Locales appear in the same order in the returned list as in
                // requestedLocales. The steps taken are implementation dependent.
                let mut bestfit = rt::room!(string);
                Locale::toLanguageTag_string(&raw mut bestfit, desired, &raw mut status);
                let _bestfit = rt::guard(&raw mut bestfit);
                if U_FAILURE(status) != 0 {
                    break 'next;
                }
                vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const bestfit);
            }
            __wrap_iter_const_string_ptr::op_post_inc(&raw mut it, 0);
        }
    }
    _result.forget();
}

// https://tc39.es/ecma262/#sec-createarrayfromlist
pub unsafe fn CreateArrayFromList(
    isolate: *mut Isolate,
    elements: *mut vector_string,
    attr: PropertyAttributes,
) -> MaybeDirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    // Let array be ! ArrayCreate(0).
    let array = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let length = vector_string::__Cr_size_const_b1cb9(elements) as u32;
    // 3. Let n be 0.
    // 4. For each element e of elements, do
    for i in 0..length {
        // a. Let status be CreateDataProperty(array, ! ToString(n), e).
        let part: *const string = vector_string::__Cr_op_index_usize_63c67(elements, i as usize);
        let value = DirectHandle_String_::new_String_(
            Factory::NewStringFromUtf8(factory, string::to_string_view(part), allocation_type::kYoung)
                .ToHandleChecked(),
        );
        if JSObject::AddDataElement(
            isolate,
            DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array),
            i,
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            attr,
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSArray::new();
        }
    }
    // 5. Return array.
    MaybeDirectHandle_JSArray::new_JSArray_DirectHandle_JSArray(array)
}

// ECMA 402 9.2.9 SupportedLocales(availableLocales, requestedLocales, options)
// https://tc39.es/ecma402/#sec-supportedlocales
pub unsafe fn SupportedLocales(
    isolate: *mut Isolate,
    method_name: *const i8,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
    options: DirectHandle_Object,
) -> MaybeDirectHandle_JSObject {
    let mut supported_locales = vector_string::__Cr_new_5aa64();
    let _supported_locales = rt::guard(&raw mut supported_locales);
    // 1. Set options to ? CoerceOptionsToObject(options).
    let mut options_obj = DirectHandle_JSReceiver::new();
    if !CoerceOptionsToObject(isolate, options, method_name).To_JSReceiver(&raw mut options_obj) {
        return MaybeDirectHandle_JSObject::new_NullMaybeType(kNullMaybe);
    }
    // 2. Let matcher be ? GetOption(options, "localeMatcher", "string",
    //       « "lookup", "best fit" », "best fit").
    let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options_obj, method_name);
    if maybe_locale_matcher.IsEmpty() {
        return MaybeDirectHandle_JSObject::new();
    }
    let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
    // 3. If matcher is "best fit", then
    //    a. Let supportedLocales be BestFitSupportedLocales(availableLocales,
    //       requestedLocales).
    if matcher == intl_matcher_option::kBestFit && (*v8_flags.p()).harmony_intl_best_fit_matcher.to_bool() {
        {
            rt::temp!(t_1, vector_string);
            BestFitSupportedLocales(t_1.p(), isolate, available_locales, requested_locales);
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut supported_locales, t_1.live())
        };
    } else {
        // 4. Else,
        //    a. Let supportedLocales be LookupSupportedLocales(availableLocales,
        //       requestedLocales).
        {
            rt::temp!(t_2, vector_string);
            LookupSupportedLocales(t_2.p(), available_locales, requested_locales);
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut supported_locales, t_2.live())
        };
    }
    // 5. Return CreateArrayFromList(supportedLocales).
    {
        rt::temp!(t_3, vector_string);
        vector_string::__Cr_ctor_vector_string_ref_80f08(t_3.p(), &raw const supported_locales);
        MaybeDirectHandle_JSObject::new_JSArray(CreateArrayFromList(isolate, t_3.live(), NONE))
    }
}

impl Intl {
    // ecma-402 https://tc39.es/ecma262/#sec-intl.getcanonicallocales
    pub unsafe fn GetCanonicalLocales(
        isolate: *mut Isolate,
        locales: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSArray {
        // 1. Let ll be ? CanonicalizeLocaleList(locales).
        let mut maybe_ll = rt::room!(Maybe_vector_string);
        Self::CanonicalizeLocaleList(&raw mut maybe_ll, isolate, locales, false);
        let _maybe_ll = rt::guard(&raw mut maybe_ll);
        if Maybe_vector_string::IsEmpty(&raw const maybe_ll) {
            return MaybeDirectHandle_JSArray::new();
        }
        // 2. Return CreateArrayFromList(ll).
        {
            rt::temp!(t_1, vector_string);
            Maybe_vector_string::FromJust(t_1.p(), &raw const maybe_ll);
            CreateArrayFromList(isolate, t_1.live(), NONE)
        }
    }
}

pub unsafe fn AvailableCollations(isolate: *mut Isolate) -> MaybeDirectHandle_JSArray {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut enumeration =
        unique_ptr_StringEnumeration::new_65b6(getKeywordValues(c"collation".as_ptr(), &raw mut status));
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    {
        rt::large_temp!(t_1, __Cr_function_fn_2cd9a);
        rt::large_temp!(t_2, __Cr_function_fn_42813);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_9c70e(
            t_1.p(),
            AvailableCollations_Lambda { _empty: 0 },
        );
        Intl::ToJSArray(
            isolate,
            t_1.live(),
            enumeration.get(),
            {
                __Cr_function_fn_42813::ctor_fn_void(t_2.p(), Some(Intl::RemoveCollation));
                t_2.live()
            },
            true,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableCollations_Lambda {
    pub _empty: u8,
}

impl AvailableCollations_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, value: *const i8) {
        string::ctor_0(ret, uloc_toUnicodeLocaleType_78(c"co".as_ptr(), value), rt::zeroed!(allocator_i8));
    }
}

pub unsafe fn VectorToJSArray(isolate: *mut Isolate, array: *const vector_string) -> MaybeDirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        vector_string::__Cr_size_const_b1cb9(array) as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let mut index: u32 = 0;
    for item in
        rt::each(vector_string::__Cr_begin_const_912fb(array).__i_, vector_string::__Cr_end_const_a4519(array).__i_)
    {
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked_string_view(
            factory as *mut FactoryBase_Factory,
            string::to_string_view(item),
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            fixed_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        index = index.wrapping_add(1);
    }
    MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
        factory,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(fixed_array),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceAvailableCurrencies {
    pub list_: vector_string,
}

impl ResourceAvailableCurrencies {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).list_ = vector_string::__Cr_new_5aa64();
        let mut status: UErrorCode = U_ZERO_ERROR;
        let uenum =
            ucurr_openISOCurrencies_78((UCURR_COMMON as i32 | UCURR_NON_DEPRECATED as i32) as u32, &raw mut status);
        let mut next: *const i8 = std::ptr::null::<i8>();
        while U_SUCCESS(status) != 0
            && !({
                next = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
                next
            })
            .is_null()
        {
            // Work around the issue that we do not support VEF currency code
            // in DisplayNames by not reporting it.
            if strcmp(next, c"VEF".as_ptr()) == 0 {
                continue;
            }
            Self::AddIfAvailable(this, next);
        }
        // Work around the issue that we do support the following currency codes
        // in DisplayNames but the ICU API is not reporting it.
        Self::AddIfAvailable(this, c"SVC".as_ptr());
        Self::AddIfAvailable(this, c"XDR".as_ptr());
        Self::AddIfAvailable(this, c"XSU".as_ptr());
        Self::AddIfAvailable(this, c"ZWL".as_ptr());
        sort___wrap_iter_string_ptr(
            vector_string::__Cr_begin_03773(&raw mut (*this).list_),
            vector_string::__Cr_end_a9b74(&raw mut (*this).list_),
        );
        uenum_close_78(uenum);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const vector_string { &raw const (*this).list_ }

    #[inline]
    pub unsafe fn AddIfAvailable(this: *mut Self, currency: *const i8) {
        rt::large!(code, UnicodeString);
        ctor_i8_ptr_i32_EInvariant(code, currency, -1, UnicodeString::kInvariant);
        let _code = rt::guard(code);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut len: i32 = 0;
        let result = ucurr_getName_78(
            getTerminatedBuffer(code),
            c"en".as_ptr(),
            UCURR_LONG_NAME,
            std::ptr::null_mut::<i8>(),
            &raw mut len,
            &raw mut status,
        );
        if U_SUCCESS(status) != 0 && u_strcmp_78(result, getTerminatedBuffer(code)) != 0 {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), currency, rt::zeroed!(allocator_i8));
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).list_, t_1.live());
            }
        }
    }
}

pub unsafe fn GetAvailableCurrencies() -> *const vector_string {
    ResourceAvailableCurrencies::Get(LazyInstanceImpl_7b35::Pointer(GetAvailableCurrencies_available_currencies.p()))
}

pub static GetAvailableCurrencies_available_currencies: rt::Global<LazyInstanceImpl_7b35> = rt::Global::zeroed();

pub unsafe fn AvailableCurrencies(isolate: *mut Isolate) -> MaybeDirectHandle_JSArray {
    VectorToJSArray(isolate, GetAvailableCurrencies())
}

pub unsafe fn AvailableNumberingSystems(isolate: *mut Isolate) -> MaybeDirectHandle_JSArray {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_65b6(getAvailableNames(&raw mut status));
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    // Need to filter out isAlgorithmic
    {
        rt::large_temp!(t_1, __Cr_function_fn_2cd9a);
        rt::large_temp!(t_2, __Cr_function_fn_42813);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_0c60b(
            t_1.p(),
            AvailableNumberingSystems_Lambda_2345 { _empty: 0 },
        );
        Intl::ToJSArray(
            isolate,
            t_1.live(),
            enumeration.get(),
            {
                __Cr_function_fn_42813::ctor_Lambda_void(t_2.p(), AvailableNumberingSystems_Lambda_2349 { _empty: 0 });
                t_2.live()
            },
            true,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableNumberingSystems_Lambda_2345 {
    pub _empty: u8,
}

impl AvailableNumberingSystems_Lambda_2345 {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, value: *const i8) {
        string::ctor_0(ret, uloc_toUnicodeLocaleType_78(c"nu".as_ptr(), value), rt::zeroed!(allocator_i8));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableNumberingSystems_Lambda_2349 {
    pub _empty: u8,
}

impl AvailableNumberingSystems_Lambda_2349 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const i8) -> bool {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut numbering_system = unique_ptr_NumberingSystem::new_default_delete_NumberingSystem_0(
            createInstanceByName(value, &raw mut status),
        );
        let _numbering_system = rt::guard(&raw mut numbering_system);
        // Skip algorithmic one since chrome filter out the resource.
        U_FAILURE(status) != 0 || isAlgorithmic(numbering_system.op_arrow()) != 0
    }
}

pub unsafe fn AvailableTimeZones(isolate: *mut Isolate) -> MaybeDirectHandle_JSArray {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_65b6(createTimeZoneIDEnumeration(
        UCAL_ZONE_TYPE_CANONICAL_LOCATION,
        std::ptr::null::<i8>(),
        std::ptr::null::<i32>(),
        &raw mut status,
    ));
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError).op_deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
    }
    Intl::ToJSArray(
        isolate,
        &mut rt::scoped(__Cr_function_fn_2cd9a::new(std::ptr::null_mut::<rt::c_void>())).0,
        enumeration.get(),
        &mut rt::scoped(__Cr_function_fn_42813::new(std::ptr::null_mut::<rt::c_void>())).0,
        true,
    )
}

pub unsafe fn AvailableUnits(isolate: *mut Isolate) -> MaybeDirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let mut sanctioned = rt::room!(set_string);
    Intl::SanctionedSimpleUnits(&raw mut sanctioned);
    let _sanctioned = rt::guard(&raw mut sanctioned);
    let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        set_string::__Cr_size_const_9580b(&raw const sanctioned) as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let mut index: u32 = 0;
    let mut begin_1 = set_string::__Cr_begin_f4fa9(&raw mut sanctioned);
    let end_1 = set_string::__Cr_end_8883c(&raw mut sanctioned);
    while op_ne___tree_const_iterator_string_3d7e_ref(begin_1, end_1) {
        let item: *const string = __tree_const_iterator_string_3d7e::__Cr_op_deref_const_c6700(&raw const begin_1);
        let str_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked_string_view(
            factory as *mut FactoryBase_Factory,
            string::to_string_view(item),
            allocation_type::kYoung,
        ));
        TaggedArrayBase_FixedArray_Object::set(
            fixed_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(str_.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        index = index.wrapping_add(1);
        __tree_const_iterator_string_3d7e::__Cr_op_inc_f5837(&raw mut begin_1);
    }
    MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
        factory,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(fixed_array),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ))
}

impl Intl {
    // ecma-402 https://tc39.es/ecma262/#sec-intl.supportedvaluesof
    pub unsafe fn SupportedValuesOf(isolate: *mut Isolate, key_obj: DirectHandle_Object) -> MaybeDirectHandle_JSArray {
        let factory = Isolate::factory(isolate);
        // 1. 1. Let key be ? ToString(key).
        let mut key_str = DirectHandle_String_::new();
        if !Object::ToString_Object_DirectHandle(isolate, key_obj).To_String_(&raw mut key_str) {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        // 2. If key is "calendar", then
        if String_::Equals(
            FactoryBase_Factory::calendar_string(factory as *mut FactoryBase_Factory).op_arrow().op_arrow()
                as *const String_,
            key_str.op_deref(),
        ) {
            // a. Let list be ! AvailableCalendars( ).
            return Self::AvailableCalendars(isolate);
        }
        // 3. Else if key is "collation", then
        if String_::Equals(
            FactoryBase_Factory::collation_string(factory as *mut FactoryBase_Factory).op_arrow().op_arrow()
                as *const String_,
            key_str.op_deref(),
        ) {
            // a. Let list be ! AvailableCollations( ).
            return AvailableCollations(isolate);
        }
        // 4. Else if key is "currency", then
        if String_::Equals(
            FactoryBase_Factory::currency_string(factory as *mut FactoryBase_Factory).op_arrow().op_arrow()
                as *const String_,
            key_str.op_deref(),
        ) {
            // a. Let list be ! AvailableCurrencies( ).
            return AvailableCurrencies(isolate);
        }
        // 5. Else if key is "numberingSystem", then
        if String_::Equals(
            FactoryBase_Factory::numberingSystem_string(factory as *mut FactoryBase_Factory).op_arrow().op_arrow()
                as *const String_,
            key_str.op_deref(),
        ) {
            // a. Let list be ! AvailableNumberingSystems( ).
            return AvailableNumberingSystems(isolate);
        }
        // 6. Else if key is "timeZone", then
        if String_::Equals(
            FactoryBase_Factory::timeZone_string(factory as *mut FactoryBase_Factory).op_arrow().op_arrow()
                as *const String_,
            key_str.op_deref(),
        ) {
            // a. Let list be ! AvailableTimeZones( ).
            return AvailableTimeZones(isolate);
        }
        // 7. Else if key is "unit", then
        if String_::Equals(
            FactoryBase_Factory::unit_string(factory as *mut FactoryBase_Factory).op_arrow().op_arrow()
                as *const String_,
            key_str.op_deref(),
        ) {
            // a. Let list be ! AvailableUnits( ).
            return AvailableUnits(isolate);
        }
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String__3742(
                    Isolate::factory(isolate__),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars_4(
                        factory,
                        c"key".as_ptr() as *const [i8; 4],
                        allocation_type::kYoung,
                    ),
                    key_str,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe)
    }

    // ECMA 402 Intl.*.supportedLocalesOf
    pub unsafe fn SupportedLocalesOf(
        isolate: *mut Isolate,
        method_name: *const i8,
        available_locales: *const set_string,
        locales: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSObject {
        // Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut requested_locales = rt::room!(Maybe_vector_string);
        Self::CanonicalizeLocaleList(&raw mut requested_locales, isolate, locales, false);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const requested_locales) {
            return MaybeDirectHandle_JSObject::new();
        }
        // Return ? SupportedLocales(availableLocales, requestedLocales, options).
        {
            rt::temp!(t_1, vector_string);
            Maybe_vector_string::FromJust(t_1.p(), &raw const requested_locales);
            SupportedLocales(isolate, method_name, available_locales, t_1.live(), options)
        }
    }
}

pub unsafe fn IsValidExtension_Calendar(locale: *const Locale, key: *const i8, value: *const string) -> bool {
    let legacy_type = uloc_toLegacyType_78(key, string::c_str(value));
    if legacy_type.is_null() {
        return false;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut enumeration: unique_ptr_StringEnumeration = {
        rt::large_temp!(t_1, Locale);
        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
            t_1.p(),
            getBaseName(locale),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        unique_ptr_StringEnumeration::new_65b6(
            icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_3051f(
                key,
                t_1.live(),
                false as i8,
                &raw mut status,
            ),
        )
    };
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        return false;
    }
    let mut length: i32 = 0;
    let this_2 = enumeration.op_arrow();
    let mut item: *const i8 =
        ((**(this_2 as *const *const StringEnumeration_vtable)).next)(this_2, &raw mut length, &raw mut status);
    while U_SUCCESS(status) != 0 && !item.is_null() {
        if strcmp(legacy_type, item) == 0 {
            return true;
        }
        let this_3 = enumeration.op_arrow();
        item = ((**(this_3 as *const *const StringEnumeration_vtable)).next)(this_3, &raw mut length, &raw mut status);
    }
    false
}

pub unsafe fn IsValidExtension_Collator(locale: *const Locale, key: *const i8, value: *const string) -> bool {
    let legacy_type = uloc_toLegacyType_78(key, string::c_str(value));
    if legacy_type.is_null() {
        return false;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut enumeration: unique_ptr_StringEnumeration = {
        rt::large_temp!(t_1, Locale);
        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
            t_1.p(),
            getBaseName(locale),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        unique_ptr_StringEnumeration::new_65b6(
            icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3(
                key,
                t_1.live(),
                false as i8,
                &raw mut status,
            ),
        )
    };
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        return false;
    }
    let mut length: i32 = 0;
    let this_2 = enumeration.op_arrow();
    let mut item: *const i8 =
        ((**(this_2 as *const *const StringEnumeration_vtable)).next)(this_2, &raw mut length, &raw mut status);
    while U_SUCCESS(status) != 0 && !item.is_null() {
        if strcmp(legacy_type, item) == 0 {
            return true;
        }
        let this_3 = enumeration.op_arrow();
        item = ((**(this_3 as *const *const StringEnumeration_vtable)).next)(this_3, &raw mut length, &raw mut status);
    }
    false
}

impl Intl {
    pub unsafe fn IsValidCollation(locale: *const Locale, value: *const string) -> bool {
        let mut invalid_values = rt::room!(set_string);
        {
            rt::temp!(t_1, [string; 2]);
            let a_2 = t_1.p() as *mut string;
            string::ctor_0(a_2, c"standard".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(1), c"search".as_ptr(), rt::zeroed!(allocator_i8));
            set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                &raw mut invalid_values,
                initializer_list_string { __begin_: t_1.live() as *const string, __size_: 2 },
                rt::zeroed!(less_string),
            );
        }
        let _invalid_values = rt::guard(&raw mut invalid_values);
        if op_ne___tree_const_iterator_string_3d7e_ref(
            set_string::find(&raw mut invalid_values, value),
            set_string::__Cr_end_8883c(&raw mut invalid_values),
        ) {
            return false;
        }
        IsValidExtension_Collator(locale, c"collation".as_ptr(), value)
    }

    pub unsafe fn IsWellFormedCalendar(value: string_view) -> bool { JSLocale::Is38AlphaNumList(value) }

    // https://tc39.es/ecma402/#sec-iswellformedcurrencycode
    pub unsafe fn IsWellFormedCurrency(currency: string_view) -> bool { JSLocale::Is3Alpha(currency) }

    pub unsafe fn IsValidCalendar(locale: *const Locale, value: *const string) -> bool {
        IsValidExtension_Calendar(locale, c"calendar".as_ptr(), value)
    }

    pub unsafe fn IsValidNumberingSystem(value: *const string) -> bool {
        let mut invalid_values = rt::room!(set_string);
        {
            rt::temp!(t_1, [string; 3]);
            let a_2 = t_1.p() as *mut string;
            string::ctor_0(a_2, c"native".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(1), c"traditio".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(2), c"finance".as_ptr(), rt::zeroed!(allocator_i8));
            set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                &raw mut invalid_values,
                initializer_list_string { __begin_: t_1.live() as *const string, __size_: 3 },
                rt::zeroed!(less_string),
            );
        }
        let _invalid_values = rt::guard(&raw mut invalid_values);
        if op_ne___tree_const_iterator_string_3d7e_ref(
            set_string::find(&raw mut invalid_values, value),
            set_string::__Cr_end_8883c(&raw mut invalid_values),
        ) {
            return false;
        }
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut numbering_system = unique_ptr_NumberingSystem::new_default_delete_NumberingSystem_0(
            createInstanceByName(string::c_str(value), &raw mut status),
        );
        let _numbering_system = rt::guard(&raw mut numbering_system);
        U_SUCCESS(status) != 0
            && !op_eq_NumberingSystem_c742(numbering_system, std::ptr::null_mut::<rt::c_void>())
            && isAlgorithmic(numbering_system.op_arrow()) == 0
    }
}

pub unsafe fn IsWellFormedNumberingSystem(value: *const string) -> bool {
    JSLocale::Is38AlphaNumList(string::to_string_view(value))
}

pub unsafe fn LookupAndValidateUnicodeExtensions(
    ret: *mut map_string_string,
    icu_locale: *mut Locale,
    relevant_keys: *const set_string,
) {
    map_string_string::__Cr_ctor_fa1d5(ret);
    let _extensions = rt::guard(ret);
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(builder, LocaleBuilder);
    icu_78_ctor_00728(builder);
    let _builder = rt::guard(builder);
    clearExtensions(setLocale(builder, icu_locale));
    let mut keywords = unique_ptr_StringEnumeration::new_65b6(createKeywords(icu_locale, &raw mut status));
    let _keywords = rt::guard(&raw mut keywords);
    if U_FAILURE(status) != 0 {
        _extensions.forget();
        return;
    }
    if !keywords.to_bool() {
        _extensions.forget();
        return;
    }
    rt::large!(value, [i8; 158]);
    let mut length: i32 = 0;
    status = U_ZERO_ERROR;
    let this_1 = keywords.op_arrow();
    let mut keyword: *const i8 =
        ((**(this_1 as *const *const StringEnumeration_vtable)).next)(this_1, &raw mut length, &raw mut status);
    while !keyword.is_null() {
        'next: {
            // Ignore failures in ICU and skip to the next keyword.
            //
            // This is fine.™
            if U_FAILURE(status) != 0 {
                status = U_ZERO_ERROR;
                break 'next;
            }
            let value_len = getKeywordValue(icu_locale, keyword, value as *mut i8, 157, &raw mut status);
            // Ignore failures in ICU and skip to the next keyword.
            //
            // This is fine.™
            if U_FAILURE(status) != 0 {
                status = U_ZERO_ERROR;
                break 'next;
            }
            // Ensure the `value` is null-terminated even when the `status` is
            // `U_STRING_NOT_TERMINATED_WARNING`.
            *(value as *mut i8).offset(value_len as isize) = 0;
            let bcp47_key = uloc_toUnicodeLocaleKey_78(keyword);
            if !bcp47_key.is_null()
                && op_ne___tree_const_iterator_string_3d7e_ref(
                    set_string::find_const_i8_ptr_less_string_0_const(relevant_keys, &raw const bcp47_key),
                    set_string::__Cr_end_const_45ed6(relevant_keys),
                )
            {
                let mut bcp47_value = uloc_toUnicodeLocaleType_78(bcp47_key, value as *const i8);
                let mut is_valid_value: bool = false;
                // 8.h.ii.1.a If keyLocaleData contains requestedValue, then
                if strcmp(c"ca".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t_2, string);
                        string::ctor_0(t_2.p(), bcp47_value, rt::zeroed!(allocator_i8));
                        is_valid_value = Intl::IsValidCalendar(icu_locale, t_2.live());
                    }
                } else if strcmp(c"co".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t_3, string);
                        string::ctor_0(t_3.p(), bcp47_value, rt::zeroed!(allocator_i8));
                        is_valid_value = Intl::IsValidCollation(icu_locale, t_3.live());
                    }
                } else if strcmp(c"hc".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
                    let mut valid_values = rt::room!(set_string);
                    {
                        rt::temp!(t_4, [string; 4]);
                        let a_5 = t_4.p() as *mut string;
                        string::ctor_0(a_5, c"h11".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_5.add(1), c"h12".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_5.add(2), c"h23".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_5.add(3), c"h24".as_ptr(), rt::zeroed!(allocator_i8));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            &raw mut valid_values,
                            initializer_list_string { __begin_: t_4.live() as *const string, __size_: 4 },
                            rt::zeroed!(less_string),
                        );
                    }
                    let _valid_values = rt::guard(&raw mut valid_values);
                    is_valid_value = op_ne___tree_const_iterator_string_3d7e_ref(
                        set_string::find_const_i8_ptr_less_string_0(&raw mut valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_8883c(&raw mut valid_values),
                    );
                } else if strcmp(c"lb".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/segmentation.xml
                    let mut valid_values = rt::room!(set_string);
                    {
                        rt::temp!(t_6, [string; 3]);
                        let a_7 = t_6.p() as *mut string;
                        string::ctor_0(a_7, c"strict".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(1), c"normal".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(2), c"loose".as_ptr(), rt::zeroed!(allocator_i8));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            &raw mut valid_values,
                            initializer_list_string { __begin_: t_6.live() as *const string, __size_: 3 },
                            rt::zeroed!(less_string),
                        );
                    }
                    let _valid_values_2 = rt::guard(&raw mut valid_values);
                    is_valid_value = op_ne___tree_const_iterator_string_3d7e_ref(
                        set_string::find_const_i8_ptr_less_string_0(&raw mut valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_8883c(&raw mut valid_values),
                    );
                } else if strcmp(c"kn".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    let mut valid_values = rt::room!(set_string);
                    {
                        rt::temp!(t_8, [string; 2]);
                        let a_9 = t_8.p() as *mut string;
                        string::ctor_0(a_9, c"true".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_9.add(1), c"false".as_ptr(), rt::zeroed!(allocator_i8));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            &raw mut valid_values,
                            initializer_list_string { __begin_: t_8.live() as *const string, __size_: 2 },
                            rt::zeroed!(less_string),
                        );
                    }
                    let _valid_values_3 = rt::guard(&raw mut valid_values);
                    is_valid_value = op_ne___tree_const_iterator_string_3d7e_ref(
                        set_string::find_const_i8_ptr_less_string_0(&raw mut valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_8883c(&raw mut valid_values),
                    );
                } else if strcmp(c"kf".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    let mut valid_values = rt::room!(set_string);
                    {
                        rt::temp!(t_10, [string; 3]);
                        let a_11 = t_10.p() as *mut string;
                        string::ctor_0(a_11, c"upper".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_11.add(1), c"lower".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_11.add(2), c"false".as_ptr(), rt::zeroed!(allocator_i8));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            &raw mut valid_values,
                            initializer_list_string { __begin_: t_10.live() as *const string, __size_: 3 },
                            rt::zeroed!(less_string),
                        );
                    }
                    let _valid_values_4 = rt::guard(&raw mut valid_values);
                    is_valid_value = op_ne___tree_const_iterator_string_3d7e_ref(
                        set_string::find_const_i8_ptr_less_string_0(&raw mut valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_8883c(&raw mut valid_values),
                    );
                } else if strcmp(c"nu".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t_12, string);
                        string::ctor_0(t_12.p(), bcp47_value, rt::zeroed!(allocator_i8));
                        is_valid_value = Intl::IsValidNumberingSystem(t_12.live());
                    }
                }
                if is_valid_value {
                    {
                        rt::temp!(t_13, pair_string_string);
                        pair_string_string::ctor_i8_ptr_ref_i8_ptr_ref_0(t_13.p(), bcp47_key, &raw mut bcp47_value);
                        map_string_string::insert_pair_string_string_0(ret, t_13.live())
                    };
                    setUnicodeLocaleKeyword(
                        builder,
                        {
                            let mut v_14 = rt::room!(StringPiece);
                            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_14, bcp47_key);
                            v_14
                        },
                        {
                            let mut v_15 = rt::room!(StringPiece);
                            icu_78_ctor_i8_ptr_0e3bd(&raw mut v_15, bcp47_value);
                            v_15
                        },
                    );
                }
            }
        }
        let this_16 = keywords.op_arrow();
        keyword =
            ((**(this_16 as *const *const StringEnumeration_vtable)).next)(this_16, &raw mut length, &raw mut status);
    }
    status = U_ZERO_ERROR;
    {
        rt::large_temp!(t_17, Locale);
        build(t_17.p(), builder, &raw mut status);
        icu_78_op_assign_Locale_ref_b9a73(icu_locale, t_17.live())
    };
    _extensions.forget();
}

// https://tc39.es/ecma402/#sec-lookupmatcher
pub unsafe fn LookupMatcher(
    ret: *mut string,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    // 1. Let result be a new Record.
    let mut result = rt::room!(string);
    string::ctor(&raw mut result);
    let _result = rt::guard(&raw mut result);
    // 2. For each element locale of requestedLocales in List order, do
    for locale in rt::each(
        vector_string::__Cr_begin_const_912fb(requested_locales).__i_,
        vector_string::__Cr_end_const_a4519(requested_locales).__i_,
    ) {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        let mut parsed_locale = rt::room!(ParsedLocale);
        ParseBCP47Locale(&raw mut parsed_locale, string::to_string_view(locale));
        let _parsed_locale = rt::guard(&raw mut parsed_locale);
        // 2. b. Let availableLocale be
        //       BestAvailableLocale(availableLocales, noExtensionsLocale).
        {
            rt::temp!(t_1, string);
            string::__Cr_ctor_string_ref_c350e(t_1.p(), &raw mut parsed_locale.no_extensions_locale);
            BestAvailableLocale(ret, available_locales, t_1.live());
        }
        let _available_locale = rt::guard(ret);
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !string::empty(ret) {
            // Note: The following steps are not performed here because we
            // can use ICU to parse the unicode locale extension sequence
            // as part of Intl::ResolveLocale.
            //
            // There's no need to separate the unicode locale extensions
            // right here. Instead just return the available locale with the
            // extensions.
            //
            // 2. c. i. Set result.[[locale]] to availableLocale.
            // 2. c. ii. If locale and noExtensionsLocale are not the same
            // String value, then
            // 2. c. ii. 1. Let extension be the String value consisting of
            // the first substring of locale that is a Unicode locale
            // extension sequence.
            // 2. c. ii. 2. Set result.[[extension]] to extension.
            // 2. c. iii. Return result.
            string::append_string_view_0(ret, parsed_locale.extension);
            _available_locale.forget();
            return;
        }
    }
    // 3. Let defLocale be DefaultLocale();
    // 4. Set result.[[locale]] to defLocale.
    // 5. Return result.
    string::__Cr_ctor_string_ref_366d5(ret, Isolate::DefaultLocale(isolate));
}

impl Intl {
    // This function doesn't correspond exactly with the spec. Instead
    // we use ICU to do all the string manipulations that the spec
    // performs.
    //
    // The spec uses this function to normalize values for various
    // relevant extension keys (such as disallowing "search" for
    // collation). Instead of doing this here, we let the callers of
    // this method perform such normalization.
    //
    // https://tc39.es/ecma402/#sec-resolvelocale
    pub unsafe fn ResolveLocale(
        ret: *mut Maybe_ResolvedLocale,
        isolate: *mut Isolate,
        available_locales: *const set_string,
        requested_locales: *const vector_string,
        matcher: Intl_MatcherOption,
        relevant_extension_keys: *const set_string,
    ) {
        let mut locale = rt::room!(string);
        string::ctor(&raw mut locale);
        let _locale = rt::guard(&raw mut locale);
        if matcher == intl_matcher_option::kBestFit && (*v8_flags.p()).harmony_intl_best_fit_matcher.to_bool() {
            {
                rt::temp!(t_1, string);
                BestFitMatcher(t_1.p(), isolate, available_locales, requested_locales);
                string::__Cr_op_assign_string_ref_7549b(&raw mut locale, t_1.live())
            };
        } else {
            {
                rt::temp!(t_2, string);
                LookupMatcher(t_2.p(), isolate, available_locales, requested_locales);
                string::__Cr_op_assign_string_ref_7549b(&raw mut locale, t_2.live())
            };
        }
        rt::large!(maybe_icu_locale, Maybe_Locale);
        CreateICULocale(maybe_icu_locale, &raw const locale);
        let _maybe_icu_locale = rt::guard(maybe_icu_locale);
        if Maybe_Locale::IsEmpty(maybe_icu_locale) {
            Nothing_ResolvedLocale(ret);
            return;
        }
        rt::large!(icu_locale, Locale);
        Maybe_Locale::FromJust(icu_locale, maybe_icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        let mut extensions = rt::room!(map_string_string);
        LookupAndValidateUnicodeExtensions(&raw mut extensions, icu_locale, relevant_extension_keys);
        let _extensions = rt::guard(&raw mut extensions);
        let mut canonicalized_locale = rt::room!(string);
        {
            rt::temp!(t_3, Maybe_string);
            Self::ToLanguageTag(t_3.p(), icu_locale);
            Maybe_string::FromJust(&raw mut canonicalized_locale, t_3.live());
        }
        let _canonicalized_locale = rt::guard(&raw mut canonicalized_locale);
        {
            rt::large_temp!(t_4, Intl_ResolvedLocale);
            let v_5 = t_4.p();
            string::__Cr_ctor_string_ref_366d5(&raw mut (*v_5).locale, &raw const canonicalized_locale);
            icu_78_ctor_Locale_ref_4c688(&raw mut (*v_5).icu_locale, icu_locale);
            map_string_string::__Cr_ctor_map_string_string_ref_33e9a(&raw mut (*v_5).extensions, &raw const extensions);
            Just_ResolvedLocale(ret, t_4.live());
        }
    }

    // https://tc39.es/ecma262/#sec-string.prototype.normalize
    pub unsafe fn Normalize(
        isolate: *mut Isolate,
        mut string: DirectHandle_String_,
        form_input: DirectHandle_Object,
    ) -> MaybeDirectHandle_String_ {
        let mut form_name = std::ptr::null::<i8>();
        let mut form_mode: UNormalization2Mode = 0;
        if IsUndefined(form_input.op_deref()) {
            // default is FNC
            form_name = c"nfc".as_ptr();
            form_mode = UNORM2_COMPOSE;
        } else {
            let mut form = DirectHandle_String_::new();
            if !Object::ToString_Object_DirectHandle(isolate, form_input).To_String_(&raw mut form) {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::NFC_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
            ) {
                form_name = c"nfc".as_ptr();
                form_mode = UNORM2_COMPOSE;
            } else if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::NFD_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
            ) {
                form_name = c"nfc".as_ptr();
                form_mode = UNORM2_DECOMPOSE;
            } else if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::NFKC_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
            ) {
                form_name = c"nfkc".as_ptr();
                form_mode = UNORM2_COMPOSE;
            } else if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::NFKD_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
            ) {
                form_name = c"nfkc".as_ptr();
                form_mode = UNORM2_DECOMPOSE;
            } else {
                let valid_forms = DirectHandle_String_::new_String_(Factory::NewStringFromStaticChars_21(
                    Isolate::factory(isolate),
                    c"NFC, NFD, NFKC, NFKD".as_ptr() as *const [i8; 21],
                    allocation_type::kYoung,
                ));
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_DirectHandle_String_(
                            Isolate::factory(isolate__),
                            message_template::kNormalizationForm,
                            valid_forms,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
        }
        let length = to_icu_length(String_::length(string.op_arrow().op_arrow().op_arrow()));
        string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        rt::large!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let _sap = rt::scoped(__Cr_unique_ptr_u16_array_96984::new_default_delete_u16_array_0());
        let mut status: UErrorCode = U_ZERO_ERROR;
        rt::large!(input, UnicodeString);
        Self::ToICUUnicodeString(input, isolate, string, 0);
        let _input = rt::guard(input);
        // Getting a singleton. Should not free it.
        let normalizer = getInstance(std::ptr::null::<i8>(), form_name, form_mode, &raw mut status);
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        let normalized_prefix_length: i32 = ((**(normalizer as *const *const Normalizer2_vtable)).spanQuickCheckYes)(
            normalizer,
            input,
            &raw mut status,
        );
        // Quick return if the input is already normalized.
        if length == normalized_prefix_length {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(string);
        }
        rt::large!(unnormalized, UnicodeString);
        tempSubString(unnormalized, input, normalized_prefix_length, i32::MAX);
        let _unnormalized = rt::guard(unnormalized);
        // Read-only alias of the normalized prefix.
        setTo(
            result,
            false as i8,
            &mut rt::scoped(ConstChar16Ptr::new(UnicodeString::getBuffer(input))).0,
            normalized_prefix_length,
        );
        // copy-on-write; normalize the suffix and append to |result|.
        ((**(normalizer as *const *const Normalizer2_vtable)).normalizeSecondAndAppend)(
            normalizer,
            result,
            unnormalized,
            &raw mut status,
        );
        if U_FAILURE(status) != 0 {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Self::ToString(isolate, result))
    }
}

// ICUTimezoneCache calls out to ICU for TimezoneCache
// functionality in a straightforward way.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICUTimezoneCache_vtable {
    pub LocalTimezone: unsafe fn(*mut ICUTimezoneCache, f64) -> *const i8,
    pub DaylightSavingsOffset: unsafe fn(*mut ICUTimezoneCache, f64) -> f64,
    pub LocalTimeOffset: unsafe fn(*mut ICUTimezoneCache, f64, bool) -> f64,
    pub Clear: unsafe fn(*mut ICUTimezoneCache, TimezoneCache_TimeZoneDetection),
    pub destroy: unsafe fn(*mut ICUTimezoneCache),
    pub delete: unsafe fn(*mut ICUTimezoneCache),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICUTimezoneCache {
    pub base: TimezoneCache,
    pub timezone_: *mut TimeZone,
    pub timezone_name_: string,
    pub dst_timezone_name_: string,
}

pub static ICUTimezoneCache_VTABLE: rt::Const<(rt::VTable<ICUTimezoneCache_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICUTimezoneCache_vtable {
        LocalTimezone: ICUTimezoneCache::LocalTimezone,
        DaylightSavingsOffset: ICUTimezoneCache::DaylightSavingsOffset,
        LocalTimeOffset: ICUTimezoneCache::LocalTimeOffset,
        Clear: ICUTimezoneCache::Clear,
        destroy: ICUTimezoneCache::dtor,
        delete: |p0| unsafe {
            ICUTimezoneCache::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ICUTimezoneCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut TimezoneCache) = TimezoneCache::new();
        (*this).base.vptr = &raw const ICUTimezoneCache_VTABLE.0.0.slots as *const rt::Table;
        (*this).timezone_ = std::ptr::null_mut::<TimeZone>();
        string::ctor(&raw mut (*this).timezone_name_);
        string::ctor(&raw mut (*this).dst_timezone_name_);
        Self::Clear(this, timezone_cache_time_zone_detection::kSkip);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ICUTimezoneCache_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this, timezone_cache_time_zone_detection::kSkip);
        string::dtor(&raw mut (*this).dst_timezone_name_);
        string::dtor(&raw mut (*this).timezone_name_);
        TimezoneCache::dtor(this as *mut TimezoneCache);
    }

    pub unsafe fn LocalTimezone(this: *mut Self, time_ms: f64) -> *const i8 {
        let is_dst: bool = Self::DaylightSavingsOffset(this, time_ms) != 0.0;
        let name: *mut string =
            if is_dst { &raw mut (*this).dst_timezone_name_ } else { &raw mut (*this).timezone_name_ };
        if string::empty(name) {
            rt::large!(result, UnicodeString);
            UnicodeString::ctor(result);
            let _result = rt::guard(result);
            getDisplayName(Self::GetTimeZone(this), is_dst as i8, TimeZone::LONG, result);
            UnicodeString::op_add_assign(result, 0);
            let mut byte_sink = StringByteSink_string::new(name);
            let _byte_sink = rt::guard(&raw mut byte_sink);
            toUTF8(result, &raw mut byte_sink.base);
        }
        string::c_str(name)
    }

    pub unsafe fn GetTimeZone(this: *mut Self) -> *mut TimeZone {
        if (*this).timezone_.is_null() {
            (*this).timezone_ = createDefault();
        }
        (*this).timezone_
    }

    pub unsafe fn GetOffsets(
        this: *mut Self,
        time_ms: f64,
        is_utc: bool,
        raw_offset: *mut i32,
        dst_offset: *mut i32,
    ) -> bool {
        let mut status: UErrorCode = U_ZERO_ERROR;
        if is_utc {
            let this_1 = Self::GetTimeZone(this) as *const TimeZone;
            ((**(this_1 as *const *const TimeZone_vtable)).getOffset_3)(
                this_1,
                time_ms,
                false as i8,
                raw_offset,
                dst_offset,
                &raw mut status,
            );
        } else {
            // Note that casting TimeZone to BasicTimeZone is safe because we know that
            // icu::TimeZone used here is a BasicTimeZone.
            let this_2 = Self::GetTimeZone(this) as *const BasicTimeZone;
            ((**(this_2 as *const *const BasicTimeZone_vtable)).getOffsetFromLocal)(
                this_2,
                time_ms,
                UCAL_TZ_LOCAL_FORMER,
                UCAL_TZ_LOCAL_FORMER,
                raw_offset,
                dst_offset,
                &raw mut status,
            );
        }
        U_SUCCESS(status) != 0
    }

    pub unsafe fn DaylightSavingsOffset(this: *mut Self, time_ms: f64) -> f64 {
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        if !Self::GetOffsets(this, time_ms, true, &raw mut raw_offset, &raw mut dst_offset) {
            return 0.0;
        }
        dst_offset as f64
    }

    pub unsafe fn LocalTimeOffset(this: *mut Self, time_ms: f64, is_utc: bool) -> f64 {
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        if !Self::GetOffsets(this, time_ms, is_utc, &raw mut raw_offset, &raw mut dst_offset) {
            return 0.0;
        }
        raw_offset.wrapping_add(dst_offset) as f64
    }

    pub unsafe fn Clear(this: *mut Self, time_zone_detection: TimezoneCache_TimeZoneDetection) {
        if !(*this).timezone_.is_null() {
            ((**((*this).timezone_ as *const *const TimeZone_vtable)).delete)((*this).timezone_);
        }
        (*this).timezone_ = std::ptr::null_mut::<TimeZone>();
        string::clear(&raw mut (*this).timezone_name_);
        string::clear(&raw mut (*this).dst_timezone_name_);
        if time_zone_detection == timezone_cache_time_zone_detection::kRedetect {
            adoptDefault(detectHostTimeZone());
        }
    }
}

impl Intl {
    pub unsafe fn CreateTimeZoneCache() -> *mut TimezoneCache {
        if (*v8_flags.p()).icu_timezone_data.to_bool() {
            let p_1 = rt::operator_new(size_of::<ICUTimezoneCache>()) as *mut ICUTimezoneCache;
            ICUTimezoneCache::ctor(p_1);
            p_1 as *mut TimezoneCache
        } else {
            OS::CreateTimezoneCache()
        }
    }

    pub unsafe fn GetLocaleMatcher(
        isolate: *mut Isolate,
        options: DirectHandle_JSReceiver,
        method_name: *const i8,
    ) -> Maybe_MatcherOption {
        GetStringOption_MatcherOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::localeMatcher_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            method_name,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"best fit".as_ptr(), __size_: 8 },
                string_view { __data_: c"lookup".as_ptr(), __size_: 6 },
            ])),
            span_const_MatcherOption::new_MatcherOption_2(&array_MatcherOption_2 {
                __elems_: [intl_matcher_option::kBestFit, intl_matcher_option::kLookup],
            }),
            optional_MatcherOption::new_MatcherOption_0(intl_matcher_option::kBestFit),
        )
    }

    pub unsafe fn GetNumberingSystem_Isolate_ptr(
        isolate: *mut Isolate,
        options: DirectHandle_JSReceiver,
        method_name: *const i8,
        result: *mut string,
    ) -> Maybe_bool {
        let mut output = DirectHandle_String_::new();
        let maybe = GetStringOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::numberingSystem_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            method_name,
            &raw mut output,
        );
        if maybe.IsEmpty() {
            return Nothing_bool();
        }
        if Maybe_bool::FromJust_const(&raw const maybe) {
            {
                rt::temp!(t_1, string);
                String_::ToStdString(t_1.p(), output.op_arrow().op_arrow().op_arrow());
                string::__Cr_op_assign_string_ref_7549b(result, t_1.live())
            };
            if !IsWellFormedNumberingSystem(result) {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_b341(
                            Isolate::factory(isolate__),
                            message_template::kInvalid,
                            FactoryBase_Factory::numberingSystem_string(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory
                            ),
                            output,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
            return Just_bool_148(true);
        }
        Just_bool_148(false)
    }

    pub unsafe fn GetAvailableLocales() -> *const set_string {
        Intl_AvailableLocales::Get(LazyInstanceImpl_AvailableLocales_56a3::Pointer(
            Intl_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static Intl_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_AvailableLocales_56a3> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCalendar {
    pub _empty: u8,
}

impl CheckCalendar {
    #[inline]
    pub unsafe fn key() -> *const i8 { c"calendar".as_ptr() }

    #[inline]
    pub unsafe fn path() -> *const i8 { std::ptr::null::<i8>() }
}

impl Intl {
    pub unsafe fn GetAvailableLocalesForDateFormat() -> *const set_string {
        internal_Intl_AvailableLocales_CheckCalendar_ac9fb::Get(LazyInstanceImpl_cbaa::Pointer(
            Intl_GetAvailableLocalesForDateFormat_available_locales.p(),
        ))
    }
}

pub static Intl_GetAvailableLocalesForDateFormat_available_locales: rt::Global<LazyInstanceImpl_cbaa> =
    rt::Global::zeroed();

pub const kInfinityChar: u16 = 0x221e;

impl Intl {
    pub unsafe fn NumberFieldToType(
        isolate: *mut Isolate,
        part: *const NumberFormatSpan,
        text: *const UnicodeString,
        is_nan: bool,
    ) -> DirectHandle_String_ {
        match (*part).field_id as UNumberFormatFields {
            UNUM_INTEGER_FIELD => {
                if is_nan {
                    return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::nan_string(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                }
                if {
                    rt::large_temp!(t_1, UnicodeString);
                    rt::large_temp!(t_2, UnicodeString);
                    UnicodeString::charAt(text, (*part).begin_pos) == kInfinityChar
                        || ((*part).end_pos.wrapping_sub((*part).begin_pos) == 3
                            && UnicodeString::op_eq(
                                {
                                    tempSubString(t_1.p(), text, (*part).begin_pos, 3);
                                    t_1.live()
                                },
                                {
                                    icu_78_ctor_i8_ptr_e511e(t_2.p(), c"INF".as_ptr());
                                    t_2.live()
                                },
                            ))
                } {
                    return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::infinity_string(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                }
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::integer_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory))
            }
            UNUM_FRACTION_FIELD => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::fraction_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            UNUM_DECIMAL_SEPARATOR_FIELD => DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::decimal_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            UNUM_GROUPING_SEPARATOR_FIELD => DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::group_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            UNUM_CURRENCY_FIELD => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::currency_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            UNUM_PERCENT_FIELD => DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::percentSign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            UNUM_SIGN_FIELD => DirectHandle_String_::new_InternalizedString(
                if UnicodeString::charAt(text, (*part).begin_pos) == b'+' as u16 {
                    FactoryBase_Factory::plusSign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                } else {
                    FactoryBase_Factory::minusSign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                },
            ),
            UNUM_EXPONENT_SYMBOL_FIELD => DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::exponentSeparator_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            UNUM_EXPONENT_SIGN_FIELD => DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::exponentMinusSign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            UNUM_EXPONENT_FIELD => DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::exponentInteger_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            UNUM_PERMILL_FIELD => rt::fatal!(V8_Fatal, c"unreachable code"),
            UNUM_COMPACT_FIELD => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::compact_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            UNUM_MEASURE_UNIT_FIELD => DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::unit_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            UNUM_APPROXIMATELY_SIGN_FIELD => DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::approximatelySign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    // A helper function to convert the FormattedValue for several Intl objects.
    pub unsafe fn FormattedToString(
        isolate: *mut Isolate,
        formatted: *const FormattedValue,
    ) -> MaybeDirectHandle_String_ {
        let mut status: UErrorCode = U_ZERO_ERROR;
        rt::large!(result, UnicodeString);
        ((**(formatted as *const *const FormattedValue_vtable)).toString)(result, formatted, &raw mut status);
        let _result = rt::guard(result);
        if U_FAILURE(status) != 0 {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate__), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Self::ToString(isolate, result))
    }

    pub unsafe fn ToJSArray(
        isolate: *mut Isolate,
        transforms: *const __Cr_function_fn_2cd9a,
        enumeration: *mut StringEnumeration,
        removes: *const __Cr_function_fn_42813,
        sort: bool,
    ) -> MaybeDirectHandle_JSArray {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut array = vector_string::__Cr_new_5aa64();
        let _array = rt::guard(&raw mut array);
        let mut item: *const i8 = ((**(enumeration as *const *const StringEnumeration_vtable)).next)(
            enumeration,
            std::ptr::null_mut::<i32>(),
            &raw mut status,
        );
        while U_SUCCESS(status) != 0 && !item.is_null() {
            {
                let mut current = rt::room!(string);
                string::ctor_0(&raw mut current, item, rt::zeroed!(allocator_i8));
                let _current = rt::guard(&raw mut current);
                if !op_eq_string_const_i8_ptr(transforms, std::ptr::null_mut::<rt::c_void>()) {
                    {
                        rt::temp!(t_1, string);
                        __Cr_function_fn_2cd9a::call(t_1.p(), transforms, item);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut current, t_1.live())
                    };
                }
                if op_eq_bool_const_i8_ptr(removes, std::ptr::null_mut::<rt::c_void>())
                    || !__Cr_function_fn_42813::call(removes, string::c_str(&raw const current))
                {
                    vector_string::__Cr_push_back_string_ref_ccded(&raw mut array, &raw const current);
                }
            }
            item = ((**(enumeration as *const *const StringEnumeration_vtable)).next)(
                enumeration,
                std::ptr::null_mut::<i32>(),
                &raw mut status,
            );
        }
        if sort {
            sort___wrap_iter_string_ptr(
                vector_string::__Cr_begin_03773(&raw mut array),
                vector_string::__Cr_end_a9b74(&raw mut array),
            );
        }
        VectorToJSArray(isolate, &raw const array)
    }

    pub unsafe fn RemoveCollation(collation: *const i8) -> bool {
        strcmp(c"standard".as_ptr(), collation) == 0 || strcmp(c"search".as_ptr(), collation) == 0
    }

    // See the list in https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
    pub unsafe fn SanctionedSimpleUnits(ret: *mut set_string) {
        {
            rt::large_temp!(t_1, [string; 45]);
            let a_2 = t_1.p() as *mut string;
            string::ctor_0(a_2, c"acre".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(1), c"bit".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(2), c"byte".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(3), c"celsius".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(4), c"centimeter".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(5), c"day".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(6), c"degree".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(7), c"fahrenheit".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(8), c"fluid-ounce".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(9), c"foot".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(10), c"gallon".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(11), c"gigabit".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(12), c"gigabyte".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(13), c"gram".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(14), c"hectare".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(15), c"hour".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(16), c"inch".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(17), c"kilobit".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(18), c"kilobyte".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(19), c"kilogram".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(20), c"kilometer".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(21), c"liter".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(22), c"megabit".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(23), c"megabyte".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(24), c"meter".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(25), c"microsecond".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(26), c"mile".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(27), c"mile-scandinavian".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(28), c"millimeter".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(29), c"milliliter".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(30), c"millisecond".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(31), c"minute".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(32), c"month".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(33), c"nanosecond".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(34), c"ounce".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(35), c"percent".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(36), c"petabyte".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(37), c"pound".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(38), c"second".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(39), c"stone".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(40), c"terabit".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(41), c"terabyte".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(42), c"week".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(43), c"yard".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_2.add(44), c"year".as_ptr(), rt::zeroed!(allocator_i8));
            set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                ret,
                initializer_list_string { __begin_: t_1.live() as *const string, __size_: 45 },
                rt::zeroed!(less_string),
            );
        }
    }
}

pub unsafe fn IsUnicodeStringValidTimeZoneName(id: *const UnicodeString) -> bool {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(canonical, UnicodeString);
    UnicodeString::ctor(canonical);
    let _canonical = rt::guard(canonical);
    getCanonicalID(id, canonical, &raw mut status);
    {
        rt::large_temp!(t_1, UnicodeString);
        U_SUCCESS(status) != 0
            && UnicodeString::op_ne(canonical, {
                ctor_i8_ptr_i32_EInvariant(t_1.p(), c"Etc/Unknown".as_ptr(), -1, UnicodeString::kInvariant);
                t_1.live()
            })
    }
}

impl Intl {
    pub unsafe fn IsValidTimeZoneName(tz: *const TimeZone) -> bool {
        rt::large!(id, UnicodeString);
        UnicodeString::ctor(id);
        let _id = rt::guard(id);
        TimeZone::getID(tz, id);
        IsUnicodeStringValidTimeZoneName(id)
    }

    // Function to support Temporal
    pub unsafe fn TimeZoneIdFromIndex(ret: *mut string, index: i32) {
        // UTC index is 0
        // TODO(b/401065166) Potentially store constant somewhere
        if index == 0 {
            string::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        let mut enumeration = unique_ptr_StringEnumeration::new_65b6(createEnumeration());
        let _enumeration = rt::guard(&raw mut enumeration);
        let mut curr: i32 = 0;
        let mut id = std::ptr::null::<i8>();
        let mut status: UErrorCode = U_ZERO_ERROR;
        while U_SUCCESS(status) != 0
            && curr < index
            && !({
                let this_1 = enumeration.op_arrow();
                id = ((**(this_1 as *const *const StringEnumeration_vtable)).next)(
                    this_1,
                    std::ptr::null_mut::<i32>(),
                    &raw mut status,
                );
                id
            })
            .is_null()
        {
            rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
            curr = curr.wrapping_add(1);
        }
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        rt::check!(!id.is_null(), V8_Fatal, c"id != nullptr");
        string::ctor_0(ret, id, rt::zeroed!(allocator_i8));
    }

    pub unsafe fn GetTimeZoneIndex(isolate: *mut Isolate, identifier: DirectHandle_String_) -> i32 {
        if String_::Equals(
            identifier.op_arrow().op_arrow().op_arrow(),
            Tagged_String_::new_InternalizedString(
                FactoryBase_Factory::UTC_string(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
            ),
        ) {
            return 0;
        }
        let mut identifier_str = rt::room!(string);
        string::ctor_0(
            &raw mut identifier_str,
            rt::scoped(String_::ToCString(identifier.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>()))
                .0
                .get(),
            rt::zeroed!(allocator_i8),
        );
        let _identifier_str = rt::guard(&raw mut identifier_str);
        let mut tz: unique_ptr_TimeZone = {
            rt::large_temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), string::c_str(&raw const identifier_str));
            unique_ptr_TimeZone::new_default_delete_TimeZone_0_TimeZone_ptr(createTimeZone(t_1.live()))
        };
        let _tz = rt::guard(&raw mut tz);
        if !Self::IsValidTimeZoneName(tz.op_deref_TimeZone_ptr_0()) {
            return -1;
        }
        let mut enumeration = unique_ptr_StringEnumeration::new_65b6(createEnumeration());
        let _enumeration = rt::guard(&raw mut enumeration);
        let mut curr: i32 = 0;
        let mut id = std::ptr::null::<i8>();
        let mut status: UErrorCode = U_ZERO_ERROR;
        while U_SUCCESS(status) != 0
            && !({
                let this_2 = enumeration.op_arrow();
                id = ((**(this_2 as *const *const StringEnumeration_vtable)).next)(
                    this_2,
                    std::ptr::null_mut::<i32>(),
                    &raw mut status,
                );
                id
            })
            .is_null()
        {
            curr = curr.wrapping_add(1);
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const identifier_str, id) {
                return curr;
            }
        }
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Intl_FormatRangeSourceTracker {
    pub unsafe fn ctor(this: *mut Self) {
        let p_3 = &raw mut (*this).start_[1];
        let p_2 = &raw mut (*this).limit_[0];
        let p_1 = &raw mut (*this).limit_[1];
        *p_1 = 0;
        *p_2 = 0;
        *p_3 = *p_2;
        (*this).start_[0] = *p_3;
    }

    pub unsafe fn Add(this: *mut Self, field: i32, start: i32, limit: i32) {
        *(&raw mut (*this).start_ as *mut i32).offset(field as isize) = start;
        *(&raw mut (*this).limit_ as *mut i32).offset(field as isize) = limit;
    }

    pub unsafe fn GetSource(this: *const Self, start: i32, limit: i32) -> Intl_FormatRangeSource {
        let mut source: Intl_FormatRangeSource = intl_format_range_source::kShared;
        if Self::FieldContains(this, 0, start, limit) {
            source = intl_format_range_source::kStartRange;
        } else if Self::FieldContains(this, 1, start, limit) {
            source = intl_format_range_source::kEndRange;
        }
        source
    }

    pub unsafe fn FieldContains(this: *const Self, field: i32, start: i32, limit: i32) -> bool {
        *(&raw const (*this).start_ as *const i32).offset(field as isize) <= start
            && start <= *(&raw const (*this).limit_ as *const i32).offset(field as isize)
            && *(&raw const (*this).start_ as *const i32).offset(field as isize) <= limit
            && limit <= *(&raw const (*this).limit_ as *const i32).offset(field as isize)
    }
}

impl Intl {
    pub unsafe fn SourceString(isolate: *mut Isolate, source: Intl_FormatRangeSource) -> DirectHandle_String_ {
        match source {
            intl_format_range_source::kShared => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::shared_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            intl_format_range_source::kStartRange => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::startRange_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            intl_format_range_source::kEndRange => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::endRange_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TimeZoneIdToString_Isolate_ptr(
        isolate: *mut Isolate,
        id: *const UnicodeString,
    ) -> MaybeHandle_String_ {
        // In CLDR (http://unicode.org/cldr/trac/ticket/9943), Etc/UTC is made
        // a separate timezone ID from Etc/GMT even though they're still the same
        // timezone. We have Etc/UTC because 'UTC', 'Etc/Universal',
        // 'Etc/Zulu' and others are turned to 'Etc/UTC' by ICU. Etc/GMT comes
        // from Etc/GMT0, Etc/GMT+0, Etc/GMT-0, Etc/Greenwich.
        // ecma402#sec-canonicalizetimezonename step 3
        if {
            rt::temp!(t_3, ConstChar16Ptr);
            rt::large_temp!(t_1, UnicodeString);
            rt::temp!(t_4, ConstChar16Ptr);
            rt::large_temp!(t_2, UnicodeString);
            ctor_i8(
                t_1.p(),
                true as i8,
                {
                    *t_3.p() = ConstChar16Ptr::new((const { &rt::utf16::<8>("Etc/UTC") }).as_ptr());
                    t_3.live()
                },
                -1,
            );
            UnicodeString::op_eq(id, t_1.live())
                || UnicodeString::op_eq(id, {
                    ctor_i8(
                        t_2.p(),
                        true as i8,
                        {
                            *t_4.p() = ConstChar16Ptr::new((const { &rt::utf16::<8>("Etc/GMT") }).as_ptr());
                            t_4.live()
                        },
                        -1,
                    );
                    t_2.live()
                })
        } {
            return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::UTC_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        // If the id is in the format of GMT[+-]hh:mm, change it to
        // [+-]hh:mm.
        if UnicodeString::startsWith_ConstChar16Ptr(
            id,
            &mut rt::scoped(ConstChar16Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr())).0,
            3,
        ) != 0
        {
            return {
                rt::large_temp!(t_5, UnicodeString);
                tempSubString(t_5.p(), id, 3, i32::MAX);
                Self::ToString(isolate, t_5.live())
            };
        }
        Self::ToString(isolate, id)
    }

    // Same logic as above but for std::string
    pub unsafe fn TimeZoneIdToString(ret: *mut string, id: *const UnicodeString) {
        if {
            rt::temp!(t_3, ConstChar16Ptr);
            rt::large_temp!(t_1, UnicodeString);
            rt::temp!(t_4, ConstChar16Ptr);
            rt::large_temp!(t_2, UnicodeString);
            ctor_i8(
                t_1.p(),
                true as i8,
                {
                    *t_3.p() = ConstChar16Ptr::new((const { &rt::utf16::<8>("Etc/UTC") }).as_ptr());
                    t_3.live()
                },
                -1,
            );
            UnicodeString::op_eq(id, t_1.live())
                || UnicodeString::op_eq(id, {
                    ctor_i8(
                        t_2.p(),
                        true as i8,
                        {
                            *t_4.p() = ConstChar16Ptr::new((const { &rt::utf16::<8>("Etc/GMT") }).as_ptr());
                            t_4.live()
                        },
                        -1,
                    );
                    t_2.live()
                })
        } {
            string::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        let mut result = rt::room!(string);
        string::ctor(&raw mut result);
        let _result = rt::guard(&raw mut result);
        if UnicodeString::startsWith_ConstChar16Ptr(
            id,
            &mut rt::scoped(ConstChar16Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr())).0,
            3,
        ) != 0
        {
            {
                rt::large_temp!(t_5, UnicodeString);
                tempSubString(t_5.p(), id, 3, i32::MAX);
                string::__Cr_ctor_string_ref_366d5(
                    ret,
                    UnicodeString::toUTF8String_string(t_5.live(), &raw mut result),
                );
            }
            return;
        } else {
            UnicodeString::toUTF8String_string(id, &raw mut result);
        }
        string::__Cr_ctor_string_ref_c350e(ret, &raw mut result);
    }

    pub unsafe fn DefaultTimeZone(ret: *mut string) {
        rt::large!(id, UnicodeString);
        UnicodeString::ctor(id);
        let _id = rt::guard(id);
        {
            let mut tz = unique_ptr_TimeZone::new_default_delete_TimeZone_0_TimeZone_ptr(createDefault());
            let _tz = rt::guard(&raw mut tz);
            TimeZone::getID(tz.op_arrow(), id);
        }
        let mut status: UErrorCode = U_ZERO_ERROR;
        rt::large!(canonical, UnicodeString);
        UnicodeString::ctor(canonical);
        let _canonical = rt::guard(canonical);
        getCanonicalID(id, canonical, &raw mut status);
        if U_SUCCESS(status) == 0 {
            // System timezone APIs can't be trusted to return real, canonicalizeable
            // timezones, so we return UTC when we can't canonicalize it.
            string::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        Self::TimeZoneIdToString(ret, canonical);
    }
}

pub unsafe fn CreateBasicTimeZoneFromIndex(time_zone_index: i32) -> *const BasicTimeZone {
    rt::temp!(t_2, string);
    rt::large_temp!(t_1, UnicodeString);
    ctor_i8_ptr_i32_EInvariant(
        t_1.p(),
        string::c_str({
            Intl::TimeZoneIdFromIndex(t_2.p(), time_zone_index);
            t_2.live()
        }),
        -1,
        UnicodeString::kInvariant,
    );
    createTimeZone(t_1.live()) as *const BasicTimeZone
}

// ICU only support TimeZone information in millisecond but Temporal require
// nanosecond. For most of the case, we find an approximate millisecond by
// floor to the millisecond just past the nanosecond_epoch. For negative epoch
// value, the BigInt Divide will floor closer to zero so we need to minus 1 if
// the remainder is not zero. For the case of finding previous transition, we
// need to ceil to the millisecond in the near future of the nanosecond_epoch.
pub type Direction = i32;
pub mod direction {
    pub const kPast: i32 = 0;
    pub const kFuture: i32 = 1;
}

pub unsafe fn ApproximateMillisecondEpoch(
    isolate: *mut Isolate,
    nanosecond_epoch: DirectHandle_BigInt,
    direction: Direction,
) -> isize {
    let one_million =
        DirectHandle_BigInt::new_BigInt(BigInt::FromUint64_Isolate(isolate, 1000000, allocation_type::kYoung));
    let mut ms = BigInt::AsInt64(
        BigInt::Divide(isolate, nanosecond_epoch, one_million).ToHandleChecked().op_arrow().op_arrow(),
        std::ptr::null_mut::<bool>(),
    );
    let remainder =
        DirectHandle_BigInt::new_BigInt(BigInt::Remainder(isolate, nanosecond_epoch, one_million).ToHandleChecked());
    // If the nanosecond_epoch is not on the exact millisecond
    if BigInt::ToBoolean(remainder.op_arrow().op_arrow().op_arrow()) {
        if direction == direction::kPast {
            if BigInt::IsNegative(remainder.op_arrow().op_arrow().op_arrow()) {
                // If the remaninder is negative, we know we have an negative epoch
                // We need to decrease one millisecond.
                // Move to the previous millisecond
                ms = ms.wrapping_sub(1);
            }
        } else if !BigInt::IsNegative(remainder.op_arrow().op_arrow().op_arrow()) {
            // Move to the future millisecond
            ms = ms.wrapping_add(1);
        }
    }
    ms
}

// Helper function to convert the milliseconds in int64_t
// to a BigInt in nanoseconds.
pub unsafe fn MillisecondToNanosecond(isolate: *mut Isolate, ms: isize) -> DirectHandle_BigInt {
    DirectHandle_BigInt::new_BigInt(
        BigInt::Multiply(
            isolate,
            DirectHandle_BigInt::new_BigInt(BigInt::FromInt64_Isolate(isolate, ms, allocation_type::kYoung)),
            DirectHandle_BigInt::new_BigInt(BigInt::FromUint64_Isolate(isolate, 1000000, allocation_type::kYoung)),
        )
        .ToHandleChecked(),
    )
}

impl Intl {
    pub unsafe fn GetTimeZoneOffsetTransitionNanoseconds(
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle_BigInt,
        transition: Intl_Transition,
    ) -> DirectHandle_Object {
        let mut basic_time_zone =
            unique_ptr_const_BasicTimeZone::new_e3a4(CreateBasicTimeZoneFromIndex(time_zone_index));
        let _basic_time_zone = rt::guard(&raw mut basic_time_zone);
        let mut icu_transition = rt::room!(TimeZoneTransition);
        icu_78_ctor_4f8e5(&raw mut icu_transition);
        let _icu_transition = rt::guard(&raw mut icu_transition);
        let mut has_transition: i8 = 0;
        match transition {
            intl_transition::kNext => {
                let this_1 = basic_time_zone.op_arrow();
                has_transition = ((**(this_1 as *const *const BasicTimeZone_vtable)).getNextTransition)(
                    this_1,
                    ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kPast) as f64,
                    false as i8,
                    &raw mut icu_transition,
                );
            }
            intl_transition::kPrevious => {
                let this_2 = basic_time_zone.op_arrow();
                has_transition = ((**(this_2 as *const *const BasicTimeZone_vtable)).getPreviousTransition)(
                    this_2,
                    ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kFuture) as f64,
                    false as i8,
                    &raw mut icu_transition,
                );
            }
            _ => {}
        }
        if has_transition == 0 {
            return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        // https://tc39.es/ecma262/#sec-temporal-getianatimezonenexttransition and
        // https://tc39.es/ecma262/#sec-temporal-getianatimezoneprevioustransition
        // states: "The operation returns null if no such transition exists for which
        // t ≤ ℤ(nsMaxInstant)." and "The operation returns null if no such transition
        // exists for which t ≥ ℤ(nsMinInstant)."
        //
        // nsMinInstant = -nsMaxInstant = -8.64 × 10^21 => msMinInstant = -8.64 x
        // 10^15
        let kMsMinInstant: isize = -8640000000000000;
        // nsMaxInstant = 10^8 × nsPerDay = 8.64 × 10^21 => msMaxInstant = 8.64 x
        // 10^15
        let kMsMaxInstant: isize = 8640000000000000;
        let time_ms: isize = rt::f64_to_isize(getTime(&raw const icu_transition));
        if time_ms < kMsMinInstant || time_ms > kMsMaxInstant {
            return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        DirectHandle_Object::new_BigInt_DirectHandle_BigInt(MillisecondToNanosecond(isolate, time_ms))
    }

    pub unsafe fn GetTimeZonePossibleOffsetNanoseconds(
        ret: *mut DirectHandleVector_BigInt,
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle_BigInt,
    ) {
        let mut basic_time_zone =
            unique_ptr_const_BasicTimeZone::new_e3a4(CreateBasicTimeZoneFromIndex(time_zone_index));
        let _basic_time_zone = rt::guard(&raw mut basic_time_zone);
        let time_ms = ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kPast);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status: UErrorCode = U_ZERO_ERROR;
        let this_1 = basic_time_zone.op_arrow();
        ((**(this_1 as *const *const BasicTimeZone_vtable)).getOffsetFromLocal)(
            this_1,
            time_ms as f64,
            UCAL_TZ_LOCAL_FORMER,
            UCAL_TZ_LOCAL_FORMER,
            &raw mut raw_offset,
            &raw mut dst_offset,
            &raw mut status,
        );
        // offset for time_ms interpreted as before a time zone
        // transition
        let offset_former = raw_offset.wrapping_add(dst_offset) as isize;
        let this_2 = basic_time_zone.op_arrow();
        ((**(this_2 as *const *const BasicTimeZone_vtable)).getOffsetFromLocal)(
            this_2,
            time_ms as f64,
            UCAL_TZ_LOCAL_LATTER,
            UCAL_TZ_LOCAL_LATTER,
            &raw mut raw_offset,
            &raw mut dst_offset,
            &raw mut status,
        );
        // offset for time_ms interpreted as after a time zone
        // transition
        let offset_latter = raw_offset.wrapping_add(dst_offset) as isize;
        *ret = DirectHandleVector_BigInt::new_Isolate(isolate);
        let _result = rt::guard(ret);
        if offset_former == offset_latter {
            // For most of the time, when either interpretation are the same, we are not
            // in a moment of offset transition based on rule changing: Just return that
            // value.
            DirectHandleVector_BigInt::push_back(ret, MillisecondToNanosecond(isolate, offset_former));
        } else if offset_former > offset_latter {
            // When the input represents a local time repeating multiple times at a
            // negative time zone transition (e.g. when the daylight saving time ends
            // or the time zone offset is decreased due to a time zone rule change).
            DirectHandleVector_BigInt::push_back(ret, MillisecondToNanosecond(isolate, offset_former));
            DirectHandleVector_BigInt::push_back(ret, MillisecondToNanosecond(isolate, offset_latter));
        }
        _result.forget();
    }

    pub unsafe fn GetTimeZoneOffsetNanoseconds(
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle_BigInt,
    ) -> isize {
        let mut basic_time_zone =
            unique_ptr_const_BasicTimeZone::new_e3a4(CreateBasicTimeZoneFromIndex(time_zone_index));
        let _basic_time_zone = rt::guard(&raw mut basic_time_zone);
        let time_ms = ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kPast);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status: UErrorCode = U_ZERO_ERROR;
        let this_1 = basic_time_zone.op_arrow() as *const TimeZone;
        ((**(this_1 as *const *const TimeZone_vtable)).getOffset_3)(
            this_1,
            time_ms as f64,
            false as i8,
            &raw mut raw_offset,
            &raw mut dst_offset,
            &raw mut status,
        );
        // Turn ms into ns
        (raw_offset.wrapping_add(dst_offset) as isize).wrapping_mul(1000000)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberFormatSpan {
    pub field_id: i32,
    pub begin_pos: i32,
    pub end_pos: i32,
}

impl NumberFormatSpan {
    #[inline]
    pub unsafe fn new(field_id: i32, begin_pos: i32, end_pos: i32) -> Self { Self { field_id, begin_pos, end_pos } }
}

// Owns the ICU break iterator together with the string buffer it refers to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IcuBreakIteratorWithText {
    pub text_: unique_ptr_UnicodeString,
    pub iterator_: unique_ptr_BreakIterator,
}

impl IcuBreakIteratorWithText {
    pub const kTypeID: ManagedTypeId = managed_type_id::kIcuBreakIteratorWithText;

    #[inline]
    pub unsafe fn iterator(this: *mut Self) -> *mut BreakIterator { (*this).iterator_.get() }

    #[inline]
    pub unsafe fn text(this: *mut Self) -> *mut UnicodeString { (*this).text_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl {
    pub _empty: u8,
}

pub type Intl_BoundFunctionContextSlot = i32;
pub mod intl_bound_function_context_slot {
    pub const kBoundFunction: i32 = 2;
    pub const kLength: i32 = 3;
}

pub type Intl_Notation = i32;
pub mod intl_notation {
    pub const STANDARD: i32 = 0;
    pub const SCIENTIFIC: i32 = 1;
    pub const ENGINEERING: i32 = 2;
    pub const COMPACT: i32 = 3;
}

// [[CompactDisplay]] is one of the String values "short" or "long",
// specifying whether to display compact notation affixes in short form ("5K")
// or long form ("5 thousand") if formatting with the "compact" notation. It
// is only used when [[Notation]] has the value "compact".
pub type Intl_CompactDisplay = i32;
pub mod intl_compact_display {
    pub const SHORT: i32 = 0;
    pub const LONG: i32 = 1;
}

pub type Intl_FormatRangeSource = i32;
pub mod intl_format_range_source {
    pub const kShared: i32 = 0;
    pub const kStartRange: i32 = 1;
    pub const kEndRange: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_FormatRangeSourceTracker {
    pub start_: [i32; 2],
    pub limit_: [i32; 2],
}

// For locale sensitive functions
pub static Intl_kCaseMappingSpecialLocales: rt::Const<[string_view; 4]> = rt::Const::new([
    string_view { __data_: c"az".as_ptr(), __size_: 2 },
    string_view { __data_: c"el".as_ptr(), __size_: 2 },
    string_view { __data_: c"lt".as_ptr(), __size_: 2 },
    string_view { __data_: c"tr".as_ptr(), __size_: 2 },
]);

pub type Intl_CompareStringsOptions = i32;
pub mod intl_compare_strings_options {
    pub const kNone: i32 = 0;
    pub const kTryFastPath: i32 = 1;
}

// [[RoundingPriority]] is one of the String values "auto", "morePrecision",
// or "lessPrecision", specifying the rounding priority for the number.
pub type Intl_RoundingPriority = i32;
pub mod intl_rounding_priority {
    pub const kAuto: i32 = 0;
    pub const kMorePrecision: i32 = 1;
    pub const kLessPrecision: i32 = 2;
}

pub type Intl_RoundingType = i32;
pub mod intl_rounding_type {
    pub const kFractionDigits: i32 = 0;
    pub const kSignificantDigits: i32 = 1;
    pub const kMorePrecision: i32 = 2;
    pub const kLessPrecision: i32 = 3;
}

// [[RoundingMode]] is one of the String values "ceil", "floor", "expand",
// "trunc", "halfCeil", "halfFloor", "halfExpand", "halfTrunc", or "halfEven",
// specifying the rounding strategy for the number.
pub type Intl_RoundingMode = i32;
pub mod intl_rounding_mode {
    pub const kCeil: i32 = 0;
    pub const kFloor: i32 = 1;
    pub const kExpand: i32 = 2;
    pub const kTrunc: i32 = 3;
    pub const kHalfCeil: i32 = 4;
    pub const kHalfFloor: i32 = 5;
    pub const kHalfExpand: i32 = 6;
    pub const kHalfTrunc: i32 = 7;
    pub const kHalfEven: i32 = 8;
}

// [[TrailingZeroDisplay]] is one of the String values "auto" or
// "stripIfInteger", specifying the strategy for displaying trailing zeros on
// whole number.
pub type Intl_TrailingZeroDisplay = i32;
pub mod intl_trailing_zero_display {
    pub const kAuto: i32 = 0;
    pub const kStripIfInteger: i32 = 1;
}

// https://tc39.es/ecma402/#sec-setnfdigitoptions
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_NumberFormatDigitOptions {
    pub minimum_integer_digits: i32,
    pub minimum_fraction_digits: i32,
    pub maximum_fraction_digits: i32,
    pub minimum_significant_digits: i32,
    pub maximum_significant_digits: i32,
    pub rounding_priority: Intl_RoundingPriority,
    pub rounding_type: Intl_RoundingType,
    pub rounding_increment: i32,
    pub rounding_mode: Intl_RoundingMode,
    pub trailing_zero_display: Intl_TrailingZeroDisplay,
}

// enum for "localeMatcher" option: shared by many Intl objects.
pub type Intl_MatcherOption = i32;
pub mod intl_matcher_option {
    pub const kBestFit: i32 = 0;
    pub const kLookup: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_ResolvedLocale {
    pub locale: string,
    pub icu_locale: Locale,
    pub extensions: map_string_string,
}

impl rt::Destroy for Intl_ResolvedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut Intl_ResolvedLocale) { Intl_ResolvedLocale::dtor(this) }
}

impl Intl_ResolvedLocale {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).locale);
        icu_78_ctor_d8abf(&raw mut (*this).icu_locale);
        map_string_string::__Cr_ctor_fa1d5(&raw mut (*this).extensions);
    }

    #[inline]
    pub unsafe fn ctor_ResolvedLocale_ref(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).locale, &raw mut (*p1).locale);
        icu_78_ctor_Locale_ref_dbbe4(&raw mut (*this).icu_locale, &raw mut (*p1).icu_locale);
        map_string_string::__Cr_ctor_map_string_string_ref_685cc(
            &raw mut (*this).extensions,
            &raw mut (*p1).extensions,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).locale, &raw const (*p1).locale);
        icu_78_op_assign_Locale_ref_38e3d(&raw mut (*this).icu_locale, &raw const (*p1).icu_locale);
        map_string_string::op_assign(&raw mut (*this).extensions, &raw const (*p1).extensions);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_string::__Cr_dtor_5d044(&raw mut (*this).extensions);
        icu_78_dtor_64fab(&raw mut (*this).icu_locale);
        string::dtor(&raw mut (*this).locale);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_SkipResourceCheck {
    pub _empty: u8,
}

impl Intl_SkipResourceCheck {
    #[inline]
    pub unsafe fn key() -> *const i8 { std::ptr::null::<i8>() }

    #[inline]
    pub unsafe fn path() -> *const i8 { std::ptr::null::<i8>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Intl_AvailableLocales_CheckCalendar_ac9fb {
    pub set_: set_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Intl_AvailableLocales_CheckCalendar_49476 {
    pub set_: set_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_AvailableLocales_CheckListPattern {
    pub set_: set_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_AvailableLocales_CheckNumberElements {
    pub set_: set_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_AvailableLocales {
    pub set_: set_string,
}

impl internal_Intl_AvailableLocales_CheckCalendar_ac9fb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_string::__Cr_ctor_82420(&raw mut (*this).set_);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::__Cr_new_5aa64();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            let mut locstr = rt::room!(string);
            string::ctor_0(&raw mut locstr, loc, rt::zeroed!(allocator_i8));
            let _locstr = rt::guard(&raw mut locstr);
            replace___wrap_iter_i8_ptr_i8(
                string::begin(&raw mut locstr),
                string::end(&raw mut locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const locstr, c"en-US-POSIX".as_ptr()) {
                string::op_assign_i8_ptr(&raw mut locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, &raw const locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t_1, set_string);
            Intl::BuildLocaleSet(t_1.p(), &raw const all_locales, CheckCalendar::path(), CheckCalendar::key());
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live())
        };
    }
}

impl internal_Intl_AvailableLocales_CheckCalendar_49476 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_string::__Cr_ctor_82420(&raw mut (*this).set_);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::__Cr_new_5aa64();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            let mut locstr = rt::room!(string);
            string::ctor_0(&raw mut locstr, loc, rt::zeroed!(allocator_i8));
            let _locstr = rt::guard(&raw mut locstr);
            replace___wrap_iter_i8_ptr_i8(
                string::begin(&raw mut locstr),
                string::end(&raw mut locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const locstr, c"en-US-POSIX".as_ptr()) {
                string::op_assign_i8_ptr(&raw mut locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, &raw const locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t_1, set_string);
            Intl::BuildLocaleSet(
                t_1.p(),
                &raw const all_locales,
                crate::src::objects::js_display_names::CheckCalendar::path(),
                crate::src::objects::js_display_names::CheckCalendar::key(),
            );
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live())
        };
    }
}

impl Intl_AvailableLocales_CheckListPattern {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_string::__Cr_ctor_82420(&raw mut (*this).set_);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::__Cr_new_5aa64();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            let mut locstr = rt::room!(string);
            string::ctor_0(&raw mut locstr, loc, rt::zeroed!(allocator_i8));
            let _locstr = rt::guard(&raw mut locstr);
            replace___wrap_iter_i8_ptr_i8(
                string::begin(&raw mut locstr),
                string::end(&raw mut locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const locstr, c"en-US-POSIX".as_ptr()) {
                string::op_assign_i8_ptr(&raw mut locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, &raw const locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t_1, set_string);
            Intl::BuildLocaleSet(t_1.p(), &raw const all_locales, CheckListPattern::path(), CheckListPattern::key());
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live())
        };
    }
}

impl Intl_AvailableLocales_CheckNumberElements {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_string::__Cr_ctor_82420(&raw mut (*this).set_);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::__Cr_new_5aa64();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            let mut locstr = rt::room!(string);
            string::ctor_0(&raw mut locstr, loc, rt::zeroed!(allocator_i8));
            let _locstr = rt::guard(&raw mut locstr);
            replace___wrap_iter_i8_ptr_i8(
                string::begin(&raw mut locstr),
                string::end(&raw mut locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const locstr, c"en-US-POSIX".as_ptr()) {
                string::op_assign_i8_ptr(&raw mut locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, &raw const locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t_1, set_string);
            Intl::BuildLocaleSet(
                t_1.p(),
                &raw const all_locales,
                CheckNumberElements::path(),
                CheckNumberElements::key(),
            );
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live())
        };
    }
}

impl Intl_AvailableLocales {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_string::__Cr_ctor_82420(&raw mut (*this).set_);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::__Cr_new_5aa64();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            let mut locstr = rt::room!(string);
            string::ctor_0(&raw mut locstr, loc, rt::zeroed!(allocator_i8));
            let _locstr = rt::guard(&raw mut locstr);
            replace___wrap_iter_i8_ptr_i8(
                string::begin(&raw mut locstr),
                string::end(&raw mut locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const locstr, c"en-US-POSIX".as_ptr()) {
                string::op_assign_i8_ptr(&raw mut locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, &raw const locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t_1, set_string);
            Intl::BuildLocaleSet(
                t_1.p(),
                &raw const all_locales,
                Intl_SkipResourceCheck::path(),
                Intl_SkipResourceCheck::key(),
            );
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live())
        };
    }
}

impl internal_Intl_AvailableLocales_CheckCalendar_ac9fb {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl internal_Intl_AvailableLocales_CheckCalendar_49476 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl Intl_AvailableLocales_CheckListPattern {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl Intl_AvailableLocales_CheckNumberElements {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl Intl_AvailableLocales {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl Intl {
    pub const kAsciiCollationWeightsLength: i32 = 256;

    // Maximum min(left.length, right.length) for which the localeCompare
    // ASCII fast path is inlined; longer inputs go straight to the builtin.
    pub const kInlineLocaleCompareMaxMinLength: i32 = 32;
}

pub type Intl_Transition = i32;
pub mod intl_transition {
    pub const kNext: i32 = 0;
    pub const kPrevious: i32 = 1;
}
