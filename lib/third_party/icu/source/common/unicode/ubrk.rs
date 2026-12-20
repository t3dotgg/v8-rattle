// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
// Copyright (C) 1996-2015, International Business Machines Corporation and others.
// All Rights Reserved.
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/ubrk.h

pub type UWordBreak = u32;
pub const UBRK_WORD_NONE: UWordBreak = 0;
pub const UBRK_WORD_NONE_LIMIT: UWordBreak = 100;
pub const UBRK_WORD_NUMBER: UWordBreak = 100;
pub const UBRK_WORD_NUMBER_LIMIT: UWordBreak = 200;
pub const UBRK_WORD_LETTER: UWordBreak = 200;
pub const UBRK_WORD_LETTER_LIMIT: UWordBreak = 300;
pub const UBRK_WORD_KANA: UWordBreak = 300;
pub const UBRK_WORD_KANA_LIMIT: UWordBreak = 400;
pub const UBRK_WORD_IDEO: UWordBreak = 400;
pub const UBRK_WORD_IDEO_LIMIT: UWordBreak = 500;
