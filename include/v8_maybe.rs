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
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate,
    unique_ptr_ParsedDateTime, unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime,
    unique_ptr_PlainMonthDay, unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_ZonedDateTime,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector_UnicodeString, vector_string};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::temporal_rs_OffsetDisambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::temporal_rs_PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::temporal_rs_PartialDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::temporal_rs_PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::temporal_rs_PartialTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::temporal_rs_PartialZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::temporal_rs_Precision;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::temporal_rs_RoundingMode;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::temporal_rs_Unit;
use crate::src::api::api::FromJustIsNothing;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder_Value;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::js_context_specialization::OuterContext;
use crate::src::debug::debug_interface::PropertyDescriptor;
use crate::src::extensions::gc_extension::GCOptions;
use crate::src::objects::intl_objects::Intl_ResolvedLocale;
use crate::src::objects::js_number_format::IntlMathematicalValue;
use crate::src::objects::js_temporal_objects::{CombinedRecord, RelativeTo, TimeRecord, ZDTOptions};
use crate::src::objects::managed::CppGCManaged_Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeType {
    pub _empty: u8,
}

pub const kNullMaybe: NullMaybeType = NullMaybeType { _empty: 0 };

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
    pub has_value_: bool,
    pub value_: T,
}

impl rt::Destroy for Maybe<Formattable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Formattable>) { Maybe::<Formattable>::v8_dtor_f7f12(this) }
}

impl Maybe<Formattable> {
    #[inline]
    pub unsafe fn v8_dtor_f7f12(this: *mut Self) { icu_78_dtor_ea704(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_ctor_NullMaybeType_e952d(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        icu_78_ctor_d25a7(&raw mut (*this).value_);
    }

    /// *
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), |false| is returned and |out| is left untouched.
    #[inline(always)]
    pub unsafe fn To_Formattable_ptr(this: *const Self, out: *mut Formattable) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            op_assign_Formattable_ref(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline]
    pub unsafe fn v8_ctor_Formattable_ref_7e543(this: *mut Self, t: *const Formattable) {
        (*this).has_value_ = true;
        ctor_Formattable_ref(&raw mut (*this).value_, t);
    }

    #[inline]
    pub unsafe fn v8_ctor_Formattable_ref_fbfdb(this: *mut Self, t: *mut Formattable) {
        (*this).has_value_ = true;
        ctor_Formattable_ref(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<Locale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Locale>) { Maybe::<Locale>::v8_dtor_a2291(this) }
}

impl Maybe<Locale> {
    #[inline]
    pub unsafe fn v8_dtor_a2291(this: *mut Self) { icu_78_dtor_64fab(&raw mut (*this).value_); }

    #[inline]
    pub unsafe fn v8_ctor_826d1(this: *mut Self) {
        (*this).has_value_ = false;
        icu_78_ctor_d8abf(&raw mut (*this).value_);
    }

    /// *
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn v8_FromJust_const_63857(ret: *mut Locale, this: *const Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        icu_78_ctor_Locale_ref_4c688(ret, &raw const (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor_Locale_ref(this: *mut Self, t: *const Locale) {
        (*this).has_value_ = true;
        icu_78_ctor_Locale_ref_4c688(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<UnicodeString>) { Maybe::<UnicodeString>::v8_dtor_6e84e(this) }
}

impl Maybe<UnicodeString> {
    #[inline]
    pub unsafe fn v8_dtor_6e84e(this: *mut Self) { icu_78_dtor_7fb41(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_8672d(p1: NullMaybeType) -> Self {
        let mut this = Self { has_value_: false, value_: rt::room!(UnicodeString) };
        UnicodeString::ctor(&raw mut this.value_);
        this
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_8edc8(ret: *mut UnicodeString, this: *const Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        icu_78_ctor_UnicodeString_ref_9c910(ret, &raw const (*this).value_);
    }

    #[inline]
    pub unsafe fn v8_ctor_UnicodeString_ref_f083f(this: *mut Self, t: *const UnicodeString) {
        (*this).has_value_ = true;
        icu_78_ctor_UnicodeString_ref_9c910(&raw mut (*this).value_, t);
    }

    #[inline]
    pub unsafe fn v8_ctor_UnicodeString_ref_26a0a(this: *mut Self, t: *mut UnicodeString) {
        (*this).has_value_ = true;
        icu_78_ctor_UnicodeString_ref_6bcf6(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<FormattedNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumber>) { Maybe::<FormattedNumber>::v8_dtor_32ba1(this) }
}

impl Maybe<FormattedNumber> {
    #[inline]
    pub unsafe fn v8_dtor_32ba1(this: *mut Self) { number_dtor_26296(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_470d0(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: FormattedNumber::new() }
    }

    /// *
    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[inline(always)]
    pub unsafe fn v8_FromJust_9fd11(ret: *mut FormattedNumber, this: *mut Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        ctor_FormattedNumber_ref(ret, &raw mut (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor_FormattedNumber_ref(this: *mut Self, t: *mut FormattedNumber) {
        (*this).has_value_ = true;
        ctor_FormattedNumber_ref(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<FormattedNumberRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<FormattedNumberRange>) { Maybe::<FormattedNumberRange>::v8_dtor_878dc(this) }
}

impl Maybe<FormattedNumberRange> {
    #[inline]
    pub unsafe fn v8_dtor_878dc(this: *mut Self) { number_dtor_86a19(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_c3774(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: FormattedNumberRange::new() }
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_4c020(ret: *mut FormattedNumberRange, this: *mut Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        ctor_FormattedNumberRange_ref(ret, &raw mut (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor_FormattedNumberRange_ref(this: *mut Self, t: *mut FormattedNumberRange) {
        (*this).has_value_ = true;
        ctor_FormattedNumberRange_ref(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<LocalizedNumberRangeFormatter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<LocalizedNumberRangeFormatter>) {
        Maybe::<LocalizedNumberRangeFormatter>::v8_dtor_9e688(this)
    }
}

impl Maybe<LocalizedNumberRangeFormatter> {
    #[inline]
    pub unsafe fn v8_dtor_9e688(this: *mut Self) { number_dtor_d4274(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_ctor_NullMaybeType_93f4b(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        LocalizedNumberRangeFormatter::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_e5b60(ret: *mut LocalizedNumberRangeFormatter, this: *const Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        ctor_LocalizedNumberRangeFormatter_ref(ret, &raw const (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor_LocalizedNumberRangeFormatter_ref(this: *mut Self, t: *const LocalizedNumberRangeFormatter) {
        (*this).has_value_ = true;
        ctor_LocalizedNumberRangeFormatter_ref(&raw mut (*this).value_, t);
    }
}

pub type Maybe_pair_MeasureUnit_MeasureUnit = Maybe<pair<MeasureUnit, MeasureUnit>>;

impl rt::Destroy for Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe_pair_MeasureUnit_MeasureUnit) {
        Maybe_pair_MeasureUnit_MeasureUnit::v8_dtor_7bddd(this)
    }
}

impl Maybe_pair_MeasureUnit_MeasureUnit {
    #[inline]
    pub unsafe fn v8_dtor_7bddd(this: *mut Self) {
        pair::<MeasureUnit, MeasureUnit>::__Cr_dtor_2e64d(&raw mut (*this).value_);
    }

    #[inline]
    pub unsafe fn v8_ctor_af37b(this: *mut Self) {
        (*this).has_value_ = false;
        pair::<MeasureUnit, MeasureUnit>::ctor_6fae(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_f300b(ret: *mut pair<MeasureUnit, MeasureUnit>, this: *const Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        pair::<MeasureUnit, MeasureUnit>::ctor_pair_MeasureUnit_MeasureUnit_ref(ret, &raw const (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor_pair_MeasureUnit_MeasureUnit_ref(this: *mut Self, t: *const pair<MeasureUnit, MeasureUnit>) {
        (*this).has_value_ = true;
        pair::<MeasureUnit, MeasureUnit>::ctor_pair_MeasureUnit_MeasureUnit_ref(&raw mut (*this).value_, t);
    }
}

pub type Maybe_ce25 = Maybe<pair<usize, usize>>;

pub type Maybe_span_const_u8 = Maybe<__Cr_span_af3c9<u8, *const u8>>;

impl rt::Destroy for Maybe<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<basic_string<i8>>) { Maybe::<basic_string<i8>>::v8_dtor_5fab7(this) }
}

impl Maybe<basic_string<i8>> {
    #[inline]
    pub unsafe fn ctor_Maybe_string_ref(this: *mut Self, p1: *mut Self) {
        (*this).has_value_ = (*p1).has_value_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).value_, &raw mut (*p1).value_);
    }

    #[inline]
    pub unsafe fn v8_dtor_5fab7(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).value_); }

    #[inline]
    pub unsafe fn v8_ctor_90cc3(this: *mut Self) {
        (*this).has_value_ = false;
        <basic_string<i8>>::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn v8_ctor_NullMaybeType_95a19(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        <basic_string<i8>>::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn To_string_ptr(this: *const Self, out: *mut basic_string<i8>) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    /// *
    /// Converts this Maybe<> to a value of type T, moving out of it. If this
    /// Maybe<> is nothing (empty), |false| is returned and |out| is left
    /// untouched.
    #[inline(always)]
    pub unsafe fn MoveTo_string_ptr(this: *mut Self, out: *mut basic_string<i8>) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(out, &raw mut (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_731d2(ret: *mut basic_string<i8>, this: *const Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_7221e(ret: *mut basic_string<i8>, this: *mut Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, &raw mut (*this).value_);
    }

    #[inline]
    pub unsafe fn v8_ctor_string_ref_9822c(this: *mut Self, t: *const basic_string<i8>) {
        (*this).has_value_ = true;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).value_, t);
    }

    #[inline]
    pub unsafe fn v8_ctor_string_ref_828d6(this: *mut Self, t: *mut basic_string<i8>) {
        (*this).has_value_ = true;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).value_, t);
    }
}

pub type Maybe_string_view = Maybe<basic_string_view<i8, char_traits_i8>>;

impl rt::Destroy for Maybe<unique_ptr_Duration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_Duration>) { Maybe::<unique_ptr_Duration>::v8_dtor_3afbf(this) }
}

impl Maybe<unique_ptr_Duration> {
    #[inline]
    pub unsafe fn v8_dtor_3afbf(this: *mut Self) { unique_ptr_Duration::__Cr_dtor_d227d(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_Duration_ptr(this: *mut Self, out: *mut unique_ptr_Duration) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_Duration::op_assign_unique_ptr_Duration_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_Instant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_Instant>) { Maybe::<unique_ptr_Instant>::v8_dtor_0e331(this) }
}

impl Maybe<unique_ptr_Instant> {
    #[inline]
    pub unsafe fn v8_dtor_0e331(this: *mut Self) { unique_ptr_Instant::__Cr_dtor_afd37(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_Instant_ptr(this: *mut Self, out: *mut unique_ptr_Instant) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_Instant::op_assign_unique_ptr_Instant_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_ParsedDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_ParsedDate>) { Maybe::<unique_ptr_ParsedDate>::v8_dtor_65b5e(this) }
}

impl Maybe<unique_ptr_ParsedDate> {
    #[inline]
    pub unsafe fn v8_dtor_65b5e(this: *mut Self) { unique_ptr_ParsedDate::__Cr_dtor_ab7f1(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_ParsedDate_ptr(this: *mut Self, out: *mut unique_ptr_ParsedDate) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_ParsedDate::op_assign_unique_ptr_ParsedDate_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_ParsedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_ParsedDateTime>) {
        Maybe::<unique_ptr_ParsedDateTime>::v8_dtor_9072d(this)
    }
}

impl Maybe<unique_ptr_ParsedDateTime> {
    #[inline]
    pub unsafe fn v8_dtor_9072d(this: *mut Self) {
        unique_ptr_ParsedDateTime::__Cr_dtor_844be(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_ParsedDateTime_ptr(this: *mut Self, out: *mut unique_ptr_ParsedDateTime) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_ParsedDateTime::op_assign_unique_ptr_ParsedDateTime_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_ParsedZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_ParsedZonedDateTime>) {
        Maybe::<unique_ptr_ParsedZonedDateTime>::v8_dtor_678ef(this)
    }
}

impl Maybe<unique_ptr_ParsedZonedDateTime> {
    #[inline]
    pub unsafe fn v8_dtor_678ef(this: *mut Self) {
        unique_ptr_ParsedZonedDateTime::__Cr_dtor_70203(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_ParsedZonedDateTime_ptr(
        this: *mut Self,
        out: *mut unique_ptr_ParsedZonedDateTime,
    ) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_ParsedZonedDateTime::op_assign_unique_ptr_ParsedZonedDateTime_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_PlainDate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_PlainDate>) { Maybe::<unique_ptr_PlainDate>::v8_dtor_05ba8(this) }
}

impl Maybe<unique_ptr_PlainDate> {
    #[inline]
    pub unsafe fn v8_dtor_05ba8(this: *mut Self) { unique_ptr_PlainDate::__Cr_dtor_ce774(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_PlainDate_ptr(this: *mut Self, out: *mut unique_ptr_PlainDate) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_PlainDate::op_assign_unique_ptr_PlainDate_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_PlainDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_PlainDateTime>) {
        Maybe::<unique_ptr_PlainDateTime>::v8_dtor_a3d51(this)
    }
}

impl Maybe<unique_ptr_PlainDateTime> {
    #[inline]
    pub unsafe fn v8_dtor_a3d51(this: *mut Self) { unique_ptr_PlainDateTime::__Cr_dtor_90109(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_PlainDateTime_ptr(this: *mut Self, out: *mut unique_ptr_PlainDateTime) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_PlainDateTime::op_assign_unique_ptr_PlainDateTime_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_PlainMonthDay> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_PlainMonthDay>) {
        Maybe::<unique_ptr_PlainMonthDay>::v8_dtor_a6f2d(this)
    }
}

impl Maybe<unique_ptr_PlainMonthDay> {
    #[inline]
    pub unsafe fn v8_dtor_a6f2d(this: *mut Self) { unique_ptr_PlainMonthDay::__Cr_dtor_fb504(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_PlainMonthDay_ptr(this: *mut Self, out: *mut unique_ptr_PlainMonthDay) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_PlainMonthDay::op_assign_unique_ptr_PlainMonthDay_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_PlainTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_PlainTime>) { Maybe::<unique_ptr_PlainTime>::v8_dtor_2773d(this) }
}

impl Maybe<unique_ptr_PlainTime> {
    #[inline]
    pub unsafe fn v8_dtor_2773d(this: *mut Self) { unique_ptr_PlainTime::__Cr_dtor_298e4(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_PlainTime_ptr(this: *mut Self, out: *mut unique_ptr_PlainTime) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_PlainTime::op_assign_unique_ptr_PlainTime_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_PlainYearMonth> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_PlainYearMonth>) {
        Maybe::<unique_ptr_PlainYearMonth>::v8_dtor_66e35(this)
    }
}

impl Maybe<unique_ptr_PlainYearMonth> {
    #[inline]
    pub unsafe fn v8_dtor_66e35(this: *mut Self) {
        unique_ptr_PlainYearMonth::__Cr_dtor_00c2f(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_PlainYearMonth_ptr(this: *mut Self, out: *mut unique_ptr_PlainYearMonth) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_PlainYearMonth::op_assign_unique_ptr_PlainYearMonth_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<unique_ptr_ZonedDateTime> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<unique_ptr_ZonedDateTime>) {
        Maybe::<unique_ptr_ZonedDateTime>::v8_dtor_783a6(this)
    }
}

impl Maybe<unique_ptr_ZonedDateTime> {
    #[inline]
    pub unsafe fn v8_dtor_783a6(this: *mut Self) { unique_ptr_ZonedDateTime::__Cr_dtor_b449e(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_unique_ptr_ZonedDateTime_ptr(this: *mut Self, out: *mut unique_ptr_ZonedDateTime) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            unique_ptr_ZonedDateTime::op_assign_unique_ptr_ZonedDateTime_ref(out, &raw mut (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl rt::Destroy for Maybe<vector_UnicodeString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector_UnicodeString>) { Maybe::<vector_UnicodeString>::v8_dtor_e6383(this) }
}

impl Maybe<vector_UnicodeString> {
    #[inline]
    pub unsafe fn v8_dtor_e6383(this: *mut Self) { vector_UnicodeString::__Cr_dtor_60da4(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_e1ee5(ret: *mut vector_UnicodeString, this: *const Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        vector_UnicodeString::ctor_vector_UnicodeString_ref(ret, &raw const (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor_vector_UnicodeString_ref(this: *mut Self, t: *const vector_UnicodeString) {
        (*this).has_value_ = true;
        vector_UnicodeString::ctor_vector_UnicodeString_ref(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<vector_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector_string>) { Maybe::<vector_string>::v8_dtor_e06be(this) }
}

impl Maybe<vector_string> {
    #[inline]
    pub unsafe fn v8_dtor_e06be(this: *mut Self) { vector_string::__Cr_dtor_617c0(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_76baa(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: vector_string::new() }
    }

    #[inline(always)]
    pub unsafe fn To_vector_string_ptr(this: *const Self, out: *mut vector_string) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            vector_string::__Cr_op_assign_vector_string_ref_aa8bf(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_754ca(ret: *mut vector_string, this: *const Self) {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        vector_string::__Cr_ctor_vector_string_ref_80f08(ret, &raw const (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor_vector_string_ref(this: *mut Self, t: *const vector_string) {
        (*this).has_value_ = true;
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<vector_JsType>) { Maybe::<vector_JsType>::v8_dtor_cb6b6(this) }
}

impl Maybe<vector_JsType> {
    #[inline]
    pub unsafe fn v8_dtor_cb6b6(this: *mut Self) { vector_JsType::__Cr_dtor_6810b(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn MoveTo_vector_u8_ptr(this: *mut Self, out: *mut vector_JsType) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            vector_JsType::__Cr_op_assign_T_3184f(out, &raw mut (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }
}

impl rt::Destroy for Maybe<temporal_rs_OwnedRelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<temporal_rs_OwnedRelativeTo>) {
        Maybe::<temporal_rs_OwnedRelativeTo>::v8_dtor_a66c3(this)
    }
}

impl Maybe<temporal_rs_OwnedRelativeTo> {
    #[inline]
    pub unsafe fn v8_dtor_a66c3(this: *mut Self) { temporal_rs_OwnedRelativeTo::dtor(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_9ba8c(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_OwnedRelativeTo::new() }
    }

    #[inline(always)]
    pub unsafe fn MoveTo_OwnedRelativeTo_ptr(this: *mut Self, out: *mut temporal_rs_OwnedRelativeTo) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            temporal_rs_OwnedRelativeTo::op_assign(out, &raw mut (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline]
    pub unsafe fn new_OwnedRelativeTo_ref(t: *mut temporal_rs_OwnedRelativeTo) -> Self {
        Self { has_value_: true, value_: temporal_rs_OwnedRelativeTo::new_OwnedRelativeTo_ref(t) }
    }
}

impl rt::Destroy for Maybe<GCOptions> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<GCOptions>) { Maybe::<GCOptions>::v8_dtor_1de8a(this) }
}

impl Maybe<GCOptions> {
    #[inline]
    pub unsafe fn v8_dtor_1de8a(this: *mut Self) { GCOptions::dtor(&raw mut (*this).value_); }

    #[inline]
    pub unsafe fn v8_ctor_5f48f(this: *mut Self) {
        (*this).has_value_ = false;
        GCOptions::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn To_GCOptions_ptr(this: *const Self, out: *mut GCOptions) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            GCOptions::op_assign(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline]
    pub unsafe fn v8_ctor_GCOptions_ref_884e2(this: *mut Self, t: *const GCOptions) {
        (*this).has_value_ = true;
        GCOptions::local_ctor_GCOptions_ref_336c7(&raw mut (*this).value_, t);
    }

    #[inline]
    pub unsafe fn v8_ctor_GCOptions_ref_141ff(this: *mut Self, t: *mut GCOptions) {
        (*this).has_value_ = true;
        GCOptions::local_ctor_GCOptions_ref_cad57(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<CppGCManaged_Ptr<PlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CppGCManaged_Ptr<PlainTime>>) {
        Maybe::<CppGCManaged_Ptr<PlainTime>>::v8_dtor_49d37(this)
    }
}

impl Maybe<CppGCManaged_Ptr<PlainTime>> {
    #[inline]
    pub unsafe fn v8_dtor_49d37(this: *mut Self) { CppGCManaged_Ptr::<PlainTime>::dtor(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_75b03(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: CppGCManaged_Ptr::<PlainTime>::new() }
    }

    #[inline(always)]
    pub unsafe fn MoveTo_Ptr_ptr(this: *mut Self, out: *mut CppGCManaged_Ptr<PlainTime>) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            CppGCManaged_Ptr::<PlainTime>::op_assign(out, &raw mut (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline]
    pub unsafe fn new_Ptr_ref(t: *mut CppGCManaged_Ptr<PlainTime>) -> Self {
        Self { has_value_: true, value_: CppGCManaged_Ptr::<PlainTime>::new_Ptr_ref(t) }
    }
}

impl rt::Destroy for Maybe<Intl_ResolvedLocale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<Intl_ResolvedLocale>) { Maybe::<Intl_ResolvedLocale>::v8_dtor_0a471(this) }
}

impl Maybe<Intl_ResolvedLocale> {
    #[inline]
    pub unsafe fn v8_dtor_0a471(this: *mut Self) { Intl_ResolvedLocale::dtor(&raw mut (*this).value_); }

    #[inline]
    pub unsafe fn v8_ctor_29f33(this: *mut Self) {
        (*this).has_value_ = false;
        Intl_ResolvedLocale::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn To_ResolvedLocale_ptr(this: *const Self, out: *mut Intl_ResolvedLocale) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            Intl_ResolvedLocale::op_assign(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline]
    pub unsafe fn ctor_ResolvedLocale_ref(this: *mut Self, t: *mut Intl_ResolvedLocale) {
        (*this).has_value_ = true;
        Intl_ResolvedLocale::ctor_ResolvedLocale_ref(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<CombinedRecord> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<CombinedRecord>) { Maybe::<CombinedRecord>::v8_dtor_8dbb2(this) }
}

impl Maybe<CombinedRecord> {
    #[inline]
    pub unsafe fn v8_dtor_8dbb2(this: *mut Self) { CombinedRecord::dtor(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_ctor_NullMaybeType_4443c(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        CombinedRecord::ctor(&raw mut (*this).value_);
    }

    #[inline(always)]
    pub unsafe fn MoveTo_CombinedRecord_ptr(this: *mut Self, out: *mut CombinedRecord) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            CombinedRecord::op_assign(out, &raw mut (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline]
    pub unsafe fn ctor_CombinedRecord_ref(this: *mut Self, t: *mut CombinedRecord) {
        (*this).has_value_ = true;
        CombinedRecord::ctor_CombinedRecord_ref(&raw mut (*this).value_, t);
    }
}

impl rt::Destroy for Maybe<RelativeTo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Maybe<RelativeTo>) { Maybe::<RelativeTo>::v8_dtor_cc502(this) }
}

impl Maybe<RelativeTo> {
    #[inline]
    pub unsafe fn v8_dtor_cc502(this: *mut Self) { RelativeTo::dtor(&raw mut (*this).value_); }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_09097(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: RelativeTo::new() }
    }

    #[inline(always)]
    pub unsafe fn MoveTo_RelativeTo_ptr(this: *mut Self, out: *mut RelativeTo) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            RelativeTo::op_assign(out, &raw mut (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline]
    pub unsafe fn new_RelativeTo_ref(t: *mut RelativeTo) -> Self {
        Self { has_value_: true, value_: RelativeTo::new_RelativeTo_ref(t) }
    }
}

impl Maybe<i32> {
    #[inline]
    pub unsafe fn v8_new_ec727() -> Self { Self { has_value_: false, value_: 0 } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_bc55d(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe<bool> {
    #[inline]
    pub unsafe fn v8_new_0d463() -> Self { Self { has_value_: false, value_: false } }
}

impl Maybe<f64> {
    #[inline]
    pub unsafe fn v8_new_6a645() -> Self { Self { has_value_: false, value_: 0.0 } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_8307c(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0.0 } }
}

impl Maybe<isize> {
    #[inline]
    pub unsafe fn v8_new_0d559() -> Self { Self { has_value_: false, value_: 0 } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_4eb7b(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe<usize> {
    #[inline]
    pub unsafe fn v8_new_19a81() -> Self { Self { has_value_: false, value_: 0 } }
}

impl<T: Copy> Maybe<*mut T> {
    #[inline]
    pub unsafe fn v8_new_ab397() -> Self { Self { has_value_: false, value_: std::ptr::null_mut::<T>() } }
}

impl Maybe<__Cr_optional_15d95<u32>> {
    #[inline]
    pub unsafe fn v8_new_a5afa() -> Self {
        Self { has_value_: false, value_: __Cr_optional_15d95::<u32>::__Cr_new_dfa05() }
    }
}

impl Maybe_ce25 {
    #[inline]
    pub unsafe fn v8_new_91875() -> Self {
        Self { has_value_: false, value_: pair::<usize, usize>::__Cr_new_134_cc165() }
    }

    #[inline(always)]
    pub unsafe fn To_pair_base64_options_1346_ptr(this: *const Self, out: *mut pair<usize, usize>) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            pair::<usize, usize>::__Cr_op_assign_T_137b1(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }
}

impl Maybe_span_const_u8 {
    #[inline]
    pub unsafe fn v8_new_def0c() -> Self {
        Self { has_value_: false, value_: __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d() }
    }
}

impl Maybe_string_view {
    #[inline]
    pub unsafe fn v8_new_28597() -> Self {
        Self { has_value_: false, value_: basic_string_view::<i8, char_traits_i8>::new() }
    }
}

impl<T: Copy> Maybe<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn v8_new_ca101() -> Self {
        Self { has_value_: false, value_: __Cr_vector_a38e9::<T, allocator<T>>::new() }
    }

    #[inline]
    pub unsafe fn v8_new_T_d8cdf(t: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self { has_value_: true, value_: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(t) }
    }
}

impl Maybe<temporal_rs_ArithmeticOverflow> {
    #[inline]
    pub unsafe fn v8_new_98ee4() -> Self { Self { has_value_: false, value_: temporal_rs_ArithmeticOverflow::new() } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_5d52a(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_ArithmeticOverflow::new() }
    }
}

impl Maybe<temporal_rs_Disambiguation> {
    #[inline]
    pub unsafe fn v8_new_5b9bd() -> Self { Self { has_value_: false, value_: temporal_rs_Disambiguation::new() } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_9209a(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_Disambiguation::new() }
    }
}

impl Maybe<temporal_rs_DisplayCalendar> {
    #[inline]
    pub unsafe fn v8_new_4da35() -> Self { Self { has_value_: false, value_: temporal_rs_DisplayCalendar::new() } }
}

impl Maybe<temporal_rs_DisplayOffset> {
    #[inline]
    pub unsafe fn v8_new_71090() -> Self { Self { has_value_: false, value_: temporal_rs_DisplayOffset::new() } }
}

impl Maybe<temporal_rs_DisplayTimeZone> {
    #[inline]
    pub unsafe fn v8_new_22ecb() -> Self { Self { has_value_: false, value_: temporal_rs_DisplayTimeZone::new() } }
}

impl Maybe<temporal_rs_OffsetDisambiguation> {
    #[inline]
    pub unsafe fn v8_new_acab7() -> Self { Self { has_value_: false, value_: temporal_rs_OffsetDisambiguation::new() } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_7c0bb(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_OffsetDisambiguation::new() }
    }
}

impl Maybe<temporal_rs_RoundingMode> {
    #[inline]
    pub unsafe fn v8_new_b81d7() -> Self { Self { has_value_: false, value_: temporal_rs_RoundingMode::new() } }
}

impl Maybe<temporal_rs_TransitionDirection> {
    #[inline]
    pub unsafe fn v8_new_bd491() -> Self { Self { has_value_: false, value_: temporal_rs_TransitionDirection::new() } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_a06da(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_TransitionDirection::new() }
    }
}

impl Maybe<u8> {
    #[inline]
    pub unsafe fn v8_new_136c5() -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe<u32> {
    #[inline]
    pub unsafe fn v8_new_22c1f() -> Self { Self { has_value_: false, value_: 0 } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_63471(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl<T: Copy> Maybe<base_Vector_d161b<T>> {
    #[inline]
    pub unsafe fn v8_new_23ba1() -> Self { Self { has_value_: false, value_: base_Vector_d161b::<T>::new() } }
}

impl Maybe<PropertyDescriptor> {
    #[inline]
    pub unsafe fn v8_new_de7e4() -> Self { Self { has_value_: false, value_: PropertyDescriptor::new() } }
}

impl<T: Copy> Maybe<T> {
    #[inline]
    pub unsafe fn v8_new_fd969() -> Self { Self { has_value_: false, value_: rt::zeroed::<T>() } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_7b0d5(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: rt::room::<T>() }
    }

    #[inline(always)]
    pub unsafe fn v8_IsNothing_const_179c1(self) -> bool { !self.has_value_ }

    #[inline(always)]
    pub unsafe fn v8_IsNothing_const_6c7a1(this: *const Self) -> bool { !(*this).has_value_ }

    #[inline(always)]
    pub unsafe fn v8_IsJust_const_90e4f(self) -> bool { self.has_value_ }

    #[inline(always)]
    pub unsafe fn v8_IsJust_const_781cf(this: *const Self) -> bool { (*this).has_value_ }

    /// *
    /// Same as IsNothing(). It's useful for unified handling of empty states
    /// with v8::MaybeLocal<T>.
    #[inline(always)]
    pub unsafe fn v8_IsEmpty_const_ccf13(self) -> bool { self.v8_IsNothing_const_179c1() }

    #[inline(always)]
    pub unsafe fn v8_IsEmpty_const_0dcf9(this: *const Self) -> bool { Self::v8_IsNothing_const_6c7a1(this) }

    /// *
    /// An alias for |FromJust|. Will crash if the Maybe<> is nothing.
    #[inline(always)]
    pub unsafe fn v8_ToChecked_const_dd023(this: *const Self) -> T { Self::v8_FromJust_const_fc48b(this) }

    #[inline(always)]
    pub unsafe fn v8_To_T_const_78c1d(this: *const Self, out: *mut T) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            *out = (*this).value_;
        }
        (*this).v8_IsJust_const_90e4f()
    }

    #[inline(always)]
    pub unsafe fn v8_To_T_const_14235(this: *const Self, out: *mut T) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            *out = (*this).value_;
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline(always)]
    pub unsafe fn MoveTo(this: *mut Self, out: *mut T) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            *out = (*this).value_;
        }
        (*this).v8_IsJust_const_90e4f()
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_fc48b(this: *const Self) -> T {
        if !(*this).v8_IsJust_const_90e4f() {
            FromJustIsNothing();
        }
        (*this).value_
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_const_4ae7b(this: *const Self) -> T {
        if !Self::v8_IsJust_const_781cf(this) {
            FromJustIsNothing();
        }
        (*this).value_
    }

    #[inline(always)]
    pub unsafe fn v8_FromJust_d919d(this: *mut Self) -> T {
        if !(*this).v8_IsJust_const_90e4f() {
            FromJustIsNothing();
        }
        (*this).value_
    }

    /// *
    /// Converts this Maybe<> to a value of type T, using a default value if this
    /// Maybe<> is nothing (empty).
    #[inline(always)]
    pub unsafe fn FromMaybe(self, default_value: *const T) -> T {
        if self.has_value_ { self.value_ } else { *default_value }
    }

    #[inline]
    pub unsafe fn v8_new_T_b00b9(t: T) -> Self { Self { has_value_: true, value_: t } }

    #[inline]
    pub unsafe fn v8_new_T_98207(t: *const T) -> Self { Self { has_value_: true, value_: *t } }

    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, t: *const T) {
        (*this).has_value_ = true;
        (*this).value_ = *t;
    }

    #[inline]
    pub unsafe fn v8_new_T_2167f(t: T) -> Self { Self { has_value_: true, value_: t } }

    #[inline]
    pub unsafe fn v8_new_T_4940f(t: *mut T) -> Self { Self { has_value_: true, value_: *t } }
}

impl Maybe<ExternalReferenceEncoder_Value> {
    #[inline]
    pub unsafe fn v8_new_5e782() -> Self { Self { has_value_: false, value_: ExternalReferenceEncoder_Value::new() } }
}

impl Maybe<IntlMathematicalValue> {
    #[inline]
    pub unsafe fn v8_new_0620e() -> Self { Self { has_value_: false, value_: IntlMathematicalValue::new() } }

    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_46d85(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: IntlMathematicalValue::new() }
    }
}

impl Maybe<OuterContext> {
    #[inline]
    pub unsafe fn v8_new_baa1e() -> Self { Self { has_value_: false, value_: OuterContext::new() } }
}

impl Maybe<Variable> {
    #[inline]
    pub unsafe fn v8_new_d2021() -> Self { Self { has_value_: false, value_: Variable::new() } }
}

impl Maybe<bool> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_ee4c0(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: false } }

    /// *
    /// Short-hand for ToChecked(), which doesn't return a value. To be used, where
    /// the actual value of the Maybe is not needed like Object::Set.
    #[inline(always)]
    pub unsafe fn Check(self) {
        if !self.v8_IsJust_const_90e4f() {
            FromJustIsNothing();
        }
    }

    #[inline(always)]
    pub unsafe fn op_eq_Maybe_bool_ref(this: *const Self, other: *const Self) -> bool {
        (*this).v8_IsJust_const_90e4f() == (*other).v8_IsJust_const_90e4f()
            && (!(*this).v8_IsJust_const_90e4f()
                || Self::v8_FromJust_const_fc48b(this) == Self::v8_FromJust_const_fc48b(other))
    }

    #[inline(always)]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq_Maybe_bool_ref(this, other) }
}

impl Maybe<i8> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_d36b1(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe<__Cr_optional_15d95<f64>> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_308a4(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: __Cr_optional_15d95::<f64>::__Cr_new_b53cd() }
    }
}

impl Maybe<__Cr_optional_15d95<isize>> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_60807(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: __Cr_optional_15d95::<isize>::__Cr_new_9baca() }
    }
}

impl Maybe<__Cr_optional_15d95<temporal_rs_Unit>> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_aa2cc(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043() }
    }
}

impl<T: Copy> Maybe<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_67ea3(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157() }
    }

    #[inline]
    pub unsafe fn v8_new_T_68983(t: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>) -> Self {
        Self { has_value_: true, value_: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(t) }
    }
}

impl Maybe<temporal_rs_AnyCalendarKind> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_4d9e5(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_AnyCalendarKind::new() }
    }
}

impl Maybe<temporal_rs_DifferenceSettings> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_540a7(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_DifferenceSettings::new() }
    }
}

impl Maybe<temporal_rs_PartialDate> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_0d475(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_PartialDate::new() }
    }

    #[inline(always)]
    pub unsafe fn To_PartialDate_ptr(this: *const Self, out: *mut temporal_rs_PartialDate) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            temporal_rs_PartialDate::op_assign(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }
}

impl Maybe<temporal_rs_PartialDateTime> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_7e5f9(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_PartialDateTime::new() }
    }

    #[inline(always)]
    pub unsafe fn To_PartialDateTime_ptr(this: *const Self, out: *mut temporal_rs_PartialDateTime) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            temporal_rs_PartialDateTime::op_assign(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }
}

impl Maybe<temporal_rs_PartialDuration> {
    #[inline(always)]
    pub unsafe fn v8_ctor_NullMaybeType_5e596(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        temporal_rs_PartialDuration::ctor(&raw mut (*this).value_);
    }
}

impl Maybe<temporal_rs_PartialTime> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_acc24(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_PartialTime::new() }
    }
}

impl Maybe<temporal_rs_PartialZonedDateTime> {
    #[inline(always)]
    pub unsafe fn v8_ctor_NullMaybeType_92be3(this: *mut Self, p1: NullMaybeType) {
        (*this).has_value_ = false;
        temporal_rs_PartialZonedDateTime::ctor(&raw mut (*this).value_);
    }
}

impl Maybe<temporal_rs_Precision> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_4a59e(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: temporal_rs_Precision::new() }
    }
}

impl Maybe<u8> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_ea9f7(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe<usize> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_86f7c(p1: NullMaybeType) -> Self { Self { has_value_: false, value_: 0 } }
}

impl Maybe<TimeRecord> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_15414(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: TimeRecord::new() }
    }
}

impl Maybe<ZDTOptions> {
    #[inline(always)]
    pub unsafe fn v8_new_NullMaybeType_e4a82(p1: NullMaybeType) -> Self {
        Self { has_value_: false, value_: ZDTOptions::new() }
    }
}

impl<T: Copy> Maybe<__Cr_optional_15d95<T>> {
    #[inline(always)]
    pub unsafe fn v8_To_T_const_44cf5(this: *const Self, out: *mut __Cr_optional_15d95<T>) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            __Cr_optional_15d95::<T>::__Cr_op_assign_T_def2d(out, &raw const (*this).value_);
        }
        Self::v8_IsJust_const_781cf(this)
    }

    #[inline(always)]
    pub unsafe fn v8_To_T_const_7ef9b(this: *const Self, out: *mut __Cr_optional_15d95<T>) -> bool {
        if (*this).v8_IsJust_const_90e4f() {
            __Cr_optional_15d95::<T>::__Cr_op_assign_T_def2d(out, &raw const (*this).value_);
        }
        (*this).v8_IsJust_const_90e4f()
    }
}

impl Maybe<temporal_rs_TimeZone> {
    #[inline(always)]
    pub unsafe fn MoveTo_TimeZone_ptr(this: *mut Self, out: *mut temporal_rs_TimeZone) -> bool {
        if Self::v8_IsJust_const_781cf(this) {
            *out = (*this).value_;
        }
        Self::v8_IsJust_const_781cf(this)
    }
}

#[inline]
pub unsafe fn v8_Nothing_135_38e2d() -> Maybe<i32> { Maybe::<i32>::v8_new_ec727() }

#[inline]
pub unsafe fn v8_Nothing_135_9b137() -> Maybe<bool> { Maybe::<bool>::v8_new_0d463() }

#[inline]
pub unsafe fn Nothing_f64() -> Maybe<f64> { Maybe::<f64>::v8_new_6a645() }

#[inline]
pub unsafe fn Nothing_Locale(ret: *mut Maybe<Locale>) {
    *ret = rt::zeroed!(Maybe<Locale>);
    Maybe::<Locale>::v8_ctor_826d1(ret);
}

#[inline]
pub unsafe fn Nothing_isize() -> Maybe<isize> { Maybe::<isize>::v8_new_0d559() }

#[inline]
pub unsafe fn v8_Nothing_135_11e2f() -> Maybe<usize> { Maybe::<usize>::v8_new_19a81() }

#[inline]
pub unsafe fn v8_Nothing_135_729ab<T: Copy>() -> Maybe<*mut T> { Maybe::<*mut T>::v8_new_ab397() }

#[inline]
pub unsafe fn Nothing_optional_Value() -> Maybe<__Cr_optional_15d95<u32>> {
    Maybe::<__Cr_optional_15d95<u32>>::v8_new_a5afa()
}

#[inline]
pub unsafe fn Nothing_pair_MeasureUnit_MeasureUnit(ret: *mut Maybe_pair_MeasureUnit_MeasureUnit) {
    *ret = rt::zeroed!(Maybe_pair_MeasureUnit_MeasureUnit);
    Maybe_pair_MeasureUnit_MeasureUnit::v8_ctor_af37b(ret);
}

#[inline]
pub unsafe fn Nothing_3cc5() -> Maybe_ce25 { Maybe_ce25::v8_new_91875() }

#[inline]
pub unsafe fn Nothing_string(ret: *mut Maybe<basic_string<i8>>) { Maybe::<basic_string<i8>>::v8_ctor_90cc3(ret); }

#[inline]
pub unsafe fn Nothing_string_view() -> Maybe_string_view { Maybe_string_view::v8_new_28597() }

#[inline]
pub unsafe fn v8_Nothing_135_280d5<T: Copy>(ret: *mut Maybe<__Cr_vector_a38e9<T, allocator<T>>>) {
    *ret = Maybe::<__Cr_vector_a38e9<T, allocator<T>>>::v8_new_ca101();
}

#[inline]
pub unsafe fn Nothing_ArithmeticOverflow() -> Maybe<temporal_rs_ArithmeticOverflow> {
    Maybe::<temporal_rs_ArithmeticOverflow>::v8_new_98ee4()
}

#[inline]
pub unsafe fn Nothing_Disambiguation() -> Maybe<temporal_rs_Disambiguation> {
    Maybe::<temporal_rs_Disambiguation>::v8_new_5b9bd()
}

#[inline]
pub unsafe fn Nothing_DisplayCalendar() -> Maybe<temporal_rs_DisplayCalendar> {
    Maybe::<temporal_rs_DisplayCalendar>::v8_new_4da35()
}

#[inline]
pub unsafe fn Nothing_DisplayOffset() -> Maybe<temporal_rs_DisplayOffset> {
    Maybe::<temporal_rs_DisplayOffset>::v8_new_71090()
}

#[inline]
pub unsafe fn Nothing_DisplayTimeZone() -> Maybe<temporal_rs_DisplayTimeZone> {
    Maybe::<temporal_rs_DisplayTimeZone>::v8_new_22ecb()
}

#[inline]
pub unsafe fn Nothing_OffsetDisambiguation() -> Maybe<temporal_rs_OffsetDisambiguation> {
    Maybe::<temporal_rs_OffsetDisambiguation>::v8_new_acab7()
}

#[inline]
pub unsafe fn Nothing_RoundingMode() -> Maybe<temporal_rs_RoundingMode> {
    Maybe::<temporal_rs_RoundingMode>::v8_new_b81d7()
}

#[inline]
pub unsafe fn Nothing_TransitionDirection() -> Maybe<temporal_rs_TransitionDirection> {
    Maybe::<temporal_rs_TransitionDirection>::v8_new_bd491()
}

#[inline]
pub unsafe fn v8_Nothing_135_2a129() -> Maybe<u8> { Maybe::<u8>::v8_new_136c5() }

#[inline]
pub unsafe fn v8_Nothing_135_f3b17() -> Maybe<u32> { Maybe::<u32>::v8_new_22c1f() }

#[inline]
pub unsafe fn v8_Nothing_135_32b19<T: Copy>() -> Maybe<base_Vector_d161b<T>> {
    Maybe::<base_Vector_d161b<T>>::v8_new_23ba1()
}

#[inline]
pub unsafe fn Nothing_PropertyDescriptor() -> Maybe<PropertyDescriptor> { Maybe::<PropertyDescriptor>::v8_new_de7e4() }

#[inline]
pub unsafe fn Nothing_GCOptions(ret: *mut Maybe<GCOptions>) {
    *ret = rt::zeroed!(Maybe<GCOptions>);
    Maybe::<GCOptions>::v8_ctor_5f48f(ret);
}

#[inline]
pub unsafe fn v8_Nothing_135_40f63<T: Copy>() -> Maybe<T> { Maybe::<T>::v8_new_fd969() }

#[inline]
pub unsafe fn Nothing_Value() -> Maybe<ExternalReferenceEncoder_Value> {
    Maybe::<ExternalReferenceEncoder_Value>::v8_new_5e782()
}

#[inline]
pub unsafe fn Nothing_ResolvedLocale(ret: *mut Maybe<Intl_ResolvedLocale>) {
    *ret = rt::zeroed!(Maybe<Intl_ResolvedLocale>);
    Maybe::<Intl_ResolvedLocale>::v8_ctor_29f33(ret);
}

#[inline]
pub unsafe fn Nothing_IntlMathematicalValue() -> Maybe<IntlMathematicalValue> {
    Maybe::<IntlMathematicalValue>::v8_new_0620e()
}

#[inline]
pub unsafe fn Nothing_OuterContext() -> Maybe<OuterContext> { Maybe::<OuterContext>::v8_new_baa1e() }

#[inline]
pub unsafe fn Nothing_Variable() -> Maybe<Variable> { Maybe::<Variable>::v8_new_d2021() }

#[inline]
pub unsafe fn v8_Just_T_140_d378b<T: Copy>(t: T) -> Maybe<T> { Maybe::<T>::v8_new_T_b00b9(t) }

#[inline]
pub unsafe fn Just_Formattable(ret: *mut Maybe<Formattable>, t: *const Formattable) {
    Maybe::<Formattable>::v8_ctor_Formattable_ref_7e543(ret, t);
}

#[inline]
pub unsafe fn Just_Locale(ret: *mut Maybe<Locale>, t: *const Locale) { Maybe::<Locale>::ctor_Locale_ref(ret, t); }

#[inline]
pub unsafe fn Just_UnicodeString(ret: *mut Maybe<UnicodeString>, t: *const UnicodeString) {
    Maybe::<UnicodeString>::v8_ctor_UnicodeString_ref_f083f(ret, t);
}

#[inline]
pub unsafe fn Just_LocalizedNumberRangeFormatter(
    ret: *mut Maybe<LocalizedNumberRangeFormatter>,
    t: *const LocalizedNumberRangeFormatter,
) {
    Maybe::<LocalizedNumberRangeFormatter>::ctor_LocalizedNumberRangeFormatter_ref(ret, t);
}

#[inline]
pub unsafe fn Just_pair_MeasureUnit_MeasureUnit(
    ret: *mut Maybe_pair_MeasureUnit_MeasureUnit,
    t: *const pair<MeasureUnit, MeasureUnit>,
) {
    Maybe_pair_MeasureUnit_MeasureUnit::ctor_pair_MeasureUnit_MeasureUnit_ref(ret, t);
}

#[inline]
pub unsafe fn Just_string(ret: *mut Maybe<basic_string<i8>>, t: *const basic_string<i8>) {
    Maybe::<basic_string<i8>>::v8_ctor_string_ref_9822c(ret, t);
}

#[inline]
pub unsafe fn Just_vector_UnicodeString(ret: *mut Maybe<vector_UnicodeString>, t: *const vector_UnicodeString) {
    Maybe::<vector_UnicodeString>::ctor_vector_UnicodeString_ref(ret, t);
}

#[inline]
pub unsafe fn Just_vector_string(ret: *mut Maybe<vector_string>, t: *const vector_string) {
    Maybe::<vector_string>::ctor_vector_string_ref(ret, t);
}

#[inline]
pub unsafe fn v8_Just_T_140_39007<T: Copy>(t: *const T) -> Maybe<T> { Maybe::<T>::v8_new_T_98207(t) }

#[inline]
pub unsafe fn v8_Just_T_140_0fd59<T: Copy>(t: *const T) -> Maybe<T> {
    rt::local!(v_1, Maybe<T>);
    Maybe::<T>::ctor_T(v_1, t);
    *v_1
}

#[inline]
pub unsafe fn Just_GCOptions(ret: *mut Maybe<GCOptions>, t: *const GCOptions) {
    Maybe::<GCOptions>::v8_ctor_GCOptions_ref_884e2(ret, t);
}

/// Don't use forwarding references here but instead use two overloads.
/// Forwarding references only work when type deduction takes place, which is not
/// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn v8_Just_T_148_b0ff5<T: Copy>(t: T) -> Maybe<T> { Maybe::<T>::v8_new_T_2167f(t) }

#[inline]
pub unsafe fn Just_Formattable_148(ret: *mut Maybe<Formattable>, t: *mut Formattable) {
    Maybe::<Formattable>::v8_ctor_Formattable_ref_fbfdb(ret, t);
}

#[inline]
pub unsafe fn Just_UnicodeString_148(ret: *mut Maybe<UnicodeString>, t: *mut UnicodeString) {
    Maybe::<UnicodeString>::v8_ctor_UnicodeString_ref_26a0a(ret, t);
}

#[inline]
pub unsafe fn Just_FormattedNumber(ret: *mut Maybe<FormattedNumber>, t: *mut FormattedNumber) {
    Maybe::<FormattedNumber>::ctor_FormattedNumber_ref(ret, t);
}

#[inline]
pub unsafe fn Just_FormattedNumberRange(ret: *mut Maybe<FormattedNumberRange>, t: *mut FormattedNumberRange) {
    Maybe::<FormattedNumberRange>::ctor_FormattedNumberRange_ref(ret, t);
}

#[inline]
pub unsafe fn Just_string_148(ret: *mut Maybe<basic_string<i8>>, t: *mut basic_string<i8>) {
    Maybe::<basic_string<i8>>::v8_ctor_string_ref_828d6(ret, t);
}

#[inline]
pub unsafe fn v8_Just_T_148_1b62d<T: Copy>(
    t: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
) -> Maybe<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    Maybe::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::v8_new_T_68983(t)
}

#[inline]
pub unsafe fn v8_Just_T_148_aad59<T: Copy>(
    ret: *mut Maybe<__Cr_vector_a38e9<T, allocator<T>>>,
    t: *mut __Cr_vector_a38e9<T, allocator<T>>,
) {
    *ret = Maybe::<__Cr_vector_a38e9<T, allocator<T>>>::v8_new_T_d8cdf(t);
}

#[inline]
pub unsafe fn v8_Just_T_148_a65d7<T: Copy>(t: *mut T) -> Maybe<T> { Maybe::<T>::v8_new_T_4940f(t) }

#[inline]
pub unsafe fn Just_OwnedRelativeTo(t: *mut temporal_rs_OwnedRelativeTo) -> Maybe<temporal_rs_OwnedRelativeTo> {
    Maybe::<temporal_rs_OwnedRelativeTo>::new_OwnedRelativeTo_ref(t)
}

#[inline]
pub unsafe fn Just_GCOptions_148(ret: *mut Maybe<GCOptions>, t: *mut GCOptions) {
    Maybe::<GCOptions>::v8_ctor_GCOptions_ref_141ff(ret, t);
}

#[inline]
pub unsafe fn Just_Ptr(t: *mut CppGCManaged_Ptr<PlainTime>) -> Maybe<CppGCManaged_Ptr<PlainTime>> {
    Maybe::<CppGCManaged_Ptr<PlainTime>>::new_Ptr_ref(t)
}

#[inline]
pub unsafe fn Just_ResolvedLocale(ret: *mut Maybe<Intl_ResolvedLocale>, t: *mut Intl_ResolvedLocale) {
    Maybe::<Intl_ResolvedLocale>::ctor_ResolvedLocale_ref(ret, t);
}

#[inline]
pub unsafe fn Just_CombinedRecord(ret: *mut Maybe<CombinedRecord>, t: *mut CombinedRecord) {
    Maybe::<CombinedRecord>::ctor_CombinedRecord_ref(ret, t);
}

#[inline]
pub unsafe fn Just_RelativeTo(t: *mut RelativeTo) -> Maybe<RelativeTo> { Maybe::<RelativeTo>::new_RelativeTo_ref(t) }

/// A template specialization of Maybe<T> for the case of T = void.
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
