// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ****************************************************************************************
// Copyright (C) 2015-2016, International Business Machines
// Corporation and others. All Rights Reserved.
// ****************************************************************************************
//
// From third_party/icu/source/i18n/unicode/ulistformatter.h

pub type UListFormatterField = u32;
pub const ULISTFMT_LITERAL_FIELD: UListFormatterField = 0;
pub const ULISTFMT_ELEMENT_FIELD: UListFormatterField = 1;

pub type UListFormatterType = u32;
pub const ULISTFMT_TYPE_AND: UListFormatterType = 0;
pub const ULISTFMT_TYPE_OR: UListFormatterType = 1;
pub const ULISTFMT_TYPE_UNITS: UListFormatterType = 2;

pub type UListFormatterWidth = u32;
pub const ULISTFMT_WIDTH_WIDE: UListFormatterWidth = 0;
pub const ULISTFMT_WIDTH_SHORT: UListFormatterWidth = 1;
pub const ULISTFMT_WIDTH_NARROW: UListFormatterWidth = 2;
