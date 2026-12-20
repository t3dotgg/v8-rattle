// © 2022 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/formattednumber.h

use crate::imports::{FormattedNumber_VTABLE, number_dtor_26296};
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
    pub fData: *mut UFormattedNumberData,
    /// Error code for the terminal methods
    pub fErrorCode: UErrorCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedNumber_vtable {
    pub destroy: unsafe extern "C" fn(*mut FormattedNumber),
    pub delete: unsafe extern "C" fn(*mut FormattedNumber),
    pub toString: unsafe extern "C" fn(*mut UnicodeString, *const FormattedNumber, *mut UErrorCode),
    pub toTempString: unsafe extern "C" fn(*mut UnicodeString, *const FormattedNumber, *mut UErrorCode),
    pub appendTo: unsafe extern "C" fn(*const FormattedNumber, *mut Appendable, *mut UErrorCode) -> *mut Appendable,
    pub nextPosition:
        unsafe extern "C" fn(*const FormattedNumber, *mut ConstrainedFieldPosition, *mut UErrorCode) -> i8,
}

impl rt::Destroy for FormattedNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedNumber) { number_dtor_26296(this) }
}

impl FormattedNumber {
    /// *
    /// Default constructor; makes an empty FormattedNumber.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: FormattedValue::new(),
            fData: std::ptr::null_mut::<UFormattedNumberData>(),
            fErrorCode: U_INVALID_STATE_ERROR,
        };
        this.base.vptr = (FormattedNumber_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this
    }
}
