// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/numberrangeformatter.h

use crate::imports::{
    FormattedNumberRange_VTABLE, icu_78_ctor_d8abf, icu_78_dtor_64fab, number_dtor_86a19, number_dtor_d4274,
};
use crate::lib::__atomic::atomic::__Cr_atomic_d8969;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_INVALID_STATE_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::UnlocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::unumberrangeformatter::{
    UNUM_IDENTITY_FALLBACK_APPROXIMATELY, UNUM_RANGE_COLLAPSE_AUTO, UNumberRangeCollapse, UNumberRangeIdentityFallback,
};
use crate::opaque::{NumberRangeFormatterImpl, UFormattedNumberRangeData};

// Other helper classes would go here, but there are none.

/// Do not enclose entire MacroProps with #ifndef U_HIDE_INTERNAL_API, needed for a protected field
/// * @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeMacroProps {
    pub _empty: [u8; 8],
    /// * @internal
    /// = NumberFormatter::with();
    pub formatter1: UnlocalizedNumberFormatter,
    /// * @internal
    /// = NumberFormatter::with();
    pub formatter2: UnlocalizedNumberFormatter,
    /// * @internal
    pub singleFormatter: bool,
    /// * @internal
    pub collapse: UNumberRangeCollapse,
    /// * @internal
    pub identityFallback: UNumberRangeIdentityFallback,
    /// * @internal
    pub locale: Locale,
}

impl RangeMacroProps {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnlocalizedNumberFormatter::ctor(&raw mut (*this).formatter1);
        UnlocalizedNumberFormatter::ctor(&raw mut (*this).formatter2);
        (*this).singleFormatter = true;
        (*this).collapse = UNUM_RANGE_COLLAPSE_AUTO;
        (*this).identityFallback = UNUM_IDENTITY_FALLBACK_APPROXIMATELY;
        icu_78_ctor_d8abf(&raw mut (*this).locale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        icu_78_dtor_64fab(&raw mut (*this).locale);
        UnlocalizedNumberFormatter::dtor(&raw mut (*this).formatter2);
        UnlocalizedNumberFormatter::dtor(&raw mut (*this).formatter1);
    }
}

/// *
/// An abstract base class for specifying settings related to number formatting. This class is implemented by
/// {@link UnlocalizedNumberRangeFormatter} and {@link LocalizedNumberRangeFormatter}. This class is not intended for
/// public subclassing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberRangeFormatterSettings<Derived> {
    // NOTE: Uses default copy and move constructors.
    pub fMacros: RangeMacroProps,
    pub _of: std::marker::PhantomData<Derived>,
}

impl NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RangeMacroProps::dtor(&raw mut (*this).fMacros); }
}

impl<Derived: Copy> NumberRangeFormatterSettings<Derived> {
    /// Don't construct me directly!  Use (Un)LocalizedNumberFormatter.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { RangeMacroProps::ctor(&raw mut (*this).fMacros); }
}

/// *
/// A NumberRangeFormatter that does not yet have a locale. In order to format, a locale must be specified.
///
/// Instances of this class are immutable and thread-safe.
///
/// @see NumberRangeFormatter
/// @stable ICU 63
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnlocalizedNumberRangeFormatter {
    pub base: NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter>,
    pub pad_656: [u8; 8],
}

impl rt::Destroy for UnlocalizedNumberRangeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnlocalizedNumberRangeFormatter) { UnlocalizedNumberRangeFormatter::dtor(this) }
}

impl UnlocalizedNumberRangeFormatter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NumberRangeFormatterSettings::<Self>::dtor(this as *mut NumberRangeFormatterSettings<Self>);
    }

    /// *
    /// Default constructor: puts the formatter into a valid but undefined state.
    ///
    /// @stable ICU 63
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NumberRangeFormatterSettings::<Self>::ctor(this as *mut NumberRangeFormatterSettings<Self>);
    }
}

/// *
/// A NumberRangeFormatter that has a locale associated with it; this means .formatRange() methods are available.
///
/// Instances of this class are immutable and thread-safe.
///
/// @see NumberFormatter
/// @stable ICU 63
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalizedNumberRangeFormatter {
    pub base: NumberRangeFormatterSettings<LocalizedNumberRangeFormatter>,
    pub fAtomicFormatter: __Cr_atomic_d8969<*mut NumberRangeFormatterImpl>,
}

impl rt::Destroy for LocalizedNumberRangeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalizedNumberRangeFormatter) { number_dtor_d4274(this) }
}

impl LocalizedNumberRangeFormatter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NumberRangeFormatterSettings::<Self>::ctor(this as *mut NumberRangeFormatterSettings<Self>);
        (*this).fAtomicFormatter = __Cr_atomic_d8969::<*mut NumberRangeFormatterImpl>::__Cr_new_4d469();
    }
}

/// *
/// The result of a number range formatting operation. This class allows the result to be exported in several data types,
/// including a UnicodeString and a FieldPositionIterator.
///
/// Instances of this class are immutable and thread-safe.
///
/// @stable ICU 63
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedNumberRange {
    pub base: FormattedValue,
    /// Can't use LocalPointer because UFormattedNumberRangeData is forward-declared
    pub fData: *const UFormattedNumberRangeData,
    /// Error code for the terminal methods
    pub fErrorCode: UErrorCode,
}

impl rt::Destroy for FormattedNumberRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedNumberRange) { number_dtor_86a19(this) }
}

impl FormattedNumberRange {
    /// *
    /// Default constructor; makes an empty FormattedNumberRange.
    /// @stable ICU 70
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: FormattedValue::new(),
            fData: std::ptr::null::<UFormattedNumberRangeData>(),
            fErrorCode: U_INVALID_STATE_ERROR,
        };
        this.base.vptr = (FormattedNumberRange_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this
    }
}
