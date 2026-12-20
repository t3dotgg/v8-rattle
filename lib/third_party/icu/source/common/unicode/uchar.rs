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
// Note: UProperty constants are parsed by preparseucd.py.
// It matches lines like
//    UCHAR_<Unicode property name>=<integer>,

// Note: Place UCHAR_ALPHABETIC before UCHAR_BINARY_START so that
// debuggers display UCHAR_ALPHABETIC as the symbolic name for 0,
// rather than UCHAR_BINARY_START.  Likewise for other *_START
// identifiers.

/// * Binary property Alphabetic. Same as u_isUAlphabetic, different from u_isalpha.
/// Lu+Ll+Lt+Lm+Lo+Nl+Other_Alphabetic @stable ICU 2.1
pub const UCHAR_ALPHABETIC: UProperty = 0;
/// * First constant for binary Unicode properties. @stable ICU 2.1
pub const UCHAR_BINARY_START: UProperty = UCHAR_ALPHABETIC;
/// * Binary property ASCII_Hex_Digit. 0-9 A-F a-f @stable ICU 2.1
pub const UCHAR_ASCII_HEX_DIGIT: UProperty = 1;
/// * Binary property Bidi_Control.
/// Format controls which have specific functions
/// in the Bidi Algorithm. @stable ICU 2.1
pub const UCHAR_BIDI_CONTROL: UProperty = 2;
/// * Binary property Bidi_Mirrored.
/// Characters that may change display in RTL text.
/// Same as u_isMirrored.
/// See Bidi Algorithm, UTR 9. @stable ICU 2.1
pub const UCHAR_BIDI_MIRRORED: UProperty = 3;
/// * Binary property Dash. Variations of dashes. @stable ICU 2.1
pub const UCHAR_DASH: UProperty = 4;
/// * Binary property Default_Ignorable_Code_Point (new in Unicode 3.2).
/// Ignorable in most processing.
/// <2060..206F, FFF0..FFFB, E0000..E0FFF>+Other_Default_Ignorable_Code_Point+(Cf+Cc+Cs-White_Space) @stable ICU 2.1
pub const UCHAR_DEFAULT_IGNORABLE_CODE_POINT: UProperty = 5;
/// * Binary property Deprecated (new in Unicode 3.2).
/// The usage of deprecated characters is strongly discouraged. @stable ICU 2.1
pub const UCHAR_DEPRECATED: UProperty = 6;
/// * Binary property Diacritic. Characters that linguistically modify
/// the meaning of another character to which they apply. @stable ICU 2.1
pub const UCHAR_DIACRITIC: UProperty = 7;
/// * Binary property Extender.
/// Extend the value or shape of a preceding alphabetic character,
/// e.g., length and iteration marks. @stable ICU 2.1
pub const UCHAR_EXTENDER: UProperty = 8;
/// * Binary property Full_Composition_Exclusion.
/// CompositionExclusions.txt+Singleton Decompositions+
/// Non-Starter Decompositions. @stable ICU 2.1
pub const UCHAR_FULL_COMPOSITION_EXCLUSION: UProperty = 9;
/// * Binary property Grapheme_Base (new in Unicode 3.2).
/// For programmatic determination of grapheme cluster boundaries.
/// [0..10FFFF]-Cc-Cf-Cs-Co-Cn-Zl-Zp-Grapheme_Link-Grapheme_Extend-CGJ @stable ICU 2.1
pub const UCHAR_GRAPHEME_BASE: UProperty = 10;
/// * Binary property Grapheme_Extend (new in Unicode 3.2).
/// For programmatic determination of grapheme cluster boundaries.
/// Me+Mn+Mc+Other_Grapheme_Extend-Grapheme_Link-CGJ @stable ICU 2.1
pub const UCHAR_GRAPHEME_EXTEND: UProperty = 11;
/// * Binary property Grapheme_Link (new in Unicode 3.2).
/// For programmatic determination of grapheme cluster boundaries. @stable ICU 2.1
pub const UCHAR_GRAPHEME_LINK: UProperty = 12;
/// * Binary property Hex_Digit.
/// Characters commonly used for hexadecimal numbers. @stable ICU 2.1
pub const UCHAR_HEX_DIGIT: UProperty = 13;
/// * Binary property Hyphen. Dashes used to mark connections
/// between pieces of words, plus the Katakana middle dot. @stable ICU 2.1
pub const UCHAR_HYPHEN: UProperty = 14;
/// * Binary property ID_Continue.
/// Characters that can continue an identifier.
/// DerivedCoreProperties.txt also says "NOTE: Cf characters should be filtered out."
/// ID_Start+Mn+Mc+Nd+Pc @stable ICU 2.1
pub const UCHAR_ID_CONTINUE: UProperty = 15;
/// * Binary property ID_Start.
/// Characters that can start an identifier.
/// Lu+Ll+Lt+Lm+Lo+Nl @stable ICU 2.1
pub const UCHAR_ID_START: UProperty = 16;
/// * Binary property Ideographic.
/// CJKV ideographs. @stable ICU 2.1
pub const UCHAR_IDEOGRAPHIC: UProperty = 17;
/// * Binary property IDS_Binary_Operator (new in Unicode 3.2).
/// For programmatic determination of
/// Ideographic Description Sequences. @stable ICU 2.1
pub const UCHAR_IDS_BINARY_OPERATOR: UProperty = 18;
/// * Binary property IDS_Trinary_Operator (new in Unicode 3.2).
/// For programmatic determination of
/// Ideographic Description Sequences. @stable ICU 2.1
pub const UCHAR_IDS_TRINARY_OPERATOR: UProperty = 19;
/// * Binary property Join_Control.
/// Format controls for cursive joining and ligation. @stable ICU 2.1
pub const UCHAR_JOIN_CONTROL: UProperty = 20;
/// * Binary property Logical_Order_Exception (new in Unicode 3.2).
/// Characters that do not use logical order and
/// require special handling in most processing. @stable ICU 2.1
pub const UCHAR_LOGICAL_ORDER_EXCEPTION: UProperty = 21;
/// * Binary property Lowercase. Same as u_isULowercase, different from u_islower.
/// Ll+Other_Lowercase @stable ICU 2.1
pub const UCHAR_LOWERCASE: UProperty = 22;
/// * Binary property Math. Sm+Other_Math @stable ICU 2.1
pub const UCHAR_MATH: UProperty = 23;
/// * Binary property Noncharacter_Code_Point.
/// Code points that are explicitly defined as illegal
/// for the encoding of characters. @stable ICU 2.1
pub const UCHAR_NONCHARACTER_CODE_POINT: UProperty = 24;
/// * Binary property Quotation_Mark. @stable ICU 2.1
pub const UCHAR_QUOTATION_MARK: UProperty = 25;
/// * Binary property Radical (new in Unicode 3.2).
/// For programmatic determination of
/// Ideographic Description Sequences. @stable ICU 2.1
pub const UCHAR_RADICAL: UProperty = 26;
/// * Binary property Soft_Dotted (new in Unicode 3.2).
/// Characters with a "soft dot", like i or j.
/// An accent placed on these characters causes
/// the dot to disappear. @stable ICU 2.1
pub const UCHAR_SOFT_DOTTED: UProperty = 27;
/// * Binary property Terminal_Punctuation.
/// Punctuation characters that generally mark
/// the end of textual units. @stable ICU 2.1
pub const UCHAR_TERMINAL_PUNCTUATION: UProperty = 28;
/// * Binary property Unified_Ideograph (new in Unicode 3.2).
/// For programmatic determination of
/// Ideographic Description Sequences. @stable ICU 2.1
pub const UCHAR_UNIFIED_IDEOGRAPH: UProperty = 29;
/// * Binary property Uppercase. Same as u_isUUppercase, different from u_isupper.
/// Lu+Other_Uppercase @stable ICU 2.1
pub const UCHAR_UPPERCASE: UProperty = 30;
/// * Binary property White_Space.
/// Same as u_isUWhiteSpace, different from u_isspace and u_isWhitespace.
/// Space characters+TAB+CR+LF-ZWSP-ZWNBSP @stable ICU 2.1
pub const UCHAR_WHITE_SPACE: UProperty = 31;
/// * Binary property XID_Continue.
/// ID_Continue modified to allow closure under
/// normalization forms NFKC and NFKD. @stable ICU 2.1
pub const UCHAR_XID_CONTINUE: UProperty = 32;
/// * Binary property XID_Start. ID_Start modified to allow
/// closure under normalization forms NFKC and NFKD. @stable ICU 2.1
pub const UCHAR_XID_START: UProperty = 33;
/// * Binary property Case_Sensitive. Either the source of a case
/// mapping or _in_ the target of a case mapping. Not the same as
/// the general category Cased_Letter. @stable ICU 2.6
pub const UCHAR_CASE_SENSITIVE: UProperty = 34;
/// * Binary property STerm (new in Unicode 4.0.1).
/// Sentence Terminal. Used in UAX #29: Text Boundaries
/// (http://www.unicode.org/reports/tr29/)
/// @stable ICU 3.0
pub const UCHAR_S_TERM: UProperty = 35;
/// * Binary property Variation_Selector (new in Unicode 4.0.1).
/// Indicates all those characters that qualify as Variation Selectors.
/// For details on the behavior of these characters,
/// see StandardizedVariants.html and 15.6 Variation Selectors.
/// @stable ICU 3.0
pub const UCHAR_VARIATION_SELECTOR: UProperty = 36;
/// * Binary property NFD_Inert.
/// ICU-specific property for characters that are inert under NFD,
/// i.e., they do not interact with adjacent characters.
/// See the documentation for the Normalizer2 class and the
/// Normalizer2::isInert() method.
/// @stable ICU 3.0
pub const UCHAR_NFD_INERT: UProperty = 37;
/// * Binary property NFKD_Inert.
/// ICU-specific property for characters that are inert under NFKD,
/// i.e., they do not interact with adjacent characters.
/// See the documentation for the Normalizer2 class and the
/// Normalizer2::isInert() method.
/// @stable ICU 3.0
pub const UCHAR_NFKD_INERT: UProperty = 38;
/// * Binary property NFC_Inert.
/// ICU-specific property for characters that are inert under NFC,
/// i.e., they do not interact with adjacent characters.
/// See the documentation for the Normalizer2 class and the
/// Normalizer2::isInert() method.
/// @stable ICU 3.0
pub const UCHAR_NFC_INERT: UProperty = 39;
/// * Binary property NFKC_Inert.
/// ICU-specific property for characters that are inert under NFKC,
/// i.e., they do not interact with adjacent characters.
/// See the documentation for the Normalizer2 class and the
/// Normalizer2::isInert() method.
/// @stable ICU 3.0
pub const UCHAR_NFKC_INERT: UProperty = 40;
/// * Binary Property Segment_Starter.
/// ICU-specific property for characters that are starters in terms of
/// Unicode normalization and combining character sequences.
/// They have ccc=0 and do not occur in non-initial position of the
/// canonical decomposition of any character
/// (like a-umlaut in NFD and a Jamo T in an NFD(Hangul LVT)).
/// ICU uses this property for segmenting a string for generating a set of
/// canonically equivalent strings, e.g. for canonical closure while
/// processing collation tailoring rules.
/// @stable ICU 3.0
pub const UCHAR_SEGMENT_STARTER: UProperty = 41;
/// * Binary property Pattern_Syntax (new in Unicode 4.1).
/// See UAX #31 Identifier and Pattern Syntax
/// (http://www.unicode.org/reports/tr31/)
/// @stable ICU 3.4
pub const UCHAR_PATTERN_SYNTAX: UProperty = 42;
/// * Binary property Pattern_White_Space (new in Unicode 4.1).
/// See UAX #31 Identifier and Pattern Syntax
/// (http://www.unicode.org/reports/tr31/)
/// @stable ICU 3.4
pub const UCHAR_PATTERN_WHITE_SPACE: UProperty = 43;
/// * Binary property alnum (a C/POSIX character class).
/// Implemented according to the UTS #18 Annex C Standard Recommendation.
/// See the uchar.h file documentation.
/// @stable ICU 3.4
pub const UCHAR_POSIX_ALNUM: UProperty = 44;
/// * Binary property blank (a C/POSIX character class).
/// Implemented according to the UTS #18 Annex C Standard Recommendation.
/// See the uchar.h file documentation.
/// @stable ICU 3.4
pub const UCHAR_POSIX_BLANK: UProperty = 45;
/// * Binary property graph (a C/POSIX character class).
/// Implemented according to the UTS #18 Annex C Standard Recommendation.
/// See the uchar.h file documentation.
/// @stable ICU 3.4
pub const UCHAR_POSIX_GRAPH: UProperty = 46;
/// * Binary property print (a C/POSIX character class).
/// Implemented according to the UTS #18 Annex C Standard Recommendation.
/// See the uchar.h file documentation.
/// @stable ICU 3.4
pub const UCHAR_POSIX_PRINT: UProperty = 47;
/// * Binary property xdigit (a C/POSIX character class).
/// Implemented according to the UTS #18 Annex C Standard Recommendation.
/// See the uchar.h file documentation.
/// @stable ICU 3.4
pub const UCHAR_POSIX_XDIGIT: UProperty = 48;
/// * Binary property Cased. For Lowercase, Uppercase and Titlecase characters. @stable ICU 4.4
pub const UCHAR_CASED: UProperty = 49;
/// * Binary property Case_Ignorable. Used in context-sensitive case mappings. @stable ICU 4.4
pub const UCHAR_CASE_IGNORABLE: UProperty = 50;
/// * Binary property Changes_When_Lowercased. @stable ICU 4.4
pub const UCHAR_CHANGES_WHEN_LOWERCASED: UProperty = 51;
/// * Binary property Changes_When_Uppercased. @stable ICU 4.4
pub const UCHAR_CHANGES_WHEN_UPPERCASED: UProperty = 52;
/// * Binary property Changes_When_Titlecased. @stable ICU 4.4
pub const UCHAR_CHANGES_WHEN_TITLECASED: UProperty = 53;
/// * Binary property Changes_When_Casefolded. @stable ICU 4.4
pub const UCHAR_CHANGES_WHEN_CASEFOLDED: UProperty = 54;
/// * Binary property Changes_When_Casemapped. @stable ICU 4.4
pub const UCHAR_CHANGES_WHEN_CASEMAPPED: UProperty = 55;
/// * Binary property Changes_When_NFKC_Casefolded. @stable ICU 4.4
pub const UCHAR_CHANGES_WHEN_NFKC_CASEFOLDED: UProperty = 56;
/// *
/// Binary property Emoji.
/// See http://www.unicode.org/reports/tr51/#Emoji_Properties
///
/// @stable ICU 57
pub const UCHAR_EMOJI: UProperty = 57;
/// *
/// Binary property Emoji_Presentation.
/// See http://www.unicode.org/reports/tr51/#Emoji_Properties
///
/// @stable ICU 57
pub const UCHAR_EMOJI_PRESENTATION: UProperty = 58;
/// *
/// Binary property Emoji_Modifier.
/// See http://www.unicode.org/reports/tr51/#Emoji_Properties
///
/// @stable ICU 57
pub const UCHAR_EMOJI_MODIFIER: UProperty = 59;
/// *
/// Binary property Emoji_Modifier_Base.
/// See http://www.unicode.org/reports/tr51/#Emoji_Properties
///
/// @stable ICU 57
pub const UCHAR_EMOJI_MODIFIER_BASE: UProperty = 60;
/// *
/// Binary property Emoji_Component.
/// See http://www.unicode.org/reports/tr51/#Emoji_Properties
///
/// @stable ICU 60
pub const UCHAR_EMOJI_COMPONENT: UProperty = 61;
/// *
/// Binary property Regional_Indicator.
/// @stable ICU 60
pub const UCHAR_REGIONAL_INDICATOR: UProperty = 62;
/// *
/// Binary property Prepended_Concatenation_Mark.
/// @stable ICU 60
pub const UCHAR_PREPENDED_CONCATENATION_MARK: UProperty = 63;
/// *
/// Binary property Extended_Pictographic.
/// See http://www.unicode.org/reports/tr51/#Emoji_Properties
///
/// @stable ICU 62
pub const UCHAR_EXTENDED_PICTOGRAPHIC: UProperty = 64;
/// *
/// Binary property of strings Basic_Emoji.
/// See https://www.unicode.org/reports/tr51/#Emoji_Sets
///
/// @stable ICU 70
pub const UCHAR_BASIC_EMOJI: UProperty = 65;
/// *
/// Binary property of strings Emoji_Keycap_Sequence.
/// See https://www.unicode.org/reports/tr51/#Emoji_Sets
///
/// @stable ICU 70
pub const UCHAR_EMOJI_KEYCAP_SEQUENCE: UProperty = 66;
/// *
/// Binary property of strings RGI_Emoji_Modifier_Sequence.
/// See https://www.unicode.org/reports/tr51/#Emoji_Sets
///
/// @stable ICU 70
pub const UCHAR_RGI_EMOJI_MODIFIER_SEQUENCE: UProperty = 67;
/// *
/// Binary property of strings RGI_Emoji_Flag_Sequence.
/// See https://www.unicode.org/reports/tr51/#Emoji_Sets
///
/// @stable ICU 70
pub const UCHAR_RGI_EMOJI_FLAG_SEQUENCE: UProperty = 68;
/// *
/// Binary property of strings RGI_Emoji_Tag_Sequence.
/// See https://www.unicode.org/reports/tr51/#Emoji_Sets
///
/// @stable ICU 70
pub const UCHAR_RGI_EMOJI_TAG_SEQUENCE: UProperty = 69;
/// *
/// Binary property of strings RGI_Emoji_ZWJ_Sequence.
/// See https://www.unicode.org/reports/tr51/#Emoji_Sets
///
/// @stable ICU 70
pub const UCHAR_RGI_EMOJI_ZWJ_SEQUENCE: UProperty = 70;
/// *
/// Binary property of strings RGI_Emoji.
/// See https://www.unicode.org/reports/tr51/#Emoji_Sets
///
/// @stable ICU 70
pub const UCHAR_RGI_EMOJI: UProperty = 71;
/// *
/// Binary property IDS_Unary_Operator.
/// For programmatic determination of Ideographic Description Sequences.
///
/// @stable ICU 74
pub const UCHAR_IDS_UNARY_OPERATOR: UProperty = 72;
/// *
/// Binary property ID_Compat_Math_Start.
/// Used in mathematical identifier profile in UAX #31.
/// @stable ICU 74
pub const UCHAR_ID_COMPAT_MATH_START: UProperty = 73;
/// *
/// Binary property ID_Compat_Math_Continue.
/// Used in mathematical identifier profile in UAX #31.
/// @stable ICU 74
pub const UCHAR_ID_COMPAT_MATH_CONTINUE: UProperty = 74;
/// *
/// Binary property Modifier_Combining_Mark.
/// Used by the AMTRA algorithm in UAX #53.
/// @stable ICU 76
pub const UCHAR_MODIFIER_COMBINING_MARK: UProperty = 75;
/// *
/// One more than the last constant for binary Unicode properties.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCHAR_BINARY_LIMIT: UProperty = 76;
/// * Enumerated property Bidi_Class.
/// Same as u_charDirection, returns UCharDirection values. @stable ICU 2.2
pub const UCHAR_BIDI_CLASS: UProperty = 0x1000;
/// * First constant for enumerated/integer Unicode properties. @stable ICU 2.2
pub const UCHAR_INT_START: UProperty = UCHAR_BIDI_CLASS;
/// * Enumerated property Block.
/// Same as ublock_getCode, returns UBlockCode values. @stable ICU 2.2
pub const UCHAR_BLOCK: UProperty = 0x1001;
/// * Enumerated property Canonical_Combining_Class.
/// Same as u_getCombiningClass, returns 8-bit numeric values. @stable ICU 2.2
pub const UCHAR_CANONICAL_COMBINING_CLASS: UProperty = 0x1002;
/// * Enumerated property Decomposition_Type.
/// Returns UDecompositionType values. @stable ICU 2.2
pub const UCHAR_DECOMPOSITION_TYPE: UProperty = 0x1003;
/// * Enumerated property East_Asian_Width.
/// See http://www.unicode.org/reports/tr11/
/// Returns UEastAsianWidth values. @stable ICU 2.2
pub const UCHAR_EAST_ASIAN_WIDTH: UProperty = 0x1004;
/// * Enumerated property General_Category.
/// Same as u_charType, returns UCharCategory values. @stable ICU 2.2
pub const UCHAR_GENERAL_CATEGORY: UProperty = 0x1005;
/// * Enumerated property Joining_Group.
/// Returns UJoiningGroup values. @stable ICU 2.2
pub const UCHAR_JOINING_GROUP: UProperty = 0x1006;
/// * Enumerated property Joining_Type.
/// Returns UJoiningType values. @stable ICU 2.2
pub const UCHAR_JOINING_TYPE: UProperty = 0x1007;
/// * Enumerated property Line_Break.
/// Returns ULineBreak values. @stable ICU 2.2
pub const UCHAR_LINE_BREAK: UProperty = 0x1008;
/// * Enumerated property Numeric_Type.
/// Returns UNumericType values. @stable ICU 2.2
pub const UCHAR_NUMERIC_TYPE: UProperty = 0x1009;
/// * Enumerated property Script.
/// Same as uscript_getScript, returns UScriptCode values. @stable ICU 2.2
pub const UCHAR_SCRIPT: UProperty = 0x100A;
/// * Enumerated property Hangul_Syllable_Type, new in Unicode 4.
/// Returns UHangulSyllableType values. @stable ICU 2.6
pub const UCHAR_HANGUL_SYLLABLE_TYPE: UProperty = 0x100B;
/// * Enumerated property NFD_Quick_Check.
/// Returns UNormalizationCheckResult values. @stable ICU 3.0
pub const UCHAR_NFD_QUICK_CHECK: UProperty = 0x100C;
/// * Enumerated property NFKD_Quick_Check.
/// Returns UNormalizationCheckResult values. @stable ICU 3.0
pub const UCHAR_NFKD_QUICK_CHECK: UProperty = 0x100D;
/// * Enumerated property NFC_Quick_Check.
/// Returns UNormalizationCheckResult values. @stable ICU 3.0
pub const UCHAR_NFC_QUICK_CHECK: UProperty = 0x100E;
/// * Enumerated property NFKC_Quick_Check.
/// Returns UNormalizationCheckResult values. @stable ICU 3.0
pub const UCHAR_NFKC_QUICK_CHECK: UProperty = 0x100F;
/// * Enumerated property Lead_Canonical_Combining_Class.
/// ICU-specific property for the ccc of the first code point
/// of the decomposition, or lccc(c)=ccc(NFD(c)[0]).
/// Useful for checking for canonically ordered text;
/// see UNORM_FCD and http://www.unicode.org/notes/tn5/#FCD .
/// Returns 8-bit numeric values like UCHAR_CANONICAL_COMBINING_CLASS. @stable ICU 3.0
pub const UCHAR_LEAD_CANONICAL_COMBINING_CLASS: UProperty = 0x1010;
/// * Enumerated property Trail_Canonical_Combining_Class.
/// ICU-specific property for the ccc of the last code point
/// of the decomposition, or tccc(c)=ccc(NFD(c)[last]).
/// Useful for checking for canonically ordered text;
/// see UNORM_FCD and http://www.unicode.org/notes/tn5/#FCD .
/// Returns 8-bit numeric values like UCHAR_CANONICAL_COMBINING_CLASS. @stable ICU 3.0
pub const UCHAR_TRAIL_CANONICAL_COMBINING_CLASS: UProperty = 0x1011;
/// * Enumerated property Grapheme_Cluster_Break (new in Unicode 4.1).
/// Used in UAX #29: Text Boundaries
/// (http://www.unicode.org/reports/tr29/)
/// Returns UGraphemeClusterBreak values. @stable ICU 3.4
pub const UCHAR_GRAPHEME_CLUSTER_BREAK: UProperty = 0x1012;
/// * Enumerated property Sentence_Break (new in Unicode 4.1).
/// Used in UAX #29: Text Boundaries
/// (http://www.unicode.org/reports/tr29/)
/// Returns USentenceBreak values. @stable ICU 3.4
pub const UCHAR_SENTENCE_BREAK: UProperty = 0x1013;
/// * Enumerated property Word_Break (new in Unicode 4.1).
/// Used in UAX #29: Text Boundaries
/// (http://www.unicode.org/reports/tr29/)
/// Returns UWordBreakValues values. @stable ICU 3.4
pub const UCHAR_WORD_BREAK: UProperty = 0x1014;
/// * Enumerated property Bidi_Paired_Bracket_Type (new in Unicode 6.3).
/// Used in UAX #9: Unicode Bidirectional Algorithm
/// (http://www.unicode.org/reports/tr9/)
/// Returns UBidiPairedBracketType values. @stable ICU 52
pub const UCHAR_BIDI_PAIRED_BRACKET_TYPE: UProperty = 0x1015;
/// *
/// Enumerated property Indic_Positional_Category.
/// New in Unicode 6.0 as provisional property Indic_Matra_Category;
/// renamed and changed to informative in Unicode 8.0.
/// See http://www.unicode.org/reports/tr44/#IndicPositionalCategory.txt
/// @stable ICU 63
pub const UCHAR_INDIC_POSITIONAL_CATEGORY: UProperty = 0x1016;
/// *
/// Enumerated property Indic_Syllabic_Category.
/// New in Unicode 6.0 as provisional; informative since Unicode 8.0.
/// See http://www.unicode.org/reports/tr44/#IndicSyllabicCategory.txt
/// @stable ICU 63
pub const UCHAR_INDIC_SYLLABIC_CATEGORY: UProperty = 0x1017;
/// *
/// Enumerated property Vertical_Orientation.
/// Used for UAX #50 Unicode Vertical Text Layout (https://www.unicode.org/reports/tr50/).
/// New as a UCD property in Unicode 10.0.
/// @stable ICU 63
pub const UCHAR_VERTICAL_ORIENTATION: UProperty = 0x1018;
/// *
/// Enumerated property Identifier_Status.
/// Used for UTS #39 General Security Profile for Identifiers
/// (https://www.unicode.org/reports/tr39/#General_Security_Profile).
/// @stable ICU 75
pub const UCHAR_IDENTIFIER_STATUS: UProperty = 0x1019;
/// *
/// Enumerated property Indic_Conjunct_Break.
/// Used in the grapheme cluster break algorithm in UAX #29.
/// @stable ICU 76
pub const UCHAR_INDIC_CONJUNCT_BREAK: UProperty = 0x101A;
/// *
/// One more than the last constant for enumerated/integer Unicode properties.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCHAR_INT_LIMIT: UProperty = 0x101B;
/// * Bitmask property General_Category_Mask.
/// This is the General_Category property returned as a bit mask.
/// When used in u_getIntPropertyValue(c), same as U_MASK(u_charType(c)),
/// returns bit masks for UCharCategory values where exactly one bit is set.
/// When used with u_getPropertyValueName() and u_getPropertyValueEnum(),
/// a multi-bit mask is used for sets of categories like "Letters".
/// Mask values should be cast to uint32_t.
/// @stable ICU 2.4
pub const UCHAR_GENERAL_CATEGORY_MASK: UProperty = 0x2000;
/// * First constant for bit-mask Unicode properties. @stable ICU 2.4
pub const UCHAR_MASK_START: UProperty = UCHAR_GENERAL_CATEGORY_MASK;
/// *
/// One more than the last constant for bit-mask Unicode properties.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCHAR_MASK_LIMIT: UProperty = 0x2001;
/// * Double property Numeric_Value.
/// Corresponds to u_getNumericValue. @stable ICU 2.4
pub const UCHAR_NUMERIC_VALUE: UProperty = 0x3000;
/// * First constant for double Unicode properties. @stable ICU 2.4
pub const UCHAR_DOUBLE_START: UProperty = UCHAR_NUMERIC_VALUE;
/// *
/// One more than the last constant for double Unicode properties.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCHAR_DOUBLE_LIMIT: UProperty = 0x3001;
/// * String property Age.
/// Corresponds to u_charAge. @stable ICU 2.4
pub const UCHAR_AGE: UProperty = 0x4000;
/// * First constant for string Unicode properties. @stable ICU 2.4
pub const UCHAR_STRING_START: UProperty = UCHAR_AGE;
/// * String property Bidi_Mirroring_Glyph.
/// Corresponds to u_charMirror. @stable ICU 2.4
pub const UCHAR_BIDI_MIRRORING_GLYPH: UProperty = 0x4001;
/// * String property Case_Folding.
/// Corresponds to u_strFoldCase in ustring.h. @stable ICU 2.4
pub const UCHAR_CASE_FOLDING: UProperty = 0x4002;
/// * Deprecated string property ISO_Comment.
/// Corresponds to u_getISOComment. @deprecated ICU 49
pub const UCHAR_ISO_COMMENT: UProperty = 0x4003;
/// * String property Lowercase_Mapping.
/// Corresponds to u_strToLower in ustring.h. @stable ICU 2.4
pub const UCHAR_LOWERCASE_MAPPING: UProperty = 0x4004;
/// * String property Name.
/// Corresponds to u_charName. @stable ICU 2.4
pub const UCHAR_NAME: UProperty = 0x4005;
/// * String property Simple_Case_Folding.
/// Corresponds to u_foldCase. @stable ICU 2.4
pub const UCHAR_SIMPLE_CASE_FOLDING: UProperty = 0x4006;
/// * String property Simple_Lowercase_Mapping.
/// Corresponds to u_tolower. @stable ICU 2.4
pub const UCHAR_SIMPLE_LOWERCASE_MAPPING: UProperty = 0x4007;
/// * String property Simple_Titlecase_Mapping.
/// Corresponds to u_totitle. @stable ICU 2.4
pub const UCHAR_SIMPLE_TITLECASE_MAPPING: UProperty = 0x4008;
/// * String property Simple_Uppercase_Mapping.
/// Corresponds to u_toupper. @stable ICU 2.4
pub const UCHAR_SIMPLE_UPPERCASE_MAPPING: UProperty = 0x4009;
/// * String property Titlecase_Mapping.
/// Corresponds to u_strToTitle in ustring.h. @stable ICU 2.4
pub const UCHAR_TITLECASE_MAPPING: UProperty = 0x400A;
/// * String property Unicode_1_Name.
/// This property is of little practical value.
/// Beginning with ICU 49, ICU APIs return an empty string for this property.
/// Corresponds to u_charName(U_UNICODE_10_CHAR_NAME). @deprecated ICU 49
pub const UCHAR_UNICODE_1_NAME: UProperty = 0x400B;
/// * String property Uppercase_Mapping.
/// Corresponds to u_strToUpper in ustring.h. @stable ICU 2.4
pub const UCHAR_UPPERCASE_MAPPING: UProperty = 0x400C;
/// * String property Bidi_Paired_Bracket (new in Unicode 6.3).
/// Corresponds to u_getBidiPairedBracket. @stable ICU 52
pub const UCHAR_BIDI_PAIRED_BRACKET: UProperty = 0x400D;
/// *
/// One more than the last constant for string Unicode properties.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCHAR_STRING_LIMIT: UProperty = 0x400E;
/// * Miscellaneous property Script_Extensions (new in Unicode 6.0).
/// Some characters are commonly used in multiple scripts.
/// For more information, see UAX #24: http://www.unicode.org/reports/tr24/.
/// Corresponds to uscript_hasScript and uscript_getScriptExtensions in uscript.h.
/// @stable ICU 4.6
pub const UCHAR_SCRIPT_EXTENSIONS: UProperty = 0x7000;
/// * First constant for Unicode properties with unusual value types. @stable ICU 4.6
pub const UCHAR_OTHER_PROPERTY_START: UProperty = UCHAR_SCRIPT_EXTENSIONS;
/// *
/// Miscellaneous property Identifier_Type.
/// Used for UTS #39 General Security Profile for Identifiers
/// (https://www.unicode.org/reports/tr39/#General_Security_Profile).
///
/// Corresponds to u_hasIDType() and u_getIDTypes().
///
/// Each code point maps to a <i>set</i> of UIdentifierType values.
///
/// @see u_hasIDType
/// @see u_getIDTypes
/// @stable ICU 75
pub const UCHAR_IDENTIFIER_TYPE: UProperty = 0x7001;
/// *
/// One more than the last constant for Unicode properties with unusual value types.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCHAR_OTHER_PROPERTY_LIMIT: UProperty = 0x7002;
/// * Represents a nonexistent or invalid property or property value. @stable ICU 2.4
pub const UCHAR_INVALID_CODE: UProperty = -1;

pub type UCharCategory = u32;
// Note: UCharCategory constants and their API comments are parsed by preparseucd.py.
// It matches pairs of lines like
//    / ** <Unicode 2-letter General_Category value> comment... * /
//    U_<[A-Z_]+> = <integer>,

/// * Non-category for unassigned and non-character code points. @stable ICU 2.0
pub const U_UNASSIGNED: UCharCategory = 0;
/// * Cn "Other, Not Assigned (no characters in [UnicodeData.txt] have this property)" (same as U_UNASSIGNED!) @stable ICU 2.0
pub const U_GENERAL_OTHER_TYPES: UCharCategory = 0;
/// * Lu @stable ICU 2.0
pub const U_UPPERCASE_LETTER: UCharCategory = 1;
/// * Ll @stable ICU 2.0
pub const U_LOWERCASE_LETTER: UCharCategory = 2;
/// * Lt @stable ICU 2.0
pub const U_TITLECASE_LETTER: UCharCategory = 3;
/// * Lm @stable ICU 2.0
pub const U_MODIFIER_LETTER: UCharCategory = 4;
/// * Lo @stable ICU 2.0
pub const U_OTHER_LETTER: UCharCategory = 5;
/// * Mn @stable ICU 2.0
pub const U_NON_SPACING_MARK: UCharCategory = 6;
/// * Me @stable ICU 2.0
pub const U_ENCLOSING_MARK: UCharCategory = 7;
/// * Mc @stable ICU 2.0
pub const U_COMBINING_SPACING_MARK: UCharCategory = 8;
/// * Nd @stable ICU 2.0
pub const U_DECIMAL_DIGIT_NUMBER: UCharCategory = 9;
/// * Nl @stable ICU 2.0
pub const U_LETTER_NUMBER: UCharCategory = 10;
/// * No @stable ICU 2.0
pub const U_OTHER_NUMBER: UCharCategory = 11;
/// * Zs @stable ICU 2.0
pub const U_SPACE_SEPARATOR: UCharCategory = 12;
/// * Zl @stable ICU 2.0
pub const U_LINE_SEPARATOR: UCharCategory = 13;
/// * Zp @stable ICU 2.0
pub const U_PARAGRAPH_SEPARATOR: UCharCategory = 14;
/// * Cc @stable ICU 2.0
pub const U_CONTROL_CHAR: UCharCategory = 15;
/// * Cf @stable ICU 2.0
pub const U_FORMAT_CHAR: UCharCategory = 16;
/// * Co @stable ICU 2.0
pub const U_PRIVATE_USE_CHAR: UCharCategory = 17;
/// * Cs @stable ICU 2.0
pub const U_SURROGATE: UCharCategory = 18;
/// * Pd @stable ICU 2.0
pub const U_DASH_PUNCTUATION: UCharCategory = 19;
/// * Ps @stable ICU 2.0
pub const U_START_PUNCTUATION: UCharCategory = 20;
/// * Pe @stable ICU 2.0
pub const U_END_PUNCTUATION: UCharCategory = 21;
/// * Pc @stable ICU 2.0
pub const U_CONNECTOR_PUNCTUATION: UCharCategory = 22;
/// * Po @stable ICU 2.0
pub const U_OTHER_PUNCTUATION: UCharCategory = 23;
/// * Sm @stable ICU 2.0
pub const U_MATH_SYMBOL: UCharCategory = 24;
/// * Sc @stable ICU 2.0
pub const U_CURRENCY_SYMBOL: UCharCategory = 25;
/// * Sk @stable ICU 2.0
pub const U_MODIFIER_SYMBOL: UCharCategory = 26;
/// * So @stable ICU 2.0
pub const U_OTHER_SYMBOL: UCharCategory = 27;
/// * Pi @stable ICU 2.0
pub const U_INITIAL_PUNCTUATION: UCharCategory = 28;
/// * Pf @stable ICU 2.0
pub const U_FINAL_PUNCTUATION: UCharCategory = 29;
/// *
/// One higher than the last enum UCharCategory constant.
/// This numeric value is stable (will not change), see
/// http://www.unicode.org/policies/stability_policy.html#Property_Value
///
/// @stable ICU 2.0
pub const U_CHAR_CATEGORY_COUNT: UCharCategory = 30;

pub type UPropertyNameChoice = u32;
pub const U_SHORT_PROPERTY_NAME: UPropertyNameChoice = 0;
pub const U_LONG_PROPERTY_NAME: UPropertyNameChoice = 1;
/// *
/// One more than the highest normal UPropertyNameChoice value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_PROPERTY_NAME_CHOICE_COUNT: UPropertyNameChoice = 2;
