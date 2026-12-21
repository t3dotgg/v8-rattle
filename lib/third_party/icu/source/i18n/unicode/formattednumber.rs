// © 2022 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/formattednumber.h

use crate::imports::{dispose_19, formatted_number_vtable};
use crate::include::v8_maybe::New;
use crate::lib::third_party::icu::source::common::unicode::appendable::Appendable;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_INVALID_STATE_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{ConstrainedFieldPosition, FormattedValue};
use crate::opaque::UFormattedNumberData;
use rt::{Place as _, Ptr, Text as _};

/// The result of a number formatting operation. This class allows the result to be exported in several data types,
/// including a UnicodeString and a FieldPositionIterator.
///
/// Instances of this class are immutable and thread-safe.
///
/// @stable ICU 60
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedNumber {
    pub base: FormattedValue,
    /// Can't use LocalPointer because UFormattedNumberData is forward-declared
    pub f_data: Ptr<UFormattedNumberData>,
    /// Error code for the terminal methods
    pub f_error_code: UErrorCode,
}

rt::derives!(FormattedNumber, base: FormattedValue);

impl FormattedNumber {
    /// Default constructor; makes an empty FormattedNumber.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FormattedValue::new(), f_data: Ptr::null(), f_error_code: U_INVALID_STATE_ERROR };
        this.vptr = formatted_number_vtable.p().cast::<usize>().add(2).cast();
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedNumberVtable {
    pub destroy: unsafe extern "C" fn(*mut FormattedNumber),
    pub delete: unsafe extern "C" fn(*mut FormattedNumber),
    pub to_string: unsafe extern "C" fn(*mut UnicodeString, *const FormattedNumber, *mut UErrorCode),
    pub to_temp_string: unsafe extern "C" fn(*mut UnicodeString, *const FormattedNumber, *mut UErrorCode),
    pub append_to: unsafe extern "C" fn(*const FormattedNumber, *mut Appendable, *mut UErrorCode) -> *mut Appendable,
    pub next_position:
        unsafe extern "C" fn(*const FormattedNumber, *mut ConstrainedFieldPosition, *mut UErrorCode) -> i8,
}

impl rt::Destroy for FormattedNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedNumber) { dispose_19(this) }
}

rt::forward!(FormattedNumber as New: new() -> Self = Self::new);
