// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/date/dateparser-inl.h, src/date/dateparser.cc, src/date/dateparser.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::MAX_INT;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::strings::char_predicates::{
    ascii_alpha_to_lower, is_decimal_digit, is_white_space, is_white_space_or_line_terminator,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParser {
    pub _empty: u8,
}

pub type DateParserEnum = u32;
impl DateParser {
    pub const YEAR: DateParserEnum = 0;
    pub const MONTH: DateParserEnum = 1;
    pub const DAY: DateParserEnum = 2;
    pub const HOUR: DateParserEnum = 3;
    pub const MINUTE: DateParserEnum = 4;
    pub const SECOND: DateParserEnum = 5;
    pub const MILLISECOND: DateParserEnum = 6;
    pub const UTC_OFFSET: DateParserEnum = 7;
    pub const OUTPUT_SIZE: DateParserEnum = 8;
}

/// InputReader provides basic string parsing and character classification.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputReader<Char> {
    pub index: i32,
    pub buffer: ConstVector<Char>,
    pub ch: u32,
}

impl<Char: Copy> InputReader<Char> {
    #[inline]
    pub unsafe fn new(s: ConstVector<Char>) -> Self
    where
        Self: Next,
    {
        let mut this = Self { index: 0, buffer: s, ch: 0 };
        <Self as Next>::next(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn position(this: *mut Self) -> i32 { (*this).index }

    /// Read a string of digits as an unsigned number. Cap value at
    /// MAX_SIGNIFICANT_DIGITS, but skip remaining digits if the numeral
    /// is longer.
    #[inline]
    pub unsafe fn read_unsigned_numeral(this: *mut Self) -> i32
    where
        Self: Next,
    {
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        // First, skip leading zeros
        while (*this).ch == b'0' as u32 {
            <Self as Next>::next(this);
        }
        // And then, do the conversion
        while Self::is_ascii_digit(this) {
            if i < DateParser::MAX_SIGNIFICANT_DIGITS {
                n = n.wrapping_mul(10).wrapping_add((*this).ch as i32).wrapping_sub(b'0' as i32);
            }
            i = i.wrapping_add(1);
            <Self as Next>::next(this);
        }
        n
    }

    /// Read a word (sequence of chars. >= 'A'), fill the given buffer with a
    /// lower-case prefix, and pad any remainder of the buffer with zeroes.
    /// Return word length.
    #[inline]
    pub unsafe fn read_word(this: *mut Self, prefix: *mut u32, prefix_size: i32) -> i32
    where
        Self: Next,
    {
        let mut len: i32 = 0;
        while Self::is_ascii_alpha_or_above(this) && !Self::is_white_space_char(this) {
            if len < prefix_size {
                *prefix.offset(len as isize) = ascii_alpha_to_lower((*this).ch) as u32;
            }
            <Self as Next>::next(this);
            len = len.wrapping_add(1);
        }
        for i in len..prefix_size {
            *prefix.offset(i as isize) = 0;
        }
        len
    }

    /// The skip methods return whether they actually skipped something.
    #[inline]
    pub unsafe fn skip(this: *mut Self, c: u32) -> bool
    where
        Self: Next,
    {
        if (*this).ch == c {
            <Self as Next>::next(this);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).ch == 0 }

    #[inline]
    pub unsafe fn is_ascii_digit(this: *const Self) -> bool { is_decimal_digit((*this).ch) }

    #[inline]
    pub unsafe fn is_ascii_alpha_or_above(this: *const Self) -> bool { (*this).ch >= b'A' as u32 }

    #[inline]
    pub unsafe fn is_white_space_char(this: *const Self) -> bool { is_white_space((*this).ch) }

    #[inline]
    pub unsafe fn skip_white_space(this: *mut Self) -> bool
    where
        Self: Next,
    {
        if is_white_space_or_line_terminator((*this).ch) {
            <Self as Next>::next(this);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn skip_parentheses(this: *mut Self) -> bool
    where
        Self: Next,
    {
        if (*this).ch != b'(' as u32 {
            return false;
        }
        let mut balance: i32 = 0;
        loop {
            if (*this).ch == b')' as u32 {
                balance = balance.wrapping_sub(1);
            } else if (*this).ch == b'(' as u32 {
                balance = balance.wrapping_add(1);
            }
            <Self as Next>::next(this);
            if !(balance > 0 && (*this).ch != 0) {
                break;
            }
        }
        true
    }
}

impl InputReader<u8> {
    /// Advance to the next character of the string.
    #[inline]
    pub unsafe fn next(this: *mut Self) {
        (*this).ch = if (*this).index < (*this).buffer.length() {
            *(*this).buffer.index((*this).index as usize) as i32
        } else {
            0i32
        } as u32;
        (*this).index = (*this).index.wrapping_add(1);
    }
}

impl InputReader<u16> {
    #[inline]
    pub unsafe fn next(this: *mut Self) {
        (*this).ch = if (*this).index < (*this).buffer.length() {
            *(*this).buffer.index((*this).index as usize) as i32
        } else {
            0i32
        } as u32;
        (*this).index = (*this).index.wrapping_add(1);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeywordType {
    INVALID,
    MONTH_NAME,
    TIME_ZONE_NAME,
    TIME_SEPARATOR,
    AM_PM,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateToken {
    pub tag: i32,
    /// Number of characters.
    pub length: i32,
    pub value: i32,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TagType {
    InvalidTokenTag = -6,
    UnknownTokenTag = -5,
    WhiteSpaceTag = -4,
    NumberTag = -3,
    SymbolTag = -2,
    EndOfInputTag = -1,
    KeywordTagStart = 0,
}

impl DateToken {
    #[inline]
    pub unsafe fn is_invalid(this: *mut Self) -> bool { (*this).tag == TagType::InvalidTokenTag as i32 }

    #[inline]
    pub unsafe fn is_number(this: *mut Self) -> bool { (*this).tag == TagType::NumberTag as i32 }

    #[inline]
    pub unsafe fn is_symbol(this: *mut Self) -> bool { (*this).tag == TagType::SymbolTag as i32 }

    #[inline]
    pub unsafe fn is_white_space(this: *mut Self) -> bool { (*this).tag == TagType::WhiteSpaceTag as i32 }

    #[inline]
    pub unsafe fn is_end_of_input(this: *mut Self) -> bool { (*this).tag == TagType::EndOfInputTag as i32 }

    #[inline]
    pub unsafe fn is_keyword(this: *mut Self) -> bool { (*this).tag >= TagType::KeywordTagStart as i32 }

    #[inline]
    pub unsafe fn length(this: *mut Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn number(this: *mut Self) -> i32 { (*this).value }

    #[inline]
    pub unsafe fn keyword_type(this: *mut Self) -> KeywordType { KeywordType::from_raw((*this).tag as u32) }

    #[inline]
    pub unsafe fn keyword_value(this: *mut Self) -> i32 { (*this).value }

    #[inline]
    pub unsafe fn symbol(this: *mut Self) -> i8 { (*this).value as i8 }

    #[inline]
    pub unsafe fn is_symbol_with_symbol(this: *mut Self, symbol: i8) -> bool {
        Self::is_symbol(this) && Self::symbol(this) == symbol
    }

    #[inline]
    pub unsafe fn is_keyword_type(this: *mut Self, tag: KeywordType) -> bool { (*this).tag == tag as i32 }

    #[inline]
    pub unsafe fn is_fixed_length_number(this: *mut Self, length: i32) -> bool {
        Self::is_number(this) && (*this).length == length
    }

    #[inline]
    pub unsafe fn is_ascii_sign(this: *mut Self) -> bool {
        (*this).tag == TagType::SymbolTag as i32 && ((*this).value == b'-' as i32 || (*this).value == b'+' as i32)
    }

    #[inline]
    pub unsafe fn ascii_sign(this: *mut Self) -> i32 { 44i32.wrapping_sub((*this).value) }

    #[inline]
    pub unsafe fn is_keyword_z(this: *mut Self) -> bool {
        Self::is_keyword_type(this, KeywordType::TIME_ZONE_NAME) && (*this).length == 1 && (*this).value == 0
    }

    /// Factory functions.
    #[inline]
    pub unsafe fn keyword(tag: KeywordType, value: i32, length: i32) -> Self { Self::new(tag as i32, length, value) }

    #[inline]
    pub unsafe fn number_with_value(value: i32, length: i32) -> Self {
        Self::new(TagType::NumberTag as i32, length, value)
    }

    #[inline]
    pub unsafe fn symbol_with_symbol(symbol: i8) -> Self { Self::new(TagType::SymbolTag as i32, 1, symbol as i32) }

    #[inline]
    pub unsafe fn end_of_input() -> Self { Self::new(TagType::EndOfInputTag as i32, 0, -1) }

    #[inline]
    pub unsafe fn white_space(length: i32) -> Self { Self::new(TagType::WhiteSpaceTag as i32, length, -1) }

    #[inline]
    pub unsafe fn unknown() -> Self { Self::new(TagType::UnknownTokenTag as i32, 1, -1) }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new(TagType::InvalidTokenTag as i32, 0, -1) }

    #[inline]
    pub unsafe fn new(tag: i32, length: i32, value: i32) -> Self { Self { tag, length, value } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateStringTokenizer<Char> {
    pub in_: *mut InputReader<Char>,
    pub next: DateToken,
}

impl<Char: Copy> DateStringTokenizer<Char> {
    #[inline]
    pub unsafe fn new(in_: *mut InputReader<Char>) -> Self
    where
        InputReader<Char>: Next,
    {
        let mut this = Self { in_, next: rt::room!(DateToken) };
        this.next = Self::scan(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> DateToken
    where
        InputReader<Char>: Next,
    {
        let result = (*this).next;
        (*this).next = Self::scan(this);
        result
    }

    #[inline]
    pub unsafe fn peek(this: *mut Self) -> DateToken { (*this).next }

    #[inline]
    pub unsafe fn skip_symbol(this: *mut Self, symbol: i8) -> bool
    where
        InputReader<Char>: Next,
    {
        if DateToken::is_symbol_with_symbol(&raw mut (*this).next, symbol) {
            (*this).next = Self::scan(this);
            return true;
        }
        false
    }

    pub unsafe fn scan(this: *mut Self) -> DateToken
    where
        InputReader<Char>: Next,
    {
        let pre_pos = InputReader::<Char>::position((*this).in_);
        if InputReader::<Char>::is_end((*this).in_) {
            return DateToken::end_of_input();
        }
        if InputReader::<Char>::is_ascii_digit((*this).in_) {
            let n = InputReader::<Char>::read_unsigned_numeral((*this).in_);
            let length = InputReader::<Char>::position((*this).in_).wrapping_sub(pre_pos);
            return DateToken::number_with_value(n, length);
        }
        if InputReader::<Char>::skip((*this).in_, b':' as u32) {
            return DateToken::symbol_with_symbol(b':' as i8);
        }
        if InputReader::<Char>::skip((*this).in_, b'-' as u32) {
            return DateToken::symbol_with_symbol(b'-' as i8);
        }
        if InputReader::<Char>::skip((*this).in_, b'+' as u32) {
            return DateToken::symbol_with_symbol(b'+' as i8);
        }
        if InputReader::<Char>::skip((*this).in_, b'.' as u32) {
            return DateToken::symbol_with_symbol(b'.' as i8);
        }
        if InputReader::<Char>::skip((*this).in_, b')' as u32) {
            return DateToken::symbol_with_symbol(b')' as i8);
        }
        if InputReader::<Char>::is_ascii_alpha_or_above((*this).in_)
            && !InputReader::<Char>::is_white_space_char((*this).in_)
        {
            let mut buffer: [u32; 3] = [0, 0, 0];
            let length = InputReader::<Char>::read_word((*this).in_, &raw mut buffer as *mut u32, 3);
            let index = KeywordTable::lookup(&raw mut buffer as *const u32, length);
            return DateToken::keyword(KeywordTable::get_type(index), KeywordTable::get_value(index), length);
        }
        if InputReader::<Char>::skip_white_space((*this).in_) {
            return DateToken::white_space(InputReader::<Char>::position((*this).in_).wrapping_sub(pre_pos));
        }
        if InputReader::<Char>::skip_parentheses((*this).in_) {
            return DateToken::unknown();
        }
        <InputReader<Char> as Next>::next((*this).in_);
        DateToken::unknown()
    }
}

/// KeywordTable maps names of months, time zones, am/pm to numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeywordTable {
    pub _empty: u8,
}

impl KeywordTable {
    /// Get the type of the keyword at index i.
    #[inline]
    pub unsafe fn get_type(i: i32) -> KeywordType {
        KeywordType::from_raw(
            (*(KEYWORD_TABLE_ARRAY.p() as *const [i8; 5]).offset(i as isize))[Self::TYPE_OFFSET as usize] as u32,
        )
    }

    /// Get the value of the keyword at index i.
    #[inline]
    pub unsafe fn get_value(i: i32) -> i32 {
        (*(KEYWORD_TABLE_ARRAY.p() as *const [i8; 5]).offset(i as isize))[Self::VALUE_OFFSET as usize] as i32
    }

    pub const PREFIX_LENGTH: i32 = 3;

    pub const TYPE_OFFSET: i32 = Self::PREFIX_LENGTH;

    pub const VALUE_OFFSET: i32 = Self::TYPE_OFFSET + 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZoneComposer {
    pub sign: i32,
    pub hour: i32,
    pub minute: i32,
}

impl TimeZoneComposer {
    #[inline]
    pub unsafe fn new() -> Self { Self { sign: DateParser::NONE, hour: DateParser::NONE, minute: DateParser::NONE } }

    #[inline]
    pub unsafe fn set(this: *mut Self, offset_in_hours: i32) {
        (*this).sign = if offset_in_hours < 0 { -1 } else { 1 };
        (*this).hour = offset_in_hours.wrapping_mul((*this).sign);
        (*this).minute = 0;
    }

    #[inline]
    pub unsafe fn set_sign(this: *mut Self, sign: i32) { (*this).sign = if sign < 0 { -1 } else { 1 }; }

    #[inline]
    pub unsafe fn set_absolute_hour(this: *mut Self, hour: i32) { (*this).hour = hour; }

    #[inline]
    pub unsafe fn set_absolute_minute(this: *mut Self, minute: i32) { (*this).minute = minute; }

    #[inline]
    pub unsafe fn is_expecting(self, n: i32) -> bool {
        self.hour != DateParser::NONE && self.minute == DateParser::NONE && TimeComposer::is_minute(n)
    }

    #[inline]
    pub unsafe fn is_utc(self) -> bool { self.hour == 0 && self.minute == 0 }

    #[inline]
    pub unsafe fn is_empty(this: *mut Self) -> bool { (*this).hour == DateParser::NONE }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeComposer {
    pub comp: [i32; TimeComposer::SIZE as usize],
    pub index: i32,
    pub hour_offset: i32,
}

impl TimeComposer {
    #[inline]
    pub unsafe fn new() -> Self { Self { comp: rt::room!([i32; 4]), index: 0, hour_offset: DateParser::NONE } }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).index == 0 }

    #[inline]
    pub unsafe fn is_expecting(this: *const Self, n: i32) -> bool {
        ((*this).index == 1 && Self::is_minute(n))
            || ((*this).index == 2 && Self::is_second(n))
            || ((*this).index == 3 && Self::is_millisecond(n))
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, n: i32) -> bool {
        if (*this).index < Self::SIZE {
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            *(&raw mut (*this).comp as *mut i32).offset(v as isize) = n;
            true
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn add_final(this: *mut Self, n: i32) -> bool {
        if !Self::add(this, n) {
            return false;
        }
        while (*this).index < Self::SIZE {
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            *(&raw mut (*this).comp as *mut i32).offset(v as isize) = 0;
        }
        true
    }

    #[inline]
    pub unsafe fn set_hour_offset(this: *mut Self, n: i32) { (*this).hour_offset = n; }

    #[inline]
    pub unsafe fn is_minute(x: i32) -> bool { DateParser::between(x, 0, 59) }

    #[inline]
    pub unsafe fn is_hour(x: i32) -> bool { DateParser::between(x, 0, 23) }

    #[inline]
    pub unsafe fn is_second(x: i32) -> bool { DateParser::between(x, 0, 59) }

    #[inline]
    pub unsafe fn is_hour12(x: i32) -> bool { DateParser::between(x, 0, 12) }

    #[inline]
    pub unsafe fn is_millisecond(x: i32) -> bool { DateParser::between(x, 0, 999) }

    pub const SIZE: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DayComposer {
    pub comp: [i32; DayComposer::SIZE as usize],
    pub index: i32,
    pub named_month: i32,
    /// If set, ensures that data is always parsed in year-month-date order.
    pub is_iso_date: bool,
}

impl DayComposer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { comp: rt::room!([i32; 3]), index: 0, named_month: DateParser::NONE, is_iso_date: false }
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).index == 0 }

    #[inline]
    pub unsafe fn add(this: *mut Self, n: i32) -> bool {
        if (*this).index < Self::SIZE {
            *(&raw mut (*this).comp as *mut i32).offset((*this).index as isize) = n;
            (*this).index = (*this).index.wrapping_add(1);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn set_named_month(this: *mut Self, n: i32) { (*this).named_month = n; }

    #[inline]
    pub unsafe fn set_iso_date(this: *mut Self) { (*this).is_iso_date = true; }

    #[inline]
    pub unsafe fn is_month(x: i32) -> bool { DateParser::between(x, 1, 12) }

    #[inline]
    pub unsafe fn is_day(x: i32) -> bool { DateParser::between(x, 1, 31) }

    pub const SIZE: i32 = 3;
}

impl DateParser {
    /// Range testing
    #[inline]
    pub unsafe fn between(x: i32, lo: i32, hi: i32) -> bool { x.wrapping_sub(lo) as u32 <= hi.wrapping_sub(lo) as u32 }

    /// Indicates a missing value.
    pub const NONE: i32 = MAX_INT;

    /// Maximal number of digits used to build the value of a numeral.
    /// Remaining digits are ignored.
    pub const MAX_SIGNIFICANT_DIGITS: i32 = 9;
}

impl KeywordType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::AM_PM as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

rt::forward!(InputReader<u8> as Next: next(this: *mut Self) = InputReader::<u8>::next);
rt::forward!(InputReader<u16> as Next: next(this: *mut Self) = InputReader::<u16>::next);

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
    pub unsafe fn parse<Char: Copy>(isolate: *mut Isolate, str_: ConstVector<Char>, out: *mut f64) -> bool
    where
        InputReader<Char>: Next,
    {
        let mut in_ = InputReader::<Char>::new(str_);
        let mut scanner = DateStringTokenizer::<Char>::new(&raw mut in_);
        let mut tz = TimeZoneComposer::new();
        let mut time = TimeComposer::new();
        let mut day = DayComposer::new();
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
            Self::parse_es5_date_time::<Char>(&raw mut scanner, &raw mut day, &raw mut time, &raw mut tz);
        if DateToken::is_invalid(&raw mut next_unhandled_token) {
            return false;
        }
        let mut has_read_number = !DayComposer::is_empty(&raw const day);
        // If there's anything left, continue with the legacy parser.
        let mut legacy_parser = false;
        let mut token = next_unhandled_token;
        while !DateToken::is_end_of_input(&raw mut token) {
            if DateToken::is_number(&raw mut token) {
                legacy_parser = true;
                has_read_number = true;
                let mut n = DateToken::number(&raw mut token);
                if DateStringTokenizer::<Char>::skip_symbol(&raw mut scanner, b':' as i8) {
                    if DateStringTokenizer::<Char>::skip_symbol(&raw mut scanner, b':' as i8) {
                        // n + "::"
                        if !TimeComposer::is_empty(&raw const time) {
                            return false;
                        }
                        TimeComposer::add(&raw mut time, n);
                        TimeComposer::add(&raw mut time, 0);
                    } else {
                        // n + ":"
                        if !TimeComposer::add(&raw mut time, n) {
                            return false;
                        }
                        if DateToken::is_symbol_with_symbol(
                            &mut DateStringTokenizer::<Char>::peek(&raw mut scanner),
                            b'.' as i8,
                        ) {
                            DateStringTokenizer::<Char>::next(&raw mut scanner);
                        }
                    }
                } else if DateStringTokenizer::<Char>::skip_symbol(&raw mut scanner, b'.' as i8)
                    && TimeComposer::is_expecting(&raw const time, n)
                {
                    TimeComposer::add(&raw mut time, n);
                    if !DateToken::is_number(&mut DateStringTokenizer::<Char>::peek(&raw mut scanner)) {
                        return false;
                    }
                    let ms = Self::read_milliseconds(DateStringTokenizer::<Char>::next(&raw mut scanner));
                    if ms < 0 {
                        return false;
                    }
                    TimeComposer::add_final(&raw mut time, ms);
                } else if tz.is_expecting(n) {
                    TimeZoneComposer::set_absolute_minute(&raw mut tz, n);
                } else if TimeComposer::is_expecting(&raw const time, n) {
                    TimeComposer::add_final(&raw mut time, n);
                    // Require end, white space, "Z", "+" or "-" immediately after
                    // finalizing time.
                    let mut peek = DateStringTokenizer::<Char>::peek(&raw mut scanner);
                    if !DateToken::is_end_of_input(&raw mut peek)
                        && !DateToken::is_white_space(&raw mut peek)
                        && !DateToken::is_keyword_z(&raw mut peek)
                        && !DateToken::is_ascii_sign(&raw mut peek)
                    {
                        return false;
                    }
                } else {
                    if !DayComposer::add(&raw mut day, n) {
                        return false;
                    }
                    DateStringTokenizer::<Char>::skip_symbol(&raw mut scanner, b'-' as i8);
                }
            } else if DateToken::is_keyword(&raw mut token) {
                legacy_parser = true;
                // Parse a "word" (sequence of chars. >= 'A').
                let type_ = DateToken::keyword_type(&raw mut token);
                let value = DateToken::keyword_value(&raw mut token);
                if matches!(type_, KeywordType::AM_PM) && !TimeComposer::is_empty(&raw const time) {
                    TimeComposer::set_hour_offset(&raw mut time, value);
                } else if matches!(type_, KeywordType::MONTH_NAME) {
                    DayComposer::set_named_month(&raw mut day, value);
                    DateStringTokenizer::<Char>::skip_symbol(&raw mut scanner, b'-' as i8);
                } else if matches!(type_, KeywordType::TIME_ZONE_NAME) && has_read_number {
                    TimeZoneComposer::set(&raw mut tz, value);
                } else {
                    // Garbage words are illegal if a number has been read.
                    if has_read_number {
                        return false;
                    }
                    // The first number has to be separated from garbage words by
                    // whitespace or other separators.
                    if DateToken::is_number(&mut DateStringTokenizer::<Char>::peek(&raw mut scanner)) {
                        return false;
                    }
                }
            } else if DateToken::is_ascii_sign(&raw mut token)
                && (tz.is_utc() || !TimeComposer::is_empty(&raw const time))
            {
                legacy_parser = true;
                // Parse UTC offset (only after UTC or time).
                TimeZoneComposer::set_sign(&raw mut tz, DateToken::ascii_sign(&raw mut token));
                // The following number may be empty.
                let mut n: i32 = 0;
                let mut length: i32 = 0;
                if DateToken::is_number(&mut DateStringTokenizer::<Char>::peek(&raw mut scanner)) {
                    let mut next_token = DateStringTokenizer::<Char>::next(&raw mut scanner);
                    length = DateToken::length(&raw mut next_token);
                    n = DateToken::number(&raw mut next_token);
                }
                has_read_number = true;
                if DateToken::is_symbol_with_symbol(
                    &mut DateStringTokenizer::<Char>::peek(&raw mut scanner),
                    b':' as i8,
                ) {
                    TimeZoneComposer::set_absolute_hour(&raw mut tz, n);
                    // TODO(littledan): Use minutes as part of timezone?
                    TimeZoneComposer::set_absolute_minute(&raw mut tz, Self::NONE);
                } else if length == 2 || length == 1 {
                    // Handle time zones like GMT-8
                    TimeZoneComposer::set_absolute_hour(&raw mut tz, n);
                    TimeZoneComposer::set_absolute_minute(&raw mut tz, 0);
                } else if length == 4 || length == 3 {
                    // Looks like the hhmm format
                    TimeZoneComposer::set_absolute_hour(&raw mut tz, n / 100);
                    TimeZoneComposer::set_absolute_minute(&raw mut tz, n % 100);
                } else {
                    // No need to accept time zones like GMT-12345
                    return false;
                }
            } else if (DateToken::is_ascii_sign(&raw mut token)
                || DateToken::is_symbol_with_symbol(&raw mut token, b')' as i8))
                && has_read_number
            {
                // Extra sign or ')' is illegal if a number has been read.
                return false;
            } else {
                // Ignore other characters and whitespace.
            }
            token = DateStringTokenizer::<Char>::next(&raw mut scanner);
        }
        let success = DayComposer::write(&raw mut day, out)
            && TimeComposer::write(&raw mut time, out)
            && TimeZoneComposer::write(&raw mut tz, out);
        if legacy_parser && success {
            Isolate::count_usage(isolate, UseCounterFeature::LegacyDateParser);
        }
        success
    }

    /// Tries to parse an ES5 Date Time String. Returns the next token
    /// to continue with in the legacy date string parser. If parsing is
    /// complete, returns DateToken::end_of_input(). If terminally unsuccessful,
    /// returns DateToken::invalid(). Otherwise parsing continues in the
    /// legacy parser.
    pub unsafe fn parse_es5_date_time<Char: Copy>(
        scanner: *mut DateStringTokenizer<Char>,
        day: *mut DayComposer,
        time: *mut TimeComposer,
        tz: *mut TimeZoneComposer,
    ) -> DateToken
    where
        InputReader<Char>: Next,
    {
        // Parse mandatory date string: [('-'|'+')yy]yyyy[':'MM[':'DD]]
        if DateToken::is_ascii_sign(&mut DateStringTokenizer::<Char>::peek(scanner)) {
            // Keep the sign token, so we can pass it back to the legacy
            // parser if we don't use it.
            let mut sign_token = DateStringTokenizer::<Char>::next(scanner);
            if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 6) {
                return sign_token;
            }
            let sign = DateToken::ascii_sign(&raw mut sign_token);
            let year = DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner));
            if sign < 0 && year == 0 {
                return sign_token;
            }
            DayComposer::add(day, sign.wrapping_mul(year));
        } else if DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 4) {
            DayComposer::add(day, DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)));
        } else {
            return DateStringTokenizer::<Char>::next(scanner);
        }
        if DateStringTokenizer::<Char>::skip_symbol(scanner, b'-' as i8) {
            if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 2)
                || !DayComposer::is_month(DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)))
            {
                return DateStringTokenizer::<Char>::next(scanner);
            }
            DayComposer::add(day, DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)));
            if DateStringTokenizer::<Char>::skip_symbol(scanner, b'-' as i8) {
                if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 2)
                    || !DayComposer::is_day(DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)))
                {
                    return DateStringTokenizer::<Char>::next(scanner);
                }
                DayComposer::add(day, DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)));
            }
        }
        // Check for optional time string: 'T'HH':'mm[':'ss['.'sss]]Z
        if !DateToken::is_keyword_type(&mut DateStringTokenizer::<Char>::peek(scanner), KeywordType::TIME_SEPARATOR) {
            if !DateToken::is_end_of_input(&mut DateStringTokenizer::<Char>::peek(scanner)) {
                return DateStringTokenizer::<Char>::next(scanner);
            }
        } else {
            // ES5 Date Time String time part is present.
            DateStringTokenizer::<Char>::next(scanner);
            if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 2)
                || !Self::between(DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)), 0, 24)
            {
                return DateToken::invalid();
            }
            // Allow 24:00[:00[.000]], but no other time starting with 24.
            let hour_is_24 = DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)) == 24;
            TimeComposer::add(time, DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)));
            if !DateStringTokenizer::<Char>::skip_symbol(scanner, b':' as i8) {
                return DateToken::invalid();
            }
            if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 2)
                || !TimeComposer::is_minute(DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)))
                || (hour_is_24 && DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)) > 0)
            {
                return DateToken::invalid();
            }
            TimeComposer::add(time, DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)));
            if DateStringTokenizer::<Char>::skip_symbol(scanner, b':' as i8) {
                if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 2)
                    || !TimeComposer::is_second(DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)))
                    || (hour_is_24 && DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)) > 0)
                {
                    return DateToken::invalid();
                }
                TimeComposer::add(time, DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)));
                if DateStringTokenizer::<Char>::skip_symbol(scanner, b'.' as i8) {
                    if !DateToken::is_number(&mut DateStringTokenizer::<Char>::peek(scanner))
                        || (hour_is_24 && DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)) > 0)
                    {
                        return DateToken::invalid();
                    }
                    // Allow more or less than the mandated three digits.
                    TimeComposer::add(time, Self::read_milliseconds(DateStringTokenizer::<Char>::next(scanner)));
                }
            }
            // Check for optional timezone designation: 'Z' | ('+'|'-')hh':'mm
            if DateToken::is_keyword_z(&mut DateStringTokenizer::<Char>::peek(scanner)) {
                DateStringTokenizer::<Char>::next(scanner);
                TimeZoneComposer::set(tz, 0);
            } else if DateToken::is_symbol_with_symbol(&mut DateStringTokenizer::<Char>::peek(scanner), b'+' as i8)
                || DateToken::is_symbol_with_symbol(&mut DateStringTokenizer::<Char>::peek(scanner), b'-' as i8)
            {
                TimeZoneComposer::set_sign(
                    tz,
                    if DateToken::symbol(&mut DateStringTokenizer::<Char>::next(scanner)) as u8 == b'+' {
                        1
                    } else {
                        -1
                    },
                );
                if DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 4) {
                    // hhmm extension syntax.
                    let hourmin = DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner));
                    let hour = hourmin / 100;
                    let min = hourmin % 100;
                    if !TimeComposer::is_hour(hour) || !TimeComposer::is_minute(min) {
                        return DateToken::invalid();
                    }
                    TimeZoneComposer::set_absolute_hour(tz, hour);
                    TimeZoneComposer::set_absolute_minute(tz, min);
                } else {
                    // hh:mm standard syntax.
                    if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 2)
                        || !TimeComposer::is_hour(DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)))
                    {
                        return DateToken::invalid();
                    }
                    TimeZoneComposer::set_absolute_hour(
                        tz,
                        DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)),
                    );
                    if !DateStringTokenizer::<Char>::skip_symbol(scanner, b':' as i8) {
                        return DateToken::invalid();
                    }
                    if !DateToken::is_fixed_length_number(&mut DateStringTokenizer::<Char>::peek(scanner), 2)
                        || !TimeComposer::is_minute(DateToken::number(&mut DateStringTokenizer::<Char>::peek(scanner)))
                    {
                        return DateToken::invalid();
                    }
                    TimeZoneComposer::set_absolute_minute(
                        tz,
                        DateToken::number(&mut DateStringTokenizer::<Char>::next(scanner)),
                    );
                }
            }
            if !DateToken::is_end_of_input(&mut DateStringTokenizer::<Char>::peek(scanner)) {
                return DateToken::invalid();
            }
        }
        // Successfully parsed ES5 Date Time String.
        // https://tc39.es/ecma262/#sec-date-time-string-format Date Time String
        // Format "When the time zone offset is absent, date-only forms are
        // interpreted
        //  as a UTC time and date-time forms are interpreted as a local time."
        if TimeZoneComposer::is_empty(tz) && TimeComposer::is_empty(time) {
            TimeZoneComposer::set(tz, 0);
        }
        DayComposer::set_iso_date(day);
        DateToken::end_of_input()
    }
}

pub trait Next: Sized {
    unsafe fn next(this: *mut Self);
}

impl DayComposer {
    pub unsafe fn write(this: *mut Self, output: *mut f64) -> bool {
        if (*this).index < 1 {
            return false;
        }
        // Day and month defaults to 1.
        while (*this).index < Self::SIZE {
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            *(&raw mut (*this).comp as *mut i32).offset(v as isize) = 1;
        }
        let mut year: i32 = 0; // Default year is 0 (=> 2000) for KJS compatibility.
        let month: i32;
        let day: i32;
        if (*this).named_month == DateParser::NONE {
            if (*this).is_iso_date || ((*this).index == 3 && !Self::is_day((*this).comp[0])) {
                // YMD
                year = (*this).comp[0];
                month = (*this).comp[1];
                day = (*this).comp[2];
            } else {
                // MD(Y)
                month = (*this).comp[0];
                day = (*this).comp[1];
                if (*this).index == 3 {
                    year = (*this).comp[2];
                }
            }
        } else {
            month = (*this).named_month;
            if (*this).index == 1 {
                // MD or DM
                day = (*this).comp[0];
            } else if !Self::is_day((*this).comp[0]) {
                // YMD, MYD, or YDM
                year = (*this).comp[0];
                day = (*this).comp[1];
            } else {
                // DMY, MDY, or DYM
                day = (*this).comp[0];
                year = (*this).comp[1];
            }
        }
        if !(*this).is_iso_date {
            if DateParser::between(year, 0, 49) {
                year = year.wrapping_add(2000);
            } else if DateParser::between(year, 50, 99) {
                year = year.wrapping_add(1900);
            }
        }
        if !Smi::is_valid::<i32>(year) || !Self::is_month(month) || !Self::is_day(day) {
            return false;
        }
        *output.offset(DateParser::YEAR as isize) = year as f64;
        *output.offset(DateParser::MONTH as isize) = month.wrapping_sub(1) as f64; // 0-based
        *output.offset(DateParser::DAY as isize) = day as f64;
        true
    }
}

impl TimeComposer {
    pub unsafe fn write(this: *mut Self, output: *mut f64) -> bool {
        // All time slots default to 0
        while (*this).index < Self::SIZE {
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            *(&raw mut (*this).comp as *mut i32).offset(v as isize) = 0;
        }
        let hour = &raw mut (*this).comp[0];
        let minute = &raw mut (*this).comp[1];
        let second = &raw mut (*this).comp[2];
        let millisecond = &raw mut (*this).comp[3];
        if (*this).hour_offset != DateParser::NONE {
            if !Self::is_hour12(*hour) {
                return false;
            }
            *hour %= 12;
            *hour = (*hour).wrapping_add((*this).hour_offset);
        }
        if !Self::is_hour(*hour)
            || !Self::is_minute(*minute)
            || !Self::is_second(*second)
            || !Self::is_millisecond(*millisecond)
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

impl TimeZoneComposer {
    pub unsafe fn write(this: *mut Self, output: *mut f64) -> bool {
        if (*this).sign != DateParser::NONE {
            if (*this).hour == DateParser::NONE {
                (*this).hour = 0;
            }
            if (*this).minute == DateParser::NONE {
                (*this).minute = 0;
            }
            // Avoid signed integer overflow (undefined behavior) by doing unsigned
            // arithmetic.
            let total_seconds_unsigned =
                ((*this).hour as u32).wrapping_mul(3600).wrapping_add(((*this).minute as u32).wrapping_mul(60));
            if total_seconds_unsigned > Smi::MAX_VALUE as u32 {
                return false;
            }
            let mut total_seconds = total_seconds_unsigned as i32;
            if (*this).sign < 0 {
                total_seconds = total_seconds.wrapping_neg();
            }
            *output.offset(DateParser::UTC_OFFSET as isize) = total_seconds as f64;
        } else {
            *output.offset(DateParser::UTC_OFFSET as isize) = f64::NAN;
        }
        true
    }
}

pub static KEYWORD_TABLE_ARRAY: rt::Const<[[i8; 5]; 28]> = rt::Const::new([
    [b'j' as i8, b'a' as i8, b'n' as i8, KeywordType::MONTH_NAME as i8, 1],
    [b'f' as i8, b'e' as i8, b'b' as i8, KeywordType::MONTH_NAME as i8, 2],
    [b'm' as i8, b'a' as i8, b'r' as i8, KeywordType::MONTH_NAME as i8, 3],
    [b'a' as i8, b'p' as i8, b'r' as i8, KeywordType::MONTH_NAME as i8, 4],
    [b'm' as i8, b'a' as i8, b'y' as i8, KeywordType::MONTH_NAME as i8, 5],
    [b'j' as i8, b'u' as i8, b'n' as i8, KeywordType::MONTH_NAME as i8, 6],
    [b'j' as i8, b'u' as i8, b'l' as i8, KeywordType::MONTH_NAME as i8, 7],
    [b'a' as i8, b'u' as i8, b'g' as i8, KeywordType::MONTH_NAME as i8, 8],
    [b's' as i8, b'e' as i8, b'p' as i8, KeywordType::MONTH_NAME as i8, 9],
    [b'o' as i8, b'c' as i8, b't' as i8, KeywordType::MONTH_NAME as i8, 10],
    [b'n' as i8, b'o' as i8, b'v' as i8, KeywordType::MONTH_NAME as i8, 11],
    [b'd' as i8, b'e' as i8, b'c' as i8, KeywordType::MONTH_NAME as i8, 12],
    [b'a' as i8, b'm' as i8, 0, KeywordType::AM_PM as i8, 0],
    [b'p' as i8, b'm' as i8, 0, KeywordType::AM_PM as i8, 12],
    [b'u' as i8, b't' as i8, 0, KeywordType::TIME_ZONE_NAME as i8, 0],
    [b'u' as i8, b't' as i8, b'c' as i8, KeywordType::TIME_ZONE_NAME as i8, 0],
    [b'z' as i8, 0, 0, KeywordType::TIME_ZONE_NAME as i8, 0],
    [b'g' as i8, b'm' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, 0],
    [b'c' as i8, b'd' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -5],
    [b'c' as i8, b's' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -6],
    [b'e' as i8, b'd' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -4],
    [b'e' as i8, b's' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -5],
    [b'm' as i8, b'd' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -6],
    [b'm' as i8, b's' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -7],
    [b'p' as i8, b'd' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -7],
    [b'p' as i8, b's' as i8, b't' as i8, KeywordType::TIME_ZONE_NAME as i8, -8],
    [b't' as i8, 0, 0, KeywordType::TIME_SEPARATOR as i8, 0],
    [0, 0, 0, KeywordType::INVALID as i8, 0],
]);

impl KeywordTable {
    /// Look up a word in the keyword table and return an index.
    /// 'pre' contains a prefix of the word, zero-padded to size PREFIX_LENGTH
    /// and 'len' is the word length.
    /// We could use perfect hashing here, but this is not a bottleneck.
    pub unsafe fn lookup(pre: *const u32, len: i32) -> i32 {
        let mut i: i32 = 0;
        while (*(&raw const (*KEYWORD_TABLE_ARRAY.p())[0]).offset(i as isize))[Self::TYPE_OFFSET as usize] as i32
            != KeywordType::INVALID as i32
        {
            let mut j: i32 = 0;
            while j < Self::PREFIX_LENGTH
                && *pre.offset(j as isize)
                    == *((&raw const (*KEYWORD_TABLE_ARRAY.p())[0]).offset(i as isize) as *const i8).offset(j as isize)
                        as u32
            {
                j += 1;
            }
            // Check if we have a match and the length is legal.
            // Word longer than keyword is only allowed for month names.
            if j == Self::PREFIX_LENGTH
                && (len <= Self::PREFIX_LENGTH
                    || (*(&raw const (*KEYWORD_TABLE_ARRAY.p())[0]).offset(i as isize))[Self::TYPE_OFFSET as usize]
                        as i32
                        == KeywordType::MONTH_NAME as i32)
            {
                return i;
            }
            i = i.wrapping_add(1);
        }
        i
    }
}

impl DateParser {
    pub unsafe fn read_milliseconds(mut token: DateToken) -> i32 {
        // Read first three significant digits of the original numeral,
        // as inferred from the value and the number of digits.
        // I.e., use the number of digits to see if there were
        // leading zeros.
        let mut number = DateToken::number(&raw mut token);
        let mut length = DateToken::length(&raw mut token);
        if length < 3 {
            // Less than three digits. Multiply to put most significant digit
            // in hundreds position.
            if length == 1 {
                number = number.wrapping_mul(100);
            } else if length == 2 {
                number = number.wrapping_mul(10);
            }
        } else if length > 3 {
            if length > Self::MAX_SIGNIFICANT_DIGITS {
                length = Self::MAX_SIGNIFICANT_DIGITS;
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
