// © 2022 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/formattednumber.h

use crate::experimental::redline::fast::scope::New;
use crate::imports::{destroy_20, formatted_number_vtable};
use crate::lib::third_party::icu::source::common::unicode::appendable::Appendable;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_INVALID_STATE_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{ConstrainedFieldPosition, FormattedValue};
use crate::opaque::UFormattedNumberData;

/// *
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
    pub f_data: *mut UFormattedNumberData,
    /// Error code for the terminal methods
    pub f_error_code: UErrorCode,
}

impl FormattedNumber {
    /// *
    /// Default constructor; makes an empty FormattedNumber.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: FormattedValue::new(),
            f_data: std::ptr::null_mut::<UFormattedNumberData>(),
            f_error_code: U_INVALID_STATE_ERROR,
        };
        this.base.vptr = (formatted_number_vtable.p() as *const usize).add(2) as *const rt::Table;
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
    unsafe fn destroy(this: *mut FormattedNumber) { destroy_20(this) }
}

impl New for FormattedNumber {
    #[inline(always)]
    unsafe fn new() -> Self { FormattedNumber::new() }
}
