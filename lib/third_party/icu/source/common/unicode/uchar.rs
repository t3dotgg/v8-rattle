// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (C) 1997-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *********************************************************************
//
// File UCHAR.H
//
// Modification History:
//
//   Date        Name        Description
//   04/02/97    aliu        Creation.
//   03/29/99    helena      Updated for C APIs.
//   4/15/99     Madhu       Updated for C Implementation and Javadoc
//   5/20/99     Madhu       Added the function u_getVersion()
//   8/19/1999   srl         Upgraded scripts to Unicode 3.0
//   8/27/1999   schererm    UCharDirection constants: U_...
//   11/11/1999  weiv        added u_isalnum(), cleaned comments
//   01/11/2000  helena      Renamed u_getVersion to u_getUnicodeVersion().
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/uchar.h

pub type UProperty = i32;
pub const UCHAR_ALPHABETIC: UProperty = 0;
pub const UCHAR_BINARY_START: UProperty = UCHAR_ALPHABETIC;
pub const UCHAR_ASCII_HEX_DIGIT: UProperty = 1;
pub const UCHAR_BIDI_CONTROL: UProperty = 2;
pub const UCHAR_BIDI_MIRRORED: UProperty = 3;
pub const UCHAR_DASH: UProperty = 4;
pub const UCHAR_DEFAULT_IGNORABLE_CODE_POINT: UProperty = 5;
pub const UCHAR_DEPRECATED: UProperty = 6;
pub const UCHAR_DIACRITIC: UProperty = 7;
pub const UCHAR_EXTENDER: UProperty = 8;
pub const UCHAR_FULL_COMPOSITION_EXCLUSION: UProperty = 9;
pub const UCHAR_GRAPHEME_BASE: UProperty = 10;
pub const UCHAR_GRAPHEME_EXTEND: UProperty = 11;
pub const UCHAR_GRAPHEME_LINK: UProperty = 12;
pub const UCHAR_HEX_DIGIT: UProperty = 13;
pub const UCHAR_HYPHEN: UProperty = 14;
pub const UCHAR_ID_CONTINUE: UProperty = 15;
pub const UCHAR_ID_START: UProperty = 16;
pub const UCHAR_IDEOGRAPHIC: UProperty = 17;
pub const UCHAR_IDS_BINARY_OPERATOR: UProperty = 18;
pub const UCHAR_IDS_TRINARY_OPERATOR: UProperty = 19;
pub const UCHAR_JOIN_CONTROL: UProperty = 20;
pub const UCHAR_LOGICAL_ORDER_EXCEPTION: UProperty = 21;
pub const UCHAR_LOWERCASE: UProperty = 22;
pub const UCHAR_MATH: UProperty = 23;
pub const UCHAR_NONCHARACTER_CODE_POINT: UProperty = 24;
pub const UCHAR_QUOTATION_MARK: UProperty = 25;
pub const UCHAR_RADICAL: UProperty = 26;
pub const UCHAR_SOFT_DOTTED: UProperty = 27;
pub const UCHAR_TERMINAL_PUNCTUATION: UProperty = 28;
pub const UCHAR_UNIFIED_IDEOGRAPH: UProperty = 29;
pub const UCHAR_UPPERCASE: UProperty = 30;
pub const UCHAR_WHITE_SPACE: UProperty = 31;
pub const UCHAR_XID_CONTINUE: UProperty = 32;
pub const UCHAR_XID_START: UProperty = 33;
pub const UCHAR_CASE_SENSITIVE: UProperty = 34;
pub const UCHAR_S_TERM: UProperty = 35;
pub const UCHAR_VARIATION_SELECTOR: UProperty = 36;
pub const UCHAR_NFD_INERT: UProperty = 37;
pub const UCHAR_NFKD_INERT: UProperty = 38;
pub const UCHAR_NFC_INERT: UProperty = 39;
pub const UCHAR_NFKC_INERT: UProperty = 40;
pub const UCHAR_SEGMENT_STARTER: UProperty = 41;
pub const UCHAR_PATTERN_SYNTAX: UProperty = 42;
pub const UCHAR_PATTERN_WHITE_SPACE: UProperty = 43;
pub const UCHAR_POSIX_ALNUM: UProperty = 44;
pub const UCHAR_POSIX_BLANK: UProperty = 45;
pub const UCHAR_POSIX_GRAPH: UProperty = 46;
pub const UCHAR_POSIX_PRINT: UProperty = 47;
pub const UCHAR_POSIX_XDIGIT: UProperty = 48;
pub const UCHAR_CASED: UProperty = 49;
pub const UCHAR_CASE_IGNORABLE: UProperty = 50;
pub const UCHAR_CHANGES_WHEN_LOWERCASED: UProperty = 51;
pub const UCHAR_CHANGES_WHEN_UPPERCASED: UProperty = 52;
pub const UCHAR_CHANGES_WHEN_TITLECASED: UProperty = 53;
pub const UCHAR_CHANGES_WHEN_CASEFOLDED: UProperty = 54;
pub const UCHAR_CHANGES_WHEN_CASEMAPPED: UProperty = 55;
pub const UCHAR_CHANGES_WHEN_NFKC_CASEFOLDED: UProperty = 56;
pub const UCHAR_EMOJI: UProperty = 57;
pub const UCHAR_EMOJI_PRESENTATION: UProperty = 58;
pub const UCHAR_EMOJI_MODIFIER: UProperty = 59;
pub const UCHAR_EMOJI_MODIFIER_BASE: UProperty = 60;
pub const UCHAR_EMOJI_COMPONENT: UProperty = 61;
pub const UCHAR_REGIONAL_INDICATOR: UProperty = 62;
pub const UCHAR_PREPENDED_CONCATENATION_MARK: UProperty = 63;
pub const UCHAR_EXTENDED_PICTOGRAPHIC: UProperty = 64;
pub const UCHAR_BASIC_EMOJI: UProperty = 65;
pub const UCHAR_EMOJI_KEYCAP_SEQUENCE: UProperty = 66;
pub const UCHAR_RGI_EMOJI_MODIFIER_SEQUENCE: UProperty = 67;
pub const UCHAR_RGI_EMOJI_FLAG_SEQUENCE: UProperty = 68;
pub const UCHAR_RGI_EMOJI_TAG_SEQUENCE: UProperty = 69;
pub const UCHAR_RGI_EMOJI_ZWJ_SEQUENCE: UProperty = 70;
pub const UCHAR_RGI_EMOJI: UProperty = 71;
pub const UCHAR_IDS_UNARY_OPERATOR: UProperty = 72;
pub const UCHAR_ID_COMPAT_MATH_START: UProperty = 73;
pub const UCHAR_ID_COMPAT_MATH_CONTINUE: UProperty = 74;
pub const UCHAR_MODIFIER_COMBINING_MARK: UProperty = 75;
pub const UCHAR_BINARY_LIMIT: UProperty = 76;
pub const UCHAR_BIDI_CLASS: UProperty = 0x1000;
pub const UCHAR_INT_START: UProperty = UCHAR_BIDI_CLASS;
pub const UCHAR_BLOCK: UProperty = 0x1001;
pub const UCHAR_CANONICAL_COMBINING_CLASS: UProperty = 0x1002;
pub const UCHAR_DECOMPOSITION_TYPE: UProperty = 0x1003;
pub const UCHAR_EAST_ASIAN_WIDTH: UProperty = 0x1004;
pub const UCHAR_GENERAL_CATEGORY: UProperty = 0x1005;
pub const UCHAR_JOINING_GROUP: UProperty = 0x1006;
pub const UCHAR_JOINING_TYPE: UProperty = 0x1007;
pub const UCHAR_LINE_BREAK: UProperty = 0x1008;
pub const UCHAR_NUMERIC_TYPE: UProperty = 0x1009;
pub const UCHAR_SCRIPT: UProperty = 0x100A;
pub const UCHAR_HANGUL_SYLLABLE_TYPE: UProperty = 0x100B;
pub const UCHAR_NFD_QUICK_CHECK: UProperty = 0x100C;
pub const UCHAR_NFKD_QUICK_CHECK: UProperty = 0x100D;
pub const UCHAR_NFC_QUICK_CHECK: UProperty = 0x100E;
pub const UCHAR_NFKC_QUICK_CHECK: UProperty = 0x100F;
pub const UCHAR_LEAD_CANONICAL_COMBINING_CLASS: UProperty = 0x1010;
pub const UCHAR_TRAIL_CANONICAL_COMBINING_CLASS: UProperty = 0x1011;
pub const UCHAR_GRAPHEME_CLUSTER_BREAK: UProperty = 0x1012;
pub const UCHAR_SENTENCE_BREAK: UProperty = 0x1013;
pub const UCHAR_WORD_BREAK: UProperty = 0x1014;
pub const UCHAR_BIDI_PAIRED_BRACKET_TYPE: UProperty = 0x1015;
pub const UCHAR_INDIC_POSITIONAL_CATEGORY: UProperty = 0x1016;
pub const UCHAR_INDIC_SYLLABIC_CATEGORY: UProperty = 0x1017;
pub const UCHAR_VERTICAL_ORIENTATION: UProperty = 0x1018;
pub const UCHAR_IDENTIFIER_STATUS: UProperty = 0x1019;
pub const UCHAR_INDIC_CONJUNCT_BREAK: UProperty = 0x101A;
pub const UCHAR_INT_LIMIT: UProperty = 0x101B;
pub const UCHAR_GENERAL_CATEGORY_MASK: UProperty = 0x2000;
pub const UCHAR_MASK_START: UProperty = UCHAR_GENERAL_CATEGORY_MASK;
pub const UCHAR_MASK_LIMIT: UProperty = 0x2001;
pub const UCHAR_NUMERIC_VALUE: UProperty = 0x3000;
pub const UCHAR_DOUBLE_START: UProperty = UCHAR_NUMERIC_VALUE;
pub const UCHAR_DOUBLE_LIMIT: UProperty = 0x3001;
pub const UCHAR_AGE: UProperty = 0x4000;
pub const UCHAR_STRING_START: UProperty = UCHAR_AGE;
pub const UCHAR_BIDI_MIRRORING_GLYPH: UProperty = 0x4001;
pub const UCHAR_CASE_FOLDING: UProperty = 0x4002;
pub const UCHAR_ISO_COMMENT: UProperty = 0x4003;
pub const UCHAR_LOWERCASE_MAPPING: UProperty = 0x4004;
pub const UCHAR_NAME: UProperty = 0x4005;
pub const UCHAR_SIMPLE_CASE_FOLDING: UProperty = 0x4006;
pub const UCHAR_SIMPLE_LOWERCASE_MAPPING: UProperty = 0x4007;
pub const UCHAR_SIMPLE_TITLECASE_MAPPING: UProperty = 0x4008;
pub const UCHAR_SIMPLE_UPPERCASE_MAPPING: UProperty = 0x4009;
pub const UCHAR_TITLECASE_MAPPING: UProperty = 0x400A;
pub const UCHAR_UNICODE_1_NAME: UProperty = 0x400B;
pub const UCHAR_UPPERCASE_MAPPING: UProperty = 0x400C;
pub const UCHAR_BIDI_PAIRED_BRACKET: UProperty = 0x400D;
pub const UCHAR_STRING_LIMIT: UProperty = 0x400E;
pub const UCHAR_SCRIPT_EXTENSIONS: UProperty = 0x7000;
pub const UCHAR_OTHER_PROPERTY_START: UProperty = UCHAR_SCRIPT_EXTENSIONS;
pub const UCHAR_IDENTIFIER_TYPE: UProperty = 0x7001;
pub const UCHAR_OTHER_PROPERTY_LIMIT: UProperty = 0x7002;
pub const UCHAR_INVALID_CODE: UProperty = -1;

pub type UCharCategory = u32;
pub const U_UNASSIGNED: UCharCategory = 0;
pub const U_GENERAL_OTHER_TYPES: UCharCategory = 0;
pub const U_UPPERCASE_LETTER: UCharCategory = 1;
pub const U_LOWERCASE_LETTER: UCharCategory = 2;
pub const U_TITLECASE_LETTER: UCharCategory = 3;
pub const U_MODIFIER_LETTER: UCharCategory = 4;
pub const U_OTHER_LETTER: UCharCategory = 5;
pub const U_NON_SPACING_MARK: UCharCategory = 6;
pub const U_ENCLOSING_MARK: UCharCategory = 7;
pub const U_COMBINING_SPACING_MARK: UCharCategory = 8;
pub const U_DECIMAL_DIGIT_NUMBER: UCharCategory = 9;
pub const U_LETTER_NUMBER: UCharCategory = 10;
pub const U_OTHER_NUMBER: UCharCategory = 11;
pub const U_SPACE_SEPARATOR: UCharCategory = 12;
pub const U_LINE_SEPARATOR: UCharCategory = 13;
pub const U_PARAGRAPH_SEPARATOR: UCharCategory = 14;
pub const U_CONTROL_CHAR: UCharCategory = 15;
pub const U_FORMAT_CHAR: UCharCategory = 16;
pub const U_PRIVATE_USE_CHAR: UCharCategory = 17;
pub const U_SURROGATE: UCharCategory = 18;
pub const U_DASH_PUNCTUATION: UCharCategory = 19;
pub const U_START_PUNCTUATION: UCharCategory = 20;
pub const U_END_PUNCTUATION: UCharCategory = 21;
pub const U_CONNECTOR_PUNCTUATION: UCharCategory = 22;
pub const U_OTHER_PUNCTUATION: UCharCategory = 23;
pub const U_MATH_SYMBOL: UCharCategory = 24;
pub const U_CURRENCY_SYMBOL: UCharCategory = 25;
pub const U_MODIFIER_SYMBOL: UCharCategory = 26;
pub const U_OTHER_SYMBOL: UCharCategory = 27;
pub const U_INITIAL_PUNCTUATION: UCharCategory = 28;
pub const U_FINAL_PUNCTUATION: UCharCategory = 29;
pub const U_CHAR_CATEGORY_COUNT: UCharCategory = 30;

pub type UPropertyNameChoice = u32;
pub const U_SHORT_PROPERTY_NAME: UPropertyNameChoice = 0;
pub const U_LONG_PROPERTY_NAME: UPropertyNameChoice = 1;
pub const U_PROPERTY_NAME_CHOICE_COUNT: UPropertyNameChoice = 2;
