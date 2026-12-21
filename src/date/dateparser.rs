// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/date/dateparser-inl.h, src/date/dateparser.cc, src/date/dateparser.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::base::vector::Vector;
use crate::src::common::globals::MAX_INT;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::smi::Smi;
use crate::src::strings::char_predicates::{
    ascii_alpha_to_lower, is_decimal_digit, is_white_space, is_white_space_or_line_terminator,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub buffer: Vector<Char>,
    pub ch: u32,
}

impl<Char: Copy> InputReader<Char> {
    #[inline]
    pub unsafe fn new(s: Vector<Char>) -> Self
    where
        Self: Next,
    {
        let this = Self { index: 0, buffer: s, ch: 0 };
        <Self as Next>::next(&this);
        this
    }

    #[inline]
    pub unsafe fn position(&self) -> i32 { self.index }

    /// Read a string of digits as an unsigned number. Cap value at
    /// MAX_SIGNIFICANT_DIGITS, but skip remaining digits if the numeral
    /// is longer.
    #[inline]
    pub unsafe fn read_unsigned_numeral(&self) -> i32
    where
        Self: Next,
    {
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        // First, skip leading zeros
        while self.ch == b'0' as u32 {
            <Self as Next>::next(self);
        }
        // And then, do the conversion
        while self.is_ascii_digit() {
            if i < DateParser::MAX_SIGNIFICANT_DIGITS {
                n = n.wrapping_mul(10).wrapping_add(self.ch as i32).wrapping_sub(b'0' as i32);
            }
            i = i.wrapping_add(1);
            <Self as Next>::next(self);
        }
        n
    }

    /// Read a word (sequence of chars. >= 'A'), fill the given buffer with a
    /// lower-case prefix, and pad any remainder of the buffer with zeroes.
    /// Return word length.
    #[inline]
    pub unsafe fn read_word(&self, prefix: Ptr<u32>, prefix_size: i32) -> i32
    where
        Self: Next,
    {
        let mut len: i32 = 0;
        while self.is_ascii_alpha_or_above() && !self.is_white_space_char() {
            if len < prefix_size {
                *prefix.offset(len as isize).m() = ascii_alpha_to_lower(self.ch) as u32;
            }
            <Self as Next>::next(self);
            len = len.wrapping_add(1);
        }
        for i in len..prefix_size {
            *prefix.offset(i as isize).m() = 0;
        }
        len
    }

    /// The skip methods return whether they actually skipped something.
    #[inline]
    pub unsafe fn skip(&self, c: u32) -> bool
    where
        Self: Next,
    {
        if self.ch == c {
            <Self as Next>::next(self);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_end(&self) -> bool { self.ch == 0 }

    #[inline]
    pub unsafe fn is_ascii_digit(&self) -> bool { is_decimal_digit(self.ch) }

    #[inline]
    pub unsafe fn is_ascii_alpha_or_above(&self) -> bool { self.ch >= b'A' as u32 }

    #[inline]
    pub unsafe fn is_white_space_char(&self) -> bool { is_white_space(self.ch) }

    #[inline]
    pub unsafe fn skip_white_space(&self) -> bool
    where
        Self: Next,
    {
        if is_white_space_or_line_terminator(self.ch) {
            <Self as Next>::next(self);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn skip_parentheses(&self) -> bool
    where
        Self: Next,
    {
        if self.ch != b'(' as u32 {
            return false;
        }
        let mut balance: i32 = 0;
        loop {
            if self.ch == b')' as u32 {
                balance = balance.wrapping_sub(1);
            } else if self.ch == b'(' as u32 {
                balance = balance.wrapping_add(1);
            }
            <Self as Next>::next(self);
            if !(balance > 0 && self.ch != 0) {
                break;
            }
        }
        true
    }
}

impl InputReader<u8> {
    /// Advance to the next character of the string.
    #[inline]
    pub unsafe fn next(&self) {
        self.m().ch =
            if self.index < self.buffer.length() { *self.buffer.index(self.index as usize) as i32 } else { 0i32 }
                as u32;
        self.m().index = self.index.wrapping_add(1);
    }
}

impl InputReader<u16> {
    #[inline]
    pub unsafe fn next(&self) {
        self.m().ch =
            if self.index < self.buffer.length() { *self.buffer.index(self.index as usize) as i32 } else { 0i32 }
                as u32;
        self.m().index = self.index.wrapping_add(1);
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
    pub unsafe fn is_invalid(&self) -> bool { self.tag == TagType::InvalidTokenTag as i32 }

    #[inline]
    pub unsafe fn is_number(&self) -> bool { self.tag == TagType::NumberTag as i32 }

    #[inline]
    pub unsafe fn is_symbol(&self) -> bool { self.tag == TagType::SymbolTag as i32 }

    #[inline]
    pub unsafe fn is_white_space(&self) -> bool { self.tag == TagType::WhiteSpaceTag as i32 }

    #[inline]
    pub unsafe fn is_end_of_input(&self) -> bool { self.tag == TagType::EndOfInputTag as i32 }

    #[inline]
    pub unsafe fn is_keyword(&self) -> bool { self.tag >= TagType::KeywordTagStart as i32 }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length }

    #[inline]
    // DCHECK(is_number());
    pub unsafe fn number(&self) -> i32 { self.value }

    #[inline]
    // DCHECK(is_keyword());
    pub unsafe fn keyword_type(&self) -> KeywordType { KeywordType::from_raw(self.tag as u32) }

    #[inline]
    // DCHECK(is_keyword());
    pub unsafe fn keyword_value(&self) -> i32 { self.value }

    #[inline]
    // DCHECK(is_symbol());
    pub unsafe fn symbol(&self) -> i8 { self.value as i8 }

    #[inline]
    pub unsafe fn is_symbol_with_symbol(&self, symbol: i8) -> bool { self.is_symbol() && self.symbol() == symbol }

    #[inline]
    pub unsafe fn is_keyword_type(&self, tag: KeywordType) -> bool { self.tag == tag as i32 }

    #[inline]
    pub unsafe fn is_fixed_length_number(&self, length: i32) -> bool { self.is_number() && self.length == length }

    #[inline]
    pub unsafe fn is_ascii_sign(&self) -> bool {
        self.tag == TagType::SymbolTag as i32 && (self.value == b'-' as i32 || self.value == b'+' as i32)
    }

    #[inline]
    // DCHECK(is_ascii_sign());
    pub unsafe fn ascii_sign(&self) -> i32 { 44i32.wrapping_sub(self.value) }

    #[inline]
    pub unsafe fn is_keyword_z(&self) -> bool {
        self.is_keyword_type(KeywordType::TIME_ZONE_NAME) && self.length == 1 && self.value == 0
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
    pub in_: Ptr<InputReader<Char>>,
    pub next: DateToken,
}

impl<Char: Copy> DateStringTokenizer<Char> {
    #[inline]
    pub unsafe fn new(in_: Ptr<InputReader<Char>>) -> Self
    where
        InputReader<Char>: Next,
    {
        let mut this = Self { in_, next: rt::room!(DateToken) };
        this.next = this.scan();
        this
    }

    #[inline]
    pub unsafe fn next(&self) -> DateToken
    where
        InputReader<Char>: Next,
    {
        let result = self.next;
        self.m().next = self.scan();
        result
    }

    #[inline]
    pub unsafe fn peek(&self) -> DateToken { self.next }

    #[inline]
    pub unsafe fn skip_symbol(&self, symbol: i8) -> bool
    where
        InputReader<Char>: Next,
    {
        if self.next.is_symbol_with_symbol(symbol) {
            self.m().next = self.scan();
            return true;
        }
        false
    }

    pub unsafe fn scan(&self) -> DateToken
    where
        InputReader<Char>: Next,
    {
        let pre_pos = self.in_.position();
        if self.in_.is_end() {
            return DateToken::end_of_input();
        }
        if self.in_.is_ascii_digit() {
            let n = self.in_.read_unsigned_numeral();
            let length = self.in_.position().wrapping_sub(pre_pos);
            return DateToken::number_with_value(n, length);
        }
        if self.in_.skip(b':' as u32) {
            return DateToken::symbol_with_symbol(b':' as i8);
        }
        if self.in_.skip(b'-' as u32) {
            return DateToken::symbol_with_symbol(b'-' as i8);
        }
        if self.in_.skip(b'+' as u32) {
            return DateToken::symbol_with_symbol(b'+' as i8);
        }
        if self.in_.skip(b'.' as u32) {
            return DateToken::symbol_with_symbol(b'.' as i8);
        }
        if self.in_.skip(b')' as u32) {
            return DateToken::symbol_with_symbol(b')' as i8);
        }
        if self.in_.is_ascii_alpha_or_above() && !self.in_.is_white_space_char() {
            // DCHECK_EQ(KeywordTable::PREFIX_LENGTH, 3);
            let mut buffer: [u32; 3] = [0, 0, 0];
            let length = self.in_.read_word(buffer.p().cast(), 3);
            let index = DateParserKeywordTable::lookup(buffer.p().cast(), length);
            return DateToken::keyword(
                DateParserKeywordTable::get_type(index),
                DateParserKeywordTable::get_value(index),
                length,
            );
        }
        if self.in_.skip_white_space() {
            return DateToken::white_space(self.in_.position().wrapping_sub(pre_pos));
        }
        if self.in_.skip_parentheses() {
            return DateToken::unknown();
        }
        <InputReader<Char> as Next>::next(&self.in_);
        DateToken::unknown()
    }
}

/// KeywordTable maps names of months, time zones, am/pm to numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateParserKeywordTable {
    pub _empty: u8,
}

impl DateParserKeywordTable {
    /// Get the type of the keyword at index i.
    #[inline]
    pub unsafe fn get_type(i: i32) -> KeywordType {
        KeywordType::from_raw(
            KEYWORD_TABLE_ARRAY.p().cast::<[i8; 5]>().offset(i as isize)[Self::TYPE_OFFSET as usize] as u32,
        )
    }

    /// Get the value of the keyword at index i.
    #[inline]
    pub unsafe fn get_value(i: i32) -> i32 {
        KEYWORD_TABLE_ARRAY.p().cast::<[i8; 5]>().offset(i as isize)[Self::VALUE_OFFSET as usize] as i32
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
    pub unsafe fn set(&self, offset_in_hours: i32) {
        self.m().sign = if offset_in_hours < 0 { -1 } else { 1 };
        self.m().hour = offset_in_hours.wrapping_mul(self.sign);
        self.m().minute = 0;
    }

    #[inline]
    pub unsafe fn set_sign(&self, sign: i32) { self.m().sign = if sign < 0 { -1 } else { 1 }; }

    #[inline]
    pub unsafe fn set_absolute_hour(&self, hour: i32) { self.m().hour = hour; }

    #[inline]
    pub unsafe fn set_absolute_minute(&self, minute: i32) { self.m().minute = minute; }

    #[inline]
    pub unsafe fn is_expecting(self, n: i32) -> bool {
        self.hour != DateParser::NONE && self.minute == DateParser::NONE && TimeComposer::is_minute(n)
    }

    #[inline]
    pub unsafe fn is_utc(self) -> bool { self.hour == 0 && self.minute == 0 }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.hour == DateParser::NONE }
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
    pub unsafe fn is_empty(&self) -> bool { self.index == 0 }

    #[inline]
    pub unsafe fn is_expecting(&self, n: i32) -> bool {
        (self.index == 1 && Self::is_minute(n))
            || (self.index == 2 && Self::is_second(n))
            || (self.index == 3 && Self::is_millisecond(n))
    }

    #[inline]
    pub unsafe fn add(&self, n: i32) -> bool {
        if self.index < Self::SIZE {
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            *self.comp.p().cast::<i32>().offset(v as isize).m() = n;
            true
        } else {
            false
        }
    }

    #[inline]
    pub unsafe fn add_final(&self, n: i32) -> bool {
        if !self.add(n) {
            return false;
        }
        while self.index < Self::SIZE {
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            *self.comp.p().cast::<i32>().offset(v as isize).m() = 0;
        }
        true
    }

    #[inline]
    pub unsafe fn set_hour_offset(&self, n: i32) { self.m().hour_offset = n; }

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
    pub unsafe fn is_empty(&self) -> bool { self.index == 0 }

    #[inline]
    pub unsafe fn add(&self, n: i32) -> bool {
        if self.index < Self::SIZE {
            *self.comp.p().cast::<i32>().offset(self.index as isize).m() = n;
            self.m().index = self.index.wrapping_add(1);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn set_named_month(&self, n: i32) { self.m().named_month = n; }

    #[inline]
    pub unsafe fn set_iso_date(&self) { self.m().is_iso_date = true; }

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

rt::forward!(InputReader<u8> as Next: next(&self) = Self::next);
rt::forward!(InputReader<u16> as Next: next(&self) = Self::next);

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
    pub unsafe fn parse<Char: Copy>(isolate: Ptr<Isolate>, str_: Vector<Char>, out: Ptr<f64>) -> bool
    where
        InputReader<Char>: Next,
    {
        let mut in_ = InputReader::<Char>::new(str_);
        let mut scanner = DateStringTokenizer::<Char>::new(in_.p());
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
        let next_unhandled_token = Self::parse_es5_date_time(scanner.p(), day.p(), time.p(), tz.p());
        if next_unhandled_token.is_invalid() {
            return false;
        }
        let mut has_read_number = !day.is_empty();
        // If there's anything left, continue with the legacy parser.
        let mut legacy_parser = false;
        let mut token = next_unhandled_token;
        while !token.is_end_of_input() {
            if token.is_number() {
                legacy_parser = true;
                has_read_number = true;
                let mut n = token.number();
                if scanner.skip_symbol(b':' as i8) {
                    if scanner.skip_symbol(b':' as i8) {
                        // n + "::"
                        if !time.is_empty() {
                            return false;
                        }
                        time.add(n);
                        time.add(0);
                    } else {
                        // n + ":"
                        if !time.add(n) {
                            return false;
                        }
                        if Ptr::to(&mut scanner.peek()).is_symbol_with_symbol(b'.' as i8) {
                            scanner.next();
                        }
                    }
                } else if scanner.skip_symbol(b'.' as i8) && time.is_expecting(n) {
                    time.add(n);
                    if !Ptr::to(&mut scanner.peek()).is_number() {
                        return false;
                    }
                    let ms = Self::read_milliseconds(scanner.next());
                    if ms < 0 {
                        return false;
                    }
                    time.add_final(ms);
                } else if tz.is_expecting(n) {
                    tz.set_absolute_minute(n);
                } else if time.is_expecting(n) {
                    time.add_final(n);
                    // Require end, white space, "Z", "+" or "-" immediately after
                    // finalizing time.
                    let peek = scanner.peek();
                    if !peek.is_end_of_input()
                        && !peek.is_white_space()
                        && !peek.is_keyword_z()
                        && !peek.is_ascii_sign()
                    {
                        return false;
                    }
                } else {
                    if !day.add(n) {
                        return false;
                    }
                    scanner.skip_symbol(b'-' as i8);
                }
            } else if token.is_keyword() {
                legacy_parser = true;
                // Parse a "word" (sequence of chars. >= 'A').
                let type_ = token.keyword_type();
                let value = token.keyword_value();
                if matches!(type_, KeywordType::AM_PM) && !time.is_empty() {
                    time.set_hour_offset(value);
                } else if matches!(type_, KeywordType::MONTH_NAME) {
                    day.set_named_month(value);
                    scanner.skip_symbol(b'-' as i8);
                } else if matches!(type_, KeywordType::TIME_ZONE_NAME) && has_read_number {
                    tz.set(value);
                } else {
                    // Garbage words are illegal if a number has been read.
                    if has_read_number {
                        return false;
                    }
                    // The first number has to be separated from garbage words by
                    // whitespace or other separators.
                    if Ptr::to(&mut scanner.peek()).is_number() {
                        return false;
                    }
                }
            } else if token.is_ascii_sign() && (tz.is_utc() || !time.is_empty()) {
                legacy_parser = true;
                // Parse UTC offset (only after UTC or time).
                tz.set_sign(token.ascii_sign());
                // The following number may be empty.
                let mut n: i32 = 0;
                let mut length: i32 = 0;
                if Ptr::to(&mut scanner.peek()).is_number() {
                    let next_token = scanner.next();
                    length = next_token.length();
                    n = next_token.number();
                }
                has_read_number = true;
                if Ptr::to(&mut scanner.peek()).is_symbol_with_symbol(b':' as i8) {
                    tz.set_absolute_hour(n);
                    // TODO(littledan): Use minutes as part of timezone?
                    tz.set_absolute_minute(Self::NONE);
                } else if length == 2 || length == 1 {
                    // Handle time zones like GMT-8
                    tz.set_absolute_hour(n);
                    tz.set_absolute_minute(0);
                } else if length == 4 || length == 3 {
                    // Looks like the hhmm format
                    tz.set_absolute_hour(n / 100);
                    tz.set_absolute_minute(n % 100);
                } else {
                    // No need to accept time zones like GMT-12345
                    return false;
                }
            } else if (token.is_ascii_sign() || token.is_symbol_with_symbol(b')' as i8)) && has_read_number {
                // Extra sign or ')' is illegal if a number has been read.
                return false;
            } else {
                // Ignore other characters and whitespace.
            }
            token = scanner.next();
        }
        let success = day.write(out) && time.write(out) && tz.write(out);
        if legacy_parser && success {
            isolate.count_usage(UseCounterFeature::LegacyDateParser);
        }
        success
    }

    /// Tries to parse an ES5 Date Time String. Returns the next token
    /// to continue with in the legacy date string parser. If parsing is
    /// complete, returns DateToken::end_of_input(). If terminally unsuccessful,
    /// returns DateToken::invalid(). Otherwise parsing continues in the
    /// legacy parser.
    pub unsafe fn parse_es5_date_time<Char: Copy>(
        scanner: Ptr<DateStringTokenizer<Char>>,
        day: Ptr<DayComposer>,
        time: Ptr<TimeComposer>,
        tz: Ptr<TimeZoneComposer>,
    ) -> DateToken
    where
        InputReader<Char>: Next,
    {
        // DCHECK(day->is_empty());
        // DCHECK(time->is_empty());
        // DCHECK(tz->is_empty());
        // Parse mandatory date string: [('-'|'+')yy]yyyy[':'MM[':'DD]]
        if Ptr::to(&mut scanner.peek()).is_ascii_sign() {
            // Keep the sign token, so we can pass it back to the legacy
            // parser if we don't use it.
            let sign_token = scanner.next();
            if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(6) {
                return sign_token;
            }
            let sign = sign_token.ascii_sign();
            let year = Ptr::to(&mut scanner.next()).number();
            if sign < 0 && year == 0 {
                return sign_token;
            }
            (*day).add(sign.wrapping_mul(year));
        } else if Ptr::to(&mut scanner.peek()).is_fixed_length_number(4) {
            (*day).add(Ptr::to(&mut scanner.next()).number());
        } else {
            return scanner.next();
        }
        if scanner.skip_symbol(b'-' as i8) {
            if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(2)
                || !DayComposer::is_month(Ptr::to(&mut scanner.peek()).number())
            {
                return scanner.next();
            }
            (*day).add(Ptr::to(&mut scanner.next()).number());
            if scanner.skip_symbol(b'-' as i8) {
                if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(2)
                    || !DayComposer::is_day(Ptr::to(&mut scanner.peek()).number())
                {
                    return scanner.next();
                }
                (*day).add(Ptr::to(&mut scanner.next()).number());
            }
        }
        // Check for optional time string: 'T'HH':'mm[':'ss['.'sss]]Z
        if !Ptr::to(&mut scanner.peek()).is_keyword_type(KeywordType::TIME_SEPARATOR) {
            if !Ptr::to(&mut scanner.peek()).is_end_of_input() {
                return scanner.next();
            }
        } else {
            // ES5 Date Time String time part is present.
            scanner.next();
            if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(2)
                || !Self::between(Ptr::to(&mut scanner.peek()).number(), 0, 24)
            {
                return DateToken::invalid();
            }
            // Allow 24:00[:00[.000]], but no other time starting with 24.
            let hour_is_24 = Ptr::to(&mut scanner.peek()).number() == 24;
            (*time).add(Ptr::to(&mut scanner.next()).number());
            if !scanner.skip_symbol(b':' as i8) {
                return DateToken::invalid();
            }
            if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(2)
                || !TimeComposer::is_minute(Ptr::to(&mut scanner.peek()).number())
                || (hour_is_24 && Ptr::to(&mut scanner.peek()).number() > 0)
            {
                return DateToken::invalid();
            }
            (*time).add(Ptr::to(&mut scanner.next()).number());
            if scanner.skip_symbol(b':' as i8) {
                if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(2)
                    || !TimeComposer::is_second(Ptr::to(&mut scanner.peek()).number())
                    || (hour_is_24 && Ptr::to(&mut scanner.peek()).number() > 0)
                {
                    return DateToken::invalid();
                }
                (*time).add(Ptr::to(&mut scanner.next()).number());
                if scanner.skip_symbol(b'.' as i8) {
                    if !Ptr::to(&mut scanner.peek()).is_number()
                        || (hour_is_24 && Ptr::to(&mut scanner.peek()).number() > 0)
                    {
                        return DateToken::invalid();
                    }
                    // Allow more or less than the mandated three digits.
                    (*time).add(Self::read_milliseconds(scanner.next()));
                }
            }
            // Check for optional timezone designation: 'Z' | ('+'|'-')hh':'mm
            if Ptr::to(&mut scanner.peek()).is_keyword_z() {
                scanner.next();
                tz.set(0);
            } else if Ptr::to(&mut scanner.peek()).is_symbol_with_symbol(b'+' as i8)
                || Ptr::to(&mut scanner.peek()).is_symbol_with_symbol(b'-' as i8)
            {
                tz.set_sign(if Ptr::to(&mut scanner.next()).symbol() as u8 == b'+' { 1 } else { -1 });
                if Ptr::to(&mut scanner.peek()).is_fixed_length_number(4) {
                    // hhmm extension syntax.
                    let hourmin = Ptr::to(&mut scanner.next()).number();
                    let hour = hourmin / 100;
                    let min = hourmin % 100;
                    if !TimeComposer::is_hour(hour) || !TimeComposer::is_minute(min) {
                        return DateToken::invalid();
                    }
                    tz.set_absolute_hour(hour);
                    tz.set_absolute_minute(min);
                } else {
                    // hh:mm standard syntax.
                    if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(2)
                        || !TimeComposer::is_hour(Ptr::to(&mut scanner.peek()).number())
                    {
                        return DateToken::invalid();
                    }
                    tz.set_absolute_hour(Ptr::to(&mut scanner.next()).number());
                    if !scanner.skip_symbol(b':' as i8) {
                        return DateToken::invalid();
                    }
                    if !Ptr::to(&mut scanner.peek()).is_fixed_length_number(2)
                        || !TimeComposer::is_minute(Ptr::to(&mut scanner.peek()).number())
                    {
                        return DateToken::invalid();
                    }
                    tz.set_absolute_minute(Ptr::to(&mut scanner.next()).number());
                }
            }
            if !Ptr::to(&mut scanner.peek()).is_end_of_input() {
                return DateToken::invalid();
            }
        }
        // Successfully parsed ES5 Date Time String.
        // https://tc39.es/ecma262/#sec-date-time-string-format Date Time String
        // Format "When the time zone offset is absent, date-only forms are
        // interpreted
        //  as a UTC time and date-time forms are interpreted as a local time."
        if tz.is_empty() && time.is_empty() {
            tz.set(0);
        }
        day.set_iso_date();
        DateToken::end_of_input()
    }
}

pub trait Next: Sized {
    unsafe fn next(&self);
}

impl DayComposer {
    pub unsafe fn write(&self, output: Ptr<f64>) -> bool {
        if self.index < 1 {
            return false;
        }
        // Day and month defaults to 1.
        while self.index < Self::SIZE {
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            *self.comp.p().cast::<i32>().offset(v as isize).m() = 1;
        }
        let mut year: i32 = 0; // Default year is 0 (=> 2000) for KJS compatibility.
        let month: i32;
        let day: i32;
        if self.named_month == DateParser::NONE {
            if self.is_iso_date || (self.index == 3 && !Self::is_day(self.comp[0])) {
                // YMD
                year = self.comp[0];
                month = self.comp[1];
                day = self.comp[2];
            } else {
                // MD(Y)
                month = self.comp[0];
                day = self.comp[1];
                if self.index == 3 {
                    year = self.comp[2];
                }
            }
        } else {
            month = self.named_month;
            if self.index == 1 {
                // MD or DM
                day = self.comp[0];
            } else if !Self::is_day(self.comp[0]) {
                // YMD, MYD, or YDM
                year = self.comp[0];
                day = self.comp[1];
            } else {
                // DMY, MDY, or DYM
                day = self.comp[0];
                year = self.comp[1];
            }
        }
        if !self.is_iso_date {
            if DateParser::between(year, 0, 49) {
                year = year.wrapping_add(2000);
            } else if DateParser::between(year, 50, 99) {
                year = year.wrapping_add(1900);
            }
        }
        if !Smi::is_valid(year) || !Self::is_month(month) || !Self::is_day(day) {
            return false;
        }
        *output.offset(DateParser::YEAR as isize).m() = year as f64;
        *output.offset(DateParser::MONTH as isize).m() = month.wrapping_sub(1) as f64; // 0-based
        *output.offset(DateParser::DAY as isize).m() = day as f64;
        true
    }
}

impl TimeComposer {
    pub unsafe fn write(&self, output: Ptr<f64>) -> bool {
        // All time slots default to 0
        while self.index < Self::SIZE {
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            *self.comp.p().cast::<i32>().offset(v as isize).m() = 0;
        }
        let hour = self.comp[0].p();
        let minute = self.comp[1].p();
        let second = self.comp[2].p();
        let millisecond = self.comp[3].p();
        if self.hour_offset != DateParser::NONE {
            if !Self::is_hour12(*hour) {
                return false;
            }
            *hour.m() %= 12;
            *hour.m() = (*hour).wrapping_add(self.hour_offset);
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
        *output.offset(DateParser::HOUR as isize).m() = *hour as f64;
        *output.offset(DateParser::MINUTE as isize).m() = *minute as f64;
        *output.offset(DateParser::SECOND as isize).m() = *second as f64;
        *output.offset(DateParser::MILLISECOND as isize).m() = *millisecond as f64;
        true
    }
}

impl TimeZoneComposer {
    pub unsafe fn write(&self, output: Ptr<f64>) -> bool {
        if self.sign != DateParser::NONE {
            if self.hour == DateParser::NONE {
                self.m().hour = 0;
            }
            if self.minute == DateParser::NONE {
                self.m().minute = 0;
            }
            // Avoid signed integer overflow (undefined behavior) by doing unsigned
            // arithmetic.
            let total_seconds_unsigned =
                (self.hour as u32).wrapping_mul(3600).wrapping_add((self.minute as u32).wrapping_mul(60));
            if total_seconds_unsigned > Smi::MAX_VALUE as u32 {
                return false;
            }
            let mut total_seconds = total_seconds_unsigned as i32;
            if self.sign < 0 {
                total_seconds = total_seconds.wrapping_neg();
            }
            // DCHECK(Smi::is_valid(total_seconds));
            *output.offset(DateParser::UTC_OFFSET as isize).m() = total_seconds as f64;
        } else {
            *output.offset(DateParser::UTC_OFFSET as isize).m() = f64::NAN;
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

impl DateParserKeywordTable {
    /// Look up a word in the keyword table and return an index.
    /// 'pre' contains a prefix of the word, zero-padded to size PREFIX_LENGTH
    /// and 'len' is the word length.
    /// We could use perfect hashing here, but this is not a bottleneck.
    pub unsafe fn lookup(pre: Ptr<u32>, len: i32) -> i32 {
        let mut i: i32 = 0;
        while KEYWORD_TABLE_ARRAY.p()[0].p().offset(i as isize)[Self::TYPE_OFFSET as usize] as i32
            != KeywordType::INVALID as i32
        {
            let mut j: i32 = 0;
            while j < Self::PREFIX_LENGTH
                && *pre.offset(j as isize)
                    == *KEYWORD_TABLE_ARRAY.p()[0].p().offset(i as isize).cast::<i8>().offset(j as isize) as u32
            {
                j += 1;
            }
            // Check if we have a match and the length is legal.
            // Word longer than keyword is only allowed for month names.
            if j == Self::PREFIX_LENGTH
                && (len <= Self::PREFIX_LENGTH
                    || KEYWORD_TABLE_ARRAY.p()[0].p().offset(i as isize)[Self::TYPE_OFFSET as usize] as i32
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
    pub unsafe fn read_milliseconds(token: DateToken) -> i32 {
        // Read first three significant digits of the original numeral,
        // as inferred from the value and the number of digits.
        // I.e., use the number of digits to see if there were
        // leading zeros.
        let mut number = token.number();
        let mut length = token.length();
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
                rt::dcheck!(factor <= 100000000); // factor won't overflow.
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
