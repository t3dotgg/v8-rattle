// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (C) 1997-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *********************************************************************
//
// File ULOC.H
//
// Modification History:
//
//   Date        Name        Description
//   04/01/97    aliu        Creation.
//   08/22/98    stephen     JDK 1.2 sync.
//   12/08/98    rtg         New C API for Locale
//   03/30/99    damiba      overhaul
//   03/31/99    helena      Javadoc for uloc functions.
//   04/15/99    Madhu       Updated Javadoc
// *******************************************************************************
//
// From third_party/icu/source/common/unicode/uloc.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type ULocDataLocaleType = u32;
/// This is locale the data actually comes from
/// @stable ICU 2.1
pub const ULOC_ACTUAL_LOCALE: ULocDataLocaleType = 0;
/// This is the most specific locale supported by ICU
/// @stable ICU 2.1
pub const ULOC_VALID_LOCALE: ULocDataLocaleType = 1;
/// This is the requested locale
/// @deprecated ICU 2.8
pub const ULOC_REQUESTED_LOCALE: ULocDataLocaleType = 2;
/// One more than the highest normal ULocDataLocaleType value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const ULOC_DATA_LOCALE_TYPE_LIMIT: ULocDataLocaleType = 3;

pub type ULocAvailableType = u32;
/// Locales that return data when passed to ICU APIs,
/// but not including legacy or alias locales.
///
/// @stable ICU 65
pub const ULOC_AVAILABLE_DEFAULT: ULocAvailableType = 0;
/// Legacy or alias locales that return data when passed to ICU APIs.
/// Examples of supported legacy or alias locales:
///
/// - iw (alias to he)
/// - mo (alias to ro)
/// - zh_CN (alias to zh_Hans_CN)
/// - sr_BA (alias to sr_Cyrl_BA)
/// - ars (alias to ar_SA)
///
/// The locales in this set are disjoint from the ones in
/// ULOC_AVAILABLE_DEFAULT. To get both sets at the same time, use
/// ULOC_AVAILABLE_WITH_LEGACY_ALIASES.
///
/// @stable ICU 65
pub const ULOC_AVAILABLE_ONLY_LEGACY_ALIASES: ULocAvailableType = 1;
/// The union of the locales in ULOC_AVAILABLE_DEFAULT and
/// ULOC_AVAILABLE_ONLY_LEGACY_ALIAS.
///
/// @stable ICU 65
pub const ULOC_AVAILABLE_WITH_LEGACY_ALIASES: ULocAvailableType = 2;
/// @internal
pub const ULOC_AVAILABLE_COUNT: ULocAvailableType = 3;
