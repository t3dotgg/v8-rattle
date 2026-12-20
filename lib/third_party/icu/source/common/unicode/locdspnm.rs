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

/// *
/// Returns display names of Locales and components of Locales. For
/// more information on language, script, region, variant, key, and
/// values, see Locale.
/// @stable ICU 4.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNames {
    pub base: UObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNames_vtable {
    pub destroy: unsafe extern "C" fn(*mut LocaleDisplayNames),
    pub delete: unsafe extern "C" fn(*mut LocaleDisplayNames),
    pub getDynamicClassID: unsafe extern "C" fn(*const LocaleDisplayNames) -> *mut rt::c_void,
    pub getLocale: unsafe extern "C" fn(*const LocaleDisplayNames) -> *const Locale,
    pub getDialectHandling: unsafe extern "C" fn(*const LocaleDisplayNames) -> UDialectHandling,
    pub getContext: unsafe extern "C" fn(*const LocaleDisplayNames, UDisplayContextType) -> UDisplayContext,
    pub localeDisplayName:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const Locale, *mut UnicodeString) -> *mut UnicodeString,
    pub localeDisplayName_2:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub languageDisplayName:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub scriptDisplayName:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub scriptDisplayName_2:
        unsafe extern "C" fn(*const LocaleDisplayNames, UScriptCode, *mut UnicodeString) -> *mut UnicodeString,
    pub regionDisplayName:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub variantDisplayName:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub keyDisplayName:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *mut UnicodeString) -> *mut UnicodeString,
    pub keyValueDisplayName:
        unsafe extern "C" fn(*const LocaleDisplayNames, *const i8, *const i8, *mut UnicodeString) -> *mut UnicodeString,
}
