// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/numberrangeformatter.h
// What libv8.so has in another form than lib/third_party/icu/source/i18n/unicode/numberrangeformatter.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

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
    pub f_atomic_formatter:
        AtomicPtr<*mut NumberRangeFormatterImpl, __cxx_atomic_base_impl<*mut NumberRangeFormatterImpl>>,
}

impl LocalizedNumberRangeFormatter {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NumberRangeFormatterSettings::<Self>::construct(this as *mut NumberRangeFormatterSettings<Self>);
        (*this).f_atomic_formatter =
            AtomicPtr::<*mut NumberRangeFormatterImpl, __cxx_atomic_base_impl<*mut NumberRangeFormatterImpl>>::new();
    }
}
