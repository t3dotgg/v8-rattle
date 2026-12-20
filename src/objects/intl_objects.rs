// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/intl-objects.cc, src/objects/intl-objects.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::experimental::redline::commands::minimize_command;
use crate::gen_::src::inspector::protocol::Protocol;
use crate::imports::{
    add_supported_locale, adopt_default, assign, assign_move, build, build_const, canonicalize, clear_extensions,
    clone_const_2, construct_2, construct_3, construct_9, construct_copy, construct_from_str, construct_from_str_2,
    construct_move, construct_with_is_terminated, construct_with_language, construct_with_src, construct_with_text,
    create_canonical, create_default, create_enumeration, create_instance_4, create_instance_by_name, create_keywords,
    create_time_zone, create_time_zone_id_enumeration, destroy_10, destroy_11, detect_host_time_zone, for_language_tag,
    get_available_names, get_base_name, get_best_match_result, get_best_match_result_locale_iterator, get_canonical_id,
    get_country, get_display_name, get_instance, get_keyword_value, get_keyword_values, get_keyword_values_for_locale,
    get_keyword_values_for_locale_2, get_language, get_name, get_name_2, get_script, get_terminated_buffer, get_time,
    is_algorithmic, make_resolved_locale, set_default_locale, set_locale, set_to, set_unicode_locale_keyword, strcmp,
    temp_sub_string, to_utf8, u_strcmp_78, ucurr_get_name_78, ucurr_open_iso_currencies_78, uenum_close_78,
    uenum_next_78, uloc_open_available_by_type_78, uloc_to_legacy_type_78, uloc_to_unicode_locale_key_78,
    uloc_to_unicode_locale_type_78, ures_close_78, ures_get_by_key_78, ures_open_78,
};
use crate::include::v8_internal::{ICU_COLLATOR_TAG, ICU_LOCALIZED_NUMBER_FORMATTER_TAG, KB, ManagedTypeId};
use crate::include::v8_maybe::{
    Maybe, NULL_MAYBE, just_2, just_3, just_locale, just_move, just_move_2, just_move_vector, nothing_4, nothing_7,
    nothing_bool, nothing_locale, nothing_string, nothing_vector,
};
use crate::lib::functional;
use crate::lib::algorithm::{find_ptr___wrap_iter_4, replace};
use crate::lib::array::{array, to_array_2, to_array_3};
use crate::lib::functional::{function_24, function_3, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::MapStringBasicStringString;
use crate::lib::memory::{
    ConstUniquePtr, UniquePtrBreakIterator, UniquePtrNumberingSystem, UniquePtrStringEnumeration,
    UniquePtrStringTreeNode, UniquePtrStringValueTypeTreeNodeStringBasicString, UniquePtrTimeZone,
    UniquePtrU16ArrayU16, UniquePtrUnicodeString, allocator, default_delete, eq_unique_ptr, eq_x, shared_ptr,
    static_pointer_cast_u_memory,
};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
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
use crate::lib::tree::{TreeConstIteratorStringBasicString, TreeNodeI8CharTraitsString, ne_tree_const_iterator};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{VectorLocale, VectorStringAllocator};
use crate::opaque::UResourceBundle;
use crate::src::base::lazy_instance::{
    LazyInstanceImplCheckCalendar, LazyInstanceImplResourceAvailableCurrencies, LazyInstanceImplSkipResourceCheck,
};
use crate::src::base::logging::{check, check_4, cmp_le_impl_i32, fatal, unreachable, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::timezone_cache::{TimezoneCache, TimezoneCacheTimeZoneDetection};
use crate::src::base::vector::{ConstVector, vector_of_2};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationHint, AllocationType, MAX_UINT32, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::algorithm::{sort_string, transform_i8_2};
use crate::src::copies::lib::array::to_array;
use crate::src::copies::lib::memory::static_pointer_cast;
use crate::src::execution::isolate::{
    DefaultLocale, ICUObjectCacheType, Isolate, StackLimitCheck, assign_return_on_exception,
    assign_return_on_exception_4, maybe_return, throw_new_error,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, handle, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{is_js_locale, is_js_receiver, is_string};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::{
    coerce_options_to_object, default_number_option, get_number_option, get_string_option,
    get_string_option_string_view_matcher_option, get_string_option_string_view_rounding_mode,
    get_string_option_string_view_rounding_priority, get_string_option_string_view_trailing_zero_display,
};
use crate::src::objects::property_details::{NONE, PropertyAttributes};
use crate::src::objects::string::{
    EqualityType, FlatContent, InternalizedString, IsEqualTo, SeqOneByteString, SeqString, SeqTwoByteString, String,
};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::strings::char_predicates::{is_ascii_lower, is_ascii_upper, to_ascii_lower, to_ascii_upper};
use crate::src::strings::string_case::{fast_ascii_case_prefix_length, fast_ascii_convert};
use crate::src::strings::unicode::{ToLowercase, ToUppercase};
use crate::src::utils::allocation::new_array;
use crate::src::utils::memcopy::{copy_chars_u16_u8, copy_chars_u8_u16, copy_chars_u8_u16_2};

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
    pub text: UniquePtrUnicodeString,
    /// may refer to `text` buffer
    pub iterator: UniquePtrBreakIterator,
}

impl IcuBreakIteratorWithText {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::IcuBreakIteratorWithText;

    #[inline]
    pub unsafe fn iterator(this: *mut Self) -> *mut BreakIterator { (*this).iterator.get() }

    #[inline]
    pub unsafe fn text(this: *mut Self) -> *mut UnicodeString { (*this).text.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intl {
    pub _empty: u8,
}

pub type BoundFunctionContextSlot = i32;
pub mod bound_function_context_slot {
    pub const BOUND_FUNCTION: i32 = 2;
    pub const LENGTH: i32 = 3;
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
    pub locale: basic_string<i8>,
    pub icu_locale: Locale,
    pub extensions: MapStringBasicStringString,
}

impl rt::Destroy for ResolvedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResolvedLocale) { ResolvedLocale::destroy(this) }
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
    pub unsafe fn key() -> *const i8 { std::ptr::null::<i8>() }

    #[inline]
    pub unsafe fn path() -> *const i8 { std::ptr::null::<i8>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableLocales<C> {
    pub set: SetStringString,
    pub _of: std::marker::PhantomData<C>,
}

impl<C: Copy> AvailableLocales<C> {
    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        C: Path + Key,
    {
        SetStringString::construct(&raw mut (*this).set);
        let mut status = U_ZERO_ERROR;
        let uenum = uloc_open_available_by_type_78(ULOC_AVAILABLE_WITH_LEGACY_ALIASES, &raw mut status);
        rt::scoped!(VectorStringAllocator, all_locales = VectorStringAllocator::new());
        let mut loc = std::ptr::null::<i8>();
        while !({
            loc = uenum_next_78(uenum, std::ptr::null_mut::<i32>(), &raw mut status);
            loc
        })
        .is_null()
        {
            rt::object!(
                basic_string<i8>,
                locstr = <basic_string<i8>>::construct_with_s(loc, rt::zeroed!(allocator<i8>))
            );
            replace(<basic_string<i8>>::begin(locstr), <basic_string<i8>>::end(locstr), &(b'_' as i8), &(b'-' as i8));
            // Handle special case
            if eq_str(locstr, c"en-US-POSIX".as_ptr()) {
                <basic_string<i8>>::assign_str_2(locstr, c"en-US-u-va-posix".as_ptr());
            }
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut all_locales, locstr);
        }
        uenum_close_78(uenum);
        {
            rt::temp!(t, SetStringString);
            Intl::build_locale_set(t.p(), &raw const all_locales, <C as Path>::path(), <C as Key>::key());
            SetStringString::assign_move_set_move::<TreeNodeI8CharTraitsString>(&raw mut (*this).set, t.live());
        }
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const SetStringString { &raw const (*this).set }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntlTransition {
    Next,
    Previous,
}

/// For locale sensitive functions
pub static CASE_MAPPING_SPECIAL_LOCALES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 4]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"az".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"el".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"lt".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"tr".as_ptr(), __size: 2, _of: std::marker::PhantomData },
]);

impl ResolvedLocale {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).locale);
        construct_3(&raw mut (*this).icu_locale);
        MapStringBasicStringString::construct(&raw mut (*this).extensions);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).locale, &raw mut (*p1).locale);
        construct_move(&raw mut (*this).icu_locale, &raw mut (*p1).icu_locale);
        MapStringBasicStringString::construct_move(&raw mut (*this).extensions, &raw mut (*p1).extensions);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).locale, &raw const (*p1).locale);
        assign(&raw mut (*this).icu_locale, &raw const (*p1).icu_locale);
        MapStringBasicStringString::assign::<UniquePtrStringValueTypeTreeNodeStringBasicString>(
            &raw mut (*this).extensions,
            &raw const (*p1).extensions,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapStringBasicStringString::destroy_3(&raw mut (*this).extensions);
        destroy_10(&raw mut (*this).icu_locale);
        <basic_string<i8>>::destroy(&raw mut (*this).locale);
    }
}

impl Intl {
    pub const ASCII_COLLATION_WEIGHTS_LENGTH: i32 = 256;

    /// Maximum min(left.length, right.length) for which the localeCompare
    /// ASCII fast path is inlined; longer inputs go straight to the builtin.
    pub const INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH: i32 = 32;
}

impl Construct for ResolvedLocale {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ResolvedLocale::construct(this) }
}

impl ConstructCopy<*mut ResolvedLocale, 0, (), (), (), (), (), (), (), (), (), (), 0> for ResolvedLocale {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ResolvedLocale::construct_move(this, p1) }
}

impl AssignMove<*const ResolvedLocale, (), ()> for ResolvedLocale {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { ResolvedLocale::assign(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ResolvedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ResolvedLocale::destroy(this) }
}

impl Key for SkipResourceCheck {
    #[inline(always)]
    unsafe fn key() -> *const i8 { SkipResourceCheck::key() }
}

impl Path for SkipResourceCheck {
    #[inline(always)]
    unsafe fn path() -> *const i8 { SkipResourceCheck::path() }
}

impl<C: Copy> Construct for AvailableLocales<C>
where
    C: Path + Key,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { AvailableLocales::<C>::construct(this) }
}

/// Performs a SBXCHECK-ed conversion from V8 length to ICU length (int32_t).
pub unsafe fn to_icu_length(value: u32) -> i32 {
    let result = value as i32;
    let _cmp = cmp_le_impl_i32(0, result);
    rt::check!(_cmp, v8_fatal, c"0 <= result");
    result
}

/// Performs a SBXCHECK-ed conversion from ICU length (int32_t) to V8 length.
pub unsafe fn from_icu_length(value: i32) -> u32 {
    let _cmp = cmp_le_impl_i32(0, value);
    rt::check!(_cmp, v8_fatal, c"0 <= value");
    value as u32
}

#[inline]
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
    *(TO_LOWER.p() as *const u8).offset(ch as isize)
}

/// Does not work for U+00DF (sharp-s), U+00B5 (micron), U+00FF, or two-byte
/// values.
#[inline]
pub unsafe fn to_latin1_upper(ch: u8) -> u8 {
    ch & !(((is_ascii_lower::<u8>(ch) || ((ch & 0xE0) == 0xE0 && ch != 0xF7)) as u8) << 5)
}

pub unsafe fn to_upper_fast_ascii(src: ConstVector<u16>, result: DirectHandle<SeqOneByteString>) -> bool {
    // Do a faster loop for the case where all the characters are ASCII.
    let mut ored: u16 = 0;
    let mut index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = *it;
        ored |= ch;
        SeqOneByteString::seq_one_byte_string_set(
            result.arrow().arrow().arrow(),
            index,
            to_ascii_upper(ch as u32) as u16,
        );
        index = index.wrapping_add(1);
        it = it.add(1);
    }
    (ored as i32 & !0x7F) == 0
}

pub const SHARP_S: u16 = 0xDF;

pub unsafe fn to_upper_one_byte_u8(src: ConstVector<u8>, mut dest: *mut u8, sharp_s_count: *mut u32) -> bool {
    // Still pretty-fast path for the input with non-ASCII Latin-1 characters.

    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count = 0;
    let mut it = src.begin();
    while it != src.end() {
        'next: {
            let ch = as_one_byte(*it as u16);
            if ch as i32 == SHARP_S as i32 {
                *sharp_s_count = (*sharp_s_count).wrapping_add(1);
                break 'next;
            }
            if ch == 0xB5 || ch == 0xFF {
                // Since this upper-cased character does not fit in an 8-bit string, we
                // need to take the 16-bit path.
                return false;
            }
            let v = dest;
            dest = v.add(1);
            *v = to_latin1_upper(ch);
        }
        it = it.add(1);
    }
    true
}

pub unsafe fn to_upper_one_byte_u16(src: ConstVector<u16>, mut dest: *mut u8, sharp_s_count: *mut u32) -> bool {
    // Still pretty-fast path for the input with non-ASCII Latin-1 characters.

    // There are two special cases.
    //  1. U+00B5 and U+00FF are mapped to a character beyond U+00FF.
    //  2. Lower case sharp-S converts to "SS" (two characters)
    *sharp_s_count = 0;
    let mut it = src.begin();
    while it != src.end() {
        'next: {
            let ch = as_one_byte(*it);
            if ch as i32 == SHARP_S as i32 {
                *sharp_s_count = (*sharp_s_count).wrapping_add(1);
                break 'next;
            }
            if ch == 0xB5 || ch == 0xFF {
                // Since this upper-cased character does not fit in an 8-bit string, we
                // need to take the 16-bit path.
                return false;
            }
            let v = dest;
            dest = v.add(1);
            *v = to_latin1_upper(ch);
        }
        it = it.add(1);
    }
    true
}

pub unsafe fn to_upper_with_sharp_s_u8(src: ConstVector<u8>, result: DirectHandle<SeqOneByteString>) {
    let mut dest_index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = as_one_byte(*it as u16);
        if ch as i32 == SHARP_S as i32 {
            SeqOneByteString::seq_one_byte_string_set(result.arrow().arrow().arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
            SeqOneByteString::seq_one_byte_string_set(result.arrow().arrow().arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
        } else {
            SeqOneByteString::seq_one_byte_string_set(
                result.arrow().arrow().arrow(),
                dest_index,
                to_latin1_upper(ch) as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

pub unsafe fn to_upper_with_sharp_s_u16(src: ConstVector<u16>, result: DirectHandle<SeqOneByteString>) {
    let mut dest_index: u32 = 0;
    let mut it = src.begin();
    while it != src.end() {
        let ch = as_one_byte(*it);
        if ch as i32 == SHARP_S as i32 {
            SeqOneByteString::seq_one_byte_string_set(result.arrow().arrow().arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
            SeqOneByteString::seq_one_byte_string_set(result.arrow().arrow().arrow(), dest_index, b'S' as u16);
            dest_index = dest_index.wrapping_add(1);
        } else {
            SeqOneByteString::seq_one_byte_string_set(
                result.arrow().arrow().arrow(),
                dest_index,
                to_latin1_upper(ch) as u16,
            );
            dest_index = dest_index.wrapping_add(1);
        }
        it = it.add(1);
    }
}

#[inline]
pub unsafe fn find_first_upper_or_non_ascii(s: Tagged<String>, length: u32) -> u32 {
    for index in 0..length {
        let ch = String::get(s.arrow(), index);
        if is_ascii_upper::<u16>(ch) || (ch as i32 & !0x7F) != 0 {
            return index;
        }
    }
    length
}

pub unsafe fn get_u_char_buffer_from_flat(
    flat: *const FlatContent,
    dest: *mut UniquePtrU16ArrayU16,
    length: u32,
) -> *const u16 {
    if FlatContent::is_one_byte(flat) {
        if !(*dest).to_bool() {
            UniquePtrU16ArrayU16::reset_with_ptr(dest, new_array::<u16>(length as usize));
            copy_chars_u8_u16_2((*dest).get(), FlatContent::to_one_byte_vector(flat).begin(), length as usize);
        }
        (*dest).get()
    } else {
        FlatContent::to_uc16_vector(flat).begin()
    }
}

pub unsafe fn make_js_collator(
    isolate: *mut Isolate,
    constructor: DirectHandle<JSFunction>,
    locales: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSCollator> {
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::get_derived_map(
        isolate,
        constructor,
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
    )
    .to_direct_handle(&raw mut map)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_maybe_handle(JSCollator::make(isolate, map, locales, options, method_name))
}

pub unsafe fn make_js_number_format(
    isolate: *mut Isolate,
    constructor: DirectHandle<JSFunction>,
    locales: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSNumberFormat> {
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::get_derived_map(
        isolate,
        constructor,
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
    )
    .to_direct_handle(&raw mut map)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    JSNumberFormat::make(isolate, map, locales, options, method_name)
}

impl IcuBreakIteratorWithText {
    /// Adopts the given iterator with an empty string.
    pub unsafe fn construct(this: *mut Self, mut iterator: UniquePtrBreakIterator) {
        let _iterator = rt::guard(&raw mut iterator);
        (*this).text = UniquePtrUnicodeString::new();
        (*this).iterator = UniquePtrBreakIterator::new_move(&raw mut iterator);
    }
}

impl Protocol::Construct<UniquePtrBreakIterator> for IcuBreakIteratorWithText {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, iterator: UniquePtrBreakIterator) {
        IcuBreakIteratorWithText::construct(this, iterator)
    }
}

impl IcuBreakIteratorWithText {
    /// Clones the given iterator and the string.
    pub unsafe fn construct_with_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        mut iterator: UniquePtrBreakIterator,
        string: DirectHandle<String>,
    ) {
        let _iterator = rt::guard(&raw mut iterator);
        (*this).text = UniquePtrUnicodeString::new();
        (*this).iterator = UniquePtrBreakIterator::new_move(&raw mut iterator);
        Self::set_text(this, isolate, string);
    }

    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).text = UniquePtrUnicodeString::new_move(&raw mut (*p1).text);
        (*this).iterator = UniquePtrBreakIterator::new_move(&raw mut (*p1).iterator);
    }

    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        UniquePtrUnicodeString::assign_move::<(), ()>(&raw mut (*this).text, &raw mut (*p1).text);
        UniquePtrBreakIterator::assign_move::<(), ()>(&raw mut (*this).iterator, &raw mut (*p1).iterator);
        this
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrBreakIterator::destroy::<(), (), ()>(&raw mut (*this).iterator);
        UniquePtrUnicodeString::destroy::<(), (), ()>(&raw mut (*this).text);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for IcuBreakIteratorWithText {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IcuBreakIteratorWithText::destroy(this) }
}

impl IcuBreakIteratorWithText {
    pub unsafe fn set_text(this: *mut Self, isolate: *mut Isolate, mut string: DirectHandle<String>) {
        string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        {
            rt::temp!(t, UnicodeString);
            Intl::to_icu_unicode_string(t.p(), isolate, string, 0);
            UniquePtrUnicodeString::reset_unicode_string(&raw mut (*this).text, clone_const_2(t.live()));
        }
        if eq_unique_ptr::<UnicodeString, default_delete<UnicodeString>>(
            (*this).text,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            V8::fatal_process_out_of_memory(isolate, c"IcuBreakIteratorWithText::SetText".as_ptr(), NO_OOM_DETAILS.p());
        }
        let object = (*this).iterator.arrow();
        ((**(object as *const *const BreakIteratorVtable)).set_text)(object, (*this).text.deref());
    }
}

impl Intl {
    pub unsafe fn to_latin1_lower_table() -> *const u8 { &raw const (*TO_LOWER.p())[0] }

    /// Convert a Handle<String> to icu::UnicodeString
    pub unsafe fn to_icu_unicode_string(
        ret: *mut UnicodeString,
        isolate: *mut Isolate,
        string: DirectHandle<String>,
        offset: u32,
    ) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        rt::scoped!(UniquePtrU16ArrayU16, sap = UniquePtrU16ArrayU16::new());
        // Short one-byte strings can be expanded on the stack to avoid allocating a
        // temporary buffer.
        let short_string_size: u32 = 80;
        rt::local!(short_string_buffer, [u16; 80]);
        let mut flat = rt::room!(FlatContent);
        String::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
        // We read the length from the heap, so it may be untrusted (in the sandbox
        // attacker model) and we therefore need to use an unsigned int here when
        // comparing it against the kShortStringSize.
        let length = String::length(string.arrow().arrow().arrow());
        let uchar_buffer: *const u16 = if FlatContent::is_one_byte(&raw const flat) && length <= short_string_size {
            copy_chars_u8_u16(
                short_string_buffer as *mut u16,
                FlatContent::to_one_byte_vector(&raw const flat).begin(),
                length as usize,
            );
            short_string_buffer as *const u16
        } else {
            get_u_char_buffer_from_flat(&raw const flat, &raw mut sap, length)
        };
        // As the length is untrusted, we should also double-check the offset here.
        // Technically it's fine for the offset to go out-of-bounds since it will
        // only cause an OOB read (not write) outside the sandbox, but we still want
        // to avoid these issues. An alternative would be for this function to
        // allocate temporary buffers inside the sandbox, then there would be no need
        // for additional bounds checks here (since we're using 32-bit sizes/offsets).
        sbxcheck_le!(offset, length, c"offset <= length");
        construct_with_text(ret, uchar_buffer.offset(offset as isize), to_icu_length(length.wrapping_sub(offset)));
    }
}

pub unsafe fn to_icu_string_piece(isolate: *mut Isolate, string: DirectHandle<String>, offset: u32) -> StringPiece {
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
    if !FlatContent::is_one_byte(&raw const flat) {
        return StringPiece::new();
    }
    let length = String::length(string.arrow().arrow().arrow());
    let char_buffer = FlatContent::to_one_byte_vector(&raw const flat).begin() as *const i8;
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
    isolate: *mut Isolate,
    s: DirectHandle<String>,
    is_to_upper: bool,
    lang: *const i8,
) -> MaybeHandle<String> {
    let case_converter: Option<unsafe fn(*mut u16, i32, *const u16, i32, *const i8, *mut UErrorCode) -> i32> =
        if is_to_upper { Some(u_str_to_upper_78_plain) } else { Some(u_str_to_lower_78_plain) };
    let src_length = String::length(s.arrow().arrow().arrow());
    let mut dest_length = src_length;
    let mut status: UErrorCode = 0;
    let mut result = Handle::<SeqTwoByteString>::new();
    rt::scoped!(UniquePtrU16ArrayU16, sap = UniquePtrU16ArrayU16::new());
    if dest_length == 0 {
        return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
    }
    // This is not a real loop. It'll be executed only once (no overflow) or
    // twice (overflow).
    for _ in 0..2i32 {
        // Case conversion can increase the string length (e.g. sharp-S => SS) so
        // that we have to handle range_error exceptions here.
        if !FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            dest_length,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut flat = rt::room!(FlatContent);
        String::get_flat_content(&raw mut flat, s.arrow().arrow().arrow(), &raw const no_gc);
        let src = get_u_char_buffer_from_flat(&raw const flat, &raw mut sap, src_length);
        status = U_ZERO_ERROR;
        dest_length = from_icu_length(rt::known(case_converter)(
            SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc),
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
        return MaybeHandle::from_handle::<SeqTwoByteString>(result);
    }
    MaybeHandle::from_handle::<String>(SeqString::truncate(
        isolate,
        Handle::<SeqString>::from_handle::<SeqTwoByteString>(result),
        dest_length,
    ))
}

impl Intl {
    /// A stripped-down version of convert_to_lower that can only handle flat one-byte
    /// strings and does not allocate. Note that {src} could still be, e.g., a
    /// one-byte sliced string with a two-byte parent string.
    /// Called from TF builtins.
    pub unsafe fn convert_one_byte_to_lower(src: Tagged<String>, dst: Tagged<String>) -> Tagged<String> {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let length = String::length(src.arrow());
        let mut src_flat = rt::room!(FlatContent);
        String::get_flat_content(&raw mut src_flat, src.arrow(), &raw const no_gc);
        let dst_data = SeqOneByteString::get_chars(
            cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>(dst).arrow(),
            no_gc,
        );
        if FlatContent::is_one_byte(&raw const src_flat) {
            let src_data = FlatContent::to_one_byte_vector(&raw const src_flat).begin();
            let ascii_prefix_length = fast_ascii_convert::<{ ToLowercase::IS_TO_LOWER }, 64, 91>(
                dst_data as *mut i8,
                src_data as *const i8,
                length,
            );
            if ascii_prefix_length == length {
                return dst;
            }
            // If not ASCII, we keep the result up to index_to_first_unprocessed and
            // process the rest.
            for index in ascii_prefix_length..length {
                *dst_data.offset(index as isize) = to_latin1_lower(*src_data.offset(index as isize));
            }
        } else {
            let index_to_first_unprocessed = find_first_upper_or_non_ascii(src, length);
            if index_to_first_unprocessed == length {
                return src;
            }
            let src_data = FlatContent::to_uc16_vector(&raw const src_flat).begin();
            copy_chars_u16_u8(dst_data, src_data, index_to_first_unprocessed as usize);
            for index in index_to_first_unprocessed..length {
                // Truncating cast of two-byte src character to one-byte value. For valid
                // cases (where a one-byte sliced string points to a two-byte parent) this
                // will not lose any information, but we need to truncate anyway to
                // avoid undefined behavior if the parent string is corrupted.
                *dst_data.offset(index as isize) = to_latin1_lower(as_one_byte(*src_data.offset(index as isize)));
            }
        }
        dst
    }

    pub unsafe fn convert_to_lower(isolate: *mut Isolate, s: DirectHandle<String>) -> MaybeHandle<String> {
        if !String::is_one_byte_representation(s.arrow().arrow().arrow()) {
            // Use a slower implementation for strings with characters beyond U+00FF.
            return locale_convert_case(isolate, s, false, rt::EMPTY.as_ptr());
        }
        let length = String::length(s.arrow().arrow().arrow());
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
                return MaybeHandle::from_handle::<String>(indirect_handle_with_isolate::<String>(s, isolate));
            }
        }
        let result = DirectHandle::<SeqOneByteString>::from_handle(
            FactoryBase::<Factory>::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        MaybeHandle::from_handle::<String>(handle::<Tagged<String>, String>(
            Self::convert_one_byte_to_lower(
                s.deref(),
                <Tagged<String>>::from_tagged::<SeqOneByteString>(result.deref()),
            ),
            isolate,
        ))
    }

    pub unsafe fn convert_to_upper(isolate: *mut Isolate, s: DirectHandle<String>) -> MaybeDirectHandle<String> {
        let length = String::length(s.arrow().arrow().arrow());
        if String::is_one_byte_representation(s.arrow().arrow().arrow()) && length > 0 {
            let mut prefix: u32 = 0;
            {
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                let mut flat = rt::room!(FlatContent);
                String::get_flat_content(&raw mut flat, s.arrow().arrow().arrow(), &raw const no_gc);
                if FlatContent::is_one_byte(&raw const flat) {
                    prefix = fast_ascii_case_prefix_length::<{ ToUppercase::IS_TO_LOWER }, 96, 123>(
                        FlatContent::to_one_byte_vector(&raw const flat).begin() as *const i8,
                        length,
                    );
                    if prefix == length {
                        return MaybeDirectHandle::from_handle::<String>(indirect_handle_with_isolate::<String>(
                            s, isolate,
                        ));
                    }
                }
            }
            let mut result = FactoryBase::<Factory>::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked();
            let mut sharp_s_count: u32 = 0;
            let is_result_single_byte: bool = {
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                let mut flat = rt::room!(FlatContent);
                String::get_flat_content(&raw mut flat, s.arrow().arrow().arrow(), &raw const no_gc);
                let dest = SeqOneByteString::get_chars(result.arrow().arrow(), no_gc);
                if FlatContent::is_one_byte(&raw const flat) {
                    let src = FlatContent::to_one_byte_vector(&raw const flat);
                    rt::memcpy(
                        SeqOneByteString::get_chars(result.arrow().arrow(), no_gc) as *mut rt::c_void,
                        src.begin() as *const rt::c_void,
                        prefix as usize,
                    );
                    let ascii_prefix_length = fast_ascii_convert::<{ ToUppercase::IS_TO_LOWER }, 96, 123>(
                        (SeqOneByteString::get_chars(result.arrow().arrow(), no_gc) as *mut i8).offset(prefix as isize),
                        (src.begin() as *const i8).offset(prefix as isize),
                        length.wrapping_sub(prefix),
                    )
                    .wrapping_add(prefix);
                    if ascii_prefix_length == length {
                        return MaybeDirectHandle::from_handle::<SeqOneByteString>(result);
                    }
                    // If not ASCII, we keep the result up to index_to_first_unprocessed and
                    // process the rest.
                    to_upper_one_byte_u8(
                        src.sub_vector(ascii_prefix_length as usize, length as usize),
                        dest.offset(ascii_prefix_length as isize),
                        &raw mut sharp_s_count,
                    )
                } else {
                    let src = FlatContent::to_uc16_vector(&raw const flat);
                    if to_upper_fast_ascii(src, DirectHandle::<SeqOneByteString>::from_handle(result)) {
                        return MaybeDirectHandle::from_handle::<SeqOneByteString>(result);
                    }
                    to_upper_one_byte_u16(src, dest, &raw mut sharp_s_count)
                }
            };
            // Go to the full Unicode path if there are characters whose uppercase
            // is beyond the Latin-1 range (cannot be represented in OneByteString).
            if !is_result_single_byte {
                return MaybeDirectHandle::from_maybe_handle(locale_convert_case(isolate, s, true, rt::EMPTY.as_ptr()));
            }
            if sharp_s_count == 0 {
                return MaybeDirectHandle::from_handle::<SeqOneByteString>(result);
            }
            // We have sharp_s_count sharp-s characters, but the result is still
            // in the Latin-1 range.
            if !FactoryBase::<Factory>::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length.wrapping_add(sharp_s_count),
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to(&raw mut result)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let mut flat = rt::room!(FlatContent);
            String::get_flat_content(&raw mut flat, s.arrow().arrow().arrow(), &raw const no_gc);
            if FlatContent::is_one_byte(&raw const flat) {
                to_upper_with_sharp_s_u8(
                    FlatContent::to_one_byte_vector(&raw const flat),
                    DirectHandle::<SeqOneByteString>::from_handle(result),
                );
            } else {
                to_upper_with_sharp_s_u16(
                    FlatContent::to_uc16_vector(&raw const flat),
                    DirectHandle::<SeqOneByteString>::from_handle(result),
                );
            }
            return MaybeDirectHandle::from_handle::<SeqOneByteString>(result);
        }
        MaybeDirectHandle::from_maybe_handle(locale_convert_case(isolate, s, true, rt::EMPTY.as_ptr()))
    }

    /// Get the name of the numbering system from locale.
    /// ICU doesn't expose numbering system in any way, so we have to assume that
    /// for given locale NumberingSystem constructor produces the same digits as
    /// NumberFormat/Calendar would.
    pub unsafe fn get_numbering_system(ret: *mut basic_string<i8>, icu_locale: *const Locale) {
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrNumberingSystem,
            numbering_system = UniquePtrNumberingSystem::with_p(create_instance_4(icu_locale, &raw mut status))
        );
        if u_success(status) != 0 && is_algorithmic(numbering_system.arrow()) == 0 {
            <basic_string<i8>>::construct_with_s(ret, get_name_2(numbering_system.arrow()), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::construct_with_s(ret, c"latn".as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

pub unsafe fn create_icu_locale(ret: *mut Maybe<Locale>, bcp47_locale: *const basic_string<i8>) {
    // Convert BCP47 into ICU locale format.
    let mut status = U_ZERO_ERROR;
    rt::object!(Locale, icu_locale = for_language_tag(StringPiece::from_string(bcp47_locale), &raw mut status));
    if u_failure(status) != 0 || Locale::is_bogus(icu_locale) != 0 {
        nothing_locale(ret);
        return;
    }
    just_locale(ret, icu_locale);
}

impl Intl {
    /// Helper function to convert a UnicodeString to a Handle<String>
    pub unsafe fn to_string(isolate: *mut Isolate, string: *const UnicodeString) -> MaybeHandle<String> {
        Factory::new_string_from_two_byte(
            Isolate::factory(isolate),
            ConstVector::<u16>::with_data(
                UnicodeString::get_buffer(string),
                from_icu_length(UnicodeString::length(string)) as usize,
            ),
            AllocationType::Young,
        )
    }

    /// Helper function to convert a substring of UnicodeString to a Handle<String>
    pub unsafe fn to_string_with_begin(
        isolate: *mut Isolate,
        string: *const UnicodeString,
        begin: i32,
        end: i32,
    ) -> MaybeDirectHandle<String> {
        rt::temp!(t, UnicodeString);
        UnicodeString::temp_sub_string_between(t.p(), string, begin, end);
        MaybeDirectHandle::from_maybe_handle(Self::to_string(isolate, t.live()))
    }
}

pub unsafe fn inner_add_element(
    isolate: *mut Isolate,
    array: DirectHandle<JSArray>,
    index: u32,
    field_type_string: DirectHandle<String>,
    value: DirectHandle<String>,
) -> Handle<JSObject> {
    // let element = $array[$index] = {
    //   type: $field_type_string,
    //   value: $value
    // }
    // return element;
    let factory = Isolate::factory(isolate);
    let element = Factory::new_js_object(
        factory,
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle(element),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle(field_type_string),
        NONE,
    );
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_handle(element),
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(
            factory as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle(value),
        NONE,
    );
    // TODO(victorgomes): Temporarily forcing a fatal error here in case of
    // overflow, until Intl::add_element can handle exceptions.
    if JSObject::add_data_element(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_array(array),
        index,
        DirectHandle::<Object>::from_handle_js_object(element),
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
        isolate: *mut Isolate,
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
        isolate: *mut Isolate,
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
            DirectHandle::<JSObject>::from_handle(inner_add_element(isolate, array, index, field_type_string, value));
        JSObject::add_property(
            isolate,
            element,
            DirectHandle::<Name>::from_direct_handle(additional_property_name),
            DirectHandle::<Object>::from_direct_handle(additional_property_value),
            NONE,
        );
    }
}

/// Build the shortened locale; eg, convert xx_Yyyy_ZZ  to xx_ZZ.
///
/// If locale has a script tag then return true and the locale without the
/// script else return false and an empty string.
pub unsafe fn remove_locale_script_tag(
    icu_locale: *const basic_string<i8>,
    locale_less_script: *mut basic_string<i8>,
) -> bool {
    rt::object!(Locale, new_locale = create_canonical(<basic_string<i8>>::c_str(icu_locale)));
    let icu_script = get_script(new_locale);
    if icu_script.is_null() || rt::strlen(icu_script) == 0 {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct(t.p());
            <basic_string<i8>>::assign_move(locale_less_script, t.live());
        }
        return false;
    }
    let icu_language = get_language(new_locale);
    let icu_country = get_country(new_locale);
    rt::object!(
        Locale,
        short_locale =
            construct_with_language(icu_language, icu_country, std::ptr::null::<i8>(), std::ptr::null::<i8>())
    );
    <basic_string<i8>>::assign_str_2(locale_less_script, get_name(short_locale));
    true
}

pub unsafe fn validate_resource(locale: *mut Locale, path: *const i8, key: *const i8) -> bool {
    let mut result = false;
    let mut status = U_ZERO_ERROR;
    let bundle = ures_open_78(path, get_name(locale), &raw mut status);
    if !bundle.is_null() && status == U_ZERO_ERROR {
        if key.is_null() {
            result = true;
        } else {
            let key_bundle = ures_get_by_key_78(bundle, key, std::ptr::null_mut::<UResourceBundle>(), &raw mut status);
            result = !key_bundle.is_null() && status == U_ZERO_ERROR;
            ures_close_78(key_bundle);
        }
    }
    ures_close_78(bundle);
    if !result {
        if *get_country(locale).add(0) != 0 && *get_script(locale).add(0) != 0 {
            // Fallback to try without country.
            rt::object!(
                basic_string<i8>,
                without_country =
                    <basic_string<i8>>::construct_with_s(get_language(locale), rt::zeroed!(allocator<i8>))
            );
            <basic_string<i8>>::assign_str_str_2(
                without_country,
                <basic_string<i8>>::append_i8(
                    <basic_string<i8>>::append_i8(without_country, c"-".as_ptr()),
                    get_script(locale),
                ),
            );
            return {
                rt::temp!(t, Locale);
                construct_with_language(
                    t.p(),
                    <basic_string<i8>>::c_str(without_country),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                validate_resource(t.live(), path, key)
            };
        } else if *get_country(locale).add(0) != 0 || *get_script(locale).add(0) != 0 {
            // Fallback to try with only language.
            rt::object!(
                basic_string<i8>,
                language = <basic_string<i8>>::construct_with_s(get_language(locale), rt::zeroed!(allocator<i8>))
            );
            return {
                rt::temp!(t, Locale);
                construct_with_language(
                    t.p(),
                    <basic_string<i8>>::c_str(language),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                validate_resource(t.live(), path, key)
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
    pub unsafe fn build_locale_set(
        ret: *mut SetStringString,
        icu_available_locales: *const VectorStringAllocator,
        path: *const i8,
        validate_key: *const i8,
    ) {
        SetStringString::construct(ret);
        let _locales = rt::guard(ret);
        for locale in rt::each(
            VectorStringAllocator::begin_const(icu_available_locales).__i,
            VectorStringAllocator::end_const(icu_available_locales).__i,
        ) {
            if !path.is_null() || !validate_key.is_null() {
                if {
                    rt::temp!(t, Locale);
                    construct_with_language(
                        t.p(),
                        <basic_string<i8>>::c_str(locale),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                    !validate_resource(t.live(), path, validate_key)
                } {
                    // FIXME(chromium:1215606) Find a better fix for nb->no fallback
                    if !eq_str(locale, c"nb".as_ptr()) {
                        continue;
                    }
                    // Try no for nb
                    if {
                        rt::temp!(t, Locale);
                        construct_with_language(
                            t.p(),
                            c"no".as_ptr(),
                            std::ptr::null::<i8>(),
                            std::ptr::null::<i8>(),
                            std::ptr::null::<i8>(),
                        );
                        !validate_resource(t.live(), path, validate_key)
                    } {
                        continue;
                    }
                }
            }
            SetStringString::insert::<TreeNodeI8CharTraitsString, basic_string<i8>, (), UniquePtrStringTreeNode>(
                ret, locale,
            );
            rt::object!(basic_string<i8>, shortened_locale = <basic_string<i8>>::construct());
            if remove_locale_script_tag(locale, shortened_locale) {
                replace(
                    <basic_string<i8>>::begin(shortened_locale),
                    <basic_string<i8>>::end(shortened_locale),
                    &(b'_' as i8),
                    &(b'-' as i8),
                );
                SetStringString::insert::<TreeNodeI8CharTraitsString, basic_string<i8>, (), UniquePtrStringTreeNode>(
                    ret,
                    shortened_locale,
                );
            }
        }
        core::mem::forget(_locales);
    }

    pub unsafe fn to_language_tag(ret: *mut Maybe<basic_string<i8>>, locale: *const Locale) {
        let mut status = U_ZERO_ERROR;
        let mut res = rt::room!(basic_string<i8>);
        Locale::to_language_tag(&raw mut res, locale, &raw mut status);
        let _res = rt::guard(&raw mut res);
        if u_failure(status) != 0 {
            nothing_string(ret);
            return;
        }
        just_2::<basic_string<i8>>(ret, &raw const res);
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
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        constructor: DirectHandle<JSFunction>,
        has_initialized_slot: bool,
    ) -> MaybeDirectHandle<Object> {
        let mut obj_ordinary_has_instance = DirectHandle::<Object>::new();
        assign_return_on_exception!(
            &raw mut obj_ordinary_has_instance,
            Object::ordinary_has_instance(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function(constructor),
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver)
            )
        );
        let ordinary_has_instance = Object::boolean_value::<Isolate>(obj_ordinary_has_instance.deref_object(), isolate);
        // 2. If receiver does not have an [[Initialized...]] internal slot
        //    and ? OrdinaryHasInstance(constructor, receiver) is true, then
        if !has_initialized_slot && ordinary_has_instance {
            // 2. a. Let new_receiver be ? Get(receiver, %Intl%.[[FallbackSymbol]]).
            let mut new_receiver = DirectHandle::<Object>::new();
            assign_return_on_exception!(
                &raw mut new_receiver,
                JSReceiver::get_property(
                    isolate,
                    receiver,
                    DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::intl_fallback_symbol::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ))
                )
            );
            return MaybeDirectHandle::from_direct_handle(new_receiver);
        }
        MaybeDirectHandle::<Object>::from_direct_handle_js_receiver(receiver)
    }
}

pub unsafe fn is_two_letter_language(locale: basic_string_view<i8, CharTraitsI8>) -> bool {
    // Two letters, both in range 'a'-'z'...
    locale.length() == 2 && is_ascii_lower::<i8>(*locale.index(0)) && is_ascii_lower::<i8>(*locale.index(1))
}

pub unsafe fn is_deprecated_or_legacy_language(locale: basic_string_view<i8, CharTraitsI8>) -> bool {
    //  Check if locale is one of the deprecated language tags:
    //  Check if locale is one of the legacy language tags:
    eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"in".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"iw".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"ji".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"jw".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"mo".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"sh".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"tl".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) || eq(
        locale,
        basic_string_view::<i8, CharTraitsI8> { __data: c"no".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    )
}

pub unsafe fn is_structurally_valid_language_tag(tag: basic_string_view<i8, CharTraitsI8>) -> bool {
    JSLocale::starts_with_unicode_language_id(tag)
}

pub unsafe fn canonicalize_language_tag(
    ret: *mut Maybe<basic_string<i8>>,
    isolate: *mut Isolate,
    locale_in: DirectHandle<Object>,
) {
    let mut locale_str = DirectHandle::<String>::new();
    // This does part of the validity checking spec'ed in canonicalize_locale_list:
    // 7c ii. If Type(kValue) is not String or Object, throw a type_error
    // exception.
    // 7c iii. Let tag be ? ToString(kValue).
    // 7c iv. If is_structurally_valid_language_tag(tag) is false, throw a
    // range_error exception.

    if is_string(locale_in.deref_object()) {
        locale_str = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(locale_in);
    } else if is_js_receiver(locale_in.deref_object()) {
        if !Object::to_string_object_direct_handle(isolate, locale_in).to(&raw mut locale_str) {
            Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
    } else {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::LanguageID).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
        return;
    }
    rt::object!(basic_string<i8>, locale = String::to_std_string(locale_str.arrow().arrow().arrow()));
    Intl::validate_and_canonicalize_unicode_locale_id(ret, isolate, <basic_string<i8>>::to_string_view(locale));
}

impl Intl {
    /// Validate and canonicalize the locale.
    /// https://tc39.es/ecma402/#sec-isstructurallyvalidlanguagetag
    /// https://tc39.es/ecma402/#sec-canonicalizeunicodelocaleid
    pub unsafe fn validate_and_canonicalize_unicode_locale_id(
        ret: *mut Maybe<basic_string<i8>>,
        isolate: *mut Isolate,
        locale_in: basic_string_view<i8, CharTraitsI8>,
    ) {
        if !is_structurally_valid_language_tag(locale_in) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::InvalidLanguageTag,
                        Factory::new_string_from_utf8(Isolate::factory(isolate), locale_in, AllocationType::Young)
                            .to_handle_checked(),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        rt::object!(
            basic_string<i8>,
            locale = <basic_string<i8>>::construct_with_t(locale_in, rt::zeroed!(allocator<i8>))
        );
        // Optimize for the most common case: a 2-letter language code in the
        // canonical form/lowercase that is not one of the deprecated codes
        // (in, iw, ji, jw). Don't check for ~70 of 3-letter deprecated language
        // codes. Instead, let them be handled by ICU in the slow path. However,
        // fast-track 'fil' (3-letter canonical code).
        if (is_two_letter_language(<basic_string<i8>>::to_string_view(locale))
            && !is_deprecated_or_legacy_language(<basic_string<i8>>::to_string_view(locale)))
            || eq_str(locale, c"fil".as_ptr())
        {
            just_2::<basic_string<i8>>(ret, locale);
            return;
        }
        // Because per BCP 47 2.1.1 language tags are case-insensitive, lowercase
        // the input before any more check.
        transform_i8_2(
            <basic_string<i8>>::begin(locale),
            <basic_string<i8>>::end(locale),
            <basic_string<i8>>::begin(locale),
            Some(to_ascii_lower),
        );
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
        rt::object!(Locale, icu_locale = for_language_tag(StringPiece::from_string(locale), &raw mut error));
        if u_failure(error) != 0 || Locale::is_bogus(icu_locale) != 0 {
            throw_new_error!(isolate, locale, ret);
        }
        // Use LocaleBuilder to validate locale.
        {
            rt::temp!(t, LocaleBuilder);
            rt::temp!(t_2, Locale);
            build(
                t_2.p(),
                set_locale(
                    {
                        construct_2(t.p());
                        t.live()
                    },
                    icu_locale,
                ),
                &raw mut error,
            );
            assign_move(icu_locale, t_2.live());
        }
        canonicalize(icu_locale, &raw mut error);
        if u_failure(error) != 0 || Locale::is_bogus(icu_locale) != 0 {
            throw_new_error!(isolate, locale, ret);
        }
        rt::object!(Maybe<basic_string<i8>>, maybe_to_language_tag = Self::to_language_tag(icu_locale));
        if Maybe::<basic_string<i8>>::is_nothing_2(maybe_to_language_tag) {
            throw_new_error!(isolate, locale, ret);
        }
        Maybe::<basic_string<i8>>::construct_move(ret, maybe_to_language_tag);
    }

    /// https://tc39.es/ecma402/#sec-canonicalizelocalelist
    /// {only_return_one_result} is an optimization for callers that only
    /// care about the first result.
    pub unsafe fn canonicalize_locale_list(
        ret: *mut Maybe<VectorStringAllocator>,
        isolate: *mut Isolate,
        locales: DirectHandle<Object>,
        only_return_one_result: bool,
    ) {
        // 1. If locales is undefined, then
        if is_undefined_object(locales.deref_object()) {
            // 1a. Return a new empty List.
            just_move_vector::<basic_string<i8>>(ret, &mut rt::scoped(VectorStringAllocator::new()).0);
            return;
        }
        // 2. Let seen be a new empty List.
        rt::scoped!(VectorStringAllocator, seen = VectorStringAllocator::new());
        // 3. If Type(locales) is String or locales has an [[InitializedLocale]]
        // internal slot,  then
        if is_js_locale(locales.deref_object()) {
            // Since this value came from JSLocale, which is already went though the
            // CanonializeLanguageTag process once, therefore there are no need to
            // call CanonializeLanguageTag again.
            {
                rt::temp!(t, basic_string<i8>);
                JSLocale::to_string(
                    t.p(),
                    cast::<DirectHandle<Object>, DirectHandle<JSLocale>, JSLocale, Object>(locales),
                );
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut seen, t.live());
            }
            just_2::<VectorStringAllocator>(ret, &raw const seen);
            return;
        }
        if is_string(locales.deref_object()) {
            // 3a. Let O be CreateArrayFromList(« locales »).
            // Instead of creating a one-element array and then iterating over it,
            // we inline the body of the iteration:
            rt::object!(basic_string<i8>, canonicalized_tag = <basic_string<i8>>::construct());
            if {
                rt::temp!(t, Maybe<basic_string<i8>>);
                canonicalize_language_tag(t.p(), isolate, locales);
                !Maybe::<basic_string<i8>>::to_ptr(t.live(), canonicalized_tag)
            } {
                nothing_vector::<basic_string<i8>>(ret);
                return;
            }
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut seen, canonicalized_tag);
            just_2::<VectorStringAllocator>(ret, &raw const seen);
            return;
        }
        // 4. Else,
        // 4a. Let O be ? ToObject(locales).
        let mut o = DirectHandle::<JSReceiver>::new();
        if !Object::to_object_object_direct_handle(isolate, locales, std::ptr::null::<i8>()).to(&raw mut o) {
            *ret = Maybe::<VectorStringAllocator>::from_null_maybe_type(NULL_MAYBE);
            return;
        }
        // 5. Let len be ? ToLength(? Get(O, "length")).
        let mut length_obj = DirectHandle::<Object>::new();
        if !Object::get_length_from_array_like(isolate, o).to(&raw mut length_obj) {
            *ret = Maybe::<VectorStringAllocator>::from_null_maybe_type(NULL_MAYBE);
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
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(o),
                    k as usize,
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            let maybe_found = JSReceiver::has_property(it);
            if maybe_found.is_empty() {
                nothing_vector::<basic_string<i8>>(ret);
                return;
            }
            // 7c. If kPresent is true, then
            if !Maybe::<bool>::from_just(&raw const maybe_found) {
                continue;
            }
            // 7c i. Let kValue be ? Get(O, Pk).
            let mut k_value = DirectHandle::<Object>::new();
            if !Object::get_property(it, false).to_direct_handle(&raw mut k_value) {
                *ret = Maybe::<VectorStringAllocator>::from_null_maybe_type(NULL_MAYBE);
                return;
            }
            // 7c ii. If Type(kValue) is not String or Object, throw a type_error
            // exception.
            // 7c iii. If Type(kValue) is Object and kValue has an [[InitializedLocale]]
            // internal slot, then
            rt::object!(basic_string<i8>, canonicalized_tag = <basic_string<i8>>::construct());
            if is_js_locale(k_value.deref_object()) {
                // 7c iii. 1. Let tag be kValue.[[Locale]].
                {
                    rt::temp!(t, basic_string<i8>);
                    JSLocale::to_string(
                        t.p(),
                        cast::<DirectHandle<Object>, DirectHandle<JSLocale>, JSLocale, Object>(k_value),
                    );
                    <basic_string<i8>>::assign_move(canonicalized_tag, t.live());
                }
                // 7c iv. Else,
            } else {
                // 7c iv 1. Let tag be ? ToString(kValue).
                // 7c v. If is_structurally_valid_language_tag(tag) is false, throw a
                // range_error exception.
                // 7c vi. Let canonicalizedTag be canonicalize_language_tag(tag).
                if {
                    rt::temp!(t, Maybe<basic_string<i8>>);
                    canonicalize_language_tag(t.p(), isolate, k_value);
                    !Maybe::<basic_string<i8>>::to_ptr(t.live(), canonicalized_tag)
                } {
                    nothing_vector::<basic_string<i8>>(ret);
                    return;
                }
            }
            // 7c vi. If canonicalizedTag is not an element of seen, append
            // canonicalizedTag as the last element of seen.
            if eq_wrap_iter::<basic_string<i8>>(
                find_ptr___wrap_iter_4::<*mut basic_string<i8>, basic_string<i8>>(
                    VectorStringAllocator::begin(&raw mut seen),
                    VectorStringAllocator::end(&raw mut seen),
                    canonicalized_tag,
                ),
                VectorStringAllocator::end(&raw mut seen),
            ) {
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut seen, canonicalized_tag);
            }
            // 7d. Increase k by 1. (See loop header.)
            // Optimization: some callers only need one result.
            if only_return_one_result {
                just_2::<VectorStringAllocator>(ret, &raw const seen);
                return;
            }
        }
        // 8. Return seen.
        just_2::<VectorStringAllocator>(ret, &raw const seen);
    }

    /// https://tc39.es/ecma402/#sup-string.prototype.tolocalelowercase
    /// https://tc39.es/ecma402/#sup-string.prototype.tolocaleuppercase
    pub unsafe fn locale_requires_special_case_mapping(locale: basic_string_view<i8, CharTraitsI8>) -> bool {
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
        isolate: *mut Isolate,
        mut s: DirectHandle<String>,
        to_upper: bool,
        locales: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(VectorStringAllocator, requested_locales = VectorStringAllocator::new());
        if {
            rt::temp!(t, Maybe<VectorStringAllocator>);
            Self::canonicalize_locale_list(t.p(), isolate, locales, true);
            !Maybe::<VectorStringAllocator>::to_string(t.live(), &raw mut requested_locales)
        } {
            return MaybeDirectHandle::new();
        }
        let mut requested_locale =
            <basic_string<i8>>::to_string_view(if VectorStringAllocator::empty(&raw const requested_locales) {
                Isolate::default_locale(isolate)
            } else {
                VectorStringAllocator::index(&raw mut requested_locales, 0)
            });
        let dash = requested_locale.find_i8(b'-' as i8, 0);
        if dash != usize::MAX {
            requested_locale = requested_locale.substr_i8(0, dash);
        }
        // Primary language tag can be up to 8 characters long in theory.
        // https://tools.ietf.org/html/bcp47#section-2.2.1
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
            rt::temp!(t, basic_string<i8>);
            MaybeDirectHandle::<String>::from_maybe_handle(locale_convert_case(
                isolate,
                s,
                to_upper,
                <basic_string<i8>>::c_str({
                    <basic_string<i8>>::construct_with_t(t.p(), requested_locale, rt::zeroed!(allocator<i8>));
                    t.live()
                }),
            ))
        } else {
            if to_upper {
                return Self::convert_to_upper(isolate, s);
            }
            MaybeDirectHandle::<String>::from_maybe_handle(Self::convert_to_lower(isolate, s))
        }
    }

    pub unsafe fn compare_strings_options_for<IsolateT: Copy>(
        isolate: *mut IsolateT,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> CompareStringsOptions
    where
        IsolateT: DefaultLocale + KFastLocales,
        String: IsEqualTo<i8, IsolateT, { EqualityType::WholeString as i32 }>,
    {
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
            let default_locale = <IsolateT as DefaultLocale>::default_locale(isolate);
            let default_view = <basic_string<i8>>::to_string_view(default_locale);
            for fast_locale in rt::each_in(<IsolateT as KFastLocales>::value().p()) {
                if eq(*fast_locale, default_view) {
                    return CompareStringsOptions::TryFastPath;
                }
            }
            return CompareStringsOptions::None;
        }
        if !is_string(locales.deref_object()) {
            return CompareStringsOptions::None;
        }
        let locales_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(locales);
        for fast_locale in rt::each_in(<IsolateT as KFastLocales>::value().p()) {
            if <String as IsEqualTo<i8, IsolateT, { EqualityType::WholeString as i32 }>>::is_equal_to(
                locales_string.arrow().arrow().arrow(),
                vector_of_2::<
                    basic_string_view<i8, CharTraitsI8>,
                    ConstVector<i8>,
                    *const i8,
                    basic_string_view<i8, CharTraitsI8>,
                >(*fast_locale),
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
pub static FAST_LOCALES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 22]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"en-US".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"en".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"fr".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"es".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"de".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"pt".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"it".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"ca".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"de-AT".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"fi".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"id-ID".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"ms".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"nl".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"pl".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"ro".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"sl".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"sv".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"sw".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"vi".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"en-DE".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"en-GB".as_ptr(), __size: 5, _of: std::marker::PhantomData },
]);

pub trait KFastLocales: Sized {
    unsafe fn value() -> &'static rt::Const<[basic_string_view<i8, CharTraitsI8>; 22]>;
}

impl KFastLocales for Isolate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[basic_string_view<i8, CharTraitsI8>; 22]> { &FAST_LOCALES }
}

impl KFastLocales for LocalIsolate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<[basic_string_view<i8, CharTraitsI8>; 22]> { &FAST_LOCALES }
}

impl Intl {
    pub unsafe fn string_locale_compare(
        isolate: *mut Isolate,
        string1: DirectHandle<String>,
        string2: DirectHandle<String>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> optional<i32> {
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (is_string(locales.deref_object()) || is_undefined_object(locales.deref_object()))
            && is_undefined_object(options.deref_object());
        // We may be able to take the fast path, depending on the `locales` and
        // `options` arguments.
        let compare_strings_options = Self::compare_strings_options_for::<Isolate>(isolate, locales, options);
        if can_cache {
            // Both locales and options are undefined, check the cache.
            rt::scoped!(
                shared_ptr<Collator>,
                cached_icu_collator = static_pointer_cast_u_memory::<Collator>(
                    &mut rt::scoped(Isolate::get_cached_icu_object(
                        isolate,
                        ICUObjectCacheType::DefaultCollator,
                        locales
                    ))
                    .0
                )
            );
            // We may use the cached icu::Collator for a fast path.
            if !eq_x::<Collator>(cached_icu_collator, std::ptr::null_mut::<rt::c_void>()) {
                return optional::from_v(Self::compare_strings(
                    isolate,
                    cached_icu_collator.deref(),
                    string1,
                    string2,
                    compare_strings_options,
                ));
            }
        }
        let constructor = DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::intl_collator_function(
                Context::native_context(Isolate::context(isolate).arrow()).arrow() as *const Context,
            )),
            isolate,
        );
        let mut collator = DirectHandle::<JSCollator>::new();
        let maybe_collator = make_js_collator(isolate, constructor, locales, options, method_name);
        if !maybe_collator.to_handle(&raw mut collator) {
            return optional::<i32>::new_2();
        }
        rt::scoped!(
            ManagedPtr<Collator>,
            icu_collator = Managed::<Collator>::ptr::<{ ICU_COLLATOR_TAG }>(
                JSCollator::icu_collator(collator.arrow().arrow().arrow()).arrow()
            )
        );
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                ICUObjectCacheType::DefaultCollator,
                locales,
                <shared_ptr<UMemory>>::from_shared_ptr_move_2::<Collator>(
                    &mut rt::scoped(ManagedPtr::<Collator>::as_shared_ptr(&raw mut icu_collator)).0,
                ),
            );
        }
        optional::from_v(Self::compare_strings(
            isolate,
            ManagedPtr::<Collator>::deref(&raw mut icu_collator),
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
    pub unsafe fn fast_compare_failed(this: *const Self, processed_until_out: *mut u32) -> optional<i32> {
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
        optional::<i32>::new_2()
    }
}

#[inline]
pub unsafe fn can_fast_compare_u8(c: u8) -> bool {
    (c as i32) < COLLATION_WEIGHTS_LENGTH && *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(c as isize) != 0
}

#[inline]
pub unsafe fn can_fast_compare_u16(c: u16) -> bool {
    (c as i32) < COLLATION_WEIGHTS_LENGTH && *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(c as isize) != 0
}

pub unsafe fn fast_compare_flat_string_u8_u8(
    lhs: *const u8,
    rhs: *const u8,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u8(l) || !can_fast_compare_u8(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(l as isize) as u32,
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(r as isize) as u32,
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
            let l3_result = to_u_collation_result(
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(l as isize) as u32,
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(r as isize) as u32,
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

pub unsafe fn fast_compare_flat_string_u8_u16(
    lhs: *const u8,
    rhs: *const u16,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u8(l) || !can_fast_compare_u16(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(l as isize) as u32,
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(r as isize) as u32,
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
            let l3_result = to_u_collation_result(
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(l as isize) as u32,
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(r as isize) as u32,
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

pub unsafe fn fast_compare_flat_string_u16_u8(
    lhs: *const u16,
    rhs: *const u8,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u16(l) || !can_fast_compare_u8(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(l as isize) as u32,
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(r as isize) as u32,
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
            let l3_result = to_u_collation_result(
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(l as isize) as u32,
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(r as isize) as u32,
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

pub unsafe fn fast_compare_flat_string_u16_u16(
    lhs: *const u16,
    rhs: *const u16,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    for i in 0..length {
        let l = *lhs.offset(i as isize);
        let r = *rhs.offset(i as isize);
        if !can_fast_compare_u16(l) || !can_fast_compare_u16(r) {
            (*d).processed_until = i;
            return false;
        }
        let l1_result = to_u_collation_result(
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(l as isize) as u32,
            *(COLLATION_WEIGHTS_L1.p() as *const u8).offset(r as isize) as u32,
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
            let l3_result = to_u_collation_result(
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(l as isize) as u32,
                *(COLLATION_WEIGHTS_L3.p() as *const u8).offset(r as isize) as u32,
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

pub unsafe fn fast_compare_string_flat_content(
    lhs: *const FlatContent,
    rhs: *const FlatContent,
    length: u32,
    d: *mut FastCompareStringsData,
) -> bool {
    if FlatContent::is_one_byte(lhs) {
        let l = FlatContent::to_one_byte_vector(lhs);
        if FlatContent::is_one_byte(rhs) {
            let r = FlatContent::to_one_byte_vector(rhs);
            fast_compare_flat_string_u8_u8(l.data(), r.data(), length, d)
        } else {
            let r = FlatContent::to_uc16_vector(rhs);
            fast_compare_flat_string_u8_u16(l.data(), r.data(), length, d)
        }
    } else {
        let l = FlatContent::to_uc16_vector(lhs);
        if FlatContent::is_one_byte(rhs) {
            let r = FlatContent::to_one_byte_vector(rhs);
            fast_compare_flat_string_u16_u8(l.data(), r.data(), length, d)
        } else {
            let r = FlatContent::to_uc16_vector(rhs);
            fast_compare_flat_string_u16_u16(l.data(), r.data(), length, d)
        }
    }
}

pub unsafe fn char_is_ascii_or_out_of_bounds(string: *const FlatContent, string_length: u32, index: u32) -> bool {
    index >= string_length || (FlatContent::get(string, index) as i32 & !0x7f) == 0
}

pub unsafe fn char_can_fast_compare_or_out_of_bounds(
    string: *const FlatContent,
    string_length: u32,
    index: u32,
) -> bool {
    index >= string_length || can_fast_compare_u16(FlatContent::get(string, index))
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
    isolate: *mut Isolate,
    icu_collator: *const Collator,
    string1: DirectHandle<String>,
    string2: DirectHandle<String>,
    processed_until_out: *mut u32,
) -> optional<i32> {
    // TODO(jgruber): We could avoid the flattening (done by the caller) as well
    // by implementing comparison through string iteration. This has visible
    // performance benefits (e.g. 7% on CDJS) but complicates the code. Consider
    // doing this in the future.
    *processed_until_out = 0;
    let length1 = String::length(string1.arrow().arrow().arrow());
    let length2 = String::length(string2.arrow().arrow().arrow());
    let common_length = length1.min(length2);
    let mut d = FastCompareStringsData::new();
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut flat1 = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat1, string1.arrow().arrow().arrow(), &raw const no_gc);
    let mut flat2 = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat2, string2.arrow().arrow().arrow(), &raw const no_gc);
    if !fast_compare_string_flat_content(&raw const flat1, &raw const flat2, common_length, &raw mut d) {
        return FastCompareStringsData::fast_compare_failed(&raw const d, processed_until_out);
    }
    // The result is only valid if the last processed character is not followed
    // by a unicode combining character (we are overly strict and restrict to
    // ASCII).
    if !char_is_ascii_or_out_of_bounds(&raw const flat1, length1, d.processed_until.wrapping_add(1))
        || !char_is_ascii_or_out_of_bounds(&raw const flat2, length2, d.processed_until.wrapping_add(1))
    {
        return FastCompareStringsData::fast_compare_failed(&raw const d, processed_until_out);
    }
    if d.l1_result != UCOL_EQUAL {
        return optional::from_v_ref(d.l1_result);
    }
    // Strings are L1-equal up to their common length, length differences win.
    let length_result = to_u_collation_result(length1, length2);
    if length_result != UCOL_EQUAL {
        // Strings of different lengths may still compare as equal if the longer
        // string has a fully ignored suffix, e.g. "a" vs. "a\u{1}".
        if !char_can_fast_compare_or_out_of_bounds(&raw const flat1, length1, common_length)
            || !char_can_fast_compare_or_out_of_bounds(&raw const flat2, length2, common_length)
        {
            return FastCompareStringsData::fast_compare_failed(&raw const d, processed_until_out);
        }
        return optional::from_v(length_result);
    }
    // L1-equal and same length, the L3 result wins.
    optional::from_v_ref(d.l3_result)
}

impl Intl {
    pub unsafe fn ascii_collation_weights_l1() -> *const u8 { &raw const (*COLLATION_WEIGHTS_L1.p())[0] }

    pub unsafe fn ascii_collation_weights_l3() -> *const u8 { &raw const (*COLLATION_WEIGHTS_L3.p())[0] }
}

// static
const _: () = assert!(Intl::ASCII_COLLATION_WEIGHTS_LENGTH == COLLATION_WEIGHTS_LENGTH);

impl Intl {
    /// https://tc39.es/ecma402/#sec-collator-comparestrings
    pub unsafe fn compare_strings(
        isolate: *mut Isolate,
        icu_collator: *const Collator,
        mut string1: DirectHandle<String>,
        mut string2: DirectHandle<String>,
        compare_strings_options: CompareStringsOptions,
    ) -> i32 {
        // Early return for identical strings.
        if string1.is_identical_to_direct_handle::<String>(string2) {
            return UCOL_EQUAL;
        }
        // We cannot return early for 0-length strings because of Unicode
        // ignorable characters. See also crbug.com/1347690.

        string1 = String::flatten_isolate_string_direct_handle(isolate, string1, AllocationType::Young);
        string2 = String::flatten_isolate_string_direct_handle(isolate, string2, AllocationType::Young);
        let mut processed_until: u32 = 0;
        if matches!(compare_strings_options, CompareStringsOptions::TryFastPath) {
            rt::local!(
                maybe_result = optional::<i32>::construct_from_optional_move(&mut try_fast_compare_strings(
                    isolate,
                    icu_collator,
                    string1,
                    string2,
                    &raw mut processed_until
                ))
            );
            if (*maybe_result).base.base.base.base.base.has_value() {
                return *optional::<i32>::value_mut(maybe_result);
            }
        }
        let mut result: UCollationResult = 0;
        let mut status = U_ZERO_ERROR;
        let string_piece1 = to_icu_string_piece(isolate, string1, processed_until);
        if string_piece1.empty() == 0 {
            let string_piece2 = to_icu_string_piece(isolate, string2, processed_until);
            if string_piece2.empty() == 0 {
                result = ((**(icu_collator as *const *const CollatorVtable)).compare_utf8)(
                    icu_collator,
                    &raw const string_piece1,
                    &raw const string_piece2,
                    &raw mut status,
                );
                return result;
            }
        }
        rt::object!(UnicodeString, string_val1 = Self::to_icu_unicode_string(isolate, string1, processed_until));
        rt::object!(UnicodeString, string_val2 = Self::to_icu_unicode_string(isolate, string2, processed_until));
        result = ((**(icu_collator as *const *const CollatorVtable)).compare_2)(
            icu_collator,
            string_val1,
            string_val2,
            &raw mut status,
        );
        result
    }

    /// https://tc39.es/ecma402/#sup-properties-of-the-number-prototype-object
    pub unsafe fn number_to_locale_string(
        isolate: *mut Isolate,
        num: Handle<Object>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<String> {
        let mut numeric_obj = Handle::<Object>::new();
        if !Object::to_numeric_handle(isolate, num).to(&raw mut numeric_obj) {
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
                cached_number_format = static_pointer_cast(
                    &mut rt::scoped(Isolate::get_cached_icu_object(
                        isolate,
                        ICUObjectCacheType::DefaultNumberFormat,
                        locales
                    ))
                    .0
                )
            );
            // We may use the cached formatter for a fast path. Do not copy it. ICU
            // builds an optimized formatter inside it after a few calls, and the
            // copy constructor drops that optimized formatter.
            if !eq_x::<LocalizedNumberFormatter>(cached_number_format, std::ptr::null_mut::<rt::c_void>()) {
                return JSNumberFormat::format_numeric(isolate, cached_number_format.get(), numeric_obj);
            }
        }
        let constructor = DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::intl_number_format_function(
                    Context::native_context(Isolate::context(isolate).arrow()).arrow() as *const Context,
                ),
            ),
            isolate,
        );
        let mut number_format = DirectHandle::<JSNumberFormat>::new();
        // 2. Let numberFormat be ? Construct(%NumberFormat%, « locales, options »).
        let stack_check = StackLimitCheck::new(isolate);
        // New<JSNumberFormat>() requires a lot of stack space.
        let stack_space_required_for_new_js_number_format: i32 = 16 * KB;
        if StackLimitCheck::js_has_overflowed(
            &raw const stack_check,
            stack_space_required_for_new_js_number_format as usize,
        ) {
            Isolate::stack_overflow(isolate);
            return MaybeDirectHandle::new();
        }
        assign_return_on_exception_4!(
            &raw mut number_format,
            make_js_number_format(isolate, constructor, locales, options, method_name)
        );
        rt::scoped!(
            ManagedPtr<LocalizedNumberFormatter>,
            lfmt = Managed::<LocalizedNumberFormatter>::ptr::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(
                JSNumberFormat::icu_number_formatter(number_format.arrow().arrow().arrow()).arrow()
            )
        );
        if can_cache {
            Isolate::set_icu_object_in_cache(
                isolate,
                ICUObjectCacheType::DefaultNumberFormat,
                locales,
                <shared_ptr<UMemory>>::from_shared_ptr_move_localized_number_formatter(
                    &mut rt::scoped(ManagedPtr::<LocalizedNumberFormatter>::as_shared_ptr(&raw mut lfmt)).0,
                ),
            );
        }
        // Return FormatNumber(numberFormat, x).

        JSNumberFormat::format_numeric(isolate, ManagedPtr::<LocalizedNumberFormatter>::raw(&raw mut lfmt), numeric_obj)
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
        isolate: *mut Isolate,
        options: DirectHandle<JSReceiver>,
        mnfd_default: i32,
        mxfd_default: i32,
        notation_is_compact: bool,
        service: *const i8,
    ) -> Maybe<NumberFormatDigitOptions> {
        let factory = Isolate::factory(isolate);
        let mut digit_options = rt::room!(NumberFormatDigitOptions);
        // 1. Let mnid be ? GetNumberOption(options, "minimumIntegerDigits,", 1, 21,
        // 1).
        let mut mnid: i32 = 1;
        if !Maybe::<i32>::to(
            &get_number_option(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::minimum_integer_digits_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                ),
                1,
                21,
                1,
            ),
            &raw mut mnid,
        ) {
            return nothing_7::<NumberFormatDigitOptions>();
        }
        // 2. Let mnfd be ? Get(options, "minimumFractionDigits").
        let mut mnfd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::minimum_fraction_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
        )
        .to_direct_handle(&raw mut mnfd_obj)
        {
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
        // 3. Let mxfd be ? Get(options, "maximumFractionDigits").
        let mut mxfd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::maximum_fraction_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
        )
        .to_direct_handle(&raw mut mxfd_obj)
        {
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
        // 4.  Let mnsd be ? Get(options, "minimumSignificantDigits").
        let mut mnsd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::minimum_significant_digits_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        )
        .to_direct_handle(&raw mut mnsd_obj)
        {
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
        // 5. Let mxsd be ? Get(options, "maximumSignificantDigits").
        let mut mxsd_obj = DirectHandle::<Object>::new();
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::maximum_significant_digits_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        )
        .to_direct_handle(&raw mut mxsd_obj)
        {
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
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
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::rounding_increment_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            1,
            5000,
            1,
        );
        if !Maybe::<i32>::to(&raw const maybe_rounding_increment, &raw mut digit_options.rounding_increment) {
            return nothing_7::<NumberFormatDigitOptions>();
        }
        // 8. If roundingIncrement is not in « 1, 2, 5, 10, 20, 25, 50, 100, 200, 250,
        // 500, 1000, 2000, 2500, 5000 », throw a range_error exception.
        if !is_valid_rounding_increment(digit_options.rounding_increment) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_internalized_string(
                        Isolate::factory(isolate),
                        MessageTemplate::PropertyValueOutOfRange,
                        FactoryBase::<Factory>::rounding_increment_string::<Isolate>(
                            factory as *mut FactoryBase<Factory>,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
        // 9. Let roundingMode be ? GetOption(options, "roundingMode", string, «
        // "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
        // "halfTrunc", "halfEven" », "halfExpand").
        let maybe_rounding_mode = get_string_option_string_view_rounding_mode(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_mode_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<9>(&to_array(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ceil".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"floor".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"expand".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"trunc".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"halfCeil".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"halfFloor".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"halfExpand".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"halfTrunc".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"halfEven".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<IntlRoundingMode, *const IntlRoundingMode>::from_array_arr::<9>(&array::<IntlRoundingMode, 9> {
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
            }),
            optional::<IntlRoundingMode>::from_v(IntlRoundingMode::HalfExpand),
        );
        maybe_return!(maybe_rounding_mode, nothing_7::<NumberFormatDigitOptions>());
        digit_options.rounding_mode = Maybe::<IntlRoundingMode>::from_just(&raw const maybe_rounding_mode);
        // 10. Let roundingPriority be ? GetOption(options, "roundingPriority",
        // "string", « "auto", "morePrecision", "lessPrecision" », "auto").

        let maybe_rounding_priority = get_string_option_string_view_rounding_priority(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::rounding_priority_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"auto".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"morePrecision".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"lessPrecision".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<RoundingPriority, *const RoundingPriority>::from_array_arr::<3>(&array::<RoundingPriority, 3> {
                __elems: [RoundingPriority::Auto, RoundingPriority::MorePrecision, RoundingPriority::LessPrecision],
            }),
            optional::<RoundingPriority>::from_v(RoundingPriority::Auto),
        );
        maybe_return!(maybe_rounding_priority, nothing_7::<NumberFormatDigitOptions>());
        digit_options.rounding_priority = Maybe::<RoundingPriority>::from_just(&raw const maybe_rounding_priority);
        // 11. Let trailingZeroDisplay be ? GetOption(options, "trailingZeroDisplay",
        // string, « "auto", "stripIfInteger" », "auto").
        let maybe_trailing_zero_display = get_string_option_string_view_trailing_zero_display(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::trailing_zero_display_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"auto".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"stripIfInteger".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<TrailingZeroDisplay, *const TrailingZeroDisplay>::from_array_arr::<2>(&array::<
                TrailingZeroDisplay,
                2,
            > {
                __elems: [TrailingZeroDisplay::Auto, TrailingZeroDisplay::StripIfInteger],
            }),
            optional::<TrailingZeroDisplay>::from_v(TrailingZeroDisplay::Auto),
        );
        maybe_return!(maybe_trailing_zero_display, nothing_7::<NumberFormatDigitOptions>());
        digit_options.trailing_zero_display =
            Maybe::<TrailingZeroDisplay>::from_just(&raw const maybe_trailing_zero_display);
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
                if !Maybe::<i32>::to(
                    &default_number_option(
                        isolate,
                        mnsd_obj,
                        1,
                        21,
                        1,
                        DirectHandle::<String>::from_handle_internalized_string(
                            FactoryBase::<Factory>::minimum_significant_digits_string::<Isolate>(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        ),
                    ),
                    &raw mut mnsd,
                ) {
                    return nothing_7::<NumberFormatDigitOptions>();
                }
                digit_options.minimum_significant_digits = mnsd;
                // ii. Set intlObj.[[MaximumSignificantDigits]] to ?
                // default_number_option(mxsd, intlObj.[[MinimumSignificantDigits]], 21,
                // 21).
                let mut mxsd: i32 = 0;
                if !Maybe::<i32>::to(
                    &default_number_option(
                        isolate,
                        mxsd_obj,
                        mnsd,
                        21,
                        21,
                        DirectHandle::<String>::from_handle_internalized_string(
                            FactoryBase::<Factory>::maximum_significant_digits_string::<Isolate>(
                                factory as *mut FactoryBase<Factory>,
                            ),
                        ),
                    ),
                    &raw mut mxsd,
                ) {
                    return nothing_7::<NumberFormatDigitOptions>();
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
        let mxfd_str = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::maximum_fraction_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        );
        // 25. If needFd is true, then
        if need_fd {
            // a. If hasFd is true, then
            if has_fd {
                let mnfd_str = DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::minimum_fraction_digits_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                );
                // i. Let mnfd be ? DefaultNumberOption(mnfd, 0, 100, undefined).
                let mut mnfd: i32 = 0;
                if !Maybe::<i32>::to(&default_number_option(isolate, mnfd_obj, 0, 100, -1, mnfd_str), &raw mut mnfd) {
                    return nothing_7::<NumberFormatDigitOptions>();
                }
                // ii. Let mxfd be ? DefaultNumberOption(mxfd, 0, 100, undefined).
                let mut mxfd: i32 = 0;
                if !Maybe::<i32>::to(&default_number_option(isolate, mxfd_obj, 0, 100, -1, mxfd_str), &raw mut mxfd) {
                    return nothing_7::<NumberFormatDigitOptions>();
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
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_range_error_with_args::<String>(
                                Isolate::factory(isolate),
                                MessageTemplate::PropertyValueOutOfRange,
                                mxfd_str,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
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
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::BadRoundingType)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
            }
            // b. If intlObj.[[MaximumFractionDigits]] is not equal to
            // intlObj.[[MinimumFractionDigits]], throw a range_error exception.
            if digit_options.maximum_fraction_digits != digit_options.minimum_fraction_digits {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args::<String>(
                            Isolate::factory(isolate),
                            MessageTemplate::PropertyValueOutOfRange,
                            mxfd_str,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
            }
        }
        just_3::<NumberFormatDigitOptions>(&raw const digit_options)
    }
}

/// https://tc39.es/ecma402/#sec-bestavailablelocale
pub unsafe fn best_available_locale(
    ret: *mut basic_string<i8>,
    available_locales: *const SetStringString,
    candidate: *mut basic_string<i8>,
) {
    // 1. Let candidate be locale (passed by value).
    // 2. Repeat,
    loop {
        // 2.a. If availableLocales contains an element equal to candidate, return
        //      candidate.
        if ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
            SetStringString::find_const::<TreeNodeI8CharTraitsString, (), ()>(available_locales, candidate),
            SetStringString::end_const(available_locales),
        ) {
            <basic_string<i8>>::construct_move(ret, candidate);
            return;
        }
        // 2.b. Let pos be the character index of the last occurrence of "-"
        //      (U+002D) within candidate. If that character does not occur, return
        //      undefined.
        let mut pos = <basic_string<i8>>::rfind_2(candidate, b'-' as i8, usize::MAX);
        if pos == usize::MAX {
            <basic_string<i8>>::construct(ret);
            return;
        }
        // 2.c. If pos ≥ 2 and the character "-" occurs at index pos-2 of candidate,
        //      decrease pos by 2.
        if pos >= 2 && *<basic_string<i8>>::index_mut(candidate, pos - 2) as u8 == b'-' {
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
    pub extension: basic_string_view<i8, CharTraitsI8>,
}

impl ParsedLocale {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).no_extensions_locale);
        (*this).extension = basic_string_view::<i8, CharTraitsI8>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).no_extensions_locale); }
}

impl rt::Destroy for ParsedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParsedLocale) { ParsedLocale::destroy(this) }
}

/// Returns a struct containing a bcp47 tag without unicode extensions
/// and the removed unicode extensions.
///
/// For example, given 'en-US-u-co-emoji' returns 'en-US' and
/// 'u-co-emoji'.
pub unsafe fn parse_bcp47_locale(ret: *mut ParsedLocale, locale: basic_string_view<i8, CharTraitsI8>) {
    let length = locale.length();
    ParsedLocale::construct(ret);
    let _parsed_locale = rt::guard(ret);
    // Privateuse or grandfathered locales have no extension sequences.
    if length > 1 && *locale.index(1) as u8 == b'-' {
        // Check to make sure that this really is a grandfathered or
        // privateuse extension. ICU can sometimes mess up the
        // canonicalization.
        <basic_string<i8>>::assign_2(&raw mut (*ret).no_extensions_locale, locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let unicode_extension_start = locale.find_str_2(c"-u-".as_ptr(), 0);
    // No unicode extensions found.
    if unicode_extension_start == usize::MAX {
        <basic_string<i8>>::assign_2(&raw mut (*ret).no_extensions_locale, locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let private_extension_start = locale.find_str_2(c"-x-".as_ptr(), 0);
    // Unicode extensions found within privateuse subtags don't count.
    if private_extension_start != usize::MAX && private_extension_start < unicode_extension_start {
        <basic_string<i8>>::assign_2(&raw mut (*ret).no_extensions_locale, locale);
        core::mem::forget(_parsed_locale);
        return;
    }
    let mut unicode_extension_end = length;
    // Find the end of the extension production as per the bcp47 grammar
    // by looking for '-' followed by 2 chars and then another '-'.
    let mut i = unicode_extension_start + 1;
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
    <basic_string<i8>>::reserve(&raw mut (*ret).no_extensions_locale, beginning.length().wrapping_add(end.length()));
    <basic_string<i8>>::assign(&raw mut (*ret).no_extensions_locale, beginning);
    <basic_string<i8>>::append_string_view(&raw mut (*ret).no_extensions_locale, end);
    (*ret).extension =
        locale.substr_i8(unicode_extension_start, unicode_extension_end.wrapping_sub(unicode_extension_start));
    core::mem::forget(_parsed_locale);
}

/// https://tc39.es/ecma402/#sec-lookupsupportedlocales
pub unsafe fn lookup_supported_locales(
    ret: *mut VectorStringAllocator,
    available_locales: *const SetStringString,
    requested_locales: *const VectorStringAllocator,
) {
    // 1. Let subset be a new empty List.
    *ret = VectorStringAllocator::new();
    let _subset = rt::guard(ret);
    // 2. For each element locale of requestedLocales in List order, do
    for locale in rt::each(
        VectorStringAllocator::begin_const(requested_locales).__i,
        VectorStringAllocator::end_const(requested_locales).__i,
    ) {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        rt::local!(no_extension_locale, basic_string<i8>);
        {
            rt::temp!(t, ParsedLocale);
            parse_bcp47_locale(t.p(), <basic_string<i8>>::to_string_view(locale));
            <basic_string<i8>>::construct_move(no_extension_locale, &raw mut (*t.live()).no_extensions_locale);
        }
        let _no_extension_locale = rt::guard(no_extension_locale);
        // 2. b. Let availableLocale be
        //       best_available_locale(availableLocales, noExtensionsLocale).
        rt::local!(available_locale, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), no_extension_locale);
            best_available_locale(available_locale, available_locales, t.live());
        }
        let _available_locale = rt::guard(available_locale);
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !<basic_string<i8>>::empty(available_locale) {
            VectorStringAllocator::push_back_string_basic_string_2(ret, locale);
        }
    }
    // 3. Return subset.
    core::mem::forget(_subset);
}

pub unsafe fn build_locale_matcher(
    ret: *mut LocaleMatcher,
    isolate: *mut Isolate,
    available_locales: *const SetStringString,
    status: *mut UErrorCode,
) {
    rt::object!(
        Locale,
        default_locale = for_language_tag(StringPiece::from_string(Isolate::default_locale(isolate)), status)
    );
    rt::scoped!(LocaleMatcherBuilder, builder = LocaleMatcherBuilder::new());
    if u_failure(*status) != 0 {
        build_const(ret, &raw const builder, status);
        return;
    }
    set_default_locale(&raw mut builder, default_locale);
    let mut it = SetStringString::begin_const(available_locales);
    while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
        it,
        SetStringString::end_const(available_locales),
    ) {
        {
            *status = U_ZERO_ERROR;
            rt::object!(
                Locale,
                l = for_language_tag(
                    {
                        rt::local!(
                            StringPiece,
                            v = construct_from_str(<basic_string<i8>>::c_str(
                                TreeConstIteratorStringBasicString::arrow(&raw const it)
                            ))
                        );
                        *v
                    },
                    status
                )
            );
            // skip invalid locale such as no-NO-NY
            if u_success(*status) != 0 {
                add_supported_locale(&raw mut builder, l);
            }
        }
        TreeConstIteratorStringBasicString::inc(&raw mut it);
    }
    build_const(ret, &raw const builder, status);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Iterator {
    pub base: LocaleIterator,
    pub locales: *const VectorLocale,
    pub iter: __wrap_iter<*const Locale>,
}

impl Iterator {
    #[inline]
    pub unsafe fn new(locales: *const VectorLocale) -> Self {
        let mut this = Self { base: LocaleIterator::new(), locales, iter: VectorLocale::cbegin(locales) };
        this.base.vptr = &raw const ITERATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { destroy_11(this as *mut LocaleIterator); }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> i8 {
        !eq_wrap_iter_wrap_iter::<Locale>((*this).iter, VectorLocale::cend((*this).locales)) as i8
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *const Locale {
        __wrap_iter::<*const Locale>::post_inc(&raw mut (*this).iter, 0).deref()
    }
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
    unsafe fn destroy(this: *mut Iterator) { Iterator::destroy(this) }
}

unsafe extern "C" fn iterator_vtable_destroy(p0: *mut Iterator) { Iterator::destroy(p0) }
unsafe extern "C" fn iterator_vtable_delete(p0: *mut Iterator) {
    Iterator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn iterator_vtable_has_next(p0: *const Iterator) -> i8 { Iterator::has_next(p0) }
unsafe extern "C" fn iterator_vtable_next(p0: *mut Iterator) -> *const Locale { Iterator::next(p0) }
pub static ITERATOR_VTABLE: rt::Const<(rt::VTable<IteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    ret: *mut basic_string<i8>,
    isolate: *mut Isolate,
    available_locales: *const SetStringString,
    requested_locales: *const VectorStringAllocator,
) {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(VectorLocale, locales = VectorLocale::new());
    for locale_str in rt::each(
        VectorStringAllocator::begin_const(requested_locales).__i,
        VectorStringAllocator::end_const(requested_locales).__i,
    ) {
        rt::object!(Locale, locale = for_language_tag(StringPiece::from_string(locale_str), &raw mut status));
        if u_success(status) != 0 {
            VectorLocale::push_back_locale(&raw mut locales, locale);
        }
        status = U_ZERO_ERROR;
    }
    rt::scoped!(Iterator, iter = Iterator::new(&raw const locales));
    {
        rt::temp!(t, LocaleMatcher);
        rt::temp!(t_2, LocaleMatcherResult);
        rt::temp!(t_3, Locale);
        make_resolved_locale(
            t_3.p(),
            {
                get_best_match_result_locale_iterator(
                    t_2.p(),
                    {
                        build_locale_matcher(t.p(), isolate, available_locales, &raw mut status);
                        t.live()
                    },
                    &raw mut iter.base,
                    &raw mut status,
                );
                t_2.live()
            },
            &raw mut status,
        );
        Locale::to_language_tag(ret, t_3.live(), &raw mut status);
    }
    let _bestfit = rt::guard(ret);
    core::mem::forget(_bestfit);
}

/// ECMA 402 9.2.8 best_fit_supported_locales(availableLocales, requestedLocales)
/// https://tc39.es/ecma402/#sec-bestfitsupportedlocales
pub unsafe fn best_fit_supported_locales(
    ret: *mut VectorStringAllocator,
    isolate: *mut Isolate,
    available_locales: *const SetStringString,
    requested_locales: *const VectorStringAllocator,
) {
    let mut status = U_ZERO_ERROR;
    rt::object!(LocaleMatcher, matcher = build_locale_matcher(isolate, available_locales, &raw mut status));
    *ret = VectorStringAllocator::new();
    let _result = rt::guard(ret);
    if u_success(status) != 0 {
        let mut it = VectorStringAllocator::cbegin(requested_locales);
        while !eq_wrap_iter_wrap_iter::<basic_string<i8>>(it, VectorStringAllocator::cend(requested_locales)) {
            'next: {
                status = U_ZERO_ERROR;
                rt::object!(
                    Locale,
                    desired = for_language_tag(
                        {
                            rt::local!(StringPiece, v = construct_from_str(<basic_string<i8>>::c_str(it.arrow())));
                            *v
                        },
                        &raw mut status
                    )
                );
                rt::object!(LocaleMatcherResult, matched = get_best_match_result(matcher, desired, &raw mut status));
                if u_failure(status) != 0 {
                    break 'next;
                }
                if LocaleMatcherResult::get_supported_index(matched) < 0 {
                    break 'next;
                }
                // The best_fit_supported_locales abstract operation returns the *SUBSET* of
                // the provided BCP 47 language priority list requestedLocales for which
                // availableLocales has a matching locale when using the Best Fit Matcher
                // algorithm. Locales appear in the same order in the returned list as in
                // requestedLocales. The steps taken are implementation dependent.
                let mut bestfit = rt::room!(basic_string<i8>);
                Locale::to_language_tag(&raw mut bestfit, desired, &raw mut status);
                let _bestfit = rt::guard(&raw mut bestfit);
                if u_failure(status) != 0 {
                    break 'next;
                }
                VectorStringAllocator::push_back_string_basic_string_2(ret, &raw const bestfit);
            }
            __wrap_iter::<*const basic_string<i8>>::post_inc(&raw mut it, 0);
        }
    }
    core::mem::forget(_result);
}

/// https://tc39.es/ecma262/#sec-createarrayfromlist
pub unsafe fn create_array_from_list(
    isolate: *mut Isolate,
    elements: *mut VectorStringAllocator,
    attr: PropertyAttributes,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    // Let array be ! ArrayCreate(0).
    let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        factory,
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let length = VectorStringAllocator::size(elements) as u32;
    // 3. Let n be 0.
    // 4. For each element e of elements, do
    for i in 0..length {
        // a. Let status be CreateDataProperty(array, ! ToString(n), e).
        let part = VectorStringAllocator::index(elements, i as usize) as *const basic_string<i8>;
        let value = DirectHandle::<String>::from_handle(
            Factory::new_string_from_utf8(factory, <basic_string<i8>>::to_string_view(part), AllocationType::Young)
                .to_handle_checked(),
        );
        maybe_return!(
            JSObject::add_data_element(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                i,
                DirectHandle::<Object>::from_direct_handle(value),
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
    isolate: *mut Isolate,
    method_name: *const i8,
    available_locales: *const SetStringString,
    requested_locales: *const VectorStringAllocator,
    options: DirectHandle<Object>,
) -> MaybeDirectHandle<JSObject> {
    rt::scoped!(VectorStringAllocator, supported_locales = VectorStringAllocator::new());
    // 1. Set options to ? CoerceOptionsToObject(options).
    let mut options_obj = DirectHandle::<JSReceiver>::new();
    if !coerce_options_to_object(isolate, options, method_name).to(&raw mut options_obj) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. Let matcher be ? GetOption(options, "localeMatcher", "string",
    //       « "lookup", "best fit" », "best fit").
    let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options_obj, method_name);
    maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<JSObject>::new());
    let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
    // 3. If matcher is "best fit", then
    //    a. Let supportedLocales be BestFitSupportedLocales(availableLocales,
    //       requestedLocales).
    if matches!(matcher, MatcherOption::BestFit) && (*V8_FLAGS.p()).harmony_intl_best_fit_matcher.to_bool() {
        {
            rt::temp!(t, VectorStringAllocator);
            best_fit_supported_locales(t.p(), isolate, available_locales, requested_locales);
            VectorStringAllocator::assign_move_move(&raw mut supported_locales, t.live());
        }
    } else {
        // 4. Else,
        //    a. Let supportedLocales be LookupSupportedLocales(availableLocales,
        //       requestedLocales).
        {
            rt::temp!(t, VectorStringAllocator);
            lookup_supported_locales(t.p(), available_locales, requested_locales);
            VectorStringAllocator::assign_move_move(&raw mut supported_locales, t.live());
        }
    }
    // 5. Return CreateArrayFromList(supportedLocales).
    {
        rt::temp!(t, VectorStringAllocator);
        VectorStringAllocator::construct_copy_string(t.p(), &raw const supported_locales);
        MaybeDirectHandle::<JSObject>::from_maybe_direct_handle::<JSArray>(create_array_from_list(
            isolate,
            t.live(),
            NONE,
        ))
    }
}

impl Intl {
    /// ecma-402 https://tc39.es/ecma262/#sec-intl.getcanonicallocales
    pub unsafe fn get_canonical_locales(
        isolate: *mut Isolate,
        locales: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        // 1. Let ll be ? CanonicalizeLocaleList(locales).
        rt::object!(Maybe<VectorStringAllocator>, maybe_ll = Self::canonicalize_locale_list(isolate, locales, false));
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_ll) {
            return MaybeDirectHandle::<JSArray>::new();
        }
        // 2. Return CreateArrayFromList(ll).
        {
            rt::temp!(t, VectorStringAllocator);
            Maybe::<VectorStringAllocator>::from_just_2(t.p(), maybe_ll);
            create_array_from_list(isolate, t.live(), NONE)
        }
    }
}

pub unsafe fn available_collations(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrStringEnumeration,
        enumeration = UniquePtrStringEnumeration::with_p(get_keyword_values(c"collation".as_ptr(), &raw mut status))
    );
    if u_failure(status) != 0 {
        throw_new_error!(isolate);
    }
    {
        rt::temp!(t, function_24);
        rt::temp!(t_2, function_3<*const i8>);
        function_24::construct::<AvailableCollationsClosure>(t.p(), AvailableCollationsClosure { _empty: 0 });
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct(t_2.p(), Some(Intl::remove_collation));
                t_2.live()
            },
            true,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableCollationsClosure {
    pub _empty: u8,
}

impl AvailableCollationsClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        <basic_string<i8>>::construct_with_s(
            ret,
            uloc_to_unicode_locale_type_78(c"co".as_ptr(), value),
            rt::zeroed!(allocator<i8>),
        );
    }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, value: U);
}

impl Call<basic_string<i8>, *const i8> for AvailableCollationsClosure {
    #[inline(always)]
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        AvailableCollationsClosure::call(ret, this, value)
    }
}

pub unsafe fn vector_to_js_array(
    isolate: *mut Isolate,
    array: *const VectorStringAllocator,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        VectorStringAllocator::size(array) as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut index: u32 = 0;
    for item in rt::each(VectorStringAllocator::begin_const(array).__i, VectorStringAllocator::end_const(array).__i) {
        let str_ =
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked_string_view(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::to_string_view(item),
                AllocationType::Young,
            ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            index,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        index = index.wrapping_add(1);
    }
    MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
        factory,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(fixed_array),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceAvailableCurrencies {
    pub list: VectorStringAllocator,
}

impl ResourceAvailableCurrencies {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).list = VectorStringAllocator::new();
        let mut status = U_ZERO_ERROR;
        let uenum = ucurr_open_iso_currencies_78(UCURR_COMMON | UCURR_NON_DEPRECATED, &raw mut status);
        let mut next: *const i8 = std::ptr::null::<i8>();
        while u_success(status) != 0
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
            Self::add_if_available(this, next);
        }
        // Work around the issue that we do support the following currency codes
        // in DisplayNames but the ICU API is not reporting it.
        Self::add_if_available(this, c"SVC".as_ptr());
        Self::add_if_available(this, c"XDR".as_ptr());
        Self::add_if_available(this, c"XSU".as_ptr());
        Self::add_if_available(this, c"ZWL".as_ptr());
        sort_string(
            VectorStringAllocator::begin(&raw mut (*this).list),
            VectorStringAllocator::end(&raw mut (*this).list),
        );
        uenum_close_78(uenum);
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const VectorStringAllocator { &raw const (*this).list }

    #[inline]
    pub unsafe fn add_if_available(this: *mut Self, currency: *const i8) {
        rt::object!(UnicodeString, code = construct_with_src(currency, -1, UnicodeString::INVARIANT));
        let mut status = U_ZERO_ERROR;
        let mut len: i32 = 0;
        let result = ucurr_get_name_78(
            get_terminated_buffer(code),
            c"en".as_ptr(),
            UCURR_LONG_NAME,
            std::ptr::null_mut::<i8>(),
            &raw mut len,
            &raw mut status,
        );
        if u_success(status) != 0 && u_strcmp_78(result, get_terminated_buffer(code)) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), currency, rt::zeroed!(allocator<i8>));
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*this).list, t.live());
            }
        }
    }
}

impl Construct for ResourceAvailableCurrencies {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ResourceAvailableCurrencies::construct(this) }
}

pub unsafe fn get_available_currencies() -> *const VectorStringAllocator {
    ResourceAvailableCurrencies::get(LazyInstanceImplResourceAvailableCurrencies::pointer::<24>(
        AVAILABLE_CURRENCIES.p(),
    ))
}

pub static AVAILABLE_CURRENCIES: rt::Global<LazyInstanceImplResourceAvailableCurrencies> = rt::Global::zeroed();

pub unsafe fn available_currencies(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    vector_to_js_array(isolate, get_available_currencies())
}

pub unsafe fn available_numbering_systems(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrStringEnumeration,
        enumeration = UniquePtrStringEnumeration::with_p(get_available_names(&raw mut status))
    );
    if u_failure(status) != 0 {
        throw_new_error!(isolate);
    }
    // Need to filter out isAlgorithmic
    {
        rt::temp!(t, function_24);
        rt::temp!(t_2, function_3<*const i8>);
        function_24::construct::<AvailableNumberingSystemsClosure_2>(
            t.p(),
            AvailableNumberingSystemsClosure_2 { _empty: 0 },
        );
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct_2::<AvailableNumberingSystemsClosure>(
                    t_2.p(),
                    AvailableNumberingSystemsClosure { _empty: 0 },
                );
                t_2.live()
            },
            true,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableNumberingSystemsClosure_2 {
    pub _empty: u8,
}

impl AvailableNumberingSystemsClosure_2 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        <basic_string<i8>>::construct_with_s(
            ret,
            uloc_to_unicode_locale_type_78(c"nu".as_ptr(), value),
            rt::zeroed!(allocator<i8>),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AvailableNumberingSystemsClosure {
    pub _empty: u8,
}

impl AvailableNumberingSystemsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const i8) -> bool {
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrNumberingSystem,
            numbering_system = UniquePtrNumberingSystem::with_p(create_instance_by_name(value, &raw mut status))
        );
        // Skip algorithmic one since chrome filter out the resource.
        u_failure(status) != 0 || is_algorithmic(numbering_system.arrow()) != 0
    }
}

impl Call<basic_string<i8>, *const i8> for AvailableNumberingSystemsClosure_2 {
    #[inline(always)]
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        AvailableNumberingSystemsClosure_2::call(ret, this, value)
    }
}

impl minimize_command::Call<*const i8, bool, 0, (), 0> for AvailableNumberingSystemsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *const i8) -> bool { AvailableNumberingSystemsClosure::call(this, value) }
}

pub unsafe fn available_time_zones(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrStringEnumeration,
        enumeration = UniquePtrStringEnumeration::with_p(create_time_zone_id_enumeration(
            UCAL_ZONE_TYPE_CANONICAL_LOCATION,
            std::ptr::null::<i8>(),
            std::ptr::null::<i32>(),
            &raw mut status
        ))
    );
    if u_failure(status) != 0 {
        throw_new_error!(isolate);
    }
    Intl::to_js_array(
        isolate,
        &mut rt::scoped(function_24::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        enumeration.get(),
        &mut rt::scoped(<function_3<*const i8>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        true,
    )
}

pub unsafe fn available_units(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    rt::object!(SetStringString, sanctioned = Intl::sanctioned_simple_units());
    let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        SetStringString::size(sanctioned) as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut index: u32 = 0;
    let mut begin = SetStringString::begin(sanctioned);
    let end = SetStringString::end(sanctioned);
    while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin, end) {
        let item = TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin);
        let str_ =
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked_string_view(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::to_string_view(item),
                AllocationType::Young,
            ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            index,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        index = index.wrapping_add(1);
        TreeConstIteratorStringBasicString::inc(&raw mut begin);
    }
    MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
        factory,
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(fixed_array),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ))
}

impl Intl {
    /// ecma-402 https://tc39.es/ecma262/#sec-intl.supportedvaluesof
    pub unsafe fn supported_values_of(
        isolate: *mut Isolate,
        key_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSArray> {
        let factory = Isolate::factory(isolate);
        // 1. 1. Let key be ? ToString(key).
        let mut key_str = DirectHandle::<String>::new();
        if !Object::to_string_object_direct_handle(isolate, key_obj).to(&raw mut key_str) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 2. If key is "calendar", then
        if String::equals(
            FactoryBase::<Factory>::calendar_string(factory as *mut FactoryBase<Factory>).arrow().arrow()
                as *const String,
            key_str.deref(),
        ) {
            // a. Let list be ! AvailableCalendars( ).
            return Self::available_calendars(isolate);
        }
        // 3. Else if key is "collation", then
        if String::equals(
            FactoryBase::<Factory>::collation_string(factory as *mut FactoryBase<Factory>).arrow().arrow()
                as *const String,
            key_str.deref(),
        ) {
            // a. Let list be ! AvailableCollations( ).
            return available_collations(isolate);
        }
        // 4. Else if key is "currency", then
        if String::equals(
            FactoryBase::<Factory>::currency_string::<Isolate>(factory as *mut FactoryBase<Factory>).arrow().arrow()
                as *const String,
            key_str.deref(),
        ) {
            // a. Let list be ! AvailableCurrencies( ).
            return available_currencies(isolate);
        }
        // 5. Else if key is "numberingSystem", then
        if String::equals(
            FactoryBase::<Factory>::numbering_system_string(factory as *mut FactoryBase<Factory>).arrow().arrow()
                as *const String,
            key_str.deref(),
        ) {
            // a. Let list be ! AvailableNumberingSystems( ).
            return available_numbering_systems(isolate);
        }
        // 6. Else if key is "timeZone", then
        if String::equals(
            FactoryBase::<Factory>::time_zone_string::<Isolate>(factory as *mut FactoryBase<Factory>).arrow().arrow()
                as *const String,
            key_str.deref(),
        ) {
            // a. Let list be ! AvailableTimeZones( ).
            return available_time_zones(isolate);
        }
        // 7. Else if key is "unit", then
        if String::equals(
            FactoryBase::<Factory>::unit_string(factory as *mut FactoryBase<Factory>).arrow().arrow() as *const String,
            key_str.deref(),
        ) {
            // a. Let list be ! AvailableUnits( ).
            return available_units(isolate);
        }
        // 8. Else,
        // a. Throw a RangeError exception.
        // 9. Return ! CreateArrayFromList( list ).

        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle::<DirectHandle<String>, String>(
                    Isolate::factory(isolate),
                    MessageTemplate::Invalid,
                    Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"key\0"), AllocationType::Young),
                    key_str,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    /// ECMA 402 Intl.*.supportedLocalesOf
    pub unsafe fn supported_locales_of(
        isolate: *mut Isolate,
        method_name: *const i8,
        available_locales: *const SetStringString,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSObject> {
        // Let availableLocales be %Collator%.[[AvailableLocales]].

        // Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            requested_locales = Self::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(requested_locales) {
            return MaybeDirectHandle::<JSObject>::new();
        }
        // Return ? SupportedLocales(availableLocales, requestedLocales, options).
        {
            rt::temp!(t, VectorStringAllocator);
            Maybe::<VectorStringAllocator>::from_just_2(t.p(), requested_locales);
            supported_locales(isolate, method_name, available_locales, t.live(), options)
        }
    }
}

pub unsafe fn is_valid_extension_calendar(
    locale: *const Locale,
    key: *const i8,
    value: *const basic_string<i8>,
) -> bool {
    let legacy_type = uloc_to_legacy_type_78(key, <basic_string<i8>>::c_str(value));
    if legacy_type.is_null() {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrStringEnumeration,
        enumeration = {
            rt::temp!(t, Locale);
            construct_with_language(
                t.p(),
                get_base_name(locale),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            UniquePtrStringEnumeration::with_p(get_keyword_values_for_locale(
                key,
                t.live(),
                false as i8,
                &raw mut status,
            ))
        }
    );
    if u_failure(status) != 0 {
        return false;
    }
    let mut length: i32 = 0;
    let object = enumeration.arrow();
    let mut item: *const i8 =
        ((**(object as *const *const StringEnumerationVtable)).next)(object, &raw mut length, &raw mut status);
    while u_success(status) != 0 && !item.is_null() {
        if strcmp(legacy_type, item) == 0 {
            return true;
        }
        let object_2 = enumeration.arrow();
        item =
            ((**(object_2 as *const *const StringEnumerationVtable)).next)(object_2, &raw mut length, &raw mut status);
    }
    false
}

pub unsafe fn is_valid_extension_collator(
    locale: *const Locale,
    key: *const i8,
    value: *const basic_string<i8>,
) -> bool {
    let legacy_type = uloc_to_legacy_type_78(key, <basic_string<i8>>::c_str(value));
    if legacy_type.is_null() {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrStringEnumeration,
        enumeration = {
            rt::temp!(t, Locale);
            construct_with_language(
                t.p(),
                get_base_name(locale),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            UniquePtrStringEnumeration::with_p(get_keyword_values_for_locale_2(
                key,
                t.live(),
                false as i8,
                &raw mut status,
            ))
        }
    );
    if u_failure(status) != 0 {
        return false;
    }
    let mut length: i32 = 0;
    let object = enumeration.arrow();
    let mut item: *const i8 =
        ((**(object as *const *const StringEnumerationVtable)).next)(object, &raw mut length, &raw mut status);
    while u_success(status) != 0 && !item.is_null() {
        if strcmp(legacy_type, item) == 0 {
            return true;
        }
        let object_2 = enumeration.arrow();
        item =
            ((**(object_2 as *const *const StringEnumerationVtable)).next)(object_2, &raw mut length, &raw mut status);
    }
    false
}

impl Intl {
    /// Check the collation is valid or not for that locale.
    pub unsafe fn is_valid_collation(locale: *const Locale, value: *const basic_string<i8>) -> bool {
        rt::local!(invalid_values, SetStringString);
        {
            rt::temp!(t, [basic_string<i8>; 2]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"standard".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(1), c"search".as_ptr(), rt::zeroed!(allocator<i8>));
            SetStringString::construct_with_il_string_2(
                invalid_values,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 2 },
                rt::zeroed!(less<basic_string<i8>>),
            );
        }
        let _invalid_values = rt::guard(invalid_values);
        if ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
            SetStringString::find::<TreeNodeI8CharTraitsString, (), ()>(invalid_values, value),
            SetStringString::end(invalid_values),
        ) {
            return false;
        }
        is_valid_extension_collator(locale, c"collation".as_ptr(), value)
    }

    /// Check the calendar is well formed.
    pub unsafe fn is_well_formed_calendar(value: basic_string_view<i8, CharTraitsI8>) -> bool {
        JSLocale::is38_alpha_num_list(value)
    }

    /// Check the currency is well formed.
    /// https://tc39.es/ecma402/#sec-iswellformedcurrencycode
    pub unsafe fn is_well_formed_currency(currency: basic_string_view<i8, CharTraitsI8>) -> bool {
        JSLocale::is3_alpha(currency)
    }

    /// Check the calendar is valid or not for that locale.
    pub unsafe fn is_valid_calendar(locale: *const Locale, value: *const basic_string<i8>) -> bool {
        is_valid_extension_calendar(locale, c"calendar".as_ptr(), value)
    }

    /// Check the numberingSystem is valid.
    pub unsafe fn is_valid_numbering_system(value: *const basic_string<i8>) -> bool {
        rt::local!(invalid_values, SetStringString);
        {
            rt::temp!(t, [basic_string<i8>; 3]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"native".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(1), c"traditio".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(2), c"finance".as_ptr(), rt::zeroed!(allocator<i8>));
            SetStringString::construct_with_il_string_2(
                invalid_values,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 3 },
                rt::zeroed!(less<basic_string<i8>>),
            );
        }
        let _invalid_values = rt::guard(invalid_values);
        if ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
            SetStringString::find::<TreeNodeI8CharTraitsString, (), ()>(invalid_values, value),
            SetStringString::end(invalid_values),
        ) {
            return false;
        }
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrNumberingSystem,
            numbering_system = UniquePtrNumberingSystem::with_p(create_instance_by_name(
                <basic_string<i8>>::c_str(value),
                &raw mut status
            ))
        );
        u_success(status) != 0
            && !eq_unique_ptr::<NumberingSystem, default_delete<NumberingSystem>>(
                numbering_system,
                std::ptr::null_mut::<rt::c_void>(),
            )
            && is_algorithmic(numbering_system.arrow()) == 0
    }
}

pub unsafe fn is_well_formed_numbering_system(value: *const basic_string<i8>) -> bool {
    JSLocale::is38_alpha_num_list(<basic_string<i8>>::to_string_view(value))
}

pub unsafe fn lookup_and_validate_unicode_extensions(
    ret: *mut MapStringBasicStringString,
    icu_locale: *mut Locale,
    relevant_keys: *const SetStringString,
) {
    MapStringBasicStringString::construct(ret);
    let _extensions = rt::guard(ret);
    let mut status = U_ZERO_ERROR;
    rt::object!(LocaleBuilder, builder = construct_2());
    clear_extensions(set_locale(builder, icu_locale));
    rt::scoped!(
        UniquePtrStringEnumeration,
        keywords = UniquePtrStringEnumeration::with_p(create_keywords(icu_locale, &raw mut status))
    );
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
    let mut keyword: *const i8 =
        ((**(object as *const *const StringEnumerationVtable)).next)(object, &raw mut length, &raw mut status);
    while !keyword.is_null() {
        'next: {
            // Ignore failures in ICU and skip to the next keyword.
            //
            // This is fine.™
            if u_failure(status) != 0 {
                status = U_ZERO_ERROR;
                break 'next;
            }
            let value_len = get_keyword_value(icu_locale, keyword, value as *mut i8, 157, &raw mut status);
            // Ignore failures in ICU and skip to the next keyword.
            //
            // This is fine.™
            if u_failure(status) != 0 {
                status = U_ZERO_ERROR;
                break 'next;
            }
            // Ensure the `value` is null-terminated even when the `status` is
            // `U_STRING_NOT_TERMINATED_WARNING`.
            *(value as *mut i8).offset(value_len as isize) = 0;
            let bcp47_key = uloc_to_unicode_locale_key_78(keyword);
            if !bcp47_key.is_null()
                && ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                    SetStringString::find_str_const(relevant_keys, &raw const bcp47_key),
                    SetStringString::end_const(relevant_keys),
                )
            {
                let mut bcp47_value = uloc_to_unicode_locale_type_78(bcp47_key, value as *const i8);
                let mut is_valid_value = false;
                // 8.h.ii.1.a If keyLocaleData contains requestedValue, then
                if strcmp(c"ca".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), bcp47_value, rt::zeroed!(allocator<i8>));
                        is_valid_value = Intl::is_valid_calendar(icu_locale, t.live());
                    }
                } else if strcmp(c"co".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), bcp47_value, rt::zeroed!(allocator<i8>));
                        is_valid_value = Intl::is_valid_collation(icu_locale, t.live());
                    }
                } else if strcmp(c"hc".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
                    rt::local!(valid_values, SetStringString);
                    {
                        rt::temp!(t, [basic_string<i8>; 4]);
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_with_s(a, c"h11".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(1), c"h12".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(2), c"h23".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(3), c"h24".as_ptr(), rt::zeroed!(allocator<i8>));
                        SetStringString::construct_with_il_string_2(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin: t.live() as *const basic_string<i8>,
                                __size: 4,
                            },
                            rt::zeroed!(less<basic_string<i8>>),
                        );
                    }
                    let _valid_values = rt::guard(valid_values);
                    is_valid_value = ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                        SetStringString::find_str(valid_values, &raw const bcp47_value),
                        SetStringString::end(valid_values),
                    );
                } else if strcmp(c"lb".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/segmentation.xml
                    rt::local!(valid_values, SetStringString);
                    {
                        rt::temp!(t, [basic_string<i8>; 3]);
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_with_s(a, c"strict".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(1), c"normal".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(2), c"loose".as_ptr(), rt::zeroed!(allocator<i8>));
                        SetStringString::construct_with_il_string_2(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin: t.live() as *const basic_string<i8>,
                                __size: 3,
                            },
                            rt::zeroed!(less<basic_string<i8>>),
                        );
                    }
                    let _valid_values = rt::guard(valid_values);
                    is_valid_value = ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                        SetStringString::find_str(valid_values, &raw const bcp47_value),
                        SetStringString::end(valid_values),
                    );
                } else if strcmp(c"kn".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    rt::local!(valid_values, SetStringString);
                    {
                        rt::temp!(t, [basic_string<i8>; 2]);
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_with_s(a, c"true".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(1), c"false".as_ptr(), rt::zeroed!(allocator<i8>));
                        SetStringString::construct_with_il_string_2(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin: t.live() as *const basic_string<i8>,
                                __size: 2,
                            },
                            rt::zeroed!(less<basic_string<i8>>),
                        );
                    }
                    let _valid_values = rt::guard(valid_values);
                    is_valid_value = ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                        SetStringString::find_str(valid_values, &raw const bcp47_value),
                        SetStringString::end(valid_values),
                    );
                } else if strcmp(c"kf".as_ptr(), bcp47_key) == 0 {
                    // https://www.unicode.org/repos/cldr/tags/latest/common/bcp47/collation.xml
                    rt::local!(valid_values, SetStringString);
                    {
                        rt::temp!(t, [basic_string<i8>; 3]);
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_with_s(a, c"upper".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(1), c"lower".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(2), c"false".as_ptr(), rt::zeroed!(allocator<i8>));
                        SetStringString::construct_with_il_string_2(
                            valid_values,
                            initializer_list::<basic_string<i8>> {
                                __begin: t.live() as *const basic_string<i8>,
                                __size: 3,
                            },
                            rt::zeroed!(less<basic_string<i8>>),
                        );
                    }
                    let _valid_values = rt::guard(valid_values);
                    is_valid_value = ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                        SetStringString::find_str(valid_values, &raw const bcp47_value),
                        SetStringString::end(valid_values),
                    );
                } else if strcmp(c"nu".as_ptr(), bcp47_key) == 0 {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(t.p(), bcp47_value, rt::zeroed!(allocator<i8>));
                        is_valid_value = Intl::is_valid_numbering_system(t.live());
                    }
                }
                if is_valid_value {
                    {
                        rt::temp!(t, PairStringBasicStringConstStringBasicStringConst);
                        PairStringBasicStringConstStringBasicStringConst::construct_with_u1_str_ref_str(
                            t.p(),
                            bcp47_key,
                            &raw mut bcp47_value,
                        );
                        MapStringBasicStringString::insert_string(ret, t.live());
                    }
                    set_unicode_locale_keyword(
                        builder,
                        {
                            rt::local!(StringPiece, v = construct_from_str(bcp47_key));
                            *v
                        },
                        {
                            rt::local!(StringPiece, v = construct_from_str(bcp47_value));
                            *v
                        },
                    );
                }
            }
        }
        let object_2 = keywords.arrow();
        keyword =
            ((**(object_2 as *const *const StringEnumerationVtable)).next)(object_2, &raw mut length, &raw mut status);
    }
    status = U_ZERO_ERROR;
    {
        rt::temp!(t, Locale);
        build(t.p(), builder, &raw mut status);
        assign_move(icu_locale, t.live());
    }
    core::mem::forget(_extensions);
}

/// https://tc39.es/ecma402/#sec-lookupmatcher
pub unsafe fn lookup_matcher(
    ret: *mut basic_string<i8>,
    isolate: *mut Isolate,
    available_locales: *const SetStringString,
    requested_locales: *const VectorStringAllocator,
) {
    // 1. Let result be a new Record.
    rt::object!(basic_string<i8>, result = <basic_string<i8>>::construct());
    // 2. For each element locale of requestedLocales in List order, do
    for locale in rt::each(
        VectorStringAllocator::begin_const(requested_locales).__i,
        VectorStringAllocator::end_const(requested_locales).__i,
    ) {
        // 2. a. Let noExtensionsLocale be the String value that is locale
        //       with all Unicode locale extension sequences removed.
        rt::object!(ParsedLocale, parsed_locale = parse_bcp47_locale(<basic_string<i8>>::to_string_view(locale)));
        // 2. b. Let availableLocale be
        //       best_available_locale(availableLocales, noExtensionsLocale).
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), &raw mut (*parsed_locale).no_extensions_locale);
            best_available_locale(ret, available_locales, t.live());
        }
        let _available_locale = rt::guard(ret);
        // 2. c. If availableLocale is not undefined, append locale to the
        //       end of subset.
        if !<basic_string<i8>>::empty(ret) {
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
            <basic_string<i8>>::append_string_view(ret, (*parsed_locale).extension);
            core::mem::forget(_available_locale);
            return;
        }
    }
    // 3. Let defLocale be DefaultLocale();
    // 4. Set result.[[locale]] to defLocale.
    // 5. Return result.
    <basic_string<i8>>::construct_copy(ret, Isolate::default_locale(isolate));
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
        ret: *mut Maybe<ResolvedLocale>,
        isolate: *mut Isolate,
        available_locales: *const SetStringString,
        requested_locales: *const VectorStringAllocator,
        matcher: MatcherOption,
        relevant_extension_keys: *const SetStringString,
    ) {
        rt::object!(basic_string<i8>, locale = <basic_string<i8>>::construct());
        if matches!(matcher, MatcherOption::BestFit) && (*V8_FLAGS.p()).harmony_intl_best_fit_matcher.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                best_fit_matcher(t.p(), isolate, available_locales, requested_locales);
                <basic_string<i8>>::assign_move(locale, t.live());
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                lookup_matcher(t.p(), isolate, available_locales, requested_locales);
                <basic_string<i8>>::assign_move(locale, t.live());
            }
        }
        rt::object!(Maybe<Locale>, maybe_icu_locale = create_icu_locale(locale));
        if Maybe::<Locale>::is_empty_2(maybe_icu_locale) {
            nothing_4::<ResolvedLocale>(ret);
            return;
        }
        rt::object!(Locale, icu_locale = Maybe::<Locale>::from_just_locale(maybe_icu_locale));
        rt::object!(
            MapStringBasicStringString,
            extensions = lookup_and_validate_unicode_extensions(icu_locale, relevant_extension_keys)
        );
        let mut canonicalized_locale = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, Maybe<basic_string<i8>>);
            Self::to_language_tag(t.p(), icu_locale);
            Maybe::<basic_string<i8>>::from_just_mut_string(&raw mut canonicalized_locale, t.live());
        }
        let _canonicalized_locale = rt::guard(&raw mut canonicalized_locale);
        // TODO(gsathya): Remove privateuse subtags from extensions.

        {
            rt::temp!(t, ResolvedLocale);
            let v = t.p();
            <basic_string<i8>>::construct_copy(&raw mut (*v).locale, &raw const canonicalized_locale);
            construct_copy(&raw mut (*v).icu_locale, icu_locale);
            MapStringBasicStringString::construct_copy::<UniquePtrStringValueTypeTreeNodeStringBasicString>(
                &raw mut (*v).extensions,
                extensions,
            );
            just_move_2::<ResolvedLocale>(ret, t.live());
        }
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.normalize
    pub unsafe fn normalize(
        isolate: *mut Isolate,
        mut string: DirectHandle<String>,
        form_input: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        let form_name: *const i8;
        let form_mode: UNormalization2Mode;
        if is_undefined_object(form_input.deref_object()) {
            // default is FNC
            form_name = c"nfc".as_ptr();
            form_mode = UNORM2_COMPOSE;
        } else {
            let mut form = DirectHandle::<String>::new();
            assign_return_on_exception_4!(&raw mut form, Object::to_string_object_direct_handle(isolate, form_input));
            if String::equals_isolate(
                isolate,
                form,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::nfc_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
            ) {
                form_name = c"nfc".as_ptr();
                form_mode = UNORM2_COMPOSE;
            } else if String::equals_isolate(
                isolate,
                form,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::nfd_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
            ) {
                form_name = c"nfc".as_ptr();
                form_mode = UNORM2_DECOMPOSE;
            } else if String::equals_isolate(
                isolate,
                form,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::nfkc_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                form_name = c"nfkc".as_ptr();
                form_mode = UNORM2_COMPOSE;
            } else if String::equals_isolate(
                isolate,
                form,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::nfkd_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                form_name = c"nfkc".as_ptr();
                form_mode = UNORM2_DECOMPOSE;
            } else {
                let valid_forms = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<21>(
                    Isolate::factory(isolate),
                    rt::literal(b"NFC, NFD, NFKC, NFKD\0"),
                    AllocationType::Young,
                ));
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args::<String>(
                            Isolate::factory(isolate),
                            MessageTemplate::NormalizationForm,
                            valid_forms,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        let length = to_icu_length(String::length(string.arrow().arrow().arrow()));
        string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        rt::object!(result = UnicodeString::construct());
        let _sap = rt::scoped(UniquePtrU16ArrayU16::new());
        let mut status = U_ZERO_ERROR;
        rt::object!(UnicodeString, input = Self::to_icu_unicode_string(isolate, string, 0));
        // Getting a singleton. Should not free it.
        let normalizer = get_instance(std::ptr::null::<i8>(), form_name, form_mode, &raw mut status);
        // This should only fail on OOM
        check_4!(u_success(status), c"U_SUCCESS(status)");
        let normalized_prefix_length: i32 = ((**(normalizer as *const *const Normalizer2Vtable)).span_quick_check_yes)(
            normalizer,
            input,
            &raw mut status,
        );
        // Quick return if the input is already normalized.
        if length == normalized_prefix_length {
            return MaybeDirectHandle::from_direct_handle(string);
        }
        rt::object!(UnicodeString, unnormalized = temp_sub_string(input, normalized_prefix_length, i32::MAX));
        // Read-only alias of the normalized prefix.
        set_to(
            result,
            false as i8,
            &mut rt::scoped(ConstChar16Ptr::new(UnicodeString::get_buffer(input))).0,
            normalized_prefix_length,
        );
        // copy-on-write; normalize the suffix and append to |result|.
        ((**(normalizer as *const *const Normalizer2Vtable)).normalize_second_and_append)(
            normalizer,
            result,
            unnormalized,
            &raw mut status,
        );
        if u_failure(status) != 0 {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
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
    pub timezone: *mut TimeZone,
    pub timezone_name: basic_string<i8>,
    pub dst_timezone_name: basic_string<i8>,
}

impl ICUTimezoneCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TimezoneCache) = TimezoneCache::new();
        (*this).base.vptr = &raw const ICU_TIMEZONE_CACHE_VTABLE.0.0.slots as *const rt::Table;
        (*this).timezone = std::ptr::null_mut::<TimeZone>();
        <basic_string<i8>>::construct(&raw mut (*this).timezone_name);
        <basic_string<i8>>::construct(&raw mut (*this).dst_timezone_name);
        Self::clear(this, TimezoneCacheTimeZoneDetection::Skip);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const ICU_TIMEZONE_CACHE_VTABLE.0.0.slots as *const rt::Table;
        Self::clear(this, TimezoneCacheTimeZoneDetection::Skip);
        <basic_string<i8>>::destroy(&raw mut (*this).dst_timezone_name);
        <basic_string<i8>>::destroy(&raw mut (*this).timezone_name);
        TimezoneCache::destroy(this as *mut TimezoneCache);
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
    type_info: std::ptr::null(),
    slots: ICUTimezoneCacheVtable {
        local_timezone: ICUTimezoneCache::local_timezone,
        daylight_savings_offset: ICUTimezoneCache::daylight_savings_offset,
        local_time_offset: ICUTimezoneCache::local_time_offset,
        clear: |p0, p1| unsafe { ICUTimezoneCache::clear(p0, TimezoneCacheTimeZoneDetection::time_zone_detection(p1)) },
        destroy: ICUTimezoneCache::destroy,
        delete: |p0| unsafe {
            ICUTimezoneCache::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ICUTimezoneCache {
    pub unsafe fn local_timezone(this: *mut Self, time_ms: f64) -> *const i8 {
        let is_dst = Self::daylight_savings_offset(this, time_ms) != 0.0;
        let name: *mut basic_string<i8> =
            if is_dst { &raw mut (*this).dst_timezone_name } else { &raw mut (*this).timezone_name };
        if <basic_string<i8>>::empty(name) {
            rt::object!(result = UnicodeString::construct());
            get_display_name(Self::get_time_zone(this), is_dst as i8, TimeZone::LONG, result);
            UnicodeString::add_assign_i32(result, 0);
            rt::scoped!(StringByteSink, byte_sink = StringByteSink::new(name));
            to_utf8(result, &raw mut byte_sink.base);
        }
        <basic_string<i8>>::c_str(name)
    }

    pub unsafe fn get_time_zone(this: *mut Self) -> *mut TimeZone {
        if (*this).timezone.is_null() {
            (*this).timezone = create_default();
        }
        (*this).timezone
    }

    pub unsafe fn get_offsets(
        this: *mut Self,
        time_ms: f64,
        is_utc: bool,
        raw_offset: *mut i32,
        dst_offset: *mut i32,
    ) -> bool {
        let mut status = U_ZERO_ERROR;
        if is_utc {
            let object = Self::get_time_zone(this) as *const TimeZone;
            ((**(object as *const *const TimeZoneVtable)).get_offset_3)(
                object,
                time_ms,
                false as i8,
                raw_offset,
                dst_offset,
                &raw mut status,
            );
        } else {
            // Note that casting TimeZone to BasicTimeZone is safe because we know that
            // icu::TimeZone used here is a BasicTimeZone.
            let object = Self::get_time_zone(this) as *const BasicTimeZone;
            ((**(object as *const *const BasicTimeZoneVtable)).get_offset_from_local)(
                object,
                time_ms,
                UCAL_TZ_LOCAL_FORMER,
                UCAL_TZ_LOCAL_FORMER,
                raw_offset,
                dst_offset,
                &raw mut status,
            );
        }
        u_success(status) != 0
    }

    pub unsafe fn daylight_savings_offset(this: *mut Self, time_ms: f64) -> f64 {
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        if !Self::get_offsets(this, time_ms, true, &raw mut raw_offset, &raw mut dst_offset) {
            return 0.0;
        }
        dst_offset as f64
    }

    pub unsafe fn local_time_offset(this: *mut Self, time_ms: f64, is_utc: bool) -> f64 {
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        if !Self::get_offsets(this, time_ms, is_utc, &raw mut raw_offset, &raw mut dst_offset) {
            return 0.0;
        }
        raw_offset.wrapping_add(dst_offset) as f64
    }

    pub unsafe fn clear(this: *mut Self, time_zone_detection: TimezoneCacheTimeZoneDetection) {
        if !(*this).timezone.is_null() {
            ((**((*this).timezone as *const *const TimeZoneVtable)).delete)((*this).timezone);
        }
        (*this).timezone = std::ptr::null_mut::<TimeZone>();
        <basic_string<i8>>::clear(&raw mut (*this).timezone_name);
        <basic_string<i8>>::clear(&raw mut (*this).dst_timezone_name);
        if matches!(time_zone_detection, TimezoneCacheTimeZoneDetection::Redetect) {
            adopt_default(detect_host_time_zone());
        }
    }
}

impl Intl {
    pub unsafe fn create_time_zone_cache() -> *mut TimezoneCache {
        if (*V8_FLAGS.p()).icu_timezone_data.to_bool() {
            let p = rt::operator_new(size_of::<ICUTimezoneCache>()) as *mut ICUTimezoneCache;
            ICUTimezoneCache::construct(p);
            p as *mut TimezoneCache
        } else {
            OS::create_timezone_cache()
        }
    }

    /// Shared function to read the "localeMatcher" option.
    pub unsafe fn get_locale_matcher(
        isolate: *mut Isolate,
        options: DirectHandle<JSReceiver>,
        method_name: *const i8,
    ) -> Maybe<MatcherOption> {
        get_string_option_string_view_matcher_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::locale_matcher_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            method_name,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"best fit".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"lookup".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<MatcherOption, *const MatcherOption>::from_array_arr::<2>(&array::<MatcherOption, 2> {
                __elems: [MatcherOption::BestFit, MatcherOption::Lookup],
            }),
            optional::<MatcherOption>::from_v(MatcherOption::BestFit),
        )
    }

    /// Shared function to read the "numberingSystem" option.
    pub unsafe fn get_numbering_system_isolate(
        isolate: *mut Isolate,
        options: DirectHandle<JSReceiver>,
        method_name: *const i8,
        result: *mut basic_string<i8>,
    ) -> Maybe<bool> {
        let mut output = DirectHandle::<String>::new();
        let maybe = get_string_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::numbering_system_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            method_name,
            &raw mut output,
        );
        maybe_return!(maybe, nothing_bool());
        if Maybe::<bool>::from_just(&raw const maybe) {
            {
                rt::temp!(t, basic_string<i8>);
                String::to_std_string(t.p(), output.arrow().arrow().arrow());
                <basic_string<i8>>::assign_move(result, t.live());
            }
            if !is_well_formed_numbering_system(result) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_handle_direct_handle::<String>(
                            Isolate::factory(isolate),
                            MessageTemplate::Invalid,
                            FactoryBase::<Factory>::numbering_system_string(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                            output,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
            }
            return just_move::<bool>(true);
        }
        just_move::<bool>(false)
    }

    pub unsafe fn get_available_locales() -> *const SetStringString {
        AvailableLocales::<SkipResourceCheck>::get(LazyInstanceImplSkipResourceCheck::pointer::<24>(
            AVAILABLE_LOCALES.p(),
        ))
    }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplSkipResourceCheck> = rt::Global::zeroed();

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

pub trait Key: Sized {
    unsafe fn key() -> *const i8;
}

impl Key for CheckCalendar {
    #[inline(always)]
    unsafe fn key() -> *const i8 { CheckCalendar::key() }
}

pub trait Path: Sized {
    unsafe fn path() -> *const i8;
}

impl Path for CheckCalendar {
    #[inline(always)]
    unsafe fn path() -> *const i8 { CheckCalendar::path() }
}

impl Intl {
    pub unsafe fn get_available_locales_for_date_format() -> *const SetStringString {
        AvailableLocales::<CheckCalendar>::get(LazyInstanceImplCheckCalendar::pointer::<24>(
            GET_AVAILABLE_LOCALES_FOR_DATE_FORMAT_AVAILABLE_LOCALES.p(),
        ))
    }
}

pub static GET_AVAILABLE_LOCALES_FOR_DATE_FORMAT_AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckCalendar> =
    rt::Global::zeroed();

pub const INFINITY_CHAR: u16 = 0x221e;

impl Intl {
    /// Helper function to convert number field id to type string.
    pub unsafe fn number_field_to_type(
        isolate: *mut Isolate,
        part: *const NumberFormatSpan,
        text: *const UnicodeString,
        is_nan: bool,
    ) -> DirectHandle<String> {
        match (*part).field_id as UNumberFormatFields {
            UNUM_INTEGER_FIELD => {
                if is_nan {
                    return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::nan_string_2::<
                        Isolate,
                    >(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ));
                }
                // en-US-POSIX output "INF" for Infinity
                if {
                    rt::temp!(t, UnicodeString);
                    rt::temp!(t_2, UnicodeString);
                    UnicodeString::char_at(text, (*part).begin_pos) == INFINITY_CHAR
                        || ((*part).end_pos.wrapping_sub((*part).begin_pos) == 3
                            && UnicodeString::eq_unicode_string(
                                {
                                    temp_sub_string(t.p(), text, (*part).begin_pos, 3);
                                    t.live()
                                },
                                {
                                    construct_from_str_2(t_2.p(), c"INF".as_ptr());
                                    t_2.live()
                                },
                            ))
                } {
                    return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::infinity_string_2::<
                        Isolate,
                    >(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ));
                }
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::integer_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            }
            UNUM_FRACTION_FIELD => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::fraction_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
            UNUM_DECIMAL_SEPARATOR_FIELD => {
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::decimal_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            }
            UNUM_GROUPING_SEPARATOR_FIELD => {
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::group_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
            }
            UNUM_CURRENCY_FIELD => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::currency_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
            UNUM_PERCENT_FIELD => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::percent_sign_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
            UNUM_SIGN_FIELD => DirectHandle::<String>::from_handle_internalized_string(
                if UnicodeString::char_at(text, (*part).begin_pos) == b'+' as u16 {
                    FactoryBase::<Factory>::plus_sign_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                } else {
                    FactoryBase::<Factory>::minus_sign_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                },
            ),
            UNUM_EXPONENT_SYMBOL_FIELD => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::exponent_separator_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_EXPONENT_SIGN_FIELD => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::exponent_minus_sign_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_EXPONENT_FIELD => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::exponent_integer_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_PERMILL_FIELD => {
                // We're not creating any permill formatter, and it's not even clear how
                // that would be possible with the ICU API.
                unreachable!()
            }
            UNUM_COMPACT_FIELD => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::compact_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            UNUM_MEASURE_UNIT_FIELD => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::unit_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            UNUM_APPROXIMATELY_SIGN_FIELD => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::approximately_sign_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            _ => unreachable!(),
        }
    }

    /// Helper function to convert a FormattedValue to String
    /// A helper function to convert the FormattedValue for several Intl objects.
    pub unsafe fn formatted_to_string(
        isolate: *mut Isolate,
        formatted: *const FormattedValue,
    ) -> MaybeDirectHandle<String> {
        let mut status = U_ZERO_ERROR;
        rt::local!(result, UnicodeString);
        ((**(formatted as *const *const FormattedValueVtable)).to_string)(result, formatted, &raw mut status);
        let _result = rt::guard(result);
        if u_failure(status) != 0 {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_string(isolate, result))
    }

    pub unsafe fn to_js_array(
        isolate: *mut Isolate,
        transforms: *const function_24,
        enumeration: *mut StringEnumeration,
        removes: *const function_3<*const i8>,
        sort: bool,
    ) -> MaybeDirectHandle<JSArray> {
        let mut status = U_ZERO_ERROR;
        rt::scoped!(VectorStringAllocator, array = VectorStringAllocator::new());
        let mut item: *const i8 = ((**(enumeration as *const *const StringEnumerationVtable)).next)(
            enumeration,
            std::ptr::null_mut::<i32>(),
            &raw mut status,
        );
        while u_success(status) != 0 && !item.is_null() {
            {
                rt::object!(
                    basic_string<i8>,
                    current = <basic_string<i8>>::construct_with_s(item, rt::zeroed!(allocator<i8>))
                );
                if !functional::eq::<function_24>(transforms, std::ptr::null_mut::<rt::c_void>()) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        function_24::call_fn(t.p(), transforms, item);
                        <basic_string<i8>>::assign_move(current, t.live());
                    }
                }
                if functional::eq::<function_3<*const i8>>(removes, std::ptr::null_mut::<rt::c_void>())
                    || !<function_3<*const i8>>::call(removes, <basic_string<i8>>::c_str(current))
                {
                    VectorStringAllocator::push_back_string_basic_string_2(&raw mut array, current);
                }
            }
            item = ((**(enumeration as *const *const StringEnumerationVtable)).next)(
                enumeration,
                std::ptr::null_mut::<i32>(),
                &raw mut status,
            );
        }
        if sort {
            sort_string(VectorStringAllocator::begin(&raw mut array), VectorStringAllocator::end(&raw mut array));
        }
        vector_to_js_array(isolate, &raw const array)
    }

    pub unsafe fn remove_collation(collation: *const i8) -> bool {
        strcmp(c"standard".as_ptr(), collation) == 0 || strcmp(c"search".as_ptr(), collation) == 0
    }

    /// See the list in https://tc39.es/ecma402/#sec-issanctionedsimpleunitidentifier
    pub unsafe fn sanctioned_simple_units(ret: *mut SetStringString) {
        {
            rt::temp!(t, [basic_string<i8>; 45]);
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"acre".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(1), c"bit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(2), c"byte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(3), c"celsius".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(4), c"centimeter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(5), c"day".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(6), c"degree".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(7), c"fahrenheit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(8), c"fluid-ounce".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(9), c"foot".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(10), c"gallon".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(11), c"gigabit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(12), c"gigabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(13), c"gram".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(14), c"hectare".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(15), c"hour".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(16), c"inch".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(17), c"kilobit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(18), c"kilobyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(19), c"kilogram".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(20), c"kilometer".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(21), c"liter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(22), c"megabit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(23), c"megabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(24), c"meter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(25), c"microsecond".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(26), c"mile".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(27), c"mile-scandinavian".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(28), c"millimeter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(29), c"milliliter".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(30), c"millisecond".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(31), c"minute".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(32), c"month".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(33), c"nanosecond".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(34), c"ounce".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(35), c"percent".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(36), c"petabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(37), c"pound".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(38), c"second".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(39), c"stone".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(40), c"terabit".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(41), c"terabyte".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(42), c"week".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(43), c"yard".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(44), c"year".as_ptr(), rt::zeroed!(allocator<i8>));
            SetStringString::construct_with_il_string_2(
                ret,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 45 },
                rt::zeroed!(less<basic_string<i8>>),
            );
        }
    }
}

// ecma-402/#sec-isvalidtimezonename

pub unsafe fn is_unicode_string_valid_time_zone_name(id: *const UnicodeString) -> bool {
    let mut status = U_ZERO_ERROR;
    rt::object!(canonical = UnicodeString::construct());
    get_canonical_id(id, canonical, &raw mut status);
    {
        rt::temp!(t, UnicodeString);
        u_success(status) != 0
            && UnicodeString::ne(canonical, {
                construct_with_src(t.p(), c"Etc/Unknown".as_ptr(), -1, UnicodeString::INVARIANT);
                t.live()
            })
    }
}

impl Intl {
    pub unsafe fn is_valid_time_zone_name(tz: *const TimeZone) -> bool {
        rt::object!(id = UnicodeString::construct());
        TimeZone::get_id(tz, id);
        is_unicode_string_valid_time_zone_name(id)
    }

    /// Function to support Temporal
    pub unsafe fn time_zone_id_from_index(ret: *mut basic_string<i8>, index: i32) {
        // UTC index is 0
        // TODO(b/401065166) Potentially store constant somewhere
        if index == 0 {
            <basic_string<i8>>::construct_with_s(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::scoped!(UniquePtrStringEnumeration, enumeration = UniquePtrStringEnumeration::with_p(create_enumeration()));
        let mut curr: i32 = 0;
        let mut id = std::ptr::null::<i8>();
        let mut status = U_ZERO_ERROR;
        while u_success(status) != 0
            && curr < index
            && !({
                let object = enumeration.arrow();
                id = ((**(object as *const *const StringEnumerationVtable)).next)(
                    object,
                    std::ptr::null_mut::<i32>(),
                    &raw mut status,
                );
                id
            })
            .is_null()
        {
            check_4!(u_success(status), c"U_SUCCESS(status)");
            curr += 1;
        }
        check_4!(u_success(status), c"U_SUCCESS(status)");
        check!(!id.is_null(), c"id != nullptr");
        <basic_string<i8>>::construct_with_s(ret, id, rt::zeroed!(allocator<i8>));
    }

    /// Return the index of timezone which later could be used with
    /// time_zone_id_from_index. Returns -1 while the identifier is not a built-in
    /// TimeZone name.
    pub unsafe fn get_time_zone_index(isolate: *mut Isolate, identifier: DirectHandle<String>) -> i32 {
        if String::equals(
            identifier.arrow().arrow().arrow(),
            <Tagged<String>>::from_tagged::<InternalizedString>(
                FactoryBase::<Factory>::utc_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .deref(),
            ),
        ) {
            return 0;
        }
        rt::object!(
            basic_string<i8>,
            identifier_str = <basic_string<i8>>::construct_with_s(
                rt::scoped(String::to_c_string(identifier.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()))
                    .0
                    .get(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            UniquePtrTimeZone,
            tz = {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p(), <basic_string<i8>>::c_str(identifier_str));
                UniquePtrTimeZone::with_p(create_time_zone(t.live()))
            }
        );
        if !Self::is_valid_time_zone_name(tz.deref()) {
            return -1;
        }
        rt::scoped!(UniquePtrStringEnumeration, enumeration = UniquePtrStringEnumeration::with_p(create_enumeration()));
        let mut curr: i32 = 0;
        let mut id = std::ptr::null::<i8>();
        let mut status = U_ZERO_ERROR;
        while u_success(status) != 0
            && !({
                let object = enumeration.arrow();
                id = ((**(object as *const *const StringEnumerationVtable)).next)(
                    object,
                    std::ptr::null_mut::<i32>(),
                    &raw mut status,
                );
                id
            })
            .is_null()
        {
            curr = curr.wrapping_add(1);
            if eq_str(identifier_str, id) {
                return curr;
            }
        }
        check_4!(u_success(status), c"U_SUCCESS(status)");
        // We should not reach here, the !is_valid_time_zone_name should return earlier
        unreachable!()
    }
}

impl FormatRangeSourceTracker {
    pub unsafe fn construct(this: *mut Self) {
        let p = &raw mut (*this).start[1];
        let p_2 = &raw mut (*this).limit[0];
        (*this).limit[1] = 0;
        *p_2 = 0;
        *p = *p_2;
        (*this).start[0] = *p;
    }

    pub unsafe fn add(this: *mut Self, field: i32, start: i32, limit: i32) {
        *(&raw mut (*this).start as *mut i32).offset(field as isize) = start;
        *(&raw mut (*this).limit as *mut i32).offset(field as isize) = limit;
    }

    pub unsafe fn get_source(this: *const Self, start: i32, limit: i32) -> FormatRangeSource {
        let mut source = FormatRangeSource::Shared;
        if Self::field_contains(this, 0, start, limit) {
            source = FormatRangeSource::StartRange;
        } else if Self::field_contains(this, 1, start, limit) {
            source = FormatRangeSource::EndRange;
        }
        source
    }

    pub unsafe fn field_contains(this: *const Self, field: i32, start: i32, limit: i32) -> bool {
        *(&raw const (*this).start as *const i32).offset(field as isize) <= start
            && start <= *(&raw const (*this).limit as *const i32).offset(field as isize)
            && *(&raw const (*this).start as *const i32).offset(field as isize) <= limit
            && limit <= *(&raw const (*this).limit as *const i32).offset(field as isize)
    }
}

impl Intl {
    pub unsafe fn source_string(isolate: *mut Isolate, source: FormatRangeSource) -> DirectHandle<String> {
        match source {
            FormatRangeSource::Shared => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::shared_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            FormatRangeSource::StartRange => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::start_range_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
            FormatRangeSource::EndRange => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::end_range_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
        }
    }

    pub unsafe fn time_zone_id_to_string_isolate(
        isolate: *mut Isolate,
        id: *const UnicodeString,
    ) -> MaybeHandle<String> {
        // In CLDR (http://unicode.org/cldr/trac/ticket/9943), Etc/UTC is made
        // a separate timezone ID from Etc/GMT even though they're still the same
        // timezone. We have Etc/UTC because 'UTC', 'Etc/Universal',
        // 'Etc/Zulu' and others are turned to 'Etc/UTC' by ICU. Etc/GMT comes
        // from Etc/GMT0, Etc/GMT+0, Etc/GMT-0, Etc/Greenwich.
        // ecma402#sec-canonicalizetimezonename step 3
        if {
            rt::temp!(t, ConstChar16Ptr);
            rt::temp!(t_3, UnicodeString);
            rt::temp!(t_4, ConstChar16Ptr);
            rt::temp!(t_2, UnicodeString);
            construct_with_is_terminated(
                t_3.p(),
                true as i8,
                {
                    *t.p() = ConstChar16Ptr::new((const { &rt::utf16::<8>("Etc/UTC") }).as_ptr());
                    t.live()
                },
                -1,
            );
            UnicodeString::eq_unicode_string(id, t_3.live())
                || UnicodeString::eq_unicode_string(id, {
                    construct_with_is_terminated(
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
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::utc_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        // If the id is in the format of GMT[+-]hh:mm, change it to
        // [+-]hh:mm.
        if UnicodeString::starts_with_const_char16_ptr(
            id,
            &mut rt::scoped(ConstChar16Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr())).0,
            3,
        ) != 0
        {
            return {
                rt::temp!(t, UnicodeString);
                temp_sub_string(t.p(), id, 3, i32::MAX);
                Self::to_string(isolate, t.live())
            };
        }
        Self::to_string(isolate, id)
    }

    /// Same logic as above but for std::string
    pub unsafe fn time_zone_id_to_string(ret: *mut basic_string<i8>, id: *const UnicodeString) {
        if {
            rt::temp!(t, ConstChar16Ptr);
            rt::temp!(t_3, UnicodeString);
            rt::temp!(t_4, ConstChar16Ptr);
            rt::temp!(t_2, UnicodeString);
            construct_with_is_terminated(
                t_3.p(),
                true as i8,
                {
                    *t.p() = ConstChar16Ptr::new((const { &rt::utf16::<8>("Etc/UTC") }).as_ptr());
                    t.live()
                },
                -1,
            );
            UnicodeString::eq_unicode_string(id, t_3.live())
                || UnicodeString::eq_unicode_string(id, {
                    construct_with_is_terminated(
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
            <basic_string<i8>>::construct_with_s(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::object!(basic_string<i8>, result = <basic_string<i8>>::construct());
        if UnicodeString::starts_with_const_char16_ptr(
            id,
            &mut rt::scoped(ConstChar16Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr())).0,
            3,
        ) != 0
        {
            {
                rt::temp!(t, UnicodeString);
                temp_sub_string(t.p(), id, 3, i32::MAX);
                <basic_string<i8>>::construct_copy(ret, UnicodeString::to_utf8_string(t.live(), result));
            }
            return;
        } else {
            UnicodeString::to_utf8_string(id, result);
        }
        <basic_string<i8>>::construct_move(ret, result);
    }

    pub unsafe fn default_time_zone(ret: *mut basic_string<i8>) {
        rt::object!(id = UnicodeString::construct());
        {
            rt::scoped!(UniquePtrTimeZone, tz = UniquePtrTimeZone::with_p(create_default()));
            TimeZone::get_id(tz.arrow(), id);
        }
        let mut status = U_ZERO_ERROR;
        rt::object!(canonical = UnicodeString::construct());
        get_canonical_id(id, canonical, &raw mut status);
        if u_success(status) == 0 {
            // System timezone APIs can't be trusted to return real, canonicalizeable
            // timezones, so we return UTC when we can't canonicalize it.
            <basic_string<i8>>::construct_with_s(ret, c"UTC".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        Self::time_zone_id_to_string(ret, canonical);
    }
}

pub unsafe fn create_basic_time_zone_from_index(time_zone_index: i32) -> *const BasicTimeZone {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, UnicodeString);
    construct_with_src(
        t_2.p(),
        <basic_string<i8>>::c_str({
            Intl::time_zone_id_from_index(t.p(), time_zone_index);
            t.live()
        }),
        -1,
        UnicodeString::INVARIANT,
    );
    create_time_zone(t_2.live()) as *const BasicTimeZone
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
    isolate: *mut Isolate,
    nanosecond_epoch: DirectHandle<BigInt>,
    direction: Direction,
) -> isize {
    let one_million = DirectHandle::<BigInt>::from_handle(BigInt::from_uint64::<Isolate, Factory>(
        isolate,
        1000000,
        AllocationType::Young,
    ));
    let mut ms = BigInt::as_int64(
        BigInt::divide(isolate, nanosecond_epoch, one_million).to_handle_checked().arrow().arrow(),
        std::ptr::null_mut::<bool>(),
    );
    let remainder = DirectHandle::<BigInt>::from_handle(
        BigInt::remainder(isolate, nanosecond_epoch, one_million).to_handle_checked(),
    );
    // If the nanosecond_epoch is not on the exact millisecond
    if BigInt::to_boolean(remainder.arrow().arrow().arrow()) {
        if matches!(direction, Direction::Past) {
            if BigInt::is_negative(remainder.arrow().arrow().arrow()) {
                // If the remaninder is negative, we know we have an negative epoch
                // We need to decrease one millisecond.
                // Move to the previous millisecond
                ms = ms.wrapping_sub(1);
            }
        } else if !BigInt::is_negative(remainder.arrow().arrow().arrow()) {
            // Move to the future millisecond
            ms = ms.wrapping_add(1);
        }
    }
    ms
}

/// Helper function to convert the milliseconds in int64_t
/// to a BigInt in nanoseconds.
pub unsafe fn millisecond_to_nanosecond(isolate: *mut Isolate, ms: isize) -> DirectHandle<BigInt> {
    DirectHandle::from_handle(
        BigInt::multiply(
            isolate,
            DirectHandle::<BigInt>::from_handle(BigInt::from_int64::<Isolate, Factory>(
                isolate,
                ms,
                AllocationType::Young,
            )),
            DirectHandle::<BigInt>::from_handle(BigInt::from_uint64::<Isolate, Factory>(
                isolate,
                1000000,
                AllocationType::Young,
            )),
        )
        .to_handle_checked(),
    )
}

impl Intl {
    // Functions to support Temporal

    /// Return the epoch of transition in BigInt or null if there are no
    /// transition.
    pub unsafe fn get_time_zone_offset_transition_nanoseconds(
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
        transition: IntlTransition,
    ) -> DirectHandle<Object> {
        rt::scoped!(
            ConstUniquePtr<BasicTimeZone>,
            basic_time_zone =
                ConstUniquePtr::<BasicTimeZone>::with_p(create_basic_time_zone_from_index(time_zone_index))
        );
        rt::object!(TimeZoneTransition, icu_transition = construct_9());
        let has_transition: i8 = match transition {
            IntlTransition::Next => {
                let object = basic_time_zone.arrow();
                ((**(object as *const *const BasicTimeZoneVtable)).get_next_transition)(
                    object,
                    approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Past) as f64,
                    false as i8,
                    icu_transition,
                )
            }
            IntlTransition::Previous => {
                let object = basic_time_zone.arrow();
                ((**(object as *const *const BasicTimeZoneVtable)).get_previous_transition)(
                    object,
                    approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Future) as f64,
                    false as i8,
                    icu_transition,
                )
            }
        };
        if has_transition == 0 {
            return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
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
        let ms_min_instant: isize = -8640000000000000;
        // nsMaxInstant = 10^8 × nsPerDay = 8.64 × 10^21 => msMaxInstant = 8.64 x
        // 10^15
        let ms_max_instant: isize = 8640000000000000;
        let time_ms: isize = rt::f64_to_isize(get_time(icu_transition));
        if time_ms < ms_min_instant || time_ms > ms_max_instant {
            return DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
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
        ret: *mut DirectHandleVector<BigInt>,
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
    ) {
        rt::scoped!(
            ConstUniquePtr<BasicTimeZone>,
            basic_time_zone =
                ConstUniquePtr::<BasicTimeZone>::with_p(create_basic_time_zone_from_index(time_zone_index))
        );
        let time_ms = approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Past);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status = U_ZERO_ERROR;
        let object = basic_time_zone.arrow();
        ((**(object as *const *const BasicTimeZoneVtable)).get_offset_from_local)(
            object,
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
        let object_2 = basic_time_zone.arrow();
        ((**(object_2 as *const *const BasicTimeZoneVtable)).get_offset_from_local)(
            object_2,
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
        *ret = DirectHandleVector::<BigInt>::new(isolate);
        let _result = rt::guard(ret);
        if offset_former == offset_latter {
            // For most of the time, when either interpretation are the same, we are not
            // in a moment of offset transition based on rule changing: Just return that
            // value.
            DirectHandleVector::<BigInt>::push_back(ret, millisecond_to_nanosecond(isolate, offset_former));
        } else if offset_former > offset_latter {
            // When the input represents a local time repeating multiple times at a
            // negative time zone transition (e.g. when the daylight saving time ends
            // or the time zone offset is decreased due to a time zone rule change).
            DirectHandleVector::<BigInt>::push_back(ret, millisecond_to_nanosecond(isolate, offset_former));
            DirectHandleVector::<BigInt>::push_back(ret, millisecond_to_nanosecond(isolate, offset_latter));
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
        isolate: *mut Isolate,
        time_zone_index: i32,
        nanosecond_epoch: DirectHandle<BigInt>,
    ) -> isize {
        rt::scoped!(
            ConstUniquePtr<BasicTimeZone>,
            basic_time_zone =
                ConstUniquePtr::<BasicTimeZone>::with_p(create_basic_time_zone_from_index(time_zone_index))
        );
        let time_ms = approximate_millisecond_epoch(isolate, nanosecond_epoch, Direction::Past);
        let mut raw_offset: i32 = 0;
        let mut dst_offset: i32 = 0;
        let mut status = U_ZERO_ERROR;
        let object = basic_time_zone.arrow() as *const TimeZone;
        ((**(object as *const *const TimeZoneVtable)).get_offset_3)(
            object,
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
