// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/common/unicode/localebuilder.h

use crate::imports::dispose_5;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::opaque::FixedString;
use rt::{Place as _, Ptr, Text as _};

/// <code>LocaleBuilder</code> is used to build instances of <code>Locale</code>
/// from values configured by the setters.  Unlike the <code>Locale</code>
/// constructors, the <code>LocaleBuilder</code> checks if a value configured by a
/// setter satisfies the syntax requirements defined by the <code>Locale</code>
/// class.  A <code>Locale</code> object created by a <code>LocaleBuilder</code> is
/// well-formed and can be transformed to a well-formed IETF BCP 47 language tag
/// without losing information.
///
/// <p>The following example shows how to create a <code>Locale</code> object
/// with the <code>LocaleBuilder</code>.
/// <blockquote>
/// <pre>
///    UErrorCode status = U_ZERO_ERROR;
///    Locale aLocale = LocaleBuilder()
///                         .setLanguage("sr")
///                         .setScript("Latn")
///                         .setRegion("RS")
///                         .build(status);
///    if (U_SUCCESS(status)) {
///      // ...
///    }
/// </pre>
/// </blockquote>
///
/// <p>LocaleBuilders can be reused; <code>clear()</code> resets all
/// fields to their default values.
///
/// <p>LocaleBuilder tracks errors in an internal UErrorCode. For all setters,
/// except setLanguageTag and setLocale, LocaleBuilder will return immediately
/// if the internal UErrorCode is in error state.
/// To reset internal state and error code, call clear method.
/// The setLanguageTag and setLocale method will first clear the internal
/// UErrorCode, then track the error of the validation of the input parameter
/// into the internal UErrorCode.
///
/// @stable ICU 64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleBuilder {
    pub base: UObject,
    pub status: UErrorCode,
    pub language: [i8; 9],
    pub script: [i8; 5],
    pub region: [i8; 4],
    /// Pointer not object so we need not #include internal fixedstring.h.
    pub variant: Ptr<FixedString>,
    /// Pointer not object. Storage for all other fields.
    pub extensions: Ptr<Locale>,
}

rt::derives!(LocaleBuilder, base: UObject);

impl rt::Destroy for LocaleBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocaleBuilder) { dispose_5(this) }
}
