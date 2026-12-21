// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2009-2015, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  unorm2.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2009dec15
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/unorm2.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UNormalization2Mode = u32;
/// Decomposition followed by composition.
/// Same as standard NFC when using an "nfc" instance.
/// Same as standard NFKC when using an "nfkc" instance.
/// For details about standard Unicode normalization forms
/// see http://www.unicode.org/unicode/reports/tr15/
/// @stable ICU 4.4
pub const UNORM2_COMPOSE: UNormalization2Mode = 0;
/// Map, and reorder canonically.
/// Same as standard NFD when using an "nfc" instance.
/// Same as standard NFKD when using an "nfkc" instance.
/// For details about standard Unicode normalization forms
/// see http://www.unicode.org/unicode/reports/tr15/
/// @stable ICU 4.4
pub const UNORM2_DECOMPOSE: UNormalization2Mode = 1;
/// "Fast C or D" form.
/// If a string is in this form, then further decomposition <i>without reordering</i>
/// would yield the same form as DECOMPOSE.
/// Text in "Fast C or D" form can be processed efficiently with data tables
/// that are "canonically closed", that is, that provide equivalent data for
/// equivalent text, without having to be fully normalized.
/// Not a standard Unicode normalization form.
/// Not a unique form: Different FCD strings can be canonically equivalent.
/// For details see http://www.unicode.org/notes/tn5/#FCD
/// @stable ICU 4.4
pub const UNORM2_FCD: UNormalization2Mode = 2;
/// Compose only contiguously.
/// Also known as "FCC" or "Fast C Contiguous".
/// The result will often but not always be in NFC.
/// The result will conform to FCD which is useful for processing.
/// Not a standard Unicode normalization form.
/// For details see http://www.unicode.org/notes/tn5/#FCC
/// @stable ICU 4.4
pub const UNORM2_COMPOSE_CONTIGUOUS: UNormalization2Mode = 3;

pub type UNormalizationCheckResult = u32;
/// The input string is not in the normalization form.
/// @stable ICU 2.0
pub const UNORM_NO: UNormalizationCheckResult = 0;
/// The input string is in the normalization form.
/// @stable ICU 2.0
pub const UNORM_YES: UNormalizationCheckResult = 1;
/// The input string may or may not be in the normalization form.
/// This value is only returned for composition forms like NFC and FCC,
/// when a backward-combining character is found for which the surrounding text
/// would have to be analyzed further.
/// @stable ICU 2.0
pub const UNORM_MAYBE: UNormalizationCheckResult = 2;
