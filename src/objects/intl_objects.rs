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
use crate::include::v8_internal::{KB, ManagedTypeId, kIcuCollatorTag, kIcuLocalizedNumberFormatterTag, managed_type_id};
use crate::include::v8_maybe::{
    Just_Locale, Just_ResolvedLocale, Just_string, Just_vector_string, Maybe, Nothing_Locale, Nothing_ResolvedLocale,
    Nothing_string, kNullMaybe, v8_Just_T_140_39007, v8_Just_T_148_aad59, v8_Just_T_148_b0ff5, v8_Nothing_135_280d5,
    v8_Nothing_135_40f63, v8_Nothing_135_9b137,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::replace::replace;
use crate::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::lib::__functional::function::{
    __Cr_function_8eaa9, __Cr_function_fn_2cd9a, __Cr_op_eq_function_fn_ref_mutrtcvoid_734_6efa3,
    __Cr_op_eq_function_fn_ref_mutrtcvoid_734_93607, __policy_storage,
};
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr, static_pointer_cast};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_b9cf3, op_eq, unique_ptr_BreakIterator, unique_ptr_NumberingSystem,
    unique_ptr_StringEnumeration, unique_ptr_TimeZone, unique_ptr_UnicodeString, unique_ptr_u16_array,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr_op_ne_T_T_76893, __tree_const_iterator_string_3d7e, __tree_node_string_void_ptr};
use crate::lib::__utility::pair::pair_const_string_const_string;
use crate::lib::__vector::vector::{vector_Locale, vector_string};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::map_string_string;
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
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
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::third_party::icu::source::common::unicode::ustring::{u_strToLower_78_plain, u_strToUpper_78_plain};
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    UErrorCode, U_BUFFER_OVERFLOW_ERROR, U_FAILURE, U_STRING_NOT_TERMINATED_WARNING, U_SUCCESS, U_ZERO_ERROR,
};
use crate::lib::third_party::icu::source::i18n::unicode::basictz::{BasicTimeZone, BasicTimeZone_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, Collator_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{FormattedValue, FormattedValue_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numsys::NumberingSystem;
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
use crate::src::base::lazy_instance::{
    LazyInstanceImpl_7b35, LazyInstanceImpl_AvailableLocales_56a3, LazyInstanceImpl_cbaa,
};
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::timezone_cache::{TimezoneCache, TimezoneCache_TimeZoneDetection, timezone_cache_time_zone_detection};
use crate::src::base::vector::{VectorOf_string_view_ref, base_Vector_d161b};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type, kMaxUInt32, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_string_ptr_string;
use crate::src::copies::lib::__algorithm::transform::transform_9533;
use crate::src::copies::lib::__memory::shared_ptr::static_pointer_cast_LocalizedNumberFormatter_UMemory;
use crate::src::copies::lib::array::{
    to_array_const_string_view_2, to_array_const_string_view_3, to_array_const_string_view_9,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck, isolate_icu_object_cache_type};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, indirect_handle_Isolate_ptr, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsJSLocale, IsJSReceiver, IsString};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_list_format::CheckListPattern;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::{CheckNumberElements, JSNumberFormat};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, DefaultNumberOption, GetNumberOption, GetStringOption,
    GetStringOption_span_const_string_view,
};
use crate::src::objects::property_details::{NONE, PropertyAttributes};
use crate::src::objects::string::{
    InternalizedString, SeqOneByteString, SeqString, SeqTwoByteString, String_, String__FlatContent,
};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::strings::char_predicates::{IsAsciiLower_i8, IsAsciiLower_u8, IsAsciiUpper_u16, ToAsciiLower, ToAsciiUpper};
use crate::src::strings::string_case::{
    FastAsciiCasePrefixLength_ToUppercase, FastAsciiConvert_ToLowercase, FastAsciiConvert_ToUppercase,
};
use crate::src::utils::allocation::NewArray;
use crate::src::utils::memcopy::{
    CopyChars_u16_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9,
    internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_aef68,
};

/// Performs a SBXCHECK-ed conversion from V8 length to ICU length (int32_t).
pub unsafe fn to_icu_length(value: u32) -> i32 {
    let result = value as i32;
    let _cmp = CmpLEImpl_i32_i32(0, result);
    rt::check!(_cmp, V8_Fatal, c"0 <= result");
    result
}

/// Performs a SBXCHECK-ed conversion from ICU length (int32_t) to V8 length.
pub unsafe fn from_icu_length(value: i32) -> u32 {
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
pub unsafe fn ToLatin1Lower(ch: u8) -> u8 {
    const { assert!((u8::MAX as usize) < rt::len(kToLower.p())) };
    *(kToLower.p() as *const u8).offset(ch as isize)
}

/// Does not work for U+00DF (sharp-s), U+00B5 (micron), U+00FF, or two-byte
/// values.
#[inline]
pub unsafe fn ToLatin1Upper(ch: u8) -> u8 {
    ch & !(((IsAsciiLower_u8(ch) || ((ch & 0xE0) == 0xE0 && ch != 0xF7)) as u8) << 5)
}

pub unsafe fn ToUpperFastASCII(src: base_Vector_d161b<u16>, result: DirectHandle<SeqOneByteString>) -> bool {
    // Do a faster loop for the case where all the characters are ASCII.
    let mut ored: u16 = 0;
    let mut index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = *it;
        ored |= ch;
        SeqOneByteString::SeqOneByteStringSet(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            index,
            ToAsciiUpper(ch as u32) as u16,
        );
        index = index.wrapping_add(1);
        it = it.add(1);
    }
    (ored as i32 & !0x7F) == 0
}

pub const sharp_s: u16 = 0xDF;

pub unsafe fn ToUpperOneByte_u8(src: base_Vector_d161b<u8>, mut dest: *mut u8, sharp_s_count: *mut u32) -> bool {
    // Still pretty-fast path for the input with non-ASCII Latin-1 characters.

    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count = 0;
    let mut it = src.begin();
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

pub unsafe fn ToUpperOneByte_u16(src: base_Vector_d161b<u16>, mut dest: *mut u8, sharp_s_count: *mut u32) -> bool {
    // Still pretty-fast path for the input with non-ASCII Latin-1 characters.

    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count = 0;
    let mut it = src.begin();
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

pub unsafe fn ToUpperWithSharpS_u8(src: base_Vector_d161b<u8>, result: DirectHandle<SeqOneByteString>) {
    let mut dest_index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = AsOneByte(*it as u16);
        if ch as i32 == sharp_s as i32 {
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dest_index,
                b'S' as u16,
            );
            dest_index = dest_index.wrapping_add(1);
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dest_index,
                b'S' as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        } else {
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dest_index,
                ToLatin1Upper(ch) as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

pub unsafe fn ToUpperWithSharpS_u16(src: base_Vector_d161b<u16>, result: DirectHandle<SeqOneByteString>) {
    let mut dest_index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = AsOneByte(*it);
        if ch as i32 == sharp_s as i32 {
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dest_index,
                b'S' as u16,
            );
            dest_index = dest_index.wrapping_add(1);
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dest_index,
                b'S' as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        } else {
            SeqOneByteString::SeqOneByteStringSet(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dest_index,
                ToLatin1Upper(ch) as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

#[inline]
pub unsafe fn FindFirstUpperOrNonAscii(s: internal_Tagged_c3d49<String_>, length: u32) -> u32 {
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
    dest: *mut unique_ptr_u16_array,
    length: u32,
) -> *const u16 {
    if String__FlatContent::IsOneByte(flat) {
        if !(*dest).__Cr_to_bool_const_66439() {
            unique_ptr_u16_array::__Cr_reset_T_558_78df3(dest, NewArray::<u16>(length as usize));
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
    constructor: DirectHandle<JSFunction>,
    locales: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSCollator> {
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(
        isolate,
        constructor,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor),
    )
    .internal_To_T_const_85_50569(&raw mut map)
    {
        return MaybeDirectHandle::<JSCollator>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<JSCollator>::internal_new_T_271_1b3f5(JSCollator::New(
        isolate,
        map,
        locales,
        options,
        method_name,
    ))
}

pub unsafe fn New_JSNumberFormat(
    isolate: *mut Isolate,
    constructor: DirectHandle<JSFunction>,
    locales: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSNumberFormat> {
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::GetDerivedMap(
        isolate,
        constructor,
        DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor),
    )
    .internal_To_T_const_85_50569(&raw mut map)
    {
        return MaybeDirectHandle::<JSNumberFormat>::new_NullMaybeType(kNullMaybe);
    }
    JSNumberFormat::New(isolate, map, locales, options, method_name)
}

impl IcuBreakIteratorWithText {
    /// Adopts the given iterator with an empty string.
    pub unsafe fn ctor(this: *mut Self, mut iterator: unique_ptr_BreakIterator) {
        let _iterator = rt::guard(&raw mut iterator);
        (*this).text_ = unique_ptr_UnicodeString::new_157();
        (*this).iterator_ = unique_ptr_BreakIterator::new(&raw mut iterator);
    }

    /// Clones the given iterator and the string.
    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        mut iterator: unique_ptr_BreakIterator,
        string: DirectHandle<String_>,
    ) {
        let _iterator = rt::guard(&raw mut iterator);
        (*this).text_ = unique_ptr_UnicodeString::new_157();
        (*this).iterator_ = unique_ptr_BreakIterator::new(&raw mut iterator);
        Self::SetText(this, isolate, string);
    }

    pub unsafe fn ctor_IcuBreakIteratorWithText_ref(this: *mut Self, p1: *mut Self) {
        (*this).text_ = unique_ptr_UnicodeString::new(&raw mut (*p1).text_);
        (*this).iterator_ = unique_ptr_BreakIterator::new(&raw mut (*p1).iterator_);
    }

    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_UnicodeString::op_assign_unique_ptr_UnicodeString_ref(&raw mut (*this).text_, &raw mut (*p1).text_);
        unique_ptr_BreakIterator::op_assign_unique_ptr_BreakIterator_ref(
            &raw mut (*this).iterator_,
            &raw mut (*p1).iterator_,
        );
        this
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_BreakIterator::__Cr_dtor_8a89f(&raw mut (*this).iterator_);
        unique_ptr_UnicodeString::__Cr_dtor_c487d(&raw mut (*this).text_);
    }

    pub unsafe fn SetText(this: *mut Self, isolate: *mut Isolate, mut string: DirectHandle<String_>) {
        string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        {
            rt::temp!(t_1, UnicodeString);
            Intl::ToICUUnicodeString(t_1.p(), isolate, string, 0);
            unique_ptr_UnicodeString::reset_UnicodeString_ptr(
                &raw mut (*this).text_,
                icu_78_clone_const_6f61d(t_1.live()),
            );
        }
        if op_eq::<UnicodeString, __Cr_default_delete_b7b17<UnicodeString>>(
            (*this).text_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            V8::FatalProcessOutOfMemory(isolate, c"IcuBreakIteratorWithText::SetText".as_ptr(), V8_kNoOOMDetails.p());
        }
        let this_2 = (*this).iterator_.op_arrow();
        ((**(this_2 as *const *const BreakIterator_vtable)).setText)(this_2, (*this).text_.op_deref());
    }
}

impl Intl {
    pub unsafe fn ToLatin1LowerTable() -> *const u8 { &raw const (*kToLower.p())[0] }

    /// Convert a Handle<String> to icu::UnicodeString
    pub unsafe fn ToICUUnicodeString(
        ret: *mut UnicodeString,
        isolate: *mut Isolate,
        string: DirectHandle<String_>,
        offset: u32,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut sap = unique_ptr_u16_array::__Cr_new_435_2f58f();
        let _sap = rt::guard(&raw mut sap);
        // Short one-byte strings can be expanded on the stack to avoid allocating a
        // temporary buffer.
        let kShortStringSize: u32 = 80;
        rt::local!(short_string_buffer, [u16; 80]);
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut flat,
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        // We read the length from the heap, so it may be untrusted (in the sandbox
        // attacker model) and we therefore need to use an unsigned int here when
        // comparing it against the kShortStringSize.
        let length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let uchar_buffer: *const u16 = if String__FlatContent::IsOneByte(&raw const flat) && length <= kShortStringSize
        {
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_aef68(
                short_string_buffer as *mut u16,
                String__FlatContent::ToOneByteVector(&raw const flat).begin(),
                length as usize,
            );
            short_string_buffer as *const u16
        } else {
            GetUCharBufferFromFlat(&raw const flat, &raw mut sap, length)
        };
        // As the length is untrusted, we should also double-check the offset here.
        // Technically it's fine for the offset to go out-of-bounds since it will
        // only cause an OOB read (not write) outside the sandbox, but we still want
        // to avoid these issues. An alternative would be for this function to
        // allocate temporary buffers inside the sandbox, then there would be no need
        // for additional bounds checks here (since we're using 32-bit sizes/offsets).
        let _cmp = CmpLEImpl_u32_u32(offset, length);
        rt::check!(_cmp, V8_Fatal, c"offset <= length");
        ctor_u16_ptr(ret, uchar_buffer.offset(offset as isize), to_icu_length(length.wrapping_sub(offset)));
    }
}

pub unsafe fn ToICUStringPiece(isolate: *mut Isolate, string: DirectHandle<String_>, offset: u32) -> StringPiece {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut flat,
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
    if !String__FlatContent::IsOneByte(&raw const flat) {
        return StringPiece::new();
    }
    let length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let char_buffer = String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8;
    if !String_::IsAscii(char_buffer, length) {
        return StringPiece::new();
    }
    // As the length is untrusted, we should also double-check the offset here.
    // Technically it's fine for the offset to go out-of-bounds since it will
    // only cause an OOB read (not write) outside the sandbox, but we still want
    // to avoid these issues. An alternative would be for this function to
    // allocate temporary buffers inside the sandbox, then there would be no need
    // for additional bounds checks here (since we're using 32-bit sizes/offsets).
    let _cmp = CmpLEImpl_u32_u32(offset, length);
    rt::check!(_cmp, V8_Fatal, c"offset <= length");
    StringPiece::new_i8_ptr(char_buffer.offset(offset as isize), to_icu_length(length.wrapping_sub(offset)))
}

pub unsafe fn LocaleConvertCase(
    isolate: *mut Isolate,
    s: DirectHandle<String_>,
    is_to_upper: bool,
    lang: *const i8,
) -> MaybeHandle<String_> {
    let case_converter: Option<unsafe fn(*mut u16, i32, *const u16, i32, *const i8, *mut UErrorCode) -> i32> =
        if is_to_upper { Some(u_strToUpper_78_plain) } else { Some(u_strToLower_78_plain) };
    let src_length = String_::length(s.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut dest_length = src_length;
    let mut status: UErrorCode = 0;
    let mut result = Handle::<SeqTwoByteString>::new();
    let mut sap = unique_ptr_u16_array::__Cr_new_435_2f58f();
    let _sap = rt::guard(&raw mut sap);
    if dest_length == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // This is not a real loop. It'll be executed only once (no overflow) or
    // twice (overflow).
    for _ in 0..2i32 {
        // Case conversion can increase the string length (e.g. sharp-S => SS) so
        // that we have to handle RangeError exceptions here.
        if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            dest_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut flat,
            s.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        let src = GetUCharBufferFromFlat(&raw const flat, &raw mut sap, src_length);
        status = U_ZERO_ERROR;
        dest_length = from_icu_length(rt::known(case_converter)(
            SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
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
    // In most cases, the output will fill the destination buffer completely
    // leading to an unterminated string (U_STRING_NOT_TERMINATED_WARNING).
    // Only in rare cases, it'll be shorter than the destination buffer and
    // |result| has to be truncated.
    if status == U_STRING_NOT_TERMINATED_WARNING {
        return MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result);
    }
    MaybeHandle::<String_>::new_T_39::<String_>(SeqString::Truncate(
        isolate,
        Handle::<SeqString>::new_T_172::<SeqTwoByteString>(result),
        dest_length,
    ))
}

impl Intl {
    /// A stripped-down version of ConvertToLower that can only handle flat one-byte
    /// strings and does not allocate. Note that {src} could still be, e.g., a
    /// one-byte sliced string with a two-byte parent string.
    /// Called from TF builtins.
    pub unsafe fn ConvertOneByteToLower(
        src: internal_Tagged_c3d49<String_>,
        dst: internal_Tagged_c3d49<String_>,
    ) -> internal_Tagged_c3d49<String_> {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let length = String_::length(src.op_arrow());
        let mut src_flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut src_flat, src.op_arrow(), &raw const no_gc);
        let dst_data = SeqOneByteString::GetChars(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                dst,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const src_flat) {
            let src_data = String__FlatContent::ToOneByteVector(&raw const src_flat).begin();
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
            let src_data = String__FlatContent::ToUC16Vector(&raw const src_flat).begin();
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

    pub unsafe fn ConvertToLower(isolate: *mut Isolate, s: DirectHandle<String_>) -> MaybeHandle<String_> {
        if !String_::IsOneByteRepresentation(s.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // Use a slower implementation for strings with characters beyond U+00FF.
            return LocaleConvertCase(isolate, s, false, rt::EMPTY.as_ptr());
        }
        let length = String_::length(s.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // We depend here on the invariant that the length of a Latin1
        // string is invariant under ToLowerCase, and the result always
        // fits in the Latin1 range in the *root locale*. It does not hold
        // for ToUpperCase even in the root locale.

        // Scan the string for uppercase and non-ASCII characters for strings
        // shorter than a machine-word without any memory allocation overhead.
        // TODO(jshin): Apply this to a longer input by breaking FastAsciiConvert()
        // to two parts, one for scanning the prefix with no change and the other for
        // handling ASCII-only characters.

        let is_short = length < size_of::<usize>() as u32;
        if is_short {
            let is_lower_ascii = FindFirstUpperOrNonAscii(s.internal_op_deref_const_6bcd5(), length) == length;
            if is_lower_ascii {
                return MaybeHandle::<String_>::new_T_39::<String_>(indirect_handle_Isolate_ptr::<String_>(s, isolate));
            }
        }
        let result = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        MaybeHandle::<String_>::new_T_39::<String_>(internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
            Self::ConvertOneByteToLower(
                s.internal_op_deref_const_6bcd5(),
                <internal_Tagged_c3d49<String_>>::internal_new_T_768_2b277::<SeqOneByteString>(
                    result.internal_op_deref_const_6bcd5(),
                ),
            ),
            isolate,
        ))
    }

    pub unsafe fn ConvertToUpper(isolate: *mut Isolate, s: DirectHandle<String_>) -> MaybeDirectHandle<String_> {
        let length = String_::length(s.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if String_::IsOneByteRepresentation(s.op_arrow().internal_op_arrow_const_e867b().op_arrow()) && length > 0 {
            let mut prefix: u32 = 0;
            {
                let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                let mut flat = rt::room!(String__FlatContent);
                String_::GetFlatContent(
                    &raw mut flat,
                    s.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    &raw const no_gc,
                );
                if String__FlatContent::IsOneByte(&raw const flat) {
                    prefix = FastAsciiCasePrefixLength_ToUppercase(
                        String__FlatContent::ToOneByteVector(&raw const flat).begin() as *const i8,
                        length,
                    );
                    if prefix == length {
                        return MaybeDirectHandle::<String_>::new_T_263::<String_>(indirect_handle_Isolate_ptr::<
                            String_,
                        >(
                            s, isolate
                        ));
                    }
                }
            }
            let mut result =
                FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    length,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked();
            let mut sharp_s_count: u32 = 0;
            let is_result_single_byte: bool = {
                let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                let mut flat = rt::room!(String__FlatContent);
                String_::GetFlatContent(
                    &raw mut flat,
                    s.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    &raw const no_gc,
                );
                let dest = SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc);
                if String__FlatContent::IsOneByte(&raw const flat) {
                    let src = String__FlatContent::ToOneByteVector(&raw const flat);
                    rt::memcpy(
                        SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc)
                            as *mut rt::c_void,
                        src.begin() as *const rt::c_void,
                        prefix as usize,
                    );
                    let ascii_prefix_length = FastAsciiConvert_ToUppercase(
                        (SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc)
                            as *mut i8)
                            .offset(prefix as isize),
                        (src.begin() as *const i8).offset(prefix as isize),
                        length.wrapping_sub(prefix),
                    )
                    .wrapping_add(prefix);
                    if ascii_prefix_length == length {
                        return MaybeDirectHandle::<String_>::new_T_263::<SeqOneByteString>(result);
                    }
                    // If not ASCII, we keep the result up to index_to_first_unprocessed and
                    // process the rest.
                    ToUpperOneByte_u8(
                        src.SubVector(ascii_prefix_length as usize, length as usize),
                        dest.offset(ascii_prefix_length as isize),
                        &raw mut sharp_s_count,
                    )
                } else {
                    let src = String__FlatContent::ToUC16Vector(&raw const flat);
                    if ToUpperFastASCII(src, DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(result)) {
                        return MaybeDirectHandle::<String_>::new_T_263::<SeqOneByteString>(result);
                    }
                    ToUpperOneByte_u16(src, dest, &raw mut sharp_s_count)
                }
            };
            // Go to the full Unicode path if there are characters whose uppercase
            // is beyond the Latin-1 range (cannot be represented in OneByteString).
            if !is_result_single_byte {
                return MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(LocaleConvertCase(
                    isolate,
                    s,
                    true,
                    rt::EMPTY.as_ptr(),
                ));
            }
            if sharp_s_count == 0 {
                return MaybeDirectHandle::<String_>::new_T_263::<SeqOneByteString>(result);
            }
            // We have sharp_s_count sharp-s characters, but the result is still
            // in the Latin-1 range.
            if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length.wrapping_add(sharp_s_count),
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut flat = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut flat,
                s.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            if String__FlatContent::IsOneByte(&raw const flat) {
                ToUpperWithSharpS_u8(
                    String__FlatContent::ToOneByteVector(&raw const flat),
                    DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(result),
                );
            } else {
                ToUpperWithSharpS_u16(
                    String__FlatContent::ToUC16Vector(&raw const flat),
                    DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(result),
                );
            }
            return MaybeDirectHandle::<String_>::new_T_263::<SeqOneByteString>(result);
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(LocaleConvertCase(isolate, s, true, rt::EMPTY.as_ptr()))
    }

    /// Get the name of the numbering system from locale.
    /// ICU doesn't expose numbering system in any way, so we have to assume that
    /// for given locale NumberingSystem constructor produces the same digits as
    /// NumberFormat/Calendar would.
    pub unsafe fn GetNumberingSystem(ret: *mut basic_string<i8>, icu_locale: *const Locale) {
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        let mut status = U_ZERO_ERROR;
        let mut numbering_system = unique_ptr_NumberingSystem::new_165(
            icu_78_createInstance_Locale_ref_UErrorCode_ref_aa568(icu_locale, &raw mut status),
        );
        let _numbering_system = rt::guard(&raw mut numbering_system);
        if U_SUCCESS(status) != 0 && isAlgorithmic(numbering_system.op_arrow()) == 0 {
            <basic_string<i8>>::ctor_0(
                ret,
                icu_78_getName_const_da6f2(numbering_system.op_arrow()),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        <basic_string<i8>>::ctor_0(ret, c"latn".as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

pub unsafe fn CreateICULocale(ret: *mut Maybe<Locale>, bcp47_locale: *const basic_string<i8>) {
    // Convert BCP47 into ICU locale format.
    let mut status = U_ZERO_ERROR;
    rt::local!(icu_locale, Locale);
    forLanguageTag(icu_locale, StringPiece::new_string_ref(bcp47_locale), &raw mut status);
    let _icu_locale = rt::guard(icu_locale);
    if U_FAILURE(status) != 0 || Locale::isBogus(icu_locale) != 0 {
        Nothing_Locale(ret);
        return;
    }
    Just_Locale(ret, icu_locale);
}

impl Intl {
    /// Helper function to convert a UnicodeString to a Handle<String>
    pub unsafe fn ToString(isolate: *mut Isolate, string: *const UnicodeString) -> MaybeHandle<String_> {
        Factory::NewStringFromTwoByte(
            Isolate::factory(isolate),
            base_Vector_d161b::<u16>::new_T_usize(
                UnicodeString::getBuffer(string),
                from_icu_length(UnicodeString::length(string)) as usize,
            ),
            allocation_type::kYoung,
        )
    }

    /// Helper function to convert a substring of UnicodeString to a Handle<String>
    pub unsafe fn ToString_i32(
        isolate: *mut Isolate,
        string: *const UnicodeString,
        begin: i32,
        end: i32,
    ) -> MaybeDirectHandle<String_> {
        rt::temp!(t_1, UnicodeString);
        UnicodeString::tempSubStringBetween(t_1.p(), string, begin, end);
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Self::ToString(isolate, t_1.live()))
    }
}

pub unsafe fn InnerAddElement(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    index: u32,
    field_type_string: DirectHandle<String_>,
    value: DirectHandle<String_>,
) -> Handle<JSObject> {
    // let element = $array[$index] = {
    //   type: $field_type_string,
    //   value: $value
    // }
    // return element;
    let factory = Isolate::factory(isolate);
    let element = Factory::NewJSObject(
        factory,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(element),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_type_string_1a9bb(factory as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::new_T_669::<String_>(field_type_string),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(element),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::new_T_669::<String_>(value),
        NONE,
    );
    // TODO(victorgomes): Temporarily forcing a fatal error here in case of
    // overflow, until Intl::AddElement can handle exceptions.
    if JSObject::AddDataElement(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
        index,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(element),
        NONE,
    )
    .v8_IsNothing_const_179c1()
    {
        rt::fatal!(V8_Fatal, c"Fatal JavaScript invalid size error when adding element");
    }
    element
}

impl Intl {
    /// A helper function to implement formatToParts which add element to array as
    /// $array[$index] = { type: $field_type_string, value: $value }
    pub unsafe fn AddElement(
        isolate: *mut Isolate,
        array: DirectHandle<JSArray>,
        index: u32,
        field_type_string: DirectHandle<String_>,
        value: DirectHandle<String_>,
    ) {
        // Same as $array[$index] = {type: $field_type_string, value: $value};
        InnerAddElement(isolate, array, index, field_type_string, value);
    }

    /// A helper function to implement formatToParts which add element to array as
    /// $array[$index] = {
    ///   type: $field_type_string, value: $value,
    ///   $additional_property_name: $additional_property_value
    /// }
    pub unsafe fn AddElement_DirectHandle_String_(
        isolate: *mut Isolate,
        array: DirectHandle<JSArray>,
        index: u32,
        field_type_string: DirectHandle<String_>,
        value: DirectHandle<String_>,
        additional_property_name: DirectHandle<String_>,
        additional_property_value: DirectHandle<String_>,
    ) {
        // Same as $array[$index] = {
        //   type: $field_type_string, value: $value,
        //   $additional_property_name: $additional_property_value
        // }
        let element = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InnerAddElement(
            isolate,
            array,
            index,
            field_type_string,
            value,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            element,
            DirectHandle::<Name>::new_T_669::<String_>(additional_property_name),
            DirectHandle::<Object>::new_T_669::<String_>(additional_property_value),
            NONE,
        );
    }
}

/// Build the shortened locale; eg, convert xx_Yyyy_ZZ  to xx_ZZ.
///
/// If locale has a script tag then return true and the locale without the
/// script else return false and an empty string.
pub unsafe fn RemoveLocaleScriptTag(
    icu_locale: *const basic_string<i8>,
    locale_less_script: *mut basic_string<i8>,
) -> bool {
    rt::local!(new_locale, Locale);
    createCanonical(new_locale, <basic_string<i8>>::__Cr_c_str_const_e0295(icu_locale));
    let _new_locale = rt::guard(new_locale);
    let icu_script = getScript(new_locale);
    if icu_script.is_null() || rt::strlen(icu_script) == 0 {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor(t_1.p());
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(locale_less_script, t_1.live());
        }
        return false;
    }
    let icu_language = getLanguage(new_locale);
    let icu_country = getCountry(new_locale);
    rt::local!(short_locale, Locale);
    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
        short_locale,
        icu_language,
        icu_country,
        std::ptr::null::<i8>(),
        std::ptr::null::<i8>(),
    );
    let _short_locale = rt::guard(short_locale);
    <basic_string<i8>>::op_assign_i8_ptr(locale_less_script, icu_78_getName_const_1aa0f(short_locale));
    true
}

pub unsafe fn ValidateResource(locale: *mut Locale, path: *const i8, key: *const i8) -> bool {
    let mut result = false;
    let mut status = U_ZERO_ERROR;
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
            rt::local!(without_country, basic_string<i8>);
            <basic_string<i8>>::ctor_0(without_country, getLanguage(locale), rt::zeroed!(allocator<i8>));
            let _without_country = rt::guard(without_country);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                without_country,
                <basic_string<i8>>::append(
                    <basic_string<i8>>::append(without_country, c"-".as_ptr()),
                    getScript(locale),
                ),
            );
            return {
                rt::temp!(t_1, Locale);
                ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                    t_1.p(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(without_country),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                ValidateResource(t_1.live(), path, key)
            };
        } else if *getCountry(locale).add(0) != 0 || *getScript(locale).add(0) != 0 {
            // Fallback to try with only language.
            rt::local!(language, basic_string<i8>);
            <basic_string<i8>>::ctor_0(language, getLanguage(locale), rt::zeroed!(allocator<i8>));
            let _language = rt::guard(language);
            return {
                rt::temp!(t_2, Locale);
                ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                    t_2.p(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(language),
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
    /// Build a set of ICU locales from a list of Locales. If there is a locale
    /// with a script tag then the locales also include a locale without the
    /// script; eg, pa_Guru_IN (language=Panjabi, script=Gurmukhi, country-India)
    /// would include pa_IN.
    pub unsafe fn BuildLocaleSet(
        ret: *mut set_string,
        icu_available_locales: *const vector_string,
        path: *const i8,
        validate_key: *const i8,
    ) {
        set_string::ctor(ret);
        let _locales = rt::guard(ret);
        for locale in rt::each(
            vector_string::begin_const(icu_available_locales).__i_,
            vector_string::end_const(icu_available_locales).__i_,
        ) {
            if !path.is_null() || !validate_key.is_null() {
                if {
                    rt::temp!(t_1, Locale);
                    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                        t_1.p(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(locale),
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
                        rt::temp!(t_2, Locale);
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
            rt::local!(shortened_locale, basic_string<i8>);
            <basic_string<i8>>::ctor(shortened_locale);
            let _shortened_locale = rt::guard(shortened_locale);
            if RemoveLocaleScriptTag(locale, shortened_locale) {
                replace(
                    <basic_string<i8>>::__Cr_begin_97e26(shortened_locale),
                    <basic_string<i8>>::end(shortened_locale),
                    &(b'_' as i8),
                    &(b'-' as i8),
                );
                set_string::__Cr_insert_string_ref_b454c(ret, shortened_locale);
            }
        }
        core::mem::forget(_locales);
    }

    pub unsafe fn ToLanguageTag(ret: *mut Maybe<basic_string<i8>>, locale: *const Locale) {
        let mut status = U_ZERO_ERROR;
        let mut res = rt::room!(basic_string<i8>);
        Locale::toLanguageTag_string(&raw mut res, locale, &raw mut status);
        let _res = rt::guard(&raw mut res);
        if U_FAILURE(status) != 0 {
            Nothing_string(ret);
            return;
        }
        Just_string(ret, &raw const res);
    }

    /// In ECMA 402 v1, Intl constructors supported a mode of operation
    /// where calling them with an existing object as a receiver would
    /// transform the receiver into the relevant Intl instance with all
    /// internal slots. In ECMA 402 v2, this capability was removed, to
    /// avoid adding internal slots on existing objects. In ECMA 402 v3,
    /// the capability was re-added as "normative optional" in a mode
    /// which chains the underlying Intl instance on any object, when the
    /// constructor is called
    ///
    /// See https://tc39.es/ecma402/#legacy-constructor.
    pub unsafe fn LegacyUnwrapReceiver(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        constructor: DirectHandle<JSFunction>,
        has_initialized_slot: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut obj_ordinary_has_instance = DirectHandle::<Object>::new();
        if !Object::OrdinaryHasInstance(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSFunction>(constructor),
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
        )
        .internal_To_T_const_85_50569(&raw mut obj_ordinary_has_instance)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let ordinary_has_instance =
            Object::BooleanValue::<Isolate>(obj_ordinary_has_instance.internal_op_deref_const_1a7e3(), isolate);
        // 2. If receiver does not have an [[Initialized...]] internal slot
        //    and ? OrdinaryHasInstance(constructor, receiver) is true, then
        if !has_initialized_slot && ordinary_has_instance {
            // 2. a. Let new_receiver be ? Get(receiver, %Intl%.[[FallbackSymbol]]).
            let mut new_receiver = DirectHandle::<Object>::new();
            if !JSReceiver::GetProperty_DirectHandle_Name(
                isolate,
                receiver,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_intl_fallback_symbol_4596a(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .internal_To_T_const_85_50569(&raw mut new_receiver)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(new_receiver);
        }
        MaybeDirectHandle::<Object>::new_T_259::<JSReceiver>(receiver)
    }
}

pub unsafe fn IsTwoLetterLanguage(locale: basic_string_view<i8, char_traits_i8>) -> bool {
    // Two letters, both in range 'a'-'z'...
    locale.length() == 2 && IsAsciiLower_i8(*locale.op_index(0)) && IsAsciiLower_i8(*locale.op_index(1))
}

pub unsafe fn IsDeprecatedOrLegacyLanguage(locale: basic_string_view<i8, char_traits_i8>) -> bool {
    //  Check if locale is one of the deprecated language tags:
    //  Check if locale is one of the legacy language tags:
    op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"in".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"iw".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"ji".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"jw".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"mo".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"sh".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"tl".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        locale,
        basic_string_view::<i8, char_traits_i8> { __data_: c"no".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    )
}

pub unsafe fn IsStructurallyValidLanguageTag(tag: basic_string_view<i8, char_traits_i8>) -> bool {
    JSLocale::StartsWithUnicodeLanguageId(tag)
}

pub unsafe fn CanonicalizeLanguageTag(
    ret: *mut Maybe<basic_string<i8>>,
    isolate: *mut Isolate,
    locale_in: DirectHandle<Object>,
) {
    let mut locale_str = DirectHandle::<String_>::new();
    // This does part of the validity checking spec'ed in CanonicalizeLocaleList:
    // 7c ii. If Type(kValue) is not String or Object, throw a TypeError
    // exception.
    // 7c iii. Let tag be ? ToString(kValue).
    // 7c iv. If IsStructurallyValidLanguageTag(tag) is false, throw a
    // RangeError exception.

    if IsString(locale_in.internal_op_deref_const_1a7e3()) {
        locale_str =
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(locale_in, SourceLocation::CurrentIfDebug());
    } else if IsJSReceiver(locale_in.internal_op_deref_const_1a7e3()) {
        if !Object::ToString_Object_DirectHandle(isolate, locale_in).internal_To_T_const_289_0bbc7(&raw mut locale_str)
        {
            Maybe::<basic_string<i8>>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
            return;
        }
    } else {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate), message_template::kLanguageID)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        Maybe::<basic_string<i8>>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
        return;
    }
    rt::local!(locale, basic_string<i8>);
    String_::ToStdString(locale, locale_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _locale = rt::guard(locale);
    Intl::ValidateAndCanonicalizeUnicodeLocaleId(ret, isolate, <basic_string<i8>>::to_string_view(locale));
}

impl Intl {
    /// Validate and canonicalize the locale.
    /// https://tc39.es/ecma402/#sec-isstructurallyvalidlanguagetag
    /// https://tc39.es/ecma402/#sec-canonicalizeunicodelocaleid
    pub unsafe fn ValidateAndCanonicalizeUnicodeLocaleId(
        ret: *mut Maybe<basic_string<i8>>,
        isolate: *mut Isolate,
        locale_in: basic_string_view<i8, char_traits_i8>,
    ) {
        if !IsStructurallyValidLanguageTag(locale_in) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(Isolate::factory(isolate), locale_in, allocation_type::kYoung)
                            .ToHandleChecked(),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<basic_string<i8>>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
            return;
        }
        rt::local!(locale, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(locale, locale_in, rt::zeroed!(allocator<i8>));
        let _locale = rt::guard(locale);
        // Optimize for the most common case: a 2-letter language code in the
        // canonical form/lowercase that is not one of the deprecated codes
        // (in, iw, ji, jw). Don't check for ~70 of 3-letter deprecated language
        // codes. Instead, let them be handled by ICU in the slow path. However,
        // fast-track 'fil' (3-letter canonical code).
        if (IsTwoLetterLanguage(<basic_string<i8>>::to_string_view(locale))
            && !IsDeprecatedOrLegacyLanguage(<basic_string<i8>>::to_string_view(locale)))
            || op_eq_i8_char_traits_i8_allocator_i8(locale, c"fil".as_ptr())
        {
            Just_string(ret, locale);
            return;
        }
        // Because per BCP 47 2.1.1 language tags are case-insensitive, lowercase
        // the input before any more check.
        transform_9533(
            <basic_string<i8>>::__Cr_begin_97e26(locale),
            <basic_string<i8>>::end(locale),
            <basic_string<i8>>::__Cr_begin_97e26(locale),
            Some(ToAsciiLower),
        );
        // // ECMA 402 6.2.3
        // TODO(jshin): uloc_{for,to}LanguageTag can fail even for a structurally
        // valid language tag if it's too long (much longer than 100 chars). Even if
        // we allocate a longer buffer, ICU will still fail if it's too long. Either
        // propose to Ecma 402 to put a limit on the locale length or change ICU to
        // handle long locale names better. See
        // https://unicode-org.atlassian.net/browse/ICU-13417
        let mut error = U_ZERO_ERROR;
        // uloc_forLanguageTag checks the structural validity. If the input BCP47
        // language tag is parsed all the way to the end, it indicates that the input
        // is structurally valid. Due to a couple of bugs, we can't use it
        // without Chromium patches or ICU 62 or earlier.
        rt::local!(icu_locale, Locale);
        forLanguageTag(icu_locale, StringPiece::new_string_ref(locale), &raw mut error);
        let _icu_locale = rt::guard(icu_locale);
        if U_FAILURE(error) != 0 || Locale::isBogus(icu_locale) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(
                            Isolate::factory(isolate),
                            <basic_string<i8>>::to_string_view(locale),
                            allocation_type::kYoung,
                        )
                        .ToHandleChecked(),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<basic_string<i8>>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
            return;
        }
        // Use LocaleBuilder to validate locale.
        {
            rt::temp!(t_2, LocaleBuilder);
            rt::temp!(t_1, Locale);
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
            icu_78_op_assign_Locale_ref_b9a73(icu_locale, t_1.live());
        }
        canonicalize(icu_locale, &raw mut error);
        if U_FAILURE(error) != 0 || Locale::isBogus(icu_locale) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(
                            Isolate::factory(isolate),
                            <basic_string<i8>>::to_string_view(locale),
                            allocation_type::kYoung,
                        )
                        .ToHandleChecked(),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<basic_string<i8>>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
            return;
        }
        rt::local!(maybe_to_language_tag, Maybe<basic_string<i8>>);
        Self::ToLanguageTag(maybe_to_language_tag, icu_locale);
        let _maybe_to_language_tag = rt::guard(maybe_to_language_tag);
        if Maybe::<basic_string<i8>>::v8_IsNothing_const_6c7a1(maybe_to_language_tag) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate),
                        message_template::kInvalidLanguageTag,
                        Factory::NewStringFromUtf8(
                            Isolate::factory(isolate),
                            <basic_string<i8>>::to_string_view(locale),
                            allocation_type::kYoung,
                        )
                        .ToHandleChecked(),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<basic_string<i8>>::v8_ctor_NullMaybeType_95a19(ret, kNullMaybe);
            return;
        }
        Maybe::<basic_string<i8>>::ctor_Maybe_string_ref(ret, maybe_to_language_tag);
    }

    /// https://tc39.es/ecma402/#sec-canonicalizelocalelist
    /// {only_return_one_result} is an optimization for callers that only
    /// care about the first result.
    pub unsafe fn CanonicalizeLocaleList(
        ret: *mut Maybe<vector_string>,
        isolate: *mut Isolate,
        locales: DirectHandle<Object>,
        only_return_one_result: bool,
    ) {
        // 1. If locales is undefined, then
        if IsUndefined(locales.internal_op_deref_const_1a7e3()) {
            // 1a. Return a new empty List.
            v8_Just_T_148_aad59::<basic_string<i8>>(ret, &mut rt::scoped(vector_string::new()).0);
            return;
        }
        // 2. Let seen be a new empty List.
        let mut seen = vector_string::new();
        let _seen = rt::guard(&raw mut seen);
        // 3. If Type(locales) is String or locales has an [[InitializedLocale]]
        // internal slot,  then
        if IsJSLocale(locales.internal_op_deref_const_1a7e3()) {
            // Since this value came from JSLocale, which is already went though the
            // CanonializeLanguageTag process once, therefore there are no need to
            // call CanonializeLanguageTag again.
            {
                rt::temp!(t_1, basic_string<i8>);
                JSLocale::ToString(
                    t_1.p(),
                    internal_Cast_T_SourceLocation_520_cef79::<Object, JSLocale>(
                        locales,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut seen, t_1.live());
            }
            Just_vector_string(ret, &raw const seen);
            return;
        }
        if IsString(locales.internal_op_deref_const_1a7e3()) {
            // 3a. Let O be CreateArrayFromList(« locales »).
            // Instead of creating a one-element array and then iterating over it,
            // we inline the body of the iteration:
            rt::local!(canonicalized_tag, basic_string<i8>);
            <basic_string<i8>>::ctor(canonicalized_tag);
            let _canonicalized_tag = rt::guard(canonicalized_tag);
            if {
                rt::temp!(t_2, Maybe<basic_string<i8>>);
                CanonicalizeLanguageTag(t_2.p(), isolate, locales);
                !Maybe::<basic_string<i8>>::To_string_ptr(t_2.live(), canonicalized_tag)
            } {
                v8_Nothing_135_280d5::<basic_string<i8>>(ret);
                return;
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut seen, canonicalized_tag);
            Just_vector_string(ret, &raw const seen);
            return;
        }
        // 4. Else,
        // 4a. Let O be ? ToObject(locales).
        let mut o = DirectHandle::<JSReceiver>::new();
        if !Object::ToObject_Object_DirectHandle(isolate, locales, std::ptr::null::<i8>())
            .internal_To_T_const_289_0bbc7(&raw mut o)
        {
            *ret = Maybe::<vector_string>::v8_new_NullMaybeType_76baa(kNullMaybe);
            return;
        }
        // 5. Let len be ? ToLength(? Get(O, "length")).
        let mut length_obj = DirectHandle::<Object>::new();
        if !Object::GetLengthFromArrayLike(isolate, o).internal_To_T_const_289_0bbc7(&raw mut length_obj) {
            *ret = Maybe::<vector_string>::v8_new_NullMaybeType_76baa(kNullMaybe);
            return;
        }
        // TODO(jkummerow): Spec violation: strictly speaking, we have to iterate
        // up to 2^53-1 if {length_obj} says so. Since cases above 2^32 probably
        // don't happen in practice (and would be very slow if they do), we'll keep
        // the code simple for now by using a saturating to-uint32 conversion.
        let raw_length = Object::NumberValue_Tagged_Object(length_obj.internal_op_deref_const_1a7e3());
        let len: u32 = if raw_length >= kMaxUInt32 as f64 { kMaxUInt32 } else { rt::f64_to_u32(raw_length) };
        // 6. Let k be 0.
        // 7. Repeat, while k < len
        for k in 0..len {
            // 7a. Let Pk be ToString(k).
            // 7b. Let kPresent be ? HasProperty(O, Pk).
            rt::local!(it, LookupIterator);
            LookupIterator::ctor(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(o),
                k as usize,
                LookupIterator::DEFAULT,
            );
            let maybe_found = JSReceiver::HasProperty(it);
            if maybe_found.v8_IsEmpty_const_ccf13() {
                v8_Nothing_135_280d5::<basic_string<i8>>(ret);
                return;
            }
            // 7c. If kPresent is true, then
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_found) {
                continue;
            }
            // 7c i. Let kValue be ? Get(O, Pk).
            let mut k_value = DirectHandle::<Object>::new();
            if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut k_value) {
                *ret = Maybe::<vector_string>::v8_new_NullMaybeType_76baa(kNullMaybe);
                return;
            }
            // 7c ii. If Type(kValue) is not String or Object, throw a TypeError
            // exception.
            // 7c iii. If Type(kValue) is Object and kValue has an [[InitializedLocale]]
            // internal slot, then
            rt::local!(canonicalized_tag, basic_string<i8>);
            <basic_string<i8>>::ctor(canonicalized_tag);
            let _canonicalized_tag_2 = rt::guard(canonicalized_tag);
            if IsJSLocale(k_value.internal_op_deref_const_1a7e3()) {
                // 7c iii. 1. Let tag be kValue.[[Locale]].
                {
                    rt::temp!(t_3, basic_string<i8>);
                    JSLocale::ToString(
                        t_3.p(),
                        internal_Cast_T_SourceLocation_520_cef79::<Object, JSLocale>(
                            k_value,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(canonicalized_tag, t_3.live());
                }
                // 7c iv. Else,
            } else {
                // 7c iv 1. Let tag be ? ToString(kValue).
                // 7c v. If IsStructurallyValidLanguageTag(tag) is false, throw a
                // RangeError exception.
                // 7c vi. Let canonicalizedTag be CanonicalizeLanguageTag(tag).
                if {
                    rt::temp!(t_4, Maybe<basic_string<i8>>);
                    CanonicalizeLanguageTag(t_4.p(), isolate, k_value);
                    !Maybe::<basic_string<i8>>::To_string_ptr(t_4.live(), canonicalized_tag)
                } {
                    v8_Nothing_135_280d5::<basic_string<i8>>(ret);
                    return;
                }
            }
            // 7c vi. If canonicalizedTag is not an element of seen, append
            // canonicalizedTag as the last element of seen.
            if __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
                find___wrap_iter_string_ptr_string(
                    vector_string::begin(&raw mut seen),
                    vector_string::end(&raw mut seen),
                    canonicalized_tag,
                ),
                vector_string::end(&raw mut seen),
            ) {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut seen, canonicalized_tag);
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

    /// https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    /// https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
    pub unsafe fn LocaleRequiresSpecialCaseMapping(locale: basic_string_view<i8, char_traits_i8>) -> bool {
        let dash = locale.find(b'-' as i8, 0);
        let language = locale.__Cr_substr_usize_usize_const_620df(0, dash);
        for special_locale in rt::values_in(Intl_kCaseMappingSpecialLocales.p()) {
            if op_eq_i8_char_traits_i8_1(language, special_locale) {
                return true;
            }
        }
        false
    }

    pub unsafe fn StringLocaleConvertCase(
        isolate: *mut Isolate,
        mut s: DirectHandle<String_>,
        to_upper: bool,
        locales: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        let mut requested_locales = vector_string::new();
        let _requested_locales = rt::guard(&raw mut requested_locales);
        if {
            rt::temp!(t_1, Maybe<vector_string>);
            Self::CanonicalizeLocaleList(t_1.p(), isolate, locales, true);
            !Maybe::<vector_string>::To_vector_string_ptr(t_1.live(), &raw mut requested_locales)
        } {
            return MaybeDirectHandle::<String_>::new();
        }
        let mut requested_locale =
            <basic_string<i8>>::to_string_view(if vector_string::empty(&raw const requested_locales) {
                Isolate::DefaultLocale(isolate)
            } else {
                vector_string::op_index(&raw mut requested_locales, 0)
            });
        let dash = requested_locale.find(b'-' as i8, 0);
        if dash != usize::MAX {
            requested_locale = requested_locale.__Cr_substr_usize_usize_const_620df(0, dash);
        }
        // Primary language tag can be up to 8 characters long in theory.
        // https://tools.ietf.org/html/bcp47#section-2.2.1
        s = String_::Flatten_String__DirectHandle(isolate, s, allocation_type::kYoung);
        // All the languages requiring special-handling have two-letter codes.
        // Note that we have to check for '!= 2' here because private-use language
        // tags (x-foo) or grandfathered irregular tags (e.g. i-enochian) would have
        // only 'x' or 'i' when they get here.
        if requested_locale.length() != 2 {
            if to_upper {
                return Self::ConvertToUpper(isolate, s);
            }
            return MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Self::ConvertToLower(isolate, s));
        }
        // TODO(jshin): Consider adding a fast path for ASCII or Latin-1. The fastpath
        // in the root locale needs to be adjusted for az, lt and tr because even case
        // mapping of ASCII range characters are different in those locales.
        // Greek (el) does not require any adjustment.
        if Self::LocaleRequiresSpecialCaseMapping(requested_locale) {
            rt::temp!(t_2, basic_string<i8>);
            MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(LocaleConvertCase(
                isolate,
                s,
                to_upper,
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    <basic_string<i8>>::ctor_string_view_0(t_2.p(), requested_locale, rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
            ))
        } else {
            if to_upper {
                return Self::ConvertToUpper(isolate, s);
            }
            MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Self::ConvertToLower(isolate, s))
        }
    }

    pub unsafe fn CompareStringsOptionsFor_Isolate(
        isolate: *mut Isolate,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> Intl_CompareStringsOptions {
        if !IsUndefined(options.internal_op_deref_const_1a7e3()) {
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
        if IsUndefined(locales.internal_op_deref_const_1a7e3()) {
            let default_locale = Isolate::DefaultLocale(isolate);
            let default_view = <basic_string<i8>>::to_string_view(default_locale);
            for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_kFastLocales.p()) {
                if op_eq_i8_char_traits_i8_1(*fast_locale, default_view) {
                    return intl_compare_strings_options::kTryFastPath;
                }
            }
            return intl_compare_strings_options::kNone;
        }
        if !IsString(locales.internal_op_deref_const_1a7e3()) {
            return intl_compare_strings_options::kNone;
        }
        let locales_string =
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(locales, SourceLocation::CurrentIfDebug());
        for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_kFastLocales.p()) {
            if String_::IsEqualTo_0_i8(
                locales_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> Intl_CompareStringsOptions {
        if !IsUndefined(options.internal_op_deref_const_1a7e3()) {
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
        if IsUndefined(locales.internal_op_deref_const_1a7e3()) {
            let default_locale = LocalIsolate::DefaultLocale(isolate);
            let default_view = <basic_string<i8>>::to_string_view(default_locale);
            for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_kFastLocales.p()) {
                if op_eq_i8_char_traits_i8_1(*fast_locale, default_view) {
                    return intl_compare_strings_options::kTryFastPath;
                }
            }
            return intl_compare_strings_options::kNone;
        }
        if !IsString(locales.internal_op_deref_const_1a7e3()) {
            return intl_compare_strings_options::kNone;
        }
        let locales_string =
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(locales, SourceLocation::CurrentIfDebug());
        for fast_locale in rt::each_in(Intl_CompareStringsOptionsFor_kFastLocales.p()) {
            if String_::IsEqualTo_0_i8_LocalIsolate_ptr(
                locales_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                VectorOf_string_view_ref(*fast_locale),
                isolate,
            ) {
                return intl_compare_strings_options::kTryFastPath;
            }
        }
        intl_compare_strings_options::kNone
    }
}

/// Lists all of the available locales that are statically known to fulfill
/// fast path conditions. See the StringLocaleCompareFastPath test as a
/// starting point to update this list.
///
/// Locale entries are roughly sorted s.t. common locales come first.
///
/// The actual conditions are verified in debug builds in
/// CollatorAllowsFastComparison.
pub static Intl_CompareStringsOptionsFor_kFastLocales: rt::Const<[basic_string_view<i8, char_traits_i8>; 22]> =
    rt::Const::new([
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"en-US".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> { __data_: c"en".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"fr".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"es".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"de".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"pt".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"it".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"ca".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"de-AT".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> { __data_: c"fi".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"id".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"id-ID".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> { __data_: c"ms".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"nl".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"pl".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"ro".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"sl".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"sv".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"sw".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> { __data_: c"vi".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"en-DE".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"en-GB".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ]);

impl Intl {
    pub unsafe fn StringLocaleCompare(
        isolate: *mut Isolate,
        string1: DirectHandle<String_>,
        string2: DirectHandle<String_>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> __Cr_optional_15d95<i32> {
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (IsString(locales.internal_op_deref_const_1a7e3())
            || IsUndefined(locales.internal_op_deref_const_1a7e3()))
            && IsUndefined(options.internal_op_deref_const_1a7e3());
        // We may be able to take the fast path, depending on the `locales` and
        // `options` arguments.
        let compare_strings_options = Self::CompareStringsOptionsFor_Isolate(isolate, locales, options);
        if can_cache {
            // Both locales and options are undefined, check the cache.
            let mut cached_icu_collator = static_pointer_cast::<Collator>(
                &mut rt::scoped(Isolate::get_cached_icu_object(
                    isolate,
                    isolate_icu_object_cache_type::kDefaultCollator,
                    locales,
                ))
                .0,
            );
            let _cached_icu_collator = rt::guard(&raw mut cached_icu_collator);
            // We may use the cached icu::Collator for a fast path.
            if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<Collator>(cached_icu_collator, std::ptr::null_mut::<rt::c_void>())
            {
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(Self::CompareStrings(
                    isolate,
                    cached_icu_collator.op_deref(),
                    string1,
                    string2,
                    compare_strings_options,
                ));
            }
        }
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::intl_collator_function(
                    Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut collator = DirectHandle::<JSCollator>::new();
        let maybe_collator = New_JSCollator(isolate, constructor, locales, options, method_name);
        if !maybe_collator.internal_ToHandle_T_const_282_87837(&raw mut collator) {
            return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        }
        let mut icu_collator = Managed::<Collator>::ptr::<{ kIcuCollatorTag }>(
            JSCollator::icu_collator(collator.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_collator = rt::guard(&raw mut icu_collator);
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                isolate_icu_object_cache_type::kDefaultCollator,
                locales,
                <shared_ptr<UMemory>>::__Cr_new_T_418_2498b::<Collator>(
                    &mut rt::scoped(Managed_Ptr::<Collator>::as_shared_ptr(&raw mut icu_collator)).0,
                ),
            );
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(Self::CompareStrings(
            isolate,
            Managed_Ptr::<Collator>::op_deref(&raw mut icu_collator),
            string1,
            string2,
            compare_strings_options,
        ))
    }
}

// Weights for the Unicode Collation Algorithm for charcodes [0x00,0x7F].
// https://unicode.org/reports/tr10/.
//
// Generated from:
//
// $ wget http://www.unicode.org/Public/UCA/latest/allkeys.txt
// $ cat ~/allkeys.txt | grep '^00[0-7].  ;' | sort | sed 's/[*.]/ /g' |\
//   sed 's/.*\[ \(.*\)\].*/\1/' | python ~/gen_weights.py
//
// Where gen_weights.py does an ordinal rank s.t. weights fit in a uint8_t:
//
//   import sys
//
//   def to_ordinal(ws):
//       weight_map = {}
//       weights_uniq_sorted = sorted(set(ws))
//       for i in range(0, len(weights_uniq_sorted)):
//           weight_map[weights_uniq_sorted[i]] = i
//       return [weight_map[x] for x in ws]
//
//   def print_weight_list(array_name, ws):
//       print("constexpr uint8_t %s[256] = {" % array_name, end = "")
//       i = 0
//       for w in ws:
//           if (i % 16) == 0:
//               print("\n  ", end = "")
//           print("%3d," % w, end = "")
//           i += 1
//       print("\n};\n")
//
//   if __name__ == "__main__":
//       l1s = []
//       l3s = []
//       for line in sys.stdin:
//           weights = line.split()
//           l1s.append(int(weights[0], 16))
//           l3s.append(int(weights[2], 16))
//       print_weight_list("kCollationWeightsL1", to_ordinal(l1s))
//       print_weight_list("kCollationWeightsL3", to_ordinal(l3s))

/// clang-format off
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

pub const kCollationWeightsLength: i32 = rt::len(kCollationWeightsL1.p()) as i32;

const _: () = assert!(kCollationWeightsLength as usize == rt::len(kCollationWeightsL3.p()));

/// Converts the result of lhs vs. rhs comparison to UCollationResult.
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
    /// The first relevant diff (L1 if exists, else L3).
    pub first_diff_at: u32,
    pub has_diff: bool,
}

impl FastCompareStringsData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { l1_result: UCOL_EQUAL, l3_result: UCOL_EQUAL, processed_until: 0, first_diff_at: 0, has_diff: false }
    }

    #[inline]
    pub unsafe fn FastCompareFailed(this: *const Self, processed_until_out: *mut u32) -> __Cr_optional_15d95<i32> {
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
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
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

/// Fast comparison is implemented for charcodes for which the L1 collation
/// weight (see kCollationWeightsL1 above) is not 0.
///
/// Note it's possible to partially process strings as long as their leading
/// characters all satisfy the above criteria. In that case, and if the L3
/// result is EQUAL, we set `processed_until_out` to the first non-processed
/// index - future processing can begin at that offset.
///
/// This fast path looks somewhat complex; mostly because it combines multiple
/// passes into one. The pseudo-code for simplified multi-pass algorithm is:
///
/// {
///   // We can only fast-compare a certain subset of the ASCII range.
///   // Additionally, unicode characters can change the meaning of preceding
///   // characters, for example: "o\u0308" is treated like "ö".
///   //
///   // Note, in the actual single-pass algorithm below, we tolerate non-ASCII
///   // contents outside the relevant range.
///   for (int i = 0; i < string1.length; i++) {
///     if (!CanFastCompare(string1[i])) return {};
///   }
///   for (int i = 0; i < string2.length; i++) {
///     if (!CanFastCompare(string2[i])) return {};
///   }
///
///   // Apply L1 weights.
///   for (int i = 0; i < common_length; i++) {
///     Char1T c1 = string1[i];
///     Char2T c2 = string2[i];
///     if (L1Weight[c1] != L1Weight[c2]) {
///       return L1Weight[c1] - L1Weight[c2];
///     }
///   }
///
///   // Strings are L1-equal up to the common length; if lengths differ, the
///   // longer string is treated as 'greater'.
///   if (string1.length != string2.length) string1.length - string2.length;
///
///   // Apply L3 weights.
///   for (int i = 0; i < common_length; i++) {
///     Char1T c1 = string1[i];
///     Char2T c2 = string2[i];
///     if (L3Weight[c1] != L3Weight[c2]) {
///       return L3Weight[c1] - L3Weight[c2];
///     }
///   }
///
///   return UCOL_EQUAL;
/// }
pub unsafe fn TryFastCompareStrings(
    isolate: *mut Isolate,
    icu_collator: *const Collator,
    string1: DirectHandle<String_>,
    string2: DirectHandle<String_>,
    processed_until_out: *mut u32,
) -> __Cr_optional_15d95<i32> {
    // TODO(jgruber): We could avoid the flattening (done by the caller) as well
    // by implementing comparison through string iteration. This has visible
    // performance benefits (e.g. 7% on CDJS) but complicates the code. Consider
    // doing this in the future.
    *processed_until_out = 0;
    let length1 = String_::length(string1.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let length2 = String_::length(string2.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let common_length = length1.min(length2);
    let mut d = FastCompareStringsData::new();
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut flat1 = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut flat1,
        string1.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
    let mut flat2 = rt::room!(String__FlatContent);
    String_::GetFlatContent(
        &raw mut flat2,
        string2.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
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
        return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(d.l1_result);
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
        return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(length_result);
    }
    // L1-equal and same length, the L3 result wins.
    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(d.l3_result)
}

impl Intl {
    pub unsafe fn AsciiCollationWeightsL1() -> *const u8 { &raw const (*kCollationWeightsL1.p())[0] }

    pub unsafe fn AsciiCollationWeightsL3() -> *const u8 { &raw const (*kCollationWeightsL3.p())[0] }
}

// static
const _: () = assert!(Intl::kAsciiCollationWeightsLength == kCollationWeightsLength);

impl Intl {
    /// https://tc39.es/ecma402/#sec-collator-comparestrings
    pub unsafe fn CompareStrings(
        isolate: *mut Isolate,
        icu_collator: *const Collator,
        mut string1: DirectHandle<String_>,
        mut string2: DirectHandle<String_>,
        compare_strings_options: Intl_CompareStringsOptions,
    ) -> i32 {
        // Early return for identical strings.
        if string1.is_identical_to_711::<String_>(string2) {
            return UCOL_EQUAL;
        }
        // We cannot return early for 0-length strings because of Unicode
        // ignorable characters. See also crbug.com/1347690.

        string1 = String_::Flatten_String__DirectHandle(isolate, string1, allocation_type::kYoung);
        string2 = String_::Flatten_String__DirectHandle(isolate, string2, allocation_type::kYoung);
        let mut processed_until: u32 = 0;
        if compare_strings_options == intl_compare_strings_options::kTryFastPath {
            rt::local!(maybe_result, __Cr_optional_15d95<i32>);
            __Cr_optional_15d95::<i32>::ctor_UCollationResult_0(
                maybe_result,
                &mut TryFastCompareStrings(isolate, icu_collator, string1, string2, &raw mut processed_until),
            );
            if (*maybe_result).base.base.base.base.base.__Cr_has_value_const_bef97() {
                return *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(maybe_result);
            }
        }
        let mut result: UCollationResult = 0;
        let mut status = U_ZERO_ERROR;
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
        rt::local!(string_val1, UnicodeString);
        Self::ToICUUnicodeString(string_val1, isolate, string1, processed_until);
        let _string_val1 = rt::guard(string_val1);
        rt::local!(string_val2, UnicodeString);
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

    /// https://tc39.es/ecma402/#sup-properties-of-the-number-prototype-object
    pub unsafe fn NumberToLocaleString(
        isolate: *mut Isolate,
        num: Handle<Object>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String_> {
        let mut numeric_obj = Handle::<Object>::new();
        if !Object::ToNumeric_Object_Handle(isolate, num).internal_To_T_const_80_722a3(&raw mut numeric_obj) {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (IsString(locales.internal_op_deref_const_1a7e3())
            || IsUndefined(locales.internal_op_deref_const_1a7e3()))
            && IsUndefined(options.internal_op_deref_const_1a7e3());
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
            if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<LocalizedNumberFormatter>(
                cached_number_format,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                return JSNumberFormat::FormatNumeric(isolate, cached_number_format.get(), numeric_obj);
            }
        }
        let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::intl_number_format_function(
                    Context::native_context(Isolate::context(isolate).op_arrow()).op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut number_format = DirectHandle::<JSNumberFormat>::new();
        // 2. Let numberFormat be ? Construct(%NumberFormat%, « locales, options »).
        let stack_check = StackLimitCheck::new(isolate);
        // New<JSNumberFormat>() requires a lot of stack space.
        let kStackSpaceRequiredForNewJSNumberFormat: i32 = 16 * KB;
        if StackLimitCheck::JsHasOverflowed(&raw const stack_check, kStackSpaceRequiredForNewJSNumberFormat as usize) {
            Isolate::StackOverflow(isolate);
            return MaybeDirectHandle::<String_>::new();
        }
        if !New_JSNumberFormat(isolate, constructor, locales, options, method_name)
            .internal_To_T_const_289_0bbc7(&raw mut number_format)
        {
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let mut lfmt = Managed::<LocalizedNumberFormatter>::ptr::<{ kIcuLocalizedNumberFormatterTag }>(
            JSNumberFormat::icu_number_formatter(number_format.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let _lfmt = rt::guard(&raw mut lfmt);
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                isolate_icu_object_cache_type::kDefaultNumberFormat,
                locales,
                <shared_ptr<UMemory>>::new_LocalizedNumberFormatter_0(
                    &mut rt::scoped(Managed_Ptr::<LocalizedNumberFormatter>::as_shared_ptr(&raw mut lfmt)).0,
                ),
            );
        }
        // Return FormatNumber(numberFormat, x).

        JSNumberFormat::FormatNumeric(isolate, Managed_Ptr::<LocalizedNumberFormatter>::raw(&raw mut lfmt), numeric_obj)
    }
}

/// 22. is in « 1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500,
/// 5000 »
pub unsafe fn IsValidRoundingIncrement(value: i32) -> bool {
    match value {
        1 | 2 | 5 | 10 | 20 | 25 | 50 | 100 | 200 | 250 | 500 | 1000 | 2000 | 2500 | 5000 => true,
        _ => false,
    }
}

impl Intl {
    pub unsafe fn SetNumberFormatDigitOptions(
        isolate: *mut Isolate,
        options: DirectHandle<JSReceiver>,
        mnfd_default: i32,
        mxfd_default: i32,
        notation_is_compact: bool,
        service: *const i8,
    ) -> Maybe<Intl_NumberFormatDigitOptions> {
        let factory = Isolate::factory(isolate);
        let mut digit_options = rt::room!(Intl_NumberFormatDigitOptions);
        // 1. Let mnid be ? GetNumberOption(options, "minimumIntegerDigits,", 1, 21,
        // 1).
        let mut mnid: i32 = 1;
        if !Maybe::<i32>::v8_To_T_const_78c1d(
            &GetNumberOption(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_minimumIntegerDigits_string_77b8c(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                1,
                21,
                1,
            ),
            &raw mut mnid,
        ) {
            return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
        }
        // 2. Let mnfd be ? Get(options, "minimumFractionDigits").
        let mut mnfd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_minimumFractionDigits_string_17217(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut mnfd_obj)
        {
            return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        // 3. Let mxfd be ? Get(options, "maximumFractionDigits").
        let mut mxfd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_maximumFractionDigits_string_1a20c(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut mxfd_obj)
        {
            return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        // 4.  Let mnsd be ? Get(options, "minimumSignificantDigits").
        let mut mnsd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_minimumSignificantDigits_string_a9bf0(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut mnsd_obj)
        {
            return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        // 5. Let mxsd be ? Get(options, "maximumSignificantDigits").
        let mut mxsd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            options,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_maximumSignificantDigits_string_3bb93(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        )
        .internal_To_T_const_85_50569(&raw mut mxsd_obj)
        {
            return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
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
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_roundingIncrement_string_07407(factory as *mut FactoryBase<Factory>),
            ),
            1,
            5000,
            1,
        );
        if !Maybe::<i32>::v8_To_T_const_78c1d(
            &raw const maybe_rounding_increment,
            &raw mut digit_options.rounding_increment,
        ) {
            return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
        }
        // 8. If roundingIncrement is not in « 1, 2, 5, 10, 20, 25, 50, 100, 200, 250,
        // 500, 1000, 2000, 2500, 5000 », throw a RangeError exception.
        if !IsValidRoundingIncrement(digit_options.rounding_increment) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                        Isolate::factory(isolate),
                        message_template::kPropertyValueOutOfRange,
                        FactoryBase::<Factory>::internal_roundingIncrement_string_07407(
                            factory as *mut FactoryBase<Factory>,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        // 9. Let roundingMode be ? GetOption(options, "roundingMode", string, «
        // "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
        // "halfTrunc", "halfEven" », "halfExpand").
        let maybe_rounding_mode = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_roundingMode_string_e1a70(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<9>(&to_array_const_string_view_9(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ceil".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"floor".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"expand".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"trunc".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"halfCeil".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"halfFloor".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"halfExpand".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"halfTrunc".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"halfEven".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<9>(&__Cr_array_b7f31::<Intl_RoundingMode, 9> {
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
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_rounding_mode::kHalfExpand),
        );
        if maybe_rounding_mode.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
        }
        digit_options.rounding_mode = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_rounding_mode);
        // 10. Let roundingPriority be ? GetOption(options, "roundingPriority",
        // "string", « "auto", "morePrecision", "lessPrecision" », "auto").

        let maybe_rounding_priority = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_roundingPriority_string_917c2(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"auto".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"morePrecision".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"lessPrecision".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [
                    intl_rounding_priority::kAuto,
                    intl_rounding_priority::kMorePrecision,
                    intl_rounding_priority::kLessPrecision,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_rounding_priority::kAuto),
        );
        if maybe_rounding_priority.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
        }
        digit_options.rounding_priority = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_rounding_priority);
        // 11. Let trailingZeroDisplay be ? GetOption(options, "trailingZeroDisplay",
        // string, « "auto", "stripIfInteger" », "auto").
        let maybe_trailing_zero_display = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_trailingZeroDisplay_string_d5786(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"auto".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"stripIfInteger".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [intl_trailing_zero_display::kAuto, intl_trailing_zero_display::kStripIfInteger],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_trailing_zero_display::kAuto),
        );
        if maybe_trailing_zero_display.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
        }
        digit_options.trailing_zero_display =
            Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_trailing_zero_display);
        // 12. NOTE: All fields required by SetNumberFormatDigitOptions have now been
        // read from options. The remainder of this AO interprets the options and may
        // throw exceptions.

        // 17. If mnsd is not undefined or mxsd is not undefined, then
        // a. Set hasSd to true.
        // 18. Else,
        // a. Set hasSd to false.
        let has_sd = !IsUndefined(mnsd_obj.internal_op_deref_const_1a7e3())
            || !IsUndefined(mxsd_obj.internal_op_deref_const_1a7e3());
        // 19. If mnfd is not undefined or mxfd is not undefined, then
        // a. Set hasFd to true.
        // 22. Else,
        // a. Set hasFd to false.
        let has_fd = !IsUndefined(mnfd_obj.internal_op_deref_const_1a7e3())
            || !IsUndefined(mxfd_obj.internal_op_deref_const_1a7e3());
        // 21. Let needSd be true.
        let mut need_sd = true;
        // 22. Let needFd be true.
        let mut need_fd = true;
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
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &DefaultNumberOption(
                        isolate,
                        mnsd_obj,
                        1,
                        21,
                        1,
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_minimumSignificantDigits_string_a9bf0(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        ),
                    ),
                    &raw mut mnsd,
                ) {
                    return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
                }
                digit_options.minimum_significant_digits = mnsd;
                // ii. Set intlObj.[[MaximumSignificantDigits]] to ?
                // DefaultNumberOption(mxsd, intlObj.[[MinimumSignificantDigits]], 21,
                // 21).
                let mut mxsd: i32 = 0;
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &DefaultNumberOption(
                        isolate,
                        mxsd_obj,
                        mnsd,
                        21,
                        21,
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_maximumSignificantDigits_string_3bb93(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        ),
                    ),
                    &raw mut mxsd,
                ) {
                    return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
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
        let mxfd_str = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_maximumFractionDigits_string_1a20c(factory as *mut FactoryBase<Factory>),
        );
        // 25. If needFd is true, then
        if need_fd {
            // a. If hasFd is true, then
            if has_fd {
                let mnfd_str = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_minimumFractionDigits_string_17217(
                        factory as *mut FactoryBase<Factory>,
                    ),
                );
                // i. Let mnfd be ? DefaultNumberOption(mnfd, 0, 100, undefined).
                let mut mnfd: i32 = 0;
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &DefaultNumberOption(isolate, mnfd_obj, 0, 100, -1, mnfd_str),
                    &raw mut mnfd,
                ) {
                    return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
                }
                // ii. Let mxfd be ? DefaultNumberOption(mxfd, 0, 100, undefined).
                let mut mxfd: i32 = 0;
                if !Maybe::<i32>::v8_To_T_const_78c1d(
                    &DefaultNumberOption(isolate, mxfd_obj, 0, 100, -1, mxfd_str),
                    &raw mut mxfd,
                ) {
                    return v8_Nothing_135_40f63::<Intl_NumberFormatDigitOptions>();
                }
                // iii. If mnfd is undefined, set mnfd to min(mnfdDefault, mxfd).
                if IsUndefined(mnfd_obj.internal_op_deref_const_1a7e3()) {
                    mnfd = mnfd_default.min(mxfd);
                } else if IsUndefined(mxfd_obj.internal_op_deref_const_1a7e3()) {
                    // iv. Else if mxfd is undefined, set mxfd to max(mxfdDefault,
                    // mnfd).
                    mxfd = mxfd_default.max(mnfd);
                } else if mnfd > mxfd {
                    // v. Else if mnfd is greater than mxfd, throw a RangeError
                    // exception.
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::internal_NewRangeError_MessageTemplate_T_1090_42837::<String_>(
                                Isolate::factory(isolate),
                                message_template::kPropertyValueOutOfRange,
                                mxfd_str,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
                }
                // vi. Set intlObj.[[MinimumFractionDigits]] to mnfd.
                digit_options.minimum_fraction_digits = mnfd;
                // vii. Set intlObj.[[MaximumFractionDigits]] to mxfd.
                digit_options.maximum_fraction_digits = mxfd;
            } else {
                // b. Else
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
            // 27. Else if roundingPriority is "morePrecision", then
        } else if digit_options.rounding_priority == intl_rounding_priority::kMorePrecision {
            // i. Set intlObj.[[RoundingType]] to morePrecision.
            digit_options.rounding_type = intl_rounding_type::kMorePrecision;
            // 28. Else if roundingPriority is "lessPrecision", then
        } else if digit_options.rounding_priority == intl_rounding_priority::kLessPrecision {
            // i. Set intlObj.[[RoundingType]] to lessPrecision.
            digit_options.rounding_type = intl_rounding_type::kLessPrecision;
            // 29. Else if hasSd, then
        } else if has_sd {
            // i. Set intlObj.[[RoundingType]] to significantDigits.
            digit_options.rounding_type = intl_rounding_type::kSignificantDigits;
            // 30. Else,
        } else {
            // i.Set intlObj.[[RoundingType]] to fractionDigits.
            digit_options.rounding_type = intl_rounding_type::kFractionDigits;
        }
        // 31. If roundingIncrement is not 1, then
        if digit_options.rounding_increment != 1 {
            // a. If intlObj.[[RoundingType]] is not fractionDigits, throw a TypeError
            // exception.
            if digit_options.rounding_type != intl_rounding_type::kFractionDigits {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kBadRoundingType)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
            }
            // b. If intlObj.[[MaximumFractionDigits]] is not equal to
            // intlObj.[[MinimumFractionDigits]], throw a RangeError exception.
            if digit_options.maximum_fraction_digits != digit_options.minimum_fraction_digits {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_42837::<String_>(
                            Isolate::factory(isolate),
                            message_template::kPropertyValueOutOfRange,
                            mxfd_str,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<Intl_NumberFormatDigitOptions>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
            }
        }
        v8_Just_T_140_39007::<Intl_NumberFormatDigitOptions>(&raw const digit_options)
    }
}

/// https://tc39.es/ecma402/#sec-bestavailablelocale
pub unsafe fn BestAvailableLocale(
    ret: *mut basic_string<i8>,
    available_locales: *const set_string,
    candidate: *mut basic_string<i8>,
) {
    // 1. Let candidate be locale (passed by value).
    // 2. Repeat,
    loop {
        // 2.a. If availableLocales contains an element equal to candidate, return
        //      candidate.
        if __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            set_string::__Cr_find_string_ref_const_cbb86(available_locales, candidate),
            set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(available_locales),
        ) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, candidate);
            return;
        }
        // 2.b. Let pos be the character index of the last occurrence of "-"
        //      (U+002D) within candidate. If that character does not occur, return
        //      undefined.
        let mut pos = <basic_string<i8>>::rfind(candidate, b'-' as i8, usize::MAX);
        if pos == usize::MAX {
            <basic_string<i8>>::ctor(ret);
            return;
        }
        // 2.c. If pos ≥ 2 and the character "-" occurs at index pos-2 of candidate,
        //      decrease pos by 2.
        if pos >= 2 && *<basic_string<i8>>::__Cr_op_index_usize_7901d(candidate, pos - 2) as u8 == b'-' {
            pos -= 2;
        }
        // 2.d. Let candidate be the substring of candidate from position 0,
        //      inclusive, to position pos, exclusive.
        <basic_string<i8>>::erase_usize(candidate, pos, usize::MAX);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedLocale {
    pub no_extensions_locale: basic_string<i8>,
    pub extension: basic_string_view<i8, char_traits_i8>,
}

impl rt::Destroy for ParsedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParsedLocale) { ParsedLocale::dtor(this) }
}

impl ParsedLocale {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).no_extensions_locale);
        (*this).extension = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).no_extensions_locale); }
}

/// Returns a struct containing a bcp47 tag without unicode extensions
/// and the removed unicode extensions.
///
/// For example, given 'en-US-u-co-emoji' returns 'en-US' and
/// 'u-co-emoji'.
pub unsafe fn ParseBCP47Locale(ret: *mut ParsedLocale, locale: basic_string_view<i8, char_traits_i8>) {
    let length = locale.length();
    ParsedLocale::ctor(ret);
    let _parsed_locale = rt::guard(ret);
    // Privateuse or grandfathered locales have no extension sequences.
    if length > 1 && *locale.op_index(1) as u8 == b'-' {
        // Check to make sure that this really is a grandfathered or
        // privateuse extension. ICU can sometimes mess up the
        // canonicalization.
        <basic_string<i8>>::op_assign_string_view_0(&raw mut (*ret).no_extensions_locale, locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let unicode_extension_start = locale.__Cr_find_i8_ptr_usize_const_47807(c"-u-".as_ptr(), 0);
    // No unicode extensions found.
    if unicode_extension_start == usize::MAX {
        <basic_string<i8>>::op_assign_string_view_0(&raw mut (*ret).no_extensions_locale, locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let private_extension_start = locale.__Cr_find_i8_ptr_usize_const_47807(c"-x-".as_ptr(), 0);
    // Unicode extensions found within privateuse subtags don't count.
    if private_extension_start != usize::MAX && private_extension_start < unicode_extension_start {
        <basic_string<i8>>::op_assign_string_view_0(&raw mut (*ret).no_extensions_locale, locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let mut unicode_extension_end = length;
    // Find the end of the extension production as per the bcp47 grammar
    // by looking for '-' followed by 2 chars and then another '-'.
    let mut i = unicode_extension_start + 1;
    'outer: while i < length.wrapping_sub(2) {
        'next: {
            if *locale.op_index(i) as u8 != b'-' {
                break 'next;
            }
            if *locale.op_index(i.wrapping_add(2)) as u8 == b'-' {
                unicode_extension_end = i;
                break 'outer;
            }
            i = i.wrapping_add(2);
        }
        i = i.wrapping_add(1);
    }
    let beginning = locale.__Cr_substr_usize_usize_const_620df(0, unicode_extension_start);
    let end = locale.__Cr_substr_usize_usize_const_620df(unicode_extension_end, usize::MAX);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(
        &raw mut (*ret).no_extensions_locale,
        beginning.length().wrapping_add(end.length()),
    );
    <basic_string<i8>>::assign_string_view_0(&raw mut (*ret).no_extensions_locale, beginning);
    <basic_string<i8>>::append_string_view_0(&raw mut (*ret).no_extensions_locale, end);
    (*ret).extension = locale.__Cr_substr_usize_usize_const_620df(
        unicode_extension_start,
        unicode_extension_end.wrapping_sub(unicode_extension_start),
    );
    core::mem::forget(_parsed_locale);
}

/// https://tc39.es/ecma402/#sec-lookupsupportedlocales
pub unsafe fn LookupSupportedLocales(
    ret: *mut vector_string,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    // 1. Let subset be a new empty List.
    *ret = vector_string::new();
    let _subset = rt::guard(ret);
    // 2. For each element locale of requestedLocales in List order, do
    for locale in
        rt::each(vector_string::begin_const(requested_locales).__i_, vector_string::end_const(requested_locales).__i_)
    {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        rt::local!(no_extension_locale, basic_string<i8>);
        {
            rt::temp!(t_1, ParsedLocale);
            ParseBCP47Locale(t_1.p(), <basic_string<i8>>::to_string_view(locale));
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
                no_extension_locale,
                &raw mut (*t_1.live()).no_extensions_locale,
            );
        }
        let _no_extension_locale = rt::guard(no_extension_locale);
        // 2. b. Let availableLocale be
        //       BestAvailableLocale(availableLocales, noExtensionsLocale).
        rt::local!(available_locale, basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), no_extension_locale);
            BestAvailableLocale(available_locale, available_locales, t_2.live());
        }
        let _available_locale = rt::guard(available_locale);
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !<basic_string<i8>>::__Cr_empty_const_672c8(available_locale) {
            vector_string::__Cr_push_back_string_ref_ccded(ret, locale);
        }
    }
    // 3. Return subset.
    core::mem::forget(_subset);
}

pub unsafe fn BuildLocaleMatcher(
    ret: *mut LocaleMatcher,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    status: *mut UErrorCode,
) {
    rt::local!(default_locale, Locale);
    forLanguageTag(default_locale, StringPiece::new_string_ref(Isolate::DefaultLocale(isolate)), status);
    let _default_locale = rt::guard(default_locale);
    let mut builder = LocaleMatcher_Builder::new();
    let _builder = rt::guard(&raw mut builder);
    if U_FAILURE(*status) != 0 {
        build_const(ret, &raw const builder, status);
        return;
    }
    setDefaultLocale(&raw mut builder, default_locale);
    let mut it = set_string::__Cr_begin_const_c3da7::<__tree_node_string_void_ptr>(available_locales);
    while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
        it,
        set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(available_locales),
    ) {
        {
            *status = U_ZERO_ERROR;
            rt::local!(l, Locale);
            forLanguageTag(
                l,
                {
                    rt::local!(v_1, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(
                        v_1,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(
                            __tree_const_iterator_string_3d7e::__Cr_op_arrow_const_8eb23(&raw const it),
                        ),
                    );
                    *v_1
                },
                status,
            );
            let _l = rt::guard(l);
            // skip invalid locale such as no-NO-NY
            if U_SUCCESS(*status) != 0 {
                addSupportedLocale(&raw mut builder, l);
            }
        }
        __tree_const_iterator_string_3d7e::op_inc(&raw mut it);
    }
    build_const(ret, &raw const builder, status);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Iterator_ {
    pub base: Locale_Iterator_,
    pub locales_: *const vector_Locale,
    pub iter_: __wrap_iter<*const Locale>,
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
        !__Cr_op_eq_T_T_1f82b::<Locale>((*this).iter_, vector_Locale::cend((*this).locales_)) as i8
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *const Locale {
        __wrap_iter::<*const Locale>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).iter_, 0).op_deref()
    }
}

/// https://tc39.es/ecma402/#sec-bestfitmatcher
/// The BestFitMatcher abstract operation compares requestedLocales, which must
/// be a List as returned by CanonicalizeLocaleList, against the locales in
/// availableLocales and determines the best available language to meet the
/// request. The algorithm is implementation dependent, but should produce
/// results that a typical user of the requested locales would perceive
/// as at least as good as those produced by the LookupMatcher abstract
/// operation. Options specified through Unicode locale extension sequences must
/// be ignored by the algorithm. Information about such subsequences is returned
/// separately. The abstract operation returns a record with a [[locale]] field,
/// whose value is the language tag of the selected locale, which must be an
/// element of availableLocales. If the language tag of the request locale that
/// led to the selected locale contained a Unicode locale extension sequence,
/// then the returned record also contains an [[extension]] field whose value is
/// the first Unicode locale extension sequence within the request locale
/// language tag.
pub unsafe fn BestFitMatcher(
    ret: *mut basic_string<i8>,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    let mut status = U_ZERO_ERROR;
    let mut locales = vector_Locale::new();
    let _locales = rt::guard(&raw mut locales);
    for locale_str in
        rt::each(vector_string::begin_const(requested_locales).__i_, vector_string::end_const(requested_locales).__i_)
    {
        rt::local!(locale, Locale);
        forLanguageTag(locale, StringPiece::new_string_ref(locale_str), &raw mut status);
        let _locale = rt::guard(locale);
        if U_SUCCESS(status) != 0 {
            vector_Locale::push_back_Locale_ref(&raw mut locales, locale);
        }
        status = U_ZERO_ERROR;
    }
    let mut iter = Iterator_::new(&raw const locales);
    let _iter = rt::guard(&raw mut iter);
    {
        rt::temp!(t_3, LocaleMatcher);
        rt::temp!(t_2, LocaleMatcher_Result_);
        rt::temp!(t_1, Locale);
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
    core::mem::forget(_bestfit);
}

/// ECMA 402 9.2.8 BestFitSupportedLocales(availableLocales, requestedLocales)
/// https://tc39.es/ecma402/#sec-bestfitsupportedlocales
pub unsafe fn BestFitSupportedLocales(
    ret: *mut vector_string,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    let mut status = U_ZERO_ERROR;
    rt::local!(matcher, LocaleMatcher);
    BuildLocaleMatcher(matcher, isolate, available_locales, &raw mut status);
    let _matcher = rt::guard(matcher);
    *ret = vector_string::new();
    let _result = rt::guard(ret);
    if U_SUCCESS(status) != 0 {
        let mut it = vector_string::cbegin(requested_locales);
        while !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(it, vector_string::cend(requested_locales)) {
            'next: {
                status = U_ZERO_ERROR;
                rt::local!(desired, Locale);
                forLanguageTag(
                    desired,
                    {
                        rt::local!(v_1, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_1, <basic_string<i8>>::__Cr_c_str_const_e0295(it.op_arrow()));
                        *v_1
                    },
                    &raw mut status,
                );
                let _desired = rt::guard(desired);
                rt::local!(matched, LocaleMatcher_Result_);
                getBestMatchResult(matched, matcher, desired, &raw mut status);
                let _matched = rt::guard(matched);
                if U_FAILURE(status) != 0 {
                    break 'next;
                }
                if LocaleMatcher_Result_::getSupportedIndex(matched) < 0 {
                    break 'next;
                }
                // The BestFitSupportedLocales abstract operation returns the *SUBSET* of
                // the provided BCP 47 language priority list requestedLocales for which
                // availableLocales has a matching locale when using the Best Fit Matcher
                // algorithm. Locales appear in the same order in the returned list as in
                // requestedLocales. The steps taken are implementation dependent.
                let mut bestfit = rt::room!(basic_string<i8>);
                Locale::toLanguageTag_string(&raw mut bestfit, desired, &raw mut status);
                let _bestfit = rt::guard(&raw mut bestfit);
                if U_FAILURE(status) != 0 {
                    break 'next;
                }
                vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const bestfit);
            }
            __wrap_iter::<*const basic_string<i8>>::__Cr_op_post_inc_i32_051b7(&raw mut it, 0);
        }
    }
    core::mem::forget(_result);
}

/// https://tc39.es/ecma262/#sec-createarrayfromlist
pub unsafe fn CreateArrayFromList(
    isolate: *mut Isolate,
    elements: *mut vector_string,
    attr: PropertyAttributes,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    // Let array be ! ArrayCreate(0).
    let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
        factory,
        0,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let length = vector_string::size(elements) as u32;
    // 3. Let n be 0.
    // 4. For each element e of elements, do
    for i in 0..length {
        // a. Let status be CreateDataProperty(array, ! ToString(n), e).
        let part = vector_string::op_index(elements, i as usize) as *const basic_string<i8>;
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewStringFromUtf8(factory, <basic_string<i8>>::to_string_view(part), allocation_type::kYoung)
                .ToHandleChecked(),
        );
        if JSObject::AddDataElement(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
            i,
            DirectHandle::<Object>::new_T_669::<String_>(value),
            attr,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<JSArray>::new();
        }
    }
    // 5. Return array.
    MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(array)
}

/// ECMA 402 9.2.9 SupportedLocales(availableLocales, requestedLocales, options)
/// https://tc39.es/ecma402/#sec-supportedlocales
pub unsafe fn SupportedLocales(
    isolate: *mut Isolate,
    method_name: *const i8,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
    options: DirectHandle<Object>,
) -> MaybeDirectHandle<JSObject> {
    let mut supported_locales = vector_string::new();
    let _supported_locales = rt::guard(&raw mut supported_locales);
    // 1. Set options to ? CoerceOptionsToObject(options).
    let mut options_obj = DirectHandle::<JSReceiver>::new();
    if !CoerceOptionsToObject(isolate, options, method_name).internal_To_T_const_289_0bbc7(&raw mut options_obj) {
        return MaybeDirectHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
    }
    // 2. Let matcher be ? GetOption(options, "localeMatcher", "string",
    //       « "lookup", "best fit" », "best fit").
    let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options_obj, method_name);
    if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
        return MaybeDirectHandle::<JSObject>::new();
    }
    let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
    // 3. If matcher is "best fit", then
    //    a. Let supportedLocales be BestFitSupportedLocales(availableLocales,
    //       requestedLocales).
    if matcher == intl_matcher_option::kBestFit && (*v8_flags.p()).harmony_intl_best_fit_matcher.to_bool() {
        {
            rt::temp!(t_1, vector_string);
            BestFitSupportedLocales(t_1.p(), isolate, available_locales, requested_locales);
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut supported_locales, t_1.live());
        }
    } else {
        // 4. Else,
        //    a. Let supportedLocales be LookupSupportedLocales(availableLocales,
        //       requestedLocales).
        {
            rt::temp!(t_2, vector_string);
            LookupSupportedLocales(t_2.p(), available_locales, requested_locales);
            vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut supported_locales, t_2.live());
        }
    }
    // 5. Return CreateArrayFromList(supportedLocales).
    {
        rt::temp!(t_3, vector_string);
        vector_string::__Cr_ctor_vector_string_ref_80f08(t_3.p(), &raw const supported_locales);
        MaybeDirectHandle::<JSObject>::new_T_267::<JSArray>(CreateArrayFromList(isolate, t_3.live(), NONE))
    }
}

impl Intl {
    /// ecma-402 https://tc39.es/ecma262/#sec-intl.getcanonicallocales
    pub unsafe fn GetCanonicalLocales(
        isolate: *mut Isolate,
        locales: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        // 1. Let ll be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_ll, Maybe<vector_string>);
        Self::CanonicalizeLocaleList(maybe_ll, isolate, locales, false);
        let _maybe_ll = rt::guard(maybe_ll);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_ll) {
            return MaybeDirectHandle::<JSArray>::new();
        }
        // 2. Return CreateArrayFromList(ll).
        {
            rt::temp!(t_1, vector_string);
            Maybe::<vector_string>::v8_FromJust_const_754ca(t_1.p(), maybe_ll);
            CreateArrayFromList(isolate, t_1.live(), NONE)
        }
    }
}

pub unsafe fn AvailableCollations(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    let mut enumeration =
        unique_ptr_StringEnumeration::new_165(getKeywordValues(c"collation".as_ptr(), &raw mut status));
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    {
        rt::temp!(t_1, __Cr_function_fn_2cd9a);
        rt::temp!(t_2, __Cr_function_8eaa9<*const i8>);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_9c70e(
            t_1.p(),
            AvailableCollations_Lambda { _empty: 0 },
        );
        Intl::ToJSArray(
            isolate,
            t_1.live(),
            enumeration.get(),
            {
                <__Cr_function_8eaa9<*const i8>>::__Cr_ctor_fn_void_fn_647_284a5(t_2.p(), Some(Intl::RemoveCollation));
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
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        <basic_string<i8>>::ctor_0(ret, uloc_toUnicodeLocaleType_78(c"co".as_ptr(), value), rt::zeroed!(allocator<i8>));
    }
}

pub unsafe fn VectorToJSArray(isolate: *mut Isolate, array: *const vector_string) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            factory as *mut FactoryBase<Factory>,
            vector_string::size(array) as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let mut index: u32 = 0;
    for item in rt::each(vector_string::begin_const(array).__i_, vector_string::end_const(array).__i_) {
        let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::to_string_view(item),
                allocation_type::kYoung,
            ),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        index = index.wrapping_add(1);
    }
    MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
        factory,
        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(fixed_array),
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
        (*this).list_ = vector_string::new();
        let mut status = U_ZERO_ERROR;
        let uenum = ucurr_openISOCurrencies_78(UCURR_COMMON | UCURR_NON_DEPRECATED, &raw mut status);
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
            vector_string::begin(&raw mut (*this).list_),
            vector_string::end(&raw mut (*this).list_),
        );
        uenum_close_78(uenum);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const vector_string { &raw const (*this).list_ }

    #[inline]
    pub unsafe fn AddIfAvailable(this: *mut Self, currency: *const i8) {
        rt::local!(code, UnicodeString);
        ctor_i8_ptr_i32_EInvariant(code, currency, -1, UnicodeString::kInvariant);
        let _code = rt::guard(code);
        let mut status = U_ZERO_ERROR;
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
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), currency, rt::zeroed!(allocator<i8>));
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).list_, t_1.live());
            }
        }
    }
}

pub unsafe fn GetAvailableCurrencies() -> *const vector_string {
    ResourceAvailableCurrencies::Get(LazyInstanceImpl_7b35::base_Pointer_ada78(
        GetAvailableCurrencies_available_currencies.p(),
    ))
}

pub static GetAvailableCurrencies_available_currencies: rt::Global<LazyInstanceImpl_7b35> = rt::Global::zeroed();

pub unsafe fn AvailableCurrencies(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    VectorToJSArray(isolate, GetAvailableCurrencies())
}

pub unsafe fn AvailableNumberingSystems(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_165(getAvailableNames(&raw mut status));
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    // Need to filter out isAlgorithmic
    {
        rt::temp!(t_1, __Cr_function_fn_2cd9a);
        rt::temp!(t_2, __Cr_function_8eaa9<*const i8>);
        __Cr_function_fn_2cd9a::__Cr_ctor_Lambda_void_Lambda_647_0c60b(
            t_1.p(),
            AvailableNumberingSystems_Lambda_2345 { _empty: 0 },
        );
        Intl::ToJSArray(
            isolate,
            t_1.live(),
            enumeration.get(),
            {
                <__Cr_function_8eaa9<*const i8>>::__Cr_ctor_Lambda_void_Lambda_647_82862(
                    t_2.p(),
                    AvailableNumberingSystems_Lambda_2349 { _empty: 0 },
                );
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
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        <basic_string<i8>>::ctor_0(ret, uloc_toUnicodeLocaleType_78(c"nu".as_ptr(), value), rt::zeroed!(allocator<i8>));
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
        let mut status = U_ZERO_ERROR;
        let mut numbering_system = unique_ptr_NumberingSystem::new_165(createInstanceByName(value, &raw mut status));
        let _numbering_system = rt::guard(&raw mut numbering_system);
        // Skip algorithmic one since chrome filter out the resource.
        U_FAILURE(status) != 0 || isAlgorithmic(numbering_system.op_arrow()) != 0
    }
}

pub unsafe fn AvailableTimeZones(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    let mut enumeration = unique_ptr_StringEnumeration::new_165(createTimeZoneIDEnumeration(
        UCAL_ZONE_TYPE_CANONICAL_LOCATION,
        std::ptr::null::<i8>(),
        std::ptr::null::<i32>(),
        &raw mut status,
    ));
    let _enumeration = rt::guard(&raw mut enumeration);
    if U_FAILURE(status) != 0 {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
    }
    Intl::ToJSArray(
        isolate,
        &mut rt::scoped(__Cr_function_fn_2cd9a::__Cr_new_mutrtcvoid_aab7f(std::ptr::null_mut::<rt::c_void>())).0,
        enumeration.get(),
        &mut rt::scoped(<__Cr_function_8eaa9<*const i8>>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        true,
    )
}

pub unsafe fn AvailableUnits(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    rt::local!(sanctioned, set_string);
    Intl::SanctionedSimpleUnits(sanctioned);
    let _sanctioned = rt::guard(sanctioned);
    let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            factory as *mut FactoryBase<Factory>,
            set_string::__Cr_size_const_35003(sanctioned) as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let mut index: u32 = 0;
    let mut begin_1 = set_string::__Cr_begin_23251::<__tree_node_string_void_ptr>(sanctioned);
    let end_1 = set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(sanctioned);
    while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(begin_1, end_1) {
        let item = __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const begin_1);
        let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::to_string_view(item),
                allocation_type::kYoung,
            ),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            fixed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        index = index.wrapping_add(1);
        __tree_const_iterator_string_3d7e::op_inc(&raw mut begin_1);
    }
    MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
        factory,
        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(fixed_array),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ))
}

impl Intl {
    /// ecma-402 https://tc39.es/ecma262/#sec-intl.supportedvaluesof
    pub unsafe fn SupportedValuesOf(
        isolate: *mut Isolate,
        key_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        let factory = Isolate::factory(isolate);
        // 1. 1. Let key be ? ToString(key).
        let mut key_str = DirectHandle::<String_>::new();
        if !Object::ToString_Object_DirectHandle(isolate, key_obj).internal_To_T_const_289_0bbc7(&raw mut key_str) {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        // 2. If key is "calendar", then
        if String_::Equals(
            FactoryBase::<Factory>::internal_calendar_string_5021e(factory as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const String_,
            key_str.internal_op_deref_const_6bcd5(),
        ) {
            // a. Let list be ! AvailableCalendars( ).
            return Self::AvailableCalendars(isolate);
        }
        // 3. Else if key is "collation", then
        if String_::Equals(
            FactoryBase::<Factory>::internal_collation_string_98683(factory as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const String_,
            key_str.internal_op_deref_const_6bcd5(),
        ) {
            // a. Let list be ! AvailableCollations( ).
            return AvailableCollations(isolate);
        }
        // 4. Else if key is "currency", then
        if String_::Equals(
            FactoryBase::<Factory>::internal_currency_string_438f5(factory as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const String_,
            key_str.internal_op_deref_const_6bcd5(),
        ) {
            // a. Let list be ! AvailableCurrencies( ).
            return AvailableCurrencies(isolate);
        }
        // 5. Else if key is "numberingSystem", then
        if String_::Equals(
            FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(factory as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const String_,
            key_str.internal_op_deref_const_6bcd5(),
        ) {
            // a. Let list be ! AvailableNumberingSystems( ).
            return AvailableNumberingSystems(isolate);
        }
        // 6. Else if key is "timeZone", then
        if String_::Equals(
            FactoryBase::<Factory>::internal_timeZone_string_6e79c(factory as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const String_,
            key_str.internal_op_deref_const_6bcd5(),
        ) {
            // a. Let list be ! AvailableTimeZones( ).
            return AvailableTimeZones(isolate);
        }
        // 7. Else if key is "unit", then
        if String_::Equals(
            FactoryBase::<Factory>::internal_unit_string_039e9(factory as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const String_,
            key_str.internal_op_deref_const_6bcd5(),
        ) {
            // a. Let list be ! AvailableUnits( ).
            return AvailableUnits(isolate);
        }
        // 8. Else,
        // a. Throw a RangeError exception.
        // 9. Return ! CreateArrayFromList( list ).

        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_MessageTemplate_T_T_1090::<String_, String_>(
                    Isolate::factory(isolate),
                    message_template::kInvalid,
                    Factory::NewStringFromStaticChars::<4>(factory, rt::literal(b"key\0"), allocation_type::kYoung),
                    key_str,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe)
    }

    /// ECMA 402 Intl.*.supportedLocalesOf
    pub unsafe fn SupportedLocalesOf(
        isolate: *mut Isolate,
        method_name: *const i8,
        available_locales: *const set_string,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSObject> {
        // Let availableLocales be %Collator%.[[AvailableLocales]].

        // Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(requested_locales, Maybe<vector_string>);
        Self::CanonicalizeLocaleList(requested_locales, isolate, locales, false);
        let _requested_locales = rt::guard(requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(requested_locales) {
            return MaybeDirectHandle::<JSObject>::new();
        }
        // Return ? SupportedLocales(availableLocales, requestedLocales, options).
        {
            rt::temp!(t_1, vector_string);
            Maybe::<vector_string>::v8_FromJust_const_754ca(t_1.p(), requested_locales);
            SupportedLocales(isolate, method_name, available_locales, t_1.live(), options)
        }
    }
}

pub unsafe fn IsValidExtension_Calendar(locale: *const Locale, key: *const i8, value: *const basic_string<i8>) -> bool {
    let legacy_type = uloc_toLegacyType_78(key, <basic_string<i8>>::__Cr_c_str_const_e0295(value));
    if legacy_type.is_null() {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    let mut enumeration: unique_ptr_StringEnumeration = {
        rt::temp!(t_1, Locale);
        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
            t_1.p(),
            getBaseName(locale),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        unique_ptr_StringEnumeration::new_165(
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

pub unsafe fn IsValidExtension_Collator(locale: *const Locale, key: *const i8, value: *const basic_string<i8>) -> bool {
    let legacy_type = uloc_toLegacyType_78(key, <basic_string<i8>>::__Cr_c_str_const_e0295(value));
    if legacy_type.is_null() {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    let mut enumeration: unique_ptr_StringEnumeration = {
        rt::temp!(t_1, Locale);
        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
            t_1.p(),
            getBaseName(locale),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        unique_ptr_StringEnumeration::new_165(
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
    /// Check the collation is valid or not for that locale.
    pub unsafe fn IsValidCollation(locale: *const Locale, value: *const basic_string<i8>) -> bool {
        rt::local!(invalid_values, set_string);
        {
            rt::temp!(t_1, [basic_string<i8>; 2]);
            let a_2 = t_1.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_2, c"standard".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(1), c"search".as_ptr(), rt::zeroed!(allocator<i8>));
            set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                invalid_values,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 2 },
                rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
            );
        }
        let _invalid_values = rt::guard(invalid_values);
        if __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            set_string::find_string_ref(invalid_values, value),
            set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(invalid_values),
        ) {
            return false;
        }
        IsValidExtension_Collator(locale, c"collation".as_ptr(), value)
    }

    /// Check the calendar is well formed.
    pub unsafe fn IsWellFormedCalendar(value: basic_string_view<i8, char_traits_i8>) -> bool {
        JSLocale::Is38AlphaNumList(value)
    }

    /// Check the currency is well formed.
    /// https://tc39.es/ecma402/#sec-iswellformedcurrencycode
    pub unsafe fn IsWellFormedCurrency(currency: basic_string_view<i8, char_traits_i8>) -> bool {
        JSLocale::Is3Alpha(currency)
    }

    /// Check the calendar is valid or not for that locale.
    pub unsafe fn IsValidCalendar(locale: *const Locale, value: *const basic_string<i8>) -> bool {
        IsValidExtension_Calendar(locale, c"calendar".as_ptr(), value)
    }

    /// Check the numberingSystem is valid.
    pub unsafe fn IsValidNumberingSystem(value: *const basic_string<i8>) -> bool {
        rt::local!(invalid_values, set_string);
        {
            rt::temp!(t_1, [basic_string<i8>; 3]);
            let a_2 = t_1.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_2, c"native".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(1), c"traditio".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(2), c"finance".as_ptr(), rt::zeroed!(allocator<i8>));
            set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                invalid_values,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 3 },
                rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
            );
        }
        let _invalid_values = rt::guard(invalid_values);
        if __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            set_string::find_string_ref(invalid_values, value),
            set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(invalid_values),
        ) {
            return false;
        }
        let mut status = U_ZERO_ERROR;
        let mut numbering_system = unique_ptr_NumberingSystem::new_165(createInstanceByName(
            <basic_string<i8>>::__Cr_c_str_const_e0295(value),
            &raw mut status,
        ));
        let _numbering_system = rt::guard(&raw mut numbering_system);
        U_SUCCESS(status) != 0
            && !op_eq::<NumberingSystem, __Cr_default_delete_b7b17<NumberingSystem>>(
                numbering_system,
                std::ptr::null_mut::<rt::c_void>(),
            )
            && isAlgorithmic(numbering_system.op_arrow()) == 0
    }
}

pub unsafe fn IsWellFormedNumberingSystem(value: *const basic_string<i8>) -> bool {
    JSLocale::Is38AlphaNumList(<basic_string<i8>>::to_string_view(value))
}

pub unsafe fn LookupAndValidateUnicodeExtensions(
    ret: *mut map_string_string,
    icu_locale: *mut Locale,
    relevant_keys: *const set_string,
) {
    map_string_string::ctor(ret);
    let _extensions = rt::guard(ret);
    let mut status = U_ZERO_ERROR;
    rt::local!(builder, LocaleBuilder);
    icu_78_ctor_00728(builder);
    let _builder = rt::guard(builder);
    clearExtensions(setLocale(builder, icu_locale));
    let mut keywords = unique_ptr_StringEnumeration::new_165(createKeywords(icu_locale, &raw mut status));
    let _keywords = rt::guard(&raw mut keywords);
    if U_FAILURE(status) != 0 {
        core::mem::forget(_extensions);
        return;
    }
    if !keywords.to_bool() {
        core::mem::forget(_extensions);
        return;
    }
    rt::local!(value, [i8; 158]);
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
                && __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                    set_string::find_const_i8_ptr_less_string_0_const(relevant_keys, &raw const bcp47_key),
                    set_string::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(relevant_keys),
                )
            {
                let mut bcp47_value = uloc_toUnicodeLocaleType_78(bcp47_key, value as *const i8);
                let mut is_valid_value = false;
                // 8.h.ii.1.a If keyLocaleData contains requestedValue, then
                if strcmp(c"ca".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(t_2.p(), bcp47_value, rt::zeroed!(allocator<i8>));
                        is_valid_value = Intl::IsValidCalendar(icu_locale, t_2.live());
                    }
                } else if strcmp(c"co".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(t_3.p(), bcp47_value, rt::zeroed!(allocator<i8>));
                        is_valid_value = Intl::IsValidCollation(icu_locale, t_3.live());
                    }
                } else if strcmp(c"hc".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
                    rt::local!(valid_values, set_string);
                    {
                        rt::temp!(t_4, [basic_string<i8>; 4]);
                        let a_5 = t_4.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::ctor_0(a_5, c"h11".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_5.add(1), c"h12".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_5.add(2), c"h23".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_5.add(3), c"h24".as_ptr(), rt::zeroed!(allocator<i8>));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin_: t_4.live() as *const basic_string<i8>,
                                __size_: 4,
                            },
                            rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                        );
                    }
                    let _valid_values = rt::guard(valid_values);
                    is_valid_value = __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                        set_string::find_const_i8_ptr_less_string_0(valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(valid_values),
                    );
                } else if strcmp(c"lb".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/segmentation.xml
                    rt::local!(valid_values, set_string);
                    {
                        rt::temp!(t_6, [basic_string<i8>; 3]);
                        let a_7 = t_6.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::ctor_0(a_7, c"strict".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_7.add(1), c"normal".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_7.add(2), c"loose".as_ptr(), rt::zeroed!(allocator<i8>));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin_: t_6.live() as *const basic_string<i8>,
                                __size_: 3,
                            },
                            rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                        );
                    }
                    let _valid_values_2 = rt::guard(valid_values);
                    is_valid_value = __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                        set_string::find_const_i8_ptr_less_string_0(valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(valid_values),
                    );
                } else if strcmp(c"kn".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    rt::local!(valid_values, set_string);
                    {
                        rt::temp!(t_8, [basic_string<i8>; 2]);
                        let a_9 = t_8.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::ctor_0(a_9, c"true".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_9.add(1), c"false".as_ptr(), rt::zeroed!(allocator<i8>));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin_: t_8.live() as *const basic_string<i8>,
                                __size_: 2,
                            },
                            rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                        );
                    }
                    let _valid_values_3 = rt::guard(valid_values);
                    is_valid_value = __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                        set_string::find_const_i8_ptr_less_string_0(valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(valid_values),
                    );
                } else if strcmp(c"kf".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    rt::local!(valid_values, set_string);
                    {
                        rt::temp!(t_10, [basic_string<i8>; 3]);
                        let a_11 = t_10.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::ctor_0(a_11, c"upper".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_11.add(1), c"lower".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::ctor_0(a_11.add(2), c"false".as_ptr(), rt::zeroed!(allocator<i8>));
                        set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin_: t_10.live() as *const basic_string<i8>,
                                __size_: 3,
                            },
                            rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                        );
                    }
                    let _valid_values_4 = rt::guard(valid_values);
                    is_valid_value = __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                        set_string::find_const_i8_ptr_less_string_0(valid_values, &raw const bcp47_value),
                        set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(valid_values),
                    );
                } else if strcmp(c"nu".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t_12, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(t_12.p(), bcp47_value, rt::zeroed!(allocator<i8>));
                        is_valid_value = Intl::IsValidNumberingSystem(t_12.live());
                    }
                }
                if is_valid_value {
                    {
                        rt::temp!(t_13, pair_const_string_const_string);
                        pair_const_string_const_string::ctor_i8_ptr_ref_i8_ptr_ref_0(
                            t_13.p(),
                            bcp47_key,
                            &raw mut bcp47_value,
                        );
                        map_string_string::insert_pair_string_string_0(ret, t_13.live());
                    }
                    setUnicodeLocaleKeyword(
                        builder,
                        {
                            rt::local!(v_14, StringPiece);
                            icu_78_ctor_i8_ptr_0e3bd(v_14, bcp47_key);
                            *v_14
                        },
                        {
                            rt::local!(v_15, StringPiece);
                            icu_78_ctor_i8_ptr_0e3bd(v_15, bcp47_value);
                            *v_15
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
        rt::temp!(t_17, Locale);
        build(t_17.p(), builder, &raw mut status);
        icu_78_op_assign_Locale_ref_b9a73(icu_locale, t_17.live());
    }
    core::mem::forget(_extensions);
}

/// https://tc39.es/ecma402/#sec-lookupmatcher
pub unsafe fn LookupMatcher(
    ret: *mut basic_string<i8>,
    isolate: *mut Isolate,
    available_locales: *const set_string,
    requested_locales: *const vector_string,
) {
    // 1. Let result be a new Record.
    rt::local!(result, basic_string<i8>);
    <basic_string<i8>>::ctor(result);
    let _result = rt::guard(result);
    // 2. For each element locale of requestedLocales in List order, do
    for locale in
        rt::each(vector_string::begin_const(requested_locales).__i_, vector_string::end_const(requested_locales).__i_)
    {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        rt::local!(parsed_locale, ParsedLocale);
        ParseBCP47Locale(parsed_locale, <basic_string<i8>>::to_string_view(locale));
        let _parsed_locale = rt::guard(parsed_locale);
        // 2. b. Let availableLocale be
        //       BestAvailableLocale(availableLocales, noExtensionsLocale).
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), &raw mut (*parsed_locale).no_extensions_locale);
            BestAvailableLocale(ret, available_locales, t_1.live());
        }
        let _available_locale = rt::guard(ret);
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !<basic_string<i8>>::__Cr_empty_const_672c8(ret) {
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
            <basic_string<i8>>::append_string_view_0(ret, (*parsed_locale).extension);
            core::mem::forget(_available_locale);
            return;
        }
    }
    // 3. Let defLocale be DefaultLocale();
    // 4. Set result.[[locale]] to defLocale.
    // 5. Return result.
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, Isolate::DefaultLocale(isolate));
}

impl Intl {
    /// This function doesn't correspond exactly with the spec. Instead
    /// we use ICU to do all the string manipulations that the spec
    /// performs.
    ///
    /// The spec uses this function to normalize values for various
    /// relevant extension keys (such as disallowing "search" for
    /// collation). Instead of doing this here, we let the callers of
    /// this method perform such normalization.
    ///
    /// https://tc39.es/ecma402/#sec-resolvelocale
    pub unsafe fn ResolveLocale(
        ret: *mut Maybe<Intl_ResolvedLocale>,
        isolate: *mut Isolate,
        available_locales: *const set_string,
        requested_locales: *const vector_string,
        matcher: Intl_MatcherOption,
        relevant_extension_keys: *const set_string,
    ) {
        rt::local!(locale, basic_string<i8>);
        <basic_string<i8>>::ctor(locale);
        let _locale = rt::guard(locale);
        if matcher == intl_matcher_option::kBestFit && (*v8_flags.p()).harmony_intl_best_fit_matcher.to_bool() {
            {
                rt::temp!(t_1, basic_string<i8>);
                BestFitMatcher(t_1.p(), isolate, available_locales, requested_locales);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(locale, t_1.live());
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                LookupMatcher(t_2.p(), isolate, available_locales, requested_locales);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(locale, t_2.live());
            }
        }
        rt::local!(maybe_icu_locale, Maybe<Locale>);
        CreateICULocale(maybe_icu_locale, locale);
        let _maybe_icu_locale = rt::guard(maybe_icu_locale);
        if Maybe::<Locale>::v8_IsEmpty_const_0dcf9(maybe_icu_locale) {
            Nothing_ResolvedLocale(ret);
            return;
        }
        rt::local!(icu_locale, Locale);
        Maybe::<Locale>::v8_FromJust_const_63857(icu_locale, maybe_icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        rt::local!(extensions, map_string_string);
        LookupAndValidateUnicodeExtensions(extensions, icu_locale, relevant_extension_keys);
        let _extensions = rt::guard(extensions);
        let mut canonicalized_locale = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_3, Maybe<basic_string<i8>>);
            Self::ToLanguageTag(t_3.p(), icu_locale);
            Maybe::<basic_string<i8>>::v8_FromJust_7221e(&raw mut canonicalized_locale, t_3.live());
        }
        let _canonicalized_locale = rt::guard(&raw mut canonicalized_locale);
        // TODO(gsathya): Remove privateuse subtags from extensions.

        {
            rt::temp!(t_4, Intl_ResolvedLocale);
            let v_5 = t_4.p();
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_5).locale, &raw const canonicalized_locale);
            icu_78_ctor_Locale_ref_4c688(&raw mut (*v_5).icu_locale, icu_locale);
            map_string_string::__Cr_ctor_map_string_string_ref_33e9a(&raw mut (*v_5).extensions, extensions);
            Just_ResolvedLocale(ret, t_4.live());
        }
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.normalize
    pub unsafe fn Normalize(
        isolate: *mut Isolate,
        mut string: DirectHandle<String_>,
        form_input: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String_> {
        let form_name: *const i8;
        let form_mode: UNormalization2Mode;
        if IsUndefined(form_input.internal_op_deref_const_1a7e3()) {
            // default is FNC
            form_name = c"nfc".as_ptr();
            form_mode = UNORM2_COMPOSE;
        } else {
            let mut form = DirectHandle::<String_>::new();
            if !Object::ToString_Object_DirectHandle(isolate, form_input).internal_To_T_const_289_0bbc7(&raw mut form) {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_NFC_string_376b6(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                form_name = c"nfc".as_ptr();
                form_mode = UNORM2_COMPOSE;
            } else if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_NFD_string_1c192(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                form_name = c"nfc".as_ptr();
                form_mode = UNORM2_DECOMPOSE;
            } else if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_NFKC_string_7aab6(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                form_name = c"nfkc".as_ptr();
                form_mode = UNORM2_COMPOSE;
            } else if String_::Equals_Isolate_ptr(
                isolate,
                form,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_NFKD_string_7cf27(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                form_name = c"nfkc".as_ptr();
                form_mode = UNORM2_DECOMPOSE;
            } else {
                let valid_forms =
                    DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<21>(
                        Isolate::factory(isolate),
                        rt::literal(b"NFC, NFD, NFKC, NFKD\0"),
                        allocation_type::kYoung,
                    ));
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewRangeError_MessageTemplate_T_1090_42837::<String_>(
                            Isolate::factory(isolate),
                            message_template::kNormalizationForm,
                            valid_forms,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
        }
        let length = to_icu_length(String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
        string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
        rt::local!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let _sap = rt::scoped(unique_ptr_u16_array::__Cr_new_435_2f58f());
        let mut status = U_ZERO_ERROR;
        rt::local!(input, UnicodeString);
        Self::ToICUUnicodeString(input, isolate, string, 0);
        let _input = rt::guard(input);
        // Getting a singleton. Should not free it.
        let normalizer = getInstance(std::ptr::null::<i8>(), form_name, form_mode, &raw mut status);
        // This should only fail on OOM
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        let normalized_prefix_length: i32 = ((**(normalizer as *const *const Normalizer2_vtable)).spanQuickCheckYes)(
            normalizer,
            input,
            &raw mut status,
        );
        // Quick return if the input is already normalized.
        if length == normalized_prefix_length {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(string);
        }
        rt::local!(unnormalized, UnicodeString);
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
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Self::ToString(isolate, result))
    }
}

/// ICUTimezoneCache calls out to ICU for TimezoneCache
/// functionality in a straightforward way.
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
    pub timezone_name_: basic_string<i8>,
    pub dst_timezone_name_: basic_string<i8>,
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
        <basic_string<i8>>::ctor(&raw mut (*this).timezone_name_);
        <basic_string<i8>>::ctor(&raw mut (*this).dst_timezone_name_);
        Self::Clear(this, timezone_cache_time_zone_detection::kSkip);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ICUTimezoneCache_VTABLE.0.0.slots as *const rt::Table;
        Self::Clear(this, timezone_cache_time_zone_detection::kSkip);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).dst_timezone_name_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).timezone_name_);
        TimezoneCache::dtor(this as *mut TimezoneCache);
    }

    pub unsafe fn LocalTimezone(this: *mut Self, time_ms: f64) -> *const i8 {
        let is_dst = Self::DaylightSavingsOffset(this, time_ms) != 0.0;
        let name: *mut basic_string<i8> =
            if is_dst { &raw mut (*this).dst_timezone_name_ } else { &raw mut (*this).timezone_name_ };
        if <basic_string<i8>>::__Cr_empty_const_672c8(name) {
            rt::local!(result, UnicodeString);
            UnicodeString::ctor(result);
            let _result = rt::guard(result);
            getDisplayName(Self::GetTimeZone(this), is_dst as i8, TimeZone::LONG, result);
            UnicodeString::op_add_assign(result, 0);
            let mut byte_sink = StringByteSink_string::new(name);
            let _byte_sink = rt::guard(&raw mut byte_sink);
            toUTF8(result, &raw mut byte_sink.base);
        }
        <basic_string<i8>>::__Cr_c_str_const_e0295(name)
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
        let mut status = U_ZERO_ERROR;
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
        <basic_string<i8>>::clear(&raw mut (*this).timezone_name_);
        <basic_string<i8>>::clear(&raw mut (*this).dst_timezone_name_);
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

    /// Shared function to read the "localeMatcher" option.
    pub unsafe fn GetLocaleMatcher(
        isolate: *mut Isolate,
        options: DirectHandle<JSReceiver>,
        method_name: *const i8,
    ) -> Maybe<i32> {
        GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_localeMatcher_string_1d40f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            method_name,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"best fit".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"lookup".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [intl_matcher_option::kBestFit, intl_matcher_option::kLookup],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_matcher_option::kBestFit),
        )
    }

    /// Shared function to read the "numberingSystem" option.
    pub unsafe fn GetNumberingSystem_Isolate_ptr(
        isolate: *mut Isolate,
        options: DirectHandle<JSReceiver>,
        method_name: *const i8,
        result: *mut basic_string<i8>,
    ) -> Maybe<bool> {
        let mut output = DirectHandle::<String_>::new();
        let maybe = GetStringOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            method_name,
            &raw mut output,
        );
        if maybe.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe) {
            {
                rt::temp!(t_1, basic_string<i8>);
                String_::ToStdString(t_1.p(), output.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(result, t_1.live());
            }
            if !IsWellFormedNumberingSystem(result) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_MessageTemplate_T_T_1090::<InternalizedString, String_>(
                            Isolate::factory(isolate),
                            message_template::kInvalid,
                            FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                            output,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        v8_Just_T_148_b0ff5::<bool>(false)
    }

    pub unsafe fn GetAvailableLocales() -> *const set_string {
        Intl_AvailableLocales::<Intl_SkipResourceCheck>::Get(
            LazyInstanceImpl_AvailableLocales_56a3::base_Pointer_06875(Intl_GetAvailableLocales_available_locales.p()),
        )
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
        Intl_AvailableLocales::<CheckCalendar>::Get(LazyInstanceImpl_cbaa::base_Pointer_a9d0e(
            Intl_GetAvailableLocalesForDateFormat_available_locales.p(),
        ))
    }
}

pub static Intl_GetAvailableLocalesForDateFormat_available_locales: rt::Global<LazyInstanceImpl_cbaa> =
    rt::Global::zeroed();

pub const kInfinityChar: u16 = 0x221e;

impl Intl {
    /// Helper function to convert number field id to type string.
    pub unsafe fn NumberFieldToType(
        isolate: *mut Isolate,
        part: *const NumberFormatSpan,
        text: *const UnicodeString,
        is_nan: bool,
    ) -> DirectHandle<String_> {
        match (*part).field_id as UNumberFormatFields {
            UNUM_INTEGER_FIELD => {
                if is_nan {
                    return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_nan_string_8dfe1(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
                }
                // en-US-POSIX output "INF" for Infinity
                if {
                    rt::temp!(t_1, UnicodeString);
                    rt::temp!(t_2, UnicodeString);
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
                    return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_infinity_string_447c9(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
                }
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_integer_string_911eb(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            }
            UNUM_FRACTION_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_fraction_string_3338f(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_DECIMAL_SEPARATOR_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_decimal_string_727dd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_GROUPING_SEPARATOR_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_group_string_5b5e7(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_CURRENCY_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_currency_string_438f5(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_PERCENT_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_percentSign_string_f56cb(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_SIGN_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                if UnicodeString::charAt(text, (*part).begin_pos) == b'+' as u16 {
                    FactoryBase::<Factory>::internal_plusSign_string_3daaa(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                } else {
                    FactoryBase::<Factory>::internal_minusSign_string_165bb(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                },
            ),
            UNUM_EXPONENT_SYMBOL_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_exponentSeparator_string_57939(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_EXPONENT_SIGN_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_exponentMinusSign_string_b4725(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_EXPONENT_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_exponentInteger_string_7f338(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_PERMILL_FIELD => {
                // We're not creating any permill formatter, and it's not even clear how
                // that would be possible with the ICU API.
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
            UNUM_COMPACT_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_compact_string_8fa1e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_MEASURE_UNIT_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_unit_string_039e9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_APPROXIMATELY_SIGN_FIELD => DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_approximatelySign_string_70d82(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// Helper function to convert a FormattedValue to String
    /// A helper function to convert the FormattedValue for several Intl objects.
    pub unsafe fn FormattedToString(
        isolate: *mut Isolate,
        formatted: *const FormattedValue,
    ) -> MaybeDirectHandle<String_> {
        let mut status = U_ZERO_ERROR;
        rt::local!(result, UnicodeString);
        ((**(formatted as *const *const FormattedValue_vtable)).toString)(result, formatted, &raw mut status);
        let _result = rt::guard(result);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Self::ToString(isolate, result))
    }

    pub unsafe fn ToJSArray(
        isolate: *mut Isolate,
        transforms: *const __Cr_function_fn_2cd9a,
        enumeration: *mut StringEnumeration,
        removes: *const __Cr_function_8eaa9<*const i8>,
        sort: bool,
    ) -> MaybeDirectHandle<JSArray> {
        let mut status = U_ZERO_ERROR;
        let mut array = vector_string::new();
        let _array = rt::guard(&raw mut array);
        let mut item: *const i8 = ((**(enumeration as *const *const StringEnumeration_vtable)).next)(
            enumeration,
            std::ptr::null_mut::<i32>(),
            &raw mut status,
        );
        while U_SUCCESS(status) != 0 && !item.is_null() {
            {
                rt::local!(current, basic_string<i8>);
                <basic_string<i8>>::ctor_0(current, item, rt::zeroed!(allocator<i8>));
                let _current = rt::guard(current);
                if !__Cr_op_eq_function_fn_ref_mutrtcvoid_734_6efa3::<
                    *mut basic_string<i8>,
                    *const __policy_storage,
                    *const i8,
                >(transforms, std::ptr::null_mut::<rt::c_void>())
                {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        __Cr_function_fn_2cd9a::call_i8_ptr(t_1.p(), transforms, item);
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(current, t_1.live());
                    }
                }
                if __Cr_op_eq_function_fn_ref_mutrtcvoid_734_93607::<*const i8, bool>(
                    removes,
                    std::ptr::null_mut::<rt::c_void>(),
                ) || !<__Cr_function_8eaa9<*const i8>>::__Cr_call_T_const_a7ced(
                    removes,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(current),
                ) {
                    vector_string::__Cr_push_back_string_ref_ccded(&raw mut array, current);
                }
            }
            item = ((**(enumeration as *const *const StringEnumeration_vtable)).next)(
                enumeration,
                std::ptr::null_mut::<i32>(),
                &raw mut status,
            );
        }
        if sort {
            sort___wrap_iter_string_ptr(vector_string::begin(&raw mut array), vector_string::end(&raw mut array));
        }
        VectorToJSArray(isolate, &raw const array)
    }

    pub unsafe fn RemoveCollation(collation: *const i8) -> bool {
        strcmp(c"standard".as_ptr(), collation) == 0 || strcmp(c"search".as_ptr(), collation) == 0
    }

    /// See the list in https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
    pub unsafe fn SanctionedSimpleUnits(ret: *mut set_string) {
        {
            rt::temp!(t_1, [basic_string<i8>; 45]);
            let a_2 = t_1.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_2, c"acre".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(1), c"bit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(2), c"byte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(3), c"celsius".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(4), c"centimeter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(5), c"day".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(6), c"degree".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(7), c"fahrenheit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(8), c"fluid-ounce".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(9), c"foot".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(10), c"gallon".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(11), c"gigabit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(12), c"gigabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(13), c"gram".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(14), c"hectare".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(15), c"hour".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(16), c"inch".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(17), c"kilobit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(18), c"kilobyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(19), c"kilogram".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(20), c"kilometer".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(21), c"liter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(22), c"megabit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(23), c"megabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(24), c"meter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(25), c"microsecond".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(26), c"mile".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(27), c"mile-scandinavian".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(28), c"millimeter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(29), c"milliliter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(30), c"millisecond".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(31), c"minute".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(32), c"month".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(33), c"nanosecond".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(34), c"ounce".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(35), c"percent".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(36), c"petabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(37), c"pound".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(38), c"second".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(39), c"stone".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(40), c"terabit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(41), c"terabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(42), c"week".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(43), c"yard".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_2.add(44), c"year".as_ptr(), rt::zeroed!(allocator<i8>));
            set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                ret,
                initializer_list::<basic_string<i8>> { __begin_: t_1.live() as *const basic_string<i8>, __size_: 45 },
                rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
            );
        }
    }
}

// ecma-402/#sec-isvalidtimezonename

pub unsafe fn IsUnicodeStringValidTimeZoneName(id: *const UnicodeString) -> bool {
    let mut status = U_ZERO_ERROR;
    rt::local!(canonical, UnicodeString);
    UnicodeString::ctor(canonical);
    let _canonical = rt::guard(canonical);
    getCanonicalID(id, canonical, &raw mut status);
    {
        rt::temp!(t_1, UnicodeString);
        U_SUCCESS(status) != 0
            && UnicodeString::op_ne(canonical, {
                ctor_i8_ptr_i32_EInvariant(t_1.p(), c"Etc/Unknown".as_ptr(), -1, UnicodeString::kInvariant);
                t_1.live()
            })
    }
}

impl Intl {
    pub unsafe fn IsValidTimeZoneName(tz: *const TimeZone) -> bool {
        rt::local!(id, UnicodeString);
        UnicodeString::ctor(id);
        let _id = rt::guard(id);
        TimeZone::getID(tz, id);
        IsUnicodeStringValidTimeZoneName(id)
    }

    /// Function to support Temporal
    pub unsafe fn TimeZoneIdFromIndex(ret: *mut basic_string<i8>, index: i32) {
        // UTC index is 0
        // TODO(b/401065166) Potentially store constant somewhere
        if index == 0 {
            <basic_string<i8>>::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        let mut enumeration = unique_ptr_StringEnumeration::new_165(createEnumeration());
        let _enumeration = rt::guard(&raw mut enumeration);
        let mut curr: i32 = 0;
        let mut id = std::ptr::null::<i8>();
        let mut status = U_ZERO_ERROR;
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
            curr += 1;
        }
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        rt::check!(!id.is_null(), V8_Fatal, c"id != nullptr");
        <basic_string<i8>>::ctor_0(ret, id, rt::zeroed!(allocator<i8>));
    }

    /// Return the index of timezone which later could be used with
    /// TimeZoneIdFromIndex. Returns -1 while the identifier is not a built-in
    /// TimeZone name.
    pub unsafe fn GetTimeZoneIndex(isolate: *mut Isolate, identifier: DirectHandle<String_>) -> i32 {
        if String_::Equals(
            identifier.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            <internal_Tagged_c3d49<String_>>::internal_new_T_768_2b277::<InternalizedString>(
                FactoryBase::<Factory>::internal_UTC_string_e8e71(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
            ),
        ) {
            return 0;
        }
        rt::local!(identifier_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            identifier_str,
            rt::scoped(String_::ToCString(
                identifier.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
            rt::zeroed!(allocator<i8>),
        );
        let _identifier_str = rt::guard(identifier_str);
        let mut tz: unique_ptr_TimeZone = {
            rt::temp!(t_1, UnicodeString);
            icu_78_ctor_i8_ptr_e511e(t_1.p(), <basic_string<i8>>::__Cr_c_str_const_e0295(identifier_str));
            unique_ptr_TimeZone::new_165(createTimeZone(t_1.live()))
        };
        let _tz = rt::guard(&raw mut tz);
        if !Self::IsValidTimeZoneName(tz.op_deref()) {
            return -1;
        }
        let mut enumeration = unique_ptr_StringEnumeration::new_165(createEnumeration());
        let _enumeration = rt::guard(&raw mut enumeration);
        let mut curr: i32 = 0;
        let mut id = std::ptr::null::<i8>();
        let mut status = U_ZERO_ERROR;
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
            if op_eq_i8_char_traits_i8_allocator_i8(identifier_str, id) {
                return curr;
            }
        }
        rt::check!(U_SUCCESS(status) != 0, V8_Fatal, c"U_SUCCESS(status)");
        // We should not reach here, the !IsValidTimeZoneName should return earlier
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Intl_FormatRangeSourceTracker {
    pub unsafe fn ctor(this: *mut Self) {
        let p_3 = &raw mut (*this).start_[1];
        let p_2 = &raw mut (*this).limit_[0];
        (*this).limit_[1] = 0;
        *p_2 = 0;
        *p_3 = *p_2;
        (*this).start_[0] = *p_3;
    }

    pub unsafe fn Add(this: *mut Self, field: i32, start: i32, limit: i32) {
        *(&raw mut (*this).start_ as *mut i32).offset(field as isize) = start;
        *(&raw mut (*this).limit_ as *mut i32).offset(field as isize) = limit;
    }

    pub unsafe fn GetSource(this: *const Self, start: i32, limit: i32) -> Intl_FormatRangeSource {
        let mut source = intl_format_range_source::kShared;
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
    pub unsafe fn SourceString(isolate: *mut Isolate, source: Intl_FormatRangeSource) -> DirectHandle<String_> {
        match source {
            intl_format_range_source::kShared => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_shared_string_aab38(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            intl_format_range_source::kStartRange => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_startRange_string_bb1cf(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            intl_format_range_source::kEndRange => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_endRange_string_e6bba(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TimeZoneIdToString_Isolate_ptr(
        isolate: *mut Isolate,
        id: *const UnicodeString,
    ) -> MaybeHandle<String_> {
        // In CLDR (http://unicode.org/cldr/trac/ticket/9943), Etc/UTC is made
        // a separate timezone ID from Etc/GMT even though they're still the same
        // timezone. We have Etc/UTC because 'UTC', 'Etc/Universal',
        // 'Etc/Zulu' and others are turned to 'Etc/UTC' by ICU. Etc/GMT comes
        // from Etc/GMT0, Etc/GMT+0, Etc/GMT-0, Etc/Greenwich.
        // ecma402#sec-canonicalizetimezonename step 3
        if {
            rt::temp!(t_3, ConstChar16Ptr);
            rt::temp!(t_1, UnicodeString);
            rt::temp!(t_4, ConstChar16Ptr);
            rt::temp!(t_2, UnicodeString);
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
            return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
                FactoryBase::<Factory>::internal_UTC_string_e8e71(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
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
                rt::temp!(t_5, UnicodeString);
                tempSubString(t_5.p(), id, 3, i32::MAX);
                Self::ToString(isolate, t_5.live())
            };
        }
        Self::ToString(isolate, id)
    }

    /// Same logic as above but for std::string
    pub unsafe fn TimeZoneIdToString(ret: *mut basic_string<i8>, id: *const UnicodeString) {
        if {
            rt::temp!(t_3, ConstChar16Ptr);
            rt::temp!(t_1, UnicodeString);
            rt::temp!(t_4, ConstChar16Ptr);
            rt::temp!(t_2, UnicodeString);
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
            <basic_string<i8>>::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::local!(result, basic_string<i8>);
        <basic_string<i8>>::ctor(result);
        let _result = rt::guard(result);
        if UnicodeString::startsWith_ConstChar16Ptr(
            id,
            &mut rt::scoped(ConstChar16Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr())).0,
            3,
        ) != 0
        {
            {
                rt::temp!(t_5, UnicodeString);
                tempSubString(t_5.p(), id, 3, i32::MAX);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                    ret,
                    UnicodeString::toUTF8String_string(t_5.live(), result),
                );
            }
            return;
        } else {
            UnicodeString::toUTF8String_string(id, result);
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, result);
    }

    pub unsafe fn DefaultTimeZone(ret: *mut basic_string<i8>) {
        rt::local!(id, UnicodeString);
        UnicodeString::ctor(id);
        let _id = rt::guard(id);
        {
            let mut tz = unique_ptr_TimeZone::new_165(createDefault());
            let _tz = rt::guard(&raw mut tz);
            TimeZone::getID(tz.op_arrow(), id);
        }
        let mut status = U_ZERO_ERROR;
        rt::local!(canonical, UnicodeString);
        UnicodeString::ctor(canonical);
        let _canonical = rt::guard(canonical);
        getCanonicalID(id, canonical, &raw mut status);
        if U_SUCCESS(status) == 0 {
            // System timezone APIs can't be trusted to return real, canonicalizeable
            // timezones, so we return UTC when we can't canonicalize it.
            <basic_string<i8>>::ctor_0(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        Self::TimeZoneIdToString(ret, canonical);
    }
}

pub unsafe fn CreateBasicTimeZoneFromIndex(time_zone_index: i32) -> *const BasicTimeZone {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_1, UnicodeString);
    ctor_i8_ptr_i32_EInvariant(
        t_1.p(),
        <basic_string<i8>>::__Cr_c_str_const_e0295({
            Intl::TimeZoneIdFromIndex(t_2.p(), time_zone_index);
            t_2.live()
        }),
        -1,
        UnicodeString::kInvariant,
    );
    createTimeZone(t_1.live()) as *const BasicTimeZone
}

/// ICU only support TimeZone information in millisecond but Temporal require
/// nanosecond. For most of the case, we find an approximate millisecond by
/// floor to the millisecond just past the nanosecond_epoch. For negative epoch
/// value, the BigInt Divide will floor closer to zero so we need to minus 1 if
/// the remainder is not zero. For the case of finding previous transition, we
/// need to ceil to the millisecond in the near future of the nanosecond_epoch.
pub type Direction = i32;
pub mod direction {
    pub const kPast: i32 = 0;
    pub const kFuture: i32 = 1;
}

pub unsafe fn ApproximateMillisecondEpoch(
    isolate: *mut Isolate,
    nanosecond_epoch: DirectHandle<BigInt>,
    direction: Direction,
) -> isize {
    let one_million = DirectHandle::<BigInt>::internal_new_T_674_f08ef(BigInt::FromUint64_Isolate(
        isolate,
        1000000,
        allocation_type::kYoung,
    ));
    let mut ms = BigInt::AsInt64(
        BigInt::Divide(isolate, nanosecond_epoch, one_million)
            .ToHandleChecked()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        std::ptr::null_mut::<bool>(),
    );
    let remainder = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
        BigInt::Remainder(isolate, nanosecond_epoch, one_million).ToHandleChecked(),
    );
    // If the nanosecond_epoch is not on the exact millisecond
    if BigInt::ToBoolean(remainder.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        if direction == direction::kPast {
            if BigInt::IsNegative(remainder.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                // If the remaninder is negative, we know we have an negative epoch
                // We need to decrease one millisecond.
                // Move to the previous millisecond
                ms = ms.wrapping_sub(1);
            }
        } else if !BigInt::IsNegative(remainder.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // Move to the future millisecond
            ms = ms.wrapping_add(1);
        }
    }
    ms
}

/// Helper function to convert the milliseconds in int64_t
/// to a BigInt in nanoseconds.
pub unsafe fn MillisecondToNanosecond(isolate: *mut Isolate, ms: isize) -> DirectHandle<BigInt> {
    DirectHandle::<BigInt>::internal_new_T_674_f08ef(
        BigInt::Multiply(
            isolate,
            DirectHandle::<BigInt>::internal_new_T_674_f08ef(BigInt::FromInt64_Isolate(
                isolate,
                ms,
                allocation_type::kYoung,
            )),
            DirectHandle::<BigInt>::internal_new_T_674_f08ef(BigInt::FromUint64_Isolate(
                isolate,
                1000000,
                allocation_type::kYoung,
            )),
        )
        .ToHandleChecked(),
    )
}

impl Intl {
    // Functions to support Temporal

    /// Return the epoch of transition in BigInt or null if there are no
    /// transition.
    pub unsafe fn GetTimeZoneOffsetTransitionNanoseconds(
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
        transition: Intl_Transition,
    ) -> DirectHandle<Object> {
        let mut basic_time_zone =
            __Cr_unique_ptr_b9cf3::<BasicTimeZone>::new_165(CreateBasicTimeZoneFromIndex(time_zone_index));
        let _basic_time_zone = rt::guard(&raw mut basic_time_zone);
        rt::local!(icu_transition, TimeZoneTransition);
        icu_78_ctor_4f8e5(icu_transition);
        let _icu_transition = rt::guard(icu_transition);
        let mut has_transition: i8 = 0;
        match transition {
            intl_transition::kNext => {
                let this_1 = basic_time_zone.op_arrow();
                has_transition = ((**(this_1 as *const *const BasicTimeZone_vtable)).getNextTransition)(
                    this_1,
                    ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kPast) as f64,
                    false as i8,
                    icu_transition,
                );
            }
            intl_transition::kPrevious => {
                let this_2 = basic_time_zone.op_arrow();
                has_transition = ((**(this_2 as *const *const BasicTimeZone_vtable)).getPreviousTransition)(
                    this_2,
                    ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kFuture) as f64,
                    false as i8,
                    icu_transition,
                );
            }
            _ => {}
        }
        if has_transition == 0 {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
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
        let time_ms: isize = rt::f64_to_isize(getTime(icu_transition));
        if time_ms < kMsMinInstant || time_ms > kMsMaxInstant {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        DirectHandle::<Object>::new_T_669::<BigInt>(MillisecondToNanosecond(isolate, time_ms))
    }

    /// This function may return the result, the std::vector<int64_t> in one of
    /// the following three conditions:
    /// 1. While nanosecond_epoch fall into the daylight saving time change
    /// moment that skipped one (or two or even six, in some Time Zone) hours
    /// later in local time:
    ///    [],
    /// 2. In other moment not during daylight saving time change:
    ///    [offset_former], and
    /// 3. when nanosecond_epoch fall into they daylight saving time change hour
    /// which the clock time roll back one (or two or six, in some Time Zone) hour:
    ///    [offset_former, offset_later]
    /// The unit of the return values in BigInt is nanosecond.
    pub unsafe fn GetTimeZonePossibleOffsetNanoseconds(
        ret: *mut DirectHandleVector<BigInt>,
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
    ) {
        let mut basic_time_zone =
            __Cr_unique_ptr_b9cf3::<BasicTimeZone>::new_165(CreateBasicTimeZoneFromIndex(time_zone_index));
        let _basic_time_zone = rt::guard(&raw mut basic_time_zone);
        let time_ms = ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kPast);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status = U_ZERO_ERROR;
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
        *ret = DirectHandleVector::<BigInt>::new_T::<Isolate>(isolate);
        let _result = rt::guard(ret);
        if offset_former == offset_latter {
            // For most of the time, when either interpretation are the same, we are not
            // in a moment of offset transition based on rule changing: Just return that
            // value.
            DirectHandleVector::<BigInt>::push_back(ret, MillisecondToNanosecond(isolate, offset_former));
        } else if offset_former > offset_latter {
            // When the input represents a local time repeating multiple times at a
            // negative time zone transition (e.g. when the daylight saving time ends
            // or the time zone offset is decreased due to a time zone rule change).
            DirectHandleVector::<BigInt>::push_back(ret, MillisecondToNanosecond(isolate, offset_former));
            DirectHandleVector::<BigInt>::push_back(ret, MillisecondToNanosecond(isolate, offset_latter));
        } else {
            // If the offset after the transition is greater than the offset before the
            // transition, that mean it is in the moment the time "skip" an hour, or two
            // (or six in a Time Zone in south pole) in that case there are no possible
            // Time Zone offset for that moment and nothing will be added to the result.
        }
        core::mem::forget(_result);
    }

    /// Return the Time Zone offset, in the unit of nanosecond by int64_t, during
    /// the time of the nanosecond_epoch.
    pub unsafe fn GetTimeZoneOffsetNanoseconds(
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
    ) -> isize {
        let mut basic_time_zone =
            __Cr_unique_ptr_b9cf3::<BasicTimeZone>::new_165(CreateBasicTimeZoneFromIndex(time_zone_index));
        let _basic_time_zone = rt::guard(&raw mut basic_time_zone);
        let time_ms = ApproximateMillisecondEpoch(isolate, nanosecond_epoch, direction::kPast);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status = U_ZERO_ERROR;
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
        raw_offset.wrapping_add(dst_offset) as isize * 1000000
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

/// Owns the ICU break iterator together with the string buffer it refers to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IcuBreakIteratorWithText {
    pub text_: unique_ptr_UnicodeString,
    /// may refer to `text_` buffer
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

// [[Notation]] is one of the String values "standard", "scientific",
// "engineering", or "compact", specifying whether the number should be
// displayed without scaling, scaled to the units place with the power of ten
// in scientific notation, scaled to the nearest thousand with the power of
// ten in scientific notation, or scaled to the nearest locale-dependent
// compact decimal notation power of ten with the corresponding compact
// decimal notation affix.

pub type Intl_Notation = i32;
pub mod intl_notation {
    pub const STANDARD: i32 = 0;
    pub const SCIENTIFIC: i32 = 1;
    pub const ENGINEERING: i32 = 2;
    pub const COMPACT: i32 = 3;
}

/// [[CompactDisplay]] is one of the String values "short" or "long",
/// specifying whether to display compact notation affixes in short form ("5K")
/// or long form ("5 thousand") if formatting with the "compact" notation. It
/// is only used when [[Notation]] has the value "compact".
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

/// For locale sensitive functions
pub static Intl_kCaseMappingSpecialLocales: rt::Const<[basic_string_view<i8, char_traits_i8>; 4]> = rt::Const::new([
    basic_string_view::<i8, char_traits_i8> { __data_: c"az".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"el".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"lt".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"tr".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
]);

pub type Intl_CompareStringsOptions = i32;
pub mod intl_compare_strings_options {
    pub const kNone: i32 = 0;
    pub const kTryFastPath: i32 = 1;
}

/// [[RoundingPriority]] is one of the String values "auto", "morePrecision",
/// or "lessPrecision", specifying the rounding priority for the number.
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

/// [[RoundingMode]] is one of the String values "ceil", "floor", "expand",
/// "trunc", "halfCeil", "halfFloor", "halfExpand", "halfTrunc", or "halfEven",
/// specifying the rounding strategy for the number.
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

/// [[TrailingZeroDisplay]] is one of the String values "auto" or
/// "stripIfInteger", specifying the strategy for displaying trailing zeros on
/// whole number.
pub type Intl_TrailingZeroDisplay = i32;
pub mod intl_trailing_zero_display {
    pub const kAuto: i32 = 0;
    pub const kStripIfInteger: i32 = 1;
}

/// https://tc39.es/ecma402/#sec-setnfdigitoptions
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

/// enum for "localeMatcher" option: shared by many Intl objects.
pub type Intl_MatcherOption = i32;
pub mod intl_matcher_option {
    pub const kBestFit: i32 = 0;
    pub const kLookup: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl_ResolvedLocale {
    pub locale: basic_string<i8>,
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
        <basic_string<i8>>::ctor(&raw mut (*this).locale);
        icu_78_ctor_d8abf(&raw mut (*this).icu_locale);
        map_string_string::ctor(&raw mut (*this).extensions);
    }

    #[inline]
    pub unsafe fn ctor_ResolvedLocale_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).locale, &raw mut (*p1).locale);
        icu_78_ctor_Locale_ref_dbbe4(&raw mut (*this).icu_locale, &raw mut (*p1).icu_locale);
        map_string_string::ctor_T(&raw mut (*this).extensions, &raw mut (*p1).extensions);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).locale, &raw const (*p1).locale);
        icu_78_op_assign_Locale_ref_38e3d(&raw mut (*this).icu_locale, &raw const (*p1).icu_locale);
        map_string_string::op_assign_map_string_string_ref(&raw mut (*this).extensions, &raw const (*p1).extensions);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_string::__Cr_dtor_66949(&raw mut (*this).extensions);
        icu_78_dtor_64fab(&raw mut (*this).icu_locale);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).locale);
    }
}

// A helper template to implement the GetAvailableLocales
// Usage in src/objects/js-XXX.cc
// const std::set<std::string>& JSXxx::GetAvailableLocales() {
//   static base::LazyInstance<Intl::AvailableLocales<icu::YYY>>::type
//       available_locales = LAZY_INSTANCE_INITIALIZER;
//   return available_locales.Pointer()->Get();
// }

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
pub struct Intl_AvailableLocales<C> {
    pub set_: set_string,
    pub _of: std::marker::PhantomData<C>,
}

impl Intl_AvailableLocales<CheckCalendar> {
    #[inline]
    pub unsafe fn internal_ctor_0f5e3(this: *mut Self) {
        set_string::ctor(&raw mut (*this).set_);
        let mut status = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::new();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            rt::local!(locstr, basic_string<i8>);
            <basic_string<i8>>::ctor_0(locstr, loc, rt::zeroed!(allocator<i8>));
            let _locstr = rt::guard(locstr);
            replace(
                <basic_string<i8>>::__Cr_begin_97e26(locstr),
                <basic_string<i8>>::end(locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(locstr, c"en-US-POSIX".as_ptr()) {
                <basic_string<i8>>::op_assign_i8_ptr(locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t_1, set_string);
            Intl::BuildLocaleSet(t_1.p(), &raw const all_locales, CheckCalendar::path(), CheckCalendar::key());
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live());
        }
    }
}

impl Intl_AvailableLocales<crate::src::objects::js_display_names::CheckCalendar> {
    #[inline]
    pub unsafe fn internal_ctor_e45a2(this: *mut Self) {
        set_string::ctor(&raw mut (*this).set_);
        let mut status = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::new();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            rt::local!(locstr, basic_string<i8>);
            <basic_string<i8>>::ctor_0(locstr, loc, rt::zeroed!(allocator<i8>));
            let _locstr = rt::guard(locstr);
            replace(
                <basic_string<i8>>::__Cr_begin_97e26(locstr),
                <basic_string<i8>>::end(locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(locstr, c"en-US-POSIX".as_ptr()) {
                <basic_string<i8>>::op_assign_i8_ptr(locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, locstr);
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
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live());
        }
    }
}

impl Intl_AvailableLocales<CheckListPattern> {
    #[inline]
    pub unsafe fn internal_ctor_883c6(this: *mut Self) {
        set_string::ctor(&raw mut (*this).set_);
        let mut status = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::new();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            rt::local!(locstr, basic_string<i8>);
            <basic_string<i8>>::ctor_0(locstr, loc, rt::zeroed!(allocator<i8>));
            let _locstr = rt::guard(locstr);
            replace(
                <basic_string<i8>>::__Cr_begin_97e26(locstr),
                <basic_string<i8>>::end(locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(locstr, c"en-US-POSIX".as_ptr()) {
                <basic_string<i8>>::op_assign_i8_ptr(locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t_1, set_string);
            Intl::BuildLocaleSet(t_1.p(), &raw const all_locales, CheckListPattern::path(), CheckListPattern::key());
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live());
        }
    }
}

impl Intl_AvailableLocales<CheckNumberElements> {
    #[inline]
    pub unsafe fn internal_ctor_aa24a(this: *mut Self) {
        set_string::ctor(&raw mut (*this).set_);
        let mut status = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::new();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            rt::local!(locstr, basic_string<i8>);
            <basic_string<i8>>::ctor_0(locstr, loc, rt::zeroed!(allocator<i8>));
            let _locstr = rt::guard(locstr);
            replace(
                <basic_string<i8>>::__Cr_begin_97e26(locstr),
                <basic_string<i8>>::end(locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(locstr, c"en-US-POSIX".as_ptr()) {
                <basic_string<i8>>::op_assign_i8_ptr(locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, locstr);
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
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live());
        }
    }
}

impl Intl_AvailableLocales<Intl_SkipResourceCheck> {
    #[inline]
    pub unsafe fn internal_ctor_27709(this: *mut Self) {
        set_string::ctor(&raw mut (*this).set_);
        let mut status = U_ZERO_ERROR;
        let uenum = uloc_openAvailableByType_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        let mut all_locales = vector_string::new();
        let _all_locales = rt::guard(&raw mut all_locales);
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            rt::local!(locstr, basic_string<i8>);
            <basic_string<i8>>::ctor_0(locstr, loc, rt::zeroed!(allocator<i8>));
            let _locstr = rt::guard(locstr);
            replace(
                <basic_string<i8>>::__Cr_begin_97e26(locstr),
                <basic_string<i8>>::end(locstr),
                &(b'_' as i8),
                &(b'-' as i8),
            );
            // Handle special case
            if op_eq_i8_char_traits_i8_allocator_i8(locstr, c"en-US-POSIX".as_ptr()) {
                <basic_string<i8>>::op_assign_i8_ptr(locstr, c"en-US-u-va-posix".as_ptr());
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut all_locales, locstr);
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
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_1.live());
        }
    }
}

impl<C: Copy> Intl_AvailableLocales<C> {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl Intl {
    pub const kAsciiCollationWeightsLength: i32 = 256;

    /// Maximum min(left.length, right.length) for which the localeCompare
    /// ASCII fast path is inlined; longer inputs go straight to the builtin.
    pub const kInlineLocaleCompareMaxMinLength: i32 = 32;
}

pub type Intl_Transition = i32;
pub mod intl_transition {
    pub const kNext: i32 = 0;
    pub const kPrevious: i32 = 1;
}
