// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::imports::{
    assign_formattable, construct_3, construct_5, construct_copy, construct_copy_formattable,
    construct_copy_localized_number_range_formatter, construct_copy_unicode_string, construct_move_formatted_number,
    construct_move_formatted_number_range, construct_move_unicode_string, dispose_12, dispose_18, dispose_19,
    dispose_28, dispose_29, dispose_9,
};
use crate::include::v8_maybe::{Maybe, NullMaybeType};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::api::api::from_just_is_nothing;
use crate::src::common::globals::{InterceptorResult, ShouldThrow};
use crate::src::debug::debug_interface::DebugSymbolsType;
use crate::src::debug::interface_types::DebugAsyncActionType;
use crate::src::extensions::gc_extension::GCOptions;
use crate::src::objects::js_number_format;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::intl_objects::{
    CompactDisplay, IntlNotation, IntlRoundingMode, MatcherOption, ResolvedLocale, RoundingPriority,
    TrailingZeroDisplay,
};
use crate::src::objects::js_break_iterator::MakeType;
use crate::src::objects::js_collator::{CaseFirst, Sensitivity, Usage};
use crate::src::objects::js_date_time_format::{DateTimeStyle, FormatMatcherOption, HourCycle};
use crate::src::objects::js_display_names::{JSDisplayNamesFallback, JSDisplayNamesStyle, LanguageDisplay, Type};
use crate::src::objects::js_duration_format::{FieldStyle, JSDurationFormatDisplay, JSDurationFormatStyle};
use crate::src::objects::js_list_format::{JSListFormatStyle, JSListFormatType};
use crate::src::objects::js_number_format::{CurrencyDisplay, CurrencySign, SignDisplay, UnitDisplay, UseGrouping};
use crate::src::objects::js_plural_rules::JSPluralRulesType;
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormatNumeric, Style};
use crate::src::objects::js_segmenter::JSSegmenterGranularity;
use crate::src::objects::js_temporal_objects::{CombinedRecord, RelativeTo};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::ComparisonResult;

impl Maybe<Formattable> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { dispose_18(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type_formattable(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value = false;
        construct_5(&raw mut (*this).value);
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), |false| is returned and |out| is left untouched.
    #[inline(always)]
    pub unsafe fn to_formattable(this: *const Self, out: *mut Formattable) -> bool {
        if Self::is_just_2(this) {
            assign_formattable(out, &raw const (*this).value);
        }
        Self::is_just_2(this)
    }

    #[inline]
    pub unsafe fn construct_with_value_formattable(this: *mut Self, t: *const Formattable) {
        (*this).has_value = true;
        construct_copy_formattable(&raw mut (*this).value, t);
    }

    #[inline]
    pub unsafe fn construct_with_move_formattable(this: *mut Self, t: *mut Formattable) {
        (*this).has_value = true;
        construct_copy_formattable(&raw mut (*this).value, t);
    }
}

impl Maybe<Locale> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { dispose_9(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn construct_locale(this: *mut Self) {
        (*this).has_value = false;
        construct_3(&raw mut (*this).value);
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn from_just_locale(ret: *mut Locale, this: *const Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        construct_copy(ret, &raw const (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_value_locale(this: *mut Self, t: *const Locale) {
        (*this).has_value = true;
        construct_copy(&raw mut (*this).value, t);
    }
}

impl Maybe<UnicodeString> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { dispose_12(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_unicode_string(p1: NullMaybeType) -> Self {
        let mut this = Self { has_value: false, value: rt::room!(UnicodeString) };
        UnicodeString::construct(&raw mut this.value);
        this
    }

    #[inline(always)]
    pub unsafe fn from_just_unicode_string(ret: *mut UnicodeString, this: *const Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        construct_copy_unicode_string(ret, &raw const (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_value_unicode_string(this: *mut Self, t: *const UnicodeString) {
        (*this).has_value = true;
        construct_copy_unicode_string(&raw mut (*this).value, t);
    }

    #[inline]
    pub unsafe fn construct_with_move_unicode_string(this: *mut Self, t: *mut UnicodeString) {
        (*this).has_value = true;
        construct_move_unicode_string(&raw mut (*this).value, t);
    }
}

impl Maybe<FormattedNumber> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { dispose_19(&raw mut (*this).value); }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn from_just_move_formatted_number(ret: *mut FormattedNumber, this: *mut Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        construct_move_formatted_number(ret, &raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_move_formatted_number(this: *mut Self, t: *mut FormattedNumber) {
        (*this).has_value = true;
        construct_move_formatted_number(&raw mut (*this).value, t);
    }
}

impl Maybe<FormattedNumberRange> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { dispose_29(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn from_just_move_formatted_number_range(ret: *mut FormattedNumberRange, this: *mut Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        construct_move_formatted_number_range(ret, &raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_move_formatted_number_range(this: *mut Self, t: *mut FormattedNumberRange) {
        (*this).has_value = true;
        construct_move_formatted_number_range(&raw mut (*this).value, t);
    }
}

impl Maybe<LocalizedNumberRangeFormatter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { dispose_28(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn from_just_localized_number_range_formatter(
        ret: *mut LocalizedNumberRangeFormatter,
        this: *const Self,
    ) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        construct_copy_localized_number_range_formatter(ret, &raw const (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_value_localized_number_range_formatter(
        this: *mut Self,
        t: *const LocalizedNumberRangeFormatter,
    ) {
        (*this).has_value = true;
        construct_copy_localized_number_range_formatter(&raw mut (*this).value, t);
    }
}

impl Maybe<pair<MeasureUnit, MeasureUnit>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        pair::<MeasureUnit, MeasureUnit>::destroy_measure_unit(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn from_just_measure_unit(ret: *mut pair<MeasureUnit, MeasureUnit>, this: *const Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        pair::<MeasureUnit, MeasureUnit>::construct_copy(ret, &raw const (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_value_measure_unit(this: *mut Self, t: *const pair<MeasureUnit, MeasureUnit>) {
        (*this).has_value = true;
        pair::<MeasureUnit, MeasureUnit>::construct_copy(&raw mut (*this).value, t);
    }
}

impl Maybe<string> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { has_value: (*other).has_value, value: string::new_move(&raw mut (*other).value) }
    }

    #[inline(always)]
    pub unsafe fn from_just_string_basic_string(ret: *mut string, this: *const Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        *ret = string::new_copy(&raw const (*this).value);
    }

    #[inline(always)]
    pub unsafe fn from_just_move_string(ret: *mut string, this: *mut Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        *ret = string::new_move(&raw mut (*this).value);
    }
}

impl Maybe<vector<UnicodeString, allocator<UnicodeString>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<UnicodeString, allocator<UnicodeString>>::destroy_unicode_string(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn from_just_unicode_string_vector(
        ret: *mut vector<UnicodeString, allocator<UnicodeString>>,
        this: *const Self,
    ) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        *ret = vector::<UnicodeString, allocator<UnicodeString>>::new_copy_unicode_string(&raw const (*this).value);
    }

    #[inline]
    pub unsafe fn with_value_unicode_string(t: *const vector<UnicodeString, allocator<UnicodeString>>) -> Self {
        Self { has_value: true, value: vector::<UnicodeString, allocator<UnicodeString>>::new_copy_unicode_string(t) }
    }
}

impl Maybe<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy_2(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn to_string(this: *const Self, out: *mut vector<string, allocator<string>>) -> bool {
        if Self::is_just_2(this) {
            vector::<string, allocator<string>>::assign_value_string_basic_string(out, &raw const (*this).value);
        }
        Self::is_just_2(this)
    }

    #[inline(always)]
    pub unsafe fn from_just_string_vector(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        *ret = vector::<string, allocator<string>>::new_copy_string_basic_string(&raw const (*this).value);
    }

    #[inline]
    pub unsafe fn with_value_string(t: *const vector<string, allocator<string>>) -> Self {
        Self { has_value: true, value: vector::<string, allocator<string>>::new_copy_string_basic_string(t) }
    }
}

impl Maybe<MakeType> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: MakeType::CHARACTER } }
}

impl Maybe<bool> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: false } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_bool(p1: NullMaybeType) -> Self { Self { has_value: false, value: false } }

    /// Short-hand for to_checked(), which doesn't return a value. To be used, where
    /// the actual value of the Maybe is not needed like Object::Set.
    #[inline(always)]
    pub unsafe fn check(self) {
        if !self.is_just() {
            from_just_is_nothing();
        }
    }

    #[inline(always)]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).is_just() == (*other).is_just()
            && (!(*this).is_just() || Self::from_just(this) == Self::from_just(other))
    }

    #[inline(always)]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }
}

impl Maybe<f64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0.0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_f64(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0.0 } }
}

impl Maybe<i32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_i32(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn to_i32(this: *const Self, out: *mut i32) -> bool {
        if (*this).is_just() {
            *out = (*this).value;
        }
        (*this).is_just()
    }
}

impl Maybe<isize> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_isize(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<optional<u32>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: optional::<u32>::new_2() } }
}

impl Maybe<DebugAsyncActionType> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: DebugAsyncActionType::DebugAwait } }
}

impl Maybe<DebugSymbolsType> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: DebugSymbolsType::SourceMap } }
}

impl Maybe<CaseFirst> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: CaseFirst::Undefined } }
}

impl Maybe<CurrencyDisplay> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: CurrencyDisplay::CODE } }
}

impl Maybe<CurrencySign> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: CurrencySign::STANDARD } }
}

impl Maybe<Sensitivity> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: Sensitivity::Base } }
}

impl Maybe<SignDisplay> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: SignDisplay::AUTO } }
}

impl Maybe<Style> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: Style::LONG } }
}

impl Maybe<js_number_format::Style> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: js_number_format::Style::DECIMAL } }
}

impl Maybe<Type> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: Type::Undefined } }
}

impl Maybe<UnitDisplay> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: UnitDisplay::SHORT } }
}

impl Maybe<Usage> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: Usage::SORT } }
}

impl Maybe<ComparisonResult> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: ComparisonResult::Equal } }
}

impl Maybe<ElementsKind> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: ElementsKind::PACKED_SMI_ELEMENTS } }
}

impl Maybe<FormatMatcherOption> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: FormatMatcherOption::BestFit } }
}

impl Maybe<InterceptorResult> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: InterceptorResult::False } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_interceptor_result(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: InterceptorResult::False }
    }
}

impl Maybe<CompactDisplay> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: CompactDisplay::SHORT } }
}

impl Maybe<MatcherOption> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: MatcherOption::BestFit } }
}

impl Maybe<IntlNotation> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: IntlNotation::STANDARD } }
}

impl Maybe<IntlRoundingMode> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: IntlRoundingMode::Ceil } }
}

impl Maybe<RoundingPriority> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: RoundingPriority::Auto } }
}

impl Maybe<TrailingZeroDisplay> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: TrailingZeroDisplay::Auto } }
}

impl Maybe<DateTimeStyle> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: DateTimeStyle::Undefined } }
}

impl Maybe<HourCycle> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: HourCycle::Undefined } }
}

impl Maybe<JSDisplayNamesFallback> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSDisplayNamesFallback::Code } }
}

impl Maybe<LanguageDisplay> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: LanguageDisplay::Dialect } }
}

impl Maybe<JSDisplayNamesStyle> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSDisplayNamesStyle::Long } }
}

impl Maybe<JSDurationFormatDisplay> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSDurationFormatDisplay::Auto } }
}

impl Maybe<FieldStyle> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: FieldStyle::Long } }
}

impl Maybe<JSDurationFormatStyle> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSDurationFormatStyle::Long } }
}

impl Maybe<JSListFormatStyle> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSListFormatStyle::LONG } }
}

impl Maybe<JSListFormatType> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSListFormatType::CONJUNCTION } }
}

impl Maybe<JSPluralRulesType> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSPluralRulesType::CARDINAL } }
}

impl Maybe<JSRelativeTimeFormatNumeric> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSRelativeTimeFormatNumeric::ALWAYS } }
}

impl Maybe<JSSegmenterGranularity> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: JSSegmenterGranularity::GRAPHEME } }
}

impl Maybe<ShouldThrow> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: ShouldThrow::DontThrow } }
}

impl Maybe<i8> {
    #[inline(always)]
    pub unsafe fn from_null_maybe_type_i8(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<optional<f64>> {
    #[inline(always)]
    pub unsafe fn from_null_maybe_type_f64_optional(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: optional::<f64>::new_f64() }
    }
}

impl Maybe<optional<isize>> {
    #[inline(always)]
    pub unsafe fn from_null_maybe_type_isize_optional(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: optional::<isize>::new_isize() }
    }
}

impl Maybe<u8> {
    #[inline(always)]
    pub unsafe fn from_null_maybe_type_u8(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<usize> {
    #[inline(always)]
    pub unsafe fn from_null_maybe_type_usize(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<UseGrouping> {
    #[inline(always)]
    pub unsafe fn from_null_maybe_type_use_grouping(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: UseGrouping::OFF }
    }
}

impl Maybe<TimeZone> {
    /// Converts this Maybe<> to a value of type T, moving out of it. If this
    /// Maybe<> is nothing (empty), |false| is returned and |out| is left
    /// untouched.
    #[inline(always)]
    pub unsafe fn move_to_time_zone(this: *mut Self, out: *mut TimeZone) -> bool {
        if Self::is_just_2(this) {
            *out = (*this).value;
        }
        Self::is_just_2(this)
    }
}

/// A simple Maybe type, representing an object which may or may not have a
/// value, see https://hackage.haskell.org/package/base/docs/Data-Maybe.html.
///
/// If an API method returns a Maybe<>, the API method can potentially fail
/// either because an exception is thrown, or because an exception is pending,
/// e.g. because a previous API call threw an exception that hasn't been caught
/// yet, or because a TerminateExecution exception was thrown. In that case, a
/// "Nothing" value is returned.
impl rt::Destroy for Maybe<Formattable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Formattable>) { Maybe::<Formattable>::destroy(this) }
}

impl rt::Destroy for Maybe<Locale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Locale>) { Maybe::<Locale>::destroy(this) }
}

impl rt::Destroy for Maybe<UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UnicodeString>) { Maybe::<UnicodeString>::destroy(this) }
}

impl rt::Destroy for Maybe<FormattedNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumber>) { Maybe::<FormattedNumber>::destroy(this) }
}

impl rt::Destroy for Maybe<FormattedNumberRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumberRange>) { Maybe::<FormattedNumberRange>::destroy(this) }
}

impl rt::Destroy for Maybe<LocalizedNumberRangeFormatter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<LocalizedNumberRangeFormatter>) {
        Maybe::<LocalizedNumberRangeFormatter>::destroy(this)
    }
}

impl rt::Destroy for Maybe<pair<MeasureUnit, MeasureUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<pair<MeasureUnit, MeasureUnit>>) {
        Maybe::<pair<MeasureUnit, MeasureUnit>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<string>) { Maybe::destroy_2(this) }
}

impl rt::Destroy for Maybe<unique_ptr<Duration, default_delete<Duration>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<Duration, default_delete<Duration>>>) {
        Maybe::<unique_ptr<Duration, default_delete<Duration>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<Instant, default_delete<Instant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<Instant, default_delete<Instant>>>) {
        Maybe::<unique_ptr<Instant, default_delete<Instant>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ParsedDate, default_delete<ParsedDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ParsedDate, default_delete<ParsedDate>>>) {
        Maybe::<unique_ptr<ParsedDate, default_delete<ParsedDate>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>) {
        Maybe::<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>) {
        Maybe::<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>>) {
        Maybe::<unique_ptr<PlainDate, default_delete<PlainDate>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>) {
        Maybe::<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>) {
        Maybe::<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainTime, default_delete<PlainTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainTime, default_delete<PlainTime>>>) {
        Maybe::<unique_ptr<PlainTime, default_delete<PlainTime>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>) {
        Maybe::<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>) {
        Maybe::<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<vector<UnicodeString, allocator<UnicodeString>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector<UnicodeString, allocator<UnicodeString>>>) {
        Maybe::<vector<UnicodeString, allocator<UnicodeString>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<vector<string, allocator<string>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector<string, allocator<string>>>) {
        Maybe::<vector<string, allocator<string>>>::destroy(this)
    }
}

impl rt::Destroy for Maybe<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector<u8, allocator<u8>>>) { Maybe::destroy_2(this) }
}

impl rt::Destroy for Maybe<OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<OwnedRelativeTo>) { Maybe::destroy_2(this) }
}

impl rt::Destroy for Maybe<GCOptions> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<GCOptions>) { Maybe::destroy_2(this) }
}

impl rt::Destroy for Maybe<CppGCManagedPtr<PlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CppGCManagedPtr<PlainTime>>) { Maybe::destroy_2(this) }
}

impl rt::Destroy for Maybe<ResolvedLocale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<ResolvedLocale>) { Maybe::destroy_2(this) }
}

impl rt::Destroy for Maybe<CombinedRecord> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CombinedRecord>) { Maybe::destroy_2(this) }
}

impl rt::Destroy for Maybe<RelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<RelativeTo>) { Maybe::destroy_2(this) }
}

#[inline]
pub unsafe fn nothing_make_type() -> Maybe<MakeType> { Maybe::<MakeType>::new() }

#[inline]
pub unsafe fn nothing_bool() -> Maybe<bool> { Maybe::<bool>::new() }

#[inline]
pub unsafe fn nothing_f64() -> Maybe<f64> { Maybe::<f64>::new() }

#[inline]
pub unsafe fn nothing_i32() -> Maybe<i32> { Maybe::<i32>::new() }

#[inline]
pub unsafe fn nothing_isize() -> Maybe<isize> { Maybe::<isize>::new() }

#[inline]
pub unsafe fn nothing_unit_value() -> Maybe<optional<u32>> { Maybe::<optional<u32>>::new() }

#[inline]
pub unsafe fn nothing_debug_async_action_type() -> Maybe<DebugAsyncActionType> { Maybe::<DebugAsyncActionType>::new() }

#[inline]
pub unsafe fn nothing_case_first() -> Maybe<CaseFirst> { Maybe::<CaseFirst>::new() }

#[inline]
pub unsafe fn nothing_currency_display() -> Maybe<CurrencyDisplay> { Maybe::<CurrencyDisplay>::new() }

#[inline]
pub unsafe fn nothing_currency_sign() -> Maybe<CurrencySign> { Maybe::<CurrencySign>::new() }

#[inline]
pub unsafe fn nothing_sensitivity() -> Maybe<Sensitivity> { Maybe::<Sensitivity>::new() }

#[inline]
pub unsafe fn nothing_sign_display() -> Maybe<SignDisplay> { Maybe::<SignDisplay>::new() }

#[inline]
pub unsafe fn nothing_style() -> Maybe<Style> { Maybe::<Style>::new() }

#[inline]
pub unsafe fn nothing_style_2() -> Maybe<js_number_format::Style> { Maybe::<js_number_format::Style>::new() }

#[inline]
pub unsafe fn nothing_type() -> Maybe<Type> { Maybe::<Type>::new() }

#[inline]
pub unsafe fn nothing_unit_display() -> Maybe<UnitDisplay> { Maybe::<UnitDisplay>::new() }

#[inline]
pub unsafe fn nothing_usage() -> Maybe<Usage> { Maybe::<Usage>::new() }

#[inline]
pub unsafe fn nothing_comparison_result() -> Maybe<ComparisonResult> { Maybe::<ComparisonResult>::new() }

#[inline]
pub unsafe fn nothing_elements_kind() -> Maybe<ElementsKind> { Maybe::<ElementsKind>::new() }

#[inline]
pub unsafe fn nothing_format_matcher_option() -> Maybe<FormatMatcherOption> { Maybe::<FormatMatcherOption>::new() }

#[inline]
pub unsafe fn nothing_interceptor_result() -> Maybe<InterceptorResult> { Maybe::<InterceptorResult>::new() }

#[inline]
pub unsafe fn nothing_compact_display() -> Maybe<CompactDisplay> { Maybe::<CompactDisplay>::new() }

#[inline]
pub unsafe fn nothing_matcher_option() -> Maybe<MatcherOption> { Maybe::<MatcherOption>::new() }

#[inline]
pub unsafe fn nothing_intl_notation() -> Maybe<IntlNotation> { Maybe::<IntlNotation>::new() }

#[inline]
pub unsafe fn nothing_rounding_mode() -> Maybe<IntlRoundingMode> { Maybe::<IntlRoundingMode>::new() }

#[inline]
pub unsafe fn nothing_rounding_priority() -> Maybe<RoundingPriority> { Maybe::<RoundingPriority>::new() }

#[inline]
pub unsafe fn nothing_trailing_zero_display() -> Maybe<TrailingZeroDisplay> { Maybe::<TrailingZeroDisplay>::new() }

#[inline]
pub unsafe fn nothing_date_time_style() -> Maybe<DateTimeStyle> { Maybe::<DateTimeStyle>::new() }

#[inline]
pub unsafe fn nothing_hour_cycle() -> Maybe<HourCycle> { Maybe::<HourCycle>::new() }

#[inline]
pub unsafe fn nothing_js_display_names_fallback() -> Maybe<JSDisplayNamesFallback> {
    Maybe::<JSDisplayNamesFallback>::new()
}

#[inline]
pub unsafe fn nothing_language_display() -> Maybe<LanguageDisplay> { Maybe::<LanguageDisplay>::new() }

#[inline]
pub unsafe fn nothing_js_display_names_style() -> Maybe<JSDisplayNamesStyle> { Maybe::<JSDisplayNamesStyle>::new() }

#[inline]
pub unsafe fn nothing_js_duration_format_display() -> Maybe<JSDurationFormatDisplay> {
    Maybe::<JSDurationFormatDisplay>::new()
}

#[inline]
pub unsafe fn nothing_field_style() -> Maybe<FieldStyle> { Maybe::<FieldStyle>::new() }

#[inline]
pub unsafe fn nothing_js_duration_format_style() -> Maybe<JSDurationFormatStyle> {
    Maybe::<JSDurationFormatStyle>::new()
}

#[inline]
pub unsafe fn nothing_js_list_format_style() -> Maybe<JSListFormatStyle> { Maybe::<JSListFormatStyle>::new() }

#[inline]
pub unsafe fn nothing_js_list_format_type() -> Maybe<JSListFormatType> { Maybe::<JSListFormatType>::new() }

#[inline]
pub unsafe fn nothing_js_plural_rules_type() -> Maybe<JSPluralRulesType> { Maybe::<JSPluralRulesType>::new() }

#[inline]
pub unsafe fn nothing_js_relative_time_format_numeric() -> Maybe<JSRelativeTimeFormatNumeric> {
    Maybe::<JSRelativeTimeFormatNumeric>::new()
}

#[inline]
pub unsafe fn nothing_js_segmenter_granularity() -> Maybe<JSSegmenterGranularity> {
    Maybe::<JSSegmenterGranularity>::new()
}

#[inline]
pub unsafe fn nothing_should_throw() -> Maybe<ShouldThrow> { Maybe::<ShouldThrow>::new() }

#[inline]
pub unsafe fn just_unicode_string(
    ret: *mut Maybe<vector<UnicodeString, allocator<UnicodeString>>>,
    t: *const vector<UnicodeString, allocator<UnicodeString>>,
) {
    *ret = Maybe::<vector<UnicodeString, allocator<UnicodeString>>>::with_value_unicode_string(t);
}

#[inline]
pub unsafe fn just_string(
    ret: *mut Maybe<vector<string, allocator<string>>>,
    t: *const vector<string, allocator<string>>,
) {
    *ret = Maybe::<vector<string, allocator<string>>>::with_value_string(t);
}
