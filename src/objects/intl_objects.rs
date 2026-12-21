// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/intl-objects.cc, src/objects/intl-objects.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    add_supported_locale, adopt_default, assign, assign_move, build, build_mut, canonicalize, clear_extensions,
    clone_2, construct_2, construct_3, construct_9, construct_copy, construct_from_str, construct_from_str_2,
    construct_move, construct_with_is_terminated, construct_with_language, construct_with_src, construct_with_text,
    create_canonical, create_default, create_enumeration, create_instance_4, create_instance_by_name, create_keywords,
    create_time_zone, create_time_zone_id_enumeration, detect_host_time_zone, dispose_10, dispose_9, for_language_tag,
    get_available_names, get_base_name, get_best_match_result, get_best_match_result_locale_iterator, get_canonical_id,
    get_country, get_display_name, get_instance, get_keyword_value, get_keyword_values, get_keyword_values_for_locale,
    get_keyword_values_for_locale_2, get_language, get_name, get_name_2, get_script, get_terminated_buffer, get_time,
    is_algorithmic, make_resolved_locale, set_default_locale, set_locale, set_to, set_unicode_locale_keyword, strcmp,
    temp_sub_string, to_utf8, u_strcmp_78, ucurr_get_name_78, ucurr_open_iso_currencies_78, uenum_close_78,
    uenum_next_78, uloc_open_available_by_type_78, uloc_to_legacy_type_78, uloc_to_unicode_locale_key_78,
    uloc_to_unicode_locale_type_78, ures_close_78, ures_get_by_key_78, ures_open_78,
};
use crate::include::v8_internal::{KB, ManagedTypeId};
use crate::include::v8_maybe::{
    Maybe, NULL_MAYBE, New, just, just_3, just_5, just_copy_2, just_copy_3, just_copy_4, nothing, nothing_2, nothing_3,
};
use crate::lib::algorithm;
use crate::lib::algorithm::{__unwrap_iter_impl, find_ptr_wrap_iter, replace, sort};
use crate::lib::array::{array, to_array_2, to_array_3};
use crate::lib::functional::{__policy_storage, eq_ptrrtcvoid, eq_ptrrtcvoid_2, function_2, function_5, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapStringBasicStringString;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrStringValueTypeString, allocator, default_delete, eq_unique_ptr,
    eq_value_ptrrtcvoid, shared_ptr, static_pointer_cast_u_memory, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::lib::third_party::icu::source::common::unicode::bytestream::StringByteSink;
use crate::lib::third_party::icu::source::common::unicode::char16ptr::ConstChar16Ptr;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::localematcher::{
    LocaleMatcher, LocaleMatcherBuilder, LocaleMatcherResult,
};
use crate::lib::third_party::icu::source::common::unicode::locid::{Locale, LocaleIterator};
use crate::lib::third_party::icu::source::common::unicode::normalizer2::Normalizer2Vtable;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumerationVtable};
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::ucurr::{UCURR_COMMON, UCURR_LONG_NAME, UCURR_NON_DEPRECATED};
use crate::lib::third_party::icu::source::common::unicode::uloc::ULOC_AVAILABLE_WITH_LEGACY_ALIASES;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::unorm2::{UNORM2_COMPOSE, UNORM2_DECOMPOSE, UNormalization2Mode};
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::third_party::icu::source::common::unicode::ustring::{u_str_to_lower_78_plain, u_str_to_upper_78_plain};
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    UErrorCode, U_BUFFER_OVERFLOW_ERROR, U_STRING_NOT_TERMINATED_WARNING, U_ZERO_ERROR, u_failure, u_success,
};
use crate::lib::third_party::icu::source::i18n::unicode::basictz::{BasicTimeZone, BasicTimeZoneVtable};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, CollatorVtable};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{FormattedValue, FormattedValueVtable};
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numsys::NumberingSystem;
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZoneVtable};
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
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl, LazyInstanceImplCheckCalendar, LazyInstanceImplSkipResourceCheck,
};
use crate::src::base::logging::{check, check_4, fatal, unreachable};
use crate::src::base::platform::platform::OS;
use crate::src::base::timezone_cache::{TimezoneCache, TimezoneCacheTimeZoneDetection};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, MAX_UINT32, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::algorithm::transform_i8_2;
use crate::src::copies::lib::array::to_array;
use crate::src::copies::lib::memory::static_pointer_cast;
use crate::src::execution::isolate::{
    ICUObjectCacheType, Isolate, StackLimitCheck, assign_return_on_exception, assign_return_on_exception_2,
    assign_return_on_exception_3, maybe_return, throw_new_error, throw_new_error_2, throw_new_error_4,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, Handle_2, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::{is_js_locale, is_js_receiver, is_string};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::managed::ManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::{
    coerce_options_to_object, default_number_option, get_number_option, get_string_option,
    get_string_option_string_view,
};
use crate::src::objects::property_details::{NONE, PropertyAttributes};
use crate::src::objects::string::{EqualityType, FlatContent, SeqOneByteString, SeqString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::strings::char_predicates::{is_ascii_lower, is_ascii_upper, to_ascii_lower, to_ascii_upper};
use crate::src::strings::string_case::{fast_ascii_case_prefix_length, fast_ascii_convert};
use crate::src::strings::unicode::{ToLowercase, ToUppercase};
use crate::src::utils::allocation::new_array;
use crate::src::utils::memcopy::{copy_chars_u16_u8, copy_chars_u8_u16, copy_chars_u8_u16_2};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_seq_one_byte_string_heap_object};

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
    pub text: unique_ptr<UnicodeString, default_delete<UnicodeString>>,
    /// may refer to `text` buffer
    pub iterator: unique_ptr<BreakIterator, default_delete<BreakIterator>>,
}

impl IcuBreakIteratorWithText {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::IcuBreakIteratorWithText;

    #[inline]
    pub unsafe fn iterator(&self) -> Ptr<BreakIterator> { self.iterator.get() }

    #[inline]
    pub unsafe fn text(&self) -> Ptr<UnicodeString> { self.text.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl {
    pub _empty: u8,
}

pub type BoundFunctionContextSlot = i32;
pub mod bound_function_context_slot {
    pub const BOUND_FUNCTION: i32 = super::ContextField::MIN_CONTEXT_SLOTS as i32;
    pub const LENGTH: i32 = BOUND_FUNCTION + 1;
}

// [[Notation]] is one of the String values "standard", "scientific",
// "engineering", or "compact", specifying whether the number should be
// displayed without scaling, scaled to the units place with the power of ten
// in scientific notation, scaled to the nearest thousand with the power of
// ten in scientific notation, or scaled to the nearest locale-dependent
// compact decimal notation power of ten with the corresponding compact
// decimal notation affix.

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntlNotation {
    STANDARD,
    SCIENTIFIC,
    ENGINEERING,
    COMPACT,
}

/// [[CompactDisplay]] is one of the String values "short" or "long",
/// specifying whether to display compact notation affixes in short form ("5K")
/// or long form ("5 thousand") if formatting with the "compact" notation. It
/// is only used when [[Notation]] has the value "compact".
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompactDisplay {
    SHORT,
    LONG,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormatRangeSource {
    Shared,
    StartRange,
    EndRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatRangeSourceTracker {
    pub start: [i32; 2],
    pub limit: [i32; 2],
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareStringsOptions {
    None,
    TryFastPath,
}

/// [[RoundingPriority]] is one of the String values "auto", "morePrecision",
/// or "lessPrecision", specifying the rounding priority for the number.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoundingPriority {
    Auto,
    MorePrecision,
    LessPrecision,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoundingType {
    FractionDigits,
    SignificantDigits,
    MorePrecision,
    LessPrecision,
}

/// [[RoundingMode]] is one of the String values "ceil", "floor", "expand",
/// "trunc", "halfCeil", "halfFloor", "halfExpand", "halfTrunc", or "halfEven",
/// specifying the rounding strategy for the number.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntlRoundingMode {
    Ceil,
    Floor,
    Expand,
    Trunc,
    HalfCeil,
    HalfFloor,
    HalfExpand,
    HalfTrunc,
    HalfEven,
}

/// [[TrailingZeroDisplay]] is one of the String values "auto" or
/// "stripIfInteger", specifying the strategy for displaying trailing zeros on
/// whole number.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrailingZeroDisplay {
    Auto,
    StripIfInteger,
}

/// https://tc39.es/ecma402/#sec-setnfdigitoptions
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberFormatDigitOptions {
    pub minimum_integer_digits: i32,
    pub minimum_fraction_digits: i32,
    pub maximum_fraction_digits: i32,
    pub minimum_significant_digits: i32,
    pub maximum_significant_digits: i32,
    pub rounding_priority: RoundingPriority,
    pub rounding_type: RoundingType,
    pub rounding_increment: i32,
    pub rounding_mode: IntlRoundingMode,
    pub trailing_zero_display: TrailingZeroDisplay,
}

/// enum for "localeMatcher" option: shared by many Intl objects.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MatcherOption {
    BestFit,
    Lookup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedLocale {
    pub locale: string,
    pub icu_locale: Locale,
    pub extensions: MapStringBasicStringString,
}

impl rt::Destroy for ResolvedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResolvedLocale) { ResolvedLocale::destroy(&*this) }
}

// A helper template to implement the get_available_locales
// Usage in src/objects/js-XXX.cc
// const std::set<std::string>& JSXxx::get_available_locales() {
//   static base::LazyInstance<Intl::AvailableLocales<icu::YYY>>::type
//       available_locales = LAZY_INSTANCE_INITIALIZER;
//   return available_locales.pointer()->Get();
// }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipResourceCheck {
    pub _empty: u8,
}

impl SkipResourceCheck {
    #[inline]
    pub unsafe fn key() -> Ptr<i8> { Ptr::null() }

    #[inline]
    pub unsafe fn path() -> Ptr<i8> { Ptr::null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableLocales<C> {
    pub set: SetStringString,
    pub _of: PhantomData<C>,
}

impl<C: Copy> AvailableLocales<C> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        C: Path + Key,
    {
        self.set.construct();
        let mut status = U_ZERO_ERROR;
        let uenum = Ptr::new(uloc_open_available_by_type_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, status.p().raw()));
        // DCHECK(U_SUCCESS(status));
        rt::scoped!(vector<string, allocator<string>>, all_locales = vector::<string, allocator<string>>::new());
        let mut loc = Ptr::<i8>::null();
        while !({
            loc = Ptr::new(uenum_next_78(uenum.raw(), ptr::null_mut(), status.p().raw()));
            loc
        })
        .is_null()
        {
            // DCHECK(U_SUCCESS(status));
            rt::scoped!(string, locstr = string::with_value(loc, rt::zeroed!(allocator<i8>)));
            replace(locstr.begin_mut(), locstr.end_mut(), Ptr::to(&mut (b'_' as i8)), Ptr::to(&mut (b'-' as i8)));
            // Handle special case
            if eq_str(locstr.p(), c"en-US-POSIX".p()) {
                locstr.assign_str_2(c"en-US-u-va-posix".p());
            }
            all_locales.push_back_copy_3(locstr.p());
        }
        uenum_close_78(uenum.raw());
        rt::object!(
            SetStringString,
            t = Intl::build_locale_set(all_locales.p(), <C as Path>::path(), <C as Key>::key())
        );
        self.set.assign_move(t);
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<SetStringString> { self.set.p() }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntlTransition {
    Next,
    Previous,
}

/// For locale sensitive functions
pub static CASE_MAPPING_SPECIAL_LOCALES: rt::Const<[string_view; 4]> =
    rt::Const::new([string_view::of(c"az"), string_view::of(c"el"), string_view::of(c"lt"), string_view::of(c"tr")]);

impl Intl {
    pub unsafe fn formatted_to_string_plain(p0: *mut Isolate, p1: *const FormattedValue) -> MaybeDirectHandle<String> {
        Self::formatted_to_string(Ptr::new(p0), Ptr::new(p1))
    }
}

impl ResolvedLocale {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().locale = string::new();
        construct_3(self.icu_locale.p().raw());
        self.extensions.construct();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().locale = string::new_move(other.locale.p());
        construct_move(self.icu_locale.p().raw(), other.icu_locale.p().raw());
        self.extensions.construct_move(other.extensions.p());
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.locale.assign_str_str_2(other.locale.p());
        assign(self.icu_locale.p().raw(), other.icu_locale.p().raw());
        self.extensions.assign::<UniquePtrStringValueTypeString>(other.extensions.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.extensions.destroy_6();
        dispose_9(self.icu_locale.p().raw());
        self.locale.destroy();
    }
}

impl Intl {
    pub const ASCII_COLLATION_WEIGHTS_LENGTH: i32 = 256;

    /// Maximum min(left.length, right.length) for which the localeCompare
    /// ASCII fast path is inlined; longer inputs go straight to the builtin.
    pub const INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH: i32 = 32;

    pub unsafe fn remove_collation_plain(p0: *const i8) -> bool { Self::remove_collation(Ptr::new(p0)) }
}

rt::forward!(SkipResourceCheck as Key: key() -> Ptr<i8> = Self::key);
rt::forward!(SkipResourceCheck as Path: path() -> Ptr<i8> = Self::path);

pub trait Key: Sized {
    unsafe fn key() -> Ptr<i8>;
}

pub trait Path: Sized {
    unsafe fn path() -> Ptr<i8>;
}

/// Performs a SBXCHECK-ed conversion from V8 length to ICU length (int32_t).
pub unsafe fn to_icu_length(value: u32) -> i32 {
    let result = value as i32;
    sbxcheck_le!(0, result, c"0 <= result");
    result
}

/// Performs a SBXCHECK-ed conversion from ICU length (int32_t) to V8 length.
pub unsafe fn from_icu_length(value: i32) -> u32 {
    sbxcheck_le!(0, value, c"0 <= value");
    value as u32
}

#[inline]
// DCHECK_LE(ch, MAX_UINT8);
pub unsafe fn as_one_byte(ch: u16) -> u8 { ch as u8 }

pub static TO_LOWER: rt::Const<[u8; 256]> = rt::Const::new([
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
pub unsafe fn to_latin1_lower(ch: u8) -> u8 {
    const { assert!((u8::MAX as usize) < rt::len(TO_LOWER.p())) };
    *TO_LOWER.p().cast::<u8>().offset(ch as isize)
}

/// Does not work for U+00DF (sharp-s), U+00B5 (micron), U+00FF, or two-byte
/// values.
#[inline]
// DCHECK(ch != 0xDF && ch != 0xB5 && ch != 0xFF);
pub unsafe fn to_latin1_upper(ch: u8) -> u8 {
    ch & !(((is_ascii_lower(ch) || ((ch & 0xE0) == 0xE0 && ch != 0xF7)) as u8) << 5)
}

pub unsafe fn to_upper_fast_ascii(src: Vector<u16>, result: DirectHandle<SeqOneByteString>) -> bool {
    // Do a faster loop for the case where all the characters are ASCII.
    let mut ored: u16 = 0;
    let mut index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = *it;
        ored |= ch;
        result.seq_one_byte_string_set(index, to_ascii_upper(ch as u32) as u16);
        index = index.wrapping_add(1);
        it = it.add(1);
    }
    (ored as i32 & !0x7F) == 0
}

pub const SHARP_S: u16 = 0xDF;

pub unsafe fn to_upper_one_byte_u8(src: Vector<u8>, mut dest: Ptr<u8>, sharp_s_count: Ptr<u32>) -> bool {
    // Still pretty-fast path for the input with non-ASCII Latin-1 characters.

    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count.m() = 0;
    let mut it = src.begin();
    while it != src.end() {
        'next: {
            let ch = as_one_byte(*it as u16);
            if ch as i32 == SHARP_S as i32 {
                *sharp_s_count.m() = (*sharp_s_count).wrapping_add(1);
                break 'next;
            }
            if ch == 0xB5 || ch == 0xFF {
                // Since this upper-cased character does not fit in an 8-bit string, we
                // need to take the 16-bit path.
                return false;
            }
            let v = dest;
            dest = v.add(1);
            *v.m() = to_latin1_upper(ch);
        }
        it = it.add(1);
    }
    true
}

pub unsafe fn to_upper_one_byte_u16(src: Vector<u16>, mut dest: Ptr<u8>, sharp_s_count: Ptr<u32>) -> bool {
    // Still pretty-fast path for the input with non-ASCII Latin-1 characters.

    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count.m() = 0;
    let mut it = src.begin();
    while it != src.end() {
        'next: {
            let ch = as_one_byte(*it);
            if ch as i32 == SHARP_S as i32 {
                *sharp_s_count.m() = (*sharp_s_count).wrapping_add(1);
                break 'next;
            }
            if ch == 0xB5 || ch == 0xFF {
                // Since this upper-cased character does not fit in an 8-bit string, we
                // need to take the 16-bit path.
                return false;
            }
            let v = dest;
            dest = v.add(1);
            *v.m() = to_latin1_upper(ch);
        }
        it = it.add(1);
    }
    true
}

pub unsafe fn to_upper_with_sharp_s_u8(src: Vector<u8>, result: DirectHandle<SeqOneByteString>) {
    let mut dest_index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = as_one_byte(*it as u16);
        if ch as i32 == SHARP_S as i32 {
            result.seq_one_byte_string_set(dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
            result.seq_one_byte_string_set(dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
        } else {
            result.seq_one_byte_string_set(dest_index, to_latin1_upper(ch) as u16);
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

pub unsafe fn to_upper_with_sharp_s_u16(src: Vector<u16>, result: DirectHandle<SeqOneByteString>) {
    let mut dest_index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = as_one_byte(*it);
        if ch as i32 == SHARP_S as i32 {
            result.seq_one_byte_string_set(dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
            result.seq_one_byte_string_set(dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
        } else {
            result.seq_one_byte_string_set(dest_index, to_latin1_upper(ch) as u16);
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

#[inline]
pub unsafe fn find_first_upper_or_non_ascii(s: Tagged<String>, length: u32) -> u32 {
    for index in 0..length {
        let ch = s.get(index);
        if is_ascii_upper(ch) || (ch as i32 & !0x7F) != 0 {
            return index;
        }
    }
    length
}

pub unsafe fn get_u_char_buffer_from_flat(
    flat: Ptr<FlatContent>,
    dest: Ptr<UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>>,
    length: u32,
) -> Ptr<u16> {
    rt::dcheck!(flat.is_flat());
    if flat.is_one_byte() {
        if !dest.to_bool() {
            dest.reset_with_ptr(new_array::<u16>(length as usize));
            copy_chars_u8_u16_2(dest.get().raw(), flat.to_one_byte_vector().begin().raw(), length as usize);
        }
        dest.get()
    } else {
        flat.to_uc16_vector().begin()
    }
}

pub unsafe fn make_js_collator(
    isolate: Ptr<Isolate>,
    constructor: DirectHandle<JSFunction>,
    locales: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSCollator> {
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, constructor, DirectHandle::from_direct_handle_js_function(constructor))
        .to_direct_handle_direct_handle_ptr(map.p())
    {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_maybe_handle(JSCollator::make(isolate, map, locales, options, method_name))
}

pub unsafe fn make_js_number_format(
    isolate: Ptr<Isolate>,
    constructor: DirectHandle<JSFunction>,
    locales: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSNumberFormat> {
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, constructor, DirectHandle::from_direct_handle_js_function(constructor))
        .to_direct_handle_direct_handle_ptr(map.p())
    {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    JSNumberFormat::make(isolate, map, locales, options, method_name)
}

impl IcuBreakIteratorWithText {
    /// Adopts the given iterator with an empty string.
    pub unsafe fn construct(&self, mut iterator: unique_ptr<BreakIterator, default_delete<BreakIterator>>) {
        let _iterator = rt::guard(iterator.p());
        self.m().text = unique_ptr::<UnicodeString, default_delete<UnicodeString>>::new();
        self.m().iterator = unique_ptr::new_move(iterator.p());
        // DCHECK_NOT_NULL(iterator);
        // DCHECK_EQ(iterator->getText().getLength(), 0);
    }

    /// Clones the given iterator and the string.
    pub unsafe fn construct_with_isolate(
        &self,
        isolate: Ptr<Isolate>,
        mut iterator: unique_ptr<BreakIterator, default_delete<BreakIterator>>,
        string: DirectHandle<String>,
    ) {
        let _iterator = rt::guard(iterator.p());
        self.m().text = unique_ptr::<UnicodeString, default_delete<UnicodeString>>::new();
        self.m().iterator = unique_ptr::new_move(iterator.p());
        // DCHECK_NOT_NULL(iterator);
        self.set_text(isolate, string);
    }

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().text = unique_ptr::new_move(other.text.p());
        self.m().iterator = unique_ptr::new_move(other.iterator.p());
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.text.assign_move::<(), (), ()>(other.text.p());
        self.iterator.assign_move::<(), (), ()>(other.iterator.p());
        self.p()
    }

    pub unsafe fn destroy(&self) {
        self.iterator.destroy::<(), (), (), ()>();
        self.text.destroy::<(), (), (), ()>();
    }

    pub unsafe fn set_text(&self, isolate: Ptr<Isolate>, mut string: DirectHandle<String>) {
        string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        {
            rt::object!(UnicodeString, t = Intl::to_icu_unicode_string(isolate, string, 0));
            self.text.reset::<(), (), (), ()>(Ptr::new(clone_2(t.raw())));
        }
        if eq_unique_ptr(self.text, Ptr::null()) {
            V8::fatal_process_out_of_memory(isolate, c"IcuBreakIteratorWithText::SetText".p(), NO_OOM_DETAILS.p());
        }
        let object = self.iterator.arrow();
        ((*object.cast::<Ptr<BreakIteratorVtable>>()).set_text)(object.raw(), self.text.deref().raw());
    }
}

impl Intl {
    pub unsafe fn to_latin1_lower_table() -> Ptr<u8> { TO_LOWER.p()[0].p() }

    /// Convert a Handle<String> to icu::UnicodeString
    pub unsafe fn to_icu_unicode_string(
        ret: Ptr<UnicodeString>,
        isolate: Ptr<Isolate>,
        string: DirectHandle<String>,
        offset: u32,
    ) {
        // DCHECK(string->is_flat());
        let no_gc = DisallowGarbageCollection::new();
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
            sap = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::new()
        );
        // Short one-byte strings can be expanded on the stack to avoid allocating a
        // temporary buffer.
        let short_string_size: u32 = 80;
        rt::local!(short_string_buffer, [u16; 80]);
        rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
        // We read the length from the heap, so it may be untrusted (in the sandbox
        // attacker model) and we therefore need to use an unsigned int here when
        // comparing it against the SHORT_STRING_SIZE.
        let length = string.length();
        let uchar_buffer: Ptr<u16> = if flat.is_one_byte() && length <= short_string_size {
            copy_chars_u8_u16(
                short_string_buffer.raw() as *mut u16,
                flat.to_one_byte_vector().begin().raw(),
                length as usize,
            );
            short_string_buffer.cast()
        } else {
            get_u_char_buffer_from_flat(flat.p(), sap.p(), length)
        };
        // As the length is untrusted, we should also double-check the offset here.
        // Technically it's fine for the offset to go out-of-bounds since it will
        // only cause an OOB read (not write) outside the sandbox, but we still want
        // to avoid these issues. An alternative would be for this function to
        // allocate temporary buffers inside the sandbox, then there would be no need
        // for additional bounds checks here (since we're using 32-bit sizes/offsets).
        sbxcheck_le!(offset, length, c"offset <= length");
        construct_with_text(
            ret.raw(),
            uchar_buffer.offset(offset as isize).raw(),
            to_icu_length(length.wrapping_sub(offset)),
        );
    }
}

pub unsafe fn to_icu_string_piece(isolate: Ptr<Isolate>, string: DirectHandle<String>, offset: u32) -> StringPiece {
    // DCHECK(string->is_flat());
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
    if !flat.is_one_byte() {
        return StringPiece::new();
    }
    let length = string.length();
    let char_buffer = flat.to_one_byte_vector().begin().cast::<i8>();
    if !String::is_ascii(char_buffer, length) {
        return StringPiece::new();
    }
    // As the length is untrusted, we should also double-check the offset here.
    // Technically it's fine for the offset to go out-of-bounds since it will
    // only cause an OOB read (not write) outside the sandbox, but we still want
    // to avoid these issues. An alternative would be for this function to
    // allocate temporary buffers inside the sandbox, then there would be no need
    // for additional bounds checks here (since we're using 32-bit sizes/offsets).
    sbxcheck_le!(offset, length, c"offset <= length");
    StringPiece::with_offset(char_buffer.offset(offset as isize), to_icu_length(length.wrapping_sub(offset)))
}

pub unsafe fn locale_convert_case(
    isolate: Ptr<Isolate>,
    s: DirectHandle<String>,
    is_to_upper: bool,
    lang: Ptr<i8>,
) -> MaybeHandle<String> {
    let case_converter: Option<unsafe fn(*mut u16, i32, *const u16, i32, *const i8, *mut UErrorCode) -> i32> =
        if is_to_upper { Some(u_str_to_upper_78_plain) } else { Some(u_str_to_lower_78_plain) };
    let src_length = s.length();
    let mut dest_length = src_length;
    let mut status: UErrorCode = 0;
    let mut result = Handle_2::<SeqTwoByteString>::new();
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
        sap = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::new()
    );
    if dest_length == 0 {
        return MaybeHandle::from_handle(isolate.factory().empty_string());
    }
    // This is not a real loop. It'll be executed only once (no overflow) or
    // twice (overflow).
    for _ in 0..2i32 {
        // Case conversion can increase the string length (e.g. sharp-S => SS) so
        // that we have to handle range_error exceptions here.
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_3!(
            result.p(),
            isolate.factory().new_raw_two_byte_string(dest_length, AllocationType::Young, AllocationHint::new())
        );
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK(s->is_flat());
        rt::local!(FlatContent, mut flat = s.get_flat_content(no_gc.p()));
        let src = get_u_char_buffer_from_flat(flat.p(), sap.p(), src_length);
        status = U_ZERO_ERROR;
        dest_length = from_icu_length(rt::known(case_converter)(
            result.get_chars(no_gc).raw(),
            to_icu_length(dest_length),
            src.raw(),
            to_icu_length(src_length),
            lang.raw(),
            status.p().raw(),
        ));
        if status != U_BUFFER_OVERFLOW_ERROR {
            break;
        }
    }
    // In most cases, the output will fill the destination buffer completely
    // leading to an unterminated string (U_STRING_NOT_TERMINATED_WARNING).
    // Only in rare cases, it'll be shorter than the destination buffer and
    // |result| has to be truncated.
    rt::dcheck!(u_success(status) != 0);
    if status == U_STRING_NOT_TERMINATED_WARNING {
        rt::dcheck!(dest_length == String::length(&result));
        return MaybeHandle::from_handle(result);
    }
    rt::dcheck!(dest_length < String::length(&result));
    MaybeHandle::from_handle(SeqString::truncate(isolate, Handle_2::from_handle(result), dest_length))
}

impl Intl {
    /// A stripped-down version of convert_to_lower that can only handle flat one-byte
    /// strings and does not allocate. Note that {src} could still be, e.g., a
    /// one-byte sliced string with a two-byte parent string.
    /// Called from TF builtins.
    pub unsafe fn convert_one_byte_to_lower(src: Tagged<String>, dst: Tagged<String>) -> Tagged<String> {
        // DCHECK_EQ(src->length(), dst->length());
        // DCHECK(src->is_one_byte_representation());
        // DCHECK(src->is_flat());
        rt::dcheck!(is_seq_one_byte_string_heap_object(dst.base));
        let no_gc = DisallowGarbageCollection::new();
        let length = src.length();
        rt::local!(FlatContent, mut src_flat = src.get_flat_content(no_gc.p()));
        let dst_data = cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(dst).get_chars(no_gc);
        if src_flat.is_one_byte() {
            let src_data = src_flat.to_one_byte_vector().begin();
            let ascii_prefix_length =
                fast_ascii_convert::<{ ToLowercase::IS_TO_LOWER }, 64, _>(dst_data.cast(), src_data.cast(), length);
            if ascii_prefix_length == length {
                return dst;
            }
            // If not ASCII, we keep the result up to index_to_first_unprocessed and
            // process the rest.
            for index in ascii_prefix_length..length {
                *dst_data.offset(index as isize).m() = to_latin1_lower(*src_data.offset(index as isize));
            }
        } else {
            rt::dcheck!(src_flat.is_two_byte());
            let index_to_first_unprocessed = find_first_upper_or_non_ascii(src, length);
            if index_to_first_unprocessed == length {
                return src;
            }
            let src_data = src_flat.to_uc16_vector().begin();
            copy_chars_u16_u8(dst_data.raw(), src_data.raw(), index_to_first_unprocessed as usize);
            for index in index_to_first_unprocessed..length {
                // Truncating cast of two-byte src character to one-byte value. For valid
                // cases (where a one-byte sliced string points to a two-byte parent) this
                // will not lose any information, but we need to truncate anyway to
                // avoid undefined behavior if the parent string is corrupted.
                *dst_data.offset(index as isize).m() = to_latin1_lower(as_one_byte(*src_data.offset(index as isize)));
            }
        }
        dst
    }

    pub unsafe fn convert_to_lower(isolate: Ptr<Isolate>, s: DirectHandle<String>) -> MaybeHandle<String> {
        if !s.is_one_byte_representation() {
            // Use a slower implementation for strings with characters beyond U+00FF.
            return locale_convert_case(isolate, s, false, Ptr::new(rt::EMPTY.as_ptr()));
        }
        let length = s.length();
        // We depend here on the invariant that the length of a Latin1
        // string is invariant under ToLowerCase, and the result always
        // fits in the Latin1 range in the *root locale*. It does not hold
        // for ToUpperCase even in the root locale.

        // Scan the string for uppercase and non-ASCII characters for strings
        // shorter than a machine-word without any memory allocation overhead.
        // TODO(jshin): Apply this to a longer input by breaking fast_ascii_convert()
        // to two parts, one for scanning the prefix with no change and the other for
        // handling ASCII-only characters.

        let is_short = length < size_of::<usize>() as u32;
        if is_short {
            let is_lower_ascii = find_first_upper_or_non_ascii(s.deref(), length) == length;
            if is_lower_ascii {
                return MaybeHandle::from_handle(indirect_handle_with_isolate(s, isolate));
            }
        }
        let result = <DirectHandle<SeqOneByteString>>::from_handle(
            isolate
                .factory()
                .new_raw_one_byte_string(length, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        );
        MaybeHandle::from_handle(handle::<_, Handle_2<String>>(
            Self::convert_one_byte_to_lower(s.deref(), Tagged::from_tagged(result.deref())),
            isolate,
        ))
    }

    pub unsafe fn convert_to_upper(isolate: Ptr<Isolate>, s: DirectHandle<String>) -> MaybeDirectHandle<String> {
        let length = s.length();
        if s.is_one_byte_representation() && length > 0 {
            let mut prefix: u32 = 0;
            {
                let no_gc = DisallowGarbageCollection::new();
                rt::local!(FlatContent, mut flat = s.get_flat_content(no_gc.p()));
                if flat.is_one_byte() {
                    prefix = fast_ascii_case_prefix_length::<{ ToUppercase::IS_TO_LOWER }, 96, _>(
                        flat.to_one_byte_vector().begin().cast(),
                        length,
                    );
                    if prefix == length {
                        return MaybeDirectHandle::from_handle::<String, _>(indirect_handle_with_isolate(s, isolate));
                    }
                }
            }
            let mut result = isolate
                .factory()
                .new_raw_one_byte_string(length, AllocationType::Young, AllocationHint::new())
                .to_handle_checked();
            // DCHECK(s->is_flat());
            let mut sharp_s_count: u32 = 0;
            let is_result_single_byte: bool = {
                let no_gc = DisallowGarbageCollection::new();
                rt::local!(FlatContent, mut flat = s.get_flat_content(no_gc.p()));
                let dest = result.get_chars(no_gc);
                if flat.is_one_byte() {
                    let src = flat.to_one_byte_vector();
                    rt::memcpy(
                        result.get_chars(no_gc).cast::<rt::c_void>(),
                        src.begin().cast::<rt::c_void>(),
                        prefix as usize,
                    );
                    let ascii_prefix_length = fast_ascii_convert::<{ ToUppercase::IS_TO_LOWER }, 96, _>(
                        result.get_chars(no_gc).cast::<i8>().offset(prefix as isize),
                        src.begin().cast::<i8>().offset(prefix as isize),
                        length.wrapping_sub(prefix),
                    )
                    .wrapping_add(prefix);
                    if ascii_prefix_length == length {
                        return MaybeDirectHandle::from_handle::<SeqOneByteString, _>(result);
                    }
                    // If not ASCII, we keep the result up to index_to_first_unprocessed and
                    // process the rest.
                    to_upper_one_byte_u8(
                        src.sub_vector(ascii_prefix_length as usize, length as usize),
                        dest.offset(ascii_prefix_length as isize),
                        sharp_s_count.p(),
                    )
                } else {
                    rt::dcheck!(flat.is_two_byte());
                    let src = flat.to_uc16_vector();
                    if to_upper_fast_ascii(src, DirectHandle::from_handle(result)) {
                        return MaybeDirectHandle::from_handle::<SeqOneByteString, _>(result);
                    }
                    to_upper_one_byte_u16(src, dest, sharp_s_count.p())
                }
            };
            // Go to the full Unicode path if there are characters whose uppercase
            // is beyond the Latin-1 range (cannot be represented in OneByteString).
            if !is_result_single_byte {
                return MaybeDirectHandle::from_maybe_handle(locale_convert_case(
                    isolate,
                    s,
                    true,
                    Ptr::new(rt::EMPTY.as_ptr()),
                ));
            }
            if sharp_s_count == 0 {
                return MaybeDirectHandle::from_handle::<SeqOneByteString, _>(result);
            }
            // We have sharp_s_count sharp-s characters, but the result is still
            // in the Latin-1 range.
            assign_return_on_exception!(
                result.p(),
                isolate.factory().new_raw_one_byte_string(
                    length.wrapping_add(sharp_s_count),
                    AllocationType::Young,
                    AllocationHint::new()
                )
            );
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut flat = s.get_flat_content(no_gc.p()));
            if flat.is_one_byte() {
                to_upper_with_sharp_s_u8(flat.to_one_byte_vector(), DirectHandle::from_handle(result));
            } else {
                to_upper_with_sharp_s_u16(flat.to_uc16_vector(), DirectHandle::from_handle(result));
            }
            return MaybeDirectHandle::from_handle::<SeqOneByteString, _>(result);
        }
        MaybeDirectHandle::from_maybe_handle(locale_convert_case(isolate, s, true, Ptr::new(rt::EMPTY.as_ptr())))
    }

    /// Get the name of the numbering system from locale.
    /// ICU doesn't expose numbering system in any way, so we have to assume that
    /// for given locale NumberingSystem constructor produces the same digits as
    /// NumberFormat/Calendar would.
    pub unsafe fn get_numbering_system(ret: Ptr<string>, icu_locale: Ptr<Locale>) {
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<NumberingSystem, default_delete<NumberingSystem>>, numbering_system = unique_ptr::<NumberingSystem, default_delete<NumberingSystem>>::with_ptr(Ptr::new(create_instance_4(icu_locale.raw(), status.p().raw()))));
        if u_success(status) != 0 && is_algorithmic(numbering_system.arrow().raw()) == 0 {
            *ret.m() =
                string::with_value(Ptr::new(get_name_2(numbering_system.arrow().raw())), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret.m() = string::with_value(c"latn".p(), rt::zeroed!(allocator<i8>));
    }
}

pub unsafe fn create_icu_locale(ret: Ptr<Maybe<Locale>>, bcp47_locale: Ptr<string>) {
    // Convert BCP47 into ICU locale format.
    let mut status = U_ZERO_ERROR;
    rt::local!(icu_locale, Locale);
    for_language_tag(icu_locale.raw(), rt::same_bytes(StringPiece::from_string(bcp47_locale)), status.p().raw());
    let _icu_locale = rt::guard(icu_locale);
    if u_failure(status) != 0 || icu_locale.is_bogus() != 0 {
        nothing_3(ret);
        return;
    }
    just_copy_2(ret, icu_locale);
}

impl Intl {
    /// Helper function to convert a UnicodeString to a Handle<String>
    pub unsafe fn to_string(isolate: Ptr<Isolate>, string: Ptr<UnicodeString>) -> MaybeHandle<String> {
        isolate.factory().new_string_from_two_byte(
            Vector::with_data(string.get_buffer(), from_icu_length(string.length()) as usize),
            AllocationType::Young,
        )
    }

    /// Helper function to convert a substring of UnicodeString to a Handle<String>
    pub unsafe fn to_string_with_begin(
        isolate: Ptr<Isolate>,
        string: Ptr<UnicodeString>,
        begin: i32,
        end: i32,
    ) -> MaybeDirectHandle<String> {
        rt::object!(UnicodeString, t = string.temp_sub_string_between(begin, end));
        MaybeDirectHandle::from_maybe_handle(Self::to_string(isolate, t))
    }
}

pub unsafe fn inner_add_element(
    isolate: Ptr<Isolate>,
    array: DirectHandle<JSArray>,
    index: u32,
    field_type_string: DirectHandle<String>,
    value: DirectHandle<String>,
) -> Handle_2<JSObject> {
    // let element = $array[$index] = {
    //   type: $field_type_string,
    //   value: $value
    // }
    // return element;
    let factory = isolate.factory();
    let element = factory.new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::add_property(
        isolate,
        DirectHandle::from_handle(element),
        DirectHandle::from_handle_internalized_string(factory.type_string()),
        DirectHandle::from_direct_handle(field_type_string),
        NONE,
    );
    JSObject::add_property(
        isolate,
        DirectHandle::from_handle(element),
        DirectHandle::from_handle_internalized_string(factory.value_string()),
        DirectHandle::from_direct_handle(value),
        NONE,
    );
    // TODO(victorgomes): Temporarily forcing a fatal error here in case of
    // overflow, until Intl::add_element can handle exceptions.
    if JSObject::add_data_element(
        isolate,
        DirectHandle::from_direct_handle_js_array(array),
        index,
        DirectHandle::from_handle_js_object(element),
        NONE,
    )
    .is_nothing()
    {
        fatal!(c"Fatal JavaScript invalid size error when adding element");
    }
    element
}

impl Intl {
    /// A helper function to implement formatToParts which add element to array as
    /// $array[$index] = { type: $field_type_string, value: $value }
    pub unsafe fn add_element(
        isolate: Ptr<Isolate>,
        array: DirectHandle<JSArray>,
        index: u32,
        field_type_string: DirectHandle<String>,
        value: DirectHandle<String>,
    ) {
        // Same as $array[$index] = {type: $field_type_string, value: $value};
        inner_add_element(isolate, array, index, field_type_string, value);
    }

    /// A helper function to implement formatToParts which add element to array as
    /// $array[$index] = {
    ///   type: $field_type_string, value: $value,
    ///   $additional_property_name: $additional_property_value
    /// }
    pub unsafe fn add_element_with_additional_property_name(
        isolate: Ptr<Isolate>,
        array: DirectHandle<JSArray>,
        index: u32,
        field_type_string: DirectHandle<String>,
        value: DirectHandle<String>,
        additional_property_name: DirectHandle<String>,
        additional_property_value: DirectHandle<String>,
    ) {
        // Same as $array[$index] = {
        //   type: $field_type_string, value: $value,
        //   $additional_property_name: $additional_property_value
        // }
        let element =
            <DirectHandle<JSObject>>::from_handle(inner_add_element(isolate, array, index, field_type_string, value));
        JSObject::add_property(
            isolate,
            element,
            DirectHandle::from_direct_handle(additional_property_name),
            DirectHandle::from_direct_handle(additional_property_value),
            NONE,
        );
    }
}

/// Build the shortened locale; eg, convert xx_Yyyy_ZZ  to xx_ZZ.
///
/// If locale has a script tag then return true and the locale without the
/// script else return false and an empty string.
pub unsafe fn remove_locale_script_tag(icu_locale: Ptr<string>, locale_less_script: Ptr<string>) -> bool {
    rt::local!(new_locale, Locale);
    create_canonical(new_locale.raw(), icu_locale.c_str().raw());
    let _new_locale = rt::guard(new_locale);
    let icu_script = Ptr::new(get_script(new_locale.raw()));
    if icu_script.is_null() || rt::strlen(icu_script) == 0 {
        locale_less_script.assign_move(Ptr::to(&mut rt::scoped(string::new()).0));
        return false;
    }
    let icu_language = Ptr::new(get_language(new_locale.raw()));
    let icu_country = Ptr::new(get_country(new_locale.raw()));
    rt::local!(short_locale, Locale);
    construct_with_language(short_locale.raw(), icu_language.raw(), icu_country.raw(), ptr::null(), ptr::null());
    let _short_locale = rt::guard(short_locale);
    locale_less_script.assign_str_2(Ptr::new(get_name(short_locale.raw())));
    true
}

pub unsafe fn validate_resource(locale: Ptr<Locale>, path: Ptr<i8>, key: Ptr<i8>) -> bool {
    let mut result = false;
    let mut status = U_ZERO_ERROR;
    let bundle = Ptr::new(ures_open_78(path.raw(), get_name(locale.raw()), status.p().raw()));
    if !bundle.is_null() && status == U_ZERO_ERROR {
        if key.is_null() {
            result = true;
        } else {
            let key_bundle = Ptr::new(ures_get_by_key_78(bundle.raw(), key.raw(), ptr::null_mut(), status.p().raw()));
            result = !key_bundle.is_null() && status == U_ZERO_ERROR;
            ures_close_78(key_bundle.raw());
        }
    }
    ures_close_78(bundle.raw());
    if !result {
        if *Ptr::new(get_country(locale.raw())).add(0) != 0 && *Ptr::new(get_script(locale.raw())).add(0) != 0 {
            // Fallback to try without country.
            rt::scoped!(
                string,
                without_country = string::with_value(Ptr::new(get_language(locale.raw())), rt::zeroed!(allocator<i8>))
            );
            without_country
                .assign_str_str_2(without_country.append_i8(c"-".p()).append_i8(Ptr::new(get_script(locale.raw()))));
            rt::temp!(t, Locale);
            construct_with_language(t.p().raw(), without_country.c_str().raw(), ptr::null(), ptr::null(), ptr::null());
            return validate_resource(t.live(), path, key);
        } else if *Ptr::new(get_country(locale.raw())).add(0) != 0 || *Ptr::new(get_script(locale.raw())).add(0) != 0 {
            // Fallback to try with only language.
            rt::scoped!(
                string,
                language = string::with_value(Ptr::new(get_language(locale.raw())), rt::zeroed!(allocator<i8>))
            );
            rt::temp!(t, Locale);
            construct_with_language(t.p().raw(), language.c_str().raw(), ptr::null(), ptr::null(), ptr::null());
            return validate_resource(t.live(), path, key);
        }
    }
    result
}

impl Intl {
    /// Build a set of ICU locales from a list of Locales. If there is a locale
    /// with a script tag then the locales also include a locale without the
    /// script; eg, pa_Guru_IN (language=Panjabi, script=Gurmukhi, country-India)
    /// would include pa_IN.
    pub unsafe fn build_locale_set(
        ret: Ptr<SetStringString>,
        icu_available_locales: Ptr<vector<string, allocator<string>>>,
        path: Ptr<i8>,
        validate_key: Ptr<i8>,
    ) {
        ret.construct();
        let _locales = rt::guard(ret);
        for locale in rt::each(icu_available_locales.begin().__i, icu_available_locales.end().__i) {
            if !path.is_null() || !validate_key.is_null() {
                if {
                    rt::temp!(t, Locale);
                    construct_with_language(t.p().raw(), locale.c_str().raw(), ptr::null(), ptr::null(), ptr::null());
                    !validate_resource(t.live(), path, validate_key)
                } {
                    // FIXME(chromium:1215606) Find a better fix for nb->no fallback
                    if !eq_str(locale, c"nb".p()) {
                        continue;
                    }
                    // Try no for nb
                    if {
                        rt::temp!(t, Locale);
                        construct_with_language(t.p().raw(), c"no".as_ptr(), ptr::null(), ptr::null(), ptr::null());
                        !validate_resource(t.live(), path, validate_key)
                    } {
                        continue;
                    }
                }
            }
            ret.insert_copy_3(locale);
            rt::scoped!(string, shortened_locale = string::new());
            if remove_locale_script_tag(locale, shortened_locale.p()) {
                replace(
                    shortened_locale.begin_mut(),
                    shortened_locale.end_mut(),
                    Ptr::to(&mut (b'_' as i8)),
                    Ptr::to(&mut (b'-' as i8)),
                );
                ret.insert_copy_3(shortened_locale.p());
            }
        }
        core::mem::forget(_locales);
    }

    pub unsafe fn to_language_tag(ret: Ptr<Maybe<string>>, locale: Ptr<Locale>) {
        let mut status = U_ZERO_ERROR;
        rt::object!(string, mut res = locale.to_language_tag(status.p()));
        if u_failure(status) != 0 {
            nothing_2(ret);
            return;
        }
        rt::dcheck!(u_success(status) != 0);
        just_copy_3(ret, res.p());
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
    pub unsafe fn legacy_unwrap_receiver(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        constructor: DirectHandle<JSFunction>,
        has_initialized_slot: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut obj_ordinary_has_instance = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_2!(
            obj_ordinary_has_instance.p(),
            Object::ordinary_has_instance(
                isolate,
                DirectHandle::from_direct_handle_js_function(constructor),
                DirectHandle::from_direct_handle_js_receiver(receiver)
            )
        );
        let ordinary_has_instance = Object::boolean_value(obj_ordinary_has_instance.deref_object(), isolate);
        // 2. If receiver does not have an [[Initialized...]] internal slot
        //    and ? OrdinaryHasInstance(constructor, receiver) is true, then
        if !has_initialized_slot && ordinary_has_instance {
            // 2. a. Let new_receiver be ? Get(receiver, %Intl%.[[FallbackSymbol]]).
            let mut new_receiver = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_on_exception_2!(
                new_receiver.p(),
                JSReceiver::get_property(
                    isolate,
                    receiver,
                    DirectHandle::from_handle_symbol(isolate.factory().intl_fallback_symbol())
                )
            );
            return MaybeDirectHandle::from_direct_handle_2(new_receiver);
        }
        MaybeDirectHandle::<Object>::from_direct_handle_js_receiver(receiver)
    }
}

pub unsafe fn is_two_letter_language(locale: string_view) -> bool {
    // Two letters, both in range 'a'-'z'...
    locale.length() == 2 && is_ascii_lower(*locale.index(0)) && is_ascii_lower(*locale.index(1))
}

pub unsafe fn is_deprecated_or_legacy_language(locale: string_view) -> bool {
    //  Check if locale is one of the deprecated language tags:
    //  Check if locale is one of the legacy language tags:
    eq(locale, string_view::of(c"in"))
        || eq(locale, string_view::of(c"iw"))
        || eq(locale, string_view::of(c"ji"))
        || eq(locale, string_view::of(c"jw"))
        || eq(locale, string_view::of(c"mo"))
        || eq(locale, string_view::of(c"sh"))
        || eq(locale, string_view::of(c"tl"))
        || eq(locale, string_view::of(c"no"))
}

pub unsafe fn is_structurally_valid_language_tag(tag: string_view) -> bool {
    JSLocale::starts_with_unicode_language_id(tag)
}

pub unsafe fn canonicalize_language_tag(
    ret: Ptr<Maybe<string>>,
    isolate: Ptr<Isolate>,
    locale_in: DirectHandle<Object, Handle<Object>>,
) {
    let mut locale_str = <DirectHandle<String>>::new();
    // This does part of the validity checking spec'ed in canonicalize_locale_list:
    // 7c ii. If Type(kValue) is not String or Object, throw a type_error
    // exception.
    // 7c iii. Let tag be ? ToString(kValue).
    // 7c iv. If is_structurally_valid_language_tag(tag) is false, throw a
    // range_error exception.

    if is_string(locale_in.deref_object()) {
        locale_str = cast::<String, Object, _, DirectHandle<String>>(locale_in);
    } else if is_js_receiver(locale_in.deref_object()) {
        if !Object::to_string_object_direct_handle(isolate, locale_in).to(locale_str.p()) {
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
    } else {
        throw_new_error_2!(isolate, new_type_error(MessageTemplate::LanguageID), ret);
    }
    rt::object!(string, locale = locale_str.to_std_string());
    Intl::validate_and_canonicalize_unicode_locale_id(ret, isolate, locale.to_basic_string_view());
}

impl Intl {
    /// Validate and canonicalize the locale.
    /// https://tc39.es/ecma402/#sec-isstructurallyvalidlanguagetag
    /// https://tc39.es/ecma402/#sec-canonicalizeunicodelocaleid
    pub unsafe fn validate_and_canonicalize_unicode_locale_id(
        ret: Ptr<Maybe<string>>,
        isolate: Ptr<Isolate>,
        locale_in: string_view,
    ) {
        if !is_structurally_valid_language_tag(locale_in) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidLanguageTag,
                    isolate.factory().new_string_from_utf8(locale_in, AllocationType::Young).to_handle_checked()
                ),
                ret
            );
        }
        rt::scoped!(string, locale = string::with_string_view(locale_in, rt::zeroed!(allocator<i8>)));
        // Optimize for the most common case: a 2-letter language code in the
        // canonical form/lowercase that is not one of the deprecated codes
        // (in, iw, ji, jw). Don't check for ~70 of 3-letter deprecated language
        // codes. Instead, let them be handled by ICU in the slow path. However,
        // fast-track 'fil' (3-letter canonical code).
        if (is_two_letter_language(locale.to_basic_string_view())
            && !is_deprecated_or_legacy_language(locale.to_basic_string_view()))
            || eq_str(locale.p(), c"fil".p())
        {
            just_copy_3(ret, locale.p());
            return;
        }
        // Because per BCP 47 2.1.1 language tags are case-insensitive, lowercase
        // the input before any more check.
        transform_i8_2(locale.begin_mut(), locale.end_mut(), locale.begin_mut(), Some(to_ascii_lower));
        // // ECMA 402 6.2.3
        // TODO(jshin): uloc{for,to}LanguageTag can fail even for a structurally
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
        for_language_tag(icu_locale.raw(), rt::same_bytes(StringPiece::from_string(locale.p())), error.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        if u_failure(error) != 0 || icu_locale.is_bogus() != 0 {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidLanguageTag,
                    isolate
                        .factory()
                        .new_string_from_utf8(locale.to_basic_string_view(), AllocationType::Young)
                        .to_handle_checked()
                ),
                ret
            );
        }
        // Use LocaleBuilder to validate locale.
        {
            rt::temp!(t, LocaleBuilder);
            construct_2(t.p().raw());
            rt::temp!(t_2, Locale);
            build_mut(t_2.p().raw(), set_locale(t.live().raw(), icu_locale.raw()), error.p().raw());
            assign_move(icu_locale.raw(), t_2.live().raw());
        }
        canonicalize(icu_locale.raw(), error.p().raw());
        if u_failure(error) != 0 || icu_locale.is_bogus() != 0 {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidLanguageTag,
                    isolate
                        .factory()
                        .new_string_from_utf8(locale.to_basic_string_view(), AllocationType::Young)
                        .to_handle_checked()
                ),
                ret
            );
        }
        rt::object!(Maybe<string>, maybe_to_language_tag = Self::to_language_tag(icu_locale));
        if maybe_to_language_tag.is_nothing_2() {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::InvalidLanguageTag,
                    isolate
                        .factory()
                        .new_string_from_utf8(locale.to_basic_string_view(), AllocationType::Young)
                        .to_handle_checked()
                ),
                ret
            );
        }
        *ret.m() = Maybe::<string>::new_move(maybe_to_language_tag);
    }

    /// https://tc39.es/ecma402/#sec-canonicalizelocalelist
    /// {only_return_one_result} is an optimization for callers that only
    /// care about the first result.
    pub unsafe fn canonicalize_locale_list(
        ret: Ptr<Maybe<vector<string, allocator<string>>>>,
        isolate: Ptr<Isolate>,
        locales: DirectHandle<Object, Handle<Object>>,
        only_return_one_result: bool,
    ) {
        // 1. If locales is undefined, then
        if is_undefined_object(locales.deref_object()) {
            // 1a. Return a new empty List.
            just_5(ret, Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0));
            return;
        }
        // 2. Let seen be a new empty List.
        rt::scoped!(vector<string, allocator<string>>, seen = vector::<string, allocator<string>>::new());
        // 3. If Type(locales) is String or locales has an [[InitializedLocale]]
        // internal slot,  then
        if is_js_locale(locales.deref_object()) {
            // Since this value came from JSLocale, which is already went though the
            // CanonializeLanguageTag process once, therefore there are no need to
            // call CanonializeLanguageTag again.
            {
                rt::object!(
                    string,
                    t = JSLocale::to_string(cast::<JSLocale, Object, _, DirectHandle<JSLocale>>(locales))
                );
                seen.push_back(t);
            }
            just_copy_3(ret, seen.p());
            return;
        }
        if is_string(locales.deref_object()) {
            // 3a. Let O be CreateArrayFromList(« locales »).
            // Instead of creating a one-element array and then iterating over it,
            // we inline the body of the iteration:
            rt::scoped!(string, canonicalized_tag = string::new());
            if {
                rt::object!(Maybe<string>, t = canonicalize_language_tag(isolate, locales));
                !t.to_string_basic_string(canonicalized_tag.p())
            } {
                nothing_2(ret);
                return;
            }
            seen.push_back_copy_3(canonicalized_tag.p());
            just_copy_3(ret, seen.p());
            return;
        }
        // 4. Else,
        // 4a. Let O be ? ToObject(locales).
        let mut o = <DirectHandle<JSReceiver>>::new();
        if !Object::to_object_object_direct_handle(isolate, locales, Ptr::null()).to(o.p()) {
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        // 5. Let len be ? ToLength(? Get(O, "length")).
        let mut length_obj = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_length_from_array_like(isolate, o).to_direct_handle_ptr(length_obj.p()) {
            rt::dcheck!(isolate.has_exception());
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        // TODO(jkummerow): Spec violation: strictly speaking, we have to iterate
        // up to 2^53-1 if {length_obj} says so. Since cases above 2^32 probably
        // don't happen in practice (and would be very slow if they do), we'll keep
        // the code simple for now by using a saturating to-uint32 conversion.
        let raw_length = Object::number_value_object(length_obj.deref_object());
        let len: u32 = if raw_length >= MAX_UINT32 as f64 { MAX_UINT32 } else { rt::f64_to_u32(raw_length) };
        // 6. Let k be 0.
        // 7. Repeat, while k < len
        for k in 0..len {
            // 7a. Let Pk be ToString(k).
            // 7b. Let kPresent be ? HasProperty(O, Pk).
            rt::local!(
                it = LookupIterator::construct_with_index(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(o),
                    k as usize,
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            let maybe_found = JSReceiver::has_property(it);
            if maybe_found.is_empty() {
                nothing_2(ret);
                return;
            }
            // 7c. If kPresent is true, then
            if !maybe_found.from_just() {
                continue;
            }
            // 7c i. Let kValue be ? Get(O, Pk).
            let mut k_value = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::get_property(it, false).to_direct_handle(k_value.p()) {
                rt::dcheck!(isolate.has_exception());
                *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
                return;
            }
            // 7c ii. If Type(kValue) is not String or Object, throw a type_error
            // exception.
            // 7c iii. If Type(kValue) is Object and kValue has an [[InitializedLocale]]
            // internal slot, then
            rt::scoped!(string, canonicalized_tag = string::new());
            if is_js_locale(k_value.deref_object()) {
                // 7c iii. 1. Let tag be kValue.[[Locale]].
                {
                    rt::object!(
                        string,
                        t = JSLocale::to_string(cast::<JSLocale, Object, _, DirectHandle<JSLocale>>(k_value))
                    );
                    canonicalized_tag.assign_move(t);
                }
                // 7c iv. Else,
            } else {
                // 7c iv 1. Let tag be ? ToString(kValue).
                // 7c v. If is_structurally_valid_language_tag(tag) is false, throw a
                // range_error exception.
                // 7c vi. Let canonicalizedTag be canonicalize_language_tag(tag).
                if {
                    rt::object!(Maybe<string>, t = canonicalize_language_tag(isolate, k_value));
                    !t.to_string_basic_string(canonicalized_tag.p())
                } {
                    nothing_2(ret);
                    return;
                }
            }
            // 7c vi. If canonicalizedTag is not an element of seen, append
            // canonicalizedTag as the last element of seen.
            if eq_wrap_iter(find_ptr_wrap_iter(seen.begin_mut(), seen.end_mut(), canonicalized_tag.p()), seen.end_mut())
            {
                seen.push_back_copy_3(canonicalized_tag.p());
            }
            // 7d. Increase k by 1. (See loop header.)
            // Optimization: some callers only need one result.
            if only_return_one_result {
                just_copy_3(ret, seen.p());
                return;
            }
        }
        // 8. Return seen.
        just_copy_3(ret, seen.p());
    }

    /// https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    /// https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
    pub unsafe fn locale_requires_special_case_mapping(locale: string_view) -> bool {
        let dash = locale.find_i8(b'-' as i8, 0);
        let language = locale.substr_i8(0, dash);
        for special_locale in rt::values_in(CASE_MAPPING_SPECIAL_LOCALES.p()) {
            if eq(language, special_locale) {
                return true;
            }
        }
        false
    }

    pub unsafe fn string_locale_convert_case(
        isolate: Ptr<Isolate>,
        mut s: DirectHandle<String>,
        to_upper: bool,
        locales: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(vector<string, allocator<string>>, requested_locales = vector::<string, allocator<string>>::new());
        if {
            rt::object!(
                Maybe<vector<string, allocator<string>>>,
                t = Self::canonicalize_locale_list(isolate, locales, true)
            );
            !t.to_string_vector(requested_locales.p())
        } {
            return MaybeDirectHandle::new();
        }
        let mut requested_locale =
            (if requested_locales.empty() { isolate.default_locale() } else { requested_locales.index_mut(0) })
                .to_basic_string_view();
        let dash = requested_locale.find_i8(b'-' as i8, 0);
        if dash != usize::MAX {
            requested_locale = requested_locale.substr_i8(0, dash);
        }
        // Primary language tag can be up to 8 characters long in theory.
        // https://tools.ietf.org/html/bcp47#section-2.2.1
        // DCHECK_LE(requested_locale.length(), 8);
        s = String::flatten_isolate_string_direct_handle(isolate, s, AllocationType::Young);
        // All the languages requiring special-handling have two-letter codes.
        // Note that we have to check for '!= 2' here because private-use language
        // tags (x-foo) or grandfathered irregular tags (e.g. i-enochian) would have
        // only 'x' or 'i' when they get here.
        if requested_locale.length() != 2 {
            if to_upper {
                return Self::convert_to_upper(isolate, s);
            }
            return MaybeDirectHandle::from_maybe_handle(Self::convert_to_lower(isolate, s));
        }
        // TODO(jshin): Consider adding a fast path for ASCII or Latin-1. The fastpath
        // in the root locale needs to be adjusted for az, lt and tr because even case
        // mapping of ASCII range characters are different in those locales.
        // Greek (el) does not require any adjustment.
        if Self::locale_requires_special_case_mapping(requested_locale) {
            MaybeDirectHandle::from_maybe_handle(locale_convert_case(
                isolate,
                s,
                to_upper,
                rt::scoped(string::with_string_view(requested_locale, rt::zeroed!(allocator<i8>))).0.c_str(),
            ))
        } else {
            if to_upper {
                return Self::convert_to_upper(isolate, s);
            }
            MaybeDirectHandle::from_maybe_handle(Self::convert_to_lower(isolate, s))
        }
    }

    pub unsafe fn compare_strings_options_for_isolate(
        isolate: Ptr<Isolate>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> CompareStringsOptions {
        if !is_undefined_object(options.deref_object()) {
            return CompareStringsOptions::None;
        }
        // Lists all of the available locales that are statically known to fulfill
        // fast path conditions. See the StringLocaleCompareFastPath test as a
        // starting point to update this list.
        //
        // Locale entries are roughly sorted s.t. common locales come first.
        //
        // The actual conditions are verified in debug builds in
        // CollatorAllowsFastComparison.
        if is_undefined_object(locales.deref_object()) {
            let default_locale = isolate.default_locale();
            let default_view = default_locale.to_basic_string_view();
            for fast_locale in rt::each_in(FAST_LOCALES.p()) {
                if eq(*fast_locale, default_view) {
                    return CompareStringsOptions::TryFastPath;
                }
            }
            return CompareStringsOptions::None;
        }
        if !is_string(locales.deref_object()) {
            return CompareStringsOptions::None;
        }
        let locales_string = cast::<String, Object, _, DirectHandle<String>>(locales);
        for fast_locale in rt::each_in(FAST_LOCALES.p()) {
            if locales_string
                .is_equal_to_with_isolate::<{ EqualityType::WholeString as i32 }, i8>(vector_of(*fast_locale), isolate)
            {
                return CompareStringsOptions::TryFastPath;
            }
        }
        CompareStringsOptions::None
    }

    pub unsafe fn compare_strings_options_for_local_isolate(
        isolate: Ptr<LocalIsolate>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> CompareStringsOptions {
        if !is_undefined_object(options.deref_object()) {
            return CompareStringsOptions::None;
        }
        // Lists all of the available locales that are statically known to fulfill
        // fast path conditions. See the StringLocaleCompareFastPath test as a
        // starting point to update this list.
        //
        // Locale entries are roughly sorted s.t. common locales come first.
        //
        // The actual conditions are verified in debug builds in
        // CollatorAllowsFastComparison.
        if is_undefined_object(locales.deref_object()) {
            let default_locale = isolate.default_locale();
            let default_view = default_locale.to_basic_string_view();
            for fast_locale in rt::each_in(FAST_LOCALES.p()) {
                if eq(*fast_locale, default_view) {
                    return CompareStringsOptions::TryFastPath;
                }
            }
            return CompareStringsOptions::None;
        }
        if !is_string(locales.deref_object()) {
            return CompareStringsOptions::None;
        }
        let locales_string = cast::<String, Object, _, DirectHandle<String>>(locales);
        for fast_locale in rt::each_in(FAST_LOCALES.p()) {
            if locales_string.is_equal_to_with_isolate_local_isolate::<{ EqualityType::WholeString as i32 }, i8>(
                vector_of(*fast_locale),
                isolate,
            ) {
                return CompareStringsOptions::TryFastPath;
            }
        }
        CompareStringsOptions::None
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
pub static FAST_LOCALES: rt::Const<[string_view; 22]> = rt::Const::new([
    string_view::of(c"en-US"),
    string_view::of(c"en"),
    string_view::of(c"fr"),
    string_view::of(c"es"),
    string_view::of(c"de"),
    string_view::of(c"pt"),
    string_view::of(c"it"),
    string_view::of(c"ca"),
    string_view::of(c"de-AT"),
    string_view::of(c"fi"),
    string_view::of(c"id"),
    string_view::of(c"id-ID"),
    string_view::of(c"ms"),
    string_view::of(c"nl"),
    string_view::of(c"pl"),
    string_view::of(c"ro"),
    string_view::of(c"sl"),
    string_view::of(c"sv"),
    string_view::of(c"sw"),
    string_view::of(c"vi"),
    string_view::of(c"en-DE"),
    string_view::of(c"en-GB"),
]);

impl Intl {
    pub unsafe fn string_locale_compare(
        isolate: Ptr<Isolate>,
        string1: DirectHandle<String>,
        string2: DirectHandle<String>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
        method_name: Ptr<i8>,
    ) -> optional_2<i32> {
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (is_string(locales.deref_object()) || is_undefined_object(locales.deref_object()))
            && is_undefined_object(options.deref_object());
        // We may be able to take the fast path, depending on the `locales` and
        // `options` arguments.
        let compare_strings_options = Self::compare_strings_options_for_isolate(isolate, locales, options);
        if can_cache {
            // Both locales and options are undefined, check the cache.
            rt::scoped!(
                shared_ptr<Collator>,
                cached_icu_collator = static_pointer_cast_u_memory::<Collator>(Ptr::to(
                    &mut rt::scoped(isolate.get_cached_icu_object(ICUObjectCacheType::DefaultCollator, locales)).0
                ))
            );
            // We may use the cached icu::Collator for a fast path.
            if !eq_value_ptrrtcvoid(cached_icu_collator, Ptr::null()) {
                return optional_2::from_value(Self::compare_strings(
                    isolate,
                    cached_icu_collator.deref(),
                    string1,
                    string2,
                    compare_strings_options,
                ));
            }
        }
        let constructor = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.context().native_context().intl_collator_function(),
            ),
            isolate,
        );
        let mut collator = <DirectHandle<JSCollator>>::new();
        let maybe_collator = make_js_collator(isolate, constructor, locales, options, method_name);
        if !maybe_collator.to_handle(collator.p()) {
            return optional_2::new();
        }
        rt::scoped!(ManagedPtr<Collator>, icu_collator = collator.icu_collator().ptr_collator());
        if can_cache {
            isolate.set_icu_object_in_cache(
                ICUObjectCacheType::DefaultCollator,
                locales,
                shared_ptr::from_shared_ptr(Ptr::to(&mut rt::scoped(icu_collator.as_shared_ptr()).0)),
            );
        }
        optional_2::from_value(Self::compare_strings(
            isolate,
            icu_collator.deref(),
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
pub static COLLATION_WEIGHTS_L1: rt::Const<[u8; 256]> = rt::Const::new(rt::filled(
    [
        0u8, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 12, 16,
        28, 38, 29, 27, 15, 17, 18, 24, 32, 9, 8, 14, 25, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 11, 10, 33, 34, 35,
        13, 23, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74,
        19, 26, 20, 31, 7, 30, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70,
        71, 72, 73, 74, 21, 36, 22, 37, 0,
    ],
    0u8,
));

pub static COLLATION_WEIGHTS_L3: rt::Const<[u8; 256]> = rt::Const::new(rt::filled(
    [
        0u8, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1,
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2,
        2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
    ],
    0u8,
));

pub const COLLATION_WEIGHTS_LENGTH: i32 = rt::len(COLLATION_WEIGHTS_L1.p()) as i32;

const _: () = assert!(COLLATION_WEIGHTS_LENGTH as usize == rt::len(COLLATION_WEIGHTS_L3.p()));

/// Converts the result of lhs vs. rhs comparison to UCollationResult.
#[inline]
pub unsafe fn to_u_collation_result(lhs: u32, rhs: u32) -> UCollationResult {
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
    pub unsafe fn fast_compare_failed(&self, processed_until_out: Ptr<u32>) -> optional_2<i32> {
        if self.has_diff {
            // Found some difference, continue there to ensure the generic algorithm
            // picks it up.
            *processed_until_out.m() = self.first_diff_at;
        } else {
            // No difference found, reprocess the last processed character since it
            // may be followed by a unicode combining character (which alters it's
            // meaning).
            *processed_until_out.m() = if self.processed_until > 0 { self.processed_until.wrapping_sub(1) } else { 0 };
        }
        optional_2::new()
    }
}

#[inline]
pub unsafe fn can_fast_compare_u8(c: u8) -> bool {
    (c as i32) < COLLATION_WEIGHTS_LENGTH && *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(c as isize) != 0
}

#[inline]
pub unsafe fn can_fast_compare_u16(c: u16) -> bool {
    (c as i32) < COLLATION_WEIGHTS_LENGTH && *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(c as isize) != 0
}

pub unsafe fn fast_compare_flat_string_u8_u8(
    lhs: Ptr<u8>,
    rhs: Ptr<u8>,
    length: u32,
    d: Ptr<FastCompareStringsData>,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u8(l) || !can_fast_compare_u8(r) {
            d.m().processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(l as isize) as u32,
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            d.m().has_diff = true;
            d.m().first_diff_at = i;
            d.m().processed_until = i;
            d.m().l1_result = l1_result;
            return true;
        }
        if l != r && d.l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = to_u_collation_result(
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(l as isize) as u32,
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(r as isize) as u32,
            );
            d.m().l3_result = l3_result;
            if !d.has_diff {
                d.m().has_diff = true;
                d.m().first_diff_at = i;
            }
        }
    }
    d.m().processed_until = length;
    true
}

pub unsafe fn fast_compare_flat_string_u8_u16(
    lhs: Ptr<u8>,
    rhs: Ptr<u16>,
    length: u32,
    d: Ptr<FastCompareStringsData>,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u8(l) || !can_fast_compare_u16(r) {
            d.m().processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(l as isize) as u32,
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            d.m().has_diff = true;
            d.m().first_diff_at = i;
            d.m().processed_until = i;
            d.m().l1_result = l1_result;
            return true;
        }
        if l as i32 != r as i32 && d.l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = to_u_collation_result(
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(l as isize) as u32,
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(r as isize) as u32,
            );
            d.m().l3_result = l3_result;
            if !d.has_diff {
                d.m().has_diff = true;
                d.m().first_diff_at = i;
            }
        }
    }
    d.m().processed_until = length;
    true
}

pub unsafe fn fast_compare_flat_string_u16_u8(
    lhs: Ptr<u16>,
    rhs: Ptr<u8>,
    length: u32,
    d: Ptr<FastCompareStringsData>,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u16(l) || !can_fast_compare_u8(r) {
            d.m().processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(l as isize) as u32,
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            d.m().has_diff = true;
            d.m().first_diff_at = i;
            d.m().processed_until = i;
            d.m().l1_result = l1_result;
            return true;
        }
        if l as i32 != r as i32 && d.l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = to_u_collation_result(
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(l as isize) as u32,
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(r as isize) as u32,
            );
            d.m().l3_result = l3_result;
            if !d.has_diff {
                d.m().has_diff = true;
                d.m().first_diff_at = i;
            }
        }
    }
    d.m().processed_until = length;
    true
}

pub unsafe fn fast_compare_flat_string_u16_u16(
    lhs: Ptr<u16>,
    rhs: Ptr<u16>,
    length: u32,
    d: Ptr<FastCompareStringsData>,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u16(l) || !can_fast_compare_u16(r) {
            d.m().processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(l as isize) as u32,
            *COLLATION_WEIGHTS_L1.p().cast::<u8>().offset(r as isize) as u32,
        );
        if l1_result != UCOL_EQUAL {
            d.m().has_diff = true;
            d.m().first_diff_at = i;
            d.m().processed_until = i;
            d.m().l1_result = l1_result;
            return true;
        }
        if l != r && d.l3_result == UCOL_EQUAL {
            // Collapse the two-pass algorithm into one: if we find a difference in
            // L1 weights, that is our result. If not, use the first L3 weight
            // difference.
            let l3_result = to_u_collation_result(
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(l as isize) as u32,
                *COLLATION_WEIGHTS_L3.p().cast::<u8>().offset(r as isize) as u32,
            );
            d.m().l3_result = l3_result;
            if !d.has_diff {
                d.m().has_diff = true;
                d.m().first_diff_at = i;
            }
        }
    }
    d.m().processed_until = length;
    true
}

pub unsafe fn fast_compare_string_flat_content(
    lhs: Ptr<FlatContent>,
    rhs: Ptr<FlatContent>,
    length: u32,
    d: Ptr<FastCompareStringsData>,
) -> bool {
    if lhs.is_one_byte() {
        let l = lhs.to_one_byte_vector();
        if rhs.is_one_byte() {
            let r = rhs.to_one_byte_vector();
            fast_compare_flat_string_u8_u8(l.data(), r.data(), length, d)
        } else {
            let r = rhs.to_uc16_vector();
            fast_compare_flat_string_u8_u16(l.data(), r.data(), length, d)
        }
    } else {
        let l = lhs.to_uc16_vector();
        if rhs.is_one_byte() {
            let r = rhs.to_one_byte_vector();
            fast_compare_flat_string_u16_u8(l.data(), r.data(), length, d)
        } else {
            let r = rhs.to_uc16_vector();
            fast_compare_flat_string_u16_u16(l.data(), r.data(), length, d)
        }
    }
}

// DCHECK_EQ(string.length(), string_length);
pub unsafe fn char_is_ascii_or_out_of_bounds(string: Ptr<FlatContent>, string_length: u32, index: u32) -> bool {
    index >= string_length || (string.get(index) as i32 & !0x7f) == 0
}

// DCHECK_EQ(string.length(), string_length);
pub unsafe fn char_can_fast_compare_or_out_of_bounds(string: Ptr<FlatContent>, string_length: u32, index: u32) -> bool {
    index >= string_length || can_fast_compare_u16(string.get(index))
}

/// Fast comparison is implemented for charcodes for which the L1 collation
/// weight (see COLLATION_WEIGHTS_L1 above) is not 0.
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
///     if (!can_fast_compare(string1[i])) return {};
///   }
///   for (int i = 0; i < string2.length; i++) {
///     if (!can_fast_compare(string2[i])) return {};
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
pub unsafe fn try_fast_compare_strings(
    isolate: Ptr<Isolate>,
    icu_collator: Ptr<Collator>,
    string1: DirectHandle<String>,
    string2: DirectHandle<String>,
    processed_until_out: Ptr<u32>,
) -> optional_2<i32> {
    // TODO(jgruber): We could avoid the flattening (done by the caller) as well
    // by implementing comparison through string iteration. This has visible
    // performance benefits (e.g. 7% on CDJS) but complicates the code. Consider
    // doing this in the future.
    // DCHECK(string1->is_flat());
    // DCHECK(string2->is_flat());
    *processed_until_out.m() = 0;
    // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(*string1));
    // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(*string2));
    let length1 = string1.length();
    let length2 = string2.length();
    let common_length = length1.min(length2);
    let mut d = FastCompareStringsData::new();
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut flat1 = string1.get_flat_content(no_gc.p()));
    rt::local!(FlatContent, mut flat2 = string2.get_flat_content(no_gc.p()));
    if !fast_compare_string_flat_content(flat1.p(), flat2.p(), common_length, d.p()) {
        rt::dcheck!(d.l1_result == UCOL_EQUAL);
        return d.fast_compare_failed(processed_until_out);
    }
    // The result is only valid if the last processed character is not followed
    // by a unicode combining character (we are overly strict and restrict to
    // ASCII).
    if !char_is_ascii_or_out_of_bounds(flat1.p(), length1, d.processed_until.wrapping_add(1))
        || !char_is_ascii_or_out_of_bounds(flat2.p(), length2, d.processed_until.wrapping_add(1))
    {
        return d.fast_compare_failed(processed_until_out);
    }
    if d.l1_result != UCOL_EQUAL {
        return optional_2::from_value_2(d.l1_result);
    }
    // Strings are L1-equal up to their common length, length differences win.
    let length_result = to_u_collation_result(length1, length2);
    if length_result != UCOL_EQUAL {
        // Strings of different lengths may still compare as equal if the longer
        // string has a fully ignored suffix, e.g. "a" vs. "a\u{1}".
        if !char_can_fast_compare_or_out_of_bounds(flat1.p(), length1, common_length)
            || !char_can_fast_compare_or_out_of_bounds(flat2.p(), length2, common_length)
        {
            return d.fast_compare_failed(processed_until_out);
        }
        return optional_2::from_value(length_result);
    }
    // L1-equal and same length, the L3 result wins.
    optional_2::from_value_2(d.l3_result)
}

impl Intl {
    pub unsafe fn ascii_collation_weights_l1() -> Ptr<u8> { COLLATION_WEIGHTS_L1.p()[0].p() }

    pub unsafe fn ascii_collation_weights_l3() -> Ptr<u8> { COLLATION_WEIGHTS_L3.p()[0].p() }
}

// static
const _: () = assert!(Intl::ASCII_COLLATION_WEIGHTS_LENGTH == COLLATION_WEIGHTS_LENGTH);

impl Intl {
    /// https://tc39.es/ecma402/#sec-collator-comparestrings
    pub unsafe fn compare_strings(
        isolate: Ptr<Isolate>,
        icu_collator: Ptr<Collator>,
        mut string1: DirectHandle<String>,
        mut string2: DirectHandle<String>,
        compare_strings_options: CompareStringsOptions,
    ) -> i32 {
        // Early return for identical strings.
        if string1.is_identical_to_direct_handle(string2) {
            return UCOL_EQUAL;
        }
        // We cannot return early for 0-length strings because of Unicode
        // ignorable characters. See also crbug.com/1347690.

        string1 = String::flatten_isolate_string_direct_handle(isolate, string1, AllocationType::Young);
        string2 = String::flatten_isolate_string_direct_handle(isolate, string2, AllocationType::Young);
        let mut processed_until: u32 = 0;
        if matches!(compare_strings_options, CompareStringsOptions::TryFastPath) {
            let maybe_result = optional_2::<i32>::from_optional(Ptr::to(&mut try_fast_compare_strings(
                isolate,
                icu_collator,
                string1,
                string2,
                processed_until.p(),
            )));
            if maybe_result.has_value() {
                return *maybe_result.value_mut();
            }
        }
        let mut result: UCollationResult = 0;
        let mut status = U_ZERO_ERROR;
        let string_piece1 = to_icu_string_piece(isolate, string1, processed_until);
        if string_piece1.empty() == 0 {
            let string_piece2 = to_icu_string_piece(isolate, string2, processed_until);
            if string_piece2.empty() == 0 {
                result = ((*icu_collator.cast::<Ptr<CollatorVtable>>()).compare_utf8)(
                    icu_collator.raw(),
                    string_piece1.p().raw(),
                    string_piece2.p().raw(),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
                return result;
            }
        }
        rt::object!(UnicodeString, string_val1 = Self::to_icu_unicode_string(isolate, string1, processed_until));
        rt::object!(UnicodeString, string_val2 = Self::to_icu_unicode_string(isolate, string2, processed_until));
        result = ((*icu_collator.cast::<Ptr<CollatorVtable>>()).compare_2)(
            icu_collator.raw(),
            string_val1.raw(),
            string_val2.raw(),
            status.p().raw(),
        );
        rt::dcheck!(u_success(status) != 0);
        result
    }

    /// https://tc39.es/ecma402/#sup-properties-of-the-number-prototype-object
    pub unsafe fn number_to_locale_string(
        isolate: Ptr<Isolate>,
        num: Handle<Object>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<String> {
        let mut numeric_obj = Handle::<Object>::new();
        if !Object::to_numeric_handle(isolate, num).to_2(numeric_obj.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (is_string(locales.deref_object()) || is_undefined_object(locales.deref_object()))
            && is_undefined_object(options.deref_object());
        if can_cache {
            rt::scoped!(
                shared_ptr<LocalizedNumberFormatter>,
                cached_number_format = static_pointer_cast(Ptr::to(
                    &mut rt::scoped(isolate.get_cached_icu_object(ICUObjectCacheType::DefaultNumberFormat, locales)).0
                ))
            );
            // We may use the cached formatter for a fast path. Do not copy it. ICU
            // builds an optimized formatter inside it after a few calls, and the
            // copy constructor drops that optimized formatter.
            if !eq_value_ptrrtcvoid(cached_number_format, Ptr::null()) {
                return JSNumberFormat::format_numeric(isolate, cached_number_format.get(), numeric_obj);
            }
        }
        let constructor = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.context().native_context().intl_number_format_function(),
            ),
            isolate,
        );
        let mut number_format = <DirectHandle<JSNumberFormat>>::new();
        // 2. Let numberFormat be ? Construct(%NumberFormat%, « locales, options »).
        let stack_check = StackLimitCheck::new(isolate);
        // New<JSNumberFormat>() requires a lot of stack space.
        let stack_space_required_for_new_js_number_format: i32 = 16 * KB;
        if stack_check.js_has_overflowed(stack_space_required_for_new_js_number_format as usize) {
            isolate.stack_overflow();
            return MaybeDirectHandle::new();
        }
        assign_return_on_exception!(
            number_format.p(),
            make_js_number_format(isolate, constructor, locales, options, method_name)
        );
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            lfmt = number_format.icu_number_formatter().ptr_localized_number_formatter()
        );
        if can_cache {
            isolate.set_icu_object_in_cache(
                ICUObjectCacheType::DefaultNumberFormat,
                locales,
                <shared_ptr<UMemory>>::from_shared_ptr_localized_number_formatter(Ptr::to(
                    &mut rt::scoped(lfmt.as_shared_ptr()).0,
                )),
            );
        }
        // Return FormatNumber(numberFormat, x).

        JSNumberFormat::format_numeric(isolate, lfmt.raw(), numeric_obj)
    }
}

/// 22. is in « 1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500,
/// 5000 »
pub unsafe fn is_valid_rounding_increment(value: i32) -> bool {
    match value {
        1 | 2 | 5 | 10 | 20 | 25 | 50 | 100 | 200 | 250 | 500 | 1000 | 2000 | 2500 | 5000 => true,
        _ => false,
    }
}

impl Intl {
    pub unsafe fn set_number_format_digit_options(
        isolate: Ptr<Isolate>,
        options: DirectHandle<JSReceiver>,
        mnfd_default: i32,
        mxfd_default: i32,
        notation_is_compact: bool,
        service: Ptr<i8>,
    ) -> Maybe<NumberFormatDigitOptions> {
        let factory = isolate.factory();
        let mut digit_options = rt::room!(NumberFormatDigitOptions);
        // 1. Let mnid be ? GetNumberOption(options, "minimumIntegerDigits,", 1, 21,
        // 1).
        let mut mnid: i32 = 1;
        if !get_number_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(factory.minimum_integer_digits_string()),
            1,
            21,
            1,
        )
        .to(mnid.p())
        {
            return nothing::<NumberFormatDigitOptions>();
        }
        // 2. Let mnfd be ? Get(options, "minimumFractionDigits").
        let mut mnfd_obj = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(factory.minimum_fraction_digits_string()),
        )
        .to_direct_handle(mnfd_obj.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
        }
        // 3. Let mxfd be ? Get(options, "maximumFractionDigits").
        let mut mxfd_obj = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(factory.maximum_fraction_digits_string()),
        )
        .to_direct_handle(mxfd_obj.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
        }
        // 4.  Let mnsd be ? Get(options, "minimumSignificantDigits").
        let mut mnsd_obj = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(factory.minimum_significant_digits_string()),
        )
        .to_direct_handle(mnsd_obj.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
        }
        // 5. Let mxsd be ? Get(options, "maximumSignificantDigits").
        let mut mxsd_obj = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(factory.maximum_significant_digits_string()),
        )
        .to_direct_handle(mxsd_obj.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
        }
        digit_options.rounding_priority = RoundingPriority::Auto;
        digit_options.minimum_significant_digits = 0;
        digit_options.maximum_significant_digits = 0;
        // 6. Set intlObj.[[MinimumIntegerDigits]] to mnid.
        digit_options.minimum_integer_digits = mnid;
        // 7. Let roundingIncrement be ? GetNumberOption(options, "roundingIncrement",
        // 1, 5000, 1).
        let maybe_rounding_increment = get_number_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(factory.rounding_increment_string()),
            1,
            5000,
            1,
        );
        if !maybe_rounding_increment.to(digit_options.rounding_increment.p()) {
            return nothing::<NumberFormatDigitOptions>();
        }
        // 8. If roundingIncrement is not in « 1, 2, 5, 10, 20, 25, 50, 100, 200, 250,
        // 500, 1000, 2000, 2500, 5000 », throw a range_error exception.
        if !is_valid_rounding_increment(digit_options.rounding_increment) {
            throw_new_error_2!(
                isolate,
                new_range_error_with_args_internalized_string(
                    MessageTemplate::PropertyValueOutOfRange,
                    factory.rounding_increment_string()
                )
            );
        }
        // 9. Let roundingMode be ? GetOption(options, "roundingMode", string, «
        // "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
        // "halfTrunc", "halfEven" », "halfExpand").
        let maybe_rounding_mode = get_string_option_string_view::<IntlRoundingMode>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().rounding_mode_string()),
            service,
            span::from_array(Ptr::to(&mut to_array(Ptr::to(&mut [
                string_view::of(c"ceil"),
                string_view::of(c"floor"),
                string_view::of(c"expand"),
                string_view::of(c"trunc"),
                string_view::of(c"halfCeil"),
                string_view::of(c"halfFloor"),
                string_view::of(c"halfExpand"),
                string_view::of(c"halfTrunc"),
                string_view::of(c"halfEven"),
            ])))),
            span::from_array(Ptr::to(&mut array::<IntlRoundingMode, 9> {
                __elems: [
                    IntlRoundingMode::Ceil,
                    IntlRoundingMode::Floor,
                    IntlRoundingMode::Expand,
                    IntlRoundingMode::Trunc,
                    IntlRoundingMode::HalfCeil,
                    IntlRoundingMode::HalfFloor,
                    IntlRoundingMode::HalfExpand,
                    IntlRoundingMode::HalfTrunc,
                    IntlRoundingMode::HalfEven,
                ],
            })),
            optional_2::from_value(IntlRoundingMode::HalfExpand),
        );
        maybe_return!(maybe_rounding_mode, nothing::<NumberFormatDigitOptions>());
        digit_options.rounding_mode = maybe_rounding_mode.from_just();
        // 10. Let roundingPriority be ? GetOption(options, "roundingPriority",
        // "string", « "auto", "morePrecision", "lessPrecision" », "auto").

        let maybe_rounding_priority = get_string_option_string_view::<RoundingPriority>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().rounding_priority_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"auto"),
                string_view::of(c"morePrecision"),
                string_view::of(c"lessPrecision"),
            ])))),
            span::from_array(Ptr::to(&mut array::<RoundingPriority, 3> {
                __elems: [RoundingPriority::Auto, RoundingPriority::MorePrecision, RoundingPriority::LessPrecision],
            })),
            optional_2::from_value(RoundingPriority::Auto),
        );
        maybe_return!(maybe_rounding_priority, nothing::<NumberFormatDigitOptions>());
        digit_options.rounding_priority = maybe_rounding_priority.from_just();
        // 11. Let trailingZeroDisplay be ? GetOption(options, "trailingZeroDisplay",
        // string, « "auto", "stripIfInteger" », "auto").
        let maybe_trailing_zero_display = get_string_option_string_view::<TrailingZeroDisplay>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().trailing_zero_display_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"auto"),
                string_view::of(c"stripIfInteger"),
            ])))),
            span::from_array(Ptr::to(&mut array::<TrailingZeroDisplay, 2> {
                __elems: [TrailingZeroDisplay::Auto, TrailingZeroDisplay::StripIfInteger],
            })),
            optional_2::from_value(TrailingZeroDisplay::Auto),
        );
        maybe_return!(maybe_trailing_zero_display, nothing::<NumberFormatDigitOptions>());
        digit_options.trailing_zero_display = maybe_trailing_zero_display.from_just();
        // 12. NOTE: All fields required by SetNumberFormatDigitOptions have now been
        // read from options. The remainder of this AO interprets the options and may
        // throw exceptions.

        // 17. If mnsd is not undefined or mxsd is not undefined, then
        // a. Set hasSd to true.
        // 18. Else,
        // a. Set hasSd to false.
        let has_sd = !is_undefined_object(mnsd_obj.deref_object()) || !is_undefined_object(mxsd_obj.deref_object());
        // 19. If mnfd is not undefined or mxfd is not undefined, then
        // a. Set hasFd to true.
        // 22. Else,
        // a. Set hasFd to false.
        let has_fd = !is_undefined_object(mnfd_obj.deref_object()) || !is_undefined_object(mxfd_obj.deref_object());
        // 21. Let needSd be true.
        let mut need_sd = true;
        // 22. Let needFd be true.
        let mut need_fd = true;
        // 23. If roundingPriority is "auto", then
        if matches!(digit_options.rounding_priority, RoundingPriority::Auto) {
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
                // default_number_option(mnsd, 1, 21, 1).
                let mut mnsd: i32 = 0;
                if !default_number_option(
                    isolate,
                    mnsd_obj,
                    1,
                    21,
                    1,
                    DirectHandle::from_handle_internalized_string(factory.minimum_significant_digits_string()),
                )
                .to(mnsd.p())
                {
                    return nothing::<NumberFormatDigitOptions>();
                }
                digit_options.minimum_significant_digits = mnsd;
                // ii. Set intlObj.[[MaximumSignificantDigits]] to ?
                // default_number_option(mxsd, intlObj.[[MinimumSignificantDigits]], 21,
                // 21).
                let mut mxsd: i32 = 0;
                if !default_number_option(
                    isolate,
                    mxsd_obj,
                    mnsd,
                    21,
                    21,
                    DirectHandle::from_handle_internalized_string(factory.maximum_significant_digits_string()),
                )
                .to(mxsd.p())
                {
                    return nothing::<NumberFormatDigitOptions>();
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
        let mxfd_str =
            <DirectHandle<String>>::from_handle_internalized_string(factory.maximum_fraction_digits_string());
        // 25. If needFd is true, then
        if need_fd {
            // a. If hasFd is true, then
            if has_fd {
                let mnfd_str =
                    <DirectHandle<String>>::from_handle_internalized_string(factory.minimum_fraction_digits_string());
                // i. Let mnfd be ? DefaultNumberOption(mnfd, 0, 100, undefined).
                let mut mnfd: i32 = 0;
                if !default_number_option(isolate, mnfd_obj, 0, 100, -1, mnfd_str).to(mnfd.p()) {
                    return nothing::<NumberFormatDigitOptions>();
                }
                // ii. Let mxfd be ? DefaultNumberOption(mxfd, 0, 100, undefined).
                let mut mxfd: i32 = 0;
                if !default_number_option(isolate, mxfd_obj, 0, 100, -1, mxfd_str).to(mxfd.p()) {
                    return nothing::<NumberFormatDigitOptions>();
                }
                // iii. If mnfd is undefined, set mnfd to min(mnfdDefault, mxfd).
                if is_undefined_object(mnfd_obj.deref_object()) {
                    mnfd = mnfd_default.min(mxfd);
                } else if is_undefined_object(mxfd_obj.deref_object()) {
                    // iv. Else if mxfd is undefined, set mxfd to max(mxfdDefault,
                    // mnfd).
                    mxfd = mxfd_default.max(mnfd);
                } else if mnfd > mxfd {
                    // v. Else if mnfd is greater than mxfd, throw a RangeError
                    // exception.
                    throw_new_error_2!(
                        isolate,
                        new_range_error_with_args_string_direct_handle(
                            MessageTemplate::PropertyValueOutOfRange,
                            mxfd_str
                        )
                    );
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
            digit_options.rounding_type = RoundingType::MorePrecision;
            // 27. Else if roundingPriority is "morePrecision", then
        } else if matches!(digit_options.rounding_priority, RoundingPriority::MorePrecision) {
            // i. Set intlObj.[[RoundingType]] to morePrecision.
            digit_options.rounding_type = RoundingType::MorePrecision;
            // 28. Else if roundingPriority is "lessPrecision", then
        } else if matches!(digit_options.rounding_priority, RoundingPriority::LessPrecision) {
            // i. Set intlObj.[[RoundingType]] to lessPrecision.
            digit_options.rounding_type = RoundingType::LessPrecision;
            // 29. Else if hasSd, then
        } else if has_sd {
            // i. Set intlObj.[[RoundingType]] to significantDigits.
            digit_options.rounding_type = RoundingType::SignificantDigits;
            // 30. Else,
        } else {
            // i.Set intlObj.[[RoundingType]] to fractionDigits.
            digit_options.rounding_type = RoundingType::FractionDigits;
        }
        // 31. If roundingIncrement is not 1, then
        if digit_options.rounding_increment != 1 {
            // a. If intlObj.[[RoundingType]] is not fractionDigits, throw a TypeError
            // exception.
            if !matches!(digit_options.rounding_type, RoundingType::FractionDigits) {
                throw_new_error_4!(isolate, new_type_error(MessageTemplate::BadRoundingType));
            }
            // b. If intlObj.[[MaximumFractionDigits]] is not equal to
            // intlObj.[[MinimumFractionDigits]], throw a range_error exception.
            if digit_options.maximum_fraction_digits != digit_options.minimum_fraction_digits {
                throw_new_error_2!(
                    isolate,
                    new_range_error_with_args_string_direct_handle(MessageTemplate::PropertyValueOutOfRange, mxfd_str)
                );
            }
        }
        just_copy_4(digit_options.p())
    }
}

/// https://tc39.es/ecma402/#sec-bestavailablelocale
pub unsafe fn best_available_locale(ret: Ptr<string>, available_locales: Ptr<SetStringString>, candidate: Ptr<string>) {
    // 1. Let candidate be locale (passed by value).
    // 2. Repeat,
    loop {
        // 2.a. If availableLocales contains an element equal to candidate, return
        //      candidate.
        if ne_tree_const_iterator(
            available_locales.find::<__tree_node<string, string>>(candidate),
            available_locales.end(),
        ) {
            *ret.m() = string::new_move(candidate);
            return;
        }
        // 2.b. Let pos be the character index of the last occurrence of "-"
        //      (U+002D) within candidate. If that character does not occur, return
        //      undefined.
        let mut pos = candidate.rfind_2(b'-' as i8, usize::MAX);
        if pos == usize::MAX {
            *ret.m() = string::new();
            return;
        }
        // 2.c. If pos ≥ 2 and the character "-" occurs at index pos-2 of candidate,
        //      decrease pos by 2.
        if pos >= 2 && *candidate.index_mut(pos - 2) as u8 == b'-' {
            pos -= 2;
        }
        // 2.d. Let candidate be the substring of candidate from position 0,
        //      inclusive, to position pos, exclusive.
        candidate.erase_usize(pos, usize::MAX);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedLocale {
    pub no_extensions_locale: string,
    pub extension: string_view,
}

impl ParsedLocale {
    #[inline]
    pub unsafe fn new() -> Self { Self { no_extensions_locale: string::new(), extension: string_view::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.no_extensions_locale.destroy(); }
}

impl rt::Destroy for ParsedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParsedLocale) { ParsedLocale::destroy(&*this) }
}

/// Returns a struct containing a bcp47 tag without unicode extensions
/// and the removed unicode extensions.
///
/// For example, given 'en-US-u-co-emoji' returns 'en-US' and
/// 'u-co-emoji'.
pub unsafe fn parse_bcp47_locale(ret: Ptr<ParsedLocale>, locale: string_view) {
    let length = locale.length();
    *ret.m() = ParsedLocale::new();
    let _parsed_locale = rt::guard(ret);
    // Privateuse or grandfathered locales have no extension sequences.
    if length > 1 && *locale.index(1) as u8 == b'-' {
        // Check to make sure that this really is a grandfathered or
        // privateuse extension. ICU can sometimes mess up the
        // canonicalization.
        // DCHECK(locale[0] == 'x' || locale[0] == 'i');
        ret.no_extensions_locale.assign_2(locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let unicode_extension_start = locale.find_str_2(c"-u-".p(), 0);
    // No unicode extensions found.
    if unicode_extension_start == usize::MAX {
        ret.no_extensions_locale.assign_2(locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let private_extension_start = locale.find_str_2(c"-x-".p(), 0);
    // Unicode extensions found within privateuse subtags don't count.
    if private_extension_start != usize::MAX && private_extension_start < unicode_extension_start {
        ret.no_extensions_locale.assign_2(locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let mut unicode_extension_end = length;
    rt::dcheck!(length > 2);
    // Find the end of the extension production as per the bcp47 grammar
    // by looking for '-' followed by 2 chars and then another '-'.
    let mut i = unicode_extension_start.wrapping_add(1);
    'outer: while i < length.wrapping_sub(2) {
        'next: {
            if *locale.index(i) as u8 != b'-' {
                break 'next;
            }
            if *locale.index(i.wrapping_add(2)) as u8 == b'-' {
                unicode_extension_end = i;
                break 'outer;
            }
            i = i.wrapping_add(2);
        }
        i = i.wrapping_add(1);
    }
    let beginning = locale.substr_i8(0, unicode_extension_start);
    let end = locale.substr_i8(unicode_extension_end, usize::MAX);
    ret.no_extensions_locale.reserve(beginning.length().wrapping_add(end.length()));
    ret.no_extensions_locale.assign(beginning);
    ret.no_extensions_locale.append_string_view(end);
    ret.m().extension =
        locale.substr_i8(unicode_extension_start, unicode_extension_end.wrapping_sub(unicode_extension_start));
    core::mem::forget(_parsed_locale);
}

/// https://tc39.es/ecma402/#sec-lookupsupportedlocales
pub unsafe fn lookup_supported_locales(
    ret: Ptr<vector<string, allocator<string>>>,
    available_locales: Ptr<SetStringString>,
    requested_locales: Ptr<vector<string, allocator<string>>>,
) {
    // 1. Let subset be a new empty List.
    *ret.m() = vector::new();
    let _subset = rt::guard(ret);
    // 2. For each element locale of requestedLocales in List order, do
    for locale in rt::each(requested_locales.begin().__i, requested_locales.end().__i) {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        rt::scoped!(
            string,
            no_extension_locale = {
                rt::object!(ParsedLocale, t = parse_bcp47_locale(locale.to_basic_string_view()));
                string::new_move(t.no_extensions_locale.p())
            }
        );
        // 2. b. Let availableLocale be
        //       best_available_locale(availableLocales, noExtensionsLocale).
        rt::object!(
            string,
            available_locale = best_available_locale(
                available_locales,
                Ptr::to(&mut rt::scoped(string::new_move(no_extension_locale.p())).0)
            )
        );
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !available_locale.empty() {
            ret.push_back_copy_3(locale);
        }
    }
    // 3. Return subset.
    core::mem::forget(_subset);
}

pub unsafe fn build_locale_matcher(
    ret: Ptr<LocaleMatcher>,
    isolate: Ptr<Isolate>,
    available_locales: Ptr<SetStringString>,
    status: Ptr<UErrorCode>,
) {
    rt::local!(default_locale, Locale);
    for_language_tag(
        default_locale.raw(),
        rt::same_bytes(StringPiece::from_string(isolate.default_locale())),
        status.raw(),
    );
    let _default_locale = rt::guard(default_locale);
    rt::scoped!(LocaleMatcherBuilder, builder = LocaleMatcherBuilder::new());
    if u_failure(*status) != 0 {
        build(ret.raw(), builder.p().raw(), status.raw());
        return;
    }
    set_default_locale(builder.p().raw(), default_locale.raw());
    let it = available_locales.begin();
    while ne_tree_const_iterator(it, available_locales.end()) {
        {
            *status.m() = U_ZERO_ERROR;
            rt::local!(l, Locale);
            for_language_tag(
                l.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), it.c_str().raw());
                    *v
                }),
                status.raw(),
            );
            let _l = rt::guard(l);
            // skip invalid locale such as no-NO-NY
            if u_success(*status) != 0 {
                add_supported_locale(builder.p().raw(), l.raw());
            }
        }
        it.inc();
    }
    build(ret.raw(), builder.p().raw(), status.raw());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Iterator {
    pub base: LocaleIterator,
    pub locales: Ptr<vector<Locale, allocator<Locale>>>,
    pub iter: __wrap_iter<Ptr<Locale>>,
}

rt::derives!(Iterator, base: LocaleIterator);

impl Iterator {
    #[inline]
    pub unsafe fn new(locales: Ptr<vector<Locale, allocator<Locale>>>) -> Self {
        let mut this = Self { base: LocaleIterator::new(), locales, iter: locales.cbegin() };
        this.vptr = Ptr::new(rt::table!(ITERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { dispose_10(self.p().raw() as *mut LocaleIterator); }

    #[inline]
    pub unsafe fn has_next(&self) -> i8 { !eq_wrap_iter(self.iter, self.locales.cend()) as i8 }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Locale> { self.iter.post_inc(0).deref() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorVtable {
    pub destroy: unsafe extern "C" fn(*mut Iterator),
    pub delete: unsafe extern "C" fn(*mut Iterator),
    pub has_next: unsafe extern "C" fn(*const Iterator) -> i8,
    pub next: unsafe extern "C" fn(*mut Iterator) -> *const Locale,
}

impl rt::Destroy for Iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Iterator) { Iterator::destroy(&*this) }
}

unsafe extern "C" fn iterator_vtable_destroy(p0: *mut Iterator) { (*p0).destroy() }
unsafe extern "C" fn iterator_vtable_delete(p0: *mut Iterator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn iterator_vtable_has_next(p0: *const Iterator) -> i8 { (*p0).has_next() }
unsafe extern "C" fn iterator_vtable_next(p0: *mut Iterator) -> *const Locale {
    let p_ = (*p0).next();
    p_.raw()
}
pub static ITERATOR_VTABLE: rt::Const<(rt::VTable<IteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorVtable {
        destroy: iterator_vtable_destroy,
        delete: iterator_vtable_delete,
        has_next: iterator_vtable_has_next,
        next: iterator_vtable_next,
    },
},));

/// https://tc39.es/ecma402/#sec-bestfitmatcher
/// The best_fit_matcher abstract operation compares requestedLocales, which must
/// be a List as returned by canonicalize_locale_list, against the locales in
/// availableLocales and determines the best available language to meet the
/// request. The algorithm is implementation dependent, but should produce
/// results that a typical user of the requested locales would perceive
/// as at least as good as those produced by the lookup_matcher abstract
/// operation. Options specified through Unicode locale extension sequences must
/// be ignored by the algorithm. Information about such subsequences is returned
/// separately. The abstract operation returns a record with a [[locale]] field,
/// whose value is the language tag of the selected locale, which must be an
/// element of availableLocales. If the language tag of the request locale that
/// led to the selected locale contained a Unicode locale extension sequence,
/// then the returned record also contains an [[extension]] field whose value is
/// the first Unicode locale extension sequence within the request locale
/// language tag.
pub unsafe fn best_fit_matcher(
    ret: Ptr<string>,
    isolate: Ptr<Isolate>,
    available_locales: Ptr<SetStringString>,
    requested_locales: Ptr<vector<string, allocator<string>>>,
) {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(vector<Locale, allocator<Locale>>, locales = vector::<Locale, allocator<Locale>>::new());
    for locale_str in rt::each(requested_locales.begin().__i, requested_locales.end().__i) {
        rt::local!(locale, Locale);
        for_language_tag(locale.raw(), rt::same_bytes(StringPiece::from_string(locale_str)), status.p().raw());
        let _locale = rt::guard(locale);
        if u_success(status) != 0 {
            locales.push_back_copy_8(locale);
        }
        status = U_ZERO_ERROR;
    }
    rt::scoped!(Iterator, iter = Iterator::new(locales.p()));
    {
        rt::object!(LocaleMatcher, t = build_locale_matcher(isolate, available_locales, status.p()));
        rt::temp!(t_2, LocaleMatcherResult);
        get_best_match_result_locale_iterator(t_2.p().raw(), t.raw(), iter.base.p().raw(), status.p().raw());
        rt::temp!(t_3, Locale);
        make_resolved_locale(t_3.p().raw(), t_2.live().raw(), status.p().raw());
        t_3.live().to_language_tag(ret, status.p());
    }
    let _bestfit = rt::guard(ret);
    rt::dcheck!(u_success(status) != 0);
    core::mem::forget(_bestfit);
}

/// ECMA 402 9.2.8 best_fit_supported_locales(availableLocales, requestedLocales)
/// https://tc39.es/ecma402/#sec-bestfitsupportedlocales
pub unsafe fn best_fit_supported_locales(
    ret: Ptr<vector<string, allocator<string>>>,
    isolate: Ptr<Isolate>,
    available_locales: Ptr<SetStringString>,
    requested_locales: Ptr<vector<string, allocator<string>>>,
) {
    let mut status = U_ZERO_ERROR;
    rt::object!(LocaleMatcher, matcher = build_locale_matcher(isolate, available_locales, status.p()));
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    if u_success(status) != 0 {
        let it = requested_locales.cbegin();
        while !eq_wrap_iter(it, requested_locales.cend()) {
            'next: {
                status = U_ZERO_ERROR;
                rt::local!(desired, Locale);
                for_language_tag(
                    desired.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), it.c_str().raw());
                        *v
                    }),
                    status.p().raw(),
                );
                let _desired = rt::guard(desired);
                rt::local!(matched, LocaleMatcherResult);
                get_best_match_result(matched.raw(), matcher.raw(), desired.raw(), status.p().raw());
                let _matched = rt::guard(matched);
                if u_failure(status) != 0 {
                    break 'next;
                }
                if matched.get_supported_index() < 0 {
                    break 'next;
                }
                // The best_fit_supported_locales abstract operation returns the *SUBSET* of
                // the provided BCP 47 language priority list requestedLocales for which
                // availableLocales has a matching locale when using the Best Fit Matcher
                // algorithm. Locales appear in the same order in the returned list as in
                // requestedLocales. The steps taken are implementation dependent.
                rt::object!(string, mut bestfit = desired.to_language_tag(status.p()));
                if u_failure(status) != 0 {
                    break 'next;
                }
                ret.push_back_copy_3(bestfit.p());
            }
            it.post_inc(0);
        }
    }
    core::mem::forget(_result);
}

/// https://tc39.es/ecma262/#sec-createarrayfromlist
pub unsafe fn create_array_from_list(
    isolate: Ptr<Isolate>,
    elements: Ptr<vector<string, allocator<string>>>,
    attr: PropertyAttributes,
) -> MaybeDirectHandle<JSArray> {
    let factory = isolate.factory();
    // Let array be ! ArrayCreate(0).
    let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array(
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let length = elements.size() as u32;
    // 3. Let n be 0.
    // 4. For each element e of elements, do
    for i in 0..length {
        // a. Let status be CreateDataProperty(array, ! ToString(n), e).
        let part = elements.index_mut(i as usize);
        let value = <DirectHandle<String>>::from_handle(
            factory.new_string_from_utf8(part.to_basic_string_view(), AllocationType::Young).to_handle_checked(),
        );
        maybe_return!(
            JSObject::add_data_element(
                isolate,
                DirectHandle::from_direct_handle_js_array(array),
                i,
                DirectHandle::from_direct_handle(value),
                attr
            ),
            MaybeDirectHandle::<JSArray>::new()
        );
    }
    // 5. Return array.
    MaybeDirectHandle::from_direct_handle(array)
}

/// ECMA 402 9.2.9 supported_locales(availableLocales, requestedLocales, options)
/// https://tc39.es/ecma402/#sec-supportedlocales
pub unsafe fn supported_locales(
    isolate: Ptr<Isolate>,
    method_name: Ptr<i8>,
    available_locales: Ptr<SetStringString>,
    requested_locales: Ptr<vector<string, allocator<string>>>,
    options: DirectHandle<Object, Handle<Object>>,
) -> MaybeDirectHandle<JSObject> {
    rt::scoped!(vector<string, allocator<string>>, supported_locales = vector::<string, allocator<string>>::new());
    // 1. Set options to ? CoerceOptionsToObject(options).
    let mut options_obj = <DirectHandle<JSReceiver>>::new();
    assign_return_on_exception!(options_obj.p(), coerce_options_to_object(isolate, options, method_name));
    // 2. Let matcher be ? GetOption(options, "localeMatcher", "string",
    //       « "lookup", "best fit" », "best fit").
    let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options_obj, method_name);
    maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<JSObject>::new());
    let matcher = maybe_locale_matcher.from_just();
    // 3. If matcher is "best fit", then
    //    a. Let supportedLocales be BestFitSupportedLocales(availableLocales,
    //       requestedLocales).
    if matches!(matcher, MatcherOption::BestFit) && V8_FLAGS.harmony_intl_best_fit_matcher.to_value() {
        rt::object!(vector<string, allocator<string>>, t = best_fit_supported_locales(isolate, available_locales, requested_locales));
        supported_locales.assign_move_move(t);
    } else {
        // 4. Else,
        //    a. Let supportedLocales be LookupSupportedLocales(availableLocales,
        //       requestedLocales).
        rt::object!(vector<string, allocator<string>>, t = lookup_supported_locales(available_locales, requested_locales));
        supported_locales.assign_move_move(t);
    }
    // 5. Return CreateArrayFromList(supportedLocales).
    MaybeDirectHandle::from_maybe_direct_handle(create_array_from_list(
        isolate,
        Ptr::to(&mut rt::scoped(vector::new_copy_vector(supported_locales.p())).0),
        NONE,
    ))
}

impl Intl {
    /// ecma-402 https://tc39.es/ecma262/#sec-intl.getcanonicallocales
    pub unsafe fn get_canonical_locales(
        isolate: Ptr<Isolate>,
        locales: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSArray> {
        // 1. Let ll be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_ll = Self::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_ll.is_empty_2() {
            return MaybeDirectHandle::<JSArray>::new();
        }
        // 2. Return CreateArrayFromList(ll).
        rt::object!(vector<string, allocator<string>>, t = maybe_ll.from_just_string_vector());
        create_array_from_list(isolate, t, NONE)
    }
}

pub unsafe fn available_collations(isolate: Ptr<Isolate>) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_keyword_values(c"collation".as_ptr(), status.p().raw()))));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    rt::scoped!(
        function_5<*mut string, *const __policy_storage, *const i8>,
        t = rt::function!(|ret: Ptr<string>, value: Ptr<i8>| {
            *ret.m() = string::with_value(
                Ptr::new(uloc_to_unicode_locale_type_78(c"co".as_ptr(), value.raw())),
                rt::zeroed!(allocator<i8>),
            );
        })
    );
    let a = enumeration.get();
    rt::object!(function_2<*const i8>, t_2 = <function_2<*const i8>>::construct(Some(Intl::remove_collation_plain)));
    Intl::to_js_array(isolate, t.p(), a, t_2, true)
}

pub unsafe fn vector_to_js_array(
    isolate: Ptr<Isolate>,
    array: Ptr<vector<string, allocator<string>>>,
) -> MaybeDirectHandle<JSArray> {
    let factory = isolate.factory();
    let fixed_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        array.size() as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut index: u32 = 0;
    for item in rt::each(array.begin().__i, array.end().__i) {
        let str_ = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked_string_view(item.to_basic_string_view(), AllocationType::Young),
        );
        fixed_array.set_value(index, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        index = index.wrapping_add(1);
    }
    MaybeDirectHandle::from_handle::<JSArray, _>(factory.new_js_array_with_elements(
        DirectHandle::from_direct_handle_fixed_array(fixed_array),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceAvailableCurrencies {
    pub list: vector<string, allocator<string>>,
}

impl ResourceAvailableCurrencies {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { list: vector::new() };
        let mut status = U_ZERO_ERROR;
        let uenum = Ptr::new(ucurr_open_iso_currencies_78(UCURR_COMMON | UCURR_NON_DEPRECATED, status.p().raw()));
        rt::dcheck!(u_success(status) != 0);
        let mut next: Ptr<i8> = Ptr::null();
        while u_success(status) != 0
            && !({
                next = Ptr::new(uenum_next_78(uenum.raw(), ptr::null_mut(), status.p().raw()));
                next
            })
            .is_null()
        {
            // Work around the issue that we do not support VEF currency code
            // in DisplayNames by not reporting it.
            if strcmp(next.raw(), c"VEF".as_ptr()) == 0 {
                continue;
            }
            this.add_if_available(next);
        }
        // Work around the issue that we do support the following currency codes
        // in DisplayNames but the ICU API is not reporting it.
        this.add_if_available(c"SVC".p());
        this.add_if_available(c"XDR".p());
        this.add_if_available(c"XSU".p());
        this.add_if_available(c"ZWL".p());
        sort::<_, Ptr<string>, _, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>>(
            this.list.begin_mut(),
            this.list.end_mut(),
        );
        uenum_close_78(uenum.raw());
        this
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<vector<string, allocator<string>>> { self.list.p() }

    #[inline]
    pub unsafe fn add_if_available(&self, currency: Ptr<i8>) {
        rt::local!(code, UnicodeString);
        construct_with_src(code.raw(), currency.raw(), -1, UnicodeString::INVARIANT);
        let _code = rt::guard(code);
        let mut status = U_ZERO_ERROR;
        let mut len: i32 = 0;
        let result = Ptr::new(ucurr_get_name_78(
            get_terminated_buffer(code.raw()),
            c"en".as_ptr(),
            UCURR_LONG_NAME,
            ptr::null_mut(),
            len.p().raw(),
            status.p().raw(),
        ));
        if u_success(status) != 0 && u_strcmp_78(result.raw(), get_terminated_buffer(code.raw())) != 0 {
            self.list.push_back(Ptr::to(&mut rt::scoped(string::with_value(currency, rt::zeroed!(allocator<i8>))).0));
        }
    }
}

rt::forward!(ResourceAvailableCurrencies as New: new() -> Self = Self::new);

pub unsafe fn get_available_currencies() -> Ptr<vector<string, allocator<string>>> {
    AVAILABLE_CURRENCIES.p().pointer::<24>().get()
}

pub static AVAILABLE_CURRENCIES: rt::Global<
    LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>>,
> = rt::Global::zeroed();

pub unsafe fn available_currencies(isolate: Ptr<Isolate>) -> MaybeDirectHandle<JSArray> {
    vector_to_js_array(isolate, get_available_currencies())
}

pub unsafe fn available_numbering_systems(isolate: Ptr<Isolate>) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_available_names(status.p().raw()))));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    // Need to filter out isAlgorithmic
    Intl::to_js_array(isolate, Ptr::to(&mut rt::scoped::<function_5<*mut string, *const __policy_storage, *const i8>>(rt::function!(|ret: Ptr<string>, value: Ptr<i8>| {
        *ret.m() = string::with_value(Ptr::new(uloc_to_unicode_locale_type_78(c"nu".as_ptr(), value.raw())), rt::zeroed!(allocator<i8>));
    })).0), enumeration.get(), Ptr::to(&mut rt::scoped::<function_2<*const i8>>(rt::function!(|value: Ptr<i8>| -> bool {
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<NumberingSystem, default_delete<NumberingSystem>>, numbering_system = unique_ptr::<NumberingSystem, default_delete<NumberingSystem>>::with_ptr(Ptr::new(create_instance_by_name(value.raw(), status.p().raw()))));
        // Skip algorithmic one since chrome filter out the resource.
        u_failure(status) != 0 || is_algorithmic(numbering_system.arrow().raw()) != 0
    })).0), true)
}

pub unsafe fn available_time_zones(isolate: Ptr<Isolate>) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(create_time_zone_id_enumeration(UCAL_ZONE_TYPE_CANONICAL_LOCATION, ptr::null(), ptr::null(), status.p().raw()))));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    Intl::to_js_array(
        isolate,
        Ptr::to(
            &mut rt::scoped(
                function_5::<*mut string, *const __policy_storage, *const i8>::from_ptrrtcvoid(Ptr::null()),
            )
            .0,
        ),
        enumeration.get(),
        Ptr::to(&mut rt::scoped(<function_2<*const i8>>::from_ptrrtcvoid(Ptr::null())).0),
        true,
    )
}

pub unsafe fn available_units(isolate: Ptr<Isolate>) -> MaybeDirectHandle<JSArray> {
    let factory = isolate.factory();
    rt::object!(SetStringString, sanctioned = Intl::sanctioned_simple_units());
    let fixed_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        sanctioned.size() as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut index: u32 = 0;
    let begin = sanctioned.begin_mut();
    let end = sanctioned.end_mut();
    while ne_tree_const_iterator(begin, end) {
        let item = begin.deref();
        let str_ = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked_string_view(item.to_basic_string_view(), AllocationType::Young),
        );
        fixed_array.set_value(index, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        index = index.wrapping_add(1);
        begin.inc();
    }
    MaybeDirectHandle::from_handle::<JSArray, _>(factory.new_js_array_with_elements(
        DirectHandle::from_direct_handle_fixed_array(fixed_array),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ))
}

impl Intl {
    /// ecma-402 https://tc39.es/ecma262/#sec-intl.supportedvaluesof
    pub unsafe fn supported_values_of(
        isolate: Ptr<Isolate>,
        key_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSArray> {
        let factory = isolate.factory();
        // 1. 1. Let key be ? ToString(key).
        let mut key_str = <DirectHandle<String>>::new();
        assign_return_on_exception!(key_str.p(), Object::to_string_object_direct_handle(isolate, key_obj));
        // 2. If key is "calendar", then
        if String::equals(&factory.calendar_string(), key_str.deref()) {
            // a. Let list be ! AvailableCalendars( ).
            return Self::available_calendars(isolate);
        }
        // 3. Else if key is "collation", then
        if String::equals(&factory.collation_string(), key_str.deref()) {
            // a. Let list be ! AvailableCollations( ).
            return available_collations(isolate);
        }
        // 4. Else if key is "currency", then
        if String::equals(&factory.currency_string(), key_str.deref()) {
            // a. Let list be ! AvailableCurrencies( ).
            return available_currencies(isolate);
        }
        // 5. Else if key is "numberingSystem", then
        if String::equals(&factory.numbering_system_string(), key_str.deref()) {
            // a. Let list be ! AvailableNumberingSystems( ).
            return available_numbering_systems(isolate);
        }
        // 6. Else if key is "timeZone", then
        if String::equals(&factory.time_zone_string(), key_str.deref()) {
            // a. Let list be ! AvailableTimeZones( ).
            return available_time_zones(isolate);
        }
        // 7. Else if key is "unit", then
        if String::equals(&factory.unit_string(), key_str.deref()) {
            // a. Let list be ! AvailableUnits( ).
            return available_units(isolate);
        }
        // 8. Else,
        // a. Throw a RangeError exception.
        // 9. Return ! CreateArrayFromList( list ).

        throw_new_error!(
            isolate,
            new_range_error_with_2_args_string_direct_handle_string(
                MessageTemplate::Invalid,
                factory.new_string_from_static_chars::<4>(Ptr::new(rt::literal(b"key\0")), AllocationType::Young),
                key_str
            )
        );
    }

    /// ECMA 402 Intl.*.supportedLocalesOf
    pub unsafe fn supported_locales_of(
        isolate: Ptr<Isolate>,
        method_name: Ptr<i8>,
        available_locales: Ptr<SetStringString>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSObject> {
        // Let availableLocales be %Collator%.[[AvailableLocales]].

        // Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            requested_locales = Self::canonicalize_locale_list(isolate, locales, false)
        );
        if requested_locales.is_empty_2() {
            return MaybeDirectHandle::<JSObject>::new();
        }
        // Return ? SupportedLocales(availableLocales, requestedLocales, options).
        rt::object!(vector<string, allocator<string>>, t = requested_locales.from_just_string_vector());
        supported_locales(isolate, method_name, available_locales, t, options)
    }
}

pub unsafe fn is_valid_extension_calendar(locale: Ptr<Locale>, key: Ptr<i8>, value: Ptr<string>) -> bool {
    let legacy_type = Ptr::new(uloc_to_legacy_type_78(key.raw(), value.c_str().raw()));
    if legacy_type.is_null() {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = {
        rt::temp!(t, Locale);
        construct_with_language(t.p().raw(), get_base_name(locale.raw()), ptr::null(), ptr::null(), ptr::null());
        unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_keyword_values_for_locale(key.raw(), t.live().raw(), false as i8, status.p().raw())))
    });
    if u_failure(status) != 0 {
        return false;
    }
    let mut length: i32 = 0;
    let object = enumeration.arrow();
    let mut item = Ptr::new(((*object.cast::<Ptr<StringEnumerationVtable>>()).next)(
        object.raw(),
        length.p().raw(),
        status.p().raw(),
    ));
    while u_success(status) != 0 && !item.is_null() {
        if strcmp(legacy_type.raw(), item.raw()) == 0 {
            return true;
        }
        let object_2 = enumeration.arrow();
        item = Ptr::new(((*object_2.cast::<Ptr<StringEnumerationVtable>>()).next)(
            object_2.raw(),
            length.p().raw(),
            status.p().raw(),
        ));
    }
    false
}

pub unsafe fn is_valid_extension_collator(locale: Ptr<Locale>, key: Ptr<i8>, value: Ptr<string>) -> bool {
    let legacy_type = Ptr::new(uloc_to_legacy_type_78(key.raw(), value.c_str().raw()));
    if legacy_type.is_null() {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = {
        rt::temp!(t, Locale);
        construct_with_language(t.p().raw(), get_base_name(locale.raw()), ptr::null(), ptr::null(), ptr::null());
        unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_keyword_values_for_locale_2(key.raw(), t.live().raw(), false as i8, status.p().raw())))
    });
    if u_failure(status) != 0 {
        return false;
    }
    let mut length: i32 = 0;
    let object = enumeration.arrow();
    let mut item = Ptr::new(((*object.cast::<Ptr<StringEnumerationVtable>>()).next)(
        object.raw(),
        length.p().raw(),
        status.p().raw(),
    ));
    while u_success(status) != 0 && !item.is_null() {
        if strcmp(legacy_type.raw(), item.raw()) == 0 {
            return true;
        }
        let object_2 = enumeration.arrow();
        item = Ptr::new(((*object_2.cast::<Ptr<StringEnumerationVtable>>()).next)(
            object_2.raw(),
            length.p().raw(),
            status.p().raw(),
        ));
    }
    false
}

impl Intl {
    /// Check the collation is valid or not for that locale.
    pub unsafe fn is_valid_collation(locale: Ptr<Locale>, value: Ptr<string>) -> bool {
        rt::object!(
            invalid_values = SetStringString::construct_with_il_string(
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"standard".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"search".p(), rt::zeroed!(allocator<i8>))
                    ])
                    .0
                ),
                rt::zeroed!(less<string>)
            )
        );
        if ne_tree_const_iterator(invalid_values.find_mut(value), invalid_values.end_mut()) {
            return false;
        }
        is_valid_extension_collator(locale, c"collation".p(), value)
    }

    /// Check the calendar is well formed.
    pub unsafe fn is_well_formed_calendar(value: string_view) -> bool { JSLocale::is38_alpha_num_list(value) }

    /// Check the currency is well formed.
    /// https://tc39.es/ecma402/#sec-iswellformedcurrencycode
    pub unsafe fn is_well_formed_currency(currency: string_view) -> bool { JSLocale::is3_alpha(currency) }

    /// Check the calendar is valid or not for that locale.
    pub unsafe fn is_valid_calendar(locale: Ptr<Locale>, value: Ptr<string>) -> bool {
        is_valid_extension_calendar(locale, c"calendar".p(), value)
    }

    /// Check the numberingSystem is valid.
    pub unsafe fn is_valid_numbering_system(value: Ptr<string>) -> bool {
        rt::object!(
            invalid_values = SetStringString::construct_with_il_string(
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"native".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"traditio".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"finance".p(), rt::zeroed!(allocator<i8>))
                    ])
                    .0
                ),
                rt::zeroed!(less<string>)
            )
        );
        if ne_tree_const_iterator(invalid_values.find_mut(value), invalid_values.end_mut()) {
            return false;
        }
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<NumberingSystem, default_delete<NumberingSystem>>, numbering_system = unique_ptr::<NumberingSystem, default_delete<NumberingSystem>>::with_ptr(Ptr::new(create_instance_by_name(value.c_str().raw(), status.p().raw()))));
        u_success(status) != 0
            && !eq_unique_ptr(numbering_system, Ptr::null())
            && is_algorithmic(numbering_system.arrow().raw()) == 0
    }
}

pub unsafe fn is_well_formed_numbering_system(value: Ptr<string>) -> bool {
    JSLocale::is38_alpha_num_list(value.to_basic_string_view())
}

pub unsafe fn lookup_and_validate_unicode_extensions(
    ret: Ptr<MapStringBasicStringString>,
    icu_locale: Ptr<Locale>,
    relevant_keys: Ptr<SetStringString>,
) {
    ret.construct();
    let _extensions = rt::guard(ret);
    let mut status = U_ZERO_ERROR;
    rt::local!(builder, LocaleBuilder);
    construct_2(builder.raw());
    let _builder = rt::guard(builder);
    clear_extensions(set_locale(builder.raw(), icu_locale.raw()));
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, keywords = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(create_keywords(icu_locale.raw(), status.p().raw()))));
    if u_failure(status) != 0 {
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
    let object = keywords.arrow();
    let mut keyword = Ptr::new(((*object.cast::<Ptr<StringEnumerationVtable>>()).next)(
        object.raw(),
        length.p().raw(),
        status.p().raw(),
    ));
    while !keyword.is_null() {
        'next: {
            // Ignore failures in ICU and skip to the next keyword.
            //
            // This is fine.™
            if u_failure(status) != 0 {
                status = U_ZERO_ERROR;
                break 'next;
            }
            let value_len =
                get_keyword_value(icu_locale.raw(), keyword.raw(), value.raw() as *mut i8, 157, status.p().raw());
            // Ignore failures in ICU and skip to the next keyword.
            //
            // This is fine.™
            if u_failure(status) != 0 {
                status = U_ZERO_ERROR;
                break 'next;
            }
            // Ensure the `value` is null-terminated even when the `status` is
            // `U_STRING_NOT_TERMINATED_WARNING`.
            *value.cast::<i8>().offset(value_len as isize).m() = 0;
            let bcp47_key = Ptr::new(uloc_to_unicode_locale_key_78(keyword.raw()));
            if !bcp47_key.is_null()
                && ne_tree_const_iterator(relevant_keys.find_str(bcp47_key.p()), relevant_keys.end())
            {
                let mut bcp47_value =
                    Ptr::new(uloc_to_unicode_locale_type_78(bcp47_key.raw(), value.raw() as *const i8));
                let mut is_valid_value = false;
                // 8.h.ii.1.a If keyLocaleData contains requestedValue, then
                if strcmp(c"ca".as_ptr(), bcp47_key.raw()) == 0 {
                    is_valid_value = Intl::is_valid_calendar(
                        icu_locale,
                        Ptr::to(&mut rt::scoped(string::with_value(bcp47_value, rt::zeroed!(allocator<i8>))).0),
                    );
                } else if strcmp(c"co".as_ptr(), bcp47_key.raw()) == 0 {
                    is_valid_value = Intl::is_valid_collation(
                        icu_locale,
                        Ptr::to(&mut rt::scoped(string::with_value(bcp47_value, rt::zeroed!(allocator<i8>))).0),
                    );
                } else if strcmp(c"hc".as_ptr(), bcp47_key.raw()) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
                    rt::object!(
                        valid_values = SetStringString::construct_with_il_string(
                            initializer_list::<string>::of(
                                &rt::scoped([
                                    string::with_value(c"h11".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"h12".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"h23".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"h24".p(), rt::zeroed!(allocator<i8>))
                                ])
                                .0
                            ),
                            rt::zeroed!(less<string>)
                        )
                    );
                    is_valid_value =
                        ne_tree_const_iterator(valid_values.find_str_mut(bcp47_value.p()), valid_values.end_mut());
                } else if strcmp(c"lb".as_ptr(), bcp47_key.raw()) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/segmentation.xml
                    rt::object!(
                        valid_values = SetStringString::construct_with_il_string(
                            initializer_list::<string>::of(
                                &rt::scoped([
                                    string::with_value(c"strict".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"normal".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"loose".p(), rt::zeroed!(allocator<i8>))
                                ])
                                .0
                            ),
                            rt::zeroed!(less<string>)
                        )
                    );
                    is_valid_value =
                        ne_tree_const_iterator(valid_values.find_str_mut(bcp47_value.p()), valid_values.end_mut());
                } else if strcmp(c"kn".as_ptr(), bcp47_key.raw()) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    rt::object!(
                        valid_values = SetStringString::construct_with_il_string(
                            initializer_list::<string>::of(
                                &rt::scoped([
                                    string::with_value(c"true".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"false".p(), rt::zeroed!(allocator<i8>))
                                ])
                                .0
                            ),
                            rt::zeroed!(less<string>)
                        )
                    );
                    is_valid_value =
                        ne_tree_const_iterator(valid_values.find_str_mut(bcp47_value.p()), valid_values.end_mut());
                } else if strcmp(c"kf".as_ptr(), bcp47_key.raw()) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    rt::object!(
                        valid_values = SetStringString::construct_with_il_string(
                            initializer_list::<string>::of(
                                &rt::scoped([
                                    string::with_value(c"upper".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"lower".p(), rt::zeroed!(allocator<i8>)),
                                    string::with_value(c"false".p(), rt::zeroed!(allocator<i8>))
                                ])
                                .0
                            ),
                            rt::zeroed!(less<string>)
                        )
                    );
                    is_valid_value =
                        ne_tree_const_iterator(valid_values.find_str_mut(bcp47_value.p()), valid_values.end_mut());
                } else if strcmp(c"nu".as_ptr(), bcp47_key.raw()) == 0 {
                    is_valid_value = Intl::is_valid_numbering_system(Ptr::to(
                        &mut rt::scoped(string::with_value(bcp47_value, rt::zeroed!(allocator<i8>))).0,
                    ));
                }
                if is_valid_value {
                    ret.insert_pair_string(Ptr::to(
                        &mut rt::scoped(pair::<string, string>::with_u1_string_basic_string_str(
                            bcp47_key,
                            bcp47_value.p(),
                        ))
                        .0,
                    ));
                    set_unicode_locale_keyword(
                        builder.raw(),
                        rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                            rt::local!(v, StringPiece);
                            construct_from_str(v.raw(), bcp47_key.raw());
                            *v
                        }),
                        rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                            rt::local!(v, StringPiece);
                            construct_from_str(v.raw(), bcp47_value.raw());
                            *v
                        }),
                    );
                }
            }
        }
        let object_2 = keywords.arrow();
        keyword = Ptr::new(((*object_2.cast::<Ptr<StringEnumerationVtable>>()).next)(
            object_2.raw(),
            length.p().raw(),
            status.p().raw(),
        ));
    }
    status = U_ZERO_ERROR;
    {
        rt::temp!(t, Locale);
        build_mut(t.p().raw(), builder.raw(), status.p().raw());
        assign_move(icu_locale.raw(), t.live().raw());
    }
    core::mem::forget(_extensions);
}

/// https://tc39.es/ecma402/#sec-lookupmatcher
pub unsafe fn lookup_matcher(
    ret: Ptr<string>,
    isolate: Ptr<Isolate>,
    available_locales: Ptr<SetStringString>,
    requested_locales: Ptr<vector<string, allocator<string>>>,
) {
    // 1. Let result be a new Record.
    let _result = rt::scoped(string::new());
    // 2. For each element locale of requestedLocales in List order, do
    for locale in rt::each(requested_locales.begin().__i, requested_locales.end().__i) {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        rt::object!(ParsedLocale, parsed_locale = parse_bcp47_locale(locale.to_basic_string_view()));
        // 2. b. Let availableLocale be
        //       best_available_locale(availableLocales, noExtensionsLocale).
        best_available_locale(
            ret,
            available_locales,
            Ptr::to(&mut rt::scoped(string::new_move(parsed_locale.no_extensions_locale.p())).0),
        );
        let _available_locale = rt::guard(ret);
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !ret.empty() {
            // Note: The following steps are not performed here because we
            // can use ICU to parse the unicode locale extension sequence
            // as part of Intl::resolve_locale.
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
            ret.append_string_view(parsed_locale.extension);
            core::mem::forget(_available_locale);
            return;
        }
    }
    // 3. Let defLocale be DefaultLocale();
    // 4. Set result.[[locale]] to defLocale.
    // 5. Return result.
    *ret.m() = string::new_copy(isolate.default_locale());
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
    pub unsafe fn resolve_locale(
        ret: Ptr<Maybe<ResolvedLocale>>,
        isolate: Ptr<Isolate>,
        available_locales: Ptr<SetStringString>,
        requested_locales: Ptr<vector<string, allocator<string>>>,
        matcher: MatcherOption,
        relevant_extension_keys: Ptr<SetStringString>,
    ) {
        rt::scoped!(string, locale = string::new());
        if matches!(matcher, MatcherOption::BestFit) && V8_FLAGS.harmony_intl_best_fit_matcher.to_value() {
            rt::object!(string, t = best_fit_matcher(isolate, available_locales, requested_locales));
            locale.assign_move(t);
        } else {
            rt::object!(string, t = lookup_matcher(isolate, available_locales, requested_locales));
            locale.assign_move(t);
        }
        rt::object!(Maybe<Locale>, maybe_icu_locale = create_icu_locale(locale.p()));
        if maybe_icu_locale.is_empty_2() {
            nothing_3(ret);
            return;
        }
        rt::object!(Locale, icu_locale = maybe_icu_locale.from_just_locale());
        rt::object!(
            MapStringBasicStringString,
            extensions = lookup_and_validate_unicode_extensions(icu_locale, relevant_extension_keys)
        );
        let mut canonicalized_locale = rt::room!(string);
        {
            rt::object!(Maybe<string>, t = Self::to_language_tag(icu_locale));
            t.from_just_move_string(canonicalized_locale.p());
        }
        let _canonicalized_locale = rt::guard(canonicalized_locale.p());
        // TODO(gsathya): Remove privateuse subtags from extensions.

        rt::temp!(t, ResolvedLocale);
        let v = t.p();
        v.m().locale = string::new_copy(canonicalized_locale.p());
        construct_copy(v.icu_locale.p().raw(), icu_locale.raw());
        v.extensions.construct_copy::<UniquePtrStringValueTypeString>(extensions);
        just_3(ret, t.live());
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.normalize
    pub unsafe fn normalize(
        isolate: Ptr<Isolate>,
        mut string: DirectHandle<String>,
        form_input: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        let form_name: Ptr<i8>;
        let form_mode: UNormalization2Mode;
        if is_undefined_object(form_input.deref_object()) {
            // default is FNC
            form_name = c"nfc".p();
            form_mode = UNORM2_COMPOSE;
        } else {
            let mut form = <DirectHandle<String>>::new();
            assign_return_on_exception!(form.p(), Object::to_string_object_direct_handle(isolate, form_input));
            if String::equals_isolate(
                isolate,
                form,
                DirectHandle::from_handle_internalized_string(isolate.factory().nfc_string()),
            ) {
                form_name = c"nfc".p();
                form_mode = UNORM2_COMPOSE;
            } else if String::equals_isolate(
                isolate,
                form,
                DirectHandle::from_handle_internalized_string(isolate.factory().nfd_string()),
            ) {
                form_name = c"nfc".p();
                form_mode = UNORM2_DECOMPOSE;
            } else if String::equals_isolate(
                isolate,
                form,
                DirectHandle::from_handle_internalized_string(isolate.factory().nfkc_string()),
            ) {
                form_name = c"nfkc".p();
                form_mode = UNORM2_COMPOSE;
            } else if String::equals_isolate(
                isolate,
                form,
                DirectHandle::from_handle_internalized_string(isolate.factory().nfkd_string()),
            ) {
                form_name = c"nfkc".p();
                form_mode = UNORM2_DECOMPOSE;
            } else {
                let valid_forms =
                    <DirectHandle<String>>::from_handle(isolate.factory().new_string_from_static_chars::<21>(
                        Ptr::new(rt::literal(b"NFC, NFD, NFKC, NFKD\0")),
                        AllocationType::Young,
                    ));
                throw_new_error!(
                    isolate,
                    new_range_error_with_args_string_direct_handle(MessageTemplate::NormalizationForm, valid_forms)
                );
            }
        }
        let length = to_icu_length(string.length());
        string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        rt::object!(result = UnicodeString::construct());
        let _sap = rt::scoped(UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::new());
        let mut status = U_ZERO_ERROR;
        rt::object!(UnicodeString, input = Self::to_icu_unicode_string(isolate, string, 0));
        // Getting a singleton. Should not free it.
        let normalizer = Ptr::new(get_instance(ptr::null(), form_name.raw(), form_mode, status.p().raw()));
        // This should only fail on OOM
        check_4!(u_success(status), c"U_SUCCESS(status)");
        rt::dcheck!(!normalizer.is_null());
        let normalized_prefix_length: i32 = ((*normalizer.cast::<Ptr<Normalizer2Vtable>>()).span_quick_check_yes)(
            normalizer.raw(),
            input.raw(),
            status.p().raw(),
        );
        // Quick return if the input is already normalized.
        if length == normalized_prefix_length {
            return MaybeDirectHandle::from_direct_handle(string);
        }
        rt::local!(unnormalized, UnicodeString);
        temp_sub_string(unnormalized.raw(), input.raw(), normalized_prefix_length, i32::MAX);
        let _unnormalized = rt::guard(unnormalized);
        // Read-only alias of the normalized prefix.
        set_to(
            result.raw(),
            false as i8,
            Ptr::to(&mut rt::scoped(ConstChar16Ptr::new(input.get_buffer())).0).raw(),
            normalized_prefix_length,
        );
        // copy-on-write; normalize the suffix and append to |result|.
        ((*normalizer.cast::<Ptr<Normalizer2Vtable>>()).normalize_second_and_append)(
            normalizer.raw(),
            result.raw(),
            unnormalized.raw(),
            status.p().raw(),
        );
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_string(isolate, result))
    }
}

/// ICUTimezoneCache calls out to ICU for TimezoneCache
/// functionality in a straightforward way.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICUTimezoneCache {
    pub base: TimezoneCache,
    pub timezone: Ptr<TimeZone>,
    pub timezone_name: string,
    pub dst_timezone_name: string,
}

rt::derives!(ICUTimezoneCache, base: TimezoneCache);

impl ICUTimezoneCache {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<TimezoneCache>().m() = TimezoneCache::new();
        self.m().vptr = Ptr::new(rt::table!(ICU_TIMEZONE_CACHE_VTABLE));
        self.m().timezone = Ptr::null();
        self.m().timezone_name = string::new();
        self.m().dst_timezone_name = string::new();
        self.clear(TimezoneCacheTimeZoneDetection::Skip);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ICU_TIMEZONE_CACHE_VTABLE));
        self.clear(TimezoneCacheTimeZoneDetection::Skip);
        self.dst_timezone_name.destroy();
        self.timezone_name.destroy();
        TimezoneCache::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICUTimezoneCacheVtable {
    pub local_timezone: unsafe fn(*mut ICUTimezoneCache, f64) -> *const i8,
    pub daylight_savings_offset: unsafe fn(*mut ICUTimezoneCache, f64) -> f64,
    pub local_time_offset: unsafe fn(*mut ICUTimezoneCache, f64, bool) -> f64,
    pub clear: unsafe fn(*mut ICUTimezoneCache, i32),
    pub destroy: unsafe fn(*mut ICUTimezoneCache),
    pub delete: unsafe fn(*mut ICUTimezoneCache),
}

pub static ICU_TIMEZONE_CACHE_VTABLE: rt::Const<(rt::VTable<ICUTimezoneCacheVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ICUTimezoneCacheVtable {
        local_timezone: |p0, p1| unsafe { (*p0).local_timezone(p1).raw() as *const i8 },
        daylight_savings_offset: |p0, p1| unsafe { (*p0).daylight_savings_offset(p1) },
        local_time_offset: |p0, p1, p2| unsafe { (*p0).local_time_offset(p1, p2) },
        clear: |p0, p1| unsafe { (*p0).clear(TimezoneCacheTimeZoneDetection::from_raw(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl ICUTimezoneCache {
    pub unsafe fn local_timezone(&self, time_ms: f64) -> Ptr<i8> {
        let is_dst = self.daylight_savings_offset(time_ms) != 0.0;
        let name: Ptr<string> = if is_dst { self.dst_timezone_name.p() } else { self.timezone_name.p() };
        if name.empty() {
            rt::object!(result = UnicodeString::construct());
            get_display_name(self.get_time_zone().raw(), is_dst as i8, TimeZone::LONG, result.raw());
            result.add_assign_i32(0);
            rt::scoped!(StringByteSink, byte_sink = StringByteSink::new(name));
            to_utf8(result.raw(), byte_sink.base.p().raw());
        }
        // DCHECK(!name->empty());
        name.c_str()
    }

    pub unsafe fn get_time_zone(&self) -> Ptr<TimeZone> {
        if self.timezone.is_null() {
            self.m().timezone = Ptr::new(create_default());
        }
        self.timezone
    }

    pub unsafe fn get_offsets(&self, time_ms: f64, is_utc: bool, raw_offset: Ptr<i32>, dst_offset: Ptr<i32>) -> bool {
        let mut status = U_ZERO_ERROR;
        if is_utc {
            let object = self.get_time_zone();
            ((*object.cast::<Ptr<TimeZoneVtable>>()).get_offset_3)(
                object.raw(),
                time_ms,
                false as i8,
                raw_offset.raw(),
                dst_offset.raw(),
                status.p().raw(),
            );
        } else {
            // Note that casting TimeZone to BasicTimeZone is safe because we know that
            // icu::TimeZone used here is a BasicTimeZone.
            let object = self.get_time_zone().cast::<BasicTimeZone>();
            ((*object.cast::<Ptr<BasicTimeZoneVtable>>()).get_offset_from_local)(
                object.raw(),
                time_ms,
                UCAL_TZ_LOCAL_FORMER,
                UCAL_TZ_LOCAL_FORMER,
                raw_offset.raw(),
                dst_offset.raw(),
                status.p().raw(),
            );
        }
        u_success(status) != 0
    }

    pub unsafe fn daylight_savings_offset(&self, time_ms: f64) -> f64 {
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        if !self.get_offsets(time_ms, true, raw_offset.p(), dst_offset.p()) {
            return 0.0;
        }
        dst_offset as f64
    }

    pub unsafe fn local_time_offset(&self, time_ms: f64, is_utc: bool) -> f64 {
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        if !self.get_offsets(time_ms, is_utc, raw_offset.p(), dst_offset.p()) {
            return 0.0;
        }
        raw_offset.wrapping_add(dst_offset) as f64
    }

    pub unsafe fn clear(&self, time_zone_detection: TimezoneCacheTimeZoneDetection) {
        if !self.timezone.is_null() {
            ((*self.timezone.cast::<Ptr<TimeZoneVtable>>()).delete)(self.timezone.raw());
        }
        self.m().timezone = Ptr::null();
        self.timezone_name.clear();
        self.dst_timezone_name.clear();
        if matches!(time_zone_detection, TimezoneCacheTimeZoneDetection::Redetect) {
            adopt_default(detect_host_time_zone());
        }
    }
}

impl Intl {
    pub unsafe fn create_time_zone_cache() -> Ptr<TimezoneCache> {
        if V8_FLAGS.icu_timezone_data.to_value() {
            let p = rt::operator_new(size_of::<ICUTimezoneCache>()).cast::<ICUTimezoneCache>();
            p.construct();
            p.cast()
        } else {
            OS::create_timezone_cache()
        }
    }

    /// Shared function to read the "localeMatcher" option.
    pub unsafe fn get_locale_matcher(
        isolate: Ptr<Isolate>,
        options: DirectHandle<JSReceiver>,
        method_name: Ptr<i8>,
    ) -> Maybe<MatcherOption> {
        get_string_option_string_view::<MatcherOption>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().locale_matcher_string()),
            method_name,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"best fit"),
                string_view::of(c"lookup"),
            ])))),
            span::from_array(Ptr::to(&mut array::<MatcherOption, 2> {
                __elems: [MatcherOption::BestFit, MatcherOption::Lookup],
            })),
            optional_2::from_value(MatcherOption::BestFit),
        )
    }

    /// Shared function to read the "numberingSystem" option.
    pub unsafe fn get_numbering_system_isolate(
        isolate: Ptr<Isolate>,
        options: DirectHandle<JSReceiver>,
        method_name: Ptr<i8>,
        result: Ptr<string>,
    ) -> Maybe<bool> {
        let mut output = <DirectHandle<String>>::new();
        let maybe = get_string_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().numbering_system_string()),
            method_name,
            output.p(),
        );
        maybe_return!(maybe, nothing::<bool>());
        if maybe.from_just() {
            {
                rt::object!(string, t = output.to_std_string());
                result.assign_move(t);
            }
            if !is_well_formed_numbering_system(result) {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_range_error_with_2_args_string_direct_handle_internalized_string(
                                MessageTemplate::Invalid,
                                isolate.factory().numbering_system_string(),
                                output,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
            }
            return just(true);
        }
        just(false)
    }

    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { AVAILABLE_LOCALES.p().pointer::<24>().get() }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplSkipResourceCheck> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCalendar {
    pub _empty: u8,
}

impl CheckCalendar {
    #[inline]
    pub unsafe fn key() -> Ptr<i8> { c"calendar".p() }

    #[inline]
    pub unsafe fn path() -> Ptr<i8> { Ptr::null() }
}

rt::forward!(CheckCalendar as Key: key() -> Ptr<i8> = Self::key);
rt::forward!(CheckCalendar as Path: path() -> Ptr<i8> = Self::path);

impl Intl {
    pub unsafe fn get_available_locales_for_date_format() -> Ptr<SetStringString> {
        GET_AVAILABLE_LOCALES_FOR_DATE_FORMAT_AVAILABLE_LOCALES.p().pointer::<24>().get()
    }
}

pub static GET_AVAILABLE_LOCALES_FOR_DATE_FORMAT_AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckCalendar> =
    rt::Global::zeroed();

pub const INFINITY_CHAR: u16 = 0x221e;

impl Intl {
    /// Helper function to convert number field id to type string.
    pub unsafe fn number_field_to_type(
        isolate: Ptr<Isolate>,
        part: Ptr<NumberFormatSpan>,
        text: Ptr<UnicodeString>,
        is_nan: bool,
    ) -> DirectHandle<String> {
        match part.field_id as UNumberFormatFields {
            UNUM_INTEGER_FIELD => {
                if is_nan {
                    return DirectHandle::from_handle_internalized_string(isolate.factory().nan_string_2());
                }
                // en-US-POSIX output "INF" for Infinity
                if text.char_at(part.begin_pos) == INFINITY_CHAR
                    || (part.end_pos.wrapping_sub(part.begin_pos) == 3 && {
                        rt::temp!(t, UnicodeString);
                        temp_sub_string(t.p().raw(), text.raw(), part.begin_pos, 3);
                        rt::temp!(t_2, UnicodeString);
                        (*t.live()).eq_unicode_string({
                            construct_from_str_2(t_2.p().raw(), c"INF".as_ptr());
                            t_2.live()
                        })
                    })
                {
                    return DirectHandle::from_handle_internalized_string(isolate.factory().infinity_string_2());
                }
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().integer_string())
            }
            UNUM_FRACTION_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().fraction_string())
            }
            UNUM_DECIMAL_SEPARATOR_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().decimal_string())
            }
            UNUM_GROUPING_SEPARATOR_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().group_string())
            }
            UNUM_CURRENCY_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().currency_string())
            }
            UNUM_PERCENT_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().percent_sign_string())
            }
            UNUM_SIGN_FIELD => <DirectHandle<String>>::from_handle_internalized_string(
                if text.char_at(part.begin_pos) == b'+' as u16 {
                    isolate.factory().plus_sign_string()
                } else {
                    isolate.factory().minus_sign_string()
                },
            ),
            UNUM_EXPONENT_SYMBOL_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().exponent_separator_string())
            }
            UNUM_EXPONENT_SIGN_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().exponent_minus_sign_string())
            }
            UNUM_EXPONENT_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().exponent_integer_string())
            }
            UNUM_PERMILL_FIELD => {
                // We're not creating any permill formatter, and it's not even clear how
                // that would be possible with the ICU API.
                unreachable!()
            }
            UNUM_COMPACT_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().compact_string())
            }
            UNUM_MEASURE_UNIT_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().unit_string())
            }
            UNUM_APPROXIMATELY_SIGN_FIELD => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().approximately_sign_string())
            }
            _ => unreachable!(),
        }
    }

    /// Helper function to convert a FormattedValue to String
    /// A helper function to convert the FormattedValue for several Intl objects.
    pub unsafe fn formatted_to_string(
        isolate: Ptr<Isolate>,
        formatted: Ptr<FormattedValue>,
    ) -> MaybeDirectHandle<String> {
        let mut status = U_ZERO_ERROR;
        rt::local!(result, UnicodeString);
        ((*formatted.cast::<Ptr<FormattedValueVtable>>()).to_string)(result.raw(), formatted.raw(), status.p().raw());
        let _result = rt::guard(result);
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_string(isolate, result))
    }

    pub unsafe fn to_js_array(
        isolate: Ptr<Isolate>,
        transforms: Ptr<function_5<*mut string, *const __policy_storage, *const i8>>,
        enumeration: Ptr<StringEnumeration>,
        removes: Ptr<function_2<*const i8>>,
        sort: bool,
    ) -> MaybeDirectHandle<JSArray> {
        let mut status = U_ZERO_ERROR;
        rt::scoped!(vector<string, allocator<string>>, array = vector::<string, allocator<string>>::new());
        let mut item = Ptr::new(((*enumeration.cast::<Ptr<StringEnumerationVtable>>()).next)(
            enumeration.raw(),
            ptr::null_mut(),
            status.p().raw(),
        ));
        while u_success(status) != 0 && !item.is_null() {
            {
                rt::scoped!(string, current = string::with_value(item, rt::zeroed!(allocator<i8>)));
                if !eq_ptrrtcvoid_2(transforms, Ptr::null()) {
                    rt::object!(string, t = transforms.call(item));
                    current.assign_move(t);
                }
                if eq_ptrrtcvoid(removes, Ptr::null()) || !removes.call_2::<_, bool>(current.c_str()) {
                    array.push_back_copy_3(current.p());
                }
            }
            item = Ptr::new(((*enumeration.cast::<Ptr<StringEnumerationVtable>>()).next)(
                enumeration.raw(),
                ptr::null_mut(),
                status.p().raw(),
            ));
        }
        if sort {
            algorithm::sort::<_, Ptr<string>, _, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>>(
                array.begin_mut(),
                array.end_mut(),
            );
        }
        vector_to_js_array(isolate, array.p())
    }

    pub unsafe fn remove_collation(collation: Ptr<i8>) -> bool {
        strcmp(c"standard".as_ptr(), collation.raw()) == 0 || strcmp(c"search".as_ptr(), collation.raw()) == 0
    }

    /// See the list in https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
    pub unsafe fn sanctioned_simple_units(ret: Ptr<SetStringString>) {
        rt::temp!(t, [string; 45]);
        ret.construct_with_il_string(
            initializer_list::<string>::of(
                ({
                    let a = t.p().cast::<string>();
                    *a.m() = string::with_value(c"acre".p(), rt::zeroed!(allocator<i8>));
                    *a.add(1).m() = string::with_value(c"bit".p(), rt::zeroed!(allocator<i8>));
                    *a.add(2).m() = string::with_value(c"byte".p(), rt::zeroed!(allocator<i8>));
                    *a.add(3).m() = string::with_value(c"celsius".p(), rt::zeroed!(allocator<i8>));
                    *a.add(4).m() = string::with_value(c"centimeter".p(), rt::zeroed!(allocator<i8>));
                    *a.add(5).m() = string::with_value(c"day".p(), rt::zeroed!(allocator<i8>));
                    *a.add(6).m() = string::with_value(c"degree".p(), rt::zeroed!(allocator<i8>));
                    *a.add(7).m() = string::with_value(c"fahrenheit".p(), rt::zeroed!(allocator<i8>));
                    *a.add(8).m() = string::with_value(c"fluid-ounce".p(), rt::zeroed!(allocator<i8>));
                    *a.add(9).m() = string::with_value(c"foot".p(), rt::zeroed!(allocator<i8>));
                    *a.add(10).m() = string::with_value(c"gallon".p(), rt::zeroed!(allocator<i8>));
                    *a.add(11).m() = string::with_value(c"gigabit".p(), rt::zeroed!(allocator<i8>));
                    *a.add(12).m() = string::with_value(c"gigabyte".p(), rt::zeroed!(allocator<i8>));
                    *a.add(13).m() = string::with_value(c"gram".p(), rt::zeroed!(allocator<i8>));
                    *a.add(14).m() = string::with_value(c"hectare".p(), rt::zeroed!(allocator<i8>));
                    *a.add(15).m() = string::with_value(c"hour".p(), rt::zeroed!(allocator<i8>));
                    *a.add(16).m() = string::with_value(c"inch".p(), rt::zeroed!(allocator<i8>));
                    *a.add(17).m() = string::with_value(c"kilobit".p(), rt::zeroed!(allocator<i8>));
                    *a.add(18).m() = string::with_value(c"kilobyte".p(), rt::zeroed!(allocator<i8>));
                    *a.add(19).m() = string::with_value(c"kilogram".p(), rt::zeroed!(allocator<i8>));
                    *a.add(20).m() = string::with_value(c"kilometer".p(), rt::zeroed!(allocator<i8>));
                    *a.add(21).m() = string::with_value(c"liter".p(), rt::zeroed!(allocator<i8>));
                    *a.add(22).m() = string::with_value(c"megabit".p(), rt::zeroed!(allocator<i8>));
                    *a.add(23).m() = string::with_value(c"megabyte".p(), rt::zeroed!(allocator<i8>));
                    *a.add(24).m() = string::with_value(c"meter".p(), rt::zeroed!(allocator<i8>));
                    *a.add(25).m() = string::with_value(c"microsecond".p(), rt::zeroed!(allocator<i8>));
                    *a.add(26).m() = string::with_value(c"mile".p(), rt::zeroed!(allocator<i8>));
                    *a.add(27).m() = string::with_value(c"mile-scandinavian".p(), rt::zeroed!(allocator<i8>));
                    *a.add(28).m() = string::with_value(c"millimeter".p(), rt::zeroed!(allocator<i8>));
                    *a.add(29).m() = string::with_value(c"milliliter".p(), rt::zeroed!(allocator<i8>));
                    *a.add(30).m() = string::with_value(c"millisecond".p(), rt::zeroed!(allocator<i8>));
                    *a.add(31).m() = string::with_value(c"minute".p(), rt::zeroed!(allocator<i8>));
                    *a.add(32).m() = string::with_value(c"month".p(), rt::zeroed!(allocator<i8>));
                    *a.add(33).m() = string::with_value(c"nanosecond".p(), rt::zeroed!(allocator<i8>));
                    *a.add(34).m() = string::with_value(c"ounce".p(), rt::zeroed!(allocator<i8>));
                    *a.add(35).m() = string::with_value(c"percent".p(), rt::zeroed!(allocator<i8>));
                    *a.add(36).m() = string::with_value(c"petabyte".p(), rt::zeroed!(allocator<i8>));
                    *a.add(37).m() = string::with_value(c"pound".p(), rt::zeroed!(allocator<i8>));
                    *a.add(38).m() = string::with_value(c"second".p(), rt::zeroed!(allocator<i8>));
                    *a.add(39).m() = string::with_value(c"stone".p(), rt::zeroed!(allocator<i8>));
                    *a.add(40).m() = string::with_value(c"terabit".p(), rt::zeroed!(allocator<i8>));
                    *a.add(41).m() = string::with_value(c"terabyte".p(), rt::zeroed!(allocator<i8>));
                    *a.add(42).m() = string::with_value(c"week".p(), rt::zeroed!(allocator<i8>));
                    *a.add(43).m() = string::with_value(c"yard".p(), rt::zeroed!(allocator<i8>));
                    *a.add(44).m() = string::with_value(c"year".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
                .raw(),
            ),
            rt::zeroed!(less<string>),
        );
    }
}

// ecma-402/#sec-isvalidtimezonename

pub unsafe fn is_unicode_string_valid_time_zone_name(id: Ptr<UnicodeString>) -> bool {
    let mut status = U_ZERO_ERROR;
    rt::object!(canonical = UnicodeString::construct());
    get_canonical_id(id.raw(), canonical.raw(), status.p().raw());
    u_success(status) != 0 && {
        rt::temp!(t, UnicodeString);
        (*canonical).ne({
            construct_with_src(t.p().raw(), c"Etc/Unknown".as_ptr(), -1, UnicodeString::INVARIANT);
            t.live()
        })
    }
}

impl Intl {
    pub unsafe fn is_valid_time_zone_name(tz: Ptr<TimeZone>) -> bool {
        rt::object!(id = UnicodeString::construct());
        tz.get_id(id);
        is_unicode_string_valid_time_zone_name(id)
    }

    /// Function to support Temporal
    pub unsafe fn time_zone_id_from_index(ret: Ptr<string>, index: i32) {
        // UTC index is 0
        // TODO(b/401065166) Potentially store constant somewhere
        if index == 0 {
            *ret.m() = string::with_value(c"UTC".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(create_enumeration())));
        let mut curr: i32 = 0;
        let mut id = Ptr::<i8>::null();
        let mut status = U_ZERO_ERROR;
        while u_success(status) != 0
            && curr < index
            && !({
                let object = enumeration.arrow();
                id = Ptr::new(((*object.cast::<Ptr<StringEnumerationVtable>>()).next)(
                    object.raw(),
                    ptr::null_mut(),
                    status.p().raw(),
                ));
                id
            })
            .is_null()
        {
            check_4!(u_success(status), c"U_SUCCESS(status)");
            curr += 1;
        }
        check_4!(u_success(status), c"U_SUCCESS(status)");
        check!(!id.is_null(), c"id != nullptr");
        *ret.m() = string::with_value(id, rt::zeroed!(allocator<i8>));
    }

    /// Return the index of timezone which later could be used with
    /// time_zone_id_from_index. Returns -1 while the identifier is not a built-in
    /// TimeZone name.
    pub unsafe fn get_time_zone_index(isolate: Ptr<Isolate>, identifier: DirectHandle<String>) -> i32 {
        if identifier.arrow().arrow().arrow().equals(Tagged::from_tagged(isolate.factory().utc_string().deref())) {
            return 0;
        }
        rt::scoped!(
            string,
            identifier_str =
                string::with_value(rt::scoped(identifier.to_c_string(Ptr::null())).0.get(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(unique_ptr<TimeZone, default_delete<TimeZone>>, tz = {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p().raw(), identifier_str.c_str().raw());
            unique_ptr::<TimeZone, default_delete<TimeZone>>::with_ptr(Ptr::new(create_time_zone(t.live().raw())))
        });
        if !Self::is_valid_time_zone_name(tz.deref()) {
            return -1;
        }
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(create_enumeration())));
        let mut curr: i32 = 0;
        let mut id = Ptr::<i8>::null();
        let mut status = U_ZERO_ERROR;
        while u_success(status) != 0
            && !({
                let object = enumeration.arrow();
                id = Ptr::new(((*object.cast::<Ptr<StringEnumerationVtable>>()).next)(
                    object.raw(),
                    ptr::null_mut(),
                    status.p().raw(),
                ));
                id
            })
            .is_null()
        {
            curr = curr.wrapping_add(1);
            if eq_str(identifier_str.p(), id) {
                return curr;
            }
        }
        check_4!(u_success(status), c"U_SUCCESS(status)");
        // We should not reach here, the !is_valid_time_zone_name should return earlier
        unreachable!()
    }
}

impl FormatRangeSourceTracker {
    pub unsafe fn construct(&self) {
        let p = self.start[1].p();
        let p_2 = self.limit[0].p();
        self.m().limit[1] = 0;
        *p_2.m() = 0;
        *p.m() = *p_2;
        self.m().start[0] = *p;
    }

    pub unsafe fn add(&self, field: i32, start: i32, limit: i32) {
        rt::dcheck!(field < 2);
        *self.start.p().cast::<i32>().offset(field as isize).m() = start;
        *self.limit.p().cast::<i32>().offset(field as isize).m() = limit;
    }

    pub unsafe fn get_source(&self, start: i32, limit: i32) -> FormatRangeSource {
        let mut source = FormatRangeSource::Shared;
        if self.field_contains(0, start, limit) {
            source = FormatRangeSource::StartRange;
        } else if self.field_contains(1, start, limit) {
            source = FormatRangeSource::EndRange;
        }
        source
    }

    // DCHECK_LT(field, 2);
    pub unsafe fn field_contains(&self, field: i32, start: i32, limit: i32) -> bool {
        *self.start.p().cast::<i32>().offset(field as isize) <= start
            && start <= *self.limit.p().cast::<i32>().offset(field as isize)
            && *self.start.p().cast::<i32>().offset(field as isize) <= limit
            && limit <= *self.limit.p().cast::<i32>().offset(field as isize)
    }
}

impl Intl {
    pub unsafe fn source_string(isolate: Ptr<Isolate>, source: FormatRangeSource) -> DirectHandle<String> {
        match source {
            FormatRangeSource::Shared => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().shared_string())
            }
            FormatRangeSource::StartRange => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().start_range_string())
            }
            FormatRangeSource::EndRange => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().end_range_string())
            }
        }
    }

    pub unsafe fn time_zone_id_to_string_isolate(isolate: Ptr<Isolate>, id: Ptr<UnicodeString>) -> MaybeHandle<String> {
        // In CLDR (http://unicode.org/cldr/trac/ticket/9943), Etc/UTC is made
        // a separate timezone ID from Etc/GMT even though they're still the same
        // timezone. We have Etc/UTC because 'UTC', 'Etc/Universal',
        // 'Etc/Zulu' and others are turned to 'Etc/UTC' by ICU. Etc/GMT comes
        // from Etc/GMT0, Etc/GMT+0, Etc/GMT-0, Etc/Greenwich.
        // ecma402#sec-canonicalizetimezonename step 3
        if {
            rt::temp!(t, ConstChar16Ptr);
            *t.p().m() = ConstChar16Ptr::new(Ptr::new((const { &rt::utf16::<8>("Etc/UTC") }).as_ptr()));
            rt::temp!(t_3, UnicodeString);
            construct_with_is_terminated(t_3.p().raw(), true as i8, t.live().raw(), -1);
            (*id).eq_unicode_string(t_3.live()) || {
                rt::temp!(t_4, ConstChar16Ptr);
                *t_4.p().m() = ConstChar16Ptr::new(Ptr::new((const { &rt::utf16::<8>("Etc/GMT") }).as_ptr()));
                rt::temp!(t_2, UnicodeString);
                construct_with_is_terminated(t_2.p().raw(), true as i8, t_4.live().raw(), -1);
                (*id).eq_unicode_string(t_2.live())
            }
        } {
            return MaybeHandle::from_handle(isolate.factory().utc_string());
        }
        // If the id is in the format of GMT[+-]hh:mm, change it to
        // [+-]hh:mm.
        if id.starts_with_const_char16_ptr(
            Ptr::to(&mut rt::scoped(ConstChar16Ptr::new(Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr()))).0),
            3,
        ) != 0
        {
            rt::temp!(t, UnicodeString);
            temp_sub_string(t.p().raw(), id.raw(), 3, i32::MAX);
            return Self::to_string(isolate, t.live());
        }
        Self::to_string(isolate, id)
    }

    /// Same logic as above but for std::string
    pub unsafe fn time_zone_id_to_string(ret: Ptr<string>, id: Ptr<UnicodeString>) {
        if {
            rt::temp!(t, ConstChar16Ptr);
            *t.p().m() = ConstChar16Ptr::new(Ptr::new((const { &rt::utf16::<8>("Etc/UTC") }).as_ptr()));
            rt::temp!(t_3, UnicodeString);
            construct_with_is_terminated(t_3.p().raw(), true as i8, t.live().raw(), -1);
            (*id).eq_unicode_string(t_3.live()) || {
                rt::temp!(t_4, ConstChar16Ptr);
                *t_4.p().m() = ConstChar16Ptr::new(Ptr::new((const { &rt::utf16::<8>("Etc/GMT") }).as_ptr()));
                rt::temp!(t_2, UnicodeString);
                construct_with_is_terminated(t_2.p().raw(), true as i8, t_4.live().raw(), -1);
                (*id).eq_unicode_string(t_2.live())
            }
        } {
            *ret.m() = string::with_value(c"UTC".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::scoped!(string, result = string::new());
        if id.starts_with_const_char16_ptr(
            Ptr::to(&mut rt::scoped(ConstChar16Ptr::new(Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr()))).0),
            3,
        ) != 0
        {
            *ret.m() = {
                rt::temp!(t, UnicodeString);
                temp_sub_string(t.p().raw(), id.raw(), 3, i32::MAX);
                string::new_copy(t.live().to_utf8_string(result.p()))
            };
            return;
        } else {
            id.to_utf8_string(result.p());
        }
        *ret.m() = string::new_move(result.p());
    }

    pub unsafe fn default_time_zone(ret: Ptr<string>) {
        rt::object!(id = UnicodeString::construct());
        {
            rt::scoped!(unique_ptr<TimeZone, default_delete<TimeZone>>, tz = unique_ptr::<TimeZone, default_delete<TimeZone>>::with_ptr(Ptr::new(create_default())));
            tz.get_id(id);
        }
        let mut status = U_ZERO_ERROR;
        rt::object!(canonical = UnicodeString::construct());
        get_canonical_id(id.raw(), canonical.raw(), status.p().raw());
        if u_success(status) == 0 {
            // System timezone APIs can't be trusted to return real, canonicalizeable
            // timezones, so we return UTC when we can't canonicalize it.
            *ret.m() = string::with_value(c"UTC".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        Self::time_zone_id_to_string(ret, canonical);
    }
}

pub unsafe fn create_basic_time_zone_from_index(time_zone_index: i32) -> Ptr<BasicTimeZone> {
    rt::dcheck!(time_zone_index != 0);
    rt::object!(string, t = Intl::time_zone_id_from_index(time_zone_index));
    rt::temp!(t_2, UnicodeString);
    construct_with_src(t_2.p().raw(), t.c_str().raw(), -1, UnicodeString::INVARIANT);
    Ptr::new(create_time_zone(t_2.live().raw()) as *mut BasicTimeZone)
}

/// ICU only support TimeZone information in millisecond but Temporal require
/// nanosecond. For most of the case, we find an approximate millisecond by
/// floor to the millisecond just past the nanosecond_epoch. For negative epoch
/// value, the BigInt Divide will floor closer to zero so we need to minus 1 if
/// the remainder is not zero. For the case of finding previous transition, we
/// need to ceil to the millisecond in the near future of the nanosecond_epoch.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Past,
    Future,
}

pub unsafe fn approximate_millisecond_epoch(
    isolate: Ptr<Isolate>,
    nanosecond_epoch: DirectHandle<BigInt>,
    direction: Direction,
) -> isize {
    let one_million =
        <DirectHandle<BigInt>>::from_handle(BigInt::from_uint64_isolate(isolate, 1000000, AllocationType::Young));
    let mut ms = BigInt::divide(isolate, nanosecond_epoch, one_million).to_handle_checked().as_int64(Ptr::null());
    let remainder = <DirectHandle<BigInt>>::from_handle(
        BigInt::remainder(isolate, nanosecond_epoch, one_million).to_handle_checked(),
    );
    // If the nanosecond_epoch is not on the exact millisecond
    if remainder.to_boolean() {
        if matches!(direction, Direction::Past) {
            if remainder.is_negative() {
                // If the remaninder is negative, we know we have an negative epoch
                // We need to decrease one millisecond.
                // Move to the previous millisecond
                ms = ms.wrapping_sub(1);
            }
        } else if !remainder.is_negative() {
            // Move to the future millisecond
            ms = ms.wrapping_add(1);
        }
    }
    ms
}

/// Helper function to convert the milliseconds in int64_t
/// to a BigInt in nanoseconds.
pub unsafe fn millisecond_to_nanosecond(isolate: Ptr<Isolate>, ms: isize) -> DirectHandle<BigInt> {
    DirectHandle::from_handle(
        BigInt::multiply(
            isolate,
            DirectHandle::from_handle(BigInt::from_int64_isolate(isolate, ms, AllocationType::Young)),
            DirectHandle::from_handle(BigInt::from_uint64_isolate(isolate, 1000000, AllocationType::Young)),
        )
        .to_handle_checked(),
    )
}

impl Intl {
    // Functions to support Temporal

    /// Return the epoch of transition in BigInt or null if there are no
    /// transition.
    pub unsafe fn get_time_zone_offset_transition_nanoseconds(
        isolate: Ptr<Isolate>,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
        transition: IntlTransition,
    ) -> DirectHandle<Object, Handle<Object>> {
        rt::scoped!(unique_ptr<BasicTimeZone, default_delete<BasicTimeZone>>, basic_time_zone = unique_ptr::<BasicTimeZone, default_delete<BasicTimeZone>>::with_ptr(create_basic_time_zone_from_index(time_zone_index)));
        rt::local!(icu_transition, TimeZoneTransition);
        construct_9(icu_transition.raw());
        let _icu_transition = rt::guard(icu_transition);
        let has_transition: i8 = match transition {
            IntlTransition::Next => {
                let object = basic_time_zone.arrow();
                ((*object.cast::<Ptr<BasicTimeZoneVtable>>()).get_next_transition)(
                    object.raw(),
                    approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Past) as f64,
                    false as i8,
                    icu_transition.raw(),
                )
            }
            IntlTransition::Previous => {
                let object = basic_time_zone.arrow();
                ((*object.cast::<Ptr<BasicTimeZoneVtable>>()).get_previous_transition)(
                    object.raw(),
                    approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Future) as f64,
                    false as i8,
                    icu_transition.raw(),
                )
            }
        };
        if has_transition == 0 {
            return DirectHandle::from_handle_null(isolate.factory().null_value());
        }
        // https://tc39.es/ecma262/#sec-temporal-getianatimezonenexttransition and
        // https://tc39.es/ecma262/#sec-temporal-getianatimezoneprevioustransition
        // states: "The operation returns null if no such transition exists for which
        // t ≤ ℤ(nsMaxInstant)." and "The operation returns null if no such transition
        // exists for which t ≥ ℤ(nsMinInstant)."
        //
        // nsMinInstant = -nsMaxInstant = -8.64 × 10^21 => msMinInstant = -8.64 x
        // 10^15
        let ms_min_instant: isize = -8640000000000000;
        // nsMaxInstant = 10^8 × nsPerDay = 8.64 × 10^21 => msMaxInstant = 8.64 x
        // 10^15
        let ms_max_instant: isize = 8640000000000000;
        let time_ms: isize = rt::f64_to_isize(get_time(icu_transition.raw()));
        if time_ms < ms_min_instant || time_ms > ms_max_instant {
            return DirectHandle::from_handle_null(isolate.factory().null_value());
        }
        DirectHandle::from_direct_handle_bigint(millisecond_to_nanosecond(isolate, time_ms))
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
    pub unsafe fn get_time_zone_possible_offset_nanoseconds(
        ret: Ptr<DirectHandleVector<BigInt>>,
        isolate: Ptr<Isolate>,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
    ) {
        rt::scoped!(unique_ptr<BasicTimeZone, default_delete<BasicTimeZone>>, basic_time_zone = unique_ptr::<BasicTimeZone, default_delete<BasicTimeZone>>::with_ptr(create_basic_time_zone_from_index(time_zone_index)));
        let time_ms = approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Past);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status = U_ZERO_ERROR;
        let object = basic_time_zone.arrow();
        ((*object.cast::<Ptr<BasicTimeZoneVtable>>()).get_offset_from_local)(
            object.raw(),
            time_ms as f64,
            UCAL_TZ_LOCAL_FORMER,
            UCAL_TZ_LOCAL_FORMER,
            raw_offset.p().raw(),
            dst_offset.p().raw(),
            status.p().raw(),
        );
        rt::dcheck!(u_success(status) != 0);
        // offset for time_ms interpreted as before a time zone
        // transition
        let offset_former = raw_offset.wrapping_add(dst_offset) as isize;
        let object_2 = basic_time_zone.arrow();
        ((*object_2.cast::<Ptr<BasicTimeZoneVtable>>()).get_offset_from_local)(
            object_2.raw(),
            time_ms as f64,
            UCAL_TZ_LOCAL_LATTER,
            UCAL_TZ_LOCAL_LATTER,
            raw_offset.p().raw(),
            dst_offset.p().raw(),
            status.p().raw(),
        );
        rt::dcheck!(u_success(status) != 0);
        // offset for time_ms interpreted as after a time zone
        // transition
        let offset_latter = raw_offset.wrapping_add(dst_offset) as isize;
        *ret.m() = DirectHandleVector::new(isolate);
        let _result = rt::guard(ret);
        if offset_former == offset_latter {
            // For most of the time, when either interpretation are the same, we are not
            // in a moment of offset transition based on rule changing: Just return that
            // value.
            ret.push_back(millisecond_to_nanosecond(isolate, offset_former));
        } else if offset_former > offset_latter {
            // When the input represents a local time repeating multiple times at a
            // negative time zone transition (e.g. when the daylight saving time ends
            // or the time zone offset is decreased due to a time zone rule change).
            ret.push_back(millisecond_to_nanosecond(isolate, offset_former));
            ret.push_back(millisecond_to_nanosecond(isolate, offset_latter));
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
    pub unsafe fn get_time_zone_offset_nanoseconds(
        isolate: Ptr<Isolate>,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
    ) -> isize {
        rt::scoped!(unique_ptr<BasicTimeZone, default_delete<BasicTimeZone>>, basic_time_zone = unique_ptr::<BasicTimeZone, default_delete<BasicTimeZone>>::with_ptr(create_basic_time_zone_from_index(time_zone_index)));
        let time_ms = approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Past);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status = U_ZERO_ERROR;
        let object = basic_time_zone.arrow().cast::<TimeZone>();
        ((*object.cast::<Ptr<TimeZoneVtable>>()).get_offset_3)(
            object.raw(),
            time_ms as f64,
            false as i8,
            raw_offset.p().raw(),
            dst_offset.p().raw(),
            status.p().raw(),
        );
        rt::dcheck!(u_success(status) != 0);
        // Turn ms into ns
        raw_offset.wrapping_add(dst_offset) as isize * 1000000
    }
}
