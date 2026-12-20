// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::experimental::redline::fast::scope;
use crate::imports::{
    assign_formattable, construct_3, construct_5, construct_copy, construct_copy_formattable,
    construct_copy_localized_number_range_formatter, construct_copy_unicode_string, construct_move_formatted_number,
    construct_move_formatted_number_range, construct_move_unicode_string, destroy_10, destroy_13, destroy_19,
    destroy_20, destroy_29, destroy_30,
};
use crate::lib::memory::{
    UniquePtrDuration, UniquePtrInstant, UniquePtrParsedDate, UniquePtrParsedDateTime, UniquePtrParsedZonedDateTime,
    UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay, UniquePtrPlainTime, UniquePtrPlainYearMonth,
    UniquePtrZonedDateTime, allocator, default_delete, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringAllocator, VectorUnicodeString, VectorWasmType, vector};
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
use crate::src::objects::string_forwarding_table::OperatorDelete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeType {
    pub _empty: u8,
}

pub const NULL_MAYBE: NullMaybeType = NullMaybeType { _empty: 0 };

/// *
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

impl Maybe<Formattable> {
    #[inline]
    pub unsafe fn destroy_formattable(this: *mut Self) { destroy_19(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type_formattable(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value = false;
        construct_5(&raw mut (*this).value);
    }

    /// *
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
    pub unsafe fn construct_with_t_formattable(this: *mut Self, t: *const Formattable) {
        (*this).has_value = true;
        construct_copy_formattable(&raw mut (*this).value, t);
    }

    #[inline]
    pub unsafe fn construct_with_t_move_formattable(this: *mut Self, t: *mut Formattable) {
        (*this).has_value = true;
        construct_copy_formattable(&raw mut (*this).value, t);
    }
}

impl Maybe<Locale> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) { destroy_10(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn construct_locale(this: *mut Self) {
        (*this).has_value = false;
        construct_3(&raw mut (*this).value);
    }

    /// *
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
    pub unsafe fn construct_with_t_locale(this: *mut Self, t: *const Locale) {
        (*this).has_value = true;
        construct_copy(&raw mut (*this).value, t);
    }
}

impl Maybe<UnicodeString> {
    #[inline]
    pub unsafe fn destroy_unicode_string(this: *mut Self) { destroy_13(&raw mut (*this).value); }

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
    pub unsafe fn construct_with_t_unicode_string(this: *mut Self, t: *const UnicodeString) {
        (*this).has_value = true;
        construct_copy_unicode_string(&raw mut (*this).value, t);
    }

    #[inline]
    pub unsafe fn construct_with_t_move_unicode_string(this: *mut Self, t: *mut UnicodeString) {
        (*this).has_value = true;
        construct_move_unicode_string(&raw mut (*this).value, t);
    }
}

impl Maybe<FormattedNumber> {
    #[inline]
    pub unsafe fn destroy_formatted_number(this: *mut Self) { destroy_20(&raw mut (*this).value); }

    /// *
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn from_just_mut_formatted_number(ret: *mut FormattedNumber, this: *mut Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        construct_move_formatted_number(ret, &raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_t_move_formatted_number(this: *mut Self, t: *mut FormattedNumber) {
        (*this).has_value = true;
        construct_move_formatted_number(&raw mut (*this).value, t);
    }
}

impl Maybe<FormattedNumberRange> {
    #[inline]
    pub unsafe fn destroy_formatted_number_range(this: *mut Self) { destroy_30(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn from_just_mut_formatted_number_range(ret: *mut FormattedNumberRange, this: *mut Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        construct_move_formatted_number_range(ret, &raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn construct_with_t_move_formatted_number_range(this: *mut Self, t: *mut FormattedNumberRange) {
        (*this).has_value = true;
        construct_move_formatted_number_range(&raw mut (*this).value, t);
    }
}

impl Maybe<LocalizedNumberRangeFormatter> {
    #[inline]
    pub unsafe fn destroy_localized_number_range_formatter(this: *mut Self) { destroy_29(&raw mut (*this).value); }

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
    pub unsafe fn construct_with_t_localized_number_range_formatter(
        this: *mut Self,
        t: *const LocalizedNumberRangeFormatter,
    ) {
        (*this).has_value = true;
        construct_copy_localized_number_range_formatter(&raw mut (*this).value, t);
    }
}

pub type MaybeMeasureUnit = Maybe<pair<MeasureUnit, MeasureUnit>>;

impl MaybeMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        pair::<MeasureUnit, MeasureUnit>::destroy_measure_unit(&raw mut (*this).value);
    }
}

pub type MaybeBase64Options = Maybe<pair<usize, usize>>;

pub type MaybeU8 = Maybe<span<u8, *const u8>>;

impl Maybe<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).has_value = (*p1).has_value;
        <basic_string<i8>>::construct_move(&raw mut (*this).value, &raw mut (*p1).value);
    }

    #[inline(always)]
    pub unsafe fn from_just_mut_string(ret: *mut basic_string<i8>, this: *mut Self) {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        <basic_string<i8>>::construct_move(ret, &raw mut (*this).value);
    }
}

impl<T: Copy> Maybe<T> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        T: Construct,
    {
        (*this).has_value = false;
        <T as Construct>::construct(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn new_3() -> Self
    where
        T: scope::New,
    {
        Self { has_value: false, value: <T as scope::New>::new() }
    }

    #[inline]
    pub unsafe fn new_4() -> Self { Self { has_value: false, value: rt::zeroed::<T>() } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type(p1: NullMaybeType) -> Self
    where
        T: scope::New,
    {
        Self { has_value: false, value: <T as scope::New>::new() }
    }

    #[inline(always)]
    pub unsafe fn construct_from_null_maybe_type(this: *mut Self, p1: NullMaybeType)
    where
        T: Construct,
    {
        (*this).has_value = false;
        <T as Construct>::construct(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type_2(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: rt::room::<T>() }
    }

    #[inline(always)]
    pub unsafe fn is_nothing(self) -> bool { !self.has_value }

    #[inline(always)]
    pub unsafe fn is_nothing_2(this: *const Self) -> bool { !(*this).has_value }

    #[inline(always)]
    pub unsafe fn is_just(self) -> bool { self.has_value }

    #[inline(always)]
    pub unsafe fn is_just_2(this: *const Self) -> bool { (*this).has_value }

    /// *
    /// Same as is_nothing(). It's useful for unified handling of empty states
    /// with v8::MaybeLocal<T>.
    #[inline(always)]
    pub unsafe fn is_empty(self) -> bool { self.is_nothing() }

    #[inline(always)]
    pub unsafe fn is_empty_2(this: *const Self) -> bool { Self::is_nothing_2(this) }

    /// *
    /// An alias for |from_just|. Will crash if the Maybe<> is nothing.
    #[inline(always)]
    pub unsafe fn to_checked(this: *const Self) -> T { Self::from_just(this) }

    #[inline(always)]
    pub unsafe fn to(this: *const Self, out: *mut T) -> bool {
        if (*this).is_just() {
            *out = (*this).value;
        }
        (*this).is_just()
    }

    #[inline(always)]
    pub unsafe fn to_ptr(this: *const Self, out: *mut T) -> bool
    where
        T: AssignMove<*const T, (), ()>,
    {
        if Self::is_just_2(this) {
            <T as AssignMove<*const T, (), ()>>::assign_move(out, &raw const (*this).value);
        }
        Self::is_just_2(this)
    }

    #[inline(always)]
    pub unsafe fn to_ptr_2(this: *const Self, out: *mut T) -> bool {
        if Self::is_just_2(this) {
            *out = (*this).value;
        }
        Self::is_just_2(this)
    }

    /// *
    /// Converts this Maybe<> to a value of type T, moving out of it. If this
    /// Maybe<> is nothing (empty), |false| is returned and |out| is left
    /// untouched.
    #[inline(always)]
    pub unsafe fn move_to_ptr(this: *mut Self, out: *mut T) -> bool {
        if (*this).is_just() {
            *out = (*this).value;
        }
        (*this).is_just()
    }

    #[inline(always)]
    pub unsafe fn move_to(this: *mut Self, out: *mut T) -> bool
    where
        T: AssignMove<*mut T, (), ()>,
    {
        if Self::is_just_2(this) {
            <T as AssignMove<*mut T, (), ()>>::assign_move(out, &raw mut (*this).value);
        }
        Self::is_just_2(this)
    }

    #[inline(always)]
    pub unsafe fn from_just(this: *const Self) -> T {
        if !(*this).is_just() {
            from_just_is_nothing();
        }
        (*this).value
    }

    #[inline(always)]
    pub unsafe fn from_just_2(ret: *mut T, this: *const Self)
    where
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        <T as ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            ret,
            &raw const (*this).value,
        );
    }

    #[inline(always)]
    pub unsafe fn from_just_3(this: *const Self) -> T {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        (*this).value
    }

    #[inline(always)]
    pub unsafe fn from_just_mut(this: *mut Self) -> T {
        if !(*this).is_just() {
            from_just_is_nothing();
        }
        (*this).value
    }

    /// *
    /// Converts this Maybe<> to a value of type T, using a default value if this
    /// Maybe<> is nothing (empty).
    #[inline(always)]
    pub unsafe fn from_maybe(self, default_value: *const T) -> T {
        if self.has_value { self.value } else { *default_value }
    }

    #[inline]
    pub unsafe fn with_t(t: T) -> Self { Self { has_value: true, value: t } }

    #[inline]
    pub unsafe fn construct_with_t(this: *mut Self, t: *const T)
    where
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        (*this).has_value = true;
        <T as ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).value,
            t,
        );
    }

    #[inline]
    pub unsafe fn with_t_2(t: *const T) -> Self { Self { has_value: true, value: *t } }

    #[inline]
    pub unsafe fn construct_with_t_2(this: *mut Self, t: *const T) {
        (*this).has_value = true;
        (*this).value = *t;
    }

    #[inline]
    pub unsafe fn with_t_move_move(t: T) -> Self { Self { has_value: true, value: t } }

    #[inline]
    pub unsafe fn construct_with_t_move(this: *mut Self, t: *mut T)
    where
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        (*this).has_value = true;
        <T as ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).value,
            t,
        );
    }

    #[inline]
    pub unsafe fn with_t_move(t: *mut T) -> Self
    where
        T: modules_fuzztest::New<*mut T, false, (), (), (), false>,
    {
        Self { has_value: true, value: <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(t) }
    }

    #[inline]
    pub unsafe fn with_t_move_move_2(t: *mut T) -> Self { Self { has_value: true, value: *t } }
}

pub type MaybeStringView = Maybe<basic_string_view<i8, CharTraitsI8>>;

impl<T: Copy> Maybe<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: OperatorDelete,
    {
        unique_ptr::<T, default_delete<T>>::destroy_7(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: unique_ptr::<T, default_delete<T>>::new() }
    }

    #[inline(always)]
    pub unsafe fn move_to_unique_ptr_ptr(this: *mut Self, out: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        T: OperatorDelete,
    {
        if (*this).is_just() {
            unique_ptr::<T, default_delete<T>>::assign_move_unique_ptr_move_3(out, &raw mut (*this).value);
        }
        (*this).is_just()
    }
}

impl Maybe<VectorUnicodeString> {
    #[inline]
    pub unsafe fn destroy_unicode_string_vector(this: *mut Self) {
        VectorUnicodeString::destroy_unicode_string(&raw mut (*this).value);
    }
}

impl Maybe<VectorStringAllocator> {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { VectorStringAllocator::destroy_2(&raw mut (*this).value); }

    #[inline(always)]
    pub unsafe fn to_string(this: *const Self, out: *mut VectorStringAllocator) -> bool {
        if Self::is_just_2(this) {
            VectorStringAllocator::assign_x_string_basic_string(out, &raw const (*this).value);
        }
        Self::is_just_2(this)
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

    /// *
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

impl Maybe<usize> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }
}

impl<T: Copy> Maybe<*mut T> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { has_value: false, value: std::ptr::null_mut::<T>() } }
}

impl Maybe<optional<u32>> {
    #[inline]
    pub unsafe fn new_unit_value() -> Self { Self { has_value: false, value: optional::<u32>::new_2() } }
}

impl Maybe<u8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<u32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type_3(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: 0 }
    }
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

impl<T: Copy> Maybe<optional<T>> {
    #[inline(always)]
    pub unsafe fn to_optional_ptr(this: *const Self, out: *mut optional<T>) -> bool {
        if (*this).is_just() {
            optional::<T>::assign_optional(out, &raw const (*this).value);
        }
        (*this).is_just()
    }
}

impl Maybe<TimeZone> {
    #[inline(always)]
    pub unsafe fn move_to_time_zone(this: *mut Self, out: *mut TimeZone) -> bool {
        if Self::is_just_2(this) {
            *out = (*this).value;
        }
        Self::is_just_2(this)
    }
}

impl rt::Destroy for Maybe<Formattable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Formattable>) { Maybe::<Formattable>::destroy_formattable(this) }
}

impl rt::Destroy for Maybe<Locale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Locale>) { Maybe::<Locale>::destroy_locale(this) }
}

impl rt::Destroy for Maybe<UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UnicodeString>) { Maybe::<UnicodeString>::destroy_unicode_string(this) }
}

impl rt::Destroy for Maybe<FormattedNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumber>) { Maybe::<FormattedNumber>::destroy_formatted_number(this) }
}

impl rt::Destroy for Maybe<FormattedNumberRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumberRange>) {
        Maybe::<FormattedNumberRange>::destroy_formatted_number_range(this)
    }
}

impl rt::Destroy for Maybe<LocalizedNumberRangeFormatter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<LocalizedNumberRangeFormatter>) {
        Maybe::<LocalizedNumberRangeFormatter>::destroy_localized_number_range_formatter(this)
    }
}

impl rt::Destroy for MaybeMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeMeasureUnit) { MaybeMeasureUnit::destroy_measure_unit(this) }
}

impl rt::Destroy for Maybe<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<basic_string<i8>>) { Maybe::<basic_string<i8>>::destroy_2(this) }
}

impl rt::Destroy for Maybe<UniquePtrDuration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrDuration>) { Maybe::<UniquePtrDuration>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrInstant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrInstant>) { Maybe::<UniquePtrInstant>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrParsedDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrParsedDate>) { Maybe::<UniquePtrParsedDate>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrParsedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrParsedDateTime>) { Maybe::<UniquePtrParsedDateTime>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrParsedZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrParsedZonedDateTime>) {
        Maybe::<UniquePtrParsedZonedDateTime>::destroy(this)
    }
}

impl rt::Destroy for Maybe<UniquePtrPlainDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrPlainDate>) { Maybe::<UniquePtrPlainDate>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrPlainDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrPlainDateTime>) { Maybe::<UniquePtrPlainDateTime>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrPlainMonthDay> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrPlainMonthDay>) { Maybe::<UniquePtrPlainMonthDay>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrPlainTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrPlainTime>) { Maybe::<UniquePtrPlainTime>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrPlainYearMonth> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrPlainYearMonth>) { Maybe::<UniquePtrPlainYearMonth>::destroy(this) }
}

impl rt::Destroy for Maybe<UniquePtrZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UniquePtrZonedDateTime>) { Maybe::<UniquePtrZonedDateTime>::destroy(this) }
}

impl rt::Destroy for Maybe<VectorUnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<VectorUnicodeString>) {
        Maybe::<VectorUnicodeString>::destroy_unicode_string_vector(this)
    }
}

impl rt::Destroy for Maybe<VectorStringAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<VectorStringAllocator>) { Maybe::<VectorStringAllocator>::destroy_string(this) }
}

impl rt::Destroy for Maybe<VectorWasmType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<VectorWasmType>) { Maybe::<VectorWasmType>::destroy_2(this) }
}

impl rt::Destroy for Maybe<OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<OwnedRelativeTo>) { Maybe::<OwnedRelativeTo>::destroy_2(this) }
}

impl rt::Destroy for Maybe<GCOptions> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<GCOptions>) { Maybe::<GCOptions>::destroy_2(this) }
}

impl rt::Destroy for Maybe<CppGCManagedPtr<PlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CppGCManagedPtr<PlainTime>>) {
        Maybe::<CppGCManagedPtr<PlainTime>>::destroy_2(this)
    }
}

impl rt::Destroy for Maybe<ResolvedLocale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<ResolvedLocale>) { Maybe::<ResolvedLocale>::destroy_2(this) }
}

impl rt::Destroy for Maybe<CombinedRecord> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CombinedRecord>) { Maybe::<CombinedRecord>::destroy_2(this) }
}

impl rt::Destroy for Maybe<RelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<RelativeTo>) { Maybe::<RelativeTo>::destroy_2(this) }
}

pub trait New: Sized {
    unsafe fn new(p1: NullMaybeType) -> Self;
}

pub trait New_2: Sized {
    unsafe fn new(p1: NullMaybeType) -> Self;
}

impl New for Maybe<bool> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { Maybe::<bool>::from_null_maybe_type_bool(p1) }
}

impl New for Maybe<f64> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { Maybe::<f64>::from_null_maybe_type_f64(p1) }
}

impl New_2 for Maybe<i32> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { Maybe::<i32>::from_null_maybe_type_i32(p1) }
}

impl New for Maybe<isize> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { Maybe::<isize>::from_null_maybe_type_isize(p1) }
}

impl New for Maybe<i8> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { Maybe::<i8>::from_null_maybe_type_i8(p1) }
}

impl New_2 for Maybe<u8> {
    #[inline(always)]
    unsafe fn new(p1: NullMaybeType) -> Self { Maybe::<u8>::from_null_maybe_type_u8(p1) }
}

pub trait MoveTo<T>: Sized {
    unsafe fn move_to(this: *mut Self, out: *mut T) -> bool;
}

impl MoveTo<bool> for Maybe<bool> {
    #[inline(always)]
    unsafe fn move_to(this: *mut Self, out: *mut bool) -> bool { Maybe::<bool>::move_to_ptr(this, out) }
}

impl MoveTo<f64> for Maybe<f64> {
    #[inline(always)]
    unsafe fn move_to(this: *mut Self, out: *mut f64) -> bool { Maybe::<f64>::move_to_ptr(this, out) }
}

impl MoveTo<TimeZone> for Maybe<TimeZone> {
    #[inline(always)]
    unsafe fn move_to(this: *mut Self, out: *mut TimeZone) -> bool { Maybe::<TimeZone>::move_to_time_zone(this, out) }
}

pub trait Eq_2: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

pub trait Eq<T>: Sized {
    unsafe fn eq(this: *const Self, other: T) -> bool;
}

impl Eq_2 for Maybe<bool> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { Maybe::<bool>::eq(this, other) }
}

#[cfg(feature = "unittests")]
impl Eq<*const Maybe<i32>> for Maybe<i32> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { Maybe::<i32>::eq(this, other) }
}

#[inline]
pub unsafe fn nothing_make_type() -> Maybe<MakeType> { Maybe::<MakeType>::new_make_type() }

#[inline]
pub unsafe fn nothing_bool() -> Maybe<bool> { Maybe::<bool>::new_bool() }

#[inline]
pub unsafe fn nothing_f64() -> Maybe<f64> { Maybe::<f64>::new_f64() }

#[inline]
pub unsafe fn nothing_locale(ret: *mut Maybe<Locale>) {
    *ret = rt::zeroed!(Maybe<Locale>);
    Maybe::<Locale>::construct_locale(ret);
}

#[inline]
pub unsafe fn nothing_i32() -> Maybe<i32> { Maybe::<i32>::new_i32() }

#[inline]
pub unsafe fn nothing_isize() -> Maybe<isize> { Maybe::<isize>::new_isize() }

#[inline]
pub unsafe fn nothing_2() -> Maybe<usize> { Maybe::<usize>::new() }

#[inline]
pub unsafe fn nothing_3<T: Copy>() -> Maybe<*mut T> { Maybe::<*mut T>::new_2() }

#[inline]
pub unsafe fn nothing_unit_value() -> Maybe<optional<u32>> { Maybe::<optional<u32>>::new_unit_value() }

#[inline]
pub unsafe fn nothing_4<T: Copy>(ret: *mut Maybe<T>)
where
    T: Construct,
{
    *ret = rt::zeroed::<Maybe<T>>();
    Maybe::<T>::construct(ret);
}

#[inline]
pub unsafe fn nothing<T: Copy>() -> Maybe<T>
where
    T: scope::New,
{
    Maybe::<T>::new_3()
}

#[inline]
pub unsafe fn nothing_string(ret: *mut Maybe<basic_string<i8>>) { Maybe::<basic_string<i8>>::construct(ret); }

#[inline]
pub unsafe fn nothing_vector<T: Copy>(ret: *mut Maybe<vector<T, allocator<T>>>) {
    *ret = Maybe::<vector<T, allocator<T>>>::new_3();
}

#[inline]
pub unsafe fn nothing_5() -> Maybe<u8> { Maybe::<u8>::new() }

#[inline]
pub unsafe fn nothing_6() -> Maybe<u32> { Maybe::<u32>::new() }

#[inline]
pub unsafe fn nothing_debug_async_action_type() -> Maybe<DebugAsyncActionType> {
    Maybe::<DebugAsyncActionType>::new_debug_async_action_type()
}

#[inline]
pub unsafe fn nothing_case_first() -> Maybe<CaseFirst> { Maybe::<CaseFirst>::new_case_first() }

#[inline]
pub unsafe fn nothing_currency_display() -> Maybe<CurrencyDisplay> { Maybe::<CurrencyDisplay>::new_currency_display() }

#[inline]
pub unsafe fn nothing_currency_sign() -> Maybe<CurrencySign> { Maybe::<CurrencySign>::new_currency_sign() }

#[inline]
pub unsafe fn nothing_7<T: Copy>() -> Maybe<T> { Maybe::<T>::new_4() }

#[inline]
pub unsafe fn nothing_sensitivity() -> Maybe<Sensitivity> { Maybe::<Sensitivity>::new_sensitivity() }

#[inline]
pub unsafe fn nothing_sign_display() -> Maybe<SignDisplay> { Maybe::<SignDisplay>::new_sign_display() }

#[inline]
pub unsafe fn nothing_style() -> Maybe<Style> { Maybe::<Style>::new_style() }

#[inline]
pub unsafe fn nothing_style_2() -> Maybe<js_number_format::Style> { Maybe::<js_number_format::Style>::new_style() }

#[inline]
pub unsafe fn nothing_type() -> Maybe<Type> { Maybe::<Type>::new_type() }

#[inline]
pub unsafe fn nothing_unit_display() -> Maybe<UnitDisplay> { Maybe::<UnitDisplay>::new_unit_display() }

#[inline]
pub unsafe fn nothing_usage() -> Maybe<Usage> { Maybe::<Usage>::new_usage() }

#[inline]
pub unsafe fn nothing_comparison_result() -> Maybe<ComparisonResult> {
    Maybe::<ComparisonResult>::new_comparison_result()
}

#[inline]
pub unsafe fn nothing_elements_kind() -> Maybe<ElementsKind> { Maybe::<ElementsKind>::new_elements_kind() }

#[inline]
pub unsafe fn nothing_format_matcher_option() -> Maybe<FormatMatcherOption> {
    Maybe::<FormatMatcherOption>::new_format_matcher_option()
}

#[inline]
pub unsafe fn nothing_interceptor_result() -> Maybe<InterceptorResult> {
    Maybe::<InterceptorResult>::new_interceptor_result()
}

#[inline]
pub unsafe fn nothing_compact_display() -> Maybe<CompactDisplay> { Maybe::<CompactDisplay>::new_compact_display() }

#[inline]
pub unsafe fn nothing_matcher_option() -> Maybe<MatcherOption> { Maybe::<MatcherOption>::new_matcher_option() }

#[inline]
pub unsafe fn nothing_intl_notation() -> Maybe<IntlNotation> { Maybe::<IntlNotation>::new_intl_notation() }

#[inline]
pub unsafe fn nothing_rounding_mode() -> Maybe<IntlRoundingMode> { Maybe::<IntlRoundingMode>::new_rounding_mode() }

#[inline]
pub unsafe fn nothing_rounding_priority() -> Maybe<RoundingPriority> {
    Maybe::<RoundingPriority>::new_rounding_priority()
}

#[inline]
pub unsafe fn nothing_trailing_zero_display() -> Maybe<TrailingZeroDisplay> {
    Maybe::<TrailingZeroDisplay>::new_trailing_zero_display()
}

#[inline]
pub unsafe fn nothing_date_time_style() -> Maybe<DateTimeStyle> { Maybe::<DateTimeStyle>::new_date_time_style() }

#[inline]
pub unsafe fn nothing_hour_cycle() -> Maybe<HourCycle> { Maybe::<HourCycle>::new_hour_cycle() }

#[inline]
pub unsafe fn nothing_js_display_names_fallback() -> Maybe<JSDisplayNamesFallback> {
    Maybe::<JSDisplayNamesFallback>::new_js_display_names_fallback()
}

#[inline]
pub unsafe fn nothing_language_display() -> Maybe<LanguageDisplay> { Maybe::<LanguageDisplay>::new_language_display() }

#[inline]
pub unsafe fn nothing_js_display_names_style() -> Maybe<JSDisplayNamesStyle> {
    Maybe::<JSDisplayNamesStyle>::new_js_display_names_style()
}

#[inline]
pub unsafe fn nothing_js_duration_format_display() -> Maybe<JSDurationFormatDisplay> {
    Maybe::<JSDurationFormatDisplay>::new_js_duration_format_display()
}

#[inline]
pub unsafe fn nothing_field_style() -> Maybe<FieldStyle> { Maybe::<FieldStyle>::new_field_style() }

#[inline]
pub unsafe fn nothing_js_duration_format_style() -> Maybe<JSDurationFormatStyle> {
    Maybe::<JSDurationFormatStyle>::new_js_duration_format_style()
}

#[inline]
pub unsafe fn nothing_js_list_format_style() -> Maybe<JSListFormatStyle> {
    Maybe::<JSListFormatStyle>::new_js_list_format_style()
}

#[inline]
pub unsafe fn nothing_js_list_format_type() -> Maybe<JSListFormatType> {
    Maybe::<JSListFormatType>::new_js_list_format_type()
}

#[inline]
pub unsafe fn nothing_js_plural_rules_type() -> Maybe<JSPluralRulesType> {
    Maybe::<JSPluralRulesType>::new_js_plural_rules_type()
}

#[inline]
pub unsafe fn nothing_js_relative_time_format_numeric() -> Maybe<JSRelativeTimeFormatNumeric> {
    Maybe::<JSRelativeTimeFormatNumeric>::new_js_relative_time_format_numeric()
}

#[inline]
pub unsafe fn nothing_js_segmenter_granularity() -> Maybe<JSSegmenterGranularity> {
    Maybe::<JSSegmenterGranularity>::new_js_segmenter_granularity()
}

#[inline]
pub unsafe fn nothing_should_throw() -> Maybe<ShouldThrow> { Maybe::<ShouldThrow>::new_should_throw() }

#[inline]
pub unsafe fn just<T: Copy>(t: T) -> Maybe<T> { Maybe::<T>::with_t(t) }

#[inline]
pub unsafe fn just_formattable(ret: *mut Maybe<Formattable>, t: *const Formattable) {
    Maybe::<Formattable>::construct_with_t_formattable(ret, t);
}

#[inline]
pub unsafe fn just_locale(ret: *mut Maybe<Locale>, t: *const Locale) {
    Maybe::<Locale>::construct_with_t_locale(ret, t);
}

#[inline]
pub unsafe fn just_unicode_string(ret: *mut Maybe<UnicodeString>, t: *const UnicodeString) {
    Maybe::<UnicodeString>::construct_with_t_unicode_string(ret, t);
}

#[inline]
pub unsafe fn just_localized_number_range_formatter(
    ret: *mut Maybe<LocalizedNumberRangeFormatter>,
    t: *const LocalizedNumberRangeFormatter,
) {
    Maybe::<LocalizedNumberRangeFormatter>::construct_with_t_localized_number_range_formatter(ret, t);
}

#[inline]
pub unsafe fn just_2<T: Copy>(ret: *mut Maybe<T>, t: *const T)
where
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    Maybe::<T>::construct_with_t(ret, t);
}

#[inline]
pub unsafe fn just_3<T: Copy>(t: *const T) -> Maybe<T> { Maybe::<T>::with_t_2(t) }

#[inline]
pub unsafe fn just_4<T: Copy>(t: *const T) -> Maybe<T> {
    rt::local!(v = Maybe::<T>::construct_with_t_2(t));
    *v
}

/// Don't use forwarding references here but instead use two overloads.
/// Forwarding references only work when type deduction takes place, which is not
/// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn just_move<T: Copy>(t: T) -> Maybe<T> { Maybe::<T>::with_t_move_move(t) }

#[inline]
pub unsafe fn just_move_formattable(ret: *mut Maybe<Formattable>, t: *mut Formattable) {
    Maybe::<Formattable>::construct_with_t_move_formattable(ret, t);
}

#[inline]
pub unsafe fn just_move_unicode_string(ret: *mut Maybe<UnicodeString>, t: *mut UnicodeString) {
    Maybe::<UnicodeString>::construct_with_t_move_unicode_string(ret, t);
}

#[inline]
pub unsafe fn just_move_formatted_number(ret: *mut Maybe<FormattedNumber>, t: *mut FormattedNumber) {
    Maybe::<FormattedNumber>::construct_with_t_move_formatted_number(ret, t);
}

#[inline]
pub unsafe fn just_move_formatted_number_range(ret: *mut Maybe<FormattedNumberRange>, t: *mut FormattedNumberRange) {
    Maybe::<FormattedNumberRange>::construct_with_t_move_formatted_number_range(ret, t);
}

#[inline]
pub unsafe fn just_move_2<T: Copy>(ret: *mut Maybe<T>, t: *mut T)
where
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    Maybe::<T>::construct_with_t_move(ret, t);
}

#[inline]
pub unsafe fn just_move_3<T: Copy>(t: *mut T) -> Maybe<T>
where
    T: modules_fuzztest::New<*mut T, false, (), (), (), false>,
{
    Maybe::<T>::with_t_move(t)
}

#[inline]
pub unsafe fn just_move_vector<T: Copy>(ret: *mut Maybe<vector<T, allocator<T>>>, t: *mut vector<T, allocator<T>>) {
    *ret = Maybe::<vector<T, allocator<T>>>::with_t_move(t);
}

#[inline]
pub unsafe fn just_move_4<T: Copy>(t: *mut T) -> Maybe<T> { Maybe::<T>::with_t_move_move_2(t) }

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
