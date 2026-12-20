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

pub type ULocDataLocaleType = u32;
pub const ULOC_ACTUAL_LOCALE: ULocDataLocaleType = 0;
pub const ULOC_VALID_LOCALE: ULocDataLocaleType = 1;
pub const ULOC_REQUESTED_LOCALE: ULocDataLocaleType = 2;
pub const ULOC_DATA_LOCALE_TYPE_LIMIT: ULocDataLocaleType = 3;

pub type ULocAvailableType = u32;
pub const ULOC_AVAILABLE_DEFAULT: ULocAvailableType = 0;
pub const ULOC_AVAILABLE_ONLY_LEGACY_ALIASES: ULocAvailableType = 1;
pub const ULOC_AVAILABLE_WITH_LEGACY_ALIASES: ULocAvailableType = 2;
pub const ULOC_AVAILABLE_COUNT: ULocAvailableType = 3;
