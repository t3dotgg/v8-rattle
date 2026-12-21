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
use crate::lib::optional::{optional_2, optional_3};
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::PartialDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::PartialZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::Unit;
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
use rt::{Place as _, Ptr, Text as _};

impl Maybe<Formattable> {
    #[inline]
    pub unsafe fn destroy(&self) { dispose_18(self.value.p().raw()); }

    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type(&self, p1: NullMaybeType) {
        self.m().has_value = false;
        construct_5(self.value.p().raw());
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), |false| is returned and |out| is left untouched.
    #[inline(always)]
    pub unsafe fn to_formattable(&self, out: Ptr<Formattable>) -> bool {
        if self.is_just_2() {
            assign_formattable(out.raw(), self.value.p().raw());
        }
        self.is_just_2()
    }

    #[inline]
    pub unsafe fn construct_with_value_formattable(&self, t: Ptr<Formattable>) {
        self.m().has_value = true;
        construct_copy_formattable(self.value.p().raw(), t.raw());
    }

    #[inline]
    pub unsafe fn construct_with_move(&self, t: Ptr<Formattable>) {
        self.m().has_value = true;
        construct_copy_formattable(self.value.p().raw(), t.raw());
    }
}

impl Maybe<Locale> {
    #[inline]
    pub unsafe fn destroy(&self) { dispose_9(self.value.p().raw()); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().has_value = false;
        construct_3(self.value.p().raw());
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn from_just_locale(&self, ret: Ptr<Locale>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        construct_copy(ret.raw(), self.value.p().raw());
    }

    #[inline]
    pub unsafe fn construct_with_value_locale(&self, t: Ptr<Locale>) {
        self.m().has_value = true;
        construct_copy(self.value.p().raw(), t.raw());
    }
}

impl Maybe<UnicodeString> {
    #[inline]
    pub unsafe fn destroy(&self) { dispose_12(self.value.p().raw()); }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_unicode_string(p1: NullMaybeType) -> Self {
        let this = Self { has_value: false, value: rt::room!(UnicodeString) };
        this.value.construct();
        this
    }

    #[inline(always)]
    pub unsafe fn from_just_unicode_string(&self, ret: Ptr<UnicodeString>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        construct_copy_unicode_string(ret.raw(), self.value.p().raw());
    }

    #[inline]
    pub unsafe fn construct_with_value_unicode_string(&self, t: Ptr<UnicodeString>) {
        self.m().has_value = true;
        construct_copy_unicode_string(self.value.p().raw(), t.raw());
    }

    #[inline]
    pub unsafe fn construct_with_move(&self, t: Ptr<UnicodeString>) {
        self.m().has_value = true;
        construct_move_unicode_string(self.value.p().raw(), t.raw());
    }
}

impl Maybe<FormattedNumber> {
    #[inline]
    pub unsafe fn destroy(&self) { dispose_19(self.value.p().raw()); }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn from_just_move_formatted_number(&self, ret: Ptr<FormattedNumber>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        construct_move_formatted_number(ret.raw(), self.value.p().raw());
    }

    #[inline]
    pub unsafe fn construct_with_move(&self, t: Ptr<FormattedNumber>) {
        self.m().has_value = true;
        construct_move_formatted_number(self.value.p().raw(), t.raw());
    }
}

impl Maybe<FormattedNumberRange> {
    #[inline]
    pub unsafe fn destroy(&self) { dispose_29(self.value.p().raw()); }

    #[inline(always)]
    pub unsafe fn from_just_move_formatted_number_range(&self, ret: Ptr<FormattedNumberRange>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        construct_move_formatted_number_range(ret.raw(), self.value.p().raw());
    }

    #[inline]
    pub unsafe fn construct_with_move(&self, t: Ptr<FormattedNumberRange>) {
        self.m().has_value = true;
        construct_move_formatted_number_range(self.value.p().raw(), t.raw());
    }
}

impl Maybe<LocalizedNumberRangeFormatter> {
    #[inline]
    pub unsafe fn destroy(&self) { dispose_28(self.value.p().raw()); }

    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type(&self, p1: NullMaybeType) {
        self.m().has_value = false;
        self.value.construct();
    }

    #[inline(always)]
    pub unsafe fn from_just_localized_number_range_formatter(&self, ret: Ptr<LocalizedNumberRangeFormatter>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        construct_copy_localized_number_range_formatter(ret.raw(), self.value.p().raw());
    }

    #[inline]
    pub unsafe fn construct_with_value_localized_number_range_formatter(&self, t: Ptr<LocalizedNumberRangeFormatter>) {
        self.m().has_value = true;
        construct_copy_localized_number_range_formatter(self.value.p().raw(), t.raw());
    }
}

impl Maybe<pair<MeasureUnit, MeasureUnit>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().has_value = false;
        self.value.construct();
    }

    #[inline(always)]
    pub unsafe fn from_just_measure_unit(&self, ret: Ptr<pair<MeasureUnit, MeasureUnit>>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        ret.construct_copy(self.value.p());
    }

    #[inline]
    pub unsafe fn construct_with_value_measure_unit(&self, t: Ptr<pair<MeasureUnit, MeasureUnit>>) {
        self.m().has_value = true;
        self.value.construct_copy(t);
    }
}

impl Maybe<string> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { has_value: other.has_value, value: string::new_move(other.value.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline(always)]
    pub unsafe fn to_string_basic_string(&self, out: Ptr<string>) -> bool {
        if self.is_just_2() {
            out.assign_str_str_2(self.value.p());
        }
        self.is_just_2()
    }

    /// Converts this Maybe<> to a value of type T, moving out of it. If this
    /// Maybe<> is nothing (empty), |false| is returned and |out| is left
    /// untouched.
    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<string>) -> bool {
        if self.is_just_2() {
            out.assign_move(self.value.p());
        }
        self.is_just_2()
    }

    #[inline(always)]
    pub unsafe fn from_just_string_basic_string(&self, ret: Ptr<string>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        *ret.m() = string::new_copy(self.value.p());
    }

    #[inline(always)]
    pub unsafe fn from_just_move_string(&self, ret: Ptr<string>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        *ret.m() = string::new_move(self.value.p());
    }

    #[inline]
    pub unsafe fn with_value_string_basic_string(t: Ptr<string>) -> Self {
        Self { has_value: true, value: string::new_copy(t) }
    }
}

impl Maybe<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn destroy_u8(&self) { self.value.destroy(); }

    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<vector<u8, allocator<u8>>>) -> bool {
        if self.is_just_2() {
            out.assign_move(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<OwnedRelativeTo> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<OwnedRelativeTo>) -> bool {
        if self.is_just_2() {
            out.assign_move(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<GCOptions> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline(always)]
    pub unsafe fn to_gc_options(&self, out: Ptr<GCOptions>) -> bool {
        if self.is_just_2() {
            out.assign(self.value.p());
        }
        self.is_just_2()
    }

    #[inline]
    pub unsafe fn with_value_gc_options(t: Ptr<GCOptions>) -> Self {
        Self { has_value: true, value: GCOptions::new_copy(t) }
    }
}

impl Maybe<CppGCManagedPtr<PlainTime>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<CppGCManagedPtr<PlainTime>>) -> bool {
        if self.is_just_2() {
            out.assign_move(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<ResolvedLocale> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().has_value = false;
        self.value.construct();
    }

    #[inline(always)]
    pub unsafe fn to_resolved_locale(&self, out: Ptr<ResolvedLocale>) -> bool {
        if self.is_just_2() {
            out.assign(self.value.p());
        }
        self.is_just_2()
    }

    #[inline]
    pub unsafe fn construct_with_move(&self, t: Ptr<ResolvedLocale>) {
        self.m().has_value = true;
        self.value.construct_move(t);
    }
}

impl Maybe<CombinedRecord> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type(&self, p1: NullMaybeType) {
        self.m().has_value = false;
        self.value.construct();
    }

    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<CombinedRecord>) -> bool {
        if self.is_just_2() {
            out.assign_move(self.value.p());
        }
        self.is_just_2()
    }

    #[inline]
    pub unsafe fn construct_with_move(&self, t: Ptr<CombinedRecord>) {
        self.m().has_value = true;
        self.value.construct_move(t);
    }
}

impl Maybe<RelativeTo> {
    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<RelativeTo>) -> bool {
        if self.is_just_2() {
            out.assign_move(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<MakeType> {
    #[inline]
    pub unsafe fn new_make_type() -> Self { Self { has_value: false, value: MakeType::CHARACTER } }
}

impl Maybe<bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { has_value: false, value: false } }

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
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.is_just() == other.is_just() && (!self.is_just() || self.from_just() == other.from_just())
    }

    #[inline(always)]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }
}

impl Maybe<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self { Self { has_value: false, value: 0.0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_f64(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0.0 } }
}

impl Maybe<i32> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_i32(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<isize> {
    #[inline]
    pub unsafe fn new_isize() -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_isize(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<DebugAsyncActionType> {
    #[inline]
    pub unsafe fn new_debug_async_action_type() -> Self {
        Self { has_value: false, value: DebugAsyncActionType::DebugAwait }
    }
}

impl Maybe<DebugSymbolsType> {
    #[inline]
    pub unsafe fn new_debug_symbols_type() -> Self { Self { has_value: false, value: DebugSymbolsType::SourceMap } }
}

impl Maybe<CaseFirst> {
    #[inline]
    pub unsafe fn new_case_first() -> Self { Self { has_value: false, value: CaseFirst::Undefined } }
}

impl Maybe<CurrencyDisplay> {
    #[inline]
    pub unsafe fn new_currency_display() -> Self { Self { has_value: false, value: CurrencyDisplay::CODE } }
}

impl Maybe<CurrencySign> {
    #[inline]
    pub unsafe fn new_currency_sign() -> Self { Self { has_value: false, value: CurrencySign::STANDARD } }
}

impl Maybe<Sensitivity> {
    #[inline]
    pub unsafe fn new_sensitivity() -> Self { Self { has_value: false, value: Sensitivity::Base } }
}

impl Maybe<SignDisplay> {
    #[inline]
    pub unsafe fn new_sign_display() -> Self { Self { has_value: false, value: SignDisplay::AUTO } }
}

impl Maybe<Style> {
    #[inline]
    pub unsafe fn new_style() -> Self { Self { has_value: false, value: Style::LONG } }
}

impl Maybe<js_number_format::Style> {
    #[inline]
    pub unsafe fn new_style() -> Self { Self { has_value: false, value: js_number_format::Style::DECIMAL } }
}

impl Maybe<Type> {
    #[inline]
    pub unsafe fn new_type() -> Self { Self { has_value: false, value: Type::Undefined } }
}

impl Maybe<UnitDisplay> {
    #[inline]
    pub unsafe fn new_unit_display() -> Self { Self { has_value: false, value: UnitDisplay::SHORT } }
}

impl Maybe<Usage> {
    #[inline]
    pub unsafe fn new_usage() -> Self { Self { has_value: false, value: Usage::SORT } }
}

impl Maybe<ComparisonResult> {
    #[inline]
    pub unsafe fn new_comparison_result() -> Self { Self { has_value: false, value: ComparisonResult::Equal } }
}

impl Maybe<ElementsKind> {
    #[inline]
    pub unsafe fn new_elements_kind() -> Self { Self { has_value: false, value: ElementsKind::PACKED_SMI_ELEMENTS } }
}

impl Maybe<FormatMatcherOption> {
    #[inline]
    pub unsafe fn new_format_matcher_option() -> Self { Self { has_value: false, value: FormatMatcherOption::BestFit } }
}

impl Maybe<InterceptorResult> {
    #[inline]
    pub unsafe fn new_interceptor_result() -> Self { Self { has_value: false, value: InterceptorResult::False } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_interceptor_result(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: InterceptorResult::False }
    }
}

impl Maybe<CompactDisplay> {
    #[inline]
    pub unsafe fn new_compact_display() -> Self { Self { has_value: false, value: CompactDisplay::SHORT } }
}

impl Maybe<MatcherOption> {
    #[inline]
    pub unsafe fn new_matcher_option() -> Self { Self { has_value: false, value: MatcherOption::BestFit } }
}

impl Maybe<IntlNotation> {
    #[inline]
    pub unsafe fn new_intl_notation() -> Self { Self { has_value: false, value: IntlNotation::STANDARD } }
}

impl Maybe<IntlRoundingMode> {
    #[inline]
    pub unsafe fn new_rounding_mode() -> Self { Self { has_value: false, value: IntlRoundingMode::Ceil } }
}

impl Maybe<RoundingPriority> {
    #[inline]
    pub unsafe fn new_rounding_priority() -> Self { Self { has_value: false, value: RoundingPriority::Auto } }
}

impl Maybe<TrailingZeroDisplay> {
    #[inline]
    pub unsafe fn new_trailing_zero_display() -> Self { Self { has_value: false, value: TrailingZeroDisplay::Auto } }
}

impl Maybe<DateTimeStyle> {
    #[inline]
    pub unsafe fn new_date_time_style() -> Self { Self { has_value: false, value: DateTimeStyle::Undefined } }
}

impl Maybe<HourCycle> {
    #[inline]
    pub unsafe fn new_hour_cycle() -> Self { Self { has_value: false, value: HourCycle::Undefined } }
}

impl Maybe<JSDisplayNamesFallback> {
    #[inline]
    pub unsafe fn new_js_display_names_fallback() -> Self {
        Self { has_value: false, value: JSDisplayNamesFallback::Code }
    }
}

impl Maybe<LanguageDisplay> {
    #[inline]
    pub unsafe fn new_language_display() -> Self { Self { has_value: false, value: LanguageDisplay::Dialect } }
}

impl Maybe<JSDisplayNamesStyle> {
    #[inline]
    pub unsafe fn new_js_display_names_style() -> Self { Self { has_value: false, value: JSDisplayNamesStyle::Long } }
}

impl Maybe<JSDurationFormatDisplay> {
    #[inline]
    pub unsafe fn new_js_duration_format_display() -> Self {
        Self { has_value: false, value: JSDurationFormatDisplay::Auto }
    }
}

impl Maybe<FieldStyle> {
    #[inline]
    pub unsafe fn new_field_style() -> Self { Self { has_value: false, value: FieldStyle::Long } }
}

impl Maybe<JSDurationFormatStyle> {
    #[inline]
    pub unsafe fn new_js_duration_format_style() -> Self {
        Self { has_value: false, value: JSDurationFormatStyle::Long }
    }
}

impl Maybe<JSListFormatStyle> {
    #[inline]
    pub unsafe fn new_js_list_format_style() -> Self { Self { has_value: false, value: JSListFormatStyle::LONG } }
}

impl Maybe<JSListFormatType> {
    #[inline]
    pub unsafe fn new_js_list_format_type() -> Self { Self { has_value: false, value: JSListFormatType::CONJUNCTION } }
}

impl Maybe<JSPluralRulesType> {
    #[inline]
    pub unsafe fn new_js_plural_rules_type() -> Self { Self { has_value: false, value: JSPluralRulesType::CARDINAL } }
}

impl Maybe<JSRelativeTimeFormatNumeric> {
    #[inline]
    pub unsafe fn new_js_relative_time_format_numeric() -> Self {
        Self { has_value: false, value: JSRelativeTimeFormatNumeric::ALWAYS }
    }
}

impl Maybe<JSSegmenterGranularity> {
    #[inline]
    pub unsafe fn new_js_segmenter_granularity() -> Self {
        Self { has_value: false, value: JSSegmenterGranularity::GRAPHEME }
    }
}

impl Maybe<ShouldThrow> {
    #[inline]
    pub unsafe fn new_should_throw() -> Self { Self { has_value: false, value: ShouldThrow::DontThrow } }
}

impl Maybe<i8> {
    #[inline(always)]
    pub unsafe fn from_null_maybe_type_i8(p1: NullMaybeType) -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<PartialDuration> {
    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type(&self, p1: NullMaybeType) {
        self.m().has_value = false;
        self.value.construct();
    }
}

impl Maybe<PartialZonedDateTime> {
    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type(&self, p1: NullMaybeType) {
        self.m().has_value = false;
        self.value.construct();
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

impl Maybe<optional_2<u32>> {
    #[inline(always)]
    pub unsafe fn to_unit_value(&self, out: Ptr<optional_2<u32>>) -> bool {
        if self.is_just() {
            out.assign_optional(self.value.p());
        }
        self.is_just()
    }
}

impl Maybe<optional_3<Unit>> {
    #[inline(always)]
    pub unsafe fn to_unit(&self, out: Ptr<optional_3<Unit>>) -> bool {
        if self.is_just() {
            out.assign_optional(self.value.p());
        }
        self.is_just()
    }
}

impl Maybe<pair<usize, usize>> {
    #[inline(always)]
    pub unsafe fn to_base64_options(&self, out: Ptr<pair<usize, usize>>) -> bool {
        if self.is_just_2() {
            out.assign(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<vector<string, allocator<string>>> {
    #[inline(always)]
    pub unsafe fn to_string_vector(&self, out: Ptr<vector<string, allocator<string>>>) -> bool {
        if self.is_just_2() {
            out.assign_value_vector(self.value.p());
        }
        self.is_just_2()
    }

    #[inline(always)]
    pub unsafe fn from_just_string_vector(&self, ret: Ptr<vector<string, allocator<string>>>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        *ret.m() = vector::new_copy_vector(self.value.p());
    }

    #[inline]
    pub unsafe fn with_value_string_vector(t: Ptr<vector<string, allocator<string>>>) -> Self {
        Self { has_value: true, value: vector::new_copy_vector(t) }
    }
}

impl Maybe<PartialDate> {
    #[inline(always)]
    pub unsafe fn to_partial_date(&self, out: Ptr<PartialDate>) -> bool {
        if self.is_just_2() {
            out.assign(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<PartialDateTime> {
    #[inline(always)]
    pub unsafe fn to_partial_date_time(&self, out: Ptr<PartialDateTime>) -> bool {
        if self.is_just_2() {
            out.assign(self.value.p());
        }
        self.is_just_2()
    }
}

impl Maybe<TimeZone> {
    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<TimeZone>) -> bool {
        if self.is_just_2() {
            *out.m() = self.value;
        }
        self.is_just_2()
    }
}

impl Maybe<vector<UnicodeString, allocator<UnicodeString>>> {
    #[inline(always)]
    pub unsafe fn from_just_unicode_string_vector(&self, ret: Ptr<vector<UnicodeString, allocator<UnicodeString>>>) {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        *ret.m() = vector::new_copy_vector_4(self.value.p());
    }

    #[inline]
    pub unsafe fn with_value_unicode_string(t: Ptr<vector<UnicodeString, allocator<UnicodeString>>>) -> Self {
        Self { has_value: true, value: vector::new_copy_vector_4(t) }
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
    unsafe fn destroy(this: *mut Maybe<Formattable>) { Maybe::<Formattable>::destroy(&*this) }
}

impl rt::Destroy for Maybe<Locale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Locale>) { Maybe::<Locale>::destroy(&*this) }
}

impl rt::Destroy for Maybe<UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UnicodeString>) { Maybe::<UnicodeString>::destroy(&*this) }
}

impl rt::Destroy for Maybe<FormattedNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumber>) { Maybe::<FormattedNumber>::destroy(&*this) }
}

impl rt::Destroy for Maybe<FormattedNumberRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumberRange>) { Maybe::<FormattedNumberRange>::destroy(&*this) }
}

impl rt::Destroy for Maybe<LocalizedNumberRangeFormatter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<LocalizedNumberRangeFormatter>) {
        Maybe::<LocalizedNumberRangeFormatter>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<pair<MeasureUnit, MeasureUnit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<pair<MeasureUnit, MeasureUnit>>) {
        Maybe::<pair<MeasureUnit, MeasureUnit>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<string>) { Maybe::<string>::destroy(&*this) }
}

impl rt::Destroy for Maybe<unique_ptr<Duration, default_delete<Duration>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<Duration, default_delete<Duration>>>) {
        Maybe::<unique_ptr<Duration, default_delete<Duration>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<Instant, default_delete<Instant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<Instant, default_delete<Instant>>>) {
        Maybe::<unique_ptr<Instant, default_delete<Instant>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ParsedDate, default_delete<ParsedDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ParsedDate, default_delete<ParsedDate>>>) {
        Maybe::<unique_ptr<ParsedDate, default_delete<ParsedDate>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>) {
        Maybe::<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>) {
        Maybe::<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>>) {
        Maybe::<unique_ptr<PlainDate, default_delete<PlainDate>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>) {
        Maybe::<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>) {
        Maybe::<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainTime, default_delete<PlainTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainTime, default_delete<PlainTime>>>) {
        Maybe::<unique_ptr<PlainTime, default_delete<PlainTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>) {
        Maybe::<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>) {
        Maybe::<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<vector<UnicodeString, allocator<UnicodeString>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector<UnicodeString, allocator<UnicodeString>>>) {
        Maybe::<vector<UnicodeString, allocator<UnicodeString>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<vector<string, allocator<string>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector<string, allocator<string>>>) {
        Maybe::<vector<string, allocator<string>>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector<u8, allocator<u8>>>) {
        Maybe::<vector<u8, allocator<u8>>>::destroy_u8(&*this)
    }
}

impl rt::Destroy for Maybe<OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<OwnedRelativeTo>) { Maybe::<OwnedRelativeTo>::destroy(&*this) }
}

impl rt::Destroy for Maybe<GCOptions> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<GCOptions>) { Maybe::<GCOptions>::destroy(&*this) }
}

impl rt::Destroy for Maybe<CppGCManagedPtr<PlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CppGCManagedPtr<PlainTime>>) {
        Maybe::<CppGCManagedPtr<PlainTime>>::destroy(&*this)
    }
}

impl rt::Destroy for Maybe<ResolvedLocale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<ResolvedLocale>) { Maybe::<ResolvedLocale>::destroy(&*this) }
}

impl rt::Destroy for Maybe<CombinedRecord> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CombinedRecord>) { Maybe::<CombinedRecord>::destroy(&*this) }
}

impl rt::Destroy for Maybe<RelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<RelativeTo>) { Maybe::<RelativeTo>::destroy(&*this) }
}
