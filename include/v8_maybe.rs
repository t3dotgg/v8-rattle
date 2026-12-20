// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::utility::pair;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Eq;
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
#[cfg(feature = "v8")]
use crate::src::api::api::from_just_is_nothing;
#[cfg(feature = "v8")]
use crate::src::objects::js_temporal_objects;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::ResolvedLocale;
#[cfg(feature = "v8")]
use crate::src::objects::js_temporal_objects::{CombinedRecord, MoveTo, New_2};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeType {
    pub _empty: u8,
}

pub const NULL_MAYBE: NullMaybeType = NullMaybeType { _empty: 0 };

pub trait Destroy<T, U, V, const N: usize, const M: isize, const K: u32>: Sized {
    unsafe fn destroy(this: *mut Self);
}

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
        T: Construct_3,
    {
        (*this).has_value = false;
        <T as Construct_3>::construct(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn new_2() -> Self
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
    pub unsafe fn construct_from_null_maybe_type(this: *mut Self, p1: NullMaybeType)
    where
        T: Construct,
    {
        (*this).has_value = false;
        <T as Construct>::construct(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type(p1: NullMaybeType) -> Self {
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

    /// Same as is_nothing(). It's useful for unified handling of empty states
    /// with v8::MaybeLocal<T>.
    #[inline(always)]
    pub unsafe fn is_empty(self) -> bool { self.is_nothing() }

    #[inline(always)]
    pub unsafe fn is_empty_2(this: *const Self) -> bool { Self::is_nothing_2(this) }

    /// An alias for |from_just|. Will crash if the Maybe<> is nothing.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn to_checked(this: *const Self) -> T { Self::from_just(this) }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), |false| is returned and |out| is left untouched.
    #[inline(always)]
    pub unsafe fn to(this: *const Self, out: *mut T) -> bool {
        if (*this).is_just() {
            *out = (*this).value;
        }
        (*this).is_just()
    }

    #[inline(always)]
    pub unsafe fn to_ptr_2(this: *const Self, out: *mut T) -> bool
    where
        T: AssignMove<*const T, (), (), ()>,
    {
        if Self::is_just_2(this) {
            <T as AssignMove<*const T, (), (), ()>>::assign_move(out, &raw const (*this).value);
        }
        Self::is_just_2(this)
    }

    #[inline(always)]
    pub unsafe fn to_ptr(this: *const Self, out: *mut T) -> bool {
        if Self::is_just_2(this) {
            *out = (*this).value;
        }
        Self::is_just_2(this)
    }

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
        T: AssignMove<*mut T, (), (), ()>,
    {
        if Self::is_just_2(this) {
            <T as AssignMove<*mut T, (), (), ()>>::assign_move(out, &raw mut (*this).value);
        }
        Self::is_just_2(this)
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_just(this: *const Self) -> T {
        if !(*this).is_just() {
            from_just_is_nothing();
        }
        (*this).value
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_just_3(this: *const Self) -> T {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        (*this).value
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_just_2(ret: *mut T, this: *const Self)
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        if !Self::is_just_2(this) {
            from_just_is_nothing();
        }
        *ret = <T as NewWithZone<*const T, (), false, (), (), false>>::new(&raw const (*this).value);
    }

    /// Converts this Maybe<> to a value of type T. If this Maybe<> is
    /// nothing (empty), V8 will crash the process.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn from_just_move(this: *mut Self) -> T {
        if !(*this).is_just() {
            from_just_is_nothing();
        }
        (*this).value
    }

    /// Converts this Maybe<> to a value of type T, using a default value if this
    /// Maybe<> is nothing (empty).
    #[inline(always)]
    pub unsafe fn from_maybe(self, default_value: *const T) -> T {
        if self.has_value { self.value } else { *default_value }
    }

    #[inline]
    pub unsafe fn with_t_copy(t: T) -> Self { Self { has_value: true, value: t } }

    #[inline]
    pub unsafe fn with_t_copy_3(t: *const T) -> Self
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        Self { has_value: true, value: <T as NewWithZone<*const T, (), false, (), (), false>>::new(t) }
    }

    #[inline]
    pub unsafe fn with_t_copy_2(t: *const T) -> Self { Self { has_value: true, value: *t } }

    #[inline]
    pub unsafe fn construct_with_t_copy(this: *mut Self, t: *const T) {
        (*this).has_value = true;
        (*this).value = *t;
    }

    #[inline]
    pub unsafe fn with_t_move(t: T) -> Self { Self { has_value: true, value: t } }

    #[inline]
    pub unsafe fn with_t(t: *mut T) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self { has_value: true, value: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(t) }
    }

    #[inline]
    pub unsafe fn with_t_move_2(t: *mut T) -> Self { Self { has_value: true, value: *t } }

    #[inline]
    pub unsafe fn construct_with_t(this: *mut Self, t: *mut T)
    where
        T: ConstructMove,
    {
        (*this).has_value = true;
        <T as ConstructMove>::construct_move(&raw mut (*this).value, t);
    }
}

impl<T: Copy> Maybe<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: OperatorDelete,
    {
        unique_ptr::<T, default_delete<T>>::destroy_5(&raw mut (*this).value);
    }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type_2(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: unique_ptr::<T, default_delete<T>>::new() }
    }

    #[inline(always)]
    pub unsafe fn move_to_unique_ptr(this: *mut Self, out: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        T: OperatorDelete,
    {
        if (*this).is_just() {
            unique_ptr::<T, default_delete<T>>::assign_move_unique_ptr_3(out, &raw mut (*this).value);
        }
        (*this).is_just()
    }
}

impl Maybe<usize> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }
}

impl<T: Copy> Maybe<*mut T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: std::ptr::null_mut::<T>() } }
}

impl Maybe<u8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }
}

impl Maybe<u32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value: false, value: 0 } }

    #[inline(always)]
    pub unsafe fn from_null_maybe_type_null_maybe_type_2(p1: NullMaybeType) -> Self {
        Self { has_value: false, value: 0 }
    }
}

impl<T: Copy> Maybe<optional<T>> {
    #[inline(always)]
    pub unsafe fn to_optional(this: *const Self, out: *mut optional<T>) -> bool {
        if (*this).is_just() {
            optional::<T>::assign_optional(out, &raw const (*this).value);
        }
        (*this).is_just()
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait Construct_3: Sized {
    unsafe fn construct(this: *mut Self);
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<Locale> as Construct_2: construct(this: *mut Self) = Maybe::<Locale>::construct_locale);
#[cfg(feature = "v8")]
rt::forward!(Maybe<pair<MeasureUnit, MeasureUnit>> as Construct_2: construct(this: *mut Self) = Self::construct);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ResolvedLocale> as Construct_2: construct(this: *mut Self) = Self::construct);

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<bool> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Maybe::<bool>::from_null_maybe_type_bool);
#[cfg(feature = "v8")]
rt::forward!(Maybe<f64> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Maybe::<f64>::from_null_maybe_type_f64);
#[cfg(feature = "v8")]
rt::forward!(Maybe<i32> as New_2: new(p1: NullMaybeType) -> Self = Maybe::<i32>::from_null_maybe_type_i32);
#[cfg(feature = "v8")]
rt::forward!(Maybe<isize> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Maybe::<isize>::from_null_maybe_type_isize);
#[cfg(feature = "v8")]
rt::forward!(Maybe<i8> as js_temporal_objects::New: new(p1: NullMaybeType) -> Self = Maybe::<i8>::from_null_maybe_type_i8);
#[cfg(feature = "v8")]
rt::forward!(Maybe<u8> as New_2: new(p1: NullMaybeType) -> Self = Maybe::<u8>::from_null_maybe_type_u8);

pub trait AssignMove<T, U, V, W>: Sized {
    unsafe fn assign_move(this: *mut Self, __u: T) -> *mut Self;
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<bool> as MoveTo<bool>: move_to(this: *mut Self, out: *mut bool) -> bool = Self::move_to_ptr);
#[cfg(feature = "v8")]
rt::forward!(Maybe<f64> as MoveTo<f64>: move_to(this: *mut Self, out: *mut f64) -> bool = Self::move_to_ptr);
#[cfg(feature = "v8")]
rt::forward!(Maybe<TimeZone> as MoveTo<TimeZone>: move_to(this: *mut Self, out: *mut TimeZone) -> bool = Maybe::<TimeZone>::move_to_time_zone);

pub trait NewWithZone<T, U, const N: bool, V, W, const M: bool>: Sized {
    unsafe fn new(zone: T) -> Self;
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<bool> as Eq: eq(this: *const Self, other: *const Self) -> bool = Maybe::<bool>::eq);
#[cfg(feature = "unittests")]
rt::forward!(Maybe<i32> as logging::Eq<*const Maybe<i32>>: eq(this: *const Self, other: *const Self) -> bool = Maybe::<i32>::eq);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Formattable> as ConstructWithTFormattable<Formattable>: construct(this: *mut Self, t: *const Formattable) = Maybe::<Formattable>::construct_with_t_copy_formattable);
#[cfg(feature = "v8")]
rt::forward!(Maybe<Locale> as ConstructWithTFormattable<Locale>: construct(this: *mut Self, t: *const Locale) = Maybe::<Locale>::construct_with_t_copy_locale);
#[cfg(feature = "v8")]
rt::forward!(Maybe<UnicodeString> as ConstructWithTFormattable<UnicodeString>: construct(this: *mut Self, t: *const UnicodeString) = Maybe::<UnicodeString>::construct_with_t_copy_unicode_string);
#[cfg(feature = "v8")]
rt::forward!(Maybe<LocalizedNumberRangeFormatter> as ConstructWithTFormattable<LocalizedNumberRangeFormatter>: construct(this: *mut Self, t: *const LocalizedNumberRangeFormatter) = Maybe::<LocalizedNumberRangeFormatter>::construct_with_t_copy_localized_number_range_formatter);
#[cfg(feature = "v8")]
rt::forward!(Maybe<pair<MeasureUnit, MeasureUnit>> as ConstructWithTFormattable<pair<MeasureUnit, MeasureUnit>>: construct(this: *mut Self, t: *const pair<MeasureUnit, MeasureUnit>) = Maybe::<pair<MeasureUnit, MeasureUnit>>::construct_with_t_copy_measure_unit);

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
}

#[cfg(feature = "v8")]
rt::forward!(Maybe<Formattable> as ConstructWithT<Formattable>: construct(this: *mut Self, t: *mut Formattable) = Maybe::<Formattable>::construct_with_t_formattable);
#[cfg(feature = "v8")]
rt::forward!(Maybe<UnicodeString> as ConstructWithT<UnicodeString>: construct(this: *mut Self, t: *mut UnicodeString) = Maybe::<UnicodeString>::construct_with_t_unicode_string);
#[cfg(feature = "v8")]
rt::forward!(Maybe<FormattedNumber> as ConstructWithT<FormattedNumber>: construct(this: *mut Self, t: *mut FormattedNumber) = Maybe::<FormattedNumber>::construct_with_t_formatted_number);
#[cfg(feature = "v8")]
rt::forward!(Maybe<FormattedNumberRange> as ConstructWithT<FormattedNumberRange>: construct(this: *mut Self, t: *mut FormattedNumberRange) = Maybe::<FormattedNumberRange>::construct_with_t_formatted_number_range);
#[cfg(feature = "v8")]
rt::forward!(Maybe<ResolvedLocale> as ConstructWithT<ResolvedLocale>: construct(this: *mut Self, t: *mut ResolvedLocale) = Self::construct_with_t);
#[cfg(feature = "v8")]
rt::forward!(Maybe<CombinedRecord> as ConstructWithT<CombinedRecord>: construct(this: *mut Self, t: *mut CombinedRecord) = Self::construct_with_t);

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self);
}

#[inline]
pub unsafe fn nothing_5<T: Copy>(ret: *mut Maybe<T>)
where
    Maybe<T>: Construct_2,
{
    *ret = rt::zeroed::<Maybe<T>>();
    <Maybe<T> as Construct_2>::construct(ret);
}

#[inline]
pub unsafe fn nothing_6() -> Maybe<usize> { Maybe::<usize>::new() }

#[inline]
pub unsafe fn nothing_8<T: Copy>() -> Maybe<*mut T> { Maybe::<*mut T>::new() }

#[inline]
pub unsafe fn nothing<T: Copy>() -> Maybe<T>
where
    T: New,
{
    Maybe::<T>::new_2()
}

#[inline]
pub unsafe fn nothing_4<T: Copy>(ret: *mut Maybe<T>)
where
    T: New,
{
    *ret = Maybe::<T>::new_2();
}

#[inline]
pub unsafe fn nothing_7() -> Maybe<u8> { Maybe::<u8>::new() }

#[inline]
pub unsafe fn nothing_2() -> Maybe<u32> { Maybe::<u32>::new() }

#[inline]
pub unsafe fn nothing_3<T: Copy>() -> Maybe<T> { Maybe::<T>::new_3() }

pub trait ConstructWithTFormattable<T>: Sized {
    unsafe fn construct(this: *mut Self, t: *const T);
}

#[inline]
pub unsafe fn just_copy<T: Copy>(t: T) -> Maybe<T> { Maybe::<T>::with_t_copy(t) }

#[inline]
pub unsafe fn just_copy_2<T: Copy>(ret: *mut Maybe<T>, t: *const T)
where
    Maybe<T>: ConstructWithTFormattable<T>,
{
    <Maybe<T> as ConstructWithTFormattable<T>>::construct(ret, t);
}

#[inline]
pub unsafe fn just_copy_3<T: Copy>(ret: *mut Maybe<T>, t: *const T)
where
    T: NewWithZone<*const T, (), false, (), (), false>,
{
    *ret = Maybe::<T>::with_t_copy_3(t);
}

#[inline]
pub unsafe fn just_copy_4<T: Copy>(t: *const T) -> Maybe<T> { Maybe::<T>::with_t_copy_2(t) }

#[inline]
pub unsafe fn just_copy_5<T: Copy>(t: *const T) -> Maybe<T> {
    rt::local!(v = Maybe::<T>::construct_with_t_copy(t));
    *v
}

pub trait ConstructWithT<T>: Sized {
    unsafe fn construct(this: *mut Self, t: *mut T);
}

/// Don't use forwarding references here but instead use two overloads.
/// Forwarding references only work when type deduction takes place, which is not
/// the case for callsites such as Just<Type>(t).
#[inline]
pub unsafe fn just<T: Copy>(t: T) -> Maybe<T> { Maybe::<T>::with_t_move(t) }

#[inline]
pub unsafe fn just_3<T: Copy>(ret: *mut Maybe<T>, t: *mut T)
where
    Maybe<T>: ConstructWithT<T>,
{
    <Maybe<T> as ConstructWithT<T>>::construct(ret, t);
}

#[inline]
pub unsafe fn just_5<T: Copy>(ret: *mut Maybe<T>, t: *mut T)
where
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    *ret = Maybe::<T>::with_t(t);
}

#[inline]
pub unsafe fn just_2<T: Copy>(t: *mut T) -> Maybe<T>
where
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    Maybe::<T>::with_t(t)
}

#[inline]
pub unsafe fn just_4<T: Copy>(t: *mut T) -> Maybe<T> { Maybe::<T>::with_t_move_2(t) }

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
