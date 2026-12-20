// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (C) 1996-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *********************************************************************
//
//  FILE NAME : UTYPES.H (formerly ptypes.h)
//
//   Date        Name        Description
//   12/11/96    helena      Creation.
//   02/27/97    aliu        Added typedefs for UClassID, int8, int16, int32,
//                           uint8, uint16, and uint32.
//   04/01/97    aliu        Added XP_CPLUSPLUS and modified to work under C as
//                            well as C++.
//                           Modified to use memcpy() for uprv_arrayCopy() fns.
//   04/14/97    aliu        Added TPlatformUtilities.
//   05/07/97    aliu        Added import/export specifiers (replacing the old
//                           broken EXT_CLASS).  Added version number for our
//                           code.  Cleaned up header.
//    6/20/97    helena      Java class name change.
//   08/11/98    stephen     UErrorCode changed from typedef to enum
//   08/12/98    erm         Changed T_ANALYTIC_PACKAGE_VERSION to 3
//   08/14/98    stephen     Added uprv_arrayCopy() for int8_t, int16_t, int32_t
//   12/09/98    jfitz       Added BUFFER_OVERFLOW_ERROR (bug 1100066)
//   04/20/99    stephen     Cleaned up & reworked for autoconf.
//                           Renamed to utypes.h.
//   05/05/99    stephen     Changed to use <inttypes.h>
//   12/07/99    helena      Moved copyright notice string from ucnv_bld.h here.
// ******************************************************************************
//
// From third_party/icu/source/common/unicode/utypes.h

pub type UErrorCode = i32;
// The ordering of U_ERROR_INFO_START Vs U_USING_FALLBACK_WARNING looks weird
// and is that way because VC++ debugger displays first encountered constant,
// which is not the what the code is used for

/// *< A resource bundle lookup returned a fallback result (not an error)
pub const U_USING_FALLBACK_WARNING: UErrorCode = -128;
/// *< Start of information results (semantically successful)
pub const U_ERROR_WARNING_START: UErrorCode = -128;
/// *< A resource bundle lookup returned a result from the root locale (not an error)
pub const U_USING_DEFAULT_WARNING: UErrorCode = -127;
/// *< A SafeClone operation required allocating memory (informational only)
pub const U_SAFECLONE_ALLOCATED_WARNING: UErrorCode = -126;
/// *< ICU has to use compatibility layer to construct the service. Expect performance/memory usage degradation. Consider upgrading
pub const U_STATE_OLD_WARNING: UErrorCode = -125;
/// *< An output string could not be NUL-terminated because output length==destCapacity.
pub const U_STRING_NOT_TERMINATED_WARNING: UErrorCode = -124;
/// *< Number of levels requested in getBound is higher than the number of levels in the sort key
pub const U_SORT_KEY_TOO_SHORT_WARNING: UErrorCode = -123;
/// *< This converter alias can go to different converter implementations
pub const U_AMBIGUOUS_ALIAS_WARNING: UErrorCode = -122;
/// *< ucol_open encountered a mismatch between UCA version and collator image version, so the collator was constructed from rules. No impact to further function
pub const U_DIFFERENT_UCA_VERSION: UErrorCode = -121;
/// *< A plugin caused a level change. May not be an error, but later plugins may not load.
pub const U_PLUGIN_CHANGED_LEVEL_WARNING: UErrorCode = -120;
/// *
/// One more than the highest normal UErrorCode warning value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_ERROR_WARNING_LIMIT: UErrorCode = -119;
/// *< No error, no warning.
pub const U_ZERO_ERROR: UErrorCode = 0;
/// *< Start of codes indicating failure
pub const U_ILLEGAL_ARGUMENT_ERROR: UErrorCode = 1;
/// *< The requested resource cannot be found
pub const U_MISSING_RESOURCE_ERROR: UErrorCode = 2;
/// *< Data format is not what is expected
pub const U_INVALID_FORMAT_ERROR: UErrorCode = 3;
/// *< The requested file cannot be found
pub const U_FILE_ACCESS_ERROR: UErrorCode = 4;
/// *< Indicates a bug in the library code
pub const U_INTERNAL_PROGRAM_ERROR: UErrorCode = 5;
/// *< Unable to parse a message (message format)
pub const U_MESSAGE_PARSE_ERROR: UErrorCode = 6;
/// *< Memory allocation error
pub const U_MEMORY_ALLOCATION_ERROR: UErrorCode = 7;
/// *< Trying to access the index that is out of bounds
pub const U_INDEX_OUTOFBOUNDS_ERROR: UErrorCode = 8;
/// *< Equivalent to Java ParseException
pub const U_PARSE_ERROR: UErrorCode = 9;
/// *< Character conversion: Unmappable input sequence. In other APIs: Invalid character.
pub const U_INVALID_CHAR_FOUND: UErrorCode = 10;
/// *< Character conversion: Incomplete input sequence.
pub const U_TRUNCATED_CHAR_FOUND: UErrorCode = 11;
/// *< Character conversion: Illegal input sequence/combination of input units.
pub const U_ILLEGAL_CHAR_FOUND: UErrorCode = 12;
/// *< Conversion table file found, but corrupted
pub const U_INVALID_TABLE_FORMAT: UErrorCode = 13;
/// *< Conversion table file not found
pub const U_INVALID_TABLE_FILE: UErrorCode = 14;
/// *< A result would not fit in the supplied buffer
pub const U_BUFFER_OVERFLOW_ERROR: UErrorCode = 15;
/// *< Requested operation not supported in current context
pub const U_UNSUPPORTED_ERROR: UErrorCode = 16;
/// *< an operation is requested over a resource that does not support it
pub const U_RESOURCE_TYPE_MISMATCH: UErrorCode = 17;
/// *< ISO-2022 illegal escape sequence
pub const U_ILLEGAL_ESCAPE_SEQUENCE: UErrorCode = 18;
/// *< ISO-2022 unsupported escape sequence
pub const U_UNSUPPORTED_ESCAPE_SEQUENCE: UErrorCode = 19;
/// *< No space available for in-buffer expansion for Arabic shaping
pub const U_NO_SPACE_AVAILABLE: UErrorCode = 20;
/// *< Currently used only while setting variable top, but can be used generally
pub const U_CE_NOT_FOUND_ERROR: UErrorCode = 21;
/// *< User tried to set variable top to a primary that is longer than two bytes
pub const U_PRIMARY_TOO_LONG_ERROR: UErrorCode = 22;
/// *< ICU cannot construct a service from this state, as it is no longer supported
pub const U_STATE_TOO_OLD_ERROR: UErrorCode = 23;
/// *< There are too many aliases in the path to the requested resource.
/// It is very possible that a circular alias definition has occurred
pub const U_TOO_MANY_ALIASES_ERROR: UErrorCode = 24;
/// *< UEnumeration out of sync with underlying collection
pub const U_ENUM_OUT_OF_SYNC_ERROR: UErrorCode = 25;
/// *< Unable to convert a UChar* string to char* with the invariant converter.
pub const U_INVARIANT_CONVERSION_ERROR: UErrorCode = 26;
/// *< Requested operation can not be completed with ICU in its current state
pub const U_INVALID_STATE_ERROR: UErrorCode = 27;
/// *< Collator version is not compatible with the base version
pub const U_COLLATOR_VERSION_MISMATCH: UErrorCode = 28;
/// *< Collator is options only and no base is specified
pub const U_USELESS_COLLATOR_ERROR: UErrorCode = 29;
/// *< Attempt to modify read-only or constant data.
pub const U_NO_WRITE_PERMISSION: UErrorCode = 30;
/// *
/// The input is impractically long for an operation.
/// It is rejected because it may lead to problems such as excessive
/// processing time, stack depth, or heap memory requirements.
///
/// @stable ICU 68
pub const U_INPUT_TOO_LONG_ERROR: UErrorCode = 31;
/// *
/// One more than the highest standard error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_STANDARD_ERROR_LIMIT: UErrorCode = 32;
/// Error codes in the range 0x10000 0x10100 are reserved for Transliterator.
/// *< Missing '$' or duplicate variable name
pub const U_BAD_VARIABLE_DEFINITION: UErrorCode = 0x10000;
/// *< Start of Transliterator errors
pub const U_PARSE_ERROR_START: UErrorCode = 0x10000;
/// *< Elements of a rule are misplaced
pub const U_MALFORMED_RULE: UErrorCode = 65537;
/// *< A UnicodeSet pattern is invalid
pub const U_MALFORMED_SET: UErrorCode = 65538;
/// *< UNUSED as of ICU 2.4
pub const U_MALFORMED_SYMBOL_REFERENCE: UErrorCode = 65539;
/// *< A Unicode escape pattern is invalid
pub const U_MALFORMED_UNICODE_ESCAPE: UErrorCode = 65540;
/// *< A variable definition is invalid
pub const U_MALFORMED_VARIABLE_DEFINITION: UErrorCode = 65541;
/// *< A variable reference is invalid
pub const U_MALFORMED_VARIABLE_REFERENCE: UErrorCode = 65542;
/// *< UNUSED as of ICU 2.4
pub const U_MISMATCHED_SEGMENT_DELIMITERS: UErrorCode = 65543;
/// *< A start anchor appears at an illegal position
pub const U_MISPLACED_ANCHOR_START: UErrorCode = 65544;
/// *< A cursor offset occurs at an illegal position
pub const U_MISPLACED_CURSOR_OFFSET: UErrorCode = 65545;
/// *< A quantifier appears after a segment close delimiter
pub const U_MISPLACED_QUANTIFIER: UErrorCode = 65546;
/// *< A rule contains no operator
pub const U_MISSING_OPERATOR: UErrorCode = 65547;
/// *< UNUSED as of ICU 2.4
pub const U_MISSING_SEGMENT_CLOSE: UErrorCode = 65548;
/// *< More than one ante context
pub const U_MULTIPLE_ANTE_CONTEXTS: UErrorCode = 65549;
/// *< More than one cursor
pub const U_MULTIPLE_CURSORS: UErrorCode = 65550;
/// *< More than one post context
pub const U_MULTIPLE_POST_CONTEXTS: UErrorCode = 65551;
/// *< A dangling backslash
pub const U_TRAILING_BACKSLASH: UErrorCode = 65552;
/// *< A segment reference does not correspond to a defined segment
pub const U_UNDEFINED_SEGMENT_REFERENCE: UErrorCode = 65553;
/// *< A variable reference does not correspond to a defined variable
pub const U_UNDEFINED_VARIABLE: UErrorCode = 65554;
/// *< A special character was not quoted or escaped
pub const U_UNQUOTED_SPECIAL: UErrorCode = 65555;
/// *< A closing single quote is missing
pub const U_UNTERMINATED_QUOTE: UErrorCode = 65556;
/// *< A rule is hidden by an earlier more general rule
pub const U_RULE_MASK_ERROR: UErrorCode = 65557;
/// *< A compound filter is in an invalid location
pub const U_MISPLACED_COMPOUND_FILTER: UErrorCode = 65558;
/// *< More than one compound filter
pub const U_MULTIPLE_COMPOUND_FILTERS: UErrorCode = 65559;
/// *< A "::id" rule was passed to the RuleBasedTransliterator parser
pub const U_INVALID_RBT_SYNTAX: UErrorCode = 65560;
/// *< UNUSED as of ICU 2.4
pub const U_INVALID_PROPERTY_PATTERN: UErrorCode = 65561;
/// *< A 'use' pragma is invalid
pub const U_MALFORMED_PRAGMA: UErrorCode = 65562;
/// *< A closing ')' is missing
pub const U_UNCLOSED_SEGMENT: UErrorCode = 65563;
/// *< UNUSED as of ICU 2.4
pub const U_ILLEGAL_CHAR_IN_SEGMENT: UErrorCode = 65564;
/// *< Too many stand-ins generated for the given variable range
pub const U_VARIABLE_RANGE_EXHAUSTED: UErrorCode = 65565;
/// *< The variable range overlaps characters used in rules
pub const U_VARIABLE_RANGE_OVERLAP: UErrorCode = 65566;
/// *< A special character is outside its allowed context
pub const U_ILLEGAL_CHARACTER: UErrorCode = 65567;
/// *< Internal transliterator system error
pub const U_INTERNAL_TRANSLITERATOR_ERROR: UErrorCode = 65568;
/// *< A "::id" rule specifies an unknown transliterator
pub const U_INVALID_ID: UErrorCode = 65569;
/// *< A "&fn()" rule specifies an unknown transliterator
pub const U_INVALID_FUNCTION: UErrorCode = 65570;
/// *
/// One more than the highest normal Transliterator error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_PARSE_ERROR_LIMIT: UErrorCode = 65571;
/// Error codes in the range 0x10100 0x10200 are reserved for the formatting API.
/// *< Syntax error in format pattern
pub const U_UNEXPECTED_TOKEN: UErrorCode = 0x10100;
/// *< Start of format library errors
pub const U_FMT_PARSE_ERROR_START: UErrorCode = 0x10100;
/// *< More than one decimal separator in number pattern
pub const U_MULTIPLE_DECIMAL_SEPARATORS: UErrorCode = 65793;
/// *< Typo: kept for backward compatibility. Use U_MULTIPLE_DECIMAL_SEPARATORS
pub const U_MULTIPLE_DECIMAL_SEPERATORS: UErrorCode = U_MULTIPLE_DECIMAL_SEPARATORS;
/// *< More than one exponent symbol in number pattern
pub const U_MULTIPLE_EXPONENTIAL_SYMBOLS: UErrorCode = U_MULTIPLE_DECIMAL_SEPERATORS + 1;
/// *< Grouping symbol in exponent pattern
pub const U_MALFORMED_EXPONENTIAL_PATTERN: UErrorCode = U_MULTIPLE_EXPONENTIAL_SYMBOLS + 1;
/// *< More than one percent symbol in number pattern
pub const U_MULTIPLE_PERCENT_SYMBOLS: UErrorCode = U_MALFORMED_EXPONENTIAL_PATTERN + 1;
/// *< More than one permill symbol in number pattern
pub const U_MULTIPLE_PERMILL_SYMBOLS: UErrorCode = U_MULTIPLE_PERCENT_SYMBOLS + 1;
/// *< More than one pad symbol in number pattern
pub const U_MULTIPLE_PAD_SPECIFIERS: UErrorCode = U_MULTIPLE_PERMILL_SYMBOLS + 1;
/// *< Syntax error in format pattern
pub const U_PATTERN_SYNTAX_ERROR: UErrorCode = U_MULTIPLE_PAD_SPECIFIERS + 1;
/// *< Pad symbol misplaced in number pattern
pub const U_ILLEGAL_PAD_POSITION: UErrorCode = U_PATTERN_SYNTAX_ERROR + 1;
/// *< Braces do not match in message pattern
pub const U_UNMATCHED_BRACES: UErrorCode = U_ILLEGAL_PAD_POSITION + 1;
/// *< UNUSED as of ICU 2.4
pub const U_UNSUPPORTED_PROPERTY: UErrorCode = U_UNMATCHED_BRACES + 1;
/// *< UNUSED as of ICU 2.4
pub const U_UNSUPPORTED_ATTRIBUTE: UErrorCode = U_UNSUPPORTED_PROPERTY + 1;
/// *< Argument name and argument index mismatch in MessageFormat functions
pub const U_ARGUMENT_TYPE_MISMATCH: UErrorCode = U_UNSUPPORTED_ATTRIBUTE + 1;
/// *< Duplicate keyword in PluralFormat
pub const U_DUPLICATE_KEYWORD: UErrorCode = U_ARGUMENT_TYPE_MISMATCH + 1;
/// *< Undefined Plural keyword
pub const U_UNDEFINED_KEYWORD: UErrorCode = U_DUPLICATE_KEYWORD + 1;
/// *< Missing DEFAULT rule in plural rules
pub const U_DEFAULT_KEYWORD_MISSING: UErrorCode = U_UNDEFINED_KEYWORD + 1;
/// *< Decimal number syntax error
pub const U_DECIMAL_NUMBER_SYNTAX_ERROR: UErrorCode = U_DEFAULT_KEYWORD_MISSING + 1;
/// *< Cannot format a number exactly and rounding mode is ROUND_UNNECESSARY @stable ICU 4.8
pub const U_FORMAT_INEXACT_ERROR: UErrorCode = U_DECIMAL_NUMBER_SYNTAX_ERROR + 1;
/// *< The argument to a NumberFormatter helper method was out of bounds; the bounds are usually 0 to 999. @stable ICU 61
pub const U_NUMBER_ARG_OUTOFBOUNDS_ERROR: UErrorCode = U_FORMAT_INEXACT_ERROR + 1;
/// *< The number skeleton passed to C++ NumberFormatter or C UNumberFormatter was invalid or contained a syntax error. @stable ICU 62
pub const U_NUMBER_SKELETON_SYNTAX_ERROR: UErrorCode = U_NUMBER_ARG_OUTOFBOUNDS_ERROR + 1;
/// MessageFormat 2.0 errors
/// *< A variable is referred to but not bound by any definition @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_UNRESOLVED_VARIABLE_ERROR: UErrorCode = U_NUMBER_SKELETON_SYNTAX_ERROR + 1;
/// *< Includes all syntax errors @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_SYNTAX_ERROR: UErrorCode = U_MF_UNRESOLVED_VARIABLE_ERROR + 1;
/// *< An annotation refers to a function not defined by the standard or custom function registry @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_UNKNOWN_FUNCTION_ERROR: UErrorCode = U_MF_SYNTAX_ERROR + 1;
/// *< In a match-construct, one or more variants had a different number of keys from the number of selectors @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_VARIANT_KEY_MISMATCH_ERROR: UErrorCode = U_MF_UNKNOWN_FUNCTION_ERROR + 1;
/// *< Covers all runtime errors: for example, an internally inconsistent set of options. @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_FORMATTING_ERROR: UErrorCode = U_MF_VARIANT_KEY_MISMATCH_ERROR + 1;
/// *< In a match-construct, the variants do not cover all possible values @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_NONEXHAUSTIVE_PATTERN_ERROR: UErrorCode = U_MF_FORMATTING_ERROR + 1;
/// *< In an annotation, the same option name appears more than once @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_DUPLICATE_OPTION_NAME_ERROR: UErrorCode = U_MF_NONEXHAUSTIVE_PATTERN_ERROR + 1;
/// *< A selector function is applied to an operand of the wrong type @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_SELECTOR_ERROR: UErrorCode = U_MF_DUPLICATE_OPTION_NAME_ERROR + 1;
/// *< A selector expression evaluates to an unannotated operand. @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_MISSING_SELECTOR_ANNOTATION_ERROR: UErrorCode = U_MF_SELECTOR_ERROR + 1;
/// *< The same variable is declared in more than one .local or .input declaration. @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_DUPLICATE_DECLARATION_ERROR: UErrorCode = U_MF_MISSING_SELECTOR_ANNOTATION_ERROR + 1;
/// *< An operand provided to a function does not have the required form for that function @internal ICU 75 technology preview @deprecated This API is for technology preview only.
pub const U_MF_OPERAND_MISMATCH_ERROR: UErrorCode = U_MF_DUPLICATE_DECLARATION_ERROR + 1;
/// *< A message includes a variant with the same key list as another variant. @internal ICU 76 technology preview @deprecated This API is for technology preview only.
pub const U_MF_DUPLICATE_VARIANT_ERROR: UErrorCode = U_MF_OPERAND_MISMATCH_ERROR + 1;
/// *< An option value provided to a function does not have the required form for that option. @internal ICU 77 technology preview @deprecated This API is for technology preview only.
pub const U_MF_BAD_OPTION: UErrorCode = U_MF_DUPLICATE_VARIANT_ERROR + 1;
/// *
/// One more than the highest normal formatting API error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_FMT_PARSE_ERROR_LIMIT: UErrorCode = 0x10121;
/// Error codes in the range 0x10200 0x102ff are reserved for BreakIterator.
/// *< An internal error (bug) was detected.
pub const U_BRK_INTERNAL_ERROR: UErrorCode = 0x10200;
/// *< Start of codes indicating Break Iterator failures
pub const U_BRK_ERROR_START: UErrorCode = 0x10200;
/// *< Hex digits expected as part of a escaped char in a rule.
pub const U_BRK_HEX_DIGITS_EXPECTED: UErrorCode = 66049;
/// *< Missing ';' at the end of a RBBI rule.
pub const U_BRK_SEMICOLON_EXPECTED: UErrorCode = 66050;
/// *< Syntax error in RBBI rule.
pub const U_BRK_RULE_SYNTAX: UErrorCode = 66051;
/// *< UnicodeSet writing an RBBI rule missing a closing ']'.
pub const U_BRK_UNCLOSED_SET: UErrorCode = 66052;
/// *< Syntax error in RBBI rule assignment statement.
pub const U_BRK_ASSIGN_ERROR: UErrorCode = 66053;
/// *< RBBI rule $Variable redefined.
pub const U_BRK_VARIABLE_REDFINITION: UErrorCode = 66054;
/// *< Mis-matched parentheses in an RBBI rule.
pub const U_BRK_MISMATCHED_PAREN: UErrorCode = 66055;
/// *< Missing closing quote in an RBBI rule.
pub const U_BRK_NEW_LINE_IN_QUOTED_STRING: UErrorCode = 66056;
/// *< Use of an undefined $Variable in an RBBI rule.
pub const U_BRK_UNDEFINED_VARIABLE: UErrorCode = 66057;
/// *< Initialization failure.  Probable missing ICU Data.
pub const U_BRK_INIT_ERROR: UErrorCode = 66058;
/// *< Rule contains an empty Unicode Set.
pub const U_BRK_RULE_EMPTY_SET: UErrorCode = 66059;
/// *< !!option in RBBI rules not recognized.
pub const U_BRK_UNRECOGNIZED_OPTION: UErrorCode = 66060;
/// *< The {nnn} tag on a rule is malformed
pub const U_BRK_MALFORMED_RULE_TAG: UErrorCode = 66061;
/// *
/// One more than the highest normal BreakIterator error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_BRK_ERROR_LIMIT: UErrorCode = 66062;
/// Error codes in the range 0x10300-0x103ff are reserved for regular expression related errors.
/// *< An internal error (bug) was detected.
pub const U_REGEX_INTERNAL_ERROR: UErrorCode = 0x10300;
/// *< Start of codes indicating Regexp failures
pub const U_REGEX_ERROR_START: UErrorCode = 0x10300;
/// *< Syntax error in regexp pattern.
pub const U_REGEX_RULE_SYNTAX: UErrorCode = 66305;
/// *< RegexMatcher in invalid state for requested operation
pub const U_REGEX_INVALID_STATE: UErrorCode = 66306;
/// *< Unrecognized backslash escape sequence in pattern
pub const U_REGEX_BAD_ESCAPE_SEQUENCE: UErrorCode = 66307;
/// *< Incorrect Unicode property
pub const U_REGEX_PROPERTY_SYNTAX: UErrorCode = 66308;
/// *< Use of regexp feature that is not yet implemented.
pub const U_REGEX_UNIMPLEMENTED: UErrorCode = 66309;
/// *< Incorrectly nested parentheses in regexp pattern.
pub const U_REGEX_MISMATCHED_PAREN: UErrorCode = 66310;
/// *< Decimal number is too large.
pub const U_REGEX_NUMBER_TOO_BIG: UErrorCode = 66311;
/// *< Error in {min,max} interval
pub const U_REGEX_BAD_INTERVAL: UErrorCode = 66312;
/// *< In {min,max}, max is less than min.
pub const U_REGEX_MAX_LT_MIN: UErrorCode = 66313;
/// *< Back-reference to a non-existent capture group.
pub const U_REGEX_INVALID_BACK_REF: UErrorCode = 66314;
/// *< Invalid value for match mode flags.
pub const U_REGEX_INVALID_FLAG: UErrorCode = 66315;
/// *< Look-Behind pattern matches must have a bounded maximum length.
pub const U_REGEX_LOOK_BEHIND_LIMIT: UErrorCode = 66316;
/// *< Regexps cannot have UnicodeSets containing strings.
pub const U_REGEX_SET_CONTAINS_STRING: UErrorCode = 66317;
/// *< Octal character constants must be <= 0377. @deprecated ICU 54. This error cannot occur.
pub const U_REGEX_OCTAL_TOO_BIG: UErrorCode = 66318;
/// *< Missing closing bracket on a bracket expression.
pub const U_REGEX_MISSING_CLOSE_BRACKET: UErrorCode = U_REGEX_SET_CONTAINS_STRING + 2;
/// *< In a character range [x-y], x is greater than y.
pub const U_REGEX_INVALID_RANGE: UErrorCode = U_REGEX_MISSING_CLOSE_BRACKET + 1;
/// *< Regular expression backtrack stack overflow.
pub const U_REGEX_STACK_OVERFLOW: UErrorCode = U_REGEX_INVALID_RANGE + 1;
/// *< Maximum allowed match time exceeded
pub const U_REGEX_TIME_OUT: UErrorCode = U_REGEX_STACK_OVERFLOW + 1;
/// *< Matching operation aborted by user callback fn.
pub const U_REGEX_STOPPED_BY_CALLER: UErrorCode = U_REGEX_TIME_OUT + 1;
/// *< Pattern exceeds limits on size or complexity. @stable ICU 55
pub const U_REGEX_PATTERN_TOO_BIG: UErrorCode = U_REGEX_STOPPED_BY_CALLER + 1;
/// *< Invalid capture group name. @stable ICU 55
pub const U_REGEX_INVALID_CAPTURE_GROUP_NAME: UErrorCode = U_REGEX_PATTERN_TOO_BIG + 1;
/// *
/// One more than the highest normal regular expression error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_REGEX_ERROR_LIMIT: UErrorCode = U_REGEX_STOPPED_BY_CALLER + 3;
/// Error codes in the range 0x10400-0x104ff are reserved for IDNA related error codes.
pub const U_IDNA_PROHIBITED_ERROR: UErrorCode = 0x10400;
pub const U_IDNA_ERROR_START: UErrorCode = 0x10400;
pub const U_IDNA_UNASSIGNED_ERROR: UErrorCode = 66561;
pub const U_IDNA_CHECK_BIDI_ERROR: UErrorCode = 66562;
pub const U_IDNA_STD3_ASCII_RULES_ERROR: UErrorCode = 66563;
pub const U_IDNA_ACE_PREFIX_ERROR: UErrorCode = 66564;
pub const U_IDNA_VERIFICATION_ERROR: UErrorCode = 66565;
pub const U_IDNA_LABEL_TOO_LONG_ERROR: UErrorCode = 66566;
pub const U_IDNA_ZERO_LENGTH_LABEL_ERROR: UErrorCode = 66567;
pub const U_IDNA_DOMAIN_NAME_TOO_LONG_ERROR: UErrorCode = 66568;
/// *
/// One more than the highest normal IDNA error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_IDNA_ERROR_LIMIT: UErrorCode = 66569;
/// Aliases for StringPrep
pub const U_STRINGPREP_PROHIBITED_ERROR: UErrorCode = U_IDNA_PROHIBITED_ERROR;
pub const U_STRINGPREP_UNASSIGNED_ERROR: UErrorCode = U_IDNA_UNASSIGNED_ERROR;
pub const U_STRINGPREP_CHECK_BIDI_ERROR: UErrorCode = U_IDNA_CHECK_BIDI_ERROR;
/// Error codes in the range 0x10500-0x105ff are reserved for Plugin related error codes.
/// *< Start of codes indicating plugin failures
pub const U_PLUGIN_ERROR_START: UErrorCode = 0x10500;
/// *< The plugin's level is too high to be loaded right now.
pub const U_PLUGIN_TOO_HIGH: UErrorCode = 0x10500;
/// *< The plugin didn't call uplug_setPlugLevel in response to a QUERY
pub const U_PLUGIN_DIDNT_SET_LEVEL: UErrorCode = 66817;
/// *
/// One more than the highest normal plug-in error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_PLUGIN_ERROR_LIMIT: UErrorCode = 66818;
/// *
/// One more than the highest normal error code.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const U_ERROR_LIMIT: UErrorCode = U_PLUGIN_ERROR_LIMIT;

// Use the following to determine if an UErrorCode represents */
// operational success or failure.

/// *
/// Does the error code indicate success?
/// @stable ICU 2.0
#[inline]
pub unsafe fn u_success(code: UErrorCode) -> i8 { (code <= U_ZERO_ERROR) as i8 }

/// *
/// Does the error code indicate a failure?
/// @stable ICU 2.0
#[inline]
pub unsafe fn u_failure(code: UErrorCode) -> i8 { (code > U_ZERO_ERROR) as i8 }
