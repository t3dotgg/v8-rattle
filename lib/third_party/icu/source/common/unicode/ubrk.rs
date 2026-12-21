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

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UWordBreak = u32;
/// Tag value for "words" that do not fit into any of other categories.
/// Includes spaces and most punctuation.
pub const UBRK_WORD_NONE: UWordBreak = 0;
/// Upper bound for tags for uncategorized words.
pub const UBRK_WORD_NONE_LIMIT: UWordBreak = 100;
/// Tag value for words that appear to be numbers, lower limit.
pub const UBRK_WORD_NUMBER: UWordBreak = 100;
/// Tag value for words that appear to be numbers, upper limit.
pub const UBRK_WORD_NUMBER_LIMIT: UWordBreak = 200;
/// Tag value for words that contain letters, excluding
/// hiragana, katakana or ideographic characters, lower limit.
pub const UBRK_WORD_LETTER: UWordBreak = 200;
/// Tag value for words containing letters, upper limit
pub const UBRK_WORD_LETTER_LIMIT: UWordBreak = 300;
/// Tag value for words containing kana characters, lower limit
pub const UBRK_WORD_KANA: UWordBreak = 300;
/// Tag value for words containing kana characters, upper limit
pub const UBRK_WORD_KANA_LIMIT: UWordBreak = 400;
/// Tag value for words containing ideographic characters, lower limit
pub const UBRK_WORD_IDEO: UWordBreak = 400;
/// Tag value for words containing ideographic characters, upper limit
pub const UBRK_WORD_IDEO_LIMIT: UWordBreak = 500;
