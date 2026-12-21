// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/numberrangeformatter.h

use std::marker::PhantomData;
use crate::imports::{construct_3, dispose_28, dispose_29, dispose_9, formatted_number_range_vtable};
use crate::include::v8_maybe::New;
use crate::lib::atomic::AtomicPtr;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_INVALID_STATE_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::UnlocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::unumberrangeformatter::{
    UNUM_IDENTITY_FALLBACK_APPROXIMATELY, UNUM_RANGE_COLLAPSE_AUTO, UNumberRangeCollapse, UNumberRangeIdentityFallback,
};
use crate::opaque::{NumberRangeFormatterImpl, UFormattedNumberRangeData};
use rt::{Place as _, Ptr, Text as _};

// Other helper classes would go here, but there are none.

/// Do not enclose entire MacroProps with #ifndef U_HIDE_INTERNAL_API, needed for a protected field
/// @internal
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeMacroProps {
    pub _empty: [u8; 8],
    /// @internal
    /// = NumberFormatter::with();
    pub formatter1: UnlocalizedNumberFormatter,
    /// @internal
    /// = NumberFormatter::with();
    pub formatter2: UnlocalizedNumberFormatter,
    /// @internal
    pub single_formatter: bool,
    /// @internal
    pub collapse: UNumberRangeCollapse,
    /// @internal
    pub identity_fallback: UNumberRangeIdentityFallback,
    /// @internal
    pub locale: Locale,
}

impl RangeMacroProps {
    #[inline]
    pub unsafe fn construct(&self) {
        self.formatter1.construct();
        self.formatter2.construct();
        self.m().single_formatter = true;
        self.m().collapse = UNUM_RANGE_COLLAPSE_AUTO;
        self.m().identity_fallback = UNUM_IDENTITY_FALLBACK_APPROXIMATELY;
        construct_3(self.locale.p().raw());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        dispose_9(self.locale.p().raw());
        self.formatter2.destroy();
        self.formatter1.destroy();
    }
}

/// An abstract base class for specifying settings related to number formatting. This class is implemented by
/// {@link UnlocalizedNumberRangeFormatter} and {@link LocalizedNumberRangeFormatter}. This class is not intended for
/// public subclassing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberRangeFormatterSettings<Derived> {
    // NOTE: Uses default copy and move constructors.
    pub f_macros: RangeMacroProps,
    pub _of: PhantomData<Derived>,
}

impl NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter> {
    #[inline]
    pub unsafe fn destroy(&self) { self.f_macros.destroy(); }
}

impl<Derived: Copy> NumberRangeFormatterSettings<Derived> {
    /// Don't construct me directly!  Use (Un)LocalizedNumberFormatter.
    #[inline]
    pub unsafe fn construct(&self) { self.f_macros.construct(); }
}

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

rt::derives!(UnlocalizedNumberRangeFormatter, base: NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter>);

impl UnlocalizedNumberRangeFormatter {
    #[inline]
    pub unsafe fn destroy(&self) { NumberRangeFormatterSettings::<Self>::destroy(self); }

    /// Default constructor: puts the formatter into a valid but undefined state.
    ///
    /// @stable ICU 63
    #[inline]
    pub unsafe fn construct(&self) { NumberRangeFormatterSettings::<Self>::construct(self); }
}

impl rt::Destroy for UnlocalizedNumberRangeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnlocalizedNumberRangeFormatter) { UnlocalizedNumberRangeFormatter::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub f_atomic_formatter: AtomicPtr<Ptr<NumberRangeFormatterImpl>>,
}

rt::derives!(LocalizedNumberRangeFormatter, base: NumberRangeFormatterSettings<LocalizedNumberRangeFormatter>);

#[cfg(not(feature = "libv8.so"))]
impl LocalizedNumberRangeFormatter {
    #[inline]
    pub unsafe fn construct(&self) {
        NumberRangeFormatterSettings::<Self>::construct(self);
        self.m().f_atomic_formatter = AtomicPtr::<Ptr<NumberRangeFormatterImpl>>::new();
    }
}

impl rt::Destroy for LocalizedNumberRangeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalizedNumberRangeFormatter) { dispose_28(this) }
}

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
    pub f_data: Ptr<UFormattedNumberRangeData>,
    /// Error code for the terminal methods
    pub f_error_code: UErrorCode,
}

rt::derives!(FormattedNumberRange, base: FormattedValue);

impl FormattedNumberRange {
    /// Default constructor; makes an empty FormattedNumberRange.
    /// @stable ICU 70
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FormattedValue::new(), f_data: Ptr::null(), f_error_code: U_INVALID_STATE_ERROR };
        this.vptr = formatted_number_range_vtable.p().cast::<usize>().add(2).cast();
        this
    }
}

impl rt::Destroy for FormattedNumberRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedNumberRange) { dispose_29(this) }
}

rt::forward!(FormattedNumberRange as New: new() -> Self = Self::new);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/lib/third_party/icu/source/i18n/unicode/numberrangeformatter.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
