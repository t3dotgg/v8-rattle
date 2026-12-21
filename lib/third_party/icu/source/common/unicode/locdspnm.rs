// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
// Copyright (C) 2010-2016, International Business Machines Corporation and
// others. All Rights Reserved.
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/locdspnm.h

use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{UDisplayContext, UDisplayContextType};
use crate::lib::third_party::icu::source::common::unicode::uldnames::UDialectHandling;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::uscript::UScriptCode;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Returns display names of Locales and components of Locales. For
/// more information on language, script, region, variant, key, and
/// values, see Locale.
/// @stable ICU 4.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNames {
    pub base: UObject,
}

rt::derives!(LocaleDisplayNames, base: UObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNamesVtable {
    pub destroy: unsafe extern "C" fn(*mut LocaleDisplayNames),
    pub delete: unsafe extern "C" fn(*mut LocaleDisplayNames),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const LocaleDisplayNames) -> *mut rt::c_void,
    pub get_locale: unsafe extern "C" fn(*const LocaleDisplayNames) -> *const Locale,
    pub get_dialect_handling: unsafe extern "C" fn(*const LocaleDisplayNames) -> UDialectHandling,
    pub get_context: unsafe extern "C" fn(*const LocaleDisplayNames, UDisplayContextType) -> UDisplayContext,
    pub locale_display_name:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const Locale, *mut UnicodeString) -> *mut UnicodeString,
    pub locale_display_name_2:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub language_display_name:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub script_display_name:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub script_display_name_2:
        unsafe extern "C" fn(*const LocaleDisplayNames, UScriptCode, *mut UnicodeString) -> *mut UnicodeString,
    pub region_display_name:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub variant_display_name:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub key_display_name:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub key_value_display_name:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *const i8, *mut UnicodeString) -> *mut UnicodeString,
}
