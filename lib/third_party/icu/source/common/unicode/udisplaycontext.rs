// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ****************************************************************************************
// Copyright (C) 2014-2016, International Business Machines
// Corporation and others. All Rights Reserved.
// ****************************************************************************************
//
// From third_party/icu/source/common/unicode/udisplaycontext.h

// *
// \file
// \brief C API: Display context types (enum values)

/// *
/// Display context types, for getting values of a particular setting.
/// Note, the specific numeric values are internal and may change.
/// @stable ICU 51
pub type UDisplayContextType = u32;
/// *
/// Type to retrieve the dialect handling setting, e.g.
/// UDISPCTX_STANDARD_NAMES or UDISPCTX_DIALECT_NAMES.
/// @stable ICU 51
pub const UDISPCTX_TYPE_DIALECT_HANDLING: UDisplayContextType = 0;
/// *
/// Type to retrieve the capitalization context setting, e.g.
/// UDISPCTX_CAPITALIZATION_NONE, UDISPCTX_CAPITALIZATION_FOR_MIDDLE_OF_SENTENCE,
/// UDISPCTX_CAPITALIZATION_FOR_BEGINNING_OF_SENTENCE, etc.
/// @stable ICU 51
pub const UDISPCTX_TYPE_CAPITALIZATION: UDisplayContextType = 1;
/// *
/// Type to retrieve the display length setting, e.g.
/// UDISPCTX_LENGTH_FULL, UDISPCTX_LENGTH_SHORT.
/// @stable ICU 54
pub const UDISPCTX_TYPE_DISPLAY_LENGTH: UDisplayContextType = 2;
/// *
/// Type to retrieve the substitute handling setting, e.g.
/// UDISPCTX_SUBSTITUTE, UDISPCTX_NO_SUBSTITUTE.
/// @stable ICU 58
pub const UDISPCTX_TYPE_SUBSTITUTE_HANDLING: UDisplayContextType = 3;

/// *
/// Display context settings.
/// Note, the specific numeric values are internal and may change.
/// @stable ICU 51
pub type UDisplayContext = u32;
/// *
/// ================================
/// DIALECT_HANDLING can be set to one of UDISPCTX_STANDARD_NAMES or
/// UDISPCTX_DIALECT_NAMES. Use UDisplayContextType UDISPCTX_TYPE_DIALECT_HANDLING
/// to get the value.
/// /
/// *
/// A possible setting for DIALECT_HANDLING:
/// use standard names when generating a locale name,
/// e.g. en_GB displays as 'English (United Kingdom)'.
/// @stable ICU 51
pub const UDISPCTX_STANDARD_NAMES: UDisplayContext = (((UDISPCTX_TYPE_DIALECT_HANDLING as i32) << 8) + 0) as u32;
/// *
/// A possible setting for DIALECT_HANDLING:
/// use dialect names, when generating a locale name,
/// e.g. en_GB displays as 'British English'.
/// @stable ICU 51
pub const UDISPCTX_DIALECT_NAMES: UDisplayContext = (((UDISPCTX_TYPE_DIALECT_HANDLING as i32) << 8) + 1) as u32;
/// *
/// ================================
/// CAPITALIZATION can be set to one of UDISPCTX_CAPITALIZATION_NONE,
/// UDISPCTX_CAPITALIZATION_FOR_MIDDLE_OF_SENTENCE,
/// UDISPCTX_CAPITALIZATION_FOR_BEGINNING_OF_SENTENCE,
/// UDISPCTX_CAPITALIZATION_FOR_UI_LIST_OR_MENU, or
/// UDISPCTX_CAPITALIZATION_FOR_STANDALONE.
/// Use UDisplayContextType UDISPCTX_TYPE_CAPITALIZATION to get the value.
/// /
/// *
/// The capitalization context to be used is unknown (this is the default value).
/// @stable ICU 51
pub const UDISPCTX_CAPITALIZATION_NONE: UDisplayContext = (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 0) as u32;
/// *
/// The capitalization context if a date, date symbol or display name is to be
/// formatted with capitalization appropriate for the middle of a sentence.
/// @stable ICU 51
pub const UDISPCTX_CAPITALIZATION_FOR_MIDDLE_OF_SENTENCE: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 1) as u32;
/// *
/// The capitalization context if a date, date symbol or display name is to be
/// formatted with capitalization appropriate for the beginning of a sentence.
/// @stable ICU 51
pub const UDISPCTX_CAPITALIZATION_FOR_BEGINNING_OF_SENTENCE: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 2) as u32;
/// *
/// The capitalization context if a date, date symbol or display name is to be
/// formatted with capitalization appropriate for a user-interface list or menu item.
/// @stable ICU 51
pub const UDISPCTX_CAPITALIZATION_FOR_UI_LIST_OR_MENU: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 3) as u32;
/// *
/// The capitalization context if a date, date symbol or display name is to be
/// formatted with capitalization appropriate for stand-alone usage such as an
/// isolated name on a calendar page.
/// @stable ICU 51
pub const UDISPCTX_CAPITALIZATION_FOR_STANDALONE: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 4) as u32;
/// *
/// ================================
/// DISPLAY_LENGTH can be set to one of UDISPCTX_LENGTH_FULL or
/// UDISPCTX_LENGTH_SHORT. Use UDisplayContextType UDISPCTX_TYPE_DISPLAY_LENGTH
/// to get the value.
/// /
/// *
/// A possible setting for DISPLAY_LENGTH:
/// use full names when generating a locale name,
/// e.g. "United States" for US.
/// @stable ICU 54
pub const UDISPCTX_LENGTH_FULL: UDisplayContext = (((UDISPCTX_TYPE_DISPLAY_LENGTH as i32) << 8) + 0) as u32;
/// *
/// A possible setting for DISPLAY_LENGTH:
/// use short names when generating a locale name,
/// e.g. "U.S." for US.
/// @stable ICU 54
pub const UDISPCTX_LENGTH_SHORT: UDisplayContext = (((UDISPCTX_TYPE_DISPLAY_LENGTH as i32) << 8) + 1) as u32;
/// *
/// ================================
/// SUBSTITUTE_HANDLING can be set to one of UDISPCTX_SUBSTITUTE or
/// UDISPCTX_NO_SUBSTITUTE. Use UDisplayContextType UDISPCTX_TYPE_SUBSTITUTE_HANDLING
/// to get the value.
/// /
/// *
/// A possible setting for SUBSTITUTE_HANDLING:
/// Returns a fallback value (e.g., the input code) when no data is available.
/// This is the default value.
/// @stable ICU 58
pub const UDISPCTX_SUBSTITUTE: UDisplayContext = (((UDISPCTX_TYPE_SUBSTITUTE_HANDLING as i32) << 8) + 0) as u32;
/// *
/// A possible setting for SUBSTITUTE_HANDLING:
/// Returns a null value with error code set to U_ILLEGAL_ARGUMENT_ERROR when no
/// data is available.
/// @stable ICU 58
pub const UDISPCTX_NO_SUBSTITUTE: UDisplayContext = (((UDISPCTX_TYPE_SUBSTITUTE_HANDLING as i32) << 8) + 1) as u32;
