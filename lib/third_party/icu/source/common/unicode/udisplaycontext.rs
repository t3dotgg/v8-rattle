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
// Display context types, for getting values of a particular setting.
// Note, the specific numeric values are internal and may change.
// @stable ICU 51
pub type UDisplayContextType = u32;
pub const UDISPCTX_TYPE_DIALECT_HANDLING: UDisplayContextType = 0;
pub const UDISPCTX_TYPE_CAPITALIZATION: UDisplayContextType = 1;
pub const UDISPCTX_TYPE_DISPLAY_LENGTH: UDisplayContextType = 2;
pub const UDISPCTX_TYPE_SUBSTITUTE_HANDLING: UDisplayContextType = 3;

// *
// Display context settings.
// Note, the specific numeric values are internal and may change.
// @stable ICU 51
pub type UDisplayContext = u32;
pub const UDISPCTX_STANDARD_NAMES: UDisplayContext = (((UDISPCTX_TYPE_DIALECT_HANDLING as i32) << 8) + 0) as u32;
pub const UDISPCTX_DIALECT_NAMES: UDisplayContext = (((UDISPCTX_TYPE_DIALECT_HANDLING as i32) << 8) + 1) as u32;
pub const UDISPCTX_CAPITALIZATION_NONE: UDisplayContext = (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 0) as u32;
pub const UDISPCTX_CAPITALIZATION_FOR_MIDDLE_OF_SENTENCE: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 1) as u32;
pub const UDISPCTX_CAPITALIZATION_FOR_BEGINNING_OF_SENTENCE: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 2) as u32;
pub const UDISPCTX_CAPITALIZATION_FOR_UI_LIST_OR_MENU: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 3) as u32;
pub const UDISPCTX_CAPITALIZATION_FOR_STANDALONE: UDisplayContext =
    (((UDISPCTX_TYPE_CAPITALIZATION as i32) << 8) + 4) as u32;
pub const UDISPCTX_LENGTH_FULL: UDisplayContext = (((UDISPCTX_TYPE_DISPLAY_LENGTH as i32) << 8) + 0) as u32;
pub const UDISPCTX_LENGTH_SHORT: UDisplayContext = (((UDISPCTX_TYPE_DISPLAY_LENGTH as i32) << 8) + 1) as u32;
pub const UDISPCTX_SUBSTITUTE: UDisplayContext = (((UDISPCTX_TYPE_SUBSTITUTE_HANDLING as i32) << 8) + 0) as u32;
pub const UDISPCTX_NO_SUBSTITUTE: UDisplayContext = (((UDISPCTX_TYPE_SUBSTITUTE_HANDLING as i32) << 8) + 1) as u32;
