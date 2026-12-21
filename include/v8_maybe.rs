// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::lib::memory::{DestroyAt, OperatorDelete, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::common::globals::{InterceptorResult, ShouldThrow};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::v8_maybe_unittest::Movable;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::ArithmeticOverflow;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::Disambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::DisplayCalendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::DisplayOffset;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::DisplayTimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::OffsetDisambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::RoundingMode;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::TransitionDirection;
#[cfg(feature = "v8")]
use crate::src::api::api::from_just_is_nothing;
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoderValue;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::js_context_specialization::OuterContext;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::PropertyDescriptor;
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::DebugAsyncActionType;
#[cfg(feature = "v8")]
use crate::src::extensions::gc_extension::GCOptions;
#[cfg(feature = "v8")]
use crate::src::objects::{js_number_format, js_temporal_objects};
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::{
    CompactDisplay, IntlNotation, IntlRoundingMode, MatcherOption, NumberFormatDigitOptions, ResolvedLocale,
    RoundingPriority, TrailingZeroDisplay,
};
#[cfg(feature = "v8")]
use crate::src::objects::js_break_iterator::MakeType;
#[cfg(feature = "v8")]
use crate::src::objects::js_collator::{CaseFirst, Sensitivity, Usage};
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{DateTimeStyle, FormatMatcherOption, HourCycle};
#[cfg(feature = "v8")]
use crate::src::objects::js_display_names::{JSDisplayNamesFallback, JSDisplayNamesStyle, LanguageDisplay, Type};
#[cfg(feature = "v8")]
use crate::src::objects::js_duration_format::{FieldStyle, JSDurationFormatDisplay, JSDurationFormatStyle};
#[cfg(feature = "v8")]
use crate::src::objects::js_list_format::{JSListFormatStyle, JSListFormatType};
#[cfg(feature = "v8")]
use crate::src::objects::js_number_format::{
    CurrencyDisplay, CurrencySign, IntlMathematicalValue, SignDisplay, UnitDisplay,
};
#[cfg(feature = "v8")]
use crate::src::objects::js_plural_rules::JSPluralRulesType;
#[cfg(feature = "v8")]
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormatNumeric, Style};
#[cfg(feature = "v8")]
use crate::src::objects::js_segmenter::JSSegmenterGranularity;
#[cfg(feature = "v8")]
use crate::src::objects::js_temporal_objects::{CombinedRecord, MoveTo, New_2};
#[cfg(feature = "v8")]
use crate::src::objects::objects::ComparisonResult;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::LanguageMode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::BigInt;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeType {
    pub _empty: u8,
}

pub const NULL_MAYBE: NullMaybeType = NullMaybeType { _empty: 0 };

/// A simple Maybe type, representing an object which may or may not have a
/// value, see https://hackage.haskell.org/package/base/docs/Data-Maybe.html.
///
/// If an API method returns a Maybe<>, the API method can potentially fail
/// either because an exception is thrown, or because an exception is pending,
/// e.g. because a previous API call threw an exception that hasn't been caught
/// yet, or because a TerminateExecution exception was thrown. In that case, a
/// "Nothing" value is returned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe<T> {
    pub has_value: bool,
    pub value: T,
}

impl<T: Copy> Maybe<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        T: OperatorDelete,
    {
        self.value.destroy_3();
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type_2(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: unique_ptr::new() }
    }

    /// Converts this Maybe<> to a value of type T, moving out of it. If this
    /// Maybe<> is nothing (empty), |false| is returned and |out| is left
    /// untouched.
    #[inline(always)]
    pub unsafe fn move_to(&self, out: Ptr<unique_ptr<T, default_delete<T>>>) -> bool
    where
        T: OperatorDelete,
    {
        if self.is_just() {
            out.assign_move_unique_ptr_move_2(self.value.p());
        }
        self.is_just()
    }
}

impl<T: Copy> Maybe<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Ptr<T>: DestroyAt<()>,
    {
        self.value.destroy_2();
    }
}

impl Maybe<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { has_value: false, value: 0 } }
}

impl<T: Copy> Maybe<Ptr<T>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { has_value: false, value: Ptr::null() } }
}

impl<T: Copy> Maybe<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { has_value: false, value: <T as New>::new() }
    }

    #[inline]
    pub unsafe fn new_3() -> Self { Self { has_value: false, value: rt::zeroed::<T>() } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type(p1: NullMaybeType) -> Self
    where
        T: New,
    {
        Self { has_value: false, value: <T as New>::new() }
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: rt::room::<T>() }
    }

    #[inline(always)]
    pub unsafe fn is_nothing(self) -> bool { !self.has_value }

    #[inline(always)]
    pub unsafe fn is_nothing_2(&self) -> bool { !self.has_value }

    #[inline(always)]
    pub unsafe fn is_just(self) -> bool { self.has_value }

    #[inline(always)]
    pub unsafe fn is_just_2(&self) -> bool { self.has_value }

    /// Same as is_nothing(). It's useful for unified handling of empty states
    /// with v8::MaybeLocal<T>.
    #[inline(always)]
    pub unsafe fn is_empty(self) -> bool { self.is_nothing() }

    #[inline(always)]
    pub unsafe fn is_empty_2(&self) -> bool { self.is_nothing_2() }

    /// An alias for |from_just|. Will crash if the Maybe<> is nothing.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn to_checked(&self) -> T { self.from_just() }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), |false| is returned and |out| is left untouched.
    #[inline(always)]
    pub unsafe fn to(&self, out: Ptr<T>) -> bool {
        if self.is_just() {
            *out.m() = self.value;
        }
        self.is_just()
    }

    #[inline(always)]
    pub unsafe fn to_ptr(&self, out: Ptr<T>) -> bool {
        if self.is_just_2() {
            *out.m() = self.value;
        }
        self.is_just_2()
    }

    #[inline(always)]
    pub unsafe fn move_to_ptr(&self, out: Ptr<T>) -> bool {
        if self.is_just() {
            *out.m() = self.value;
        }
        self.is_just()
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_just(&self) -> T {
        if !self.is_just() {
            from_just_is_nothing();
        }
        self.value
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_just_2(&self) -> T {
        if !self.is_just_2() {
            from_just_is_nothing();
        }
        self.value
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_just_move(&self) -> T {
        if !self.is_just() {
            from_just_is_nothing();
        }
        self.value
    }

    /// Converts this Maybe<> to a value of type T, using a default value if this
    /// Maybe<> is nothing (empty).
    #[inline(always)]
    pub unsafe fn from_maybe(self, default_value: Ptr<T>) -> T {
        if self.has_value { self.value } else { *default_value }
    }

    #[inline]
    pub unsafe fn with_value(t: T) -> Self { Self { has_value: true, value: t } }

    #[inline]
    pub unsafe fn with_value_2(t: Ptr<T>) -> Self { Self { has_value: true, value: *t } }

    #[inline]
    pub unsafe fn construct_with_value(&self, t: Ptr<T>) {
        self.m().has_value = true;
        self.m().value = *t;
    }

    #[inline]
    pub unsafe fn with_move_move(t: T) -> Self { Self { has_value: true, value: t } }

    #[inline]
    pub unsafe fn with_move(t: Ptr<T>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { has_value: true, value: <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(t) }
    }

    #[inline]
    pub unsafe fn with_move_move_2(t: Ptr<T>) -> Self { Self { has_value: true, value: *t } }
}

impl Maybe<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type_2(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: 0 }
    }
}

impl<T: Copy> Maybe<optional_2<T>> {
    #[inline(always)]
    pub unsafe fn to_optional(&self, out: Ptr<optional_2<T>>) -> bool {
        if self.is_just_2() {
            out.assign_optional(self.value.p());
        }
        self.is_just_2()
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<MakeType> as New: new() -> Self = Self::new_make_type);
#[cfg(feature = "v8")]
rt::forward!(Maybe<bool> as New: new() -> Self = Self::new_bool);
#[cfg(feature = "v8")]
rt::forward!(Maybe<f64> as New: new() -> Self = Self::new_f64);
#[cfg(feature = "cctest")]
rt::forward!(Maybe<f32> as New: new() -> Self = Self::new_f32);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Locale> as Construct: construct(&self) = Self::construct);
#[cfg(feature = "v8")]
rt::forward!(Maybe<i32> as New: new() -> Self = Self::new_i32);
#[cfg(feature = "v8")]
rt::forward!(Maybe<isize> as New: new() -> Self = Self::new_isize);

impl New for Maybe<usize> {
    #[inline(always)]
    unsafe fn new() -> Self { Maybe::<usize>::new_2() }
}

impl<T: Copy> New for Maybe<Ptr<T>> {
    #[inline(always)]
    unsafe fn new() -> Self { Maybe::<Ptr<T>>::new_2() }
}

rt::forward!(Maybe<optional_2<u32>> as New: new() -> Self = Self::new);
rt::forward!(Maybe<pair<usize, usize>> as New: new() -> Self = Self::new);
rt::forward!(Maybe<span<u8>> as New: new() -> Self = Self::new);
rt::forward!(Maybe<string> as New: new() -> Self = Self::new);
rt::forward!(Maybe<string_view> as New: new() -> Self = Self::new);

impl<T: Copy> New for Maybe<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn new() -> Self { Maybe::<vector<T, allocator<T>>>::new() }
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<ArithmeticOverflow> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Disambiguation> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<DisplayCalendar> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<DisplayOffset> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<DisplayTimeZone> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<OffsetDisambiguation> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<RoundingMode> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<TransitionDirection> as New: new() -> Self = Self::new);
#[cfg(feature = "cctest")]
rt::forward!(Maybe<Local<BigInt>> as New: new() -> Self = Self::new);

#[cfg(feature = "v8")]
impl<T: Copy> New for Maybe<Vector<T>> {
    #[inline(always)]
    unsafe fn new() -> Self { Maybe::<Vector<T>>::new() }
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<PropertyDescriptor> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<GCOptions> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ExternalReferenceEncoderValue> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<IntlMathematicalValue> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<OuterContext> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Variable> as New: new() -> Self = Self::new);
#[cfg(feature = "v8")]
rt::forward!(Maybe<pair<MeasureUnit, MeasureUnit>> as Construct: construct(&self) = Self::construct);

impl New for Maybe<u8> {
    #[inline(always)]
    unsafe fn new() -> Self { Maybe::<u8>::new_2() }
}

impl New for Maybe<u32> {
    #[inline(always)]
    unsafe fn new() -> Self { Maybe::<u32>::new_2() }
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<DebugAsyncActionType> as New: new() -> Self = Self::new_debug_async_action_type);
#[cfg(feature = "v8")]
rt::forward!(Maybe<CaseFirst> as New: new() -> Self = Self::new_case_first);
#[cfg(feature = "v8")]
rt::forward!(Maybe<CurrencyDisplay> as New: new() -> Self = Self::new_currency_display);
#[cfg(feature = "v8")]
rt::forward!(Maybe<CurrencySign> as New: new() -> Self = Self::new_currency_sign);
#[cfg(feature = "unittests")]
rt::forward!(Maybe<Movable> as New: new() -> Self = Self::new_3);
#[cfg(feature = "v8")]
rt::forward!(Maybe<NumberFormatDigitOptions> as New: new() -> Self = Self::new_3);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Sensitivity> as New: new() -> Self = Self::new_sensitivity);
#[cfg(feature = "v8")]
rt::forward!(Maybe<SignDisplay> as New: new() -> Self = Self::new_sign_display);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Style> as New: new() -> Self = Self::new_style);
#[cfg(feature = "v8")]
rt::forward!(Maybe<js_number_format::Style> as New: new() -> Self = Self::new_style);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Type> as New: new() -> Self = Self::new_type);
#[cfg(feature = "v8")]
rt::forward!(Maybe<UnitDisplay> as New: new() -> Self = Self::new_unit_display);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Usage> as New: new() -> Self = Self::new_usage);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ComparisonResult> as New: new() -> Self = Self::new_comparison_result);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ElementsKind> as New: new() -> Self = Self::new_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(Maybe<FormatMatcherOption> as New: new() -> Self = Self::new_format_matcher_option);
#[cfg(feature = "v8")]
rt::forward!(Maybe<InterceptorResult> as New: new() -> Self = Self::new_interceptor_result);
#[cfg(feature = "v8")]
rt::forward!(Maybe<CompactDisplay> as New: new() -> Self = Self::new_compact_display);
#[cfg(feature = "v8")]
rt::forward!(Maybe<MatcherOption> as New: new() -> Self = Self::new_matcher_option);
#[cfg(feature = "v8")]
rt::forward!(Maybe<IntlNotation> as New: new() -> Self = Self::new_intl_notation);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ResolvedLocale> as Construct: construct(&self) = Self::construct);
#[cfg(feature = "v8")]
rt::forward!(Maybe<IntlRoundingMode> as New: new() -> Self = Self::new_rounding_mode);
#[cfg(feature = "v8")]
rt::forward!(Maybe<RoundingPriority> as New: new() -> Self = Self::new_rounding_priority);
#[cfg(feature = "v8")]
rt::forward!(Maybe<TrailingZeroDisplay> as New: new() -> Self = Self::new_trailing_zero_display);
#[cfg(feature = "v8")]
rt::forward!(Maybe<DateTimeStyle> as New: new() -> Self = Self::new_date_time_style);
#[cfg(feature = "v8")]
rt::forward!(Maybe<HourCycle> as New: new() -> Self = Self::new_hour_cycle);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSDisplayNamesFallback> as New: new() -> Self = Self::new_js_display_names_fallback);
#[cfg(feature = "v8")]
rt::forward!(Maybe<LanguageDisplay> as New: new() -> Self = Self::new_language_display);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSDisplayNamesStyle> as New: new() -> Self = Self::new_js_display_names_style);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSDurationFormatDisplay> as New: new() -> Self = Self::new_js_duration_format_display);
#[cfg(feature = "v8")]
rt::forward!(Maybe<FieldStyle> as New: new() -> Self = Self::new_field_style);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSDurationFormatStyle> as New: new() -> Self = Self::new_js_duration_format_style);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSListFormatStyle> as New: new() -> Self = Self::new_js_list_format_style);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSListFormatType> as New: new() -> Self = Self::new_js_list_format_type);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSPluralRulesType> as New: new() -> Self = Self::new_js_plural_rules_type);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSRelativeTimeFormatNumeric> as New: new() -> Self = Self::new_js_relative_time_format_numeric);
#[cfg(feature = "v8")]
rt::forward!(Maybe<JSSegmenterGranularity> as New: new() -> Self = Self::new_js_segmenter_granularity);
#[cfg(feature = "builtins")]
rt::forward!(Maybe<LanguageMode> as New: new() -> Self = Self::new_language_mode);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ShouldThrow> as New: new() -> Self = Self::new_should_throw);
#[cfg(feature = "v8")]
rt::forward!(Maybe<bool> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Self::from_null_maybe_type_bool);
#[cfg(feature = "v8")]
rt::forward!(Maybe<f64> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Self::from_null_maybe_type_f64);
#[cfg(feature = "v8")]
rt::forward!(Maybe<i32> as New_2: new(p1: NullMaybeType) -> Self = Self::from_null_maybe_type_i32);
#[cfg(feature = "v8")]
rt::forward!(Maybe<isize> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Self::from_null_maybe_type_isize);
#[cfg(feature = "v8")]
rt::forward!(Maybe<i8> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Self::from_null_maybe_type_i8);
#[cfg(feature = "v8")]
rt::forward!(Maybe<u8> as New_2: new(p1: NullMaybeType) -> Self = Self::from_null_maybe_type_u8);
#[cfg(feature = "v8")]
rt::forward!(Maybe<bool> as MoveTo<bool>: move_to(&self, out: Ptr<bool>) -> bool = Self::move_to_ptr);
#[cfg(feature = "v8")]
rt::forward!(Maybe<f64> as MoveTo<f64>: move_to(&self, out: Ptr<f64>) -> bool = Self::move_to_ptr);
#[cfg(feature = "v8")]
rt::forward!(Maybe<TimeZone> as MoveTo<TimeZone>: move_to(&self, out: Ptr<TimeZone>) -> bool = Self::move_to);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Formattable> as ConstructWithFormattableCopy<Formattable>: construct(&self, t: Ptr<Formattable>) = Self::construct_with_value_formattable);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Locale> as ConstructWithFormattableCopy<Locale>: construct(&self, t: Ptr<Locale>) = Self::construct_with_value_locale);
#[cfg(feature = "v8")]
rt::forward!(Maybe<UnicodeString> as ConstructWithFormattableCopy<UnicodeString>: construct(&self, t: Ptr<UnicodeString>) = Self::construct_with_value_unicode_string);
#[cfg(feature = "v8")]
rt::forward!(Maybe<LocalizedNumberRangeFormatter> as ConstructWithFormattableCopy<LocalizedNumberRangeFormatter>: construct(&self, t: Ptr<LocalizedNumberRangeFormatter>) = Self::construct_with_value_localized_number_range_formatter);
#[cfg(feature = "v8")]
rt::forward!(Maybe<pair<MeasureUnit, MeasureUnit>> as ConstructWithFormattableCopy<pair<MeasureUnit, MeasureUnit>>: construct(&self, t: Ptr<pair<MeasureUnit, MeasureUnit>>) = Self::construct_with_value_measure_unit);
#[cfg(feature = "v8")]
rt::forward!(Maybe<string> as NewWithUnicodeString<string>: new(t: Ptr<string>) -> Self = Self::with_value_string_basic_string);
#[cfg(feature = "v8")]
rt::forward!(Maybe<vector<UnicodeString, allocator<UnicodeString>>> as NewWithUnicodeString<vector<UnicodeString, allocator<UnicodeString>>>: new(t: Ptr<vector<UnicodeString, allocator<UnicodeString>>>) -> Self = Self::with_value_unicode_string);
#[cfg(feature = "v8")]
rt::forward!(Maybe<vector<string, allocator<string>>> as NewWithUnicodeString<vector<string, allocator<string>>>: new(t: Ptr<vector<string, allocator<string>>>) -> Self = Self::with_value_string_vector);
#[cfg(feature = "v8")]
rt::forward!(Maybe<GCOptions> as NewWithUnicodeString<GCOptions>: new(t: Ptr<GCOptions>) -> Self = Self::with_value_gc_options);

pub trait NewWithZone<T, const N: bool, U, V, W, const M: bool>: Sized {
    unsafe fn new(zone: T) -> Self;
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<Formattable> as ConstructWithFormattable<Formattable>: construct(&self, t: Ptr<Formattable>) = Self::construct_with_move);
#[cfg(feature = "v8")]
rt::forward!(Maybe<UnicodeString> as ConstructWithFormattable<UnicodeString>: construct(&self, t: Ptr<UnicodeString>) = Self::construct_with_move);
#[cfg(feature = "v8")]
rt::forward!(Maybe<FormattedNumber> as ConstructWithFormattable<FormattedNumber>: construct(&self, t: Ptr<FormattedNumber>) = Self::construct_with_move);
#[cfg(feature = "v8")]
rt::forward!(Maybe<FormattedNumberRange> as ConstructWithFormattable<FormattedNumberRange>: construct(&self, t: Ptr<FormattedNumberRange>) = Self::construct_with_move);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ResolvedLocale> as ConstructWithFormattable<ResolvedLocale>: construct(&self, t: Ptr<ResolvedLocale>) = Self::construct_with_move);
#[cfg(feature = "v8")]
rt::forward!(Maybe<CombinedRecord> as ConstructWithFormattable<CombinedRecord>: construct(&self, t: Ptr<CombinedRecord>) = Self::construct_with_move);

pub trait Construct: Sized {
    unsafe fn construct(&self);
}

#[inline]
pub unsafe fn nothing<T: Copy>() -> Maybe<T>
where
    Maybe<T>: New,
{
    <Maybe<T> as New>::new()
}

#[inline]
pub unsafe fn nothing_3<T: Copy>(ret: Ptr<Maybe<T>>)
where
    Maybe<T>: Construct,
{
    ret.write_bytes(0, 1);
    <Maybe<T> as Construct>::construct(&ret);
}

#[inline]
pub unsafe fn nothing_2<T: Copy>(ret: Ptr<Maybe<T>>)
where
    T: New,
{
    *ret.m() = Maybe::<T>::new();
}

pub trait ConstructWithFormattableCopy<T>: Sized {
    unsafe fn construct(&self, t: Ptr<T>);
}

pub trait NewWithUnicodeString<T>: Sized {
    unsafe fn new(t: Ptr<T>) -> Self;
}

#[inline]
pub unsafe fn just_copy<T: Copy>(t: T) -> Maybe<T> { Maybe::with_value(t) }

#[inline]
pub unsafe fn just_copy_2<T: Copy>(ret: Ptr<Maybe<T>>, t: Ptr<T>)
where
    Maybe<T>: ConstructWithFormattableCopy<T>,
{
    <Maybe<T> as ConstructWithFormattableCopy<T>>::construct(&ret, t);
}

#[inline]
pub unsafe fn just_copy_3<T: Copy>(ret: Ptr<Maybe<T>>, t: Ptr<T>)
where
    Maybe<T>: NewWithUnicodeString<T>,
{
    *ret.m() = <Maybe<T> as NewWithUnicodeString<T>>::new(t);
}

#[inline]
pub unsafe fn just_copy_4<T: Copy>(t: Ptr<T>) -> Maybe<T> { Maybe::with_value_2(t) }

#[inline]
pub unsafe fn just_copy_5<T: Copy>(t: Ptr<T>) -> Maybe<T> {
    rt::local!(v = Maybe::<T>::construct_with_value(t));
    *v
}

pub trait ConstructWithFormattable<T>: Sized {
    unsafe fn construct(&self, t: Ptr<T>);
}

/// Don't use forwarding references here but instead use two overloads.
/// Forwarding references only work when type deduction takes place, which is not
/// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn just<T: Copy>(t: T) -> Maybe<T> { Maybe::with_move_move(t) }

#[inline]
pub unsafe fn just_3<T: Copy>(ret: Ptr<Maybe<T>>, t: Ptr<T>)
where
    Maybe<T>: ConstructWithFormattable<T>,
{
    <Maybe<T> as ConstructWithFormattable<T>>::construct(&ret, t);
}

#[inline]
pub unsafe fn just_5<T: Copy>(ret: Ptr<Maybe<T>>, t: Ptr<T>)
where
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    *ret.m() = Maybe::<T>::with_move(t);
}

#[inline]
pub unsafe fn just_2<T: Copy>(t: Ptr<T>) -> Maybe<T>
where
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    Maybe::<T>::with_move(t)
}

#[inline]
pub unsafe fn just_4<T: Copy>(t: Ptr<T>) -> Maybe<T> { Maybe::with_move_move_2(t) }

/// A template specialization of Maybe<T> for the case of T = void.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeVoid {
    pub is_valid: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JustTag {
    pub _empty: u8,
}

impl MaybeVoid {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_valid: false } }

    #[inline]
    pub unsafe fn from_null_maybe_type(p1: NullMaybeType) -> Self { Self { is_valid: false } }

    #[inline(always)]
    pub unsafe fn is_nothing(self) -> bool { !self.is_valid }

    #[inline(always)]
    pub unsafe fn is_empty(self) -> bool { self.is_nothing() }

    #[inline(always)]
    pub unsafe fn is_just(self) -> bool { self.is_valid }

    #[inline]
    pub unsafe fn with_just_tag(p1: JustTag) -> Self { Self { is_valid: true } }
}

#[inline]
pub unsafe fn just_void() -> MaybeVoid { MaybeVoid::with_just_tag(rt::zeroed!(JustTag)) }
