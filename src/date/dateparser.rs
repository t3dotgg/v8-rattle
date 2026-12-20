// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/date/dateparser-inl.h, src/date/dateparser.cc, src/date/dateparser.h

use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::kMaxInt;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::strings::char_predicates::{AsciiAlphaToLower, IsDecimalDigit, IsWhiteSpace, IsWhiteSpaceOrLineTerminator};

impl DateParser {
    // Include the non-inl header before the rest of the headers.

    /// Parse the string as a date. If parsing succeeds, return true after
    /// filling out the output array as follows (all integers are Smis):
    /// [0]: year
    /// [1]: month (0 = Jan, 1 = Feb, ...)
    /// [2]: day
    /// [3]: hour
    /// [4]: minute
    /// [5]: second
    /// [6]: millisecond
    /// [7]: UTC offset in seconds, or null value if no timezone specified
    /// If parsing fails, return false (content of output array is not defined).
    pub unsafe fn Parse_const_u8(isolate: *mut Isolate, str_: base_Vector_d161b<u8>, out: *mut f64) -> bool {
        let mut in_ = DateParser_InputReader::<u8>::new(str_);
        let mut scanner = DateParser_DateStringTokenizer::<u8>::new(&raw mut in_);
        let mut tz = DateParser_TimeZoneComposer::new();
        let mut time = DateParser_TimeComposer::new();
        let mut day = DateParser_DayComposer::new();
        // Specification:
        // Accept ES5 ISO 8601 date-time-strings or legacy dates compatible
        // with Safari.
        // ES5 ISO 8601 dates:
        //   [('-'|'+')yy]yyyy[-MM[-DD]][THH:mm[:ss[.sss]][Z|(+|-)hh:mm]]
        //   where yyyy is in the range 0000..9999 and
        //         +/-yyyyyy is in the range -999999..+999999 -
        //           but -000000 is invalid (year zero must be positive),
        //         MM is in the range 01..12,
        //         DD is in the range 01..31,
        //         MM and DD defaults to 01 if missing,,
        //         HH is generally in the range 00..23, but can be 24 if mm, ss
        //           and sss are zero (or missing), representing midnight at the
        //           end of a day,
        //         mm and ss are in the range 00..59,
        //         sss is in the range 000..999,
        //         hh is in the range 00..23,
        //         mm, ss, and sss default to 00 if missing, and
        //         timezone defaults to Z if missing
        //           (following Safari, ISO actually demands local time).
        //  Extensions:
        //   We also allow sss to have more or less than three digits (but at
        //   least one).
        //   We allow hh:mm to be specified as hhmm.
        // Legacy dates:
        //  Any unrecognized word before the first number is ignored.
        //  Parenthesized text is ignored.
        //  An unsigned number followed by ':' is a time value, and is
        //  added to the TimeComposer. A number followed by '::' adds a second
        //  zero as well. A number followed by '.' is also a time and must be
        //  followed by milliseconds.
        //  Any other number is a date component and is added to DayComposer.
        //  A month name (or really: any word having the same first three letters
        //  as a month name) is recorded as a named month in the Day composer.
        //  A word recognizable as a time-zone is recorded as such, as is
        //  '(+|-)(hhmm|hh:)'.
        //  Legacy dates don't allow extra signs ('+' or '-') or umatched ')'
        //  after a number has been read (before the first number, any garbage
        //  is allowed).
        // Intersection of the two:
        //  A string that matches both formats (e.g. 1970-01-01) will be
        //  parsed as an ES5 date-time string - which means it will default
        //  to UTC time-zone. That's unavoidable if following the ES5
        //  specification.
        //  After a valid "T" has been read while scanning an ES5 datetime string,
        //  the input can no longer be a valid legacy date, since the "T" is a
        //  garbage string after a number has been read.

        // First try getting as far as possible with as ES5 Date Time String.
        let mut next_unhandled_token =
            Self::ParseES5DateTime_const_u8(&raw mut scanner, &raw mut day, &raw mut time, &raw mut tz);
        if DateParser_DateToken::IsInvalid(&raw mut next_unhandled_token) {
            return false;
        }
        let mut has_read_number = !DateParser_DayComposer::IsEmpty(&raw const day);
        // If there's anything left, continue with the legacy parser.
        let mut legacy_parser = false;
        let mut token = next_unhandled_token;
        while !DateParser_DateToken::IsEndOfInput(&raw mut token) {
            if DateParser_DateToken::IsNumber(&raw mut token) {
                legacy_parser = true;
                has_read_number = true;
                let mut n = DateParser_DateToken::number(&raw mut token);
                if DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(&raw mut scanner, b':' as i8) {
                    if DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(&raw mut scanner, b':' as i8)
                    {
                        // n + "::"
                        if !DateParser_TimeComposer::IsEmpty(&raw const time) {
                            return false;
                        }
                        DateParser_TimeComposer::Add(&raw mut time, n);
                        DateParser_TimeComposer::Add(&raw mut time, 0);
                    } else {
                        // n + ":"
                        if !DateParser_TimeComposer::Add(&raw mut time, n) {
                            return false;
                        }
                        if DateParser_DateToken::IsSymbol_i8(
                            &mut DateParser_DateStringTokenizer::<u8>::Peek(&raw mut scanner),
                            b'.' as i8,
                        ) {
                            DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(&raw mut scanner);
                        }
                    }
                } else if DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(
                    &raw mut scanner,
                    b'.' as i8,
                ) && DateParser_TimeComposer::IsExpecting(&raw const time, n)
                {
                    DateParser_TimeComposer::Add(&raw mut time, n);
                    if !DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(
                        &raw mut scanner,
                    )) {
                        return false;
                    }
                    let ms = Self::ReadMilliseconds(DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(
                        &raw mut scanner,
                    ));
                    if ms < 0 {
                        return false;
                    }
                    DateParser_TimeComposer::AddFinal(&raw mut time, ms);
                } else if tz.IsExpecting(n) {
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, n);
                } else if DateParser_TimeComposer::IsExpecting(&raw const time, n) {
                    DateParser_TimeComposer::AddFinal(&raw mut time, n);
                    // Require end, white space, "Z", "+" or "-" immediately after
                    // finalizing time.
                    let mut peek = DateParser_DateStringTokenizer::<u8>::Peek(&raw mut scanner);
                    if !DateParser_DateToken::IsEndOfInput(&raw mut peek)
                        && !DateParser_DateToken::IsWhiteSpace(&raw mut peek)
                        && !DateParser_DateToken::IsKeywordZ(&raw mut peek)
                        && !DateParser_DateToken::IsAsciiSign(&raw mut peek)
                    {
                        return false;
                    }
                } else {
                    if !DateParser_DayComposer::Add(&raw mut day, n) {
                        return false;
                    }
                    DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(&raw mut scanner, b'-' as i8);
                }
            } else if DateParser_DateToken::IsKeyword(&raw mut token) {
                legacy_parser = true;
                // Parse a "word" (sequence of chars. >= 'A').
                let type_ = DateParser_DateToken::keyword_type(&raw mut token);
                let value = DateParser_DateToken::keyword_value(&raw mut token);
                if type_ == Self::AM_PM && !DateParser_TimeComposer::IsEmpty(&raw const time) {
                    DateParser_TimeComposer::SetHourOffset(&raw mut time, value);
                } else if type_ == Self::MONTH_NAME {
                    DateParser_DayComposer::SetNamedMonth(&raw mut day, value);
                    DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(&raw mut scanner, b'-' as i8);
                } else if type_ == Self::TIME_ZONE_NAME && has_read_number {
                    DateParser_TimeZoneComposer::Set(&raw mut tz, value);
                } else {
                    // Garbage words are illegal if a number has been read.
                    if has_read_number {
                        return false;
                    }
                    // The first number has to be separated from garbage words by
                    // whitespace or other separators.
                    if DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(&raw mut scanner))
                    {
                        return false;
                    }
                }
            } else if DateParser_DateToken::IsAsciiSign(&raw mut token)
                && (tz.IsUTC() || !DateParser_TimeComposer::IsEmpty(&raw const time))
            {
                legacy_parser = true;
                // Parse UTC offset (only after UTC or time).
                DateParser_TimeZoneComposer::SetSign(&raw mut tz, DateParser_DateToken::ascii_sign(&raw mut token));
                // The following number may be empty.
                let mut n: i32 = 0;
                let mut length: i32 = 0;
                if DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(&raw mut scanner)) {
                    let mut next_token = DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(&raw mut scanner);
                    length = DateParser_DateToken::length(&raw mut next_token);
                    n = DateParser_DateToken::number(&raw mut next_token);
                }
                has_read_number = true;
                if DateParser_DateToken::IsSymbol_i8(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(&raw mut scanner),
                    b':' as i8,
                ) {
                    DateParser_TimeZoneComposer::SetAbsoluteHour(&raw mut tz, n);
                    // TODO(littledan): Use minutes as part of timezone?
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, Self::kNone);
                } else if length == 2 || length == 1 {
                    // Handle time zones like GMT-8
                    DateParser_TimeZoneComposer::SetAbsoluteHour(&raw mut tz, n);
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, 0);
                } else if length == 4 || length == 3 {
                    // Looks like the hhmm format
                    DateParser_TimeZoneComposer::SetAbsoluteHour(&raw mut tz, n / 100);
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, n % 100);
                } else {
                    // No need to accept time zones like GMT-12345
                    return false;
                }
            } else if (DateParser_DateToken::IsAsciiSign(&raw mut token)
                || DateParser_DateToken::IsSymbol_i8(&raw mut token, b')' as i8))
                && has_read_number
            {
                // Extra sign or ')' is illegal if a number has been read.
                return false;
            } else {
                // Ignore other characters and whitespace.
            }
            token = DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(&raw mut scanner);
        }
        let success = DateParser_DayComposer::Write(&raw mut day, out)
            && DateParser_TimeComposer::Write(&raw mut time, out)
            && DateParser_TimeZoneComposer::Write(&raw mut tz, out);
        if legacy_parser && success {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLegacyDateParser);
        }
        success
    }

    pub unsafe fn Parse_const_u16(isolate: *mut Isolate, str_: base_Vector_d161b<u16>, out: *mut f64) -> bool {
        let mut in_ = DateParser_InputReader::<u16>::new_Vector_const_u16(str_);
        let mut scanner = DateParser_DateStringTokenizer::<u16>::new_InputReader_const_u16_ptr(&raw mut in_);
        let mut tz = DateParser_TimeZoneComposer::new();
        let mut time = DateParser_TimeComposer::new();
        let mut day = DateParser_DayComposer::new();
        // Specification:
        // Accept ES5 ISO 8601 date-time-strings or legacy dates compatible
        // with Safari.
        // ES5 ISO 8601 dates:
        //   [('-'|'+')yy]yyyy[-MM[-DD]][THH:mm[:ss[.sss]][Z|(+|-)hh:mm]]
        //   where yyyy is in the range 0000..9999 and
        //         +/-yyyyyy is in the range -999999..+999999 -
        //           but -000000 is invalid (year zero must be positive),
        //         MM is in the range 01..12,
        //         DD is in the range 01..31,
        //         MM and DD defaults to 01 if missing,,
        //         HH is generally in the range 00..23, but can be 24 if mm, ss
        //           and sss are zero (or missing), representing midnight at the
        //           end of a day,
        //         mm and ss are in the range 00..59,
        //         sss is in the range 000..999,
        //         hh is in the range 00..23,
        //         mm, ss, and sss default to 00 if missing, and
        //         timezone defaults to Z if missing
        //           (following Safari, ISO actually demands local time).
        //  Extensions:
        //   We also allow sss to have more or less than three digits (but at
        //   least one).
        //   We allow hh:mm to be specified as hhmm.
        // Legacy dates:
        //  Any unrecognized word before the first number is ignored.
        //  Parenthesized text is ignored.
        //  An unsigned number followed by ':' is a time value, and is
        //  added to the TimeComposer. A number followed by '::' adds a second
        //  zero as well. A number followed by '.' is also a time and must be
        //  followed by milliseconds.
        //  Any other number is a date component and is added to DayComposer.
        //  A month name (or really: any word having the same first three letters
        //  as a month name) is recorded as a named month in the Day composer.
        //  A word recognizable as a time-zone is recorded as such, as is
        //  '(+|-)(hhmm|hh:)'.
        //  Legacy dates don't allow extra signs ('+' or '-') or umatched ')'
        //  after a number has been read (before the first number, any garbage
        //  is allowed).
        // Intersection of the two:
        //  A string that matches both formats (e.g. 1970-01-01) will be
        //  parsed as an ES5 date-time string - which means it will default
        //  to UTC time-zone. That's unavoidable if following the ES5
        //  specification.
        //  After a valid "T" has been read while scanning an ES5 datetime string,
        //  the input can no longer be a valid legacy date, since the "T" is a
        //  garbage string after a number has been read.

        // First try getting as far as possible with as ES5 Date Time String.
        let mut next_unhandled_token =
            Self::ParseES5DateTime_const_u16(&raw mut scanner, &raw mut day, &raw mut time, &raw mut tz);
        if DateParser_DateToken::IsInvalid(&raw mut next_unhandled_token) {
            return false;
        }
        let mut has_read_number = !DateParser_DayComposer::IsEmpty(&raw const day);
        // If there's anything left, continue with the legacy parser.
        let mut legacy_parser = false;
        let mut token = next_unhandled_token;
        while !DateParser_DateToken::IsEndOfInput(&raw mut token) {
            if DateParser_DateToken::IsNumber(&raw mut token) {
                legacy_parser = true;
                has_read_number = true;
                let mut n = DateParser_DateToken::number(&raw mut token);
                if DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(&raw mut scanner, b':' as i8) {
                    if DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(&raw mut scanner, b':' as i8)
                    {
                        // n + "::"
                        if !DateParser_TimeComposer::IsEmpty(&raw const time) {
                            return false;
                        }
                        DateParser_TimeComposer::Add(&raw mut time, n);
                        DateParser_TimeComposer::Add(&raw mut time, 0);
                    } else {
                        // n + ":"
                        if !DateParser_TimeComposer::Add(&raw mut time, n) {
                            return false;
                        }
                        if DateParser_DateToken::IsSymbol_i8(
                            &mut DateParser_DateStringTokenizer::<u16>::Peek(&raw mut scanner),
                            b'.' as i8,
                        ) {
                            DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(&raw mut scanner);
                        }
                    }
                } else if DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(
                    &raw mut scanner,
                    b'.' as i8,
                ) && DateParser_TimeComposer::IsExpecting(&raw const time, n)
                {
                    DateParser_TimeComposer::Add(&raw mut time, n);
                    if !DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(
                        &raw mut scanner,
                    )) {
                        return false;
                    }
                    let ms = Self::ReadMilliseconds(DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(
                        &raw mut scanner,
                    ));
                    if ms < 0 {
                        return false;
                    }
                    DateParser_TimeComposer::AddFinal(&raw mut time, ms);
                } else if tz.IsExpecting(n) {
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, n);
                } else if DateParser_TimeComposer::IsExpecting(&raw const time, n) {
                    DateParser_TimeComposer::AddFinal(&raw mut time, n);
                    // Require end, white space, "Z", "+" or "-" immediately after
                    // finalizing time.
                    let mut peek = DateParser_DateStringTokenizer::<u16>::Peek(&raw mut scanner);
                    if !DateParser_DateToken::IsEndOfInput(&raw mut peek)
                        && !DateParser_DateToken::IsWhiteSpace(&raw mut peek)
                        && !DateParser_DateToken::IsKeywordZ(&raw mut peek)
                        && !DateParser_DateToken::IsAsciiSign(&raw mut peek)
                    {
                        return false;
                    }
                } else {
                    if !DateParser_DayComposer::Add(&raw mut day, n) {
                        return false;
                    }
                    DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(&raw mut scanner, b'-' as i8);
                }
            } else if DateParser_DateToken::IsKeyword(&raw mut token) {
                legacy_parser = true;
                // Parse a "word" (sequence of chars. >= 'A').
                let type_ = DateParser_DateToken::keyword_type(&raw mut token);
                let value = DateParser_DateToken::keyword_value(&raw mut token);
                if type_ == Self::AM_PM && !DateParser_TimeComposer::IsEmpty(&raw const time) {
                    DateParser_TimeComposer::SetHourOffset(&raw mut time, value);
                } else if type_ == Self::MONTH_NAME {
                    DateParser_DayComposer::SetNamedMonth(&raw mut day, value);
                    DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(&raw mut scanner, b'-' as i8);
                } else if type_ == Self::TIME_ZONE_NAME && has_read_number {
                    DateParser_TimeZoneComposer::Set(&raw mut tz, value);
                } else {
                    // Garbage words are illegal if a number has been read.
                    if has_read_number {
                        return false;
                    }
                    // The first number has to be separated from garbage words by
                    // whitespace or other separators.
                    if DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(
                        &raw mut scanner,
                    )) {
                        return false;
                    }
                }
            } else if DateParser_DateToken::IsAsciiSign(&raw mut token)
                && (tz.IsUTC() || !DateParser_TimeComposer::IsEmpty(&raw const time))
            {
                legacy_parser = true;
                // Parse UTC offset (only after UTC or time).
                DateParser_TimeZoneComposer::SetSign(&raw mut tz, DateParser_DateToken::ascii_sign(&raw mut token));
                // The following number may be empty.
                let mut n: i32 = 0;
                let mut length: i32 = 0;
                if DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(&raw mut scanner)) {
                    let mut next_token = DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(&raw mut scanner);
                    length = DateParser_DateToken::length(&raw mut next_token);
                    n = DateParser_DateToken::number(&raw mut next_token);
                }
                has_read_number = true;
                if DateParser_DateToken::IsSymbol_i8(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(&raw mut scanner),
                    b':' as i8,
                ) {
                    DateParser_TimeZoneComposer::SetAbsoluteHour(&raw mut tz, n);
                    // TODO(littledan): Use minutes as part of timezone?
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, Self::kNone);
                } else if length == 2 || length == 1 {
                    // Handle time zones like GMT-8
                    DateParser_TimeZoneComposer::SetAbsoluteHour(&raw mut tz, n);
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, 0);
                } else if length == 4 || length == 3 {
                    // Looks like the hhmm format
                    DateParser_TimeZoneComposer::SetAbsoluteHour(&raw mut tz, n / 100);
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(&raw mut tz, n % 100);
                } else {
                    // No need to accept time zones like GMT-12345
                    return false;
                }
            } else if (DateParser_DateToken::IsAsciiSign(&raw mut token)
                || DateParser_DateToken::IsSymbol_i8(&raw mut token, b')' as i8))
                && has_read_number
            {
                // Extra sign or ')' is illegal if a number has been read.
                return false;
            } else {
                // Ignore other characters and whitespace.
            }
            token = DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(&raw mut scanner);
        }
        let success = DateParser_DayComposer::Write(&raw mut day, out)
            && DateParser_TimeComposer::Write(&raw mut time, out)
            && DateParser_TimeZoneComposer::Write(&raw mut tz, out);
        if legacy_parser && success {
            Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kLegacyDateParser);
        }
        success
    }
}

impl DateParser_DateStringTokenizer<u8> {
    pub unsafe fn internal_Scan_5e4b1(this: *mut Self) -> DateParser_DateToken {
        let pre_pos = DateParser_InputReader::<u8>::position((*this).in_);
        if DateParser_InputReader::<u8>::IsEnd((*this).in_) {
            return DateParser_DateToken::EndOfInput();
        }
        if DateParser_InputReader::<u8>::IsAsciiDigit((*this).in_) {
            let n = DateParser_InputReader::<u8>::internal_ReadUnsignedNumeral_2a77c((*this).in_);
            let length = DateParser_InputReader::<u8>::position((*this).in_).wrapping_sub(pre_pos);
            return DateParser_DateToken::Number(n, length);
        }
        if DateParser_InputReader::<u8>::internal_Skip_u32_d5ffc((*this).in_, b':' as u32) {
            return DateParser_DateToken::Symbol(b':' as i8);
        }
        if DateParser_InputReader::<u8>::internal_Skip_u32_d5ffc((*this).in_, b'-' as u32) {
            return DateParser_DateToken::Symbol(b'-' as i8);
        }
        if DateParser_InputReader::<u8>::internal_Skip_u32_d5ffc((*this).in_, b'+' as u32) {
            return DateParser_DateToken::Symbol(b'+' as i8);
        }
        if DateParser_InputReader::<u8>::internal_Skip_u32_d5ffc((*this).in_, b'.' as u32) {
            return DateParser_DateToken::Symbol(b'.' as i8);
        }
        if DateParser_InputReader::<u8>::internal_Skip_u32_d5ffc((*this).in_, b')' as u32) {
            return DateParser_DateToken::Symbol(b')' as i8);
        }
        if DateParser_InputReader::<u8>::IsAsciiAlphaOrAbove((*this).in_)
            && !DateParser_InputReader::<u8>::IsWhiteSpaceChar((*this).in_)
        {
            let mut buffer: [u32; 3] = [0, 0, 0];
            let length = DateParser_InputReader::<u8>::internal_ReadWord_u32_ptr_i32_684ad(
                (*this).in_,
                &raw mut buffer as *mut u32,
                3,
            );
            let index = DateParser_KeywordTable::Lookup(&raw mut buffer as *const u32, length);
            return DateParser_DateToken::Keyword(
                DateParser_KeywordTable::GetType(index),
                DateParser_KeywordTable::GetValue(index),
                length,
            );
        }
        if DateParser_InputReader::<u8>::internal_SkipWhiteSpace_0a0fa((*this).in_) {
            return DateParser_DateToken::WhiteSpace(
                DateParser_InputReader::<u8>::position((*this).in_).wrapping_sub(pre_pos),
            );
        }
        if DateParser_InputReader::<u8>::internal_SkipParentheses_657ff((*this).in_) {
            return DateParser_DateToken::Unknown();
        }
        DateParser_InputReader::<u8>::internal_Next_d1338((*this).in_);
        DateParser_DateToken::Unknown()
    }

    #[inline]
    pub unsafe fn new(in_: *mut DateParser_InputReader<u8>) -> Self {
        let mut this = Self { in_, next_: rt::room!(DateParser_DateToken) };
        this.next_ = Self::internal_Scan_5e4b1(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn internal_Next_a3f02(this: *mut Self) -> DateParser_DateToken {
        let result = (*this).next_;
        (*this).next_ = Self::internal_Scan_5e4b1(this);
        result
    }

    #[inline]
    pub unsafe fn internal_SkipSymbol_i8_93d1a(this: *mut Self, symbol: i8) -> bool {
        if DateParser_DateToken::IsSymbol_i8(&raw mut (*this).next_, symbol) {
            (*this).next_ = Self::internal_Scan_5e4b1(this);
            return true;
        }
        false
    }
}

impl DateParser_DateStringTokenizer<u16> {
    pub unsafe fn internal_Scan_2e93a(this: *mut Self) -> DateParser_DateToken {
        let pre_pos = DateParser_InputReader::<u16>::position((*this).in_);
        if DateParser_InputReader::<u16>::IsEnd((*this).in_) {
            return DateParser_DateToken::EndOfInput();
        }
        if DateParser_InputReader::<u16>::IsAsciiDigit((*this).in_) {
            let n = DateParser_InputReader::<u16>::internal_ReadUnsignedNumeral_3d27c((*this).in_);
            let length = DateParser_InputReader::<u16>::position((*this).in_).wrapping_sub(pre_pos);
            return DateParser_DateToken::Number(n, length);
        }
        if DateParser_InputReader::<u16>::internal_Skip_u32_8f18d((*this).in_, b':' as u32) {
            return DateParser_DateToken::Symbol(b':' as i8);
        }
        if DateParser_InputReader::<u16>::internal_Skip_u32_8f18d((*this).in_, b'-' as u32) {
            return DateParser_DateToken::Symbol(b'-' as i8);
        }
        if DateParser_InputReader::<u16>::internal_Skip_u32_8f18d((*this).in_, b'+' as u32) {
            return DateParser_DateToken::Symbol(b'+' as i8);
        }
        if DateParser_InputReader::<u16>::internal_Skip_u32_8f18d((*this).in_, b'.' as u32) {
            return DateParser_DateToken::Symbol(b'.' as i8);
        }
        if DateParser_InputReader::<u16>::internal_Skip_u32_8f18d((*this).in_, b')' as u32) {
            return DateParser_DateToken::Symbol(b')' as i8);
        }
        if DateParser_InputReader::<u16>::IsAsciiAlphaOrAbove((*this).in_)
            && !DateParser_InputReader::<u16>::IsWhiteSpaceChar((*this).in_)
        {
            let mut buffer: [u32; 3] = [0, 0, 0];
            let length = DateParser_InputReader::<u16>::internal_ReadWord_u32_ptr_i32_9006a(
                (*this).in_,
                &raw mut buffer as *mut u32,
                3,
            );
            let index = DateParser_KeywordTable::Lookup(&raw mut buffer as *const u32, length);
            return DateParser_DateToken::Keyword(
                DateParser_KeywordTable::GetType(index),
                DateParser_KeywordTable::GetValue(index),
                length,
            );
        }
        if DateParser_InputReader::<u16>::internal_SkipWhiteSpace_de681((*this).in_) {
            return DateParser_DateToken::WhiteSpace(
                DateParser_InputReader::<u16>::position((*this).in_).wrapping_sub(pre_pos),
            );
        }
        if DateParser_InputReader::<u16>::internal_SkipParentheses_aff26((*this).in_) {
            return DateParser_DateToken::Unknown();
        }
        DateParser_InputReader::<u16>::internal_Next_4c121((*this).in_);
        DateParser_DateToken::Unknown()
    }

    #[inline]
    pub unsafe fn new_InputReader_const_u16_ptr(in_: *mut DateParser_InputReader<u16>) -> Self {
        let mut this = Self { in_, next_: rt::room!(DateParser_DateToken) };
        this.next_ = Self::internal_Scan_2e93a(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn internal_Next_59d08(this: *mut Self) -> DateParser_DateToken {
        let result = (*this).next_;
        (*this).next_ = Self::internal_Scan_2e93a(this);
        result
    }

    #[inline]
    pub unsafe fn internal_SkipSymbol_i8_355cb(this: *mut Self, symbol: i8) -> bool {
        if DateParser_DateToken::IsSymbol_i8(&raw mut (*this).next_, symbol) {
            (*this).next_ = Self::internal_Scan_2e93a(this);
            return true;
        }
        false
    }
}

impl DateParser_InputReader<u8> {
    #[inline]
    pub unsafe fn internal_SkipWhiteSpace_0a0fa(this: *mut Self) -> bool {
        if IsWhiteSpaceOrLineTerminator((*this).ch_) {
            Self::internal_Next_d1338(this);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn internal_SkipParentheses_657ff(this: *mut Self) -> bool {
        if (*this).ch_ != b'(' as u32 {
            return false;
        }
        let mut balance: i32 = 0;
        loop {
            if (*this).ch_ == b')' as u32 {
                balance = balance.wrapping_sub(1);
            } else if (*this).ch_ == b'(' as u32 {
                balance = balance.wrapping_add(1);
            }
            Self::internal_Next_d1338(this);
            if !(balance > 0 && (*this).ch_ != 0) {
                break;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn new(s: base_Vector_d161b<u8>) -> Self {
        let mut this = Self { index_: 0, buffer_: s, ch_: 0 };
        Self::internal_Next_d1338(&raw mut this);
        this
    }

    /// Advance to the next character of the string.
    #[inline]
    pub unsafe fn internal_Next_d1338(this: *mut Self) {
        (*this).ch_ = if (*this).index_ < (*this).buffer_.length() {
            *(*this).buffer_.op_index((*this).index_ as usize) as i32
        } else {
            0i32
        } as u32;
        (*this).index_ = (*this).index_.wrapping_add(1);
    }

    /// Read a string of digits as an unsigned number. Cap value at
    /// kMaxSignificantDigits, but skip remaining digits if the numeral
    /// is longer.
    #[inline]
    pub unsafe fn internal_ReadUnsignedNumeral_2a77c(this: *mut Self) -> i32 {
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        // First, skip leading zeros
        while (*this).ch_ == b'0' as u32 {
            Self::internal_Next_d1338(this);
        }
        // And then, do the conversion
        while Self::IsAsciiDigit(this) {
            if i < DateParser::kMaxSignificantDigits {
                n = n.wrapping_mul(10).wrapping_add((*this).ch_ as i32).wrapping_sub(b'0' as i32);
            }
            i = i.wrapping_add(1);
            Self::internal_Next_d1338(this);
        }
        n
    }

    /// Read a word (sequence of chars. >= 'A'), fill the given buffer with a
    /// lower-case prefix, and pad any remainder of the buffer with zeroes.
    /// Return word length.
    #[inline]
    pub unsafe fn internal_ReadWord_u32_ptr_i32_684ad(this: *mut Self, prefix: *mut u32, prefix_size: i32) -> i32 {
        let mut len: i32 = 0;
        while Self::IsAsciiAlphaOrAbove(this) && !Self::IsWhiteSpaceChar(this) {
            if len < prefix_size {
                *prefix.offset(len as isize) = AsciiAlphaToLower((*this).ch_) as u32;
            }
            Self::internal_Next_d1338(this);
            len = len.wrapping_add(1);
        }
        for i in len..prefix_size {
            *prefix.offset(i as isize) = 0;
        }
        len
    }

    /// The skip methods return whether they actually skipped something.
    #[inline]
    pub unsafe fn internal_Skip_u32_d5ffc(this: *mut Self, c: u32) -> bool {
        if (*this).ch_ == c {
            Self::internal_Next_d1338(this);
            return true;
        }
        false
    }
}

impl DateParser_InputReader<u16> {
    #[inline]
    pub unsafe fn internal_SkipWhiteSpace_de681(this: *mut Self) -> bool {
        if IsWhiteSpaceOrLineTerminator((*this).ch_) {
            Self::internal_Next_4c121(this);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn internal_SkipParentheses_aff26(this: *mut Self) -> bool {
        if (*this).ch_ != b'(' as u32 {
            return false;
        }
        let mut balance: i32 = 0;
        loop {
            if (*this).ch_ == b')' as u32 {
                balance = balance.wrapping_sub(1);
            } else if (*this).ch_ == b'(' as u32 {
                balance = balance.wrapping_add(1);
            }
            Self::internal_Next_4c121(this);
            if !(balance > 0 && (*this).ch_ != 0) {
                break;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn new_Vector_const_u16(s: base_Vector_d161b<u16>) -> Self {
        let mut this = Self { index_: 0, buffer_: s, ch_: 0 };
        Self::internal_Next_4c121(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn internal_Next_4c121(this: *mut Self) {
        (*this).ch_ = if (*this).index_ < (*this).buffer_.length() {
            *(*this).buffer_.op_index((*this).index_ as usize) as i32
        } else {
            0i32
        } as u32;
        (*this).index_ = (*this).index_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn internal_ReadUnsignedNumeral_3d27c(this: *mut Self) -> i32 {
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        // First, skip leading zeros
        while (*this).ch_ == b'0' as u32 {
            Self::internal_Next_4c121(this);
        }
        // And then, do the conversion
        while Self::IsAsciiDigit(this) {
            if i < DateParser::kMaxSignificantDigits {
                n = n.wrapping_mul(10).wrapping_add((*this).ch_ as i32).wrapping_sub(b'0' as i32);
            }
            i = i.wrapping_add(1);
            Self::internal_Next_4c121(this);
        }
        n
    }

    #[inline]
    pub unsafe fn internal_ReadWord_u32_ptr_i32_9006a(this: *mut Self, prefix: *mut u32, prefix_size: i32) -> i32 {
        let mut len: i32 = 0;
        while Self::IsAsciiAlphaOrAbove(this) && !Self::IsWhiteSpaceChar(this) {
            if len < prefix_size {
                *prefix.offset(len as isize) = AsciiAlphaToLower((*this).ch_) as u32;
            }
            Self::internal_Next_4c121(this);
            len = len.wrapping_add(1);
        }
        for i in len..prefix_size {
            *prefix.offset(i as isize) = 0;
        }
        len
    }

    #[inline]
    pub unsafe fn internal_Skip_u32_8f18d(this: *mut Self, c: u32) -> bool {
        if (*this).ch_ == c {
            Self::internal_Next_4c121(this);
            return true;
        }
        false
    }
}

impl DateParser {
    /// Tries to parse an ES5 Date Time String. Returns the next token
    /// to continue with in the legacy date string parser. If parsing is
    /// complete, returns DateToken::EndOfInput(). If terminally unsuccessful,
    /// returns DateToken::Invalid(). Otherwise parsing continues in the
    /// legacy parser.
    pub unsafe fn ParseES5DateTime_const_u8(
        scanner: *mut DateParser_DateStringTokenizer<u8>,
        day: *mut DateParser_DayComposer,
        time: *mut DateParser_TimeComposer,
        tz: *mut DateParser_TimeZoneComposer,
    ) -> DateParser_DateToken {
        // Parse mandatory date string: [('-'|'+')yy]yyyy[':'MM[':'DD]]
        if DateParser_DateToken::IsAsciiSign(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)) {
            // Keep the sign token, so we can pass it back to the legacy
            // parser if we don't use it.
            let mut sign_token = DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner);
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner), 6) {
                return sign_token;
            }
            let sign = DateParser_DateToken::ascii_sign(&raw mut sign_token);
            let year =
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner));
            if sign < 0 && year == 0 {
                return sign_token;
            }
            DateParser_DayComposer::Add(day, sign.wrapping_mul(year));
        } else if DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner), 4)
        {
            DateParser_DayComposer::Add(
                day,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner)),
            );
        } else {
            return DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner);
        }
        if DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(scanner, b'-' as i8) {
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner), 2)
                || !DateParser_DayComposer::IsMonth(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                ))
            {
                return DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner);
            }
            DateParser_DayComposer::Add(
                day,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner)),
            );
            if DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(scanner, b'-' as i8) {
                if !DateParser_DateToken::IsFixedLengthNumber(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                    2,
                ) || !DateParser_DayComposer::IsDay(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                )) {
                    return DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner);
                }
                DateParser_DayComposer::Add(
                    day,
                    DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(
                        scanner,
                    )),
                );
            }
        }
        // Check for optional time string: 'T'HH':'mm[':'ss['.'sss]]Z
        if !DateParser_DateToken::IsKeywordType(
            &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
            Self::TIME_SEPARATOR,
        ) {
            if !DateParser_DateToken::IsEndOfInput(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)) {
                return DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner);
            }
        } else {
            // ES5 Date Time String time part is present.
            DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner);
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner), 2)
                || !Self::Between(
                    DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)),
                    0,
                    24,
                )
            {
                return DateParser_DateToken::Invalid();
            }
            // Allow 24:00[:00[.000]], but no other time starting with 24.
            let hour_is_24 =
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)) == 24;
            DateParser_TimeComposer::Add(
                time,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner)),
            );
            if !DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(scanner, b':' as i8) {
                return DateParser_DateToken::Invalid();
            }
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner), 2)
                || !DateParser_TimeComposer::IsMinute(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                ))
                || (hour_is_24
                    && DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)) > 0)
            {
                return DateParser_DateToken::Invalid();
            }
            DateParser_TimeComposer::Add(
                time,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner)),
            );
            if DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(scanner, b':' as i8) {
                if !DateParser_DateToken::IsFixedLengthNumber(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                    2,
                ) || !DateParser_TimeComposer::IsSecond(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                )) || (hour_is_24
                    && DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)) > 0)
                {
                    return DateParser_DateToken::Invalid();
                }
                DateParser_TimeComposer::Add(
                    time,
                    DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(
                        scanner,
                    )),
                );
                if DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(scanner, b'.' as i8) {
                    if !DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner))
                        || (hour_is_24
                            && DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner))
                                > 0)
                    {
                        return DateParser_DateToken::Invalid();
                    }
                    // Allow more or less than the mandated three digits.
                    DateParser_TimeComposer::Add(
                        time,
                        Self::ReadMilliseconds(DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner)),
                    );
                }
            }
            // Check for optional timezone designation: 'Z' | ('+'|'-')hh':'mm
            if DateParser_DateToken::IsKeywordZ(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)) {
                DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner);
                DateParser_TimeZoneComposer::Set(tz, 0);
            } else if DateParser_DateToken::IsSymbol_i8(
                &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                b'+' as i8,
            ) || DateParser_DateToken::IsSymbol_i8(
                &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                b'-' as i8,
            ) {
                DateParser_TimeZoneComposer::SetSign(
                    tz,
                    if DateParser_DateToken::symbol(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(
                        scanner,
                    )) as u8
                        == b'+'
                    {
                        1
                    } else {
                        -1
                    },
                );
                if DateParser_DateToken::IsFixedLengthNumber(
                    &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                    4,
                ) {
                    // hhmm extension syntax.
                    let hourmin = DateParser_DateToken::number(
                        &mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(scanner),
                    );
                    let hour = hourmin / 100;
                    let min = hourmin % 100;
                    if !DateParser_TimeComposer::IsHour(hour) || !DateParser_TimeComposer::IsMinute(min) {
                        return DateParser_DateToken::Invalid();
                    }
                    DateParser_TimeZoneComposer::SetAbsoluteHour(tz, hour);
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(tz, min);
                } else {
                    // hh:mm standard syntax.
                    if !DateParser_DateToken::IsFixedLengthNumber(
                        &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                        2,
                    ) || !DateParser_TimeComposer::IsHour(DateParser_DateToken::number(
                        &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                    )) {
                        return DateParser_DateToken::Invalid();
                    }
                    DateParser_TimeZoneComposer::SetAbsoluteHour(
                        tz,
                        DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(
                            scanner,
                        )),
                    );
                    if !DateParser_DateStringTokenizer::<u8>::internal_SkipSymbol_i8_93d1a(scanner, b':' as i8) {
                        return DateParser_DateToken::Invalid();
                    }
                    if !DateParser_DateToken::IsFixedLengthNumber(
                        &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                        2,
                    ) || !DateParser_TimeComposer::IsMinute(DateParser_DateToken::number(
                        &mut DateParser_DateStringTokenizer::<u8>::Peek(scanner),
                    )) {
                        return DateParser_DateToken::Invalid();
                    }
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(
                        tz,
                        DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u8>::internal_Next_a3f02(
                            scanner,
                        )),
                    );
                }
            }
            if !DateParser_DateToken::IsEndOfInput(&mut DateParser_DateStringTokenizer::<u8>::Peek(scanner)) {
                return DateParser_DateToken::Invalid();
            }
        }
        // Successfully parsed ES5 Date Time String.
        // https://tc39.es/ecma262/#sec-date-time-string-format Date Time String
        // Format "When the time zone offset is absent, date-only forms are
        // interpreted
        //  as a UTC time and date-time forms are interpreted as a local time."
        if DateParser_TimeZoneComposer::IsEmpty(tz) && DateParser_TimeComposer::IsEmpty(time) {
            DateParser_TimeZoneComposer::Set(tz, 0);
        }
        DateParser_DayComposer::set_iso_date(day);
        DateParser_DateToken::EndOfInput()
    }

    pub unsafe fn ParseES5DateTime_const_u16(
        scanner: *mut DateParser_DateStringTokenizer<u16>,
        day: *mut DateParser_DayComposer,
        time: *mut DateParser_TimeComposer,
        tz: *mut DateParser_TimeZoneComposer,
    ) -> DateParser_DateToken {
        // Parse mandatory date string: [('-'|'+')yy]yyyy[':'MM[':'DD]]
        if DateParser_DateToken::IsAsciiSign(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)) {
            // Keep the sign token, so we can pass it back to the legacy
            // parser if we don't use it.
            let mut sign_token = DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner);
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner), 6)
            {
                return sign_token;
            }
            let sign = DateParser_DateToken::ascii_sign(&raw mut sign_token);
            let year =
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner));
            if sign < 0 && year == 0 {
                return sign_token;
            }
            DateParser_DayComposer::Add(day, sign.wrapping_mul(year));
        } else if DateParser_DateToken::IsFixedLengthNumber(
            &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
            4,
        ) {
            DateParser_DayComposer::Add(
                day,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner)),
            );
        } else {
            return DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner);
        }
        if DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(scanner, b'-' as i8) {
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner), 2)
                || !DateParser_DayComposer::IsMonth(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                ))
            {
                return DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner);
            }
            DateParser_DayComposer::Add(
                day,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner)),
            );
            if DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(scanner, b'-' as i8) {
                if !DateParser_DateToken::IsFixedLengthNumber(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                    2,
                ) || !DateParser_DayComposer::IsDay(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                )) {
                    return DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner);
                }
                DateParser_DayComposer::Add(
                    day,
                    DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(
                        scanner,
                    )),
                );
            }
        }
        // Check for optional time string: 'T'HH':'mm[':'ss['.'sss]]Z
        if !DateParser_DateToken::IsKeywordType(
            &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
            Self::TIME_SEPARATOR,
        ) {
            if !DateParser_DateToken::IsEndOfInput(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)) {
                return DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner);
            }
        } else {
            // ES5 Date Time String time part is present.
            DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner);
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner), 2)
                || !Self::Between(
                    DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)),
                    0,
                    24,
                )
            {
                return DateParser_DateToken::Invalid();
            }
            // Allow 24:00[:00[.000]], but no other time starting with 24.
            let hour_is_24 =
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)) == 24;
            DateParser_TimeComposer::Add(
                time,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner)),
            );
            if !DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(scanner, b':' as i8) {
                return DateParser_DateToken::Invalid();
            }
            if !DateParser_DateToken::IsFixedLengthNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner), 2)
                || !DateParser_TimeComposer::IsMinute(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                ))
                || (hour_is_24
                    && DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)) > 0)
            {
                return DateParser_DateToken::Invalid();
            }
            DateParser_TimeComposer::Add(
                time,
                DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner)),
            );
            if DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(scanner, b':' as i8) {
                if !DateParser_DateToken::IsFixedLengthNumber(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                    2,
                ) || !DateParser_TimeComposer::IsSecond(DateParser_DateToken::number(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                )) || (hour_is_24
                    && DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)) > 0)
                {
                    return DateParser_DateToken::Invalid();
                }
                DateParser_TimeComposer::Add(
                    time,
                    DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(
                        scanner,
                    )),
                );
                if DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(scanner, b'.' as i8) {
                    if !DateParser_DateToken::IsNumber(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner))
                        || (hour_is_24
                            && DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner))
                                > 0)
                    {
                        return DateParser_DateToken::Invalid();
                    }
                    // Allow more or less than the mandated three digits.
                    DateParser_TimeComposer::Add(
                        time,
                        Self::ReadMilliseconds(DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner)),
                    );
                }
            }
            // Check for optional timezone designation: 'Z' | ('+'|'-')hh':'mm
            if DateParser_DateToken::IsKeywordZ(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)) {
                DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner);
                DateParser_TimeZoneComposer::Set(tz, 0);
            } else if DateParser_DateToken::IsSymbol_i8(
                &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                b'+' as i8,
            ) || DateParser_DateToken::IsSymbol_i8(
                &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                b'-' as i8,
            ) {
                DateParser_TimeZoneComposer::SetSign(
                    tz,
                    if DateParser_DateToken::symbol(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(
                        scanner,
                    )) as u8
                        == b'+'
                    {
                        1
                    } else {
                        -1
                    },
                );
                if DateParser_DateToken::IsFixedLengthNumber(
                    &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                    4,
                ) {
                    // hhmm extension syntax.
                    let hourmin = DateParser_DateToken::number(
                        &mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(scanner),
                    );
                    let hour = hourmin / 100;
                    let min = hourmin % 100;
                    if !DateParser_TimeComposer::IsHour(hour) || !DateParser_TimeComposer::IsMinute(min) {
                        return DateParser_DateToken::Invalid();
                    }
                    DateParser_TimeZoneComposer::SetAbsoluteHour(tz, hour);
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(tz, min);
                } else {
                    // hh:mm standard syntax.
                    if !DateParser_DateToken::IsFixedLengthNumber(
                        &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                        2,
                    ) || !DateParser_TimeComposer::IsHour(DateParser_DateToken::number(
                        &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                    )) {
                        return DateParser_DateToken::Invalid();
                    }
                    DateParser_TimeZoneComposer::SetAbsoluteHour(
                        tz,
                        DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(
                            scanner,
                        )),
                    );
                    if !DateParser_DateStringTokenizer::<u16>::internal_SkipSymbol_i8_355cb(scanner, b':' as i8) {
                        return DateParser_DateToken::Invalid();
                    }
                    if !DateParser_DateToken::IsFixedLengthNumber(
                        &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                        2,
                    ) || !DateParser_TimeComposer::IsMinute(DateParser_DateToken::number(
                        &mut DateParser_DateStringTokenizer::<u16>::Peek(scanner),
                    )) {
                        return DateParser_DateToken::Invalid();
                    }
                    DateParser_TimeZoneComposer::SetAbsoluteMinute(
                        tz,
                        DateParser_DateToken::number(&mut DateParser_DateStringTokenizer::<u16>::internal_Next_59d08(
                            scanner,
                        )),
                    );
                }
            }
            if !DateParser_DateToken::IsEndOfInput(&mut DateParser_DateStringTokenizer::<u16>::Peek(scanner)) {
                return DateParser_DateToken::Invalid();
            }
        }
        // Successfully parsed ES5 Date Time String.
        // https://tc39.es/ecma262/#sec-date-time-string-format Date Time String
        // Format "When the time zone offset is absent, date-only forms are
        // interpreted
        //  as a UTC time and date-time forms are interpreted as a local time."
        if DateParser_TimeZoneComposer::IsEmpty(tz) && DateParser_TimeComposer::IsEmpty(time) {
            DateParser_TimeZoneComposer::Set(tz, 0);
        }
        DateParser_DayComposer::set_iso_date(day);
        DateParser_DateToken::EndOfInput()
    }
}

impl DateParser_DayComposer {
    pub unsafe fn Write(this: *mut Self, output: *mut f64) -> bool {
        if (*this).index_ < 1 {
            return false;
        }
        // Day and month defaults to 1.
        while (*this).index_ < Self::kSize {
            let v_1 = (*this).index_;
            (*this).index_ = v_1.wrapping_add(1);
            *(&raw mut (*this).comp_ as *mut i32).offset(v_1 as isize) = 1;
        }
        let mut year: i32 = 0; // Default year is 0 (=> 2000) for KJS compatibility.
        let month: i32;
        let day: i32;
        if (*this).named_month_ == DateParser::kNone {
            if (*this).is_iso_date_ || ((*this).index_ == 3 && !Self::IsDay((*this).comp_[0])) {
                // YMD
                year = (*this).comp_[0];
                month = (*this).comp_[1];
                day = (*this).comp_[2];
            } else {
                // MD(Y)
                month = (*this).comp_[0];
                day = (*this).comp_[1];
                if (*this).index_ == 3 {
                    year = (*this).comp_[2];
                }
            }
        } else {
            month = (*this).named_month_;
            if (*this).index_ == 1 {
                // MD or DM
                day = (*this).comp_[0];
            } else if !Self::IsDay((*this).comp_[0]) {
                // YMD, MYD, or YDM
                year = (*this).comp_[0];
                day = (*this).comp_[1];
            } else {
                // DMY, MDY, or DYM
                day = (*this).comp_[0];
                year = (*this).comp_[1];
            }
        }
        if !(*this).is_iso_date_ {
            if DateParser::Between(year, 0, 49) {
                year = year.wrapping_add(2000);
            } else if DateParser::Between(year, 50, 99) {
                year = year.wrapping_add(1900);
            }
        }
        if !Smi::IsValid_i32(year) || !Self::IsMonth(month) || !Self::IsDay(day) {
            return false;
        }
        *output.offset(DateParser::YEAR as isize) = year as f64;
        *output.offset(DateParser::MONTH as isize) = month.wrapping_sub(1) as f64; // 0-based
        *output.offset(DateParser::DAY as isize) = day as f64;
        true
    }
}

impl DateParser_TimeComposer {
    pub unsafe fn Write(this: *mut Self, output: *mut f64) -> bool {
        // All time slots default to 0
        while (*this).index_ < Self::kSize {
            let v_1 = (*this).index_;
            (*this).index_ = v_1.wrapping_add(1);
            *(&raw mut (*this).comp_ as *mut i32).offset(v_1 as isize) = 0;
        }
        let hour = &raw mut (*this).comp_[0];
        let minute = &raw mut (*this).comp_[1];
        let second = &raw mut (*this).comp_[2];
        let millisecond = &raw mut (*this).comp_[3];
        if (*this).hour_offset_ != DateParser::kNone {
            if !Self::IsHour12(*hour) {
                return false;
            }
            *hour = *hour % 12;
            *hour = (*hour).wrapping_add((*this).hour_offset_);
        }
        if !Self::IsHour(*hour)
            || !Self::IsMinute(*minute)
            || !Self::IsSecond(*second)
            || !Self::IsMillisecond(*millisecond)
        {
            // A 24th hour is allowed if minutes, seconds, and milliseconds are 0
            if *hour != 24 || *minute != 0 || *second != 0 || *millisecond != 0 {
                return false;
            }
        }
        *output.offset(DateParser::HOUR as isize) = *hour as f64;
        *output.offset(DateParser::MINUTE as isize) = *minute as f64;
        *output.offset(DateParser::SECOND as isize) = *second as f64;
        *output.offset(DateParser::MILLISECOND as isize) = *millisecond as f64;
        true
    }
}

impl DateParser_TimeZoneComposer {
    pub unsafe fn Write(this: *mut Self, output: *mut f64) -> bool {
        if (*this).sign_ != DateParser::kNone {
            if (*this).hour_ == DateParser::kNone {
                (*this).hour_ = 0;
            }
            if (*this).minute_ == DateParser::kNone {
                (*this).minute_ = 0;
            }
            // Avoid signed integer overflow (undefined behavior) by doing unsigned
            // arithmetic.
            let total_seconds_unsigned =
                ((*this).hour_ as u32).wrapping_mul(3600).wrapping_add(((*this).minute_ as u32).wrapping_mul(60));
            if total_seconds_unsigned > Smi::kMaxValue as u32 {
                return false;
            }
            let mut total_seconds = total_seconds_unsigned as i32;
            if (*this).sign_ < 0 {
                total_seconds = total_seconds.wrapping_neg();
            }
            *output.offset(DateParser::UTC_OFFSET as isize) = total_seconds as f64;
        } else {
            *output.offset(DateParser::UTC_OFFSET as isize) = f64::NAN;
        }
        true
    }
}

pub static DateParser_KeywordTable_array: rt::Const<[[i8; 5]; 28]> = rt::Const::new([
    [b'j' as i8, b'a' as i8, b'n' as i8, DateParser::MONTH_NAME as i8, 1],
    [b'f' as i8, b'e' as i8, b'b' as i8, DateParser::MONTH_NAME as i8, 2],
    [b'm' as i8, b'a' as i8, b'r' as i8, DateParser::MONTH_NAME as i8, 3],
    [b'a' as i8, b'p' as i8, b'r' as i8, DateParser::MONTH_NAME as i8, 4],
    [b'm' as i8, b'a' as i8, b'y' as i8, DateParser::MONTH_NAME as i8, 5],
    [b'j' as i8, b'u' as i8, b'n' as i8, DateParser::MONTH_NAME as i8, 6],
    [b'j' as i8, b'u' as i8, b'l' as i8, DateParser::MONTH_NAME as i8, 7],
    [b'a' as i8, b'u' as i8, b'g' as i8, DateParser::MONTH_NAME as i8, 8],
    [b's' as i8, b'e' as i8, b'p' as i8, DateParser::MONTH_NAME as i8, 9],
    [b'o' as i8, b'c' as i8, b't' as i8, DateParser::MONTH_NAME as i8, 10],
    [b'n' as i8, b'o' as i8, b'v' as i8, DateParser::MONTH_NAME as i8, 11],
    [b'd' as i8, b'e' as i8, b'c' as i8, DateParser::MONTH_NAME as i8, 12],
    [b'a' as i8, b'm' as i8, 0, DateParser::AM_PM as i8, 0],
    [b'p' as i8, b'm' as i8, 0, DateParser::AM_PM as i8, 12],
    [b'u' as i8, b't' as i8, 0, DateParser::TIME_ZONE_NAME as i8, 0],
    [b'u' as i8, b't' as i8, b'c' as i8, DateParser::TIME_ZONE_NAME as i8, 0],
    [b'z' as i8, 0, 0, DateParser::TIME_ZONE_NAME as i8, 0],
    [b'g' as i8, b'm' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, 0],
    [b'c' as i8, b'd' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -5],
    [b'c' as i8, b's' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -6],
    [b'e' as i8, b'd' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -4],
    [b'e' as i8, b's' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -5],
    [b'm' as i8, b'd' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -6],
    [b'm' as i8, b's' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -7],
    [b'p' as i8, b'd' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -7],
    [b'p' as i8, b's' as i8, b't' as i8, DateParser::TIME_ZONE_NAME as i8, -8],
    [b't' as i8, 0, 0, DateParser::TIME_SEPARATOR as i8, 0],
    [0, 0, 0, DateParser::INVALID as i8, 0],
]);

impl DateParser_KeywordTable {
    /// Look up a word in the keyword table and return an index.
    /// 'pre' contains a prefix of the word, zero-padded to size kPrefixLength
    /// and 'len' is the word length.
    /// We could use perfect hashing here, but this is not a bottleneck.
    pub unsafe fn Lookup(pre: *const u32, len: i32) -> i32 {
        let mut i: i32 = 0;
        while (*(DateParser_KeywordTable_array.p() as *const [i8; 5]).offset(i as isize))[3] as i32
            != DateParser::INVALID as i32
        {
            let mut j: i32 = 0;
            while j < Self::kPrefixLength
                && *pre.offset(j as isize)
                    == *((DateParser_KeywordTable_array.p() as *const [i8; 5]).offset(i as isize) as *const i8)
                        .offset(j as isize) as u32
            {
                j = j.wrapping_add(1);
            }
            // Check if we have a match and the length is legal.
            // Word longer than keyword is only allowed for month names.
            if j == Self::kPrefixLength
                && (len <= Self::kPrefixLength
                    || (*(DateParser_KeywordTable_array.p() as *const [i8; 5]).offset(i as isize))[3] as i32
                        == DateParser::MONTH_NAME as i32)
            {
                return i;
            }
            i = i.wrapping_add(1);
        }
        i
    }
}

impl DateParser {
    pub unsafe fn ReadMilliseconds(mut token: DateParser_DateToken) -> i32 {
        // Read first three significant digits of the original numeral,
        // as inferred from the value and the number of digits.
        // I.e., use the number of digits to see if there were
        // leading zeros.
        let mut number = DateParser_DateToken::number(&raw mut token);
        let mut length = DateParser_DateToken::length(&raw mut token);
        if length < 3 {
            // Less than three digits. Multiply to put most significant digit
            // in hundreds position.
            if length == 1 {
                number = number.wrapping_mul(100);
            } else if length == 2 {
                number = number.wrapping_mul(10);
            }
        } else if length > 3 {
            if length > Self::kMaxSignificantDigits {
                length = Self::kMaxSignificantDigits;
            }
            // More than three digits. Divide by 10^(length - 3) to get three
            // most significant digits.
            let mut factor: i32 = 1;
            loop {
                factor = factor.wrapping_mul(10);
                length = length.wrapping_sub(1);
                if length <= 3 {
                    break;
                }
            }
            number = rt::div(number, factor);
        }
        number
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser {
    pub _empty: u8,
}

pub type DateParser_Enum = u32;
impl DateParser {
    pub const YEAR: DateParser_Enum = 0;
    pub const MONTH: DateParser_Enum = 1;
    pub const DAY: DateParser_Enum = 2;
    pub const HOUR: DateParser_Enum = 3;
    pub const MINUTE: DateParser_Enum = 4;
    pub const SECOND: DateParser_Enum = 5;
    pub const MILLISECOND: DateParser_Enum = 6;
    pub const UTC_OFFSET: DateParser_Enum = 7;
    pub const OUTPUT_SIZE: DateParser_Enum = 8;

    /// Range testing
    #[inline]
    pub unsafe fn Between(x: i32, lo: i32, hi: i32) -> bool { x.wrapping_sub(lo) as u32 <= hi.wrapping_sub(lo) as u32 }

    /// Indicates a missing value.
    pub const kNone: i32 = kMaxInt;

    /// Maximal number of digits used to build the value of a numeral.
    /// Remaining digits are ignored.
    pub const kMaxSignificantDigits: i32 = 9;
}

/// InputReader provides basic string parsing and character classification.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser_InputReader<Char> {
    pub index_: i32,
    pub buffer_: base_Vector_d161b<Char>,
    pub ch_: u32,
}

impl<Char: Copy> DateParser_InputReader<Char> {
    #[inline]
    pub unsafe fn position(this: *mut Self) -> i32 { (*this).index_ }

    #[inline]
    pub unsafe fn IsEnd(this: *const Self) -> bool { (*this).ch_ == 0 }

    #[inline]
    pub unsafe fn IsAsciiDigit(this: *const Self) -> bool { IsDecimalDigit((*this).ch_) }

    #[inline]
    pub unsafe fn IsAsciiAlphaOrAbove(this: *const Self) -> bool { (*this).ch_ >= b'A' as u32 }

    #[inline]
    pub unsafe fn IsWhiteSpaceChar(this: *const Self) -> bool { IsWhiteSpace((*this).ch_) }
}

pub type DateParser_KeywordType = u32;
impl DateParser {
    pub const INVALID: DateParser_KeywordType = 0;
    pub const MONTH_NAME: DateParser_KeywordType = 1;
    pub const TIME_ZONE_NAME: DateParser_KeywordType = 2;
    pub const TIME_SEPARATOR: DateParser_KeywordType = 3;
    pub const AM_PM: DateParser_KeywordType = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser_DateToken {
    pub tag_: i32,
    /// Number of characters.
    pub length_: i32,
    pub value_: i32,
}

impl DateParser_DateToken {
    #[inline]
    pub unsafe fn IsInvalid(this: *mut Self) -> bool { (*this).tag_ == Self::kInvalidTokenTag }

    #[inline]
    pub unsafe fn IsNumber(this: *mut Self) -> bool { (*this).tag_ == Self::kNumberTag }

    #[inline]
    pub unsafe fn IsSymbol(this: *mut Self) -> bool { (*this).tag_ == Self::kSymbolTag }

    #[inline]
    pub unsafe fn IsWhiteSpace(this: *mut Self) -> bool { (*this).tag_ == Self::kWhiteSpaceTag }

    #[inline]
    pub unsafe fn IsEndOfInput(this: *mut Self) -> bool { (*this).tag_ == Self::kEndOfInputTag }

    #[inline]
    pub unsafe fn IsKeyword(this: *mut Self) -> bool { (*this).tag_ >= Self::kKeywordTagStart }

    #[inline]
    pub unsafe fn length(this: *mut Self) -> i32 { (*this).length_ }

    #[inline]
    pub unsafe fn number(this: *mut Self) -> i32 { (*this).value_ }

    #[inline]
    pub unsafe fn keyword_type(this: *mut Self) -> DateParser_KeywordType { (*this).tag_ as DateParser_KeywordType }

    #[inline]
    pub unsafe fn keyword_value(this: *mut Self) -> i32 { (*this).value_ }

    #[inline]
    pub unsafe fn symbol(this: *mut Self) -> i8 { (*this).value_ as i8 }

    #[inline]
    pub unsafe fn IsSymbol_i8(this: *mut Self, symbol: i8) -> bool {
        Self::IsSymbol(this) && Self::symbol(this) == symbol
    }

    #[inline]
    pub unsafe fn IsKeywordType(this: *mut Self, tag: DateParser_KeywordType) -> bool { (*this).tag_ == tag as i32 }

    #[inline]
    pub unsafe fn IsFixedLengthNumber(this: *mut Self, length: i32) -> bool {
        Self::IsNumber(this) && (*this).length_ == length
    }

    #[inline]
    pub unsafe fn IsAsciiSign(this: *mut Self) -> bool {
        (*this).tag_ == Self::kSymbolTag && ((*this).value_ == b'-' as i32 || (*this).value_ == b'+' as i32)
    }

    #[inline]
    pub unsafe fn ascii_sign(this: *mut Self) -> i32 { 44i32.wrapping_sub((*this).value_) }

    #[inline]
    pub unsafe fn IsKeywordZ(this: *mut Self) -> bool {
        Self::IsKeywordType(this, DateParser::TIME_ZONE_NAME) && (*this).length_ == 1 && (*this).value_ == 0
    }

    /// Factory functions.
    #[inline]
    pub unsafe fn Keyword(tag: DateParser_KeywordType, value: i32, length: i32) -> Self {
        Self::new(tag as i32, length, value)
    }

    #[inline]
    pub unsafe fn Number(value: i32, length: i32) -> Self { Self::new(Self::kNumberTag, length, value) }

    #[inline]
    pub unsafe fn Symbol(symbol: i8) -> Self { Self::new(Self::kSymbolTag, 1, symbol as i32) }

    #[inline]
    pub unsafe fn EndOfInput() -> Self { Self::new(Self::kEndOfInputTag, 0, -1) }

    #[inline]
    pub unsafe fn WhiteSpace(length: i32) -> Self { Self::new(Self::kWhiteSpaceTag, length, -1) }

    #[inline]
    pub unsafe fn Unknown() -> Self { Self::new(Self::kUnknownTokenTag, 1, -1) }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new(Self::kInvalidTokenTag, 0, -1) }
}

pub type DateParser_DateToken_TagType = i32;
impl DateParser_DateToken {
    pub const kInvalidTokenTag: DateParser_DateToken_TagType = -6;
    pub const kUnknownTokenTag: DateParser_DateToken_TagType = -5;
    pub const kWhiteSpaceTag: DateParser_DateToken_TagType = -4;
    pub const kNumberTag: DateParser_DateToken_TagType = -3;
    pub const kSymbolTag: DateParser_DateToken_TagType = -2;
    pub const kEndOfInputTag: DateParser_DateToken_TagType = -1;
    pub const kKeywordTagStart: DateParser_DateToken_TagType = 0;

    #[inline]
    pub unsafe fn new(tag: i32, length: i32, value: i32) -> Self { Self { tag_: tag, length_: length, value_: value } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser_DateStringTokenizer<Char> {
    pub in_: *mut DateParser_InputReader<Char>,
    pub next_: DateParser_DateToken,
}

impl<Char: Copy> DateParser_DateStringTokenizer<Char> {
    #[inline]
    pub unsafe fn Peek(this: *mut Self) -> DateParser_DateToken { (*this).next_ }
}

/// KeywordTable maps names of months, time zones, am/pm to numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser_KeywordTable {
    pub _empty: u8,
}

impl DateParser_KeywordTable {
    /// Get the type of the keyword at index i.
    #[inline]
    pub unsafe fn GetType(i: i32) -> DateParser_KeywordType {
        (*(DateParser_KeywordTable_array.p() as *const [i8; 5]).offset(i as isize))[3] as DateParser_KeywordType
    }

    /// Get the value of the keyword at index i.
    #[inline]
    pub unsafe fn GetValue(i: i32) -> i32 {
        (*(DateParser_KeywordTable_array.p() as *const [i8; 5]).offset(i as isize))[4] as i32
    }

    pub const kPrefixLength: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser_TimeZoneComposer {
    pub sign_: i32,
    pub hour_: i32,
    pub minute_: i32,
}

impl DateParser_TimeZoneComposer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { sign_: DateParser::kNone, hour_: DateParser::kNone, minute_: DateParser::kNone }
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, offset_in_hours: i32) {
        (*this).sign_ = if offset_in_hours < 0 { -1 } else { 1 };
        (*this).hour_ = offset_in_hours.wrapping_mul((*this).sign_);
        (*this).minute_ = 0;
    }

    #[inline]
    pub unsafe fn SetSign(this: *mut Self, sign: i32) { (*this).sign_ = if sign < 0 { -1 } else { 1 }; }

    #[inline]
    pub unsafe fn SetAbsoluteHour(this: *mut Self, hour: i32) { (*this).hour_ = hour; }

    #[inline]
    pub unsafe fn SetAbsoluteMinute(this: *mut Self, minute: i32) { (*this).minute_ = minute; }

    #[inline]
    pub unsafe fn IsExpecting(self, n: i32) -> bool {
        self.hour_ != DateParser::kNone && self.minute_ == DateParser::kNone && DateParser_TimeComposer::IsMinute(n)
    }

    #[inline]
    pub unsafe fn IsUTC(self) -> bool { self.hour_ == 0 && self.minute_ == 0 }

    #[inline]
    pub unsafe fn IsEmpty(this: *mut Self) -> bool { (*this).hour_ == DateParser::kNone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser_TimeComposer {
    pub comp_: [i32; DateParser_TimeComposer::kSize as usize],
    pub index_: i32,
    pub hour_offset_: i32,
}

impl DateParser_TimeComposer {
    #[inline]
    pub unsafe fn new() -> Self { Self { comp_: rt::room!([i32; 4]), index_: 0, hour_offset_: DateParser::kNone } }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).index_ == 0 }

    #[inline]
    pub unsafe fn IsExpecting(this: *const Self, n: i32) -> bool {
        ((*this).index_ == 1 && Self::IsMinute(n))
            || ((*this).index_ == 2 && Self::IsSecond(n))
            || ((*this).index_ == 3 && Self::IsMillisecond(n))
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, n: i32) -> bool {
        if (*this).index_ < Self::kSize {
            let v_1 = (*this).index_;
            (*this).index_ = v_1.wrapping_add(1);
            *(&raw mut (*this).comp_ as *mut i32).offset(v_1 as isize) = n;
            true
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn AddFinal(this: *mut Self, n: i32) -> bool {
        if !Self::Add(this, n) {
            return false;
        }
        while (*this).index_ < Self::kSize {
            let v_1 = (*this).index_;
            (*this).index_ = v_1.wrapping_add(1);
            *(&raw mut (*this).comp_ as *mut i32).offset(v_1 as isize) = 0;
        }
        true
    }

    #[inline]
    pub unsafe fn SetHourOffset(this: *mut Self, n: i32) { (*this).hour_offset_ = n; }

    #[inline]
    pub unsafe fn IsMinute(x: i32) -> bool { DateParser::Between(x, 0, 59) }

    #[inline]
    pub unsafe fn IsHour(x: i32) -> bool { DateParser::Between(x, 0, 23) }

    #[inline]
    pub unsafe fn IsSecond(x: i32) -> bool { DateParser::Between(x, 0, 59) }

    #[inline]
    pub unsafe fn IsHour12(x: i32) -> bool { DateParser::Between(x, 0, 12) }

    #[inline]
    pub unsafe fn IsMillisecond(x: i32) -> bool { DateParser::Between(x, 0, 999) }

    pub const kSize: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser_DayComposer {
    pub comp_: [i32; DateParser_DayComposer::kSize as usize],
    pub index_: i32,
    pub named_month_: i32,
    /// If set, ensures that data is always parsed in year-month-date order.
    pub is_iso_date_: bool,
}

impl DateParser_DayComposer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { comp_: rt::room!([i32; 3]), index_: 0, named_month_: DateParser::kNone, is_iso_date_: false }
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).index_ == 0 }

    #[inline]
    pub unsafe fn Add(this: *mut Self, n: i32) -> bool {
        if (*this).index_ < Self::kSize {
            *(&raw mut (*this).comp_ as *mut i32).offset((*this).index_ as isize) = n;
            (*this).index_ = (*this).index_.wrapping_add(1);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn SetNamedMonth(this: *mut Self, n: i32) { (*this).named_month_ = n; }

    #[inline]
    pub unsafe fn set_iso_date(this: *mut Self) { (*this).is_iso_date_ = true; }

    #[inline]
    pub unsafe fn IsMonth(x: i32) -> bool { DateParser::Between(x, 1, 12) }

    #[inline]
    pub unsafe fn IsDay(x: i32) -> bool { DateParser::Between(x, 1, 31) }

    pub const kSize: i32 = 3;
}
