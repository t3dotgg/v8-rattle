// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//   Copyright (C) 2010-2016, International Business Machines Corporation and
//   others.  All Rights Reserved.
// ******************************************************************************
//
// From third_party/icu/source/common/unicode/uldnames.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UDialectHandling = u32;
/// Use standard names when generating a locale name,
/// e.g. en_GB displays as 'English (United Kingdom)'.
/// @stable ICU 4.4
pub const ULDN_STANDARD_NAMES: UDialectHandling = 0;
/// Use dialect names, when generating a locale name,
/// e.g. en_GB displays as 'British English'.
/// @stable ICU 4.4
pub const ULDN_DIALECT_NAMES: UDialectHandling = 1;
