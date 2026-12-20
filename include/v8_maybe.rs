// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::imports::{
    ctor_Formattable_ref, ctor_FormattedNumberRange_ref, ctor_FormattedNumber_ref,
    ctor_LocalizedNumberRangeFormatter_ref, icu_78_ctor_Locale_ref_4c688, icu_78_ctor_UnicodeString_ref_6bcf6,
    icu_78_ctor_UnicodeString_ref_9c910, icu_78_ctor_d25a7, icu_78_ctor_d8abf, icu_78_dtor_64fab, icu_78_dtor_7fb41,
    icu_78_dtor_ea704, number_dtor_26296, number_dtor_86a19, number_dtor_d4274, op_assign_Formattable_ref,
};
use crate::include::v8_object::PropertyAttribute;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::temporal_rs_ArithmeticOverflow;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::temporal_rs_Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::temporal_rs_DisplayOffset;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::temporal_rs_DisplayTimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::temporal_rs_I128Nanoseconds;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::temporal_rs_OffsetDisambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::temporal_rs_PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::temporal_rs_PartialDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::temporal_rs_PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::temporal_rs_PartialTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::temporal_rs_PartialZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::temporal_rs_Precision;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::temporal_rs_RoundingMode;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::lib::third_party::simdutf::simdutf::{base64_options, last_chunk_handling_options};
use crate::src::api::api::FromJustIsNothing;
use crate::src::base::vector::{Vector_const_u16, Vector_const_u8};
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder_Value;
use crate::src::common::globals::{InterceptorResult, ShouldThrow};
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::js_context_specialization::OuterContext;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay,
    unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_ZonedDateTime,
};
use crate::src::copies::lib::__optional::optional::{optional_Unit, optional_Value, optional_f64, optional_isize};
use crate::src::copies::lib::__utility::pair::{pair_MeasureUnit_MeasureUnit, pair_base64_options_1346};
use crate::src::copies::lib::__vector::vector::{vector_UnicodeString, vector_u8};
use crate::src::copies::lib::span::span_const_u8;
use crate::src::debug::debug_interface::{PropertyDescriptor, WasmScript_DebugSymbols_Type};
use crate::src::debug::interface_types::DebugAsyncActionType;
use crate::src::extensions::gc_extension::GCOptions;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::intl_objects::{
    Intl_CompactDisplay, Intl_MatcherOption, Intl_Notation, Intl_NumberFormatDigitOptions, Intl_ResolvedLocale,
    Intl_RoundingMode, Intl_RoundingPriority, Intl_TrailingZeroDisplay,
};
use crate::src::objects::js_break_iterator::JSV8BreakIterator_New_Type;
use crate::src::objects::js_collator::{CaseFirst, Sensitivity, Usage};
use crate::src::objects::js_date_time_format::{
    DateTimeValueRecord, FormatMatcherOption, JSDateTimeFormat_DateTimeStyle, JSDateTimeFormat_HourCycle,
};
use crate::src::objects::js_display_names::{
    JSDisplayNames_Fallback, JSDisplayNames_LanguageDisplay, JSDisplayNames_Style, Type,
};
use crate::src::objects::js_duration_format::{
    DurationUnitOptions, JSDurationFormat_Display, JSDurationFormat_FieldStyle, JSDurationFormat_Style,
};
use crate::src::objects::js_list_format::{JSListFormat_Style, JSListFormat_Type};
use crate::src::objects::js_number_format::{
    CurrencyDisplay, CurrencySign, IntlMathematicalValue, SignDisplay, UnitDisplay, UseGrouping,
};
use crate::src::objects::js_plural_rules::JSPluralRules_Type;
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormat_Numeric, Style};
use crate::src::objects::js_segmenter::JSSegmenter_Granularity;
use crate::src::objects::js_temporal_helpers::{DurationRecord, TimeDurationRecord};
use crate::src::objects::js_temporal_objects::{CombinedRecord, RelativeTo, TimeRecord, ZDTOptions};
use crate::src::objects::managed::CppGCManaged_PlainTime_Ptr;
use crate::src::objects::objects::ComparisonResult;
use crate::src::objects::property_details::PropertyAttributes;
use crate::src::objects::value_serializer::SerializationTag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeType {
    pub _empty: u8,
}

pub const kNullMaybe: NullMaybeType = NullMaybeType { _empty: 0 };

// *
// A simple Maybe type, representing an object which may or may not have a
// value, see https://hackage.haskell.org/package/base/docs/Data-Maybe.html.
//
// If an API method returns a Maybe<>, the API method can potentially fail
// either because an exception is thrown, or because an exception is pending,
// e.g. because a previous API call threw an exception that hasn't been caught
// yet, or because a TerminateExecution exception was thrown. In that case, a
// "Nothing" value is returned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Type_9cb81 {
    pub has_value_: bool,
    pub value_: JSV8BreakIterator_New_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_bool {
    pub has_value_: bool,
    pub value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_f64 {
    pub has_value_: bool,
    pub value_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Formattable {
    pub has_value_: bool,
    pub value_: Formattable,
}

impl rt::Destroy for Maybe_Formattable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_Formattable) { Maybe_Formattable::dtor(this) }
}

impl Maybe_Formattable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { icu_78_dtor_ea704(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Locale {
    pub has_value_: bool,
    pub value_: Locale,
}

impl rt::Destroy for Maybe_Locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_Locale) { Maybe_Locale::dtor(this) }
}

impl Maybe_Locale {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { icu_78_dtor_64fab(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_UnicodeString {
    pub has_value_: bool,
    pub value_: UnicodeString,
}

impl rt::Destroy for Maybe_UnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_UnicodeString) { Maybe_UnicodeString::dtor(this) }
}

impl Maybe_UnicodeString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { icu_78_dtor_7fb41(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_FormattedNumber {
    pub has_value_: bool,
    pub value_: FormattedNumber,
}

impl rt::Destroy for Maybe_FormattedNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_FormattedNumber) { Maybe_FormattedNumber::dtor(this) }
}

impl Maybe_FormattedNumber {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { number_dtor_26296(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_FormattedNumberRange {
    pub has_value_: bool,
    pub value_: FormattedNumberRange,
}

impl rt::Destroy for Maybe_FormattedNumberRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_FormattedNumberRange) { Maybe_FormattedNumberRange::dtor(this) }
}

impl Maybe_FormattedNumberRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { number_dtor_86a19(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_LocalizedNumberRangeFormatter {
    pub has_value_: bool,
    pub value_: LocalizedNumberRangeFormatter,
}

impl rt::Destroy for Maybe_LocalizedNumberRangeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_LocalizedNumberRangeFormatter) {
        Maybe_LocalizedNumberRangeFormatter::dtor(this)
    }
}

impl Maybe_LocalizedNumberRangeFormatter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { number_dtor_d4274(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_i32 {
    pub has_value_: bool,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_isize {
    pub has_value_: bool,
    pub value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_i8 {
    pub has_value_: bool,
    pub value_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_base64_options {
    pub has_value_: bool,
    pub value_: base64_options,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_last_chunk_handling_options {
    pub has_value_: bool,
    pub value_: last_chunk_handling_options,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_optional_f64 {
    pub has_value_: bool,
    pub value_: optional_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_optional_isize {
    pub has_value_: bool,
    pub value_: optional_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_optional_Value {
    pub has_value_: bool,
    pub value_: optional_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_optional_Unit {
    pub has_value_: bool,
    pub value_: optional_Unit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_pair_MeasureUnit_MeasureUnit {
    pub has_value_: bool,
    pub value_: pair_MeasureUnit_MeasureUnit,
}

impl rt::Destroy for Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_pair_MeasureUnit_MeasureUnit) { Maybe_pair_MeasureUnit_MeasureUnit::dtor(this) }
}

impl Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { pair_MeasureUnit_MeasureUnit::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_ce25 {
    pub has_value_: bool,
    pub value_: pair_base64_options_1346,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_span_const_u8 {
    pub has_value_: bool,
    pub value_: span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_string {
    pub has_value_: bool,
    pub value_: string,
}

impl rt::Destroy for Maybe_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_string) { Maybe_string::dtor(this) }
}

impl Maybe_string {
    #[inline]
    pub unsafe fn ctor_Maybe_string_ref(this: *mut Self, p1: *mut Self) {
        (*this).has_value_ = (*p1).has_value_;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).value_, &raw mut (*p1).value_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_string_view {
    pub has_value_: bool,
    pub value_: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_Duration {
    pub has_value_: bool,
    pub value_: unique_ptr_Duration,
}

impl rt::Destroy for Maybe_unique_ptr_Duration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_Duration) { Maybe_unique_ptr_Duration::dtor(this) }
}

impl Maybe_unique_ptr_Duration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Duration::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_Instant {
    pub has_value_: bool,
    pub value_: unique_ptr_Instant,
}

impl rt::Destroy for Maybe_unique_ptr_Instant {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_Instant) { Maybe_unique_ptr_Instant::dtor(this) }
}

impl Maybe_unique_ptr_Instant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Instant::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_ParsedDate {
    pub has_value_: bool,
    pub value_: unique_ptr_ParsedDate,
}

impl rt::Destroy for Maybe_unique_ptr_ParsedDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_ParsedDate) { Maybe_unique_ptr_ParsedDate::dtor(this) }
}

impl Maybe_unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ParsedDate::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_ParsedDateTime {
    pub has_value_: bool,
    pub value_: unique_ptr_ParsedDateTime,
}

impl rt::Destroy for Maybe_unique_ptr_ParsedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_ParsedDateTime) { Maybe_unique_ptr_ParsedDateTime::dtor(this) }
}

impl Maybe_unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ParsedDateTime::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_ParsedZonedDateTime {
    pub has_value_: bool,
    pub value_: unique_ptr_ParsedZonedDateTime,
}

impl rt::Destroy for Maybe_unique_ptr_ParsedZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_ParsedZonedDateTime) {
        Maybe_unique_ptr_ParsedZonedDateTime::dtor(this)
    }
}

impl Maybe_unique_ptr_ParsedZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ParsedZonedDateTime::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_PlainDate {
    pub has_value_: bool,
    pub value_: unique_ptr_PlainDate,
}

impl rt::Destroy for Maybe_unique_ptr_PlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_PlainDate) { Maybe_unique_ptr_PlainDate::dtor(this) }
}

impl Maybe_unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainDate::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_PlainDateTime {
    pub has_value_: bool,
    pub value_: unique_ptr_PlainDateTime,
}

impl rt::Destroy for Maybe_unique_ptr_PlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_PlainDateTime) { Maybe_unique_ptr_PlainDateTime::dtor(this) }
}

impl Maybe_unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainDateTime::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_PlainMonthDay {
    pub has_value_: bool,
    pub value_: unique_ptr_PlainMonthDay,
}

impl rt::Destroy for Maybe_unique_ptr_PlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_PlainMonthDay) { Maybe_unique_ptr_PlainMonthDay::dtor(this) }
}

impl Maybe_unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainMonthDay::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_PlainTime {
    pub has_value_: bool,
    pub value_: unique_ptr_PlainTime,
}

impl rt::Destroy for Maybe_unique_ptr_PlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_PlainTime) { Maybe_unique_ptr_PlainTime::dtor(this) }
}

impl Maybe_unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainTime::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_PlainYearMonth {
    pub has_value_: bool,
    pub value_: unique_ptr_PlainYearMonth,
}

impl rt::Destroy for Maybe_unique_ptr_PlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_PlainYearMonth) { Maybe_unique_ptr_PlainYearMonth::dtor(this) }
}

impl Maybe_unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PlainYearMonth::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_unique_ptr_ZonedDateTime {
    pub has_value_: bool,
    pub value_: unique_ptr_ZonedDateTime,
}

impl rt::Destroy for Maybe_unique_ptr_ZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_unique_ptr_ZonedDateTime) { Maybe_unique_ptr_ZonedDateTime::dtor(this) }
}

impl Maybe_unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ZonedDateTime::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_vector_UnicodeString {
    pub has_value_: bool,
    pub value_: vector_UnicodeString,
}

impl rt::Destroy for Maybe_vector_UnicodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_vector_UnicodeString) { Maybe_vector_UnicodeString::dtor(this) }
}

impl Maybe_vector_UnicodeString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_UnicodeString::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_vector_string {
    pub has_value_: bool,
    pub value_: vector_string,
}

impl rt::Destroy for Maybe_vector_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_vector_string) { Maybe_vector_string::dtor(this) }
}

impl Maybe_vector_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_617c0(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_vector_u8 {
    pub has_value_: bool,
    pub value_: vector_u8,
}

impl rt::Destroy for Maybe_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_vector_u8) { Maybe_vector_u8::dtor(this) }
}

impl Maybe_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u8::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_AnyCalendarKind {
    pub has_value_: bool,
    pub value_: temporal_rs_AnyCalendarKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_ArithmeticOverflow {
    pub has_value_: bool,
    pub value_: temporal_rs_ArithmeticOverflow,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DifferenceSettings {
    pub has_value_: bool,
    pub value_: temporal_rs_DifferenceSettings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Disambiguation {
    pub has_value_: bool,
    pub value_: temporal_rs_Disambiguation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DisplayCalendar {
    pub has_value_: bool,
    pub value_: temporal_rs_DisplayCalendar,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DisplayOffset {
    pub has_value_: bool,
    pub value_: temporal_rs_DisplayOffset,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DisplayTimeZone {
    pub has_value_: bool,
    pub value_: temporal_rs_DisplayTimeZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_I128Nanoseconds {
    pub has_value_: bool,
    pub value_: temporal_rs_I128Nanoseconds,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_OffsetDisambiguation {
    pub has_value_: bool,
    pub value_: temporal_rs_OffsetDisambiguation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_OwnedRelativeTo {
    pub has_value_: bool,
    pub value_: temporal_rs_OwnedRelativeTo,
}

impl rt::Destroy for Maybe_OwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_OwnedRelativeTo) { Maybe_OwnedRelativeTo::dtor(this) }
}

impl Maybe_OwnedRelativeTo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { temporal_rs_OwnedRelativeTo::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PartialDate {
    pub has_value_: bool,
    pub value_: temporal_rs_PartialDate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PartialDateTime {
    pub has_value_: bool,
    pub value_: temporal_rs_PartialDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PartialDuration {
    pub has_value_: bool,
    pub value_: temporal_rs_PartialDuration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PartialTime {
    pub has_value_: bool,
    pub value_: temporal_rs_PartialTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PartialZonedDateTime {
    pub has_value_: bool,
    pub value_: temporal_rs_PartialZonedDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Precision {
    pub has_value_: bool,
    pub value_: temporal_rs_Precision,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_RoundingMode_cbc18 {
    pub has_value_: bool,
    pub value_: temporal_rs_RoundingMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_TimeZone {
    pub has_value_: bool,
    pub value_: temporal_rs_TimeZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_TransitionDirection {
    pub has_value_: bool,
    pub value_: temporal_rs_TransitionDirection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_u8_ptr {
    pub has_value_: bool,
    pub value_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_u8 {
    pub has_value_: bool,
    pub value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_u32 {
    pub has_value_: bool,
    pub value_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_usize {
    pub has_value_: bool,
    pub value_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PropertyAttribute {
    pub has_value_: bool,
    pub value_: PropertyAttribute,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Vector_const_u8 {
    pub has_value_: bool,
    pub value_: Vector_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Vector_const_u16 {
    pub has_value_: bool,
    pub value_: Vector_const_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DebugAsyncActionType {
    pub has_value_: bool,
    pub value_: DebugAsyncActionType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PropertyDescriptor {
    pub has_value_: bool,
    pub value_: PropertyDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Type_d86c1 {
    pub has_value_: bool,
    pub value_: WasmScript_DebugSymbols_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_CaseFirst {
    pub has_value_: bool,
    pub value_: CaseFirst,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_CurrencyDisplay {
    pub has_value_: bool,
    pub value_: CurrencyDisplay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_CurrencySign {
    pub has_value_: bool,
    pub value_: CurrencySign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DateTimeValueRecord {
    pub has_value_: bool,
    pub value_: DateTimeValueRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DurationUnitOptions {
    pub has_value_: bool,
    pub value_: DurationUnitOptions,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_GCOptions {
    pub has_value_: bool,
    pub value_: GCOptions,
}

impl rt::Destroy for Maybe_GCOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_GCOptions) { Maybe_GCOptions::dtor(this) }
}

impl Maybe_GCOptions {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCOptions::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Sensitivity {
    pub has_value_: bool,
    pub value_: Sensitivity,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_SignDisplay {
    pub has_value_: bool,
    pub value_: SignDisplay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Style_4ebe4 {
    pub has_value_: bool,
    pub value_: Style,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Style_09df2 {
    pub has_value_: bool,
    pub value_: crate::src::objects::js_number_format::Style,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Type_7f300 {
    pub has_value_: bool,
    pub value_: Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_UnitDisplay {
    pub has_value_: bool,
    pub value_: UnitDisplay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Usage {
    pub has_value_: bool,
    pub value_: Usage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_UseGrouping {
    pub has_value_: bool,
    pub value_: UseGrouping,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_ComparisonResult {
    pub has_value_: bool,
    pub value_: ComparisonResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Ptr {
    pub has_value_: bool,
    pub value_: CppGCManaged_PlainTime_Ptr,
}

impl rt::Destroy for Maybe_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_Ptr) { Maybe_Ptr::dtor(this) }
}

impl Maybe_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppGCManaged_PlainTime_Ptr::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_ElementsKind {
    pub has_value_: bool,
    pub value_: ElementsKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Value {
    pub has_value_: bool,
    pub value_: ExternalReferenceEncoder_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_FormatMatcherOption {
    pub has_value_: bool,
    pub value_: FormatMatcherOption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_InterceptorResult {
    pub has_value_: bool,
    pub value_: InterceptorResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_CompactDisplay {
    pub has_value_: bool,
    pub value_: Intl_CompactDisplay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_MatcherOption {
    pub has_value_: bool,
    pub value_: Intl_MatcherOption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Notation {
    pub has_value_: bool,
    pub value_: Intl_Notation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_NumberFormatDigitOptions {
    pub has_value_: bool,
    pub value_: Intl_NumberFormatDigitOptions,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_ResolvedLocale {
    pub has_value_: bool,
    pub value_: Intl_ResolvedLocale,
}

impl rt::Destroy for Maybe_ResolvedLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_ResolvedLocale) { Maybe_ResolvedLocale::dtor(this) }
}

impl Maybe_ResolvedLocale {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Intl_ResolvedLocale::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_RoundingMode_3f581 {
    pub has_value_: bool,
    pub value_: Intl_RoundingMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_RoundingPriority {
    pub has_value_: bool,
    pub value_: Intl_RoundingPriority,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_TrailingZeroDisplay {
    pub has_value_: bool,
    pub value_: Intl_TrailingZeroDisplay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_IntlMathematicalValue {
    pub has_value_: bool,
    pub value_: IntlMathematicalValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DateTimeStyle {
    pub has_value_: bool,
    pub value_: JSDateTimeFormat_DateTimeStyle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_HourCycle {
    pub has_value_: bool,
    pub value_: JSDateTimeFormat_HourCycle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Fallback {
    pub has_value_: bool,
    pub value_: JSDisplayNames_Fallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_LanguageDisplay {
    pub has_value_: bool,
    pub value_: JSDisplayNames_LanguageDisplay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Style_6c9a7 {
    pub has_value_: bool,
    pub value_: JSDisplayNames_Style,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Display {
    pub has_value_: bool,
    pub value_: JSDurationFormat_Display,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_FieldStyle {
    pub has_value_: bool,
    pub value_: JSDurationFormat_FieldStyle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Style_0ac02 {
    pub has_value_: bool,
    pub value_: JSDurationFormat_Style,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Style_93f63 {
    pub has_value_: bool,
    pub value_: JSListFormat_Style,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Type_a4402 {
    pub has_value_: bool,
    pub value_: JSListFormat_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_Maybe_Type_49f0e {
    pub has_value_: bool,
    pub value_: JSPluralRules_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Numeric {
    pub has_value_: bool,
    pub value_: JSRelativeTimeFormat_Numeric,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Granularity {
    pub has_value_: bool,
    pub value_: JSSegmenter_Granularity,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_PropertyAttributes {
    pub has_value_: bool,
    pub value_: PropertyAttributes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_SerializationTag {
    pub has_value_: bool,
    pub value_: SerializationTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_ShouldThrow {
    pub has_value_: bool,
    pub value_: ShouldThrow,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Node_ptr {
    pub has_value_: bool,
    pub value_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_OuterContext {
    pub has_value_: bool,
    pub value_: OuterContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_Variable {
    pub has_value_: bool,
    pub value_: Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_CombinedRecord {
    pub has_value_: bool,
    pub value_: CombinedRecord,
}

impl rt::Destroy for Maybe_CombinedRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_CombinedRecord) { Maybe_CombinedRecord::dtor(this) }
}

impl Maybe_CombinedRecord {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CombinedRecord::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_DurationRecord {
    pub has_value_: bool,
    pub value_: DurationRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_RelativeTo {
    pub has_value_: bool,
    pub value_: RelativeTo,
}

impl rt::Destroy for Maybe_RelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_RelativeTo) { Maybe_RelativeTo::dtor(this) }
}

impl Maybe_RelativeTo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RelativeTo::dtor(&raw mut (*this).value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_TimeDurationRecord {
    pub has_value_: bool,
    pub value_: TimeDurationRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_TimeRecord {
    pub has_value_: bool,
    pub value_: TimeRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_ZDTOptions {
    pub has_value_: bool,
    pub value_: ZDTOptions,
}

impl v8_Maybe_Type_9cb81 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: false } }
}

impl Maybe_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0.0 } }
}

impl Maybe_Locale {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).has_value_ = false;
        icu_78_ctor_d8abf(&raw mut (*this).value_);
    }
}

impl Maybe_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_base64_options {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_last_chunk_handling_options {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_optional_Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: optional_Value::new() } }
}

impl Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).has_value_ = false;
        pair_MeasureUnit_MeasureUnit::ctor_6fae(&raw mut (*this).value_);
    }
}

impl Maybe_ce25 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: pair_base64_options_1346::new_cbb7() } }
}

impl Maybe_span_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: span_const_u8::new() } }
}

impl Maybe_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).has_value_ = false;
        string::ctor(&raw mut (*this).value_);
    }
}

impl Maybe_string_view {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: string_view::__Cr_new_41bb1() } }
}

impl Maybe_vector_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: vector_string::__Cr_new_5aa64() } }
}

impl Maybe_vector_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: vector_u8::new() } }
}

impl Maybe_ArithmeticOverflow {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_ArithmeticOverflow::new() } }
}

impl Maybe_Disambiguation {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_Disambiguation::new() } }
}

impl Maybe_DisplayCalendar {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_DisplayCalendar::new() } }
}

impl Maybe_DisplayOffset {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_DisplayOffset::new() } }
}

impl Maybe_DisplayTimeZone {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_DisplayTimeZone::new() } }
}

impl Maybe_OffsetDisambiguation {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_OffsetDisambiguation::new() } }
}

impl v8_Maybe_RoundingMode_cbc18 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_RoundingMode::new() } }
}

impl Maybe_TransitionDirection {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: temporal_rs_TransitionDirection::new() } }
}

impl Maybe_u8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: std::ptr::null_mut::<u8>() } }
}

impl Maybe_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_PropertyAttribute {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Vector_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: Vector_const_u8::new() } }
}

impl Maybe_Vector_const_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: Vector_const_u16::new() } }
}

impl Maybe_DebugAsyncActionType {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: PropertyDescriptor::new() } }
}

impl v8_Maybe_Type_d86c1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_CaseFirst {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_CurrencyDisplay {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_CurrencySign {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_GCOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).has_value_ = false;
        GCOptions::ctor(&raw mut (*this).value_);
    }
}

impl Maybe_Sensitivity {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_SignDisplay {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Style_4ebe4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Style_09df2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Type_7f300 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_UnitDisplay {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Usage {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_ComparisonResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_ElementsKind {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: ExternalReferenceEncoder_Value::new() } }
}

impl Maybe_FormatMatcherOption {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_InterceptorResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_CompactDisplay {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_MatcherOption {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Notation {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_NumberFormatDigitOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: rt::zeroed!(Intl_NumberFormatDigitOptions) } }
}

impl Maybe_ResolvedLocale {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).has_value_ = false;
        Intl_ResolvedLocale::ctor(&raw mut (*this).value_);
    }
}

impl v8_Maybe_RoundingMode_3f581 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_RoundingPriority {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_TrailingZeroDisplay {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_IntlMathematicalValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: IntlMathematicalValue::new() } }
}

impl Maybe_DateTimeStyle {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_HourCycle {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Fallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_LanguageDisplay {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Style_6c9a7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Display {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_FieldStyle {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Style_0ac02 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Style_93f63 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Type_a4402 {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl v8_Maybe_Type_49f0e {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Numeric {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Granularity {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_PropertyAttributes {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_SerializationTag {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_ShouldThrow {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: std::ptr::null_mut::<Node>() } }
}

impl Maybe_OuterContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: OuterContext::new() } }
}

impl Maybe_Variable {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: Variable::new() } }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: false } }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0.0 } }
}

impl Maybe_Formattable {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        icu_78_ctor_d25a7(&raw mut (*this).value_);
    }
}

impl Maybe_UnicodeString {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        let mut this = Self { has_value_: false, value_: rt::room!(UnicodeString) };
        UnicodeString::ctor(&raw mut this.value_);
        this
    }
}

impl Maybe_FormattedNumber {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: FormattedNumber::new() } }
}

impl Maybe_FormattedNumberRange {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: FormattedNumberRange::new() } }
}

impl Maybe_LocalizedNumberRangeFormatter {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        LocalizedNumberRangeFormatter::ctor(&raw mut (*this).value_);
    }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_i8 {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_optional_f64 {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: optional_f64::new() } }
}

impl Maybe_optional_isize {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: optional_isize::new() } }
}

impl Maybe_optional_Unit {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: optional_Unit::new() } }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn ctor_NullMaybeType(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        string::ctor(&raw mut (*this).value_);
    }
}

impl Maybe_unique_ptr_Duration {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_Duration::new_default_delete_Duration_0() }
    }
}

impl Maybe_unique_ptr_Instant {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_Instant::new_default_delete_Instant_0() }
    }
}

impl Maybe_unique_ptr_ParsedDate {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_ParsedDate::new_default_delete_ParsedDate_0() }
    }
}

impl Maybe_unique_ptr_ParsedDateTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_ParsedDateTime::new_default_delete_ParsedDateTime_0() }
    }
}

impl Maybe_unique_ptr_ParsedZonedDateTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_ParsedZonedDateTime::new_b343() }
    }
}

impl Maybe_unique_ptr_PlainDate {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_PlainDate::new_default_delete_PlainDate_0() }
    }
}

impl Maybe_unique_ptr_PlainDateTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0() }
    }
}

impl Maybe_unique_ptr_PlainMonthDay {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_PlainMonthDay::new_default_delete_PlainMonthDay_0() }
    }
}

impl Maybe_unique_ptr_PlainTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_PlainTime::new_default_delete_PlainTime_0() }
    }
}

impl Maybe_unique_ptr_PlainYearMonth {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0() }
    }
}

impl Maybe_unique_ptr_ZonedDateTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0() }
    }
}

impl Maybe_vector_string {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: vector_string::__Cr_new_5aa64() }
    }
}

impl Maybe_AnyCalendarKind {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_AnyCalendarKind::new() }
    }
}

impl Maybe_ArithmeticOverflow {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_ArithmeticOverflow::new() }
    }
}

impl Maybe_DifferenceSettings {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_DifferenceSettings::new() }
    }
}

impl Maybe_Disambiguation {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_Disambiguation::new() }
    }
}

impl Maybe_I128Nanoseconds {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: rt::room!(temporal_rs_I128Nanoseconds) }
    }
}

impl Maybe_OffsetDisambiguation {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_OffsetDisambiguation::new() }
    }
}

impl Maybe_OwnedRelativeTo {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_OwnedRelativeTo::new() }
    }
}

impl Maybe_PartialDate {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: temporal_rs_PartialDate::new() } }
}

impl Maybe_PartialDateTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_PartialDateTime::new() }
    }
}

impl Maybe_PartialDuration {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        temporal_rs_PartialDuration::ctor(&raw mut (*this).value_);
    }
}

impl Maybe_PartialTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: temporal_rs_PartialTime::new() } }
}

impl Maybe_PartialZonedDateTime {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        temporal_rs_PartialZonedDateTime::ctor(&raw mut (*this).value_);
    }
}

impl Maybe_Precision {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: temporal_rs_Precision::new() } }
}

impl Maybe_TimeZone {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: rt::room!(temporal_rs_TimeZone) }
    }
}

impl Maybe_TransitionDirection {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_TransitionDirection::new() }
    }
}

impl Maybe_u8 {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_usize {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_DateTimeValueRecord {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: rt::room!(DateTimeValueRecord) } }
}

impl Maybe_DurationUnitOptions {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: rt::room!(DurationUnitOptions) } }
}

impl Maybe_UseGrouping {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_Ptr {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: CppGCManaged_PlainTime_Ptr::new() }
    }
}

impl Maybe_InterceptorResult {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_NumberFormatDigitOptions {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: rt::room!(Intl_NumberFormatDigitOptions) }
    }
}

impl Maybe_IntlMathematicalValue {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: IntlMathematicalValue::new() }
    }
}

impl Maybe_PropertyAttributes {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe_CombinedRecord {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        CombinedRecord::ctor(&raw mut (*this).value_);
    }
}

impl Maybe_DurationRecord {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: rt::room!(DurationRecord) } }
}

impl Maybe_RelativeTo {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: RelativeTo::new() } }
}

impl Maybe_TimeDurationRecord {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: rt::room!(TimeDurationRecord) } }
}

impl Maybe_TimeRecord {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: TimeRecord::new() } }
}

impl Maybe_ZDTOptions {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: ZDTOptions::new() } }
}

impl v8_Maybe_Type_9cb81 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_Locale {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_UnicodeString {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_FormattedNumber {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_FormattedNumberRange {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_LocalizedNumberRangeFormatter {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_vector_UnicodeString {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_vector_string {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_ArithmeticOverflow {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_TimeZone {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_usize {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Type_d86c1 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_CaseFirst {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_CurrencyDisplay {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_CurrencySign {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_Sensitivity {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_SignDisplay {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Style_4ebe4 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Style_09df2 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Type_7f300 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_UnitDisplay {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_Usage {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_UseGrouping {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_ComparisonResult {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_Value {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_FormatMatcherOption {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_CompactDisplay {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_MatcherOption {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_NumberFormatDigitOptions {
    #[inline(always)]
    pub unsafe fn IsNothing(this: *const Self) -> bool { !(*this).has_value_ }
}

impl v8_Maybe_RoundingMode_3f581 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_RoundingPriority {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_TrailingZeroDisplay {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_DateTimeStyle {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_HourCycle {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_Fallback {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_LanguageDisplay {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Style_6c9a7 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Style_93f63 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Type_a4402 {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Type_49f0e {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_Numeric {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_Granularity {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl Maybe_PropertyAttributes {
    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.has_value_ }
}

impl v8_Maybe_Type_9cb81 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Formattable {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_Locale {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_UnicodeString {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_FormattedNumber {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_FormattedNumberRange {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_LocalizedNumberRangeFormatter {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_i8 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_base64_options {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_last_chunk_handling_options {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_optional_f64 {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_optional_isize {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_optional_Value {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_optional_Unit {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_ce25 {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_span_const_u8 {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_string_view {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_unique_ptr_Duration {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_Instant {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_ParsedDate {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_ParsedDateTime {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_ParsedZonedDateTime {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_PlainDate {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_PlainDateTime {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_PlainMonthDay {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_PlainTime {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_PlainYearMonth {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_unique_ptr_ZonedDateTime {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_vector_UnicodeString {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_vector_string {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_vector_u8 {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_AnyCalendarKind {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_ArithmeticOverflow {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_DifferenceSettings {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_Disambiguation {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_DisplayCalendar {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_DisplayOffset {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_DisplayTimeZone {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_I128Nanoseconds {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_OffsetDisambiguation {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_OwnedRelativeTo {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_PartialDate {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_PartialDateTime {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_PartialDuration {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_PartialTime {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_PartialZonedDateTime {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_Precision {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_RoundingMode_cbc18 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_TimeZone {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_TransitionDirection {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_u8_ptr {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_u8 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_usize {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_PropertyAttribute {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Vector_const_u8 {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_Vector_const_u16 {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_DebugAsyncActionType {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl v8_Maybe_Type_d86c1 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_CaseFirst {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_CurrencyDisplay {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_CurrencySign {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_DateTimeValueRecord {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_DurationUnitOptions {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_GCOptions {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_Sensitivity {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_SignDisplay {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Style_4ebe4 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Style_09df2 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Type_7f300 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_UnitDisplay {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Usage {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_UseGrouping {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_ComparisonResult {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Ptr {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_ElementsKind {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Value {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_InterceptorResult {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_CompactDisplay {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_MatcherOption {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Notation {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_NumberFormatDigitOptions {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_ResolvedLocale {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl v8_Maybe_RoundingMode_3f581 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_RoundingPriority {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_TrailingZeroDisplay {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_IntlMathematicalValue {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_DateTimeStyle {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_HourCycle {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Fallback {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_LanguageDisplay {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Style_6c9a7 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Display {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_FieldStyle {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Style_0ac02 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Style_93f63 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Type_a4402 {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Type_49f0e {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Numeric {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Granularity {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_PropertyAttributes {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_SerializationTag {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_ShouldThrow {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_Node_ptr {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_OuterContext {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_Variable {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl Maybe_CombinedRecord {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_DurationRecord {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_RelativeTo {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_TimeRecord {
    #[inline(always)]
    pub unsafe fn IsJust(this: *const Self) -> bool { (*this).has_value_ }
}

impl Maybe_ZDTOptions {
    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }
}

impl v8_Maybe_Type_9cb81 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_Locale {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_UnicodeString {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_FormattedNumber {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_FormattedNumberRange {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_LocalizedNumberRangeFormatter {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_vector_UnicodeString {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_vector_string {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_ArithmeticOverflow {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_TimeZone {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl Maybe_CaseFirst {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_CurrencyDisplay {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_CurrencySign {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_Sensitivity {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_SignDisplay {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl v8_Maybe_Style_4ebe4 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl v8_Maybe_Style_09df2 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl v8_Maybe_Type_7f300 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_UnitDisplay {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_Usage {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_UseGrouping {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_ComparisonResult {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_FormatMatcherOption {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_CompactDisplay {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_MatcherOption {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_NumberFormatDigitOptions {
    #[inline(always)]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsNothing(this) }
}

impl v8_Maybe_RoundingMode_3f581 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_RoundingPriority {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_TrailingZeroDisplay {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_DateTimeStyle {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_HourCycle {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_Fallback {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_LanguageDisplay {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl v8_Maybe_Style_6c9a7 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl v8_Maybe_Style_93f63 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl v8_Maybe_Type_a4402 {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl v8_Maybe_Type_49f0e {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_Numeric {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_Granularity {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_PropertyAttributes {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> bool { Self::FromJust_const(this) }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> f64 { Self::FromJust_const(this) }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> u32 { Self::FromJust_const(this) }
}

impl Maybe_SerializationTag {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> SerializationTag { Self::FromJust(this) }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn Check(self) {
        if !self.IsJust() {
            FromJustIsNothing();
        }
    }

    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut bool) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut f64) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_Formattable {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut Formattable) -> bool {
        if Self::IsJust(this) {
            op_assign_Formattable_ref(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut i32) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut isize) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_i8 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut i8) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_base64_options {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut base64_options) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_last_chunk_handling_options {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut last_chunk_handling_options) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_optional_f64 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut optional_f64) -> bool {
        if Self::IsJust(this) {
            optional_f64::__Cr_op_assign_optional_f64_ref_ea3d5(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_optional_isize {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut optional_isize) -> bool {
        if Self::IsJust(this) {
            optional_isize::op_assign(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_optional_Value {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut optional_Value) -> bool {
        if (*this).IsJust() {
            optional_Value::op_assign(out, &raw const (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_optional_Unit {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut optional_Unit) -> bool {
        if (*this).IsJust() {
            optional_Unit::op_assign(out, &raw const (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_ce25 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut pair_base64_options_1346) -> bool {
        if Self::IsJust(this) {
            pair_base64_options_1346::op_assign(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut string) -> bool {
        if Self::IsJust(this) {
            string::__Cr_op_assign_string_ref_d0e05(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_string_view {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut string_view) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_vector_string {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut vector_string) -> bool {
        if Self::IsJust(this) {
            vector_string::__Cr_op_assign_vector_string_ref_aa8bf(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_AnyCalendarKind {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_AnyCalendarKind) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_ArithmeticOverflow {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_ArithmeticOverflow) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_DifferenceSettings {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_DifferenceSettings) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_Disambiguation {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_Disambiguation) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_DisplayCalendar {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_DisplayCalendar) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_DisplayOffset {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_DisplayOffset) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_DisplayTimeZone {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_DisplayTimeZone) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_I128Nanoseconds {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_I128Nanoseconds) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_OffsetDisambiguation {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_OffsetDisambiguation) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_PartialDate {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_PartialDate) -> bool {
        if Self::IsJust(this) {
            temporal_rs_PartialDate::op_assign(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_PartialDateTime {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_PartialDateTime) -> bool {
        if Self::IsJust(this) {
            temporal_rs_PartialDateTime::op_assign(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_PartialDuration {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_PartialDuration) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_PartialTime {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_PartialTime) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_PartialZonedDateTime {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_PartialZonedDateTime) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_Precision {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_Precision) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl v8_Maybe_RoundingMode_cbc18 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_RoundingMode) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_TransitionDirection {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut temporal_rs_TransitionDirection) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_u8_ptr {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut *mut u8) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_u8 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut u8) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut u32) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_usize {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut usize) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_PropertyAttribute {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut PropertyAttribute) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_Vector_const_u8 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut Vector_const_u8) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_Vector_const_u16 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut Vector_const_u16) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut PropertyDescriptor) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_DateTimeValueRecord {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut DateTimeValueRecord) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_DurationUnitOptions {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut DurationUnitOptions) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_GCOptions {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut GCOptions) -> bool {
        if Self::IsJust(this) {
            GCOptions::op_assign(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_ComparisonResult {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut ComparisonResult) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_ElementsKind {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut ElementsKind) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_Value {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut ExternalReferenceEncoder_Value) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_InterceptorResult {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut InterceptorResult) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_MatcherOption {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut Intl_MatcherOption) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_Notation {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut Intl_Notation) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_ResolvedLocale {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut Intl_ResolvedLocale) -> bool {
        if Self::IsJust(this) {
            Intl_ResolvedLocale::op_assign(out, &raw const (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_IntlMathematicalValue {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut IntlMathematicalValue) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_Display {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut JSDurationFormat_Display) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_FieldStyle {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut JSDurationFormat_FieldStyle) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl v8_Maybe_Style_0ac02 {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut JSDurationFormat_Style) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_SerializationTag {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut SerializationTag) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_Node_ptr {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut *mut Node) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_OuterContext {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut OuterContext) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_Variable {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut Variable) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_DurationRecord {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut DurationRecord) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_TimeRecord {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut TimeRecord) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_ZDTOptions {
    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut ZDTOptions) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut bool) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut f64) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut string) -> bool {
        if Self::IsJust(this) {
            string::__Cr_op_assign_string_ref_7549b(out, &raw mut (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_unique_ptr_Duration {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_Duration) -> bool {
        if (*this).IsJust() {
            unique_ptr_Duration::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_Instant {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_Instant) -> bool {
        if (*this).IsJust() {
            unique_ptr_Instant::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_ParsedDate {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_ParsedDate) -> bool {
        if (*this).IsJust() {
            unique_ptr_ParsedDate::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_ParsedDateTime {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_ParsedDateTime) -> bool {
        if (*this).IsJust() {
            unique_ptr_ParsedDateTime::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_ParsedZonedDateTime {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_ParsedZonedDateTime) -> bool {
        if (*this).IsJust() {
            unique_ptr_ParsedZonedDateTime::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_PlainDate {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_PlainDate) -> bool {
        if (*this).IsJust() {
            unique_ptr_PlainDate::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_PlainDateTime {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_PlainDateTime) -> bool {
        if (*this).IsJust() {
            unique_ptr_PlainDateTime::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_PlainMonthDay {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_PlainMonthDay) -> bool {
        if (*this).IsJust() {
            unique_ptr_PlainMonthDay::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_PlainTime {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_PlainTime) -> bool {
        if (*this).IsJust() {
            unique_ptr_PlainTime::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_PlainYearMonth {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_PlainYearMonth) -> bool {
        if (*this).IsJust() {
            unique_ptr_PlainYearMonth::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_unique_ptr_ZonedDateTime {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut unique_ptr_ZonedDateTime) -> bool {
        if (*this).IsJust() {
            unique_ptr_ZonedDateTime::op_assign(out, &raw mut (*this).value_);
        }
        (*this).IsJust()
    }
}

impl Maybe_vector_u8 {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut vector_u8) -> bool {
        if Self::IsJust(this) {
            vector_u8::__Cr_op_assign_vector_u8_ref_1d503(out, &raw mut (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_OwnedRelativeTo {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut temporal_rs_OwnedRelativeTo) -> bool {
        if Self::IsJust(this) {
            temporal_rs_OwnedRelativeTo::op_assign(out, &raw mut (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_TimeZone {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut temporal_rs_TimeZone) -> bool {
        if Self::IsJust(this) {
            *out = (*this).value_;
        }
        Self::IsJust(this)
    }
}

impl Maybe_Ptr {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut CppGCManaged_PlainTime_Ptr) -> bool {
        if Self::IsJust(this) {
            CppGCManaged_PlainTime_Ptr::op_assign(out, &raw mut (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_CombinedRecord {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut CombinedRecord) -> bool {
        if Self::IsJust(this) {
            CombinedRecord::op_assign(out, &raw mut (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl Maybe_RelativeTo {
    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut RelativeTo) -> bool {
        if Self::IsJust(this) {
            RelativeTo::op_assign(out, &raw mut (*this).value_);
        }
        Self::IsJust(this)
    }
}

impl v8_Maybe_Type_9cb81 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSV8BreakIterator_New_Type {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn FromJust_const(this: *const Self) -> bool {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn FromJust_const(this: *const Self) -> f64 {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Locale {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut Locale, this: *const Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        icu_78_ctor_Locale_ref_4c688(ret, &raw const (*this).value_);
    }
}

impl Maybe_UnicodeString {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut UnicodeString, this: *const Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        icu_78_ctor_UnicodeString_ref_9c910(ret, &raw const (*this).value_);
    }
}

impl Maybe_LocalizedNumberRangeFormatter {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut LocalizedNumberRangeFormatter, this: *const Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        ctor_LocalizedNumberRangeFormatter_ref(ret, &raw const (*this).value_);
    }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn FromJust_const(this: *const Self) -> i32 {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn FromJust_const(this: *const Self) -> isize {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut pair_MeasureUnit_MeasureUnit, this: *const Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        pair_MeasureUnit_MeasureUnit::ctor(ret, &raw const (*this).value_);
    }
}

impl Maybe_span_const_u8 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> span_const_u8 {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn FromJust_const(ret: *mut string, this: *const Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).value_);
    }
}

impl Maybe_vector_UnicodeString {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut vector_UnicodeString, this: *const Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        vector_UnicodeString::ctor(ret, &raw const (*this).value_);
    }
}

impl Maybe_vector_string {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut vector_string, this: *const Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        vector_string::__Cr_ctor_vector_string_ref_80f08(ret, &raw const (*this).value_);
    }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn FromJust_const(this: *const Self) -> u32 {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_usize {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> usize {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_DebugAsyncActionType {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> DebugAsyncActionType {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Type_d86c1 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> WasmScript_DebugSymbols_Type {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_CaseFirst {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> CaseFirst {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_CurrencyDisplay {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> CurrencyDisplay {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_CurrencySign {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> CurrencySign {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Sensitivity {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Sensitivity {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_SignDisplay {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> SignDisplay {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Style_4ebe4 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Style {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Style_09df2 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> crate::src::objects::js_number_format::Style {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Type_7f300 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Type {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_UnitDisplay {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> UnitDisplay {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Usage {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Usage {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_UseGrouping {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> UseGrouping {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_ComparisonResult {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> ComparisonResult {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Value {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> ExternalReferenceEncoder_Value {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_CompactDisplay {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Intl_CompactDisplay {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_MatcherOption {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Intl_MatcherOption {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_NumberFormatDigitOptions {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Intl_NumberFormatDigitOptions {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_RoundingMode_3f581 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Intl_RoundingMode {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_RoundingPriority {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Intl_RoundingPriority {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_TrailingZeroDisplay {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> Intl_TrailingZeroDisplay {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_DateTimeStyle {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSDateTimeFormat_DateTimeStyle {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_HourCycle {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSDateTimeFormat_HourCycle {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Fallback {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSDisplayNames_Fallback {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_LanguageDisplay {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSDisplayNames_LanguageDisplay {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Style_6c9a7 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSDisplayNames_Style {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Style_93f63 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSListFormat_Style {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Type_a4402 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSListFormat_Type {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl v8_Maybe_Type_49f0e {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSPluralRules_Type {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Numeric {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSRelativeTimeFormat_Numeric {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Granularity {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> JSSegmenter_Granularity {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_PropertyAttributes {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> PropertyAttributes {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_SerializationTag {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> SerializationTag {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_ShouldThrow {
    #[inline(always)]
    pub unsafe fn FromJust(this: *const Self) -> ShouldThrow {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> bool {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_f64 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> f64 {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_FormattedNumber {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut FormattedNumber, this: *mut Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        ctor_FormattedNumber_ref(ret, &raw mut (*this).value_);
    }
}

impl Maybe_FormattedNumberRange {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut FormattedNumberRange, this: *mut Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        ctor_FormattedNumberRange_ref(ret, &raw mut (*this).value_);
    }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> i32 {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_isize {
    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> isize {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_string {
    #[inline(always)]
    pub unsafe fn FromJust(ret: *mut string, this: *mut Self) {
        if !Self::IsJust(this) {
            FromJustIsNothing();
        }
        string::__Cr_ctor_string_ref_c350e(ret, &raw mut (*this).value_);
    }
}

impl Maybe_u32 {
    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> u32 {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_Variable {
    #[inline(always)]
    pub unsafe fn FromJust(this: *mut Self) -> Variable {
        if !(*this).IsJust() {
            FromJustIsNothing();
        }
        (*this).value_
    }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn FromMaybe(self, default_value: *const bool) -> bool {
        if self.has_value_ { self.value_ } else { *default_value }
    }
}

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn FromMaybe(self, default_value: *const i32) -> i32 {
        if self.has_value_ { self.value_ } else { *default_value }
    }
}

impl Maybe_PropertyAttributes {
    #[inline(always)]
    pub unsafe fn FromMaybe(self, default_value: *const PropertyAttributes) -> PropertyAttributes {
        if self.has_value_ { self.value_ } else { *default_value }
    }
}

impl Maybe_bool {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).IsJust() == (*other).IsJust()
            && (!(*this).IsJust() || Self::FromJust_const(this) == Self::FromJust_const(other))
    }

    #[inline(always)]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl v8_Maybe_Type_9cb81 {
    #[inline]
    pub unsafe fn new_Type_ref(t: JSV8BreakIterator_New_Type) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_bool {
    #[inline]
    pub unsafe fn v8_new_bool_ref_56ddb(t: bool) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_f64 {
    #[inline]
    pub unsafe fn v8_new_f64_ref_97408(t: f64) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Formattable {
    #[inline]
    pub unsafe fn v8_ctor_Formattable_ref_7e543(this: *mut Self, t: *const Formattable) {
        (*this).has_value_ = true;
        ctor_Formattable_ref(&raw mut (*this).value_, t);
    }
}

impl Maybe_Locale {
    #[inline]
    pub unsafe fn ctor_Locale_ref(this: *mut Self, t: *const Locale) {
        (*this).has_value_ = true;
        icu_78_ctor_Locale_ref_4c688(&raw mut (*this).value_, t);
    }
}

impl Maybe_UnicodeString {
    #[inline]
    pub unsafe fn v8_ctor_UnicodeString_ref_f083f(this: *mut Self, t: *const UnicodeString) {
        (*this).has_value_ = true;
        icu_78_ctor_UnicodeString_ref_9c910(&raw mut (*this).value_, t);
    }
}

impl Maybe_LocalizedNumberRangeFormatter {
    #[inline]
    pub unsafe fn ctor_LocalizedNumberRangeFormatter_ref(this: *mut Self, t: *const LocalizedNumberRangeFormatter) {
        (*this).has_value_ = true;
        ctor_LocalizedNumberRangeFormatter_ref(&raw mut (*this).value_, t);
    }
}

impl Maybe_i32 {
    #[inline]
    pub unsafe fn v8_new_i32_ref_8562f(t: i32) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_base64_options {
    #[inline]
    pub unsafe fn new_base64_options_ref(t: base64_options) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_last_chunk_handling_options {
    #[inline]
    pub unsafe fn new_last_chunk_handling_options_ref(t: last_chunk_handling_options) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_optional_Value {
    #[inline]
    pub unsafe fn new_optional_Value_ref(t: optional_Value) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline]
    pub unsafe fn ctor_pair_MeasureUnit_MeasureUnit_ref(this: *mut Self, t: *const pair_MeasureUnit_MeasureUnit) {
        (*this).has_value_ = true;
        pair_MeasureUnit_MeasureUnit::ctor(&raw mut (*this).value_, t);
    }
}

impl Maybe_string {
    #[inline]
    pub unsafe fn v8_ctor_string_ref_9822c(this: *mut Self, t: *const string) {
        (*this).has_value_ = true;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).value_, t);
    }
}

impl Maybe_string_view {
    #[inline]
    pub unsafe fn new_string_view_ref(t: string_view) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_vector_UnicodeString {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, t: *const vector_UnicodeString) {
        (*this).has_value_ = true;
        vector_UnicodeString::ctor(&raw mut (*this).value_, t);
    }
}

impl Maybe_vector_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, t: *const vector_string) {
        (*this).has_value_ = true;
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).value_, t);
    }
}

impl Maybe_AnyCalendarKind {
    #[inline]
    pub unsafe fn v8_new_AnyCalendarKind_ref_dee9b(t: temporal_rs_AnyCalendarKind) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_ArithmeticOverflow {
    #[inline]
    pub unsafe fn v8_new_ArithmeticOverflow_ref_0207c(t: temporal_rs_ArithmeticOverflow) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_Disambiguation {
    #[inline]
    pub unsafe fn v8_new_Disambiguation_ref_0c8c7(t: temporal_rs_Disambiguation) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_DisplayCalendar {
    #[inline]
    pub unsafe fn new_DisplayCalendar_ref(t: temporal_rs_DisplayCalendar) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_DisplayOffset {
    #[inline]
    pub unsafe fn new_DisplayOffset_ref(t: temporal_rs_DisplayOffset) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_DisplayTimeZone {
    #[inline]
    pub unsafe fn new_DisplayTimeZone_ref(t: temporal_rs_DisplayTimeZone) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_I128Nanoseconds {
    #[inline]
    pub unsafe fn new_I128Nanoseconds_ref(t: temporal_rs_I128Nanoseconds) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_OffsetDisambiguation {
    #[inline]
    pub unsafe fn new_OffsetDisambiguation_ref(t: temporal_rs_OffsetDisambiguation) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_PartialDate {
    #[inline]
    pub unsafe fn new_PartialDate_ref(t: *const temporal_rs_PartialDate) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl Maybe_PartialDuration {
    #[inline]
    pub unsafe fn ctor_PartialDuration_ref(this: *mut Self, t: *const temporal_rs_PartialDuration) {
        (*this).has_value_ = true;
        (*this).value_ = *t;
    }
}

impl Maybe_PartialTime {
    #[inline]
    pub unsafe fn new_PartialTime_ref(t: *const temporal_rs_PartialTime) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl Maybe_PartialZonedDateTime {
    #[inline]
    pub unsafe fn ctor_PartialZonedDateTime_ref(this: *mut Self, t: *const temporal_rs_PartialZonedDateTime) {
        (*this).has_value_ = true;
        (*this).value_ = *t;
    }
}

impl Maybe_Precision {
    #[inline]
    pub unsafe fn v8_new_Precision_ref_44289(t: temporal_rs_Precision) -> Self { Self { has_value_: true, value_: t } }
}

impl v8_Maybe_RoundingMode_cbc18 {
    #[inline]
    pub unsafe fn new_RoundingMode_ref(t: temporal_rs_RoundingMode) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_TransitionDirection {
    #[inline]
    pub unsafe fn new_TransitionDirection_ref(t: temporal_rs_TransitionDirection) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_u8 {
    #[inline]
    pub unsafe fn v8_new_u8_ref_6aa3b(t: u8) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_u32 {
    #[inline]
    pub unsafe fn v8_new_u32_ref_7a4f6(t: u32) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_usize {
    #[inline]
    pub unsafe fn v8_new_usize_ref_d4633(t: usize) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_PropertyAttribute {
    #[inline]
    pub unsafe fn v8_new_PropertyAttribute_ref_71755(t: PropertyAttribute) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_CaseFirst {
    #[inline]
    pub unsafe fn new_CaseFirst_ref(t: CaseFirst) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_CurrencyDisplay {
    #[inline]
    pub unsafe fn new_CurrencyDisplay_ref(t: CurrencyDisplay) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_CurrencySign {
    #[inline]
    pub unsafe fn new_CurrencySign_ref(t: CurrencySign) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_DateTimeValueRecord {
    #[inline]
    pub unsafe fn v8_new_DateTimeValueRecord_ref_27733(t: DateTimeValueRecord) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_GCOptions {
    #[inline]
    pub unsafe fn v8_ctor_GCOptions_ref_884e2(this: *mut Self, t: *const GCOptions) {
        (*this).has_value_ = true;
        GCOptions::local_ctor_GCOptions_ref_336c7(&raw mut (*this).value_, t);
    }
}

impl Maybe_Sensitivity {
    #[inline]
    pub unsafe fn new_Sensitivity_ref(t: Sensitivity) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_SignDisplay {
    #[inline]
    pub unsafe fn new_SignDisplay_ref(t: SignDisplay) -> Self { Self { has_value_: true, value_: t } }
}

impl v8_Maybe_Style_4ebe4 {
    #[inline]
    pub unsafe fn new_Style_ref(t: Style) -> Self { Self { has_value_: true, value_: t } }
}

impl v8_Maybe_Style_09df2 {
    #[inline]
    pub unsafe fn new_Style_ref(t: crate::src::objects::js_number_format::Style) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl v8_Maybe_Type_7f300 {
    #[inline]
    pub unsafe fn new_Type_ref(t: Type) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_UnitDisplay {
    #[inline]
    pub unsafe fn new_UnitDisplay_ref(t: UnitDisplay) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Usage {
    #[inline]
    pub unsafe fn new_Usage_ref(t: Usage) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_UseGrouping {
    #[inline]
    pub unsafe fn new_UseGrouping_ref(t: UseGrouping) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_ElementsKind {
    #[inline]
    pub unsafe fn new_ElementsKind_ref(t: ElementsKind) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Value {
    #[inline]
    pub unsafe fn new_Value_ref(t: ExternalReferenceEncoder_Value) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_FormatMatcherOption {
    #[inline]
    pub unsafe fn new_FormatMatcherOption_ref(t: FormatMatcherOption) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_CompactDisplay {
    #[inline]
    pub unsafe fn new_CompactDisplay_ref(t: Intl_CompactDisplay) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_MatcherOption {
    #[inline]
    pub unsafe fn new_MatcherOption_ref(t: Intl_MatcherOption) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Notation {
    #[inline]
    pub unsafe fn new_Notation_ref(t: Intl_Notation) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_NumberFormatDigitOptions {
    #[inline]
    pub unsafe fn new_NumberFormatDigitOptions_ref(t: *const Intl_NumberFormatDigitOptions) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl v8_Maybe_RoundingMode_3f581 {
    #[inline]
    pub unsafe fn new_RoundingMode_ref(t: Intl_RoundingMode) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_RoundingPriority {
    #[inline]
    pub unsafe fn new_RoundingPriority_ref(t: Intl_RoundingPriority) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_TrailingZeroDisplay {
    #[inline]
    pub unsafe fn new_TrailingZeroDisplay_ref(t: Intl_TrailingZeroDisplay) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_IntlMathematicalValue {
    #[inline]
    pub unsafe fn new_IntlMathematicalValue_ref(t: IntlMathematicalValue) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_DateTimeStyle {
    #[inline]
    pub unsafe fn new_DateTimeStyle_ref(t: JSDateTimeFormat_DateTimeStyle) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_HourCycle {
    #[inline]
    pub unsafe fn new_HourCycle_ref(t: JSDateTimeFormat_HourCycle) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Fallback {
    #[inline]
    pub unsafe fn new_Fallback_ref(t: JSDisplayNames_Fallback) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_LanguageDisplay {
    #[inline]
    pub unsafe fn new_LanguageDisplay_ref(t: JSDisplayNames_LanguageDisplay) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl v8_Maybe_Style_6c9a7 {
    #[inline]
    pub unsafe fn new_Style_ref(t: JSDisplayNames_Style) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Display {
    #[inline]
    pub unsafe fn new_Display_ref(t: JSDurationFormat_Display) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_FieldStyle {
    #[inline]
    pub unsafe fn new_FieldStyle_ref(t: JSDurationFormat_FieldStyle) -> Self { Self { has_value_: true, value_: t } }
}

impl v8_Maybe_Style_0ac02 {
    #[inline]
    pub unsafe fn new_Style_ref(t: JSDurationFormat_Style) -> Self { Self { has_value_: true, value_: t } }
}

impl v8_Maybe_Style_93f63 {
    #[inline]
    pub unsafe fn new_Style_ref(t: JSListFormat_Style) -> Self { Self { has_value_: true, value_: t } }
}

impl v8_Maybe_Type_a4402 {
    #[inline]
    pub unsafe fn new_Type_ref(t: JSListFormat_Type) -> Self { Self { has_value_: true, value_: t } }
}

impl v8_Maybe_Type_49f0e {
    #[inline]
    pub unsafe fn new_Type_ref(t: JSPluralRules_Type) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Numeric {
    #[inline]
    pub unsafe fn new_Numeric_ref(t: JSRelativeTimeFormat_Numeric) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Granularity {
    #[inline]
    pub unsafe fn new_Granularity_ref(t: JSSegmenter_Granularity) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_SerializationTag {
    #[inline]
    pub unsafe fn new_SerializationTag_ref(t: SerializationTag) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_ShouldThrow {
    #[inline]
    pub unsafe fn v8_new_ShouldThrow_ref_fd62e(t: ShouldThrow) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Node_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr_ref(t: *mut Node) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Variable {
    #[inline]
    pub unsafe fn new_Variable_ref(t: Variable) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_DurationRecord {
    #[inline]
    pub unsafe fn v8_new_DurationRecord_ref_7da12(t: *const DurationRecord) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl Maybe_TimeDurationRecord {
    #[inline]
    pub unsafe fn new_TimeDurationRecord_ref(t: *const TimeDurationRecord) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl Maybe_TimeRecord {
    #[inline]
    pub unsafe fn new_TimeRecord_ref(t: *const TimeRecord) -> Self { Self { has_value_: true, value_: *t } }
}

impl Maybe_ZDTOptions {
    #[inline]
    pub unsafe fn new_ZDTOptions_ref(t: ZDTOptions) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_bool {
    #[inline]
    pub unsafe fn v8_new_bool_ref_00abf(t: bool) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_f64 {
    #[inline]
    pub unsafe fn v8_new_f64_ref_e066c(t: f64) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Formattable {
    #[inline]
    pub unsafe fn v8_ctor_Formattable_ref_fbfdb(this: *mut Self, t: *mut Formattable) {
        (*this).has_value_ = true;
        ctor_Formattable_ref(&raw mut (*this).value_, t);
    }
}

impl Maybe_UnicodeString {
    #[inline]
    pub unsafe fn v8_ctor_UnicodeString_ref_26a0a(this: *mut Self, t: *mut UnicodeString) {
        (*this).has_value_ = true;
        icu_78_ctor_UnicodeString_ref_6bcf6(&raw mut (*this).value_, t);
    }
}

impl Maybe_FormattedNumber {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, t: *mut FormattedNumber) {
        (*this).has_value_ = true;
        ctor_FormattedNumber_ref(&raw mut (*this).value_, t);
    }
}

impl Maybe_FormattedNumberRange {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, t: *mut FormattedNumberRange) {
        (*this).has_value_ = true;
        ctor_FormattedNumberRange_ref(&raw mut (*this).value_, t);
    }
}

impl Maybe_i32 {
    #[inline]
    pub unsafe fn v8_new_i32_ref_82d45(t: i32) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_isize {
    #[inline]
    pub unsafe fn new_isize_ref(t: isize) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_i8 {
    #[inline]
    pub unsafe fn new(t: i8) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_optional_f64 {
    #[inline]
    pub unsafe fn new_optional_f64_ref(t: optional_f64) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_optional_isize {
    #[inline]
    pub unsafe fn new_optional_isize_ref(t: optional_isize) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_optional_Unit {
    #[inline]
    pub unsafe fn new_optional_Unit_ref(t: optional_Unit) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_ce25 {
    #[inline]
    pub unsafe fn new_pair_base64_options_1346_ref(t: pair_base64_options_1346) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_span_const_u8 {
    #[inline]
    pub unsafe fn new_span_const_u8_ref(t: span_const_u8) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_string {
    #[inline]
    pub unsafe fn v8_ctor_string_ref_828d6(this: *mut Self, t: *mut string) {
        (*this).has_value_ = true;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).value_, t);
    }
}

impl Maybe_unique_ptr_Duration {
    #[inline]
    pub unsafe fn new_unique_ptr_Duration_ref(t: *mut unique_ptr_Duration) -> Self {
        Self { has_value_: true, value_: unique_ptr_Duration::new(t) }
    }
}

impl Maybe_unique_ptr_Instant {
    #[inline]
    pub unsafe fn new_unique_ptr_Instant_ref(t: *mut unique_ptr_Instant) -> Self {
        Self { has_value_: true, value_: unique_ptr_Instant::new(t) }
    }
}

impl Maybe_unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn new_unique_ptr_ParsedDate_ref(t: *mut unique_ptr_ParsedDate) -> Self {
        Self { has_value_: true, value_: unique_ptr_ParsedDate::new(t) }
    }
}

impl Maybe_unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn new_unique_ptr_ParsedDateTime_ref(t: *mut unique_ptr_ParsedDateTime) -> Self {
        Self { has_value_: true, value_: unique_ptr_ParsedDateTime::new(t) }
    }
}

impl Maybe_unique_ptr_ParsedZonedDateTime {
    #[inline]
    pub unsafe fn new_unique_ptr_ParsedZonedDateTime_ref(t: *mut unique_ptr_ParsedZonedDateTime) -> Self {
        Self { has_value_: true, value_: unique_ptr_ParsedZonedDateTime::new(t) }
    }
}

impl Maybe_unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn new_unique_ptr_PlainDate_ref(t: *mut unique_ptr_PlainDate) -> Self {
        Self { has_value_: true, value_: unique_ptr_PlainDate::new(t) }
    }
}

impl Maybe_unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn new_unique_ptr_PlainDateTime_ref(t: *mut unique_ptr_PlainDateTime) -> Self {
        Self { has_value_: true, value_: unique_ptr_PlainDateTime::new(t) }
    }
}

impl Maybe_unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn new_unique_ptr_PlainMonthDay_ref(t: *mut unique_ptr_PlainMonthDay) -> Self {
        Self { has_value_: true, value_: unique_ptr_PlainMonthDay::new(t) }
    }
}

impl Maybe_unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn new_unique_ptr_PlainTime_ref(t: *mut unique_ptr_PlainTime) -> Self {
        Self { has_value_: true, value_: unique_ptr_PlainTime::new(t) }
    }
}

impl Maybe_unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn new_unique_ptr_PlainYearMonth_ref(t: *mut unique_ptr_PlainYearMonth) -> Self {
        Self { has_value_: true, value_: unique_ptr_PlainYearMonth::new(t) }
    }
}

impl Maybe_unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn new_unique_ptr_ZonedDateTime_ref(t: *mut unique_ptr_ZonedDateTime) -> Self {
        Self { has_value_: true, value_: unique_ptr_ZonedDateTime::new(t) }
    }
}

impl Maybe_vector_string {
    #[inline]
    pub unsafe fn new_vector_string_ref(t: *mut vector_string) -> Self {
        Self { has_value_: true, value_: vector_string::__Cr_new_vector_string_ref_d24a5(t) }
    }
}

impl Maybe_vector_u8 {
    #[inline]
    pub unsafe fn new_vector_u8_ref(t: *mut vector_u8) -> Self {
        Self { has_value_: true, value_: vector_u8::new_vector_u8_ref(t) }
    }
}

impl Maybe_AnyCalendarKind {
    #[inline]
    pub unsafe fn v8_new_AnyCalendarKind_ref_329f4(t: temporal_rs_AnyCalendarKind) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_ArithmeticOverflow {
    #[inline]
    pub unsafe fn v8_new_ArithmeticOverflow_ref_a089d(t: temporal_rs_ArithmeticOverflow) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_DifferenceSettings {
    #[inline]
    pub unsafe fn new_DifferenceSettings_ref(t: *mut temporal_rs_DifferenceSettings) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl Maybe_Disambiguation {
    #[inline]
    pub unsafe fn v8_new_Disambiguation_ref_35910(t: temporal_rs_Disambiguation) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_OwnedRelativeTo {
    #[inline]
    pub unsafe fn new_OwnedRelativeTo_ref(t: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self { has_value_: true, value_: temporal_rs_OwnedRelativeTo::new_OwnedRelativeTo_ref(t) }
    }
}

impl Maybe_PartialDateTime {
    #[inline]
    pub unsafe fn new_PartialDateTime_ref(t: *mut temporal_rs_PartialDateTime) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl Maybe_Precision {
    #[inline]
    pub unsafe fn v8_new_Precision_ref_f7d42(t: temporal_rs_Precision) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_TimeZone {
    #[inline]
    pub unsafe fn new(t: *mut temporal_rs_TimeZone) -> Self { Self { has_value_: true, value_: *t } }
}

impl Maybe_u8_ptr {
    #[inline]
    pub unsafe fn new_u8_ptr_ref(t: *mut u8) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_u8 {
    #[inline]
    pub unsafe fn v8_new_u8_ref_0a721(t: u8) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_u32 {
    #[inline]
    pub unsafe fn v8_new_u32_ref_88584(t: u32) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_usize {
    #[inline]
    pub unsafe fn v8_new_usize_ref_d90e8(t: usize) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_PropertyAttribute {
    #[inline]
    pub unsafe fn v8_new_PropertyAttribute_ref_a98ab(t: PropertyAttribute) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_Vector_const_u8 {
    #[inline]
    pub unsafe fn new_Vector_const_u8_ref(t: Vector_const_u8) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Vector_const_u16 {
    #[inline]
    pub unsafe fn new_Vector_const_u16_ref(t: Vector_const_u16) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_DebugAsyncActionType {
    #[inline]
    pub unsafe fn new_DebugAsyncActionType_ref(t: DebugAsyncActionType) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_PropertyDescriptor {
    #[inline]
    pub unsafe fn new_PropertyDescriptor_ref(t: *mut PropertyDescriptor) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl v8_Maybe_Type_d86c1 {
    #[inline]
    pub unsafe fn new_Type_ref(t: WasmScript_DebugSymbols_Type) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_DateTimeValueRecord {
    #[inline]
    pub unsafe fn v8_new_DateTimeValueRecord_ref_623b5(t: DateTimeValueRecord) -> Self {
        Self { has_value_: true, value_: t }
    }
}

impl Maybe_DurationUnitOptions {
    #[inline]
    pub unsafe fn new_DurationUnitOptions_ref(t: DurationUnitOptions) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_GCOptions {
    #[inline]
    pub unsafe fn v8_ctor_GCOptions_ref_141ff(this: *mut Self, t: *mut GCOptions) {
        (*this).has_value_ = true;
        GCOptions::local_ctor_GCOptions_ref_cad57(&raw mut (*this).value_, t);
    }
}

impl Maybe_ComparisonResult {
    #[inline]
    pub unsafe fn new_ComparisonResult_ref(t: ComparisonResult) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_Ptr {
    #[inline]
    pub unsafe fn new(t: *mut CppGCManaged_PlainTime_Ptr) -> Self {
        Self { has_value_: true, value_: CppGCManaged_PlainTime_Ptr::new_Ptr_ref(t) }
    }
}

impl Maybe_InterceptorResult {
    #[inline]
    pub unsafe fn new_InterceptorResult_ref(t: InterceptorResult) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_ResolvedLocale {
    #[inline]
    pub unsafe fn ctor_ResolvedLocale_ref(this: *mut Self, t: *mut Intl_ResolvedLocale) {
        (*this).has_value_ = true;
        Intl_ResolvedLocale::ctor_ResolvedLocale_ref(&raw mut (*this).value_, t);
    }
}

impl Maybe_PropertyAttributes {
    #[inline]
    pub unsafe fn new_PropertyAttributes_ref(t: PropertyAttributes) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_ShouldThrow {
    #[inline]
    pub unsafe fn v8_new_ShouldThrow_ref_855ab(t: ShouldThrow) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_OuterContext {
    #[inline]
    pub unsafe fn new_OuterContext_ref(t: OuterContext) -> Self { Self { has_value_: true, value_: t } }
}

impl Maybe_CombinedRecord {
    #[inline]
    pub unsafe fn ctor_CombinedRecord_ref(this: *mut Self, t: *mut CombinedRecord) {
        (*this).has_value_ = true;
        CombinedRecord::ctor_CombinedRecord_ref(&raw mut (*this).value_, t);
    }
}

impl Maybe_DurationRecord {
    #[inline]
    pub unsafe fn v8_new_DurationRecord_ref_2beb7(t: *mut DurationRecord) -> Self {
        Self { has_value_: true, value_: *t }
    }
}

impl Maybe_RelativeTo {
    #[inline]
    pub unsafe fn new_RelativeTo_ref(t: *mut RelativeTo) -> Self {
        Self { has_value_: true, value_: RelativeTo::new_RelativeTo_ref(t) }
    }
}

#[inline]
pub unsafe fn v8_Nothing_Type_135_83acc() -> v8_Maybe_Type_9cb81 { v8_Maybe_Type_9cb81::new() }

#[inline]
pub unsafe fn Nothing_bool() -> Maybe_bool { Maybe_bool::new() }

#[inline]
pub unsafe fn Nothing_f64() -> Maybe_f64 { Maybe_f64::new() }

#[inline]
pub unsafe fn Nothing_Locale(ret: *mut Maybe_Locale) {
    *ret = rt::zeroed!(Maybe_Locale);
    Maybe_Locale::ctor(ret);
}

#[inline]
pub unsafe fn Nothing_i32() -> Maybe_i32 { Maybe_i32::new() }

#[inline]
pub unsafe fn Nothing_isize() -> Maybe_isize { Maybe_isize::new() }

#[inline]
pub unsafe fn Nothing_base64_options() -> Maybe_base64_options { Maybe_base64_options::new() }

#[inline]
pub unsafe fn Nothing_last_chunk_handling_options() -> Maybe_last_chunk_handling_options {
    Maybe_last_chunk_handling_options::new()
}

#[inline]
pub unsafe fn Nothing_optional_Value() -> Maybe_optional_Value { Maybe_optional_Value::new() }

#[inline]
pub unsafe fn Nothing_pair_MeasureUnit_MeasureUnit(ret: *mut Maybe_pair_MeasureUnit_MeasureUnit) {
    *ret = rt::zeroed!(Maybe_pair_MeasureUnit_MeasureUnit);
    Maybe_pair_MeasureUnit_MeasureUnit::ctor(ret);
}

#[inline]
pub unsafe fn Nothing_3cc5() -> Maybe_ce25 { Maybe_ce25::new() }

#[inline]
pub unsafe fn Nothing_string(ret: *mut Maybe_string) { Maybe_string::ctor(ret); }

#[inline]
pub unsafe fn Nothing_string_view() -> Maybe_string_view { Maybe_string_view::new() }

#[inline]
pub unsafe fn Nothing_vector_string(ret: *mut Maybe_vector_string) { *ret = Maybe_vector_string::new(); }

#[inline]
pub unsafe fn Nothing_ArithmeticOverflow() -> Maybe_ArithmeticOverflow { Maybe_ArithmeticOverflow::new() }

#[inline]
pub unsafe fn Nothing_Disambiguation() -> Maybe_Disambiguation { Maybe_Disambiguation::new() }

#[inline]
pub unsafe fn Nothing_DisplayCalendar() -> Maybe_DisplayCalendar { Maybe_DisplayCalendar::new() }

#[inline]
pub unsafe fn Nothing_DisplayOffset() -> Maybe_DisplayOffset { Maybe_DisplayOffset::new() }

#[inline]
pub unsafe fn Nothing_DisplayTimeZone() -> Maybe_DisplayTimeZone { Maybe_DisplayTimeZone::new() }

#[inline]
pub unsafe fn Nothing_OffsetDisambiguation() -> Maybe_OffsetDisambiguation { Maybe_OffsetDisambiguation::new() }

#[inline]
pub unsafe fn v8_Nothing_RoundingMode_135_11dd7() -> v8_Maybe_RoundingMode_cbc18 { v8_Maybe_RoundingMode_cbc18::new() }

#[inline]
pub unsafe fn Nothing_TransitionDirection() -> Maybe_TransitionDirection { Maybe_TransitionDirection::new() }

#[inline]
pub unsafe fn Nothing_u8_ptr() -> Maybe_u8_ptr { Maybe_u8_ptr::new() }

#[inline]
pub unsafe fn Nothing_u8() -> Maybe_u8 { Maybe_u8::new() }

#[inline]
pub unsafe fn Nothing_u32() -> Maybe_u32 { Maybe_u32::new() }

#[inline]
pub unsafe fn Nothing_usize() -> Maybe_usize { Maybe_usize::new() }

#[inline]
pub unsafe fn Nothing_PropertyAttribute() -> Maybe_PropertyAttribute { Maybe_PropertyAttribute::new() }

#[inline]
pub unsafe fn Nothing_Vector_const_u8() -> Maybe_Vector_const_u8 { Maybe_Vector_const_u8::new() }

#[inline]
pub unsafe fn Nothing_Vector_const_u16() -> Maybe_Vector_const_u16 { Maybe_Vector_const_u16::new() }

#[inline]
pub unsafe fn Nothing_DebugAsyncActionType() -> Maybe_DebugAsyncActionType { Maybe_DebugAsyncActionType::new() }

#[inline]
pub unsafe fn Nothing_PropertyDescriptor() -> Maybe_PropertyDescriptor { Maybe_PropertyDescriptor::new() }

#[inline]
pub unsafe fn Nothing_CaseFirst() -> Maybe_CaseFirst { Maybe_CaseFirst::new() }

#[inline]
pub unsafe fn Nothing_CurrencyDisplay() -> Maybe_CurrencyDisplay { Maybe_CurrencyDisplay::new() }

#[inline]
pub unsafe fn Nothing_CurrencySign() -> Maybe_CurrencySign { Maybe_CurrencySign::new() }

#[inline]
pub unsafe fn Nothing_GCOptions(ret: *mut Maybe_GCOptions) {
    *ret = rt::zeroed!(Maybe_GCOptions);
    Maybe_GCOptions::ctor(ret);
}

#[inline]
pub unsafe fn Nothing_Sensitivity() -> Maybe_Sensitivity { Maybe_Sensitivity::new() }

#[inline]
pub unsafe fn Nothing_SignDisplay() -> Maybe_SignDisplay { Maybe_SignDisplay::new() }

#[inline]
pub unsafe fn v8_Nothing_Style_135_f9f23() -> v8_Maybe_Style_4ebe4 { v8_Maybe_Style_4ebe4::new() }

#[inline]
pub unsafe fn v8_Nothing_Style_135_1b2b5() -> v8_Maybe_Style_09df2 { v8_Maybe_Style_09df2::new() }

#[inline]
pub unsafe fn v8_Nothing_Type_135_7bf8a() -> v8_Maybe_Type_7f300 { v8_Maybe_Type_7f300::new() }

#[inline]
pub unsafe fn Nothing_UnitDisplay() -> Maybe_UnitDisplay { Maybe_UnitDisplay::new() }

#[inline]
pub unsafe fn Nothing_Usage() -> Maybe_Usage { Maybe_Usage::new() }

#[inline]
pub unsafe fn Nothing_ComparisonResult() -> Maybe_ComparisonResult { Maybe_ComparisonResult::new() }

#[inline]
pub unsafe fn Nothing_ElementsKind() -> Maybe_ElementsKind { Maybe_ElementsKind::new() }

#[inline]
pub unsafe fn Nothing_Value() -> Maybe_Value { Maybe_Value::new() }

#[inline]
pub unsafe fn Nothing_FormatMatcherOption() -> Maybe_FormatMatcherOption { Maybe_FormatMatcherOption::new() }

#[inline]
pub unsafe fn Nothing_InterceptorResult() -> Maybe_InterceptorResult { Maybe_InterceptorResult::new() }

#[inline]
pub unsafe fn Nothing_CompactDisplay() -> Maybe_CompactDisplay { Maybe_CompactDisplay::new() }

#[inline]
pub unsafe fn Nothing_MatcherOption() -> Maybe_MatcherOption { Maybe_MatcherOption::new() }

#[inline]
pub unsafe fn Nothing_Notation() -> Maybe_Notation { Maybe_Notation::new() }

#[inline]
pub unsafe fn Nothing_NumberFormatDigitOptions() -> Maybe_NumberFormatDigitOptions {
    Maybe_NumberFormatDigitOptions::new()
}

#[inline]
pub unsafe fn Nothing_ResolvedLocale(ret: *mut Maybe_ResolvedLocale) {
    *ret = rt::zeroed!(Maybe_ResolvedLocale);
    Maybe_ResolvedLocale::ctor(ret);
}

#[inline]
pub unsafe fn v8_Nothing_RoundingMode_135_3ff62() -> v8_Maybe_RoundingMode_3f581 { v8_Maybe_RoundingMode_3f581::new() }

#[inline]
pub unsafe fn Nothing_RoundingPriority() -> Maybe_RoundingPriority { Maybe_RoundingPriority::new() }

#[inline]
pub unsafe fn Nothing_TrailingZeroDisplay() -> Maybe_TrailingZeroDisplay { Maybe_TrailingZeroDisplay::new() }

#[inline]
pub unsafe fn Nothing_IntlMathematicalValue() -> Maybe_IntlMathematicalValue { Maybe_IntlMathematicalValue::new() }

#[inline]
pub unsafe fn Nothing_DateTimeStyle() -> Maybe_DateTimeStyle { Maybe_DateTimeStyle::new() }

#[inline]
pub unsafe fn Nothing_HourCycle() -> Maybe_HourCycle { Maybe_HourCycle::new() }

#[inline]
pub unsafe fn Nothing_Fallback() -> Maybe_Fallback { Maybe_Fallback::new() }

#[inline]
pub unsafe fn Nothing_LanguageDisplay() -> Maybe_LanguageDisplay { Maybe_LanguageDisplay::new() }

#[inline]
pub unsafe fn v8_Nothing_Style_135_82fb8() -> v8_Maybe_Style_6c9a7 { v8_Maybe_Style_6c9a7::new() }

#[inline]
pub unsafe fn Nothing_Display() -> Maybe_Display { Maybe_Display::new() }

#[inline]
pub unsafe fn Nothing_FieldStyle() -> Maybe_FieldStyle { Maybe_FieldStyle::new() }

#[inline]
pub unsafe fn v8_Nothing_Style_135_30e89() -> v8_Maybe_Style_0ac02 { v8_Maybe_Style_0ac02::new() }

#[inline]
pub unsafe fn v8_Nothing_Style_135_fad61() -> v8_Maybe_Style_93f63 { v8_Maybe_Style_93f63::new() }

#[inline]
pub unsafe fn v8_Nothing_Type_135_ace51() -> v8_Maybe_Type_a4402 { v8_Maybe_Type_a4402::new() }

#[inline]
pub unsafe fn v8_Nothing_Type_135_92293() -> v8_Maybe_Type_49f0e { v8_Maybe_Type_49f0e::new() }

#[inline]
pub unsafe fn Nothing_Numeric() -> Maybe_Numeric { Maybe_Numeric::new() }

#[inline]
pub unsafe fn Nothing_Granularity() -> Maybe_Granularity { Maybe_Granularity::new() }

#[inline]
pub unsafe fn Nothing_PropertyAttributes() -> Maybe_PropertyAttributes { Maybe_PropertyAttributes::new() }

#[inline]
pub unsafe fn Nothing_SerializationTag() -> Maybe_SerializationTag { Maybe_SerializationTag::new() }

#[inline]
pub unsafe fn Nothing_ShouldThrow() -> Maybe_ShouldThrow { Maybe_ShouldThrow::new() }

#[inline]
pub unsafe fn Nothing_Node_ptr() -> Maybe_Node_ptr { Maybe_Node_ptr::new() }

#[inline]
pub unsafe fn Nothing_OuterContext() -> Maybe_OuterContext { Maybe_OuterContext::new() }

#[inline]
pub unsafe fn Nothing_Variable() -> Maybe_Variable { Maybe_Variable::new() }

#[inline]
pub unsafe fn v8_Just_Type_Type_ref_140_41635(t: JSV8BreakIterator_New_Type) -> v8_Maybe_Type_9cb81 {
    v8_Maybe_Type_9cb81::new_Type_ref(t)
}

#[inline]
pub unsafe fn Just_bool(t: bool) -> Maybe_bool { Maybe_bool::v8_new_bool_ref_56ddb(t) }

#[inline]
pub unsafe fn Just_f64(t: f64) -> Maybe_f64 { Maybe_f64::v8_new_f64_ref_97408(t) }

#[inline]
pub unsafe fn Just_Formattable(ret: *mut Maybe_Formattable, t: *const Formattable) {
    Maybe_Formattable::v8_ctor_Formattable_ref_7e543(ret, t);
}

#[inline]
pub unsafe fn Just_Locale(ret: *mut Maybe_Locale, t: *const Locale) { Maybe_Locale::ctor_Locale_ref(ret, t); }

#[inline]
pub unsafe fn Just_UnicodeString(ret: *mut Maybe_UnicodeString, t: *const UnicodeString) {
    Maybe_UnicodeString::v8_ctor_UnicodeString_ref_f083f(ret, t);
}

#[inline]
pub unsafe fn Just_LocalizedNumberRangeFormatter(
    ret: *mut Maybe_LocalizedNumberRangeFormatter,
    t: *const LocalizedNumberRangeFormatter,
) {
    Maybe_LocalizedNumberRangeFormatter::ctor_LocalizedNumberRangeFormatter_ref(ret, t);
}

#[inline]
pub unsafe fn Just_i32(t: i32) -> Maybe_i32 { Maybe_i32::v8_new_i32_ref_8562f(t) }

#[inline]
pub unsafe fn Just_base64_options(t: base64_options) -> Maybe_base64_options {
    Maybe_base64_options::new_base64_options_ref(t)
}

#[inline]
pub unsafe fn Just_last_chunk_handling_options(t: last_chunk_handling_options) -> Maybe_last_chunk_handling_options {
    Maybe_last_chunk_handling_options::new_last_chunk_handling_options_ref(t)
}

#[inline]
pub unsafe fn Just_optional_Value(t: optional_Value) -> Maybe_optional_Value {
    Maybe_optional_Value::new_optional_Value_ref(t)
}

#[inline]
pub unsafe fn Just_pair_MeasureUnit_MeasureUnit(
    ret: *mut Maybe_pair_MeasureUnit_MeasureUnit,
    t: *const pair_MeasureUnit_MeasureUnit,
) {
    Maybe_pair_MeasureUnit_MeasureUnit::ctor_pair_MeasureUnit_MeasureUnit_ref(ret, t);
}

#[inline]
pub unsafe fn Just_string(ret: *mut Maybe_string, t: *const string) { Maybe_string::v8_ctor_string_ref_9822c(ret, t); }

#[inline]
pub unsafe fn Just_string_view(t: string_view) -> Maybe_string_view { Maybe_string_view::new_string_view_ref(t) }

#[inline]
pub unsafe fn Just_vector_UnicodeString(ret: *mut Maybe_vector_UnicodeString, t: *const vector_UnicodeString) {
    Maybe_vector_UnicodeString::ctor(ret, t);
}

#[inline]
pub unsafe fn Just_vector_string(ret: *mut Maybe_vector_string, t: *const vector_string) {
    Maybe_vector_string::ctor(ret, t);
}

#[inline]
pub unsafe fn Just_AnyCalendarKind(t: temporal_rs_AnyCalendarKind) -> Maybe_AnyCalendarKind {
    Maybe_AnyCalendarKind::v8_new_AnyCalendarKind_ref_dee9b(t)
}

#[inline]
pub unsafe fn Just_ArithmeticOverflow(t: temporal_rs_ArithmeticOverflow) -> Maybe_ArithmeticOverflow {
    Maybe_ArithmeticOverflow::v8_new_ArithmeticOverflow_ref_0207c(t)
}

#[inline]
pub unsafe fn Just_Disambiguation(t: temporal_rs_Disambiguation) -> Maybe_Disambiguation {
    Maybe_Disambiguation::v8_new_Disambiguation_ref_0c8c7(t)
}

#[inline]
pub unsafe fn Just_DisplayCalendar(t: temporal_rs_DisplayCalendar) -> Maybe_DisplayCalendar {
    Maybe_DisplayCalendar::new_DisplayCalendar_ref(t)
}

#[inline]
pub unsafe fn Just_DisplayOffset(t: temporal_rs_DisplayOffset) -> Maybe_DisplayOffset {
    Maybe_DisplayOffset::new_DisplayOffset_ref(t)
}

#[inline]
pub unsafe fn Just_DisplayTimeZone(t: temporal_rs_DisplayTimeZone) -> Maybe_DisplayTimeZone {
    Maybe_DisplayTimeZone::new_DisplayTimeZone_ref(t)
}

#[inline]
pub unsafe fn Just_I128Nanoseconds(t: temporal_rs_I128Nanoseconds) -> Maybe_I128Nanoseconds {
    Maybe_I128Nanoseconds::new_I128Nanoseconds_ref(t)
}

#[inline]
pub unsafe fn Just_OffsetDisambiguation(t: temporal_rs_OffsetDisambiguation) -> Maybe_OffsetDisambiguation {
    Maybe_OffsetDisambiguation::new_OffsetDisambiguation_ref(t)
}

#[inline]
pub unsafe fn Just_PartialDate(t: *const temporal_rs_PartialDate) -> Maybe_PartialDate {
    Maybe_PartialDate::new_PartialDate_ref(t)
}

#[inline]
pub unsafe fn Just_PartialDuration(t: *const temporal_rs_PartialDuration) -> Maybe_PartialDuration {
    rt::local!(v_1, Maybe_PartialDuration);
    Maybe_PartialDuration::ctor_PartialDuration_ref(v_1, t);
    *v_1
}

#[inline]
pub unsafe fn Just_PartialTime(t: *const temporal_rs_PartialTime) -> Maybe_PartialTime {
    Maybe_PartialTime::new_PartialTime_ref(t)
}

#[inline]
pub unsafe fn Just_PartialZonedDateTime(t: *const temporal_rs_PartialZonedDateTime) -> Maybe_PartialZonedDateTime {
    rt::local!(v_1, Maybe_PartialZonedDateTime);
    Maybe_PartialZonedDateTime::ctor_PartialZonedDateTime_ref(v_1, t);
    *v_1
}

#[inline]
pub unsafe fn Just_Precision(t: temporal_rs_Precision) -> Maybe_Precision {
    Maybe_Precision::v8_new_Precision_ref_44289(t)
}

#[inline]
pub unsafe fn v8_Just_RoundingMode_RoundingMode_ref_140_72b32(
    t: temporal_rs_RoundingMode,
) -> v8_Maybe_RoundingMode_cbc18 {
    v8_Maybe_RoundingMode_cbc18::new_RoundingMode_ref(t)
}

#[inline]
pub unsafe fn Just_TransitionDirection(t: temporal_rs_TransitionDirection) -> Maybe_TransitionDirection {
    Maybe_TransitionDirection::new_TransitionDirection_ref(t)
}

#[inline]
pub unsafe fn Just_u8(t: u8) -> Maybe_u8 { Maybe_u8::v8_new_u8_ref_6aa3b(t) }

#[inline]
pub unsafe fn Just_u32(t: u32) -> Maybe_u32 { Maybe_u32::v8_new_u32_ref_7a4f6(t) }

#[inline]
pub unsafe fn Just_usize(t: usize) -> Maybe_usize { Maybe_usize::v8_new_usize_ref_d4633(t) }

#[inline]
pub unsafe fn Just_PropertyAttribute(t: PropertyAttribute) -> Maybe_PropertyAttribute {
    Maybe_PropertyAttribute::v8_new_PropertyAttribute_ref_71755(t)
}

#[inline]
pub unsafe fn Just_CaseFirst(t: CaseFirst) -> Maybe_CaseFirst { Maybe_CaseFirst::new_CaseFirst_ref(t) }

#[inline]
pub unsafe fn Just_CurrencyDisplay(t: CurrencyDisplay) -> Maybe_CurrencyDisplay {
    Maybe_CurrencyDisplay::new_CurrencyDisplay_ref(t)
}

#[inline]
pub unsafe fn Just_CurrencySign(t: CurrencySign) -> Maybe_CurrencySign { Maybe_CurrencySign::new_CurrencySign_ref(t) }

#[inline]
pub unsafe fn Just_DateTimeValueRecord(t: DateTimeValueRecord) -> Maybe_DateTimeValueRecord {
    Maybe_DateTimeValueRecord::v8_new_DateTimeValueRecord_ref_27733(t)
}

#[inline]
pub unsafe fn Just_GCOptions(ret: *mut Maybe_GCOptions, t: *const GCOptions) {
    Maybe_GCOptions::v8_ctor_GCOptions_ref_884e2(ret, t);
}

#[inline]
pub unsafe fn Just_Sensitivity(t: Sensitivity) -> Maybe_Sensitivity { Maybe_Sensitivity::new_Sensitivity_ref(t) }

#[inline]
pub unsafe fn Just_SignDisplay(t: SignDisplay) -> Maybe_SignDisplay { Maybe_SignDisplay::new_SignDisplay_ref(t) }

#[inline]
pub unsafe fn v8_Just_Style_Style_ref_140_490e7(t: Style) -> v8_Maybe_Style_4ebe4 {
    v8_Maybe_Style_4ebe4::new_Style_ref(t)
}

#[inline]
pub unsafe fn v8_Just_Style_Style_ref_140_3f2e2(
    t: crate::src::objects::js_number_format::Style,
) -> v8_Maybe_Style_09df2 {
    v8_Maybe_Style_09df2::new_Style_ref(t)
}

#[inline]
pub unsafe fn v8_Just_Type_Type_ref_140_6f793(t: Type) -> v8_Maybe_Type_7f300 { v8_Maybe_Type_7f300::new_Type_ref(t) }

#[inline]
pub unsafe fn Just_UnitDisplay(t: UnitDisplay) -> Maybe_UnitDisplay { Maybe_UnitDisplay::new_UnitDisplay_ref(t) }

#[inline]
pub unsafe fn Just_Usage(t: Usage) -> Maybe_Usage { Maybe_Usage::new_Usage_ref(t) }

#[inline]
pub unsafe fn Just_UseGrouping(t: UseGrouping) -> Maybe_UseGrouping { Maybe_UseGrouping::new_UseGrouping_ref(t) }

#[inline]
pub unsafe fn Just_ElementsKind(t: ElementsKind) -> Maybe_ElementsKind { Maybe_ElementsKind::new_ElementsKind_ref(t) }

#[inline]
pub unsafe fn Just_Value(t: ExternalReferenceEncoder_Value) -> Maybe_Value { Maybe_Value::new_Value_ref(t) }

#[inline]
pub unsafe fn Just_FormatMatcherOption(t: FormatMatcherOption) -> Maybe_FormatMatcherOption {
    Maybe_FormatMatcherOption::new_FormatMatcherOption_ref(t)
}

#[inline]
pub unsafe fn Just_CompactDisplay(t: Intl_CompactDisplay) -> Maybe_CompactDisplay {
    Maybe_CompactDisplay::new_CompactDisplay_ref(t)
}

#[inline]
pub unsafe fn Just_MatcherOption(t: Intl_MatcherOption) -> Maybe_MatcherOption {
    Maybe_MatcherOption::new_MatcherOption_ref(t)
}

#[inline]
pub unsafe fn Just_Notation(t: Intl_Notation) -> Maybe_Notation { Maybe_Notation::new_Notation_ref(t) }

#[inline]
pub unsafe fn Just_NumberFormatDigitOptions(t: *const Intl_NumberFormatDigitOptions) -> Maybe_NumberFormatDigitOptions {
    Maybe_NumberFormatDigitOptions::new_NumberFormatDigitOptions_ref(t)
}

#[inline]
pub unsafe fn v8_Just_RoundingMode_RoundingMode_ref_140_b6653(t: Intl_RoundingMode) -> v8_Maybe_RoundingMode_3f581 {
    v8_Maybe_RoundingMode_3f581::new_RoundingMode_ref(t)
}

#[inline]
pub unsafe fn Just_RoundingPriority(t: Intl_RoundingPriority) -> Maybe_RoundingPriority {
    Maybe_RoundingPriority::new_RoundingPriority_ref(t)
}

#[inline]
pub unsafe fn Just_TrailingZeroDisplay(t: Intl_TrailingZeroDisplay) -> Maybe_TrailingZeroDisplay {
    Maybe_TrailingZeroDisplay::new_TrailingZeroDisplay_ref(t)
}

#[inline]
pub unsafe fn Just_IntlMathematicalValue(t: IntlMathematicalValue) -> Maybe_IntlMathematicalValue {
    Maybe_IntlMathematicalValue::new_IntlMathematicalValue_ref(t)
}

#[inline]
pub unsafe fn Just_DateTimeStyle(t: JSDateTimeFormat_DateTimeStyle) -> Maybe_DateTimeStyle {
    Maybe_DateTimeStyle::new_DateTimeStyle_ref(t)
}

#[inline]
pub unsafe fn Just_HourCycle(t: JSDateTimeFormat_HourCycle) -> Maybe_HourCycle { Maybe_HourCycle::new_HourCycle_ref(t) }

#[inline]
pub unsafe fn Just_Fallback(t: JSDisplayNames_Fallback) -> Maybe_Fallback { Maybe_Fallback::new_Fallback_ref(t) }

#[inline]
pub unsafe fn Just_LanguageDisplay(t: JSDisplayNames_LanguageDisplay) -> Maybe_LanguageDisplay {
    Maybe_LanguageDisplay::new_LanguageDisplay_ref(t)
}

#[inline]
pub unsafe fn v8_Just_Style_Style_ref_140_13c25(t: JSDisplayNames_Style) -> v8_Maybe_Style_6c9a7 {
    v8_Maybe_Style_6c9a7::new_Style_ref(t)
}

#[inline]
pub unsafe fn Just_Display(t: JSDurationFormat_Display) -> Maybe_Display { Maybe_Display::new_Display_ref(t) }

#[inline]
pub unsafe fn Just_FieldStyle(t: JSDurationFormat_FieldStyle) -> Maybe_FieldStyle {
    Maybe_FieldStyle::new_FieldStyle_ref(t)
}

#[inline]
pub unsafe fn v8_Just_Style_Style_ref_140_196a5(t: JSDurationFormat_Style) -> v8_Maybe_Style_0ac02 {
    v8_Maybe_Style_0ac02::new_Style_ref(t)
}

#[inline]
pub unsafe fn v8_Just_Style_Style_ref_140_4ce8b(t: JSListFormat_Style) -> v8_Maybe_Style_93f63 {
    v8_Maybe_Style_93f63::new_Style_ref(t)
}

#[inline]
pub unsafe fn v8_Just_Type_Type_ref_140_1eb3b(t: JSListFormat_Type) -> v8_Maybe_Type_a4402 {
    v8_Maybe_Type_a4402::new_Type_ref(t)
}

#[inline]
pub unsafe fn v8_Just_Type_Type_ref_140_1e0b5(t: JSPluralRules_Type) -> v8_Maybe_Type_49f0e {
    v8_Maybe_Type_49f0e::new_Type_ref(t)
}

#[inline]
pub unsafe fn Just_Numeric(t: JSRelativeTimeFormat_Numeric) -> Maybe_Numeric { Maybe_Numeric::new_Numeric_ref(t) }

#[inline]
pub unsafe fn Just_Granularity(t: JSSegmenter_Granularity) -> Maybe_Granularity {
    Maybe_Granularity::new_Granularity_ref(t)
}

#[inline]
pub unsafe fn Just_SerializationTag(t: SerializationTag) -> Maybe_SerializationTag {
    Maybe_SerializationTag::new_SerializationTag_ref(t)
}

#[inline]
pub unsafe fn Just_ShouldThrow(t: ShouldThrow) -> Maybe_ShouldThrow {
    Maybe_ShouldThrow::v8_new_ShouldThrow_ref_fd62e(t)
}

#[inline]
pub unsafe fn Just_Node_ptr(t: *mut Node) -> Maybe_Node_ptr { Maybe_Node_ptr::new_Node_ptr_ref(t) }

#[inline]
pub unsafe fn Just_Variable(t: Variable) -> Maybe_Variable { Maybe_Variable::new_Variable_ref(t) }

#[inline]
pub unsafe fn Just_DurationRecord(t: *const DurationRecord) -> Maybe_DurationRecord {
    Maybe_DurationRecord::v8_new_DurationRecord_ref_7da12(t)
}

#[inline]
pub unsafe fn Just_TimeDurationRecord(t: *const TimeDurationRecord) -> Maybe_TimeDurationRecord {
    Maybe_TimeDurationRecord::new_TimeDurationRecord_ref(t)
}

#[inline]
pub unsafe fn Just_TimeRecord(t: *const TimeRecord) -> Maybe_TimeRecord { Maybe_TimeRecord::new_TimeRecord_ref(t) }

#[inline]
pub unsafe fn Just_ZDTOptions(t: ZDTOptions) -> Maybe_ZDTOptions { Maybe_ZDTOptions::new_ZDTOptions_ref(t) }

// Don't use forwarding references here but instead use two overloads.
// Forwarding references only work when type deduction takes place, which is not
// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn Just_bool_148(t: bool) -> Maybe_bool { Maybe_bool::v8_new_bool_ref_00abf(t) }

#[inline]
pub unsafe fn Just_f64_148(t: f64) -> Maybe_f64 { Maybe_f64::v8_new_f64_ref_e066c(t) }

#[inline]
pub unsafe fn Just_Formattable_148(ret: *mut Maybe_Formattable, t: *mut Formattable) {
    Maybe_Formattable::v8_ctor_Formattable_ref_fbfdb(ret, t);
}

#[inline]
pub unsafe fn Just_UnicodeString_148(ret: *mut Maybe_UnicodeString, t: *mut UnicodeString) {
    Maybe_UnicodeString::v8_ctor_UnicodeString_ref_26a0a(ret, t);
}

#[inline]
pub unsafe fn Just_FormattedNumber(ret: *mut Maybe_FormattedNumber, t: *mut FormattedNumber) {
    Maybe_FormattedNumber::ctor(ret, t);
}

#[inline]
pub unsafe fn Just_FormattedNumberRange(ret: *mut Maybe_FormattedNumberRange, t: *mut FormattedNumberRange) {
    Maybe_FormattedNumberRange::ctor(ret, t);
}

#[inline]
pub unsafe fn Just_i32_148(t: i32) -> Maybe_i32 { Maybe_i32::v8_new_i32_ref_82d45(t) }

#[inline]
pub unsafe fn Just_isize(t: isize) -> Maybe_isize { Maybe_isize::new_isize_ref(t) }

#[inline]
pub unsafe fn Just_i8(t: i8) -> Maybe_i8 { Maybe_i8::new(t) }

#[inline]
pub unsafe fn Just_optional_f64(t: optional_f64) -> Maybe_optional_f64 { Maybe_optional_f64::new_optional_f64_ref(t) }

#[inline]
pub unsafe fn Just_optional_isize(t: optional_isize) -> Maybe_optional_isize {
    Maybe_optional_isize::new_optional_isize_ref(t)
}

#[inline]
pub unsafe fn Just_optional_Unit(t: optional_Unit) -> Maybe_optional_Unit {
    Maybe_optional_Unit::new_optional_Unit_ref(t)
}

#[inline]
pub unsafe fn Just_a832(t: pair_base64_options_1346) -> Maybe_ce25 { Maybe_ce25::new_pair_base64_options_1346_ref(t) }

#[inline]
pub unsafe fn Just_span_const_u8(t: span_const_u8) -> Maybe_span_const_u8 {
    Maybe_span_const_u8::new_span_const_u8_ref(t)
}

#[inline]
pub unsafe fn Just_string_148(ret: *mut Maybe_string, t: *mut string) {
    Maybe_string::v8_ctor_string_ref_828d6(ret, t);
}

#[inline]
pub unsafe fn Just_unique_ptr_Duration(t: *mut unique_ptr_Duration) -> Maybe_unique_ptr_Duration {
    Maybe_unique_ptr_Duration::new_unique_ptr_Duration_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_Instant(t: *mut unique_ptr_Instant) -> Maybe_unique_ptr_Instant {
    Maybe_unique_ptr_Instant::new_unique_ptr_Instant_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_ParsedDate(t: *mut unique_ptr_ParsedDate) -> Maybe_unique_ptr_ParsedDate {
    Maybe_unique_ptr_ParsedDate::new_unique_ptr_ParsedDate_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_ParsedDateTime(t: *mut unique_ptr_ParsedDateTime) -> Maybe_unique_ptr_ParsedDateTime {
    Maybe_unique_ptr_ParsedDateTime::new_unique_ptr_ParsedDateTime_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_ParsedZonedDateTime(
    t: *mut unique_ptr_ParsedZonedDateTime,
) -> Maybe_unique_ptr_ParsedZonedDateTime {
    Maybe_unique_ptr_ParsedZonedDateTime::new_unique_ptr_ParsedZonedDateTime_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_PlainDate(t: *mut unique_ptr_PlainDate) -> Maybe_unique_ptr_PlainDate {
    Maybe_unique_ptr_PlainDate::new_unique_ptr_PlainDate_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_PlainDateTime(t: *mut unique_ptr_PlainDateTime) -> Maybe_unique_ptr_PlainDateTime {
    Maybe_unique_ptr_PlainDateTime::new_unique_ptr_PlainDateTime_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_PlainMonthDay(t: *mut unique_ptr_PlainMonthDay) -> Maybe_unique_ptr_PlainMonthDay {
    Maybe_unique_ptr_PlainMonthDay::new_unique_ptr_PlainMonthDay_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_PlainTime(t: *mut unique_ptr_PlainTime) -> Maybe_unique_ptr_PlainTime {
    Maybe_unique_ptr_PlainTime::new_unique_ptr_PlainTime_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_PlainYearMonth(t: *mut unique_ptr_PlainYearMonth) -> Maybe_unique_ptr_PlainYearMonth {
    Maybe_unique_ptr_PlainYearMonth::new_unique_ptr_PlainYearMonth_ref(t)
}

#[inline]
pub unsafe fn Just_unique_ptr_ZonedDateTime(t: *mut unique_ptr_ZonedDateTime) -> Maybe_unique_ptr_ZonedDateTime {
    Maybe_unique_ptr_ZonedDateTime::new_unique_ptr_ZonedDateTime_ref(t)
}

#[inline]
pub unsafe fn Just_vector_string_148(ret: *mut Maybe_vector_string, t: *mut vector_string) {
    *ret = Maybe_vector_string::new_vector_string_ref(t);
}

#[inline]
pub unsafe fn Just_vector_u8(ret: *mut Maybe_vector_u8, t: *mut vector_u8) {
    *ret = Maybe_vector_u8::new_vector_u8_ref(t);
}

#[inline]
pub unsafe fn Just_AnyCalendarKind_148(t: temporal_rs_AnyCalendarKind) -> Maybe_AnyCalendarKind {
    Maybe_AnyCalendarKind::v8_new_AnyCalendarKind_ref_329f4(t)
}

#[inline]
pub unsafe fn Just_ArithmeticOverflow_148(t: temporal_rs_ArithmeticOverflow) -> Maybe_ArithmeticOverflow {
    Maybe_ArithmeticOverflow::v8_new_ArithmeticOverflow_ref_a089d(t)
}

#[inline]
pub unsafe fn Just_DifferenceSettings(t: *mut temporal_rs_DifferenceSettings) -> Maybe_DifferenceSettings {
    Maybe_DifferenceSettings::new_DifferenceSettings_ref(t)
}

#[inline]
pub unsafe fn Just_Disambiguation_148(t: temporal_rs_Disambiguation) -> Maybe_Disambiguation {
    Maybe_Disambiguation::v8_new_Disambiguation_ref_35910(t)
}

#[inline]
pub unsafe fn Just_OwnedRelativeTo(t: *mut temporal_rs_OwnedRelativeTo) -> Maybe_OwnedRelativeTo {
    Maybe_OwnedRelativeTo::new_OwnedRelativeTo_ref(t)
}

#[inline]
pub unsafe fn Just_PartialDateTime(t: *mut temporal_rs_PartialDateTime) -> Maybe_PartialDateTime {
    Maybe_PartialDateTime::new_PartialDateTime_ref(t)
}

#[inline]
pub unsafe fn Just_Precision_148(t: temporal_rs_Precision) -> Maybe_Precision {
    Maybe_Precision::v8_new_Precision_ref_f7d42(t)
}

#[inline]
pub unsafe fn Just_TimeZone(t: *mut temporal_rs_TimeZone) -> Maybe_TimeZone { Maybe_TimeZone::new(t) }

#[inline]
pub unsafe fn Just_u8_ptr(t: *mut u8) -> Maybe_u8_ptr { Maybe_u8_ptr::new_u8_ptr_ref(t) }

#[inline]
pub unsafe fn Just_u8_148(t: u8) -> Maybe_u8 { Maybe_u8::v8_new_u8_ref_0a721(t) }

#[inline]
pub unsafe fn Just_u32_148(t: u32) -> Maybe_u32 { Maybe_u32::v8_new_u32_ref_88584(t) }

#[inline]
pub unsafe fn Just_usize_148(t: usize) -> Maybe_usize { Maybe_usize::v8_new_usize_ref_d90e8(t) }

#[inline]
pub unsafe fn Just_PropertyAttribute_148(t: PropertyAttribute) -> Maybe_PropertyAttribute {
    Maybe_PropertyAttribute::v8_new_PropertyAttribute_ref_a98ab(t)
}

#[inline]
pub unsafe fn Just_Vector_const_u8(t: Vector_const_u8) -> Maybe_Vector_const_u8 {
    Maybe_Vector_const_u8::new_Vector_const_u8_ref(t)
}

#[inline]
pub unsafe fn Just_Vector_const_u16(t: Vector_const_u16) -> Maybe_Vector_const_u16 {
    Maybe_Vector_const_u16::new_Vector_const_u16_ref(t)
}

#[inline]
pub unsafe fn Just_DebugAsyncActionType(t: DebugAsyncActionType) -> Maybe_DebugAsyncActionType {
    Maybe_DebugAsyncActionType::new_DebugAsyncActionType_ref(t)
}

#[inline]
pub unsafe fn Just_PropertyDescriptor(t: *mut PropertyDescriptor) -> Maybe_PropertyDescriptor {
    Maybe_PropertyDescriptor::new_PropertyDescriptor_ref(t)
}

#[inline]
pub unsafe fn Just_Type_148(t: WasmScript_DebugSymbols_Type) -> v8_Maybe_Type_d86c1 {
    v8_Maybe_Type_d86c1::new_Type_ref(t)
}

#[inline]
pub unsafe fn Just_DateTimeValueRecord_148(t: DateTimeValueRecord) -> Maybe_DateTimeValueRecord {
    Maybe_DateTimeValueRecord::v8_new_DateTimeValueRecord_ref_623b5(t)
}

#[inline]
pub unsafe fn Just_DurationUnitOptions(t: DurationUnitOptions) -> Maybe_DurationUnitOptions {
    Maybe_DurationUnitOptions::new_DurationUnitOptions_ref(t)
}

#[inline]
pub unsafe fn Just_GCOptions_148(ret: *mut Maybe_GCOptions, t: *mut GCOptions) {
    Maybe_GCOptions::v8_ctor_GCOptions_ref_141ff(ret, t);
}

#[inline]
pub unsafe fn Just_ComparisonResult(t: ComparisonResult) -> Maybe_ComparisonResult {
    Maybe_ComparisonResult::new_ComparisonResult_ref(t)
}

#[inline]
pub unsafe fn Just_Ptr(t: *mut CppGCManaged_PlainTime_Ptr) -> Maybe_Ptr { Maybe_Ptr::new(t) }

#[inline]
pub unsafe fn Just_InterceptorResult(t: InterceptorResult) -> Maybe_InterceptorResult {
    Maybe_InterceptorResult::new_InterceptorResult_ref(t)
}

#[inline]
pub unsafe fn Just_ResolvedLocale(ret: *mut Maybe_ResolvedLocale, t: *mut Intl_ResolvedLocale) {
    Maybe_ResolvedLocale::ctor_ResolvedLocale_ref(ret, t);
}

#[inline]
pub unsafe fn Just_PropertyAttributes(t: PropertyAttributes) -> Maybe_PropertyAttributes {
    Maybe_PropertyAttributes::new_PropertyAttributes_ref(t)
}

#[inline]
pub unsafe fn Just_ShouldThrow_148(t: ShouldThrow) -> Maybe_ShouldThrow {
    Maybe_ShouldThrow::v8_new_ShouldThrow_ref_855ab(t)
}

#[inline]
pub unsafe fn Just_OuterContext(t: OuterContext) -> Maybe_OuterContext { Maybe_OuterContext::new_OuterContext_ref(t) }

#[inline]
pub unsafe fn Just_CombinedRecord(ret: *mut Maybe_CombinedRecord, t: *mut CombinedRecord) {
    Maybe_CombinedRecord::ctor_CombinedRecord_ref(ret, t);
}

#[inline]
pub unsafe fn Just_DurationRecord_148(t: *mut DurationRecord) -> Maybe_DurationRecord {
    Maybe_DurationRecord::v8_new_DurationRecord_ref_2beb7(t)
}

#[inline]
pub unsafe fn Just_RelativeTo(t: *mut RelativeTo) -> Maybe_RelativeTo { Maybe_RelativeTo::new_RelativeTo_ref(t) }

// A template specialization of Maybe<T> for the case of T = void.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_void {
    pub is_valid_: bool,
}

impl Maybe_void {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_valid_: false } }

    #[inline]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { is_valid_: false } }

    #[inline(always)]
    pub unsafe fn IsNothing(self) -> bool { !self.is_valid_ }

    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.IsNothing() }

    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.is_valid_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_void_JustTag {
    pub _empty: u8,
}

impl Maybe_void {
    #[inline]
    pub unsafe fn new_JustTag(p1: Maybe_void_JustTag) -> Self { Self { is_valid_: true } }
}

#[inline]
pub unsafe fn JustVoid() -> Maybe_void { Maybe_void::new_JustTag(rt::zeroed!(Maybe_void_JustTag)) }
